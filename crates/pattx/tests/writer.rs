//! P1-018 writer tests.

use pattern_domain::synthetic::Fx;
use pattern_domain::{CommandId, ToleranceProfile};
use pattern_pattx::*;
use std::io::{Cursor, Read};

fn tol() -> ToleranceProfile {
    ToleranceProfile::synthetic_dev()
}

fn opts() -> WriteOptions {
    WriteOptions {
        created_at: "2026-10-11T10:00:00Z".into(),
    }
}

fn temp_dir(fx: &mut Fx) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pattx-{}", CommandId::generate(&mut fx.ids)));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn entry_names(bytes: &[u8]) -> Vec<String> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| z.by_index(i).unwrap().name().unwrap().into_owned())
        .collect()
}

#[test]
fn package_is_deterministic_and_complete() {
    let p = Fx::new("pattx-w").project();
    let a = package_bytes(&p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    let b = package_bytes(&p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    assert_eq!(a, b, "byte-identical output for identical input");
    let names = entry_names(&a);
    assert_eq!(names[0], "manifest.json");
    for required in [MODEL, MATERIALS, PROVENANCE, BLOCKS, GRADES] {
        assert!(names.iter().any(|n| n == required), "missing {required}");
    }
    assert_eq!(names.iter().filter(|n| n.starts_with("pieces/")).count(), 2);
    let mut sorted = names[1..].to_vec();
    sorted.sort();
    assert_eq!(&names[1..], sorted.as_slice(), "entries in path order");
    verify_checksums(&a).unwrap();
}

#[test]
fn golden_package_digest() {
    // Cross-platform byte stability: every CI OS must produce this exact package.
    let p = Fx::new("pattx-golden").project();
    let bytes = package_bytes(&p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    let digest = sha256_hex(&bytes);
    println!("golden pattx sha256={digest} size={}", bytes.len());
    assert_eq!(digest, GOLDEN);
}

const GOLDEN: &str = "d2777aa09e748ee7fce00411411064cb54484ec0e20dca45cd9ca24b4a58aab2";

#[test]
fn manifest_records_ids_restrictions_and_checksums() {
    let p = Fx::new("pattx-m").project();
    let bytes = package_bytes(&p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    let mut z = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut s = String::new();
    z.by_name(MANIFEST).unwrap().read_to_string(&mut s).unwrap();
    let m: Manifest = serde_json::from_str(&s).unwrap();
    assert_eq!(
        (m.format.as_str(), m.format_version.as_str()),
        ("pattx", "0.1")
    );
    assert_eq!(m.project_id, p.project_id);
    assert_eq!(m.restriction_labels.len(), 1);
    assert_eq!(m.tolerance_profile, tol().reference());
    assert!(m
        .entries
        .iter()
        .all(|e| e.sha256.len() == 64 && e.media_type == MEDIA_JSON));
    let mut model = String::new();
    z.by_name(MODEL)
        .unwrap()
        .read_to_string(&mut model)
        .unwrap();
    assert!(!model.contains("\"pieces\""), "pieces stored separately");
    assert!(model.ends_with('\n'));
}

#[test]
fn created_at_is_explicit_and_validated() {
    let p = Fx::new("pattx-t").project();
    let a = package_bytes(&p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    let later = WriteOptions {
        created_at: "2026-10-12T10:00:00Z".into(),
    };
    let b = package_bytes(&p, &PackageExtras::default(), &tol(), &later).unwrap();
    assert_ne!(a, b);
    for bad in ["2026-10-11", "2026-10-11T10:00:00+05:30", "yesterday"] {
        let o = WriteOptions {
            created_at: bad.into(),
        };
        assert!(matches!(
            package_bytes(&p, &PackageExtras::default(), &tol(), &o),
            Err(PattxError::InvalidOption(_))
        ));
    }
}

#[test]
fn unsaveable_project_is_refused() {
    let mut p = Fx::new("pattx-u").project();
    p.pieces.reverse();
    assert!(matches!(
        package_bytes(&p, &PackageExtras::default(), &tol(), &opts()),
        Err(PattxError::NotSaveable(_))
    ));
}

#[test]
fn unsafe_preview_names_are_refused() {
    let p = Fx::new("pattx-p").project();
    let extras = PackageExtras {
        previews: vec![("../evil.png".into(), vec![1])],
        ..Default::default()
    };
    assert!(matches!(
        package_bytes(&p, &extras, &tol(), &opts()),
        Err(PattxError::InvalidOption(_))
    ));
    let ok = PackageExtras {
        previews: vec![("front.png".into(), vec![1, 2, 3])],
        ..Default::default()
    };
    let bytes = package_bytes(&p, &ok, &tol(), &opts()).unwrap();
    assert!(entry_names(&bytes).contains(&"previews/front.png".to_string()));
}

#[test]
fn atomic_save_replaces_and_failure_preserves_original() {
    let mut fx = Fx::new("pattx-a");
    let dir = temp_dir(&mut fx);
    let path = dir.join("project.pattx");
    let p = fx.project();
    let digest = save(&path, &p, &PackageExtras::default(), &tol(), &opts()).unwrap();
    let original = std::fs::read(&path).unwrap();
    assert_eq!(sha256_hex(&original), digest);

    // A failing verification leaves the original intact and no temp file.
    let err = write_atomic(&path, b"not a zip", verify_checksums).unwrap_err();
    assert!(
        matches!(err, PattxError::Zip(_) | PattxError::Verification(_)),
        "{err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let leftovers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .collect();
    assert_eq!(leftovers.len(), 1, "temp file cleaned up");
    std::fs::remove_dir_all(dir).unwrap();
}
