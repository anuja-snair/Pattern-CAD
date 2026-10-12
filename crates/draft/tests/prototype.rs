//! The Zarapkar pleated-pants internal prototype draft (SPIKE-001).

use pattern_draft::{parse_inputs, run, Identity};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/drafts/zarapkar_pleated_pants")
        .join(name)
}

fn load() -> (String, pattern_draft::DraftInputs) {
    let src = std::fs::read_to_string(fixture("pleated_pants.draft")).unwrap();
    let inputs =
        parse_inputs(&std::fs::read(fixture("inputs_book_example.json")).unwrap()).unwrap();
    (src, inputs)
}

#[test]
fn prototype_builds_and_validates() {
    let (src, inputs) = load();
    let (project, report) = run(&src, &inputs, &Identity::default()).unwrap();
    assert_eq!(project.pieces.len(), 2);
    // The only finding is the production block carried by the restriction label.
    assert_eq!(report.validation_findings, vec!["M1.RESTRICTION.SYNTHETIC"]);
}
