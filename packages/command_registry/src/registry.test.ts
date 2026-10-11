import { describe, expect, it } from "vitest";
import {
  availability,
  buildProfile,
  COMMAND_IDS,
  CommandDispatcher,
  DEFAULT_PROFILE,
  detectShortcutConflicts,
  normaliseShortcut,
  PERMISSION_IDS,
  PHASE1_COMMANDS,
  shortcutFromEvent,
  ShortcutError,
  type CommandContext,
  type CommandInvocation,
} from "./index.ts";

const full: CommandContext = {
  permissions: new Set(PERMISSION_IDS),
  projectOpen: true,
  canUndo: true,
  canRedo: true,
  hasSelection: true,
  runningJob: true,
  offline: false,
  dirty: true,
};

describe("command catalogue", () => {
  it("contains exactly the 18 Phase 1 command IDs, each defined once", () => {
    expect(COMMAND_IDS).toHaveLength(18);
    expect(PHASE1_COMMANDS.map((c) => c.id)).toEqual([...COMMAND_IDS]);
  });

  it("never lets view or selection commands claim a domain effect", () => {
    for (const c of PHASE1_COMMANDS) {
      if (c.group === "view") expect(c.effect).toBe("view");
      if (c.group === "selection") expect(c.effect).toBe("selection");
    }
  });
});

describe("availability", () => {
  it("enables everything with full context", () => {
    for (const c of PHASE1_COMMANDS) expect(availability(c, full).enabled).toBe(true);
  });

  it("gives a reason for every disabled command", () => {
    const empty: CommandContext = {
      permissions: new Set(),
      projectOpen: false,
      canUndo: false,
      canRedo: false,
      hasSelection: false,
      runningJob: false,
      offline: true,
      dirty: false,
    };
    for (const c of PHASE1_COMMANDS) {
      const a = availability(c, empty);
      if (!a.enabled) expect(a.reason.length).toBeGreaterThan(5);
    }
    const undo = PHASE1_COMMANDS.find((c) => c.id === "history.undo")!;
    expect(availability(undo, empty)).toEqual({ enabled: false, reason: "Open a project first." });
  });

  it("explains missing permissions", () => {
    const ctx = { ...full, permissions: new Set<never>() };
    const move = PHASE1_COMMANDS.find((c) => c.id === "anchor.move")!;
    const a = availability(move, ctx);
    expect(a.enabled).toBe(false);
    if (!a.enabled) expect(a.reason).toContain("pattern.edit");
  });
});

describe("shortcuts", () => {
  it("normalises modifier order and aliases", () => {
    expect(normaliseShortcut("Shift+Cmd+Z")).toBe("mod+shift+z");
    expect(normaliseShortcut("control+alt+x")).toBe("ctrl+alt+x");
    expect(() => normaliseShortcut("shift")).toThrow(ShortcutError);
    expect(() => normaliseShortcut("a+b")).toThrow(ShortcutError);
  });

  it("detects conflicts after normalisation", () => {
    const conflicts = detectShortcutConflicts([
      ["mod+shift+z", "history.redo"],
      ["Shift+Mod+Z", "anchor.move"],
    ]);
    expect(conflicts).toEqual([{ shortcut: "mod+shift+z", commands: ["history.redo", "anchor.move"] }]);
  });

  it("rejects unknown command IDs and conflicting profiles", () => {
    expect(() => buildProfile("x", "x", [["k", "geometry.invent_curve"]])).toThrow(/Unknown command/);
    expect(() =>
      buildProfile("x", "x", [
        ["mod+s", "project.save"],
        ["Cmd+S", "project.open"],
      ]),
    ).toThrow(/bound to/);
  });

  it("maps platform events to the same canonical shortcut", () => {
    const mac = shortcutFromEvent({ key: "z", metaKey: true, ctrlKey: false, altKey: false, shiftKey: true }, true);
    const win = shortcutFromEvent({ key: "Z", metaKey: false, ctrlKey: true, altKey: false, shiftKey: true }, false);
    expect(mac).toBe("mod+shift+z");
    expect(win).toBe(mac);
    expect(DEFAULT_PROFILE.bindings[mac]).toBe("history.redo");
  });
});

describe("dispatcher", () => {
  it("emits identical payloads for every source", () => {
    const seen: CommandInvocation[] = [];
    const d = new CommandDispatcher((i) => seen.push(i));
    for (const source of ["button", "shortcut", "palette", "menu"] as const) {
      expect(d.dispatch("history.undo", full, source).ok).toBe(true);
    }
    expect(new Set(seen.map((s) => JSON.stringify(s))).size).toBe(1);
  });

  it("does not reach the sink when disabled", () => {
    const seen: CommandInvocation[] = [];
    const d = new CommandDispatcher((i) => seen.push(i));
    const r = d.dispatch("history.undo", { ...full, canUndo: false }, "button");
    expect(r).toEqual({ ok: false, reason: "Nothing to undo." });
    expect(seen).toHaveLength(0);
  });
});
