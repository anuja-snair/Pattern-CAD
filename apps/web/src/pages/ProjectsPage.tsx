import { useEffect, useRef, useState, type FormEvent } from "react";
import type { Route } from "../routes.ts";
import {
  SYNTHETIC_LABEL,
  type ProjectSummary,
  type Services,
  type TenantSummary,
} from "../services.ts";
import { ErrorState, LoadingState } from "../shell/StateViews.tsx";
import { setPendingStart } from "../workflow/startHandoff.ts";

export function ProjectsPage({
  services,
  tenant,
  navigate,
}: {
  services: Services;
  tenant: TenantSummary;
  navigate: (r: Route) => void;
}) {
  const [projects, setProjects] = useState<readonly ProjectSummary[] | null>(
    null,
  );
  const [error, setError] = useState<string | null>(null);
  const canCreate = services.createProject !== undefined;
  useEffect(() => {
    if (canCreate) return; // the workstation has no project list
    services
      .listProjects(tenant.tenantId)
      .then(setProjects, () => setError("Projects could not be loaded."));
  }, [services, tenant, canCreate]);
  const open = (projectId: string) =>
    navigate({ name: "project", projectId, step: "brief" });
  if (canCreate) {
    // Workstation: no projects to manage — describe or pick a garment and start.
    return (
      <StartPattern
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
                  <button
                    type="button"
                    className="link"
                    onClick={() => open(p.projectId)}
                  >
                    {p.name}
                  </button>
                </td>
                <td>{p.garmentFamily}</td>
                <td>{p.revisionStatus}</td>
                <td>
                  {p.restrictionLabels.includes(SYNTHETIC_LABEL)
                    ? "Synthetic — not for production"
                    : "—"}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

function StartPattern({
  create,
  onCreated,
}: {
  create: (input: {
    name: string;
    garmentFamily: string;
  }) => Promise<ProjectSummary>;
  onCreated: (
    p: ProjectSummary,
    start: { text: string; draftId: string },
  ) => void;
}) {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const textRef = useRef<HTMLTextAreaElement>(null);

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const t = text.trim();
    if (t === "") {
      setProblem("Describe the garment you want to make.");
      textRef.current?.focus();
      return;
    }
    // Named automatically from the description (projects are not shown on the workstation).
    const name =
      t
        .split(/[,\n:;]| - | — | – |\. /)[0]!
        .slice(0, 60)
        .trim() || "New garment";
    setBusy(true);
    setProblem(null);
    create({ name, garmentFamily: "garment" }).then(
      (p) => {
        setBusy(false);
        onCreated(p, { text: t, draftId: "" });
      },
      () => {
        setBusy(false);
        setProblem("The pattern could not be started.");
      },
    );
  };

  return (
    <section className="start-pattern" aria-labelledby="start-title">
      <h1 id="start-title">Describe the garment. Get the pattern.</h1>
      <p className="lede">
        A book garment, a mix of two, or a design of your own — say what you
        want made and the measurements you have. You check every value before
        the pattern is drafted.
      </p>
      <form onSubmit={submit} aria-label="New pattern">
        <div className="pattern-sheet">
          <label className="start-text">
            Garment details
            <textarea
              ref={textRef}
              rows={5}
              value={text}
              maxLength={8000}
              onChange={(e) => setText(e.target.value)}
              placeholder="e.g. Fitted dress with a shirt collar, puff sleeves, front ties and an A-line skirt — bust 86 cm, waist 70 cm"
            />
          </label>
          <div className="start-row">
            <button type="submit" className="primary" disabled={busy}>
              {busy ? "Starting…" : "Start pattern"}
            </button>
            {problem !== null && <p role="alert">{problem}</p>}
          </div>
        </div>
        <div className="examples" aria-label="Try an example">
          <span className="muted">Try</span>
          {EXAMPLES.map((ex) => (
            <button
              key={ex}
              type="button"
              className="chip"
              onClick={() => {
                setText(ex);
                textRef.current?.focus();
              }}
            >
              {ex}
            </button>
          ))}
        </div>
      </form>
    </section>
  );
}

const EXAMPLES = [
  "Saree blouse with full sleeves",
  "Salwar kameez, chest 86 cm",
  "Jodhpuri coat",
  "Sleeveless dress with a V neck and a full circle skirt",
];
