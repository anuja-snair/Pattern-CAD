# ADR-0002: Additive fields on Phase 0 boundary schemas

## Status

Proposed (AI-authored; awaiting human architecture review)

## Context

The Phase 1 pack requires the synthetic fixture to be "marked synthetic in manifest, model, block and report" and the generation report to be bound to exact inputs, but the Phase 0 `block-template-manifest` and `pattern-generation-report` schemas (copied verbatim into `contracts/json-schema/`, P1-010) have `additionalProperties: false` and no restriction field. FND-001 requires an ADR, compatibility analysis and consumer approval for shared-contract changes.

## Decision

Add **optional** properties only:

- `block-template-manifest`: `restriction_labels` (enum `SYNTHETIC_NOT_FOR_PRODUCTION`), `base_pattx_sha256` (hex SHA-256 of the base package).
- `alteration-rule-manifest`: `restriction_labels` (same enum) — added by P1-027.
- `pattern-generation-report`: `restriction_labels` (same enum) — added by P1-030.

No existing property, requirement or enum changes.

## Consequences

Backward compatible: every document valid before remains valid. Producers that omit the fields lose the machine-readable synthetic marking, so the Rust consumers (`pattern_mtm`, `pattern_generation`) treat a synthetic base pattern with an unmarked manifest as invalid. Schema versions stay `0.1` (additive).

## Alternatives considered

- Encode restrictions in `fit_category`/`notes` text: not machine-checkable. Rejected.
- New schema version: unnecessary for an additive optional field.

## References

- Controlling specification: Phase 1 "Mock Trouser Block and Synthetic Fixtures"; FND-001; FND-070
- Related issues: P1-024, P1-027, P1-030
