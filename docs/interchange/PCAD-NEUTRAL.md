# DXF profile PCAD-NEUTRAL v1

Status: `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`. This is **Pattern CAD's own** interchange
profile, written from the public ASCII DXF group-code format. It is not a Gerber,
Optitex or AAMA/ASTM profile and claims no compatibility with any vendor system
(M1-051). Vendor profiles need real sample exports and named customer workflows
(R-0011, SME-0006).

`.pattx`/CGDM stays canonical; DXF is interchange.

## File structure

| Part | Content |
|---|---|
| HEADER | `$ACADVER = AC1009`, `$INSUNITS = 4` (millimetres) |
| BLOCKS | One block per piece, named `PCAD_<PIECE_CODE>` (suffix `_2`, `_3` … if codes repeat) |
| ENTITIES | One `INSERT` per piece block at (0, 0), scale 1, rotation 0 — pieces keep model positions |

## Layers

| Layer | Meaning | Entity |
|---|---|---|
| `PCAD_PERIMETER` | sew perimeter | closed `POLYLINE` (exactly one per piece) |
| `PCAD_INTERNAL` | internal production lines | open `POLYLINE` |
| `PCAD_GRAIN` | grain line | `LINE` (start → end) |
| `PCAD_NOTCH` | notch positions | `POINT` |
| `PCAD_DRILL` | drill positions | `POINT` |
| `PCAD_TEXT` | metadata and annotations | `TEXT` |
| `PCAD_CUT` | derived cutting line — only for pieces with seam allowances (ADR-0003) | closed `POLYLINE` (at most one per piece) |

Construction geometry is never written (it is not production output).

## Metadata (`TEXT` on `PCAD_TEXT`, value `KEY:value`)

`PIECE_ID`, `PIECE_NAME`, `PIECE_CODE`, `CUT_QUANTITY`, `MATERIAL`, `MIRROR`
(`none` / `pair` / `on_fold`), and `ANNOTATION:key=value` per annotation. Control
characters are removed and reported as `transformed`.

## Numbers and curves

Coordinates are written as shortest round-trip decimal text, so re-reading yields
bit-identical values. Cubic Béziers are written as polylines within the **active
tolerance profile's** `flattening_deviation_mm`; the profile defines no tolerance
of its own. Each such curve is reported as `approximated`.

Seam allowance widths are not written as data; the cutting line is written as
geometry and reported as `approximated`. The round trip checks one `PCAD_CUT`
polyline per piece that has allowances.

## Losses always reported

Anchor identities and semantic codes, feature attributes, extension data, POM
anchors and other features without a layer are `unsupported`; unresolved feature
positions are `ambiguous`.

## Import policy (Inspector)

Units are never guessed: the operator chooses units or explicitly accepts the
file's `$INSUNITS`. Grouping is by inserted block. Loose entities, unmapped
layers, missing/open/multiple perimeters, arcs (bulges), transformed or repeated
inserts, missing blocks and duplicate names block import until resolved.
