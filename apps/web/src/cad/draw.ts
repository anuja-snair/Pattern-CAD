/** Canvas 2D painter for a kernel display list. Applies the camera matrix only. */
import { matrix, type Viewport } from "./camera.ts";
import type { DisplayList, DisplayPiece } from "./displayList.ts";

export interface Palette {
  readonly perimeter: string;
  readonly cut: string;
  readonly internal: string;
  readonly construction: string;
  readonly anchor: string;
  readonly feature: string;
  readonly grain: string;
  readonly selected: string;
}

export const LIGHT: Palette = {
  perimeter: "#1d2433",
  cut: "#1d2433",
  internal: "#3d5a99",
  construction: "#8a93a6",
  anchor: "#1d2433",
  feature: "#a3412b",
  grain: "#2f7d5b",
  selected: "#d97706",
};

export interface Highlight {
  readonly pieceId?: string | undefined;
  readonly segmentId?: string | undefined;
  readonly anchorId?: string | undefined;
  /** Disposable kernel preview of the piece being edited (drawn dashed on top). */
  readonly preview?: DisplayPiece | undefined;
  readonly snapAt?: readonly [number, number] | undefined;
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
    const hasCut = piece.cut_line !== undefined && piece.cut_line.length > 2;
    if (hasCut) {
      // Cutting line solid; the sewing line (perimeter) is then drawn dashed.
      ctx.beginPath();
      piece.cut_line?.forEach((p, i) => (i === 0 ? ctx.moveTo(p[0], p[1]) : ctx.lineTo(p[0], p[1])));
      ctx.closePath();
      ctx.setLineDash([]);
      ctx.lineWidth = 1.5 * (pieceHi ? 2 : 1) * px;
      ctx.strokeStyle = pieceHi ? pal.selected : pal.cut;
      ctx.stroke();
    }
    for (const s of piece.segments) {
      const segHi = hi.segmentId === s.segment_id;
      ctx.beginPath();
      s.points.forEach((p, i) => (i === 0 ? ctx.moveTo(p[0], p[1]) : ctx.lineTo(p[0], p[1])));
      const sewDash = hasCut && s.on_perimeter ? [6 * px, 4 * px] : [];
      ctx.setLineDash(s.role === "construction" ? [4 * px, 3 * px] : s.role === "internal" ? [8 * px, 3 * px] : sewDash);
      ctx.lineWidth = (s.on_perimeter && !hasCut ? 1.5 : 1) * (segHi || pieceHi ? 2 : 1) * px;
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
  if (hi.preview !== undefined) {
    ctx.setLineDash([6 * px, 4 * px]);
    ctx.lineWidth = 1.5 * px;
    ctx.strokeStyle = pal.selected;
    for (const s of hi.preview.segments) {
      ctx.beginPath();
      s.points.forEach((p, i) => (i === 0 ? ctx.moveTo(p[0], p[1]) : ctx.lineTo(p[0], p[1])));
      ctx.stroke();
    }
    ctx.setLineDash([]);
  }
  if (hi.snapAt !== undefined) {
    ctx.beginPath();
    ctx.arc(hi.snapAt[0], hi.snapAt[1], 6 * px, 0, Math.PI * 2);
    ctx.lineWidth = 1.5 * px;
    ctx.strokeStyle = pal.selected;
    ctx.stroke();
  }
}
