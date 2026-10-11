/** Wire types of `pattern_editor::EditorState` and `pattern_view::Inspector`. */
import type { Pt } from "./camera.ts";
import type { DisplayPiece } from "./displayList.ts";

export type SelectionMode = "piece" | "segment" | "anchor";
export type Target =
  | { readonly kind: "piece"; readonly piece_id: string }
  | { readonly kind: "segment"; readonly piece_id: string; readonly segment_id: string }
  | { readonly kind: "anchor"; readonly piece_id: string; readonly anchor_id: string };

export interface SnapInfo {
  readonly kind: "endpoint" | "semantic_anchor" | "midpoint" | "nearest" | "grid";
  readonly point: Pt;
  readonly distance_mm: number;
}

export interface Preview {
  readonly target: Pt;
  readonly delta: Pt;
  readonly snap?: SnapInfo;
  readonly piece: DisplayPiece;
  readonly warnings: readonly string[];
  readonly blocked?: string;
}

export interface ToolState {
  readonly tool: "none" | "move_anchor";
  readonly phase: "idle" | "picked" | "previewing";
  readonly prompt: string;
  readonly anchor_id?: string;
  readonly origin?: Pt;
  readonly preview?: Preview;
}

export interface EditorState {
  readonly revision_id: string;
  readonly document_version: number;
  readonly synthetic: boolean;
  readonly can_undo: boolean;
  readonly can_redo: boolean;
  readonly dirty: boolean;
  readonly selection_mode: SelectionMode;
  readonly selection?: Target;
  readonly tool: ToolState;
}

export interface InspectorFinding {
  readonly rule_id: string;
  readonly severity: "info" | "warning" | "error";
  readonly message: string;
  readonly operator_action: string;
}

export type Inspector =
  | {
      readonly kind: "piece";
      readonly piece_id: string;
      readonly name: string;
      readonly piece_code: string;
      readonly cut_quantity: number;
      readonly mirror_policy: string;
      readonly anchor_count: number;
      readonly segment_count: number;
      readonly perimeter_length_mm: number | null;
      readonly area_mm2: number | null;
      readonly findings: readonly InspectorFinding[];
    }
  | {
      readonly kind: "segment";
      readonly piece_id: string;
      readonly segment_id: string;
      readonly role: string;
      readonly geometry: string;
      readonly on_perimeter: boolean;
      readonly length_mm: number | null;
      readonly start: Pt;
      readonly end: Pt;
      readonly findings: readonly InspectorFinding[];
    }
  | {
      readonly kind: "anchor";
      readonly piece_id: string;
      readonly anchor_id: string;
      readonly anchor_kind: string;
      readonly semantic_code: string | null;
      readonly x_mm: number;
      readonly y_mm: number;
      readonly connected_segments: readonly string[];
      readonly findings: readonly InspectorFinding[];
    };

export type PointerPhase = "select" | "down" | "move";

/** Editing needs the Rust kernel; absent in a plain browser session. */
export interface EditorBridge {
  pointer(phase: PointerPhase, at: Pt, apertureMm: number): Promise<EditorState>;
  typeDelta(dx: number, dy: number): Promise<EditorState>;
  accept(): Promise<EditorState>;
  cancel(): Promise<EditorState>;
  state(): Promise<EditorState>;
  inspector(): Promise<Inspector | null>;
}

export const EDITOR_STATE_EVENT = "pattern-cad:editor-state";

/** Pixel aperture for picking/snapping; converted to mm by the camera. */
export const PICK_APERTURE_PX = 6;
