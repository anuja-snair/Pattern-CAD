import { WorkflowError } from "./types.ts";

/** Typed error → visible state (forbidden / offline / conflict / disabled / demo). Never hidden. */
export function describeError(e: unknown): { kind: string; title: string; detail: string } {
  if (!(e instanceof WorkflowError)) return { kind: "error", title: "Something went wrong", detail: String(e) };
  const titles: Record<string, [string, string]> = {
    offline: ["offline", "Offline"],
    forbidden_action: ["forbidden", "Not permitted"],
    separation_of_duties: ["forbidden", "Separation of duties"],
    tenant_access_denied: ["forbidden", "Not permitted"],
    idempotency_conflict: ["conflict", "Conflict"],
    illegal_transition: ["conflict", "Not allowed in this state"],
    checksum_mismatch: ["conflict", "Revision changed"],
    synthetic_restricted: ["blocked", "Synthetic — not for production"],
    inputs_not_confirmed: ["blocked", "Inputs not confirmed"],
    validation_required: ["blocked", "Validation report required"],
    confirmation_invalid: ["blocked", "Check the highlighted values"],
    ai_disabled: ["disabled", "Assistant disabled"],
    demo_read_only: ["disabled", "Demo mode"],
    not_found: ["empty", "Not available"],
  };
  const [kind, title] = titles[e.code] ?? ["error", `Error (${e.code})`];
  return { kind, title, detail: e.message };
}

export function Notice({ error }: { error: unknown }) {
  if (error === null || error === undefined) return null;
  const d = describeError(error);
  const fields = error instanceof WorkflowError ? (error.field_errors ?? []) : [];
  return (
    <div role="alert" className={`notice notice-${d.kind}`} data-kind={d.kind}>
      <strong>{d.title}.</strong> {d.detail}
      {fields.length > 0 && (
        <ul>
          {fields.map((f, i) => (
            <li key={i}>
              <code>{f.field}</code>: {f.message}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
