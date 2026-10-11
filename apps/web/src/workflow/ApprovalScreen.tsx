/**
 * Pattern SME validation and approval (P1-047; M4-040, MOI §4.5).
 * Checksum-bound: every decision names the artifact SHA-256 the reviewer saw.
 * The server enforces roles, state, separation of duties and the synthetic
 * block; this screen explains and never hides those outcomes.
 */
import { useCallback, useEffect, useState } from "react";
import { Notice } from "./Notice.tsx";
import type { Revision, TransitionTarget, WorkflowServices } from "./types.ts";

export const SYNTHETIC = "SYNTHETIC_NOT_FOR_PRODUCTION";

const NEXT: Record<string, readonly TransitionTarget[]> = {
  working: ["submitted", "rejected"],
  submitted: ["approved", "rejected"],
  approved: ["production_ready"],
};

const LABEL: Record<TransitionTarget, string> = {
  submitted: "Submit for review",
  approved: "Approve",
  rejected: "Reject",
  production_ready: "Release to production",
};

export function availableActions(rev: Revision): { to: TransitionTarget; disabledReason: string | null }[] {
  const synthetic = rev.restriction_labels.includes(SYNTHETIC);
  return (NEXT[rev.status] ?? []).map((to) => ({
    to,
    disabledReason: to === "production_ready" && synthetic ? "Synthetic revisions can never be production-ready." : null,
  }));
}

function newKey(): string {
  return typeof crypto !== "undefined" && "randomUUID" in crypto ? crypto.randomUUID() : `${Date.now()}-${Math.random()}`;
}

export function ApprovalScreen({ projectId, workflow }: { projectId: string; workflow: WorkflowServices }) {
  const [revs, setRevs] = useState<readonly Revision[] | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [reason, setReason] = useState("");
  const [shaCheck, setShaCheck] = useState("");
  const [error, setError] = useState<unknown>(null);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  // One idempotency key per intended decision, so a retry after a timeout replays instead of repeating.
  const [pending, setPending] = useState<{ to: TransitionTarget; key: string } | null>(null);

  const load = useCallback(() => {
    workflow.listRevisions(projectId).then(
      (r) => {
        setRevs(r);
        setSelected((s) => s ?? r[r.length - 1]?.revision_id ?? null);
      },
      (e: unknown) => {
        setRevs([]);
        setError(e);
      },
    );
  }, [workflow, projectId]);
  useEffect(load, [load]);

  if (revs === null) return <p aria-busy="true">Loading revisions…</p>;
  const rev = revs.find((r) => r.revision_id === selected) ?? null;

  const decide = async (to: TransitionTarget) => {
    if (rev === null) return;
    const key = pending?.to === to ? pending.key : newKey();
    setPending({ to, key });
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      const r = await workflow.transition(projectId, rev.revision_id, to, rev.artifact_sha256, reason.trim() === "" ? null : reason, key);
      setMessage(`${LABEL[to]}: revision is now ${r.status}${r.replayed ? " (already recorded)" : ""}.`);
      setPending(null);
      setReason("");
      setShaCheck("");
      load();
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="screen" aria-labelledby="a-title">
      <h2 id="a-title">Pattern SME approval</h2>
      <Notice error={error} />
      {message !== null && <p role="status">{message}</p>}
      {revs.length === 0 ? (
        <p>No revisions yet. Upload or sync a revision from the desktop first.</p>
      ) : (
        <div className="approval">
          <table>
            <caption>Revisions</caption>
            <thead>
              <tr>
                <th>Revision</th>
                <th>Status</th>
                <th>Artifact SHA-256</th>
                <th>Labels</th>
                <th>Engine</th>
              </tr>
            </thead>
            <tbody>
              {revs.map((r) => (
                <tr key={r.revision_id} aria-selected={r.revision_id === selected} onClick={() => setSelected(r.revision_id)}>
                  <td>
                    <button type="button" className="ghost" onClick={() => setSelected(r.revision_id)}>
                      {r.revision_id.slice(0, 8)}
                    </button>
                  </td>
                  <td>{r.status.replace("_", " ")}</td>
                  <td>
                    <code>{r.artifact_sha256.slice(0, 16)}…</code>
                  </td>
                  <td>{r.restriction_labels.join(", ") || "—"}</td>
                  <td>{r.engine_version}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {rev !== null && (
            <section aria-label="Decision" className="decision">
              {rev.restriction_labels.includes(SYNTHETIC) && (
                <p className="pill warn" role="note">
                  {SYNTHETIC}: this revision can be reviewed but never released to production.
                </p>
              )}
              <p>
                Reviewing artifact <code data-testid="sha">{rev.artifact_sha256}</code>
              </p>
              <label>
                Type the first 8 characters of the checksum you reviewed{" "}
                <input aria-label="Checksum confirmation" value={shaCheck} onChange={(e) => setShaCheck(e.target.value.trim().toLowerCase())} size={10} />
              </label>
              <label>
                Reason (required to reject){" "}
                <input aria-label="Decision reason" value={reason} maxLength={2000} onChange={(e) => setReason(e.target.value)} />
              </label>
              <div className="actions">
                {availableActions(rev).map(({ to, disabledReason }) => {
                  const why =
                    disabledReason ??
                    (shaCheck !== rev.artifact_sha256.slice(0, 8)
                      ? "Confirm the checksum you reviewed."
                      : to === "rejected" && reason.trim() === ""
                        ? "Give a reason for rejecting."
                        : null);
                  return (
                    <button
                      key={to}
                      type="button"
                      data-transition={to}
                      aria-disabled={why !== null}
                      title={why ?? LABEL[to]}
                      disabled={busy}
                      onClick={() => {
                        if (why === null) void decide(to);
                      }}
                    >
                      {LABEL[to]}
                    </button>
                  );
                })}
                {availableActions(rev).length === 0 && <span className="muted">No further decisions for a {rev.status} revision.</span>}
              </div>
              <p className="muted">Roles, separation of duties and state are enforced by the server; refusals are shown above.</p>
            </section>
          )}
        </div>
      )}
    </section>
  );
}
