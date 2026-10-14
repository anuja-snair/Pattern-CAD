import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import type { Route } from "../routes.ts";
import { SYNTHETIC_LABEL, type ProjectSummary, type Services, type TenantSummary } from "../services.ts";
import { ErrorState, LoadingState } from "../shell/StateViews.tsx";
import { GarmentArt, shortName } from "../garments/GarmentArt.tsx";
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
  trouser: "Trousers & pyjamas",
  pyjama: "Trousers & pyjamas",
  frock: "Frocks",
  shorts: "Shorts & knickers",
  knicker: "Shorts & knickers",
};
const GROUP_ORDER = ["Blouses", "Salwar suits", "Shirts & kurtas", "Skirts & petticoats", "Frocks", "Trousers & pyjamas", "Shorts & knickers"];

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
  const canCreate = services.createProject !== undefined;
  useEffect(() => {
    if (canCreate) return; // the workstation has no project list
    services.listProjects(tenant.tenantId).then(setProjects, () => setError("Projects could not be loaded."));
  }, [services, tenant, canCreate]);
  useEffect(() => {
    const wf = services.workflow?.(tenant);
    wf?.garmentDrafts().then(setDrafts, () => setDrafts([]));
  }, [services, tenant]);
  const open = (projectId: string) => navigate({ name: "project", projectId, step: "brief" });
  if (canCreate) {
    // Workstation: no projects to manage — describe or pick a garment and start.
    return (
      <StartPattern
        drafts={drafts}
        create={(input) => services.createProject!(tenant.tenantId, input)}
        onCreated={(p, start) => {
          setPendingStart(p.projectId, start);
          open(p.projectId);
        }}
      />
    );
  }
  if (error !== null) return <ErrorState detail={error} />;
  if (projects === null) return <LoadingState label="projects" />;
  return (
    <section className="card">
      <h1>Projects</h1>
      {projects.length === 0 ? (
        <p className="muted">No projects yet.</p>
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
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const textRef = useRef<HTMLTextAreaElement>(null);
  const ordered = useMemo(() => groupDrafts(drafts).flatMap(([, ds]) => ds), [drafts]);
  const chosen = drafts.find((d) => d.draft_id === draftId);

  const pick = (id: string) => {
    setDraftId(id === draftId ? "" : id);
    setProblem(null);
  };

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const t = text.trim();
    if (t === "" && chosen === undefined) {
      setProblem("Describe the garment, or pick one of the garments below.");
      textRef.current?.focus();
      return;
    }
    // Named automatically (projects are not shown on the workstation).
    const name = chosen?.display_name || t.split(/[,\n:;]| - | — | – |\. /)[0]!.slice(0, 60).trim() || "New garment";
    setBusy(true);
    setProblem(null);
    create({ name, garmentFamily: chosen?.garment_family ?? "garment" }).then(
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
      <form onSubmit={submit} aria-label="New pattern">
        <label className="start-text">
          Garment details
          <textarea
            ref={textRef}
            rows={3}
            value={text}
            maxLength={8000}
            onChange={(e) => setText(e.target.value)}
            placeholder="e.g. Saree blouse — chest 87 cm, waist 68 cm, full length 33 cm, shoulder 16.5 cm, sleeve with shoulder 40 cm, sleeve round 24 cm"
          />
        </label>
        <div className="start-row">
          <button type="submit" className="primary" disabled={busy}>
            {busy ? "Starting…" : chosen ? `Start ${shortName(chosen.draft_id, chosen.display_name).toLowerCase()} pattern` : "Start pattern"}
          </button>
          <span className="muted">
            {chosen ? "Picked below — click it again to let the assistant choose." : "Pick a garment below, or let the assistant choose from your details."}
          </span>
        </div>
        {problem !== null && <p role="alert">{problem}</p>}
      </form>
      {ordered.length > 0 && (
        <ul className="garment-gallery" aria-label="Garments you can make">
          {ordered.map((d) => (
            <li key={d.draft_id}>
              <button
                type="button"
                className="garment-tile"
                aria-pressed={d.draft_id === draftId}
                onClick={() => pick(d.draft_id)}
              >
                <GarmentArt draftId={d.draft_id} title={d.display_name} />
                <span>{shortName(d.draft_id, d.display_name)}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
