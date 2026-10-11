/** Trouser style specification (P1-045; M3-021, M3-100): Confirmed / Inferred / Required. */
import { useEffect, useMemo, useState } from "react";
import { Notice } from "./Notice.tsx";
import type { ConfirmAttribute, DraftAttribute, IntakeResult, Registries, StoredRecord, StyleDef, WorkflowServices } from "./types.ts";

type Decision = "pending" | "accepted" | "rejected" | "manual";
export interface StyleRow {
  readonly def: StyleDef;
  readonly inferred: DraftAttribute | undefined;
  readonly issues: readonly string[];
  readonly decision: Decision;
  /** Manual choice: option string, "yes"/"no" for flags, "" when unset. */
  readonly entry: string;
}

export function initialStyleRows(reg: Registries, intake: IntakeResult | null): StyleRow[] {
  return reg.style.map((def) => {
    const inferred = intake?.draft?.attributes?.find((a) => a.code === def.code);
    return {
      def,
      inferred,
      issues: (intake?.issues ?? []).filter((i) => i.field === def.code).map((i) => i.message),
      decision: inferred !== undefined ? "pending" : "manual",
      entry: "",
    };
  });
}

export function styleValue(r: StyleRow): string | boolean | null {
  if (r.decision === "accepted" && r.inferred !== undefined) return r.inferred.value;
  if (r.entry === "") return null;
  return r.def.type === "flag" ? r.entry === "yes" : r.entry;
}

export function styleBlocking(rows: readonly StyleRow[]): string | null {
  const pending = rows.filter((r) => r.decision === "pending");
  if (pending.length > 0) return `Accept or reject ${pending.length} inferred attribute(s).`;
  const missing = rows.filter((r) => r.def.required && styleValue(r) === null);
  return missing.length > 0 ? `Required: ${missing.map((r) => r.def.label).join(", ")}.` : null;
}

export function toConfirmStyle(rows: readonly StyleRow[]): ConfirmAttribute[] {
  return rows.flatMap((r): ConfirmAttribute[] => {
    const v = styleValue(r);
    if (v === null) return [];
    return r.decision === "accepted" && r.inferred !== undefined
      ? [{ code: r.def.code, value: v, origin: "text_inference", ...(r.inferred.evidence_ref ? { evidence_ref: r.inferred.evidence_ref } : {}) }]
      : [{ code: r.def.code, value: v, origin: "manual" }];
  });
}

const show = (v: string | boolean) => (typeof v === "boolean" ? (v ? "Yes" : "No") : v.replaceAll("_", " "));

export function StyleScreen({ projectId, workflow }: { projectId: string; workflow: WorkflowServices }) {
  const [reg, setReg] = useState<Registries | null>(null);
  const [stored, setStored] = useState<StoredRecord | null>(null);
  const [text, setText] = useState("");
  const [intake, setIntake] = useState<IntakeResult | null>(null);
  const [rows, setRows] = useState<StyleRow[]>([]);
  const [error, setError] = useState<unknown>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    workflow.registries(projectId).then((r) => {
      setReg(r);
      setRows(initialStyleRows(r, null));
    }, setError);
    workflow.latestStyle(projectId).then(setStored, () => setStored(null));
  }, [workflow, projectId]);

  const reason = useMemo(() => styleBlocking(rows), [rows]);
  const update = (code: string, p: Partial<StyleRow>) => setRows((rs) => rs.map((r) => (r.def.code === code ? { ...r, ...p } : r)));

  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await f();
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };

  if (reg === null) return error !== null ? <Notice error={error} /> : <p aria-busy="true">Loading registry…</p>;
  if (reg.style.length === 0) return <p>No style registry exists for this garment family yet.</p>;
  const inferred = rows.filter((r) => r.inferred !== undefined && r.decision !== "rejected");
  const manual = rows.filter((r) => r.decision === "manual" || r.decision === "rejected");
  const confirmed = (stored?.payload.attributes as { code: string; value: string | boolean }[] | undefined) ?? [];

  return (
    <section className="screen" aria-labelledby="s-title">
      <h2 id="s-title">Style</h2>
      <p className="muted">Registry {reg.style_registry}. Options carry no geometry; the block and rules decide the pattern.</p>
      <Notice error={error} />
      <fieldset>
        <legend>Order description (optional)</legend>
        <textarea aria-label="Style text" rows={2} value={text} maxLength={8000} onChange={(e) => setText(e.target.value)} />
        <button
          type="button"
          disabled={busy || text.trim() === ""}
          onClick={() =>
            void run(async () => {
              const out = await workflow.intakeStyle(projectId, text);
              setIntake(out);
              setRows(initialStyleRows(reg, out));
            })
          }
        >
          Read style
        </button>
      </fieldset>
      {(intake?.questions.length ?? 0) > 0 && <p className="question">{intake!.questions[0]}</p>}
      <div className="groups">
        <section aria-label="Confirmed">
          <h3>Confirmed</h3>
          {confirmed.length === 0 ? (
            <p className="muted">No confirmed style yet.</p>
          ) : (
            <ul data-testid="confirmed">
              {confirmed.map((a) => (
                <li key={a.code}>
                  {reg.style.find((d) => d.code === a.code)?.label ?? a.code}: {show(a.value)}
                </li>
              ))}
            </ul>
          )}
        </section>
        <section aria-label="Inferred">
          <h3>Inferred</h3>
          {inferred.length === 0 ? (
            <p className="muted">Nothing inferred.</p>
          ) : (
            <ul>
              {inferred.map((r) => (
                <li key={r.def.code} data-decision={r.decision}>
                  {r.def.label}: <strong>{show(r.inferred!.value)}</strong> <q>{r.inferred!.evidence_ref}</q>{" "}
                  {Math.round(r.inferred!.confidence * 100)}%{" "}
                  <button type="button" aria-pressed={r.decision === "accepted"} onClick={() => update(r.def.code, { decision: "accepted" })}>
                    Accept
                  </button>
                  <button type="button" onClick={() => update(r.def.code, { decision: "rejected" })}>
                    Reject
                  </button>
                </li>
              ))}
            </ul>
          )}
        </section>
        <section aria-label="Required">
          <h3>Choose</h3>
          <ul>
            {manual.map((r) => (
              <li key={r.def.code} className={r.def.required ? "required" : undefined}>
                <label>
                  {r.def.label}
                  {r.def.required ? " (required)" : ""}{" "}
                  <select value={r.entry} onChange={(e) => update(r.def.code, { entry: e.target.value, decision: "manual" })}>
                    <option value="">—</option>
                    {(r.def.type === "flag" ? ["yes", "no"] : r.def.values).map((v) => (
                      <option key={v} value={v}>
                        {show(v)}
                      </option>
                    ))}
                  </select>
                </label>
                {r.issues.map((m, i) => (
                  <span key={i} className="issue">
                    {" "}
                    {m}
                  </span>
                ))}
              </li>
            ))}
          </ul>
        </section>
      </div>
      <div className="actions">
        <button
          type="button"
          aria-disabled={reason !== null}
          disabled={busy}
          title={reason ?? "Store this confirmed style"}
          onClick={() => {
            if (reason !== null) return;
            void run(async () => {
              setStored(await workflow.confirmStyle(projectId, toConfirmStyle(rows)));
              setIntake(null);
              setRows(initialStyleRows(reg, null));
            });
          }}
        >
          Confirm style
        </button>
        {reason !== null && <span className="muted" data-testid="blocking">{reason}</span>}
      </div>
    </section>
  );
}
