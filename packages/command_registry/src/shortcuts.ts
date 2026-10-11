import { isCommandId, type CommandId } from "./commands.ts";

/**
 * Shortcut profiles are data (M1-E4): modern default plus optional profiles,
 * rebindable, with conflict detection. Profiles must not copy proprietary
 * product key maps verbatim (clean-room policy).
 */
export interface ShortcutProfile {
  readonly id: string;
  readonly title: string;
  readonly bindings: Readonly<Record<string, CommandId>>;
}

const MODIFIER_ORDER = ["mod", "ctrl", "alt", "shift"] as const;

export class ShortcutError extends Error {}

/** Canonicalise "Shift+Mod+Z" -> "mod+shift+z". `mod` = Ctrl on Windows/Linux, Cmd on macOS. */
export function normaliseShortcut(raw: string): string {
  const parts = raw
    .toLowerCase()
    .split("+")
    .map((p) => p.trim())
    .filter((p) => p.length > 0);
  const mods = new Set<string>();
  let key: string | undefined;
  for (const p of parts) {
    const alias = p === "cmd" || p === "meta" ? "mod" : p === "control" ? "ctrl" : p;
    if ((MODIFIER_ORDER as readonly string[]).includes(alias)) {
      mods.add(alias);
    } else if (key === undefined) {
      key = alias;
    } else {
      throw new ShortcutError(`Shortcut '${raw}' has more than one non-modifier key.`);
    }
  }
  if (key === undefined) throw new ShortcutError(`Shortcut '${raw}' has no key.`);
  return [...MODIFIER_ORDER.filter((m) => mods.has(m)), key].join("+");
}

export interface ShortcutConflict {
  readonly shortcut: string;
  readonly commands: readonly string[];
}

export function detectShortcutConflicts(
  entries: ReadonlyArray<readonly [string, string]>,
): ShortcutConflict[] {
  const byKey = new Map<string, string[]>();
  for (const [shortcut, command] of entries) {
    const k = normaliseShortcut(shortcut);
    byKey.set(k, [...(byKey.get(k) ?? []), command]);
  }
  return [...byKey.entries()]
    .filter(([, cmds]) => cmds.length > 1)
    .map(([shortcut, commands]) => ({ shortcut, commands }));
}

/** Build a validated profile; throws on unknown command IDs or conflicts. */
export function buildProfile(
  id: string,
  title: string,
  entries: ReadonlyArray<readonly [string, string]>,
): ShortcutProfile {
  const conflicts = detectShortcutConflicts(entries);
  if (conflicts.length > 0) {
    const c = conflicts[0]!;
    throw new ShortcutError(`Shortcut ${c.shortcut} is bound to ${c.commands.join(", ")}.`);
  }
  const bindings: Record<string, CommandId> = {};
  for (const [shortcut, command] of entries) {
    if (!isCommandId(command)) throw new ShortcutError(`Unknown command ID '${command}'.`);
    bindings[normaliseShortcut(shortcut)] = command;
  }
  return { id, title, bindings };
}

export const DEFAULT_PROFILE: ShortcutProfile = buildProfile("modern-default", "Modern default", [
  ["mod+o", "project.open"],
  ["mod+s", "project.save"],
  ["mod+z", "history.undo"],
  ["mod+shift+z", "history.redo"],
  ["mod+y", "history.redo"],
  ["f", "view.fit_piece"],
  ["m", "anchor.move"],
  ["d", "measure.distance"],
  ["mod+shift+v", "validation.run"],
]);

/** Map a KeyboardEvent-like value to a canonical shortcut string. */
export function shortcutFromEvent(
  e: { key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean; shiftKey: boolean },
  isMac: boolean,
): string {
  const parts: string[] = [];
  if (isMac ? e.metaKey : e.ctrlKey) parts.push("mod");
  if (isMac && e.ctrlKey) parts.push("ctrl");
  if (e.altKey) parts.push("alt");
  if (e.shiftKey) parts.push("shift");
  parts.push(e.key.toLowerCase());
  return normaliseShortcut(parts.join("+"));
}
