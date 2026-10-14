import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import type { Route } from "../routes.ts";
import { SYNTHETIC_LABEL, type ProjectSummary, type Services, type TenantSummary } from "../services.ts";
import { ErrorState, LoadingState } from "../shell/StateViews.tsx";
import { setPendingStart } from "../workflow/startHandoff.ts";
import type { GarmentDraft } from "../workflow/types.ts";

/** Family headings for the garment list, in the order they are shown. */
const FAMILY_LABELS: Record<string, string> = {
  blouse: "Blouses",
  kameez: "Salwar suits",
  salwar: "Salwar suits",
  chudidar: "Salwar suits",
  shirt: "Shirts & kurtas",
  kurta: "Shirts & kurtas",
  skirt: "Skirts & petticoats",
  petticoat: "Skirts & petticoats",
  trouser: "Trousers",
};
const GROUP_ORDER = ["Blouses", "Salwar suits", "Shirts & kurtas", "Skirts & petticoats", "Trousers"];

export function groupDrafts(drafts: readonly GarmentDraft[]): [string, GarmentDraft[]][] {
  const groups = new Map<string, GarmentDraft[]>();
  for (const d of drafts) {
    const g = FAMILY_LABELS[d.garment_family] ?? "Other garments";
    groups.set(g, [...(groups.get(g) ?? []), d]);
  }
  const rank = (g: string) => (GROUP_ORDER.includes(g) ? GROUP_ORDER.indexOf(g) : GROUP_ORDER.length);
  return [...groups.entries()]
    .sort(([a], [b]) => rank(a) - rank(b) || a.localeCompare(b))
    .map(([g, ds]) => [g, [...ds].sort((x, y) => x.display_name.localeCompare(y.display_name))]);
}

export function ProjectsPage({
  services,
  tenant,
  navigate,
}: {
  services: Services;
  tenant: TenantSummary;
  navigate: (r: Route) => void;
}) {
  const [projects, setProjects] = useState<readonly ProjectSummary[] | null>(null);
  const [drafts, setDrafts] = useState<readonly GarmentDraft[]>([]);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    services.listProjects(tenant.tenantId).then(setProjects, () => setError("Projects could not be loaded."));
  }, [services, tenant]);
  useEffect(() => {
    const wf = services.workflow?.(tenant);
    wf?.garmentDrafts().then(setDrafts, () => setDrafts([]));
  }, [services, tenant]);
  if (error !== null) return <ErrorState detail={error} />;
  if (projects === null) return <LoadingState label="projects" />;
  const open = (projectId: string) => navigate({ name: "project", projectId, step: "brief" });
  const canCreate = services.createProject !== undefined;
  return (
    <>
      {canCreate && (
        <StartPattern
          drafts={drafts}
          create={(input) => services.createProject!(tenant.tenantId, input)}
          onCreated={(p, start) => {
            setPendingStart(p.projectId, start);
            setProjects([p, ...projects]);
            open(p.projectId);
          }}
        />
      )}
      <section className="card">
        <h2>{canCreate ? "Your projects" : "Projects"}</h2>
        {projects.length === 0 ? (
          <p className="muted">
            {canCreate ? "No projects yet. Start a new pattern above." : "No projects yet."}
          </p>
        ) : (
          <table>
            <thead>
              <tr>
                <th scope="col">Name</th>
                <th scope="col">Garment</th>
                <th scope="col">Revision status</th>
                <th scope="col">Restrictions</th>
              </tr>
            </thead>
            <tbody>
              {projects.map((p) => (
                <tr key={p.projectId}>
                  <td>
                    <button type="button" className="link" onClick={() => open(p.projectId)}>
                      {p.name}
                    </button>
                  </td>
                  <td>{p.garmentFamily}</td>
                  <td>{p.revisionStatus}</td>
                  <td>{p.restrictionLabels.includes(SYNTHETIC_LABEL) ? "Synthetic — not for production" : "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </>
  );
}

function StartPattern({
  drafts,
  create,
  onCreated,
}: {
  drafts: readonly GarmentDraft[];
  create: (input: { name: string; garmentFamily: string }) => Promise<ProjectSummary>;
  onCreated: (p: ProjectSummary, start: { text: string; draftId: string }) => void;
}) {
  const [text, setText] = useState("");
  const [draftId, setDraftId] = useState("");
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const textRef = useRef<HTMLTextAreaElement>(null);
  const groups = useMemo(() => groupDrafts(drafts), [drafts]);
  const chosen = drafts.find((d) => d.draft_id === draftId);

  const pick = (id: string) => {
    setDraftId(id);
    setProblem(null);
    textRef.current?.scrollIntoView?.({ block: "center", behavior: "smooth" });
    textRef.current?.focus();
  };

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const t = text.trim();
    if (t === "" && chosen === undefined) {
      setProblem("Describe the garment, or choose it from the list.");
      return;
    }
    const projectName = name.trim() || chosen?.display_name || t.split(/[,\n:;]| - | — | – |\. /)[0]!.slice(0, 60).trim() || "New garment";
    setBusy(true);
    setProblem(null);
    create({ name: projectName, garmentFamily: chosen?.garment_family ?? "garment" }).then(
      (p) => {
        setBusy(false);
        onCreated(p, { text: t, draftId });
      },
      () => {
        setBusy(false);
        setProblem("The pattern could not be started.");
      },
    );
  };

  return (
    <section className="card start-pattern">
      <h1>New pattern</h1>
      <p className="muted">
        Describe the garment and its measurements, or choose it from the list. You check every value before the
        pattern is drafted.
      </p>
      <form onSubmit={submit} aria-label="New pattern">
        <label className="start-text">
          Garment details
          <textarea
            ref={textRef}
            rows={4}
            value={text}
            maxLength={8000}
            onChange={(e) => setText(e.target.value)}
            placeholder="e.g. Saree blouse for Riya — chest 87 cm, waist 68 cm, full length 33 cm, shoulder 16.5 cm, sleeve with shoulder 40 cm, sleeve round 24 cm"
          />
        </label>
        <div className="start-row">
          <label>
            Garment
            <select value={draftId} onChange={(e) => setDraftId(e.target.value)}>
              <option value="">Let the assistant choose from the details</option>
              {groups.map(([g, ds]) => (
                <optgroup key={g} label={g}>
                  {ds.map((d) => (
                    <option key={d.draft_id} value={d.draft_id}>
                      {d.display_name}
                    </option>
                  ))}
                </optgroup>
              ))}
            </select>
          </label>
          <label>
            Project name (optional)
            <input
              value={name}
              maxLength={200}
              onChange={(e) => setName(e.target.value)}
              placeholder={chosen ? chosen.display_name : "e.g. Riya — saree blouse"}
            />
          </label>
          <button type="submit" className="primary" disabled={busy}>
            {busy ? "Starting…" : "Start pattern"}
          </button>
        </div>
        {problem !== null && <p role="alert">{problem}</p>}
      </form>
      {drafts.length > 0 && (
        <div className="garment-catalogue">
          <h2>All garments ({drafts.length})</h2>
          {groups.map(([g, ds]) => (
            <div key={g} className="garment-group">
              <h3>{g}</h3>
              <ul>
                {ds.map((d) => (
                  <li key={d.draft_id}>
                    <button
                      type="button"
                      className={d.draft_id === draftId ? "garment-card chosen" : "garment-card"}
                      aria-pressed={d.draft_id === draftId}
                      onClick={() => pick(d.draft_id)}
                    >
                      <strong>{d.display_name}</strong>
                      <span>{d.description}</span>
                      <small>Needs: {d.measurements.map((m) => m.label.toLowerCase()).join(", ")}</small>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      )}
    </section>
  );
}
