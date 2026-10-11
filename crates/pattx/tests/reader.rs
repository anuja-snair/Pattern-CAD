//! P1-019 secure reader tests: round trip and hostile packages.

use pattern_domain::synthetic::Fx;
use pattern_domain::{PatternProject, ToleranceProfile, ToleranceRegistry};
use pattern_pattx::*;
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn tol() -> ToleranceProfile {
    ToleranceProfile::synthetic_dev()
}

fn reg() -> ToleranceRegistry {
    ToleranceRegistry::with_builtin()
}

fn opts() -> WriteOptions {
    WriteOptions {
        created_at: "2026-10-11T10:00:00Z".into(),
    }
}

fn project() -> PatternProject {
    Fx::new("reader").project()
}

fn good() -> Vec<u8> {
    package_bytes(&project(), &PackageExtras::default(), &tol(), &opts()).unwrap()
}

/// Unpack into (name, bytes) pairs, preserving order.
fn unpack(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut d = Vec::new();
            f.read_to_end(&mut d).unwrap();
            (f.name().unwrap().into_owned(), d)
        })
        .collect()
}

fn repack(entries: &[(String, Vec<u8>)], method: CompressionMethod) -> Vec<u8> {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let o = SimpleFileOptions::default().compression_method(method);
    for (n, d) in entries {
        z.start_file(n.as_str(), o).unwrap();
        z.write_all(d).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn open(bytes: &[u8]) -> Result<OpenedPackage, ReadError> {
    open_bytes(bytes, &ReadLimits::default(), &reg())
}

fn edit_manifest(entries: &mut [(String, Vec<u8>)], f: impl Fn(&mut serde_json::Value)) {
    let m = entries.iter_mut().find(|(n, _)| n == MANIFEST).unwrap();
    let mut v: serde_json::Value = serde_json::from_slice(&m.1).unwrap();
    f(&mut v);
    m.1 = serde_json::to_vec(&v).unwrap();
}

/// Replace an entry's bytes and fix up its manifest checksum/size.
fn replace_entry(entries: &mut [(String, Vec<u8>)], path: &str, data: Vec<u8>) {
    entries.iter_mut().find(|(n, _)| n == path).unwrap().1 = data.clone();
    let (sha, len) = (sha256_hex(&data), data.len());
    edit_manifest(entries, |m| {
        for e in m["entries"].as_array_mut().unwrap() {
            if e["path"] == path {
                e["sha256"] = sha.clone().into();
                e["size_bytes"] = len.into();
            }
        }
    });
}

#[test]
fn round_trip_is_exact_and_reopen_has_no_drift() {
    let p = project();
    let bytes = good();
    let opened = open(&bytes).unwrap();
    assert_eq!(opened.project, p);
    assert!(opened.report.achieved_level >= pattern_validation::ValidationLevel::Reviewable);
    let again = package_bytes(&opened.project, &opened.extras, &tol(), &opts()).unwrap();
    assert_eq!(again, bytes, "write → read → write is byte-identical");
}

#[test]
fn deflated_third_party_repack_is_accepted() {
    let entries = unpack(&good());
    let bytes = repack(&entries, CompressionMethod::Deflated);
    assert_eq!(open(&bytes).unwrap().project, project());
}

#[test]
fn hostile_paths_are_rejected() {
    for bad in [
        "../escape.json",
        "/abs.json",
        "pieces\\x.json",
        "C:/x.json",
        "pieces//x.json",
        "a/./b.json",
        "pieces/ü.json",
    ] {
        let mut entries = unpack(&good());
        entries.push((bad.into(), b"{}".to_vec()));
        let err = open(&repack(&entries, CompressionMethod::Stored)).unwrap_err();
        assert!(matches!(err, ReadError::UnsafePath(_)), "{bad}: {err}");
    }
}

#[test]
fn case_insensitive_duplicates_are_rejected() {
    let mut entries = unpack(&good());
    let model = entries.iter().find(|(n, _)| n == MODEL).unwrap().1.clone();
    entries.push(("MODEL.json".into(), model));
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::DuplicatePath(_))
    ));
}

#[test]
fn symlinks_are_rejected() {
    let entries = unpack(&good());
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let o = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (n, d) in &entries {
        z.start_file(n.as_str(), o).unwrap();
        z.write_all(d).unwrap();
    }
    z.add_symlink("previews/link.png", "/etc/passwd", o)
        .unwrap();
    let bytes = z.finish().unwrap().into_inner();
    assert!(matches!(open(&bytes), Err(ReadError::Symlink(_))));
}

#[test]
fn checksum_and_size_mismatch_are_rejected() {
    let mut entries = unpack(&good());
    let piece = entries
        .iter_mut()
        .find(|(n, _)| n.starts_with("pieces/"))
        .unwrap();
    let pos = piece.1.iter().position(|b| *b == b'1').unwrap();
    piece.1[pos] = b'2'; // same length, different bytes
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::ChecksumMismatch(_))
    ));

    let mut entries = unpack(&good());
    entries
        .iter_mut()
        .find(|(n, _)| n == MODEL)
        .unwrap()
        .1
        .push(b' ');
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::SizeMismatch(_))
    ));
}

#[test]
fn unlisted_unknown_and_missing_entries_are_rejected() {
    let mut entries = unpack(&good());
    entries.push(("previews/extra.png".into(), vec![1, 2, 3]));
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::UnlistedEntry(_))
    ));

    let mut entries = unpack(&good());
    entries.push(("scripts/run.sh".into(), b"rm -rf".to_vec()));
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::UnlistedEntry(_))
    ));

    let mut entries = unpack(&good());
    entries.retain(|(n, _)| n != MATERIALS);
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::MissingEntry(_))
    ));

    let mut entries = unpack(&good());
    entries.retain(|(n, _)| n != MANIFEST);
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::MissingManifest)
    ));
}

#[test]
fn decompression_bomb_and_budgets_are_enforced() {
    let mut entries = unpack(&good());
    entries.push(("previews/bomb.png".into(), vec![0u8; 8 << 20]));
    let bytes = repack(&entries, CompressionMethod::Deflated);
    assert!(matches!(open(&bytes), Err(ReadError::CompressionRatio(_))));

    let tight = ReadLimits {
        max_entries: 3,
        ..ReadLimits::default()
    };
    assert!(matches!(
        open_bytes(&good(), &tight, &reg()),
        Err(ReadError::TooManyEntries)
    ));
    let tiny = ReadLimits {
        max_package_bytes: 100,
        ..ReadLimits::default()
    };
    assert!(matches!(
        open_bytes(&good(), &tiny, &reg()),
        Err(ReadError::PackageTooLarge)
    ));
    let small_entry = ReadLimits {
        max_entry_bytes: 64,
        ..ReadLimits::default()
    };
    assert!(matches!(
        open_bytes(&good(), &small_entry, &reg()),
        Err(ReadError::EntryTooLarge(_))
    ));
}

#[test]
fn format_version_dispatch() {
    for (field, value, want) in [
        ("format_version", "0.2", "unsupported"),
        ("format_version", "0.0", "unsupported"),
        ("format", "dxf", "format"),
    ] {
        let mut entries = unpack(&good());
        edit_manifest(&mut entries, |m| m[field] = value.into());
        let err = open(&repack(&entries, CompressionMethod::Stored)).unwrap_err();
        match want {
            "unsupported" => assert_eq!(err, ReadError::UnsupportedVersion(value.into())),
            _ => assert!(matches!(err, ReadError::UnknownFormat(_))),
        }
    }
    assert!(matches!(
        open(b"PK\x03\x04garbage"),
        Err(ReadError::NotZip(_))
    ));
    assert!(matches!(open(b"plain text"), Err(ReadError::NotZip(_))));
}

#[test]
fn manifest_cannot_drop_restrictions_or_change_ids() {
    let mut entries = unpack(&good());
    edit_manifest(&mut entries, |m| {
        m["restriction_labels"] = serde_json::json!([])
    });
    assert_eq!(
        open(&repack(&entries, CompressionMethod::Stored)).unwrap_err(),
        ReadError::Inconsistent("restriction labels".into())
    );

    let mut entries = unpack(&good());
    edit_manifest(&mut entries, |m| {
        m["tolerance_profile"]["version"] = 99.into()
    });
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::UnknownTolerance(_))
    ));

    let mut entries = unpack(&good());
    edit_manifest(&mut entries, |m| {
        m["tenant_id"] = "0b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01".into()
    });
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::Inconsistent(_))
    ));
}

#[test]
fn semantically_invalid_content_is_rejected_after_checksums() {
    // Piece stored under the wrong file name (checksums fixed up).
    let mut entries = unpack(&good());
    let (path, data) = entries
        .iter()
        .find(|(n, _)| n.starts_with("pieces/"))
        .cloned()
        .unwrap();
    entries.retain(|(n, _)| n != &path);
    entries.push((
        "pieces/00000000-0000-4000-8000-000000000009.json".into(),
        data.clone(),
    ));
    edit_manifest(&mut entries, |m| {
        for e in m["entries"].as_array_mut().unwrap() {
            if e["path"] == path.as_str() {
                e["path"] = "pieces/00000000-0000-4000-8000-000000000009.json".into();
            }
        }
    });
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::InvalidEntry { .. })
    ));

    // Unknown field smuggled into model.json.
    let mut entries = unpack(&good());
    let mut model: serde_json::Value =
        serde_json::from_slice(&entries.iter().find(|(n, _)| n == MODEL).unwrap().1).unwrap();
    model["viewport_zoom_px"] = 4.into();
    replace_entry(&mut entries, MODEL, serde_json::to_vec(&model).unwrap());
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::InvalidEntry { .. })
    ));

    // Garment model points at a piece that is not in the package → not saveable.
    let mut entries = unpack(&good());
    let mut model: serde_json::Value =
        serde_json::from_slice(&entries.iter().find(|(n, _)| n == MODEL).unwrap().1).unwrap();
    model["garment_models"][0]["piece_ids"]
        .as_array_mut()
        .unwrap()
        .push("00000000-0000-4000-8000-00000000000a".into());
    replace_entry(&mut entries, MODEL, serde_json::to_vec(&model).unwrap());
    assert!(matches!(
        open(&repack(&entries, CompressionMethod::Stored)),
        Err(ReadError::NotSaveable(_))
    ));
}

#[test]
fn self_intersecting_package_opens_but_is_not_reviewable() {
    let mut p = project();
    let piece = &mut p.pieces[0];
    let ids: Vec<_> = piece
        .anchors
        .iter()
        .filter(|a| matches!(a.semantic_code.as_deref(), Some("corner_b" | "corner_c")))
        .map(|a| (a.anchor_id, a.position))
        .collect();
    piece.anchor_mut(ids[0].0).unwrap().position = ids[1].1;
    piece.anchor_mut(ids[1].0).unwrap().position = ids[0].1;
    let bytes = package_bytes(&p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    let opened = open(&bytes).unwrap();
    assert_eq!(
        opened.report.achieved_level,
        pattern_validation::ValidationLevel::Saveable
    );
    assert!(opened
        .report
        .findings
        .iter()
        .any(|f| f.rule_id == "M1.LOOP.SELF_INTERSECTION"));
}
