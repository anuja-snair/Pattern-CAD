//! P1-029: validate and publish the synthetic mock trouser fixture set.

use pattern_domain::{ToleranceProfile, ToleranceRegistry};
use pattern_generation::fixture;
use pattern_mtm::*;
use pattern_pattx::{open_bytes, sha256_hex, ReadError, ReadLimits, MANIFEST};
use pattern_recipes::{parse_recipe, RecipeLimits, MOCK_TROUSER_RECIPE};
use pattern_validation::ValidationLevel;
use std::io::{Cursor, Read, Write};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/mock_trouser");

fn tol() -> ToleranceProfile {
    ToleranceProfile::synthetic_dev()
}

fn publish(name: &str, bytes: &[u8]) {
    let path = format!("{DIR}/{name}");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
    }
    let committed = std::fs::read(&path).unwrap_or_else(|_| panic!("missing fixture {name}"));
    if committed != bytes {
        let at = committed
            .iter()
            .zip(bytes)
            .position(|(a, b)| a != b)
            .unwrap_or(committed.len().min(bytes.len()));
        panic!(
            "fixture drift: {name} committed {} bytes sha {} vs generated {} bytes sha {}; first difference at byte {at}",
            committed.len(),
            sha256_hex(&committed),
            bytes.len(),
            sha256_hex(bytes)
        );
    }
}

fn json(v: &impl serde::Serialize) -> Vec<u8> {
    let mut s = serde_json::to_vec_pretty(v).unwrap();
    s.push(b'\n');
    s
}

/// Rebuild a package with one entry replaced, optionally fixing the manifest checksum.
fn mutate(
    bytes: &[u8],
    path_prefix: &str,
    f: impl Fn(&mut serde_json::Value),
    fix_checksum: bool,
) -> Vec<u8> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut entries: Vec<(String, Vec<u8>)> = (0..z.len())
        .map(|i| {
            let mut e = z.by_index(i).unwrap();
            let mut d = Vec::new();
            e.read_to_end(&mut d).unwrap();
            (e.name().unwrap().into_owned(), d)
        })
        .collect();
    let target = entries
        .iter()
        .position(|(n, _)| n.starts_with(path_prefix))
        .unwrap();
    let mut v: serde_json::Value = serde_json::from_slice(&entries[target].1).unwrap();
    f(&mut v);
    let mut data = serde_json::to_vec(&v).unwrap();
    data.push(b'\n');
    let (name, sha, len) = (entries[target].0.clone(), sha256_hex(&data), data.len());
    entries[target].1 = data;
    if fix_checksum {
        let m = entries.iter_mut().find(|(n, _)| n == MANIFEST).unwrap();
        let mut mv: serde_json::Value = serde_json::from_slice(&m.1).unwrap();
        for e in mv["entries"].as_array_mut().unwrap() {
            if e["path"] == name.as_str() {
                e["sha256"] = sha.clone().into();
                e["size_bytes"] = len.into();
            }
        }
        m.1 = serde_json::to_vec(&mv).unwrap();
    }
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let o = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .system(zip::System::Unix);
    for (n, d) in &entries {
        w.start_file(n.as_str(), o).unwrap();
        w.write_all(d).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn front_corner_swap(v: &mut serde_json::Value) {
    // Swap two vertex positions → bow-tie (self-intersecting) outline.
    let anchors = v["anchors"].as_array_mut().unwrap();
    let find = |a: &Vec<serde_json::Value>, c: &str| {
        a.iter().position(|x| x["semantic_code"] == c).unwrap()
    };
    let (i, j) = (find(anchors, "inseam_knee"), find(anchors, "side_knee"));
    let pi = anchors[i]["position"].clone();
    anchors[i]["position"] = anchors[j]["position"].clone();
    anchors[j]["position"] = pi;
}

#[test]
fn publish_and_validate_valid_fixtures() {
    let registry = MeasurementRegistry::synthetic_phase1();
    let profile = synthetic::body_profile();
    let style = synthetic::style_spec();
    let entry = fixture::block_entry();
    let base = fixture::base_pattx();

    // Inputs are valid and ready.
    let ctx = GarmentContext {
        garment_family: "trouser".into(),
        block_required: entry.manifest.required_measurements.clone(),
    };
    let body_report = validate_body_profile(&profile, &registry, &ctx, &tol());
    assert!(body_report.ready_for_generation, "{body_report:?}");
    assert!(validate_style_spec(&style, &StyleRegistry::trouser_phase1()).ready_for_generation);
    let mut catalogue = BlockCatalogue::default();
    catalogue.register(entry.clone(), &registry).unwrap();
    assert!(profile_range_issues(&entry.manifest, &profile).is_empty());

    // The base package opens securely, matches the manifest digest and is reviewable.
    assert_eq!(
        entry.manifest.base_pattx_sha256.as_deref(),
        Some(sha256_hex(&base).as_str())
    );
    let opened = open_bytes(
        &base,
        &ReadLimits::default(),
        &ToleranceRegistry::with_builtin(),
    )
    .unwrap();
    assert_eq!(opened.project, entry.base);
    assert!(opened.report.passes(ValidationLevel::ProductionCandidate));
    assert!(!opened.report.passes(ValidationLevel::ProductionReady));
    assert!(opened
        .manifest
        .restriction_labels
        .iter()
        .any(|l| l.to_string() == "SYNTHETIC_NOT_FOR_PRODUCTION"));
    let poms = measure_all(&opened.project, &synthetic_poms(), &tol()).unwrap();
    assert_eq!(poms.len(), 10);
    parse_recipe(MOCK_TROUSER_RECIPE, &RecipeLimits::default()).unwrap();

    publish("mock_trouser_phase1.pattx", &base);
    publish("measurement_registry.json", &json(&registry));
    publish("body_profile.json", &json(&profile));
    publish("style_spec.json", &json(&style));
    publish(
        "style_registry.json",
        &json(&StyleRegistry::trouser_phase1()),
    );
    publish("block_manifest.json", &json(&entry.manifest));
    publish("poms.json", &json(&synthetic_poms()));
    publish("base_poms.json", &json(&poms));
}

#[test]
fn publish_and_check_invalid_fixtures() {
    let base = fixture::base_pattx();
    let reg = ToleranceRegistry::with_builtin();
    let open = |b: &[u8]| open_bytes(b, &ReadLimits::default(), &reg);

    // Open loop: one perimeter segment removed from the loop (checksums fixed).
    let open_loop = mutate(
        &base,
        "pieces/",
        |v| {
            v["sew_perimeter"]["segment_ids"]
                .as_array_mut()
                .unwrap()
                .pop();
        },
        true,
    );
    assert!(matches!(open(&open_loop), Err(ReadError::NotSaveable(_))));
    publish("invalid/open_loop.pattx", &open_loop);

    // Self-intersection: opens (saveable) but cannot become reviewable.
    let bow_tie = mutate(&base, "pieces/", front_corner_swap, true);
    let opened = open(&bow_tie).unwrap();
    assert!(!opened.report.passes(ValidationLevel::Reviewable));
    assert!(opened
        .report
        .findings
        .iter()
        .any(|f| f.rule_id == "M1.LOOP.SELF_INTERSECTION"));
    publish("invalid/self_intersection.pattx", &bow_tie);

    // Checksum mismatch: entry changed, manifest not updated.
    let tampered = mutate(&base, "pieces/", |v| v["name"] = "tampered".into(), false);
    assert!(matches!(
        open(&tampered),
        Err(ReadError::SizeMismatch(_) | ReadError::ChecksumMismatch(_))
    ));
    publish("invalid/checksum_mismatch.pattx", &tampered);

    // Forbidden plan coordinate (AI plan smuggling geometry) — schema-rejected.
    let plan = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/contracts/pattern-generation-plan/invalid/plan_with_coordinates.json"
    ))
    .unwrap();
    publish("invalid/plan_with_coordinates.json", &plan);
}
