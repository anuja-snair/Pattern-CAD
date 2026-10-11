//! The Phase 1 synthetic mock trouser fixture set (P1-029).
//!
//! Everything here is `SYNTHETIC_NOT_FOR_PRODUCTION` pipeline evidence.
//! `fixtures/mock_trouser/` is generated from these functions and verified
//! byte-for-byte by tests; regenerate deliberately with `UPDATE_GOLDEN=1`.

use pattern_domain::ToleranceProfile;
use pattern_mtm::synthetic;
use pattern_mtm::{BlockTemplateManifest, CatalogueEntry};
use pattern_pattx::{package_bytes, sha256_hex, PackageExtras, WriteOptions};

pub const FIXTURE_CREATED_AT: &str = "2026-10-11T00:00:00Z";

/// Deterministic `.pattx` bytes of the mock trouser base block.
pub fn base_pattx() -> Vec<u8> {
    package_bytes(
        &synthetic::mock_trouser_base(),
        &PackageExtras::default(),
        &ToleranceProfile::synthetic_dev(),
        &WriteOptions {
            created_at: FIXTURE_CREATED_AT.into(),
        },
    )
    .expect("mock trouser base is saveable")
}

/// Block manifest bound to the exact base package bytes.
pub fn block_manifest() -> BlockTemplateManifest {
    let mut m = synthetic::block_manifest();
    m.base_pattx_sha256 = Some(sha256_hex(&base_pattx()));
    m
}

pub fn block_entry() -> CatalogueEntry {
    CatalogueEntry {
        manifest: block_manifest(),
        base: synthetic::mock_trouser_base(),
    }
}
