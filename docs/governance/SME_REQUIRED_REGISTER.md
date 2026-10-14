# SME-Required Register

Records items that require a human Pattern Master or Pattern SME before they can
proceed. Per MOI §4.5, only an authorised human Pattern Master or Pattern SME may
approve production blocks, drafting formulas, ease policies, alteration rules,
rule precedence, POM definitions, construction tolerances, fit acceptance,
production-ready patterns, and promotion of pattern-learning candidates.

Until the Pattern Master joins, these items remain `SME_REQUIRED`.

| ID | Issue | Component | Missing Input | Reason Human Authority Needed | Blocks Pilot | Blocks Production | Blocks GA | Status |
|---|---|---|---|---|---|---|---|---|
| SME-0001 | P1-004 | Tolerance profiles | Production construction / POM tolerance values (seam match, POM acceptance, notch position) | Construction tolerances are Pattern SME authority (MOI §4.5); only numeric-robustness SYNTHETIC_DEV profile exists | No | Yes | Yes | Open |
| SME-0002 | P1-021 | Measurement ontology | Real trouser measurement definitions: codes, landmarks, procedures, plausible ranges, required/derived policy, derivations | Measurement definitions are Pattern SME authority (M2-020, MOI §4.5) | No | Yes | Yes | Open |
| SME-0003 | P1-023 | Trouser style vocabulary | Confirmation of style options (front style, fit category, closure, waistband, hem finish, pockets, belt loops) and which affect geometry | Style taxonomy and its geometric consequences are domain authority | No | Yes | Yes | Open |
| SME-0004 | P1-028 | POM definitions | Real trouser POM list, measurement methods, expected values and acceptance tolerances | POM definitions and construction tolerances are Pattern SME authority (M2-100, MOI §4.5) | No | Yes | Yes | Open |
| SME-0005 | P1-037/P1-040 | Text intake acceptance | Accuracy thresholds for measurement/style extraction, the body vs finished-garment vs ease distinction wording, and real (non-synthetic) intake examples with expected outputs | M3-140 requires 'Pattern SME-agreed accuracy'; tailoring language and plausibility ranges are domain judgements | Yes | Yes | Yes | Open |
| SME-0006 | P1-048..P1-050 | DXF compatibility profiles | Layer/category mapping, piece-name/code conventions, quantity and material conventions, curve approximation acceptance and loss classification sign-off for each real customer workflow (Gerber/Optitex/other) | M1-051 forbids generic compatibility claims; mappings and acceptance tolerances are domain/customer decisions (MOI: do not invent DXF mappings) | Yes | Yes | Yes | Open |
| SME-0007 | P1-051 | Seam pairs | Real trouser seam-pair definitions (which perimeter paths walk together, e.g. outseam, inseam, crotch, waistband), notch-matching rules and seam-length mismatch tolerances | Seam walking and acceptance are construction decisions (MOI §4.5); Phase 1 ships synthetic, report-only pairs | Yes | Yes | Yes | Open |
| SME-0008 | P1-060 | Phase 1 acceptance and Phase 2 authorisation | Accept (or reject with changes) the Phase 1 software demonstration; supply and approve the Phase 2 pattern-engineering pack (docs/13_PATTERN_SME_INPUT_TEMPLATE.md); authorise the production-rule phase | Sprint 6 exit criterion and Gate zero; only a human Pattern SME and Product Owner may authorise (MOI §4.5) | Yes | Yes | Yes | Open |
| SME-0009 | SPIKE-001 | Prototype pleated-pants draft | Review of fixtures/drafts/zarapkar_pleated_pants against a 1:1 paper draft: the 15 listed interpretations, curve shapes, back dart width, seat-angle posture rule, per-case choice of the two range parameters, and the missing pocket/fly/waistband/turn-ups/seam allowances | Drafting interpretation and curve shape are Pattern SME authority (MOI §4.5) | Yes | Yes | Yes | Open |
| SME-0010 | SPIKE-002 | Seam allowance and hem reading of the prototype | Confirm interpretations 16–18 in fixtures/drafts/zarapkar_pleated_pants/README.md: 1 cm included on every edge incl. waist and centre seams; drafted bottom = finished hem with the inturn added below (and its shape); pocket marks measured along the sewing line; whether back-seam inlays are required; production seam-allowance values per seam type for the platform | Seam allowances and hem construction are Pattern SME authority (MOI §4.5) | Yes | Yes | Yes | Open |
| SME-0011 | SPIKE-003 | Four gore skirt prototype draft | Review fixtures/drafts/zarapkar_four_gore_skirt against a 1:1 paper draft and answer the 10 listed interpretations (waist shape, hem curve, dart direction, grain, belt construction, seat source for the side opening); confirm garment.json labels/help text and style keywords | Drafting interpretation and customer-facing measurement instructions are Pattern SME authority | Yes | Yes | Yes | Open |
| SME-0012 | SPIKE-007 | Skirts & petticoat prototype drafts (plain, umbrella, flared skirts; six piece saree petticoat) | Review fixtures/drafts/zarapkar_plain_skirt, _umbrella_skirt, _flared_skirt and _saree_petticoat against 1:1 paper drafts and answer the listed interpretations — in particular the flared-skirt waist arithmetic (two quarter circles of radius ¼ waist + 2.5 cm give ≈ 59 cm for a 66 cm waist), the umbrella waist with 1 cm included, the plain-skirt point 5 construction and the petticoat side-gore orientation and 5 cm split; confirm garment.json labels, editor point labels and keywords | Drafting interpretation and customer-facing instructions are Pattern SME authority | Yes | Yes | Yes | Open |
| SME-0013 | SPIKE-008 | Salwar suit prototype drafts (Punjabi kameez body, chudidar, plain salwar) | Review fixtures/drafts/zarapkar_punjabi_kameez, _chudidar and _plain_salwar against 1:1 paper drafts and answer the listed interpretations — in particular the kameez back armhole (book gives no back 10), the bust-dart length, neck 'or to taste' values, the chudidar sewn knee/bottom with 1 cm seams on bias, the salwar side-piece width alternative and the undimensioned turn-ups; kameez sleeves to be drafted from the sleeves chapter | Drafting interpretation and customer-facing instructions are Pattern SME authority | Yes | Yes | Yes | Open |
| SME-0014 | SPIKE-009 | Shirts & kurtas prototype drafts (Nehru shirt, kalidar kurta, half open men's shirt) | Review fixtures/drafts/zarapkar_nehru_shirt, _kalidar_kurta and _half_open_shirt against 1:1 paper drafts and answer the listed interpretations — in particular the Nehru shirt position of point 19 and the meaning of the 1 cm at step 7, collar/pocket cutting and allowances; kurta per-case choices and whether the bagal is cut on the bias; half open shirt 2.5 cm hem allowance, back point 8, pocket shape (pointed bottom), cuffed sleeve alternative and collar seam widths; confirm garment.json labels, editor point labels and keywords | Drafting interpretation and customer-facing instructions are Pattern SME authority | Yes | Yes | Yes | Open |
| SME-0015 | SPIKE-010 | Blouse prototype drafts (plain blouse, choli, saree blouse) and the ladies' plain sleeve (also added to the Punjabi kameez) | Review fixtures/drafts/zarapkar_plain_blouse, _choli_blouse and _saree_blouse and the kameez sleeve against 1:1 paper drafts and answer the listed interpretations — in particular dart lengths and the bust point, the unplaced back scye points, which page the choli's 'page 87' means, the sleeve-length reading (sleeve with shoulder − shoulder), the crown ease (+0.2 cm plain blouse, +5.2 cm saree blouse, +6.5 cm choli against the book's 2.5–4 cm), the saree blouse front side seam 1.3 cm longer than the back, opening/button stand, and inlays (not encoded); confirm garment.json labels, editor point labels and keywords | Drafting interpretation and customer-facing instructions are Pattern SME authority | Yes | Yes | Yes | Open |


## Schema

| Column | Description |
|---|---|
| ID | Unique identifier (SME-NNNN) |
| Issue | Related issue ID |
| Component | Affected component |
| Missing Input | What is missing |
| Reason Human Authority Needed | Why an AI model cannot supply this |
| Blocks Pilot | Yes / No |
| Blocks Production | Yes / No |
| Blocks GA | Yes / No |
| Status | Open / Resolved / Deferred |