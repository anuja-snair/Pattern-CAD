/**
 * Measurement intake and confirmation (P1-044; M3-022, M3-100).
 * Three groups — Confirmed, Inferred, Required — kept separate. Every inferred
 * value is accepted, edited or rejected by a person; nothing is imputed.
 */
import { useEffect, useMemo, useState } from "react";
import { Notice } from "./Notice.tsx";
import type { ConfirmMeasurement, DraftMeasurement, IntakeResult, MeasurementDef, Registries, StoredRecord, WorkflowServices } from "./types.ts";

export const UNIT_TO_MM = { mm: 1, cm: 10, in: 25.4 } as const;
type Unit = keyof typeof UNIT_TO_MM;
type Decision = "pending" | "accepted" | "edited" | "rejected" | "manual";

export interface Row {
  readonly def: MeasurementDef;
  readonly inferred: DraftMeasurement | undefined;
  readonly issues: readonly string[];
  readonly decision: Decision;
  readonly entry: string;
  readonly unit: Unit;
}

export function initialRows(reg: Registries, intake: IntakeResult | null): Row[] {
  return reg.measurements.map((def) => {
    const inferred = intake?.draft?.measurements?.find((m) => m.code === def.code && (m.side ?? "none") === "none");
    return {
      def,
      inferred,
      issues: (intake?.issues ?? []).filter((i) => i.field === def.code).map((i) => i.message),
      decision: inferred !== undefined ? "pending" : "manual",
      entry: "",
      unit: "cm",
    };
  });
}

/** The value a row would confirm, in mm, or null. */
export function rowValue(r: Row): number | null {
  if (r.decision === "accepted" && r.inferred !== undefined) return r.inferred.value_mm;
  if (r.decision === "edited" || r.decision === "manual") {
    const v = Number(r.entry);
    return r.entry.trim() !== "" && Number.isFinite(v) && v > 0 ? Math.round(v * UNIT_TO_MM[r.unit] * 1e6) / 1e6 : null;
  }
  return null;
}

/** Why confirmation is not possible yet, or null when it is. */
export function blockingReason(rows: readonly Row[]): string | null {
  const pending = rows.filter((r) => r.decision === "pending");
  if (pending.length > 0) return `Accept, edit or reject ${pending.length} inferred value(s).`;
  const missing = rows.filter((r) => r.def.required && rowValue(r) === null);
  if (missing.length > 0) return `Required: ${missing.map((r) => r.def.label).join(", ")}.`;
  return null;
}

export function toConfirm(rows: readonly Row[]): ConfirmMeasurement[] {
  const out: ConfirmMeasurement[] = [];
  for (const r of rows) {
    const v = rowValue(r);
    if (v === null) continue;
    if (r.decision === "accepted" && r.inferred !== undefined) {
      out.push({
        code: r.def.code,
        value_mm: v,
        origin: "customer_text",
        ...(r.inferred.source.evidence_ref !== undefined ? { evidence_ref: r.inferred.source.evidence_ref } : {}),
        ...(r.inferred.original_value !== undefined ? { original_value: r.inferred.original_value } : {}),
        ...(r.inferred.original_unit !== undefined ? { original_unit: r.inferred.original_unit } : {}),
      });
    } else {
      out.push({ code: r.def.code, value_mm: v, origin: "manual", original_value: Number(r.entry), original_unit: r.unit });
    }
  }
  return out;
}

const fmtMm = (v: number) => `${(v / 10).toFixed(1)} cm (${v.toFixed(1)} mm)`;

export function MeasurementsScreen({ projectId, workflow }: { projectId: string; workflow: WorkflowServices }) {
  const [reg, setReg] = useState<Registries | null>(null);
  const [stored, setStored] = useState<StoredRecord | null>(null);
  const [text, setText] = useState("");
  const [intake, setIntake] = useState<IntakeResult | null>(null);
  const [rows, setRows] = useState<Row[]>([]);
  const [error, setError] = useState<unknown>(null);
  const [busy, setBusy] = useState(false);
  const [q, setQ] = useState(0);

  useEffect(() => {
    workflow.registries(projectId).then((r) => {
      setReg(r);
      setRows(initialRows(r, null));
    }, setError);
    workflow.latestBodyProfile(projectId).then(setStored, () => setStored(null));
  }, [workflow, projectId]);

  const reason = useMemo(() => blockingReason(rows), [rows]);
  const update = (code: string, patch: Partial<Row>) => setRows((rs) => rs.map((r) => (r.def.code === code ? { ...r, ...patch } : r)));

  const extract = async () => {
    if (reg === null) return;
    setBusy(true);
    setError(null);
    try {
      const out = await workflow.intakeMeasurements(projectId, text);
      setIntake(out);
      setRows(initialRows(reg, out));
      setQ(0);
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };

  const confirm = async () => {
    if (reason !== null) return;
    setBusy(true);
    setError(null);
    try {
      setStored(await workflow.confirmMeasurements(projectId, toConfirm(rows)));
      setIntake(null);
      if (reg !== null) setRows(initialRows(reg, null));
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };

  if (reg === null) return error !== null ? <Notice error={error} /> : <p aria-busy="true">Loading registry…</p>;
  const inferred = rows.filter((r) => r.inferred !== undefined && r.decision !== "rejected");
  // Rows a person types (no inferred value, or the inferred one was rejected). Kept
  // stable while typing; a tick shows when the row has a usable value.
  const manual = rows.filter((r) => r.decision === "manual" || r.decision === "rejected");
  const required = manual.filter((r) => r.def.required);
  const optional = manual.filter((r) => !r.def.required);
  const questions = intake?.questions ?? [];
  const confirmedList = (stored?.payload.measurements as { code: string; value_mm: number }[] | undefined) ?? [];

  return (
    <section className="screen" aria-labelledby="m-title">
      <h2 id="m-title">Measurements</h2>
      <p className="muted">Registry {reg.measurement_registry}. Body measurements only — not finished-garment sizes or ease.</p>
      <Notice error={error} />

      <fieldset>
        <legend>Customer text (optional)</legend>
        <textarea aria-label="Measurement text" rows={3} value={text} maxLength={8000} onChange={(e) => setText(e.target.value)} />
        <button type="button" onClick={() => void extract()} disabled={busy || text.trim() === ""}>
          Read measurements
        </button>
        {intake !== null && Object.keys(intake.redactions).length > 0 && (
          <p className="muted">Contact details were removed before the assistant saw the text.</p>
        )}
      </fieldset>

      {questions.length > 0 && (
        <p className="question" data-testid="question">
          Question {Math.min(q + 1, questions.length)} of {questions.length}: {questions[Math.min(q, questions.length - 1)]}{" "}
          {q + 1 < questions.length && (
            <button type="button" className="ghost" onClick={() => setQ(q + 1)}>
              Next question
            </button>
          )}
        </p>
      )}

      <div className="groups">
        <section aria-label="Confirmed">
          <h3>Confirmed</h3>
          {confirmedList.length === 0 ? (
            <p className="muted">No confirmed profile yet.</p>
          ) : (
            <ul data-testid="confirmed">
              {confirmedList.map((m) => (
                <li key={m.code}>
                  {reg.measurements.find((d) => d.code === m.code)?.label ?? m.code}: {fmtMm(m.value_mm)}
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
            <table>
              <thead>
                <tr>
                  <th>Measurement</th>
                  <th>Value</th>
                  <th>Evidence</th>
                  <th>Confidence</th>
                  <th>Decision</th>
                </tr>
              </thead>
              <tbody>
                {inferred.map((r) => (
                  <tr key={r.def.code} data-decision={r.decision}>
                    <td>{r.def.label}</td>
                    <td>
                      {r.decision === "edited" ? (
                        <UnitInput row={r} onChange={(p) => update(r.def.code, p)} />
                      ) : (
                        fmtMm(r.inferred!.value_mm)
                      )}
                    </td>
                    <td>
                      <q>{r.inferred!.source.evidence_ref}</q>
                    </td>
                    <td>{Math.round(r.inferred!.source.confidence * 100)}%</td>
                    <td>
                      <button type="button" aria-pressed={r.decision === "accepted"} onClick={() => update(r.def.code, { decision: "accepted" })}>
                        Accept
                      </button>
                      <button type="button" aria-pressed={r.decision === "edited"} onClick={() => update(r.def.code, { decision: "edited" })}>
                        Edit
                      </button>
                      <button type="button" onClick={() => update(r.def.code, { decision: "rejected", entry: "" })}>
                        Reject
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>

        <section aria-label="Required">
          <h3>Required</h3>
          {required.length === 0 ? (
            <p className="muted">Every required measurement has an inferred value to review.</p>
          ) : (
            <ul>
              {required.map((r) => (
                <ManualRow key={r.def.code} r={r} update={update} />
              ))}
            </ul>
          )}
          {optional.length > 0 && (
            <details>
              <summary>Optional measurements ({optional.length})</summary>
              <ul>
                {optional.map((r) => (
                  <ManualRow key={r.def.code} r={r} update={update} />
                ))}
              </ul>
            </details>
          )}
        </section>
      </div>

      <div className="actions">
        <button type="button" aria-disabled={reason !== null} title={reason ?? "Store this confirmed profile"} onClick={() => void confirm()} disabled={busy}>
          Confirm profile
        </button>
        {reason !== null && <span className="muted" data-testid="blocking">{reason}</span>}
      </div>
    </section>
  );
}

function ManualRow({ r, update }: { r: Row; update: (code: string, p: Partial<Row>) => void }) {
  const ok = rowValue(r) !== null;
  return (
    <li className={r.def.required ? "required" : undefined} data-ok={ok}>
      <span>{r.def.label}</span> <UnitInput row={r} onChange={(p) => update(r.def.code, { ...p, decision: "manual" })} />
      {ok && <span aria-label="has value"> ✓</span>}
      {r.issues.map((m, i) => (
        <span key={i} className="issue">
          {" "}
          {m}
        </span>
      ))}
    </li>
  );
}

function UnitInput({ row, onChange }: { row: Row; onChange: (p: Partial<Row>) => void }) {
  return (
    <span className="unit-input">
      <input
        aria-label={`${row.def.label} value`}
        inputMode="decimal"
        value={row.entry}
        onChange={(e) => onChange({ entry: e.target.value })}
        size={6}
      />
      <select aria-label={`${row.def.label} unit`} value={row.unit} onChange={(e) => onChange({ unit: e.target.value as Unit })}>
        <option value="cm">cm</option>
        <option value="mm">mm</option>
        <option value="in">in</option>
      </select>
    </span>
  );
}
