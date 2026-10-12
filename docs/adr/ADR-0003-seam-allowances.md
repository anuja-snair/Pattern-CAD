# ADR-0003: Seam allowances as an additive CGDM field; derived cutting line

## Status

Proposed (AI-authored; awaiting human architecture review). SPIKE-002, D-0021.

## Context

CGDM v0.1 stores one closed `sew_perimeter` per piece and nothing about seam
allowance, so a piece has no cutting line. Published drafting methods differ in
what the drafted outline is: the Zarapkar system includes 1 cm seam allowance in
every draft (the drafted line is the *cutting* line; only inlays and inturns are
added), while other methods draft the sewing line and add allowance. Phase 2
v2 asks for the CGDM/.pattx v0.1 contracts to be frozen except through ADRs.

## Decision

1. Add an **optional** piece field `seam_allowances: [{segment_id, width_mm}]`
   (sorted by `segment_id`). When present it covers **every** sew-perimeter
   segment exactly once (0 is allowed, e.g. a fold); widths are finite and
   non-negative. Absent = no allowance information (all existing documents).
2. `sew_perimeter` always means the **sewing line**. The cutting line is never
   stored: `pattern_geometry::offset::cut_line` derives it deterministically by
   flattening the sewing line (profile `flattening_deviation_mm`) and offsetting
   each edge outward by its width, mitre joins with a bevel beyond 4× the
   allowance.
3. Validation adds `M1.CUT_LINE.SELF_INTERSECTION` (blocks Reviewable).
4. The draft runtime gains `allowance A B <width> included|added` (every edge,
   no defaults). `included` insets the drafted line to the sewing line (cubic
   offsets fitted Tiller–Hanson style and subdivided until within the profile's
   flattening deviation; corners trimmed at the real crossing or extended along
   tangents within the mitre reach).
5. DXF profile PCAD-NEUTRAL v1 gains an additive layer `PCAD_CUT` (closed
   polyline), written only for pieces with allowances; the round trip checks it.
   Allowance widths are reported as not carried.

## Consequences

Backward compatible: every existing document, package, display list and DXF is
byte-identical (fields and layers appear only when allowances exist). Readers
built before this ADR reject documents that contain `seam_allowances`
(`deny_unknown_fields`) — acceptable while all readers ship from this
repository; must be revisited before third-party consumers exist.

Allowance *values* remain tailoring decisions (Pattern SME); the platform
holds none.

## Alternatives considered

- Store the cutting line as a second loop: duplicates geometry that can drift
  from the sewing line. Rejected.
- Store the drafted (cutting) line as `sew_perimeter`: misstates seam lengths
  for seam walking and POMs. Rejected.
- Allowance as an `extensions` entry: core semantics hidden in vendor data.
  Rejected.
- New CGDM version 0.2: unnecessary for an additive optional field (as ADR-0002).

## References

- Zarapkar System of Cutting, p. 24 "Points to remember when drafting", note 6.
- Phase 2 v2 §01/§04; FND-040; ADR-0002 (additive-field precedent).
