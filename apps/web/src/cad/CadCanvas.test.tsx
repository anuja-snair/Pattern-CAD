import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CadCanvas, VIEW_EVENT } from "./CadCanvas.tsx";
import { draw } from "./draw.ts";
import { fixtureKernel, prototypeDraftKernel, type CadKernel } from "./kernel.ts";
import { newViewport } from "./camera.ts";

function canvas() {
  return screen.getByRole("img", { name: /Pattern canvas/ }) as HTMLCanvasElement;
}
const zoom = () => Number(canvas().dataset.zoom);

afterEach(cleanup);

describe("CadCanvas", () => {
  it("loads the kernel projection, fits it and zooms with keys and wheel", async () => {
    render(<CadCanvas kernel={fixtureKernel()} initialSize={[1000, 700]} />);
    await waitFor(() => expect(canvas().getAttribute("aria-label")).toMatch(/2 pieces/));
    await waitFor(() => expect(zoom()).not.toBe(1)); // fitted
    const fitted = zoom();
    fireEvent.keyDown(canvas(), { key: "+" });
    expect(zoom()).toBeCloseTo(fitted * 2, 12);
    fireEvent.keyDown(canvas(), { key: "1" });
    expect(zoom()).toBe(1);
    fireEvent.wheel(canvas(), { deltaY: -100, clientX: 10, clientY: 10 });
    expect(zoom()).toBeGreaterThan(1);
    fireEvent.keyDown(canvas(), { key: "0" });
    expect(zoom()).toBeCloseTo(fitted, 12);
  });

  it("applies view commands from the palette and refetches outside the valid range", async () => {
    const list = await fixtureKernel().displayList(1);
    const displayList = vi.fn((_z: number) => Promise.resolve(list));
    const kernel: CadKernel = { kind: "fixture", label: "test", displayList };
    render(<CadCanvas kernel={kernel} initialSize={[1000, 700]} />);
    await waitFor(() => expect(displayList).toHaveBeenCalled());
    await waitFor(() => expect(canvas().getAttribute("aria-label")).toMatch(/2 pieces/));
    act(() => {
      window.dispatchEvent(new CustomEvent(VIEW_EVENT, { detail: { commandId: "view.zoom", args: { zoom: 16 } } }));
    });
    expect(zoom()).toBe(16);
    await waitFor(() => expect(displayList).toHaveBeenLastCalledWith(16));
    act(() => {
      window.dispatchEvent(new CustomEvent(VIEW_EVENT, { detail: { commandId: "view.fit_piece", args: { pieceId: list.pieces[0]!.piece_id } } }));
    });
    expect(zoom()).toBeLessThan(16);
  });

  it("shows a projection failure instead of a blank canvas", async () => {
    const kernel: CadKernel = { kind: "desktop", label: "x", displayList: () => Promise.reject(new Error("kernel offline")) };
    render(<CadCanvas kernel={kernel} />);
    expect((await screen.findByRole("alert")).textContent).toContain("kernel offline");
  });

  it("paints with the camera matrix and no geometry arithmetic of its own", async () => {
    const list = await fixtureKernel().displayList(1);
    const calls: string[] = [];
    const ctx = new Proxy(
      { lineWidth: 0, strokeStyle: "", fillStyle: "" },
      {
        get(t, k: string) {
          if (k in t) return t[k as keyof typeof t];
          return (...args: unknown[]) => calls.push(`${k}(${args.length})`);
        },
        set(t, k: string, v) {
          (t as Record<string, unknown>)[k] = v;
          return true;
        },
      },
    );
    draw(ctx as never, list, newViewport(800, 600), 2);
    expect(calls.filter((c) => c.startsWith("setTransform"))).toHaveLength(2);
    const segs = list.pieces.reduce((n, p) => n + p.segments.length, 0);
    expect(calls.filter((c) => c === "stroke(0)").length).toBe(segs + list.pieces.length);
  });

  it("draws the kernel's cutting line, closed, when a piece carries seam allowances", async () => {
    const list = await prototypeDraftKernel().displayList(1);
    expect(list.pieces.every((p) => (p.cut_line?.length ?? 0) > 2)).toBe(true);
    const calls: string[] = [];
    const ctx = new Proxy(
      { lineWidth: 0, strokeStyle: "", fillStyle: "" },
      {
        get(t, k: string) {
          if (k in t) return t[k as keyof typeof t];
          return (...args: unknown[]) => calls.push(`${k}(${args.length})`);
        },
        set(t, k: string, v) {
          (t as Record<string, unknown>)[k] = v;
          return true;
        },
      },
    );
    draw(ctx as never, list, newViewport(800, 600), 2);
    expect(calls.filter((c) => c === "closePath(0)")).toHaveLength(list.pieces.length);
    const segs = list.pieces.reduce((n, p) => n + p.segments.length, 0);
    // Segments + grain + cutting line per piece.
    expect(calls.filter((c) => c === "stroke(0)").length).toBe(segs + 2 * list.pieces.length);
  });
});
