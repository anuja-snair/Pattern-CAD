/**
 * Retrieval and generation-plan review (P1-046; M3-024, M3-100). Shows the
 * chosen block, recipe and rules with retrieval evidence (scores, rights,
 * compatibility notes), assistant warnings and the independent Module 2 check.
 * Explanations are advisory; Module 2 validation is controlling.
 */
import { useState } from "react";
import { Notice } from "./Notice.tsx";
import type { Evidence, PlanResult, WorkflowServices } from "./types.ts";

const short = (id: string) => id.slice(0, 8);

function findEvidence(ev: readonly Evidence[], ref: { id: string; revision_id: string }): Evidence | undefined {
  return ev.find((e) => e.ref.id === ref.id && e.ref.revision_id === ref.revision_id);
}

export function PlanReviewScreen({ projectId, workflow }: { projectId: string; workflow: WorkflowServices }) {
  const [notes, setNotes] = useState("");
  const [result, setResult] = useState<PlanResult | null>(null);
  const [error, setError] = useState<unknown>(null);
  const [busy, setBusy] = useState(false);

  const propose = async () => {
    setBusy(true);
    setError(null);
    try {
      setResult(await workflow.proposePlan(projectId, notes));
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };

  const plan = result?.plan ?? null;
  const m2 = result?.module2;
  const overall = result === null ? null : result.status !== "validated" ? "blocking" : m2?.valid === false ? "blocking" : result.warnings.length > 0 || !m2?.available ? "warning" : "complete";

  return (
    <section className="screen" aria-labelledby="g-title">
      <h2 id="g-title">Generation plan</h2>
      <p className="muted">
        The assistant may only choose approved, licensed assets it retrieved for this organisation. It never draws geometry.
      </p>
      <label>
        Notes for the planner (optional){" "}
        <input aria-label="Planner notes" value={notes} maxLength={2000} onChange={(e) => setNotes(e.target.value)} />
      </label>{" "}
      <button type="button" onClick={() => void propose()} disabled={busy}>
        Propose plan
      </button>
      <Notice error={error} />
      {result !== null && (
        <div className="plan" data-status={overall}>
          {result.synthetic && (
            <p className="pill warn" role="note">
              SYNTHETIC_NOT_FOR_PRODUCTION — evidence and plan come from the synthetic catalogue.
            </p>
          )}
          <p data-testid="plan-status">
            Status: <strong>{overall}</strong> · assistant {result.status} · {result.considered} authorised asset(s) considered,{" "}
            {result.incompatible} structurally incompatible
          </p>
          {result.errors.length > 0 && (
            <ul className="findings">
              {result.errors.map((e, i) => (
                <li key={i} className="sev-error">
                  {e}
                </li>
              ))}
            </ul>
          )}
          {plan !== null && (
            <table>
              <caption>Selected assets</caption>
              <thead>
                <tr>
                  <th>Role</th>
                  <th>Asset</th>
                  <th>Revision</th>
                  <th>Score</th>
                  <th>Why</th>
                </tr>
              </thead>
              <tbody>
                {[
                  { role: "Block", ref: plan.block },
                  { role: "Recipe", ref: plan.recipe },
                  ...plan.alterations.map((a) => ({ role: "Rule", ref: a.rule, reason: a.reason })),
                ].map((row, i) => {
                  const ev = findEvidence(result.evidence, row.ref);
                  return (
                    <tr key={i}>
                      <td>{row.role}</td>
                      <td>{ev?.label ?? ev?.code ?? `${short(row.ref.id)} (block's own recipe)`}</td>
                      <td>
                        <code>{short(row.ref.revision_id)}</code>
                      </td>
                      <td>{ev === undefined ? "—" : ev.score.total.toFixed(2)}</td>
                      <td>{"reason" in row ? row.reason : (ev?.compatibility.join("; ") ?? "")}</td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
          {result.warnings.length > 0 && (
            <section aria-label="Warnings">
              <h3>Warnings</h3>
              <ul>
                {result.warnings.map((w, i) => (
                  <li key={i}>{w}</li>
                ))}
              </ul>
            </section>
          )}
          <section aria-label="Module 2 check" data-testid="module2">
            <h3>Module 2 validation (controlling)</h3>
            {m2 === undefined || !m2.available ? (
              <p className="pill warn">Not available: {m2?.note}</p>
            ) : m2.valid ? (
              <p className="pill ok">Plan is executable. {m2.note}</p>
            ) : (
              <>
                <p className="pill warn">Plan rejected by Module 2. {m2.note}</p>
                <ul className="findings">
                  {[...m2.errors, ...m2.clarifications].map((f, i) => (
                    <li key={i}>
                      <strong>{f.rule_id}</strong> {f.message}
                    </li>
                  ))}
                </ul>
              </>
            )}
          </section>
          <details>
            <summary>All retrieval evidence ({result.evidence.length})</summary>
            <table>
              <thead>
                <tr>
                  <th>Kind</th>
                  <th>Code</th>
                  <th>Scope</th>
                  <th>Structured</th>
                  <th>Lexical</th>
                  <th>Total</th>
                  <th>Labels</th>
                  <th>Rights record</th>
                </tr>
              </thead>
              <tbody>
                {result.evidence.map((e, i) => (
                  <tr key={i}>
                    <td>{e.kind}</td>
                    <td>
                      {e.code} v{e.version}
                    </td>
                    <td>{e.tenant_scope}</td>
                    <td>{e.score.structured.toFixed(2)}</td>
                    <td>{e.score.lexical.toFixed(2)}</td>
                    <td>{e.score.total.toFixed(2)}</td>
                    <td>{e.restriction_labels.join(", ") || "—"}</td>
                    <td>
                      <code>{short(e.rights_record_id)}</code>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </details>
          {plan !== null && (
            <p className="muted">
              Provenance: {Object.entries(plan.provenance)
                .map(([k, v]) => `${k} ${v}`)
                .join(" · ")}
            </p>
          )}
        </div>
      )}
    </section>
  );
}
