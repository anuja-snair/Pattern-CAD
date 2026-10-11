/**
 * Phase 1 command catalogue (Phase 1 pack "Screen and Navigation Specification",
 * "Phase 1 command IDs"). Every visible button, menu entry, shortcut and palette
 * item maps to exactly one of these IDs (FND-050). Adding an ID is a contract
 * change: update this list, the Rust command allowlist and the tests together.
 */

export const COMMAND_IDS = [
  "project.open",
  "project.save",
  "history.undo",
  "history.redo",
  "view.pan",
  "view.zoom",
  "view.fit_piece",
  "selection.piece",
  "selection.segment",
  "selection.anchor",
  "anchor.move",
  "measure.distance",
  "validation.run",
  "generation.open_plan",
  "generation.execute",
  "interchange.inspect_dxf",
  "interchange.export_dxf",
  "job.cancel",
] as const;

export type CommandId = (typeof COMMAND_IDS)[number];

/** Action permissions (M4-020). The server remains the authority; the UI only explains. */
export const PERMISSION_IDS = [
  "project.view",
  "project.edit",
  "pattern.edit",
  "generation.run",
  "export.dxf",
  "job.manage",
] as const;

export type PermissionId = (typeof PERMISSION_IDS)[number];

export type CommandGroup =
  | "project"
  | "history"
  | "view"
  | "selection"
  | "edit"
  | "measure"
  | "validation"
  | "generation"
  | "interchange"
  | "job";

/** Which kind of state a command mutates. View/selection never touch saved geometry. */
export type CommandEffect = "domain" | "view" | "selection" | "read_only" | "job";

export interface CommandDefinition {
  readonly id: CommandId;
  readonly title: string;
  readonly group: CommandGroup;
  readonly effect: CommandEffect;
  readonly permission: PermissionId | null;
  readonly requiresProject: boolean;
  readonly description: string;
}

const def = (d: CommandDefinition): CommandDefinition => d;

export const PHASE1_COMMANDS: readonly CommandDefinition[] = [
  def({ id: "project.open", title: "Open project", group: "project", effect: "read_only", permission: "project.view", requiresProject: false, description: "Open a .pattx project revision." }),
  def({ id: "project.save", title: "Save", group: "project", effect: "domain", permission: "project.edit", requiresProject: true, description: "Atomically save the working revision." }),
  def({ id: "history.undo", title: "Undo", group: "history", effect: "domain", permission: "pattern.edit", requiresProject: true, description: "Undo the last domain command." }),
  def({ id: "history.redo", title: "Redo", group: "history", effect: "domain", permission: "pattern.edit", requiresProject: true, description: "Redo the last undone command." }),
  def({ id: "view.pan", title: "Pan", group: "view", effect: "view", permission: null, requiresProject: true, description: "Pan the model-space viewport." }),
  def({ id: "view.zoom", title: "Zoom", group: "view", effect: "view", permission: null, requiresProject: true, description: "Zoom the viewport." }),
  def({ id: "view.fit_piece", title: "Fit piece", group: "view", effect: "view", permission: null, requiresProject: true, description: "Fit the selected piece in view." }),
  def({ id: "selection.piece", title: "Select pieces", group: "selection", effect: "selection", permission: null, requiresProject: true, description: "Piece selection mode." }),
  def({ id: "selection.segment", title: "Select segments", group: "selection", effect: "selection", permission: null, requiresProject: true, description: "Segment selection mode." }),
  def({ id: "selection.anchor", title: "Select anchors", group: "selection", effect: "selection", permission: null, requiresProject: true, description: "Anchor selection mode." }),
  def({ id: "anchor.move", title: "Move anchor", group: "edit", effect: "domain", permission: "pattern.edit", requiresProject: true, description: "Move a semantic anchor (preview, accept or cancel)." }),
  def({ id: "measure.distance", title: "Measure distance", group: "measure", effect: "read_only", permission: null, requiresProject: true, description: "Measure distance between two points in millimetres." }),
  def({ id: "validation.run", title: "Run validation", group: "validation", effect: "read_only", permission: "project.view", requiresProject: true, description: "Run geometry and semantic validation." }),
  def({ id: "generation.open_plan", title: "Open generation plan", group: "generation", effect: "read_only", permission: "project.view", requiresProject: true, description: "Review the generation plan and evidence." }),
  def({ id: "generation.execute", title: "Execute generation", group: "generation", effect: "job", permission: "generation.run", requiresProject: true, description: "Execute a validated generation plan." }),
  def({ id: "interchange.inspect_dxf", title: "Inspect DXF", group: "interchange", effect: "read_only", permission: "project.view", requiresProject: false, description: "Open the Pattern Interchange Inspector." }),
  def({ id: "interchange.export_dxf", title: "Export DXF", group: "interchange", effect: "job", permission: "export.dxf", requiresProject: true, description: "Export with a named profile and loss report." }),
  def({ id: "job.cancel", title: "Cancel job", group: "job", effect: "job", permission: "job.manage", requiresProject: false, description: "Cancel a running job without partial state." }),
];

export const COMMANDS_BY_ID: ReadonlyMap<CommandId, CommandDefinition> = new Map(
  PHASE1_COMMANDS.map((c) => [c.id, c]),
);

export function isCommandId(value: string): value is CommandId {
  return (COMMAND_IDS as readonly string[]).includes(value);
}
