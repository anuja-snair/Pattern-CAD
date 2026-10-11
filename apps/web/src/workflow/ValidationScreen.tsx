/**
 * Production-candidate validation report (P1-051; M1-040, M2-100). Shows the
 * kernel report stored with a revision: geometry findings, POMs, seam pairs,
 * blocking reasons and warnings. Values without SME targets are shown as
 * "not assessed" — never as passed.
 */
import { useEffect, useState } from "react";
import { Notice } from "./Notice.tsx";
import type { Revision, RevisionValidation, WorkflowServices } from "./types.ts";

const ASSESS: Record<string, string> = { within: "within tolerance", outside: "OUTSIDE tolerance", not_assessed: "not assessed (no SME target)", failed: "could not measure" };
const mm = (v: number | null) => (v === null ? "—" : `${v.toFixed(1)} mm`);

export function ValidationScreen({ projectId, workflow }: { projectId: string; workflow: WorkflowServices }) {
  const [revs, setRevs] = useState<readonly Revision[] | null>(null);
  const [rid, setRid] = useState<string | null>(null);
  const [v, setV] = useState<RevisionValidation | null>(null);
  const [error, setError] = useState<unknown>(null);

  useEffect(() => {
    workflow.listRevisions(projectId).then(
      (r) => {
        setRevs(r);
        setRid(r[r.length - 1]?.revision_id ?? null);
      },
      (e: unknown) => {
        setRevs([]);
        setError(e);
      },
    );
  }, [workflow, projectId]);
  useEffect(() => {
    if (rid === null) return;
    setV(null);
    workflow.revisionValidation(projectId, rid).then(setV, setError);
  }, [workflow, projectId, rid]);

  if (revs === null) return <p aria-busy="true">Loading revisions…</p>;
  if (revs.length === 0) return <p>No revisions yet. Upload or sync a revision first.</p>;
  const r = v?.report ?? null;
  return (
    <section className="screen" aria-labelledby="v-title">
      <h2 id="v-title">Validation</h2>
      <Notice error={error} />
      <label>
        Revision{" "}
        <select aria-label="Revision" value={rid ?? ""} onChange={(e) => setRid(e.target.value)}>
          {revs.map((x) => (
            <option key={x.revision_id} value={x.revision_id}>
              {x.revision_id.slice(0, 8)} · {x.status}
            </option>
          ))}
        </select>
      </label>
      {v !== null && r === null && (
        <p className="notice" role="alert" data-kind="blocked">
          No production-candidate report is stored for this revision; it cannot be released.
        </p>
      )}
      {r !== null && (
        <div data-testid="report" data-candidate={r.candidate}>
          <p className={r.candidate ? "pill ok" : "pill warn"}>
            {r.candidate ? "Production candidate" : "Not a production candidate"} · geometry level {r.achieved_level.replace("_", " ")} ·{" "}
            {r.tolerance_profile}
          </p>
          {r.restriction_labels.length > 0 && (
            <p className="pill warn" role="note">
              {r.restriction_labels.join(", ")} — can be reviewed, never released.
            </p>
          )}
          {r.blocking.length > 0 && (
            <section aria-label="Blocking">
              <h3>Blocking</h3>
              <ul className="findings">
                {r.blocking.map((b, i) => (
                  <li key={i} className="sev-error">
                    {b}
                  </li>
                ))}
              </ul>
            </section>
          )}
          {r.warnings.length > 0 && (
            <section aria-label="Warnings">
              <h3>Warnings</h3>
              <ul>
                {r.warnings.map((w, i) => (
                  <li key={i}>{w}</li>
                ))}
              </ul>
            </section>
          )}
          <table>
            <caption>Points of measure</caption>
            <thead>
              <tr>
                <th>POM</th>
                <th>Piece</th>
                <th>Value</th>
                <th>Target ± tolerance</th>
                <th>Assessment</th>
              </tr>
            </thead>
            <tbody>
              {r.poms.map((p) => (
                <tr key={p.code} data-assessment={p.assessment}>
                  <td>{p.label}</td>
                  <td>{p.piece_code}</td>
                  <td>{mm(p.value_mm)}</td>
                  <td>{p.expected_mm === null ? "—" : `${mm(p.expected_mm)} ± ${mm(p.tolerance_mm)}`}</td>
                  <td>{ASSESS[p.assessment]}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <table>
            <caption>Seam pairs</caption>
            <thead>
              <tr>
                <th>Seam</th>
                <th>Lengths</th>
                <th>Difference</th>
                <th>Notches</th>
                <th>Assessment</th>
              </tr>
            </thead>
            <tbody>
              {r.seams.map((s) => (
                <tr key={s.code} data-assessment={s.assessment}>
                  <td>{s.label}</td>
                  <td>
                    {s.a_piece} {mm(s.a_length_mm)} · {s.b_piece} {mm(s.b_length_mm)}
                  </td>
                  <td>{s.difference_mm === null ? "—" : `${s.difference_mm.toFixed(2)} mm`}</td>
                  <td className={s.a_notches !== s.b_notches ? "sev-error" : undefined}>
                    {s.a_notches ?? "—"} / {s.b_notches ?? "—"}
                  </td>
                  <td>{ASSESS[s.assessment]}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <details>
            <summary>Geometry findings ({r.geometry.length})</summary>
            <ul className="findings">
              {r.geometry.map((g, i) => (
                <li key={i}>
                  <strong>{g.rule_id}</strong> {g.message} <em>{g.operator_action}</em>
                </li>
              ))}
            </ul>
          </details>
        </div>
      )}
    </section>
  );
}
