import type { CommandDefinition, CommandId, PermissionId } from "./commands.ts";

/** UI-observable context used to explain availability. Not a security decision. */
export interface CommandContext {
  readonly permissions: ReadonlySet<PermissionId>;
  readonly projectOpen: boolean;
  readonly canUndo: boolean;
  readonly canRedo: boolean;
  readonly hasSelection: boolean;
  readonly runningJob: boolean;
  readonly offline: boolean;
  readonly dirty: boolean;
}

export type Availability =
  | { readonly enabled: true }
  | { readonly enabled: false; readonly reason: string };

const ENABLED: Availability = { enabled: true };
const disabled = (reason: string): Availability => ({ enabled: false, reason });

/** Every disabled command returns a human-readable reason (M1-E4). */
export function availability(cmd: CommandDefinition, ctx: CommandContext): Availability {
  if (cmd.requiresProject && !ctx.projectOpen) return disabled("Open a project first.");
  if (cmd.permission !== null && !ctx.permissions.has(cmd.permission)) {
    return disabled(`Your role does not include the '${cmd.permission}' permission.`);
  }
  const specific: Partial<Record<CommandId, () => Availability>> = {
    "history.undo": () => (ctx.canUndo ? ENABLED : disabled("Nothing to undo.")),
    "history.redo": () => (ctx.canRedo ? ENABLED : disabled("Nothing to redo.")),
    "project.save": () => (ctx.dirty ? ENABLED : disabled("No unsaved changes.")),
    "anchor.move": () => (ctx.hasSelection ? ENABLED : disabled("Select an anchor to move.")),
    "view.fit_piece": () => (ctx.hasSelection ? ENABLED : disabled("Select a piece to fit.")),
    "job.cancel": () => (ctx.runningJob ? ENABLED : disabled("No job is running.")),
    "generation.execute": () =>
      ctx.offline ? disabled("Generation jobs need a connection to the control plane.") : ENABLED,
  };
  return specific[cmd.id]?.() ?? ENABLED;
}
