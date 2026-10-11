/**
 * CAD workspace (P1-041..P1-043): toolbar, tools, canvas, inspector, prompt rail.
 * Every control maps to a registry command ID; pointer intents and typed deltas
 * go to the Rust editor session; the UI never computes or owns geometry.
 */
import {
  availability,
  COMMANDS_BY_ID,
  type CommandContext,
  type CommandId,
  type InvocationSource,
} from "@pattern-cad/command-registry";
import { useCallback, useEffect, useState } from "react";
import { CadCanvas, type CanvasPointer } from "./CadCanvas.tsx";
import { scale, type Pt } from "./camera.ts";
import { EDITOR_STATE_EVENT, PICK_APERTURE_PX, type EditorState, type Inspector } from "./editor.ts";
import { InspectorPanel } from "./InspectorPanel.tsx";
import type { CadKernel } from "./kernel.ts";

export function CommandButton({
  id,
  ctx,
  run,
  pressed,
}: {
  id: CommandId;
  ctx: CommandContext;
  run: (id: CommandId, s: InvocationSource) => void;
  pressed?: boolean;
}) {
  const def = COMMANDS_BY_ID.get(id)!;
  const a = availability(def, ctx);
  return (
    <button
      type="button"
      data-command-id={id}
      aria-disabled={!a.enabled}
      aria-pressed={pressed}
      title={a.enabled ? def.description : a.reason}
      onClick={() => run(id, "button")}
    >
      {def.title}
    </button>
  );
}

const fmt = (p: Pt | null) => (p === null ? "—" : `X ${p[0].toFixed(2)} mm · Y ${p[1].toFixed(2)} mm`);

/** Parse "dx, dy" in millimetres; null when incomplete or not finite. */
export function parseDelta(text: string): Pt | null {
  const parts = text.split(/[,;\s]+/).filter((p) => p.length > 0);
  if (parts.length !== 2) return null;
  const [dx, dy] = parts.map(Number) as [number, number];
  return Number.isFinite(dx) && Number.isFinite(dy) ? [dx, dy] : null;
}

export function Workspace({
  ctx,
  run,
  kernel,
}: {
  ctx: CommandContext;
  run: (id: CommandId, s: InvocationSource) => void;
  kernel: CadKernel | undefined;
}) {
  const editor = kernel?.editor;
  const [status, setStatus] = useState<{ zoom: string; cursor: Pt | null; deviationMm: number | null }>({
    zoom: "100%",
    cursor: null,
    deviationMm: null,
  });
  const [state, setState] = useState<EditorState | null>(null);
  const [inspector, setInspector] = useState<Inspector | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [delta, setDelta] = useState("");
  const onStatus = useCallback((s: typeof status) => setStatus(s), []);

  const apply = useCallback(
    (p: Promise<EditorState>) =>
      p.then(
        (s) => {
          setState(s);
          setError(null);
          window.dispatchEvent(new CustomEvent(EDITOR_STATE_EVENT, { detail: s }));
        },
        (e: unknown) => setError(typeof e === "object" && e !== null && "detail" in e ? String(e.detail) : String(e)),
      ),
    [],
  );

  useEffect(() => {
    if (editor !== undefined) void apply(editor.state());
  }, [editor, apply]);

  // Commands dispatched elsewhere (palette, shortcuts) report kernel state here.
  useEffect(() => {
    const on = (e: Event) => setState((e as CustomEvent<EditorState>).detail);
    window.addEventListener(EDITOR_STATE_EVENT, on);
    return () => window.removeEventListener(EDITOR_STATE_EVENT, on);
  }, []);

  const selectionKey = JSON.stringify(state?.selection ?? null) + String(state?.document_version ?? 0);
  useEffect(() => {
    if (editor === undefined) return;
    editor.inspector().then(setInspector, () => setInspector(null));
  }, [editor, selectionKey]);

  const toolActive = state?.tool.tool === "move_anchor";
  const aperture = (p: CanvasPointer) => PICK_APERTURE_PX / scale(p.viewport);

  const onDown = (p: CanvasPointer) => {
    if (editor === undefined || p.button !== 0) return;
    void apply(editor.pointer(toolActive ? "down" : "select", p.model, aperture(p)));
  };
  const onMove = (p: CanvasPointer) => {
    if (editor === undefined || !toolActive || state?.tool.phase === "idle") return;
    void apply(editor.pointer("move", p.model, aperture(p)));
  };
  const onToolKey = (k: "accept" | "cancel") => {
    if (editor === undefined || !toolActive) return;
    void apply(k === "accept" ? editor.accept() : editor.cancel());
    setDelta("");
  };

  const sel = state?.selection;
  const preview = state?.tool.preview;
  const mode = state?.selection_mode;
  const toolCtx: CommandContext = { ...ctx, hasSelection: ctx.hasSelection || sel !== undefined };

  return (
    <div className="workspace">
      <div className="ws-top" role="toolbar" aria-label="Project commands">
        {(["history.undo", "history.redo", "project.save", "validation.run", "view.zoom", "view.fit_piece"] as const).map((id) => (
          <CommandButton key={id} id={id} ctx={toolCtx} run={run} />
        ))}
        {state?.synthetic === true && <span className="pill warn">SYNTHETIC — not for production</span>}
      </div>
      <nav className="ws-left" aria-label="Tools">
        <CommandButton id="selection.piece" ctx={toolCtx} run={run} pressed={mode === "piece"} />
        <CommandButton id="selection.segment" ctx={toolCtx} run={run} pressed={mode === "segment"} />
        <CommandButton id="selection.anchor" ctx={toolCtx} run={run} pressed={mode === "anchor"} />
        <CommandButton id="anchor.move" ctx={toolCtx} run={run} pressed={toolActive} />
        <CommandButton id="measure.distance" ctx={toolCtx} run={run} />
      </nav>
      <section className="ws-canvas" aria-label="Model-space canvas">
        {kernel === undefined ? (
          <p>No kernel is available in this browser session; open the project in the desktop app.</p>
        ) : (
          <CadCanvas
            kernel={kernel}
            onStatus={onStatus}
            onPointerDown={onDown}
            onPointerMove={onMove}
            onToolKey={onToolKey}
            documentVersion={state?.document_version ?? 0}
            focusPieceId={sel?.piece_id}
            highlight={{
              pieceId: sel?.kind === "piece" ? sel.piece_id : undefined,
              segmentId: sel?.kind === "segment" ? sel.segment_id : undefined,
              anchorId: sel?.kind === "anchor" ? sel.anchor_id : undefined,
              preview: preview?.piece,
              snapAt: preview?.snap?.point,
            }}
          />
        )}
      </section>
      <aside className="ws-right" aria-label="Inspector">
        <h3>Inspector</h3>
        <InspectorPanel data={inspector} editable={editor !== undefined} />
      </aside>
      <div className="ws-bottom" aria-label="Prompt rail">
        <p className="prompt" data-testid="prompt">
          {editor === undefined ? "Viewing only: selection and editing need the desktop kernel." : (state?.tool.prompt ?? "Choose a tool.")}
        </p>
        {toolActive && state?.tool.phase !== "idle" && (
          <label className="delta">
            Delta (dx, dy mm){" "}
            <input
              aria-label="Delta in millimetres"
              value={delta}
              onChange={(e) => {
                setDelta(e.target.value);
                const d = parseDelta(e.target.value);
                if (d !== null && editor !== undefined) void apply(editor.typeDelta(d[0], d[1]));
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") onToolKey("accept");
                if (e.key === "Escape") onToolKey("cancel");
              }}
            />
          </label>
        )}
        {preview !== undefined && (
          <p data-testid="preview">
            Δ {preview.delta[0].toFixed(3)}, {preview.delta[1].toFixed(3)} mm
            {preview.snap !== undefined && <> · snap: {preview.snap.kind.replace("_", " ")}</>}
            {preview.blocked !== undefined && <strong className="blocked"> · Cannot accept: {preview.blocked}</strong>}
            {preview.warnings.length > 0 && <> · {preview.warnings.length} validation warning(s)</>}
          </p>
        )}
        {error !== null && <p role="alert">{error}</p>}
        <p className="status-line">
          <span data-testid="zoom">Zoom {status.zoom}</span> · <span data-testid="cursor">{fmt(status.cursor)}</span> · Units: mm ·
          Tolerance profile: SYNTHETIC_DEV v1
          {status.deviationMm !== null && <> · Display tolerance {status.deviationMm.toPrecision(2)} mm</>}
        </p>
      </div>
    </div>
  );
}
