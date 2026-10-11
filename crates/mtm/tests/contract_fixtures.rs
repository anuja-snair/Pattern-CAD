//! Binds Rust serialisation to committed contract fixtures, which the Python
//! contract gate validates against the authoritative JSON Schemas.
//! Regenerate deliberately with `UPDATE_GOLDEN=1 cargo test -p pattern_mtm`.

use pattern_mtm::synthetic;

fn golden(rel: &str, value: &impl serde::Serialize) {
    let path = format!(
        "{}/../../fixtures/contracts/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut text = serde_json::to_string_pretty(value).unwrap();
    text.push('\n');
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
    }
    let committed =
        std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing golden {rel}"));
    assert_eq!(committed, text, "golden drift in {rel}");
}

#[test]
fn body_profile_fixture() {
    golden(
        "body-profile/valid/synthetic_confirmed.json",
        &synthetic::body_profile(),
    );
}

#[test]
fn style_spec_fixture() {
    golden(
        "style-spec/valid/synthetic_confirmed.json",
        &synthetic::style_spec(),
    );
}

#[test]
fn block_manifest_fixture() {
    golden(
        "block-template-manifest/valid/synthetic_mock_trouser.json",
        &synthetic::block_manifest(),
    );
}
