# Draft language v0.1 (SPIKE-001)

Status: `AI_IMPLEMENTED_PENDING_HUMAN_REVIEW`. Runtime: `crates/draft`
(`pattern_draft`). CLI: `pattern-kernel draft`.

A draft is a small, line-oriented program that turns body measurements into
pattern pieces the way a cutter drafts on paper: number points, measure from
them, join them, shape curves through them. The runtime is garment-neutral — it
knows no measurement names, constants or ease. All tailoring knowledge is in the
draft file, which a Pattern SME owns and signs off.

## Safety properties

- No loops, I/O, clock, randomness, user functions or code execution.
- Every name is assigned once and may only use names defined on earlier lines,
  so a draft is acyclic by construction.
- Dimension analysis: values are lengths (mm) or plain numbers. `seat / 4 + 4cm`
  is a length; `seat / 4 + 4` is refused. A number literal needs a unit (`mm`,
  `cm`) to be a length.
- Only IEEE-754 `+ - * / sqrt` are used, so results are bit-identical on every
  platform. Comparisons use the named `ToleranceProfile`.
- Inputs are strict: every declared measurement and parameter must be supplied,
  nothing undeclared is accepted, values are never echoed in errors.
- Parameters have **no defaults**; a draft declares the allowed range and each
  run must choose a value.
- Budgets: 256 KiB source, 4,000 lines, 400 bytes per line, expression depth 32,
  coordinates within the profile's coordinate budget.
- Only `status internal_prototype` is accepted until the Phase 2 pack approval
  path exists; every output carries the production-blocking restriction label.

## Statements

```
draft <name> version <n>          # first statement
garment <family>                  # free code, e.g. trouser
status internal_prototype
source "<citation>"               # repeatable; copied into piece annotations

input <name> [range <len>..<len>] # measurement, mm in the inputs file
param <name> range <len>..<len>   # per-case choice, no default
let <name> = <expr>

point <name> = <construction>

piece <code> "<display name>" quantity <n> mirror none|pair|on_fold
  line A B
  curve A B [C ...] [start <dir>] [end <dir>]
  internal <code> A B             # internal production line
  dart <code> A B [width <len>]   # dart centre line; without a width it is flagged SME_REQUIRED
  notch <code> A                  # A must be on the outline
  mark <code> A forward|back <len> # notch at a distance along the sewing line from A
  allowance A B <len> included|added
  grain A B fixed|allow_180
end

measure <code> <piece> A B        # length along the outline from A to B
```

The outline edges must chain end-to-start and close. Orientation is detected.

### Seam allowances (ADR-0003)

`allowance A B w included|added` applies to the outline edges from A to B in
outline order. If a piece declares any allowance, **every** edge must have
exactly one (write `0mm` where there is none) — there are no defaults.

- `included` — the drafted line is the **cutting** line (e.g. methods that
  include seam allowance in the draft). The sewing line is computed `w` inside
  it; the cutting line stays where it was drafted.
- `added` — the drafted line is the **sewing** line (e.g. a hem fold line); `w`
  is added outside for cutting.

The stored perimeter is always the sewing line; the cutting line is derived.
Where the allowance changes, the edges must meet at a corner (a change across a
smooth join is refused). Curved edges are offset within the tolerance profile's
flattening deviation; the report states the largest fitting error.
Sub-points created by the offset are named `<point>_s<n>`.

## Constructions

| Construction | Result |
|---|---|
| `origin` | (0, 0) |
| `A up\|down\|left\|right d` | A offset along an axis (x right, y up) |
| `along A B d` | from A towards B by d |
| `extend A B d` | beyond B on line A→B by d |
| `midpoint A B` | midpoint |
| `bisector A V B d` | from V along the bisector of angle A-V-B by d |
| `intersect A B C D` | lines AB and CD (refused if parallel) |
| `xy A B` | (A.x, B.y) — "square across/down" |
| `circle_line C r A B` | on line A→B at distance r from C, farthest along A→B |
| `normal A B P d` | from P, perpendicular to A→B on its left (counter-clockwise), by d |

## Expressions

`+ - * /`, parentheses, unary minus, names, `dist(A, B)`, `min(a, b)`, `max(a, b)`,
literals with optional `mm`/`cm`.

## Curves

`curve A B C …` is a chain of cubic Béziers through the named points. Interior
tangents follow the chord between neighbouring points; `start`/`end` set the
travel direction at the ends (`up`, `down`, `left`, `right`, `along A B`,
`toward A`). A free end reflects the neighbouring tangent about the end chord.
This approximates a cutter's "shape" instruction (assumption A-0009).

## Inputs file

```json
{"schema_version": "pattern-draft-inputs/0.1",
 "measurements_mm": {"seat": 920},
 "params_mm": {"back_fork_extension": 57.5}}
```

## Relation to the Phase 2 v2 backlog

This spike is reconciled into P2V2-021 (units), P2V2-022 (safe expression AST),
P2V2-023 (recipe DAG) and P2V2-026 (semantic command adapter) when that backlog
starts; drafts then ship inside signed Garment Intelligence Packs (D-0020).
