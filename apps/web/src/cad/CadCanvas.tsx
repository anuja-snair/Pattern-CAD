/**
 * Model-space CAD canvas (P1-041). Renders kernel display lists; owns only the
 * camera. Wheel zooms about the pointer, middle-drag (or Space+drag) pans,
 * keyboard: + / − zoom, arrows pan, 0 fit all, 1 = 100 %, F fit piece.
 * View commands from the palette/shortcuts arrive as `pattern-cad:view` events.
 */
import { useCallback, useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type WheelEvent } from "react";
import { fit, newViewport, panPx, resized, toModel, withZoom, zoomAt, zoomPercent, type Bounds, type Pt, type Viewport } from "./camera.ts";
import type { DisplayList } from "./displayList.ts";
import { draw, type Highlight } from "./draw.ts";
import type { CadKernel } from "./kernel.ts";

export const VIEW_EVENT = "pattern-cad:view";
export interface ViewEventDetail {
  readonly commandId: "view.pan" | "view.zoom" | "view.fit_piece";
  readonly args: Readonly<Record<string, unknown>>;
}

const FIT_MARGIN_PX = 24;
const PAN_STEP_PX = 48;

export interface CanvasPointer {
  readonly screen: Pt;
  readonly model: Pt;
  readonly viewport: Viewport;
  readonly button: number;
  readonly shift: boolean;
}

export interface CadCanvasProps {
  readonly kernel: CadKernel;
  readonly highlight?: Highlight;
  /** Piece used by `view.fit_piece`; falls back to all pieces. */
  readonly focusPieceId?: string | undefined;
  readonly onPointerDown?: (p: CanvasPointer) => void;
  readonly onPointerMove?: (p: CanvasPointer) => void;
  readonly onStatus?: (s: { zoom: string; cursor: Pt | null; deviationMm: number | null }) => void;
  readonly initialSize?: readonly [number, number];
  /** Changes whenever the document changes; forces a fresh projection. */
  readonly documentVersion?: number;
  /** Keyboard for the active tool (Enter accepts, Escape cancels). */
  readonly onToolKey?: (key: "accept" | "cancel") => void;
}

function boundsOf(list: DisplayList, pieceId?: string): Bounds | undefined {
  if (pieceId !== undefined) {
    const p = list.pieces.find((x) => x.piece_id === pieceId);
    if (p !== undefined) return p.bounds;
  }
  return list.bounds;
}

export function CadCanvas({
  kernel,
  highlight,
  focusPieceId,
  onPointerDown,
  onPointerMove,
  onStatus,
  initialSize,
  documentVersion = 0,
  onToolKey,
}: CadCanvasProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [viewport, setViewport] = useState<Viewport>(() => newViewport(...(initialSize ?? [800, 600])));
  const [list, setList] = useState<DisplayList | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [cursor, setCursor] = useState<Pt | null>(null);
  const fitted = useRef(false);
  const drag = useRef<{ x: number; y: number } | null>(null);
  const space = useRef(false);
  const requested = useRef<{ zoom: number; version: number } | null>(null);

  // Fetch a projection; refetch when zoom leaves the list's valid range or the document changes.
  useEffect(() => {
    const z = viewport.zoom;
    const fresh = requested.current !== null && requested.current.version === documentVersion;
    if (fresh && list !== null && z >= list.valid_zoom_range[0] && z <= list.valid_zoom_range[1]) return;
    if (fresh && list === null) return; // first request still in flight
    requested.current = { zoom: z, version: documentVersion };
    kernel.displayList(z).then(
      (l) => {
        setList(l);
        setError(null);
      },
      (e: unknown) => setError(e instanceof Error ? e.message : "Projection failed."),
    );
  }, [kernel, viewport.zoom, list, documentVersion]);

  // First projection: fit everything.
  useEffect(() => {
    if (list !== null && !fitted.current && list.bounds !== undefined) {
      fitted.current = true;
      setViewport((v) => fit(v, list.bounds!, FIT_MARGIN_PX));
    }
  }, [list]);

  // Track element size.
  useEffect(() => {
    const el = canvasRef.current;
    if (el === null || typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(([entry]) => {
      if (entry === undefined) return;
      const { width, height } = entry.contentRect;
      if (width > 0 && height > 0) setViewport((v) => resized(v, width, height));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // Paint.
  useEffect(() => {
    const el = canvasRef.current;
    if (el === null || list === null) return;
    const dpr = typeof window === "undefined" ? 1 : window.devicePixelRatio || 1;
    el.width = Math.round(viewport.width_px * dpr);
    el.height = Math.round(viewport.height_px * dpr);
    const ctx = el.getContext?.("2d") ?? null;
    if (ctx !== null) draw(ctx, list, viewport, dpr, highlight ?? {});
  }, [list, viewport, highlight]);

  useEffect(() => {
    onStatus?.({ zoom: zoomPercent(viewport), cursor, deviationMm: list?.flatten_deviation_mm ?? null });
  }, [viewport, cursor, list, onStatus]);

  const fitTo = useCallback(
    (pieceId?: string) => {
      if (list === null) return;
      const b = boundsOf(list, pieceId);
      if (b !== undefined) setViewport((v) => fit(v, b, FIT_MARGIN_PX));
    },
    [list],
  );

  const centre = (v: Viewport): Pt => [v.width_px / 2, v.height_px / 2];

  // Commands from palette / shortcuts / toolbar.
  useEffect(() => {
    const onView = (e: Event) => {
      const { commandId, args } = (e as CustomEvent<ViewEventDetail>).detail;
      if (commandId === "view.fit_piece") fitTo((args.pieceId as string | undefined) ?? focusPieceId);
      else if (commandId === "view.zoom") {
        setViewport((v) =>
          typeof args.zoom === "number" ? withZoom(v, args.zoom) : zoomAt(v, typeof args.factor === "number" ? args.factor : 2, centre(v)),
        );
      } else if (commandId === "view.pan") {
        setViewport((v) => panPx(v, typeof args.dx === "number" ? args.dx : 0, typeof args.dy === "number" ? args.dy : 0));
      }
    };
    window.addEventListener(VIEW_EVENT, onView);
    return () => window.removeEventListener(VIEW_EVENT, onView);
  }, [fitTo, focusPieceId]);

  const local = (e: { clientX: number; clientY: number }): Pt => {
    const r = canvasRef.current?.getBoundingClientRect();
    return [e.clientX - (r?.left ?? 0), e.clientY - (r?.top ?? 0)];
  };

  const pointer = (e: PointerEvent<HTMLCanvasElement>): CanvasPointer => {
    const screen = local(e);
    return { screen, model: toModel(viewport, screen), viewport, button: e.button, shift: e.shiftKey };
  };

  const onWheel = (e: WheelEvent<HTMLCanvasElement>) => {
    e.preventDefault();
    const at = local(e);
    setViewport((v) => zoomAt(v, Math.exp(-e.deltaY * 0.0015), at));
  };

  const onDown = (e: PointerEvent<HTMLCanvasElement>) => {
    canvasRef.current?.focus();
    if (e.button === 1 || (e.button === 0 && space.current)) {
      drag.current = { x: e.clientX, y: e.clientY };
      canvasRef.current?.setPointerCapture?.(e.pointerId);
      return;
    }
    onPointerDown?.(pointer(e));
  };

  const onMove = (e: PointerEvent<HTMLCanvasElement>) => {
    const p = pointer(e);
    setCursor(p.model);
    if (drag.current !== null) {
      const dx = e.clientX - drag.current.x;
      const dy = e.clientY - drag.current.y;
      drag.current = { x: e.clientX, y: e.clientY };
      setViewport((v) => panPx(v, dx, dy));
      return;
    }
    onPointerMove?.(p);
  };

  const onKey = (e: KeyboardEvent<HTMLCanvasElement>) => {
    const k = e.key;
    let handled = true;
    if (k === "+" || k === "=") setViewport((v) => zoomAt(v, 2, centre(v)));
    else if (k === "-" || k === "_") setViewport((v) => zoomAt(v, 0.5, centre(v)));
    else if (k === "ArrowLeft") setViewport((v) => panPx(v, PAN_STEP_PX, 0));
    else if (k === "ArrowRight") setViewport((v) => panPx(v, -PAN_STEP_PX, 0));
    else if (k === "ArrowUp") setViewport((v) => panPx(v, 0, PAN_STEP_PX));
    else if (k === "ArrowDown") setViewport((v) => panPx(v, 0, -PAN_STEP_PX));
    else if (k === "0") fitTo();
    else if (k === "1") setViewport((v) => withZoom(v, 1));
    else if (k === " ") space.current = true;
    else if (k === "Enter" && onToolKey !== undefined) onToolKey("accept");
    else if (k === "Escape" && onToolKey !== undefined) onToolKey("cancel");
    else handled = false;
    if (handled) e.preventDefault();
  };

  return (
    <div className="cad-canvas-wrap">
      <canvas
        ref={canvasRef}
        className="cad-canvas"
        tabIndex={0}
        role="img"
        aria-label={`Pattern canvas, zoom ${zoomPercent(viewport)}${list === null ? ", loading" : `, ${list.pieces.length} pieces`}`}
        data-zoom={viewport.zoom}
        data-centre={`${viewport.centre_x_mm},${viewport.centre_y_mm}`}
        onWheel={onWheel}
        onPointerDown={onDown}
        onPointerMove={onMove}
        onPointerUp={() => (drag.current = null)}
        onPointerLeave={() => setCursor(null)}
        onKeyDown={onKey}
        onKeyUp={(e) => {
          if (e.key === " ") space.current = false;
        }}
      />
      {error !== null && (
        <p role="alert" className="cad-error">
          Projection unavailable: {error}
        </p>
      )}
      <p className="cad-source">{kernel.label}</p>
    </div>
  );
}
