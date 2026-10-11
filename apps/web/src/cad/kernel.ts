/**
 * Where canvas projections come from. Desktop: the Rust kernel over Tauri IPC.
 * Browser: no kernel yet (WASM build is a later issue), so the demo uses the
 * Rust-generated golden projection of the synthetic mock trouser.
 */
import mockTrouser from "../../../../fixtures/view/mock_trouser_display_list.json";
import { isTauri } from "../nativeBridge.ts";
import { isDisplayList, type DisplayList } from "./displayList.ts";

export interface CadKernel {
  readonly kind: "desktop" | "fixture";
  readonly label: string;
  displayList(zoom: number): Promise<DisplayList>;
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

export function desktopKernel(): CadKernel {
  return {
    kind: "desktop",
    label: "Desktop kernel",
    async displayList(zoom) {
      const { invoke } = await import("@tauri-apps/api/core");
      const v: unknown = await invoke("view_display_list", { zoom });
      if (!isDisplayList(v)) throw new Error("kernel returned an unexpected projection");
      return v;
    },
  };
}

export const defaultKernel = (): CadKernel => (isTauri() ? desktopKernel() : fixtureKernel());
