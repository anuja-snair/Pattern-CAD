/** Canvas 2D painter for a kernel display list. Applies the camera matrix only. */
import { matrix, type Viewport } from "./camera.ts";
import type { DisplayList } from "./displayList.ts";

export interface Palette {
  readonly perimeter: string;
  readonly internal: string;
  readonly construction: string;
  readonly anchor: string;
  readonly feature: string;
  readonly grain: string;
  readonly selected: string;
}

export const LIGHT: Palette = {
  perimeter: "#1d2433",
  internal: "#3d5a99",
  construction: "#8a93a6",
  anchor: "#1d2433",
  feature: "#a3412b",
  grain: "#2f7d5b",
  selected: "#d97706",
};

export interface Highlight {
  readonly pieceId?: string;
  readonly segmentId?: string;
  readonly anchorId?: string;
}

type Ctx = Pick<
  CanvasRenderingContext2D,
  | "setTransform"
  | "clearRect"
  | "beginPath"
  | "moveTo"
  | "lineTo"
  | "stroke"
  | "fillRect"
  | "arc"
  | "fill"
  | "setLineDash"
  | "save"
  | "restore"
  | "closePath"
> & { lineWidth: number; strokeStyle: string | CanvasGradient | CanvasPattern; fillStyle: string | CanvasGradient | CanvasPattern };

export function draw(ctx: Ctx, list: DisplayList, v: Viewport, dpr: number, hi: Highlight = {}, pal: Palette = LIGHT): void {
  const [a, b, c, d, e, f] = matrix(v);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, v.width_px, v.height_px);
  // Model → device pixels. Line widths are set in screen pixels by dividing by scale.
  ctx.setTransform(a * dpr, b * dpr, c * dpr, d * dpr, e * dpr, f * dpr);
  const px = 1 / a; // one CSS pixel in model millimetres
  for (const piece of list.pieces) {
    const pieceHi = hi.pieceId === piece.piece_id;
    for (const s of piece.segments) {
      const segHi = hi.segmentId === s.segment_id;
      ctx.beginPath();
      s.points.forEach((p, i) => (i === 0 ? ctx.moveTo(p[0], p[1]) : ctx.lineTo(p[0], p[1])));
      ctx.setLineDash(s.role === "construction" ? [4 * px, 3 * px] : s.role === "internal" ? [8 * px, 3 * px] : []);
      ctx.lineWidth = (s.on_perimeter ? 1.5 : 1) * (segHi || pieceHi ? 2 : 1) * px;
      ctx.strokeStyle = segHi || pieceHi ? pal.selected : pal[s.role];
      ctx.stroke();
    }
    ctx.setLineDash([]);
    // Grain line.
    ctx.beginPath();
    ctx.moveTo(piece.grain[0][0], piece.grain[0][1]);
    ctx.lineTo(piece.grain[1][0], piece.grain[1][1]);
    ctx.lineWidth = px;
    ctx.strokeStyle = pal.grain;
    ctx.stroke();
    for (const an of piece.anchors) {
      const r = (hi.anchorId === an.anchor_id ? 4 : 2.5) * px;
      ctx.fillStyle = hi.anchorId === an.anchor_id ? pal.selected : pal.anchor;
      ctx.fillRect(an.at[0] - r, an.at[1] - r, 2 * r, 2 * r);
    }
    for (const ft of piece.features) {
      ctx.beginPath();
      ctx.arc(ft.at[0], ft.at[1], 3 * px, 0, Math.PI * 2);
      ctx.fillStyle = pal.feature;
      ctx.fill();
    }
  }
}
