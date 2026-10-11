import { availability, type CommandContext } from "./availability.ts";
import { COMMANDS_BY_ID, type CommandId } from "./commands.ts";

export type InvocationSource = "button" | "menu" | "shortcut" | "palette" | "prompt";

/** What leaves the UI. Identical for every source (M1-090: keyboard and mouse same payload). */
export interface CommandInvocation {
  readonly commandId: CommandId;
  readonly args: Readonly<Record<string, unknown>>;
}

export type DispatchResult =
  | { readonly ok: true; readonly invocation: CommandInvocation }
  | { readonly ok: false; readonly reason: string };

export type CommandSink = (invocation: CommandInvocation) => void;

/**
 * The single dispatch path. UI components never mutate domain state directly;
 * they call `dispatch`, which checks availability and forwards an invocation
 * to the sink (Tauri bridge / WASM kernel / API client), wired by the host.
 */
export class CommandDispatcher {
  readonly #sink: CommandSink;
  readonly #log: { source: InvocationSource; invocation: CommandInvocation }[] = [];

  constructor(sink: CommandSink) {
    this.#sink = sink;
  }

  dispatch(
    commandId: CommandId,
    ctx: CommandContext,
    source: InvocationSource,
    args: Readonly<Record<string, unknown>> = {},
  ): DispatchResult {
    const def = COMMANDS_BY_ID.get(commandId);
    if (def === undefined) return { ok: false, reason: `Unknown command '${commandId}'.` };
    const a = availability(def, ctx);
    if (!a.enabled) return { ok: false, reason: a.reason };
    const invocation: CommandInvocation = { commandId, args };
    this.#log.push({ source, invocation });
    this.#sink(invocation);
    return { ok: true, invocation };
  }

  /** Recent invocations (diagnostics/tests only; never persisted). */
  get history(): readonly { source: InvocationSource; invocation: CommandInvocation }[] {
    return this.#log;
  }
}
