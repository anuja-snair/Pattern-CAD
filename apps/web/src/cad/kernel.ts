/**
 * Where canvas projections come from. Desktop: the Rust kernel over Tauri IPC.
 * Browser: no kernel yet (WASM build is a later issue), so the demo uses the
 * Rust-generated golden projection of the synthetic mock trouser.
 */
import mockTrouser from "../../../../fixtures/view/mock_trouser_display_list.json";
import prototypeDraft from "../../../../fixtures/view/zarapkar_prototype_display_list.json";
import { isTauri } from "../nativeBridge.ts";
import { isDisplayList, type DisplayList } from "./displayList.ts";
import type { EditorBridge, EditorState, Inspector, PointerPhase } from "./editor.ts";
import type { InspectionReport, InterchangeBridge, RoundTripReport } from "../interchange/types.ts";

export interface CadKernel {
  readonly kind: "desktop" | "fixture";
  readonly label: string;
  displayList(zoom: number): Promise<DisplayList>;
  /** Present only when a Rust kernel can edit (desktop). */
  readonly editor?: EditorBridge;
  /** DXF inspection/export in the kernel (desktop). */
  readonly interchange?: InterchangeBridge;
}

export function fixtureKernel(): CadKernel {
  const list = mockTrouser as unknown;
  if (!isDisplayList(list)) throw new Error("fixture is not a display-list/0.1");
  return {
    kind: "fixture",
    label: "Kernel projection fixture (mock trouser, 100 % flattening) — SYNTHETIC",
    displayList: () => Promise.resolve(list),
  };
}

/** SPIKE-001: Rust projection of the internal-prototype draft (rights pending, not for production). */
export function prototypeDraftKernel(): CadKernel {
  const list = prototypeDraft as unknown;
  if (!isDisplayList(list)) throw new Error("fixture is not a display-list/0.1");
  return {
    kind: "fixture",
    label: "Drafted by the kernel from the pleated-pants internal prototype draft (book example measurements) — NOT FOR PRODUCTION",
    displayList: () => Promise.resolve(list),
  };
}

async function call<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export function desktopEditor(): EditorBridge {
  return {
    pointer: (phase: PointerPhase, at, apertureMm) =>
      call<EditorState>("editor_pointer", { args: { phase, x_mm: at[0], y_mm: at[1], aperture_mm: apertureMm } }),
    typeDelta: (dx, dy) => call<EditorState>("editor_type_delta", { dxMm: dx, dyMm: dy }),
    accept: () => call<EditorState>("editor_accept"),
    cancel: () => call<EditorState>("editor_cancel"),
    state: () => call<EditorState>("editor_state"),
    inspector: () => call<Inspector | null>("editor_inspector"),
  };
}

export function desktopInterchange(): InterchangeBridge {
  return {
    inspect: (text, units) => call<InspectionReport>("interchange_inspect", { text, units }),
    export: () => call<{ dxf: string; report: RoundTripReport }>("interchange_export"),
  };
}

export function desktopKernel(): CadKernel {
  return {
    kind: "desktop",
    label: "Desktop kernel",
    editor: desktopEditor(),
    interchange: desktopInterchange(),
    async displayList(zoom) {
      const { invoke } = await import("@tauri-apps/api/core");
      const v: unknown = await invoke("view_display_list", { zoom });
      if (!isDisplayList(v)) throw new Error("kernel returned an unexpected projection");
      return v;
    },
  };
}

export const defaultKernel = (): CadKernel => (isTauri() ? desktopKernel() : fixtureKernel());
