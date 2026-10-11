import { PERMISSION_IDS, type CommandContext } from "@pattern-cad/command-registry";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { scale } from "./camera.ts";
import type { EditorBridge, EditorState, Inspector } from "./editor.ts";
import { fixtureKernel, type CadKernel } from "./kernel.ts";
import { parseDelta, Workspace } from "./Workspace.tsx";

afterEach(cleanup);

const ctx: CommandContext = {
  permissions: new Set(PERMISSION_IDS),
  projectOpen: true,
  canUndo: false,
  canRedo: false,
  hasSelection: false,
  runningJob: false,
  offline: false,
  dirty: false,
};

function base(over: Partial<EditorState> = {}): EditorState {
  return {
    revision_id: "r",
    document_version: 0,
    synthetic: true,
    can_undo: false,
    can_redo: false,
    dirty: false,
    selection_mode: "anchor",
    tool: { tool: "none", phase: "idle", prompt: "Choose a tool." },
    ...over,
  };
}

/** Scripted stand-in for the Rust editor session (UI wiring only). */
function fakeEditor() {
  let st = base();
  const inspector: Inspector = {
    kind: "anchor",
    piece_id: "p",
    anchor_id: "a",
    anchor_kind: "vertex",
    semantic_code: "waist_side",
    x_mm: 20,
    y_mm: 1000,
    connected_segments: ["s1", "s2"],
    findings: [],
  };
  const ed: EditorBridge & { calls: unknown[][] } = {
    calls: [],
    pointer: vi.fn(async (phase, at, ap) => {
      ed.calls.push(["pointer", phase, at, ap]);
      if (phase === "select") st = base({ selection: { kind: "anchor", piece_id: "p", anchor_id: "a" } });
      if (phase === "down") st = { ...st, tool: { tool: "move_anchor", phase: "picked", prompt: "Move the pointer…", anchor_id: "a" } };
      return st;
    }),
    typeDelta: vi.fn(async (dx, dy) => {
      ed.calls.push(["typeDelta", dx, dy]);
      const list = await fixtureKernel().displayList(1);
      st = {
        ...st,
        tool: {
          ...st.tool,
          phase: "previewing",
          preview: { target: [20 + dx, 1000 + dy], delta: [dx, dy], piece: list.pieces[0]!, warnings: [], ...(dx > 1e4 ? { blocked: "outside budget" } : {}) },
        },
      };
      return st;
    }),
    accept: vi.fn(async () => {
      ed.calls.push(["accept"]);
      st = base({ can_undo: true, dirty: true, document_version: 1, tool: { tool: "move_anchor", phase: "idle", prompt: "Move anchor: click an anchor to move." } });
      return st;
    }),
    cancel: vi.fn(async () => {
      ed.calls.push(["cancel"]);
      st = base({ tool: { tool: "move_anchor", phase: "idle", prompt: "Move anchor: click an anchor to move." } });
      return st;
    }),
    state: vi.fn(async () => st),
    inspector: vi.fn(async () => (st.selection === undefined ? null : inspector)),
  };
  return ed;
}

const canvas = () => screen.getByRole("img", { name: /Pattern canvas/ });

describe("Workspace", () => {
  it("is view-only without a kernel editor and says why", async () => {
    render(<Workspace ctx={ctx} run={() => {}} kernel={fixtureKernel()} />);
    expect(screen.getByTestId("prompt").textContent).toMatch(/desktop kernel/);
    expect(screen.getByText(/Selection needs the desktop kernel/)).toBeTruthy();
  });

  it("selects through the kernel with a zoom-independent 6 px aperture and shows the inspector", async () => {
    const ed = fakeEditor();
    const kernel: CadKernel = { ...fixtureKernel(), editor: ed };
    render(<Workspace ctx={ctx} run={() => {}} kernel={kernel} />);
    await waitFor(() => expect(Number(canvas().dataset.zoom)).not.toBe(1)); // fitted
    const zoom = Number(canvas().dataset.zoom);
    fireEvent.pointerDown(canvas(), { button: 0, clientX: 100, clientY: 100 });
    await waitFor(() => expect(ed.pointer).toHaveBeenCalled());
    const [, phase, , ap] = ed.calls[0] as [string, string, unknown, number];
    expect(phase).toBe("select");
    expect(ap).toBeCloseTo(6 / scale({ centre_x_mm: 0, centre_y_mm: 0, zoom, width_px: 1, height_px: 1 }), 12);
    expect(await screen.findByText("waist_side")).toBeTruthy();
  });

  it("move-anchor: pick, typed delta preview, Enter accepts; Escape cancels; blocked reason shown", async () => {
    const ed = fakeEditor();
    const kernel: CadKernel = { ...fixtureKernel(), editor: ed };
    render(<Workspace ctx={ctx} run={() => {}} kernel={kernel} />);
    await waitFor(() => expect(canvas().getAttribute("aria-label")).toMatch(/2 pieces/));
    await act(async () => {
      window.dispatchEvent(
        new CustomEvent("pattern-cad:editor-state", { detail: base({ tool: { tool: "move_anchor", phase: "idle", prompt: "Move anchor: click an anchor to move." } }) }),
      );
    });
    fireEvent.pointerDown(canvas(), { button: 0, clientX: 50, clientY: 60 });
    await waitFor(() => expect(screen.getByTestId("prompt").textContent).toMatch(/Move the pointer/));
    expect(ed.calls[0]![1]).toBe("down");
    const input = screen.getByLabelText("Delta in millimetres");
    fireEvent.change(input, { target: { value: "5, -2.5" } });
    await waitFor(() => expect(screen.getByTestId("preview").textContent).toMatch(/5\.000, -2\.500/));
    fireEvent.keyDown(input, { key: "Enter" });
    await waitFor(() => expect(ed.accept).toHaveBeenCalledTimes(1));
    fireEvent.pointerDown(canvas(), { button: 0, clientX: 50, clientY: 60 });
    await screen.findByLabelText("Delta in millimetres");
    fireEvent.change(screen.getByLabelText("Delta in millimetres"), { target: { value: "20000 0" } });
    expect((await screen.findByText(/Cannot accept: outside budget/)).textContent).toBeTruthy();
    fireEvent.keyDown(canvas(), { key: "Escape" });
    await waitFor(() => expect(ed.cancel).toHaveBeenCalledTimes(1));
  });

  it("parses typed deltas strictly", () => {
    expect(parseDelta("5, -2.5")).toEqual([5, -2.5]);
    expect(parseDelta("5 2")).toEqual([5, 2]);
    expect(parseDelta("5")).toBeNull();
    expect(parseDelta("5, x")).toBeNull();
    expect(parseDelta("1e400, 0")).toBeNull();
  });
});
