"""Pattern CAD AI orchestrator (Module 3).

Boundaries (M3-001, MOI): the AI converts intent into *draft* structured inputs
and proposes plans that reference approved, retrieved IDs only. It never
produces coordinates, formulas or code, never invents rule/block IDs, and never
approves anything — output status is at most ``validated``.
"""

__version__ = "0.1.0"
