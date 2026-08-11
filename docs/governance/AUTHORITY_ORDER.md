# Authority Order

This document restates the mandatory authority hierarchy from the
[Revised Master Operating Instruction](https://github.com/pattern-cad/pattern-cad/blob/main/docs/specification/SPECIFICATION_MANIFEST.md)
(MASTER_OPERATING_INSTRUCTION.md §2).

All contributors, AI models, and automated tools must follow this order.
If any source conflicts with a higher-ranked source, the higher-ranked source wins.

## Hierarchy (highest to lowest)

1. **Phase 0 Master DPR and architectural invariants.**
   - Source: `Phase 0/Pattern_CAD_v3_Revised_DPR_and_LLM_Handoff.pdf`
   - Non-negotiable. Defines the architectural invariants all later phases must protect.

2. **Applicable Phase 1–10 Implementation Pack.**
   - Source: `Phase N/Pattern_CAD_PhaseN_*_Implementation_Pack.*`
   - The Phase N pack for the current work controls. Phase 1 is the active pack.

3. **Machine-readable contracts and approved ADRs.**
   - Contracts: JSON Schema, OpenAPI, event schemas, SQL migrations.
   - ADRs: recorded in `docs/adr/`.

4. **Individual coding issue.**
   - The specific issue packet in `docs/issues/<ISSUE_ID>/ISSUE_PACKET.md`.

5. **Approved issue implementation plan.**
   - The plan approved before coding begins.

6. **Source code and tests.**
   - The actual implementation. Must conform to all higher-ranked sources.

7. **Analysis documents and model recommendations.**
   - `Implementation_Analysis.md`, DeepSeek Implementation Plan, and similar.
   - Informative only. They do NOT supersede the Phase 0–10 specifications.

## Informative documents

The following documents are informative only and are subordinate to all controlling
specifications:

- `Implementation_Analysis.md` (GLM implementation analysis)
- DeepSeek Implementation Plan (`Pattern_CAD_v3_Implementation_Plan.pdf`)

If any analysis document conflicts with a controlling specification, the controlling
specification wins.

## Stop conditions

Stop work and record in the DECISION_REGISTER or SME_REQUIRED_REGISTER if:

- A required value is missing (MOI §4.8: never invent ease, tolerance, formula, POM, or
  measurement).
- An authority is required that the AI model does not possess (MOI §1: Pattern Master,
  legal, security, compliance, financial).
- A clean-room boundary would be crossed (MOI §13: no Gerber/Optitex reverse-engineering).