/**
 * Selects where command invocations go. Inside the Tauri desktop shell they are
 * sent over the allowlisted `dispatch_command` IPC command (validated again in
 * Rust); in the browser they go to the provided fallback sink.
 */
import type { CommandInvocation } from "@pattern-cad/command-registry";

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function nativeSink(
  fallback: (i: CommandInvocation) => void,
  onResult: (message: string) => void = () => {},
): (i: CommandInvocation) => void {
  if (!isTauri()) return fallback;
  return (invocation) => {
    void import("@tauri-apps/api/core").then(({ invoke }) =>
      invoke<{ state?: unknown }>("dispatch_command", { invocation }).then(
        (resp) => {
          onResult(`${invocation.commandId} accepted by kernel.`);
          if (resp.state !== undefined) window.dispatchEvent(new CustomEvent("pattern-cad:editor-state", { detail: resp.state }));
        },
        (err: unknown) => {
          const code =
            typeof err === "object" && err !== null && "code" in err ? String(err.code) : "bridge_error";
          onResult(`${invocation.commandId}: ${code}`);
        },
      ),
    );
  };
}
