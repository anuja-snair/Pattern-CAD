# Clean-Room Policy

This policy records the clean-room restrictions for the Pattern CAD Platform v3.0
development, per the Revised Master Operating Instruction (MASTER_OPERATING_INSTRUCTION.md §13).

## Reference materials

Gerber and Optitex are interoperability references only.

## Prohibited actions

The following are forbidden:

- Decompile Gerber or Optitex executables.
- Inspect proprietary Gerber or Optitex DLLs.
- Reverse-engineer native Gerber or Optitex file formats.
- Copy Gerber or Optitex database schemas.
- Copy Gerber or Optitex UI assets, icons, or screen layouts.
- Copy protected Gerber or Optitex documentation text.
- Reproduce Gerber or Optitex trade dress.
- Claim native Gerber compatibility without evidence.

## Permitted actions

The following are permitted:

- User-observable workflows.
- Lawfully available documentation.
- Published DXF standards.
- Independently authored feature requirements.
- Black-box round-trip testing.
- Pattern-Master knowledge.
- Clean-room terminology and interface design.

## External references

Every external reference must be recorded in the rights register (future:
`docs/governance/RIGHTS_REGISTER.md`).

## Gerber 14.2 / Optitex 2022 round-trip testing

**Status: FUTURE EXTERNAL-ENVIRONMENT REQUIREMENT.**

Round-trip DXF testing against Gerber 14.2 and Optitex 2022 is a future
acceptance requirement. It has NOT been performed. It must NOT be described
as completed evidence. No Gerber 14.2 or Optitex 2022 test system is currently
available.

This requirement will be addressed when:
1. A licensed Gerber 14.2 test environment is available.
2. A licensed Optitex 2022 test environment is available.
3. The DXF export pipeline is complete (Phase 1 Sprint 5–6).
4. A qualified operator performs the round-trip and classifies every loss as
   exact, transformed, approximated, unsupported, or ambiguous.