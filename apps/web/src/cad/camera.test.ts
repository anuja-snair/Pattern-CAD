import { describe, expect, it } from "vitest";
import golden from "../../../../fixtures/view/viewport_golden.json";
import {
  fit,
  matrix,
  MAX_ZOOM,
  MIN_ZOOM,
  newViewport,
  panPx,
  PX_PER_MM_AT_100,
  resized,
  toModel,
  toScreen,
  withZoom,
  zoomAt,
  type Bounds,
  type Pt,
  type Viewport,
} from "./camera.ts";

const near = (a: number, b: number) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));

function expectViewport(got: Viewport, want: Record<string, unknown>) {
  for (const k of ["centre_x_mm", "centre_y_mm", "zoom", "width_px", "height_px"] as const) {
    expect(near(got[k], want[k] as number), `${k}: ${got[k]} vs ${String(want[k])}`).toBe(true);
  }
  matrix(got).forEach((m, i) => expect(near(m, (want.matrix as number[])[i]!)).toBe(true));
}

describe("camera mirrors the Rust kernel (fixtures/view/viewport_golden.json)", () => {
  it("shares constants", () => {
    expect(PX_PER_MM_AT_100).toBe(golden.px_per_mm_at_100);
    expect([MIN_ZOOM, MAX_ZOOM]).toEqual([golden.min_zoom, golden.max_zoom]);
  });

  it("replays every golden step", () => {
    for (const c of golden.cases) {
      let v = newViewport(c.start.width_px, c.start.height_px);
      expectViewport(v, c.start);
      for (const step of c.steps) {
        const a = step.args as Record<string, unknown>;
        switch (step.op) {
          case "zoom_at":
            v = zoomAt(v, a.factor as number, a.at as Pt);
            break;
          case "pan_px":
            v = panPx(v, a.dx as number, a.dy as number);
            break;
          case "with_zoom":
            v = withZoom(v, a.zoom as number);
            break;
          case "fit":
            v = fit(v, a.bounds as Bounds, a.margin_px as number);
            break;
          case "resized":
            v = resized(v, a.width as number, a.height as number);
            break;
          default:
            throw new Error(`unknown op ${step.op}`);
        }
        expectViewport(v, step.result);
        const s = toScreen(v, step.to_screen.model as unknown as Pt);
        expect(near(s[0], step.to_screen.screen[0]!) && near(s[1], step.to_screen.screen[1]!)).toBe(true);
        const m = toModel(v, step.to_model.screen as unknown as Pt);
        expect(near(m[0], step.to_model.model[0]!) && near(m[1], step.to_model.model[1]!)).toBe(true);
      }
    }
  });

  it("keeps the point under the cursor at 100 %, 400 % and 1600 %", () => {
    let v = newViewport(1000, 700);
    const cursor: Pt = [731, 212];
    const under = toModel(v, cursor);
    for (const z of [1, 4, 16]) {
      v = zoomAt(v, z / v.zoom, cursor);
      const now = toModel(v, cursor);
      expect(near(now[0], under[0]) && near(now[1], under[1])).toBe(true);
    }
  });

  it("rejects non-finite input", () => {
    const v = newViewport(10, 10);
    expect(() => zoomAt(v, Number.NaN, [0, 0])).toThrow();
    expect(() => panPx(v, Infinity, 0)).toThrow();
    expect(() => newViewport(0, 1)).toThrow();
  });
});
