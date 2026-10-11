/**
 * Viewport camera — a mirror of `pattern_view::Viewport` (crates/view/src/camera.rs).
 *
 * This is screen↔model *camera* math only (an affine transform), not pattern
 * geometry: flattening, picking, snapping and every CGDM computation stay in
 * the Rust kernel (FND-090). `camera.test.ts` replays the golden file generated
 * by the Rust crate so the two definitions cannot drift (D-0014).
 */

export const PX_PER_MM_AT_100 = 96 / 25.4;
export const MIN_ZOOM = 0.01;
export const MAX_ZOOM = 64;
export const MAX_CENTRE_MM = 1e5;

export interface Viewport {
  readonly centre_x_mm: number;
  readonly centre_y_mm: number;
  readonly zoom: number;
  readonly width_px: number;
  readonly height_px: number;
}

export type Pt = readonly [number, number];
export type Affine = readonly [number, number, number, number, number, number];
export type Bounds = readonly [number, number, number, number];

const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi);

function assertFinite(...vals: number[]): void {
  if (!vals.every(Number.isFinite)) throw new RangeError("non-finite input");
}

export function newViewport(width_px: number, height_px: number): Viewport {
  assertFinite(width_px, height_px);
  if (width_px <= 0 || height_px <= 0) throw new RangeError("viewport size must be positive");
  return { centre_x_mm: 0, centre_y_mm: 0, zoom: 1, width_px, height_px };
}

export const scale = (v: Viewport): number => v.zoom * PX_PER_MM_AT_100;

export function matrix(v: Viewport): Affine {
  const s = scale(v);
  return [s, 0, 0, -s, v.width_px / 2 - s * v.centre_x_mm, v.height_px / 2 + s * v.centre_y_mm];
}

export function toScreen(v: Viewport, p: Pt): Pt {
  const m = matrix(v);
  return [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
}

export function toModel(v: Viewport, q: Pt): Pt {
  const s = scale(v);
  return [v.centre_x_mm + (q[0] - v.width_px / 2) / s, v.centre_y_mm - (q[1] - v.height_px / 2) / s];
}

function clampCentre(v: Viewport): Viewport {
  return {
    ...v,
    centre_x_mm: clamp(v.centre_x_mm, -MAX_CENTRE_MM, MAX_CENTRE_MM),
    centre_y_mm: clamp(v.centre_y_mm, -MAX_CENTRE_MM, MAX_CENTRE_MM),
  };
}

export function panPx(v: Viewport, dx: number, dy: number): Viewport {
  assertFinite(dx, dy);
  const s = scale(v);
  return clampCentre({ ...v, centre_x_mm: v.centre_x_mm - dx / s, centre_y_mm: v.centre_y_mm + dy / s });
}

export function zoomAt(v: Viewport, factor: number, at: Pt): Viewport {
  assertFinite(factor, at[0], at[1]);
  if (factor <= 0) throw new RangeError("zoom factor must be positive");
  const zoom = clamp(v.zoom * factor, MIN_ZOOM, MAX_ZOOM);
  const anchor = toModel(v, at);
  const next = { ...v, zoom };
  const moved = toModel(next, at);
  return clampCentre({
    ...next,
    centre_x_mm: next.centre_x_mm + (anchor[0] - moved[0]),
    centre_y_mm: next.centre_y_mm + (anchor[1] - moved[1]),
  });
}

export function withZoom(v: Viewport, zoom: number): Viewport {
  assertFinite(zoom);
  return { ...v, zoom: clamp(zoom, MIN_ZOOM, MAX_ZOOM) };
}

export function resized(v: Viewport, width_px: number, height_px: number): Viewport {
  const fresh = newViewport(width_px, height_px);
  return { ...v, width_px: fresh.width_px, height_px: fresh.height_px };
}

export function fit(v: Viewport, b: Bounds, margin_px: number): Viewport {
  assertFinite(...b, margin_px);
  const w = b[2] - b[0];
  const h = b[3] - b[1];
  if (w < 0 || h < 0) throw new RangeError("nothing to fit");
  const availW = Math.max(v.width_px - 2 * margin_px, 1);
  const availH = Math.max(v.height_px - 2 * margin_px, 1);
  let zoom = v.zoom;
  if (!(w === 0 && h === 0)) {
    const sx = w > 0 ? availW / w : Infinity;
    const sy = h > 0 ? availH / h : Infinity;
    zoom = Math.min(sx, sy) / PX_PER_MM_AT_100;
  }
  return clampCentre({
    ...v,
    centre_x_mm: (b[0] + b[2]) / 2,
    centre_y_mm: (b[1] + b[3]) / 2,
    zoom: clamp(zoom, MIN_ZOOM, MAX_ZOOM),
  });
}

export const zoomPercent = (v: Viewport): string => `${Math.round(v.zoom * 1000) / 10}%`;
