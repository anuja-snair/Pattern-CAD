import { useEffect, useState, type FormEvent } from "react";
import type { Route } from "../routes.ts";
import { SYNTHETIC_LABEL, type ProjectSummary, type Services, type TenantSummary } from "../services.ts";
import { ErrorState, LoadingState } from "../shell/StateViews.tsx";

/** Garment families a new project can start from (the draft catalogue's families). */
export const NEW_PROJECT_FAMILIES = [
  { code: "trouser", label: "Trousers / pants" },
  { code: "skirt", label: "Skirt" },
] as const;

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
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    services.listProjects(tenant.tenantId).then(setProjects, () => setError("Projects could not be loaded."));
  }, [services, tenant]);
  if (error !== null) return <ErrorState detail={error} />;
  if (projects === null) return <LoadingState label="projects" />;
  const open = (projectId: string) => navigate({ name: "project", projectId, step: "brief" });
  return (
    <section className="card">
      <h1>Projects</h1>
      {services.createProject !== undefined && (
        <NewProjectForm
          create={(input) => services.createProject!(tenant.tenantId, input)}
          onCreated={(p) => {
            setProjects([p, ...projects]);
            open(p.projectId);
          }}
        />
      )}
      {projects.length === 0 ? (
        <p className="muted">
          {services.createProject !== undefined
            ? "No projects yet. Create one above to describe a garment and draft its pattern."
            : "No projects yet."}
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
  );
}

function NewProjectForm({
  create,
  onCreated,
}: {
  create: (input: { name: string; garmentFamily: string }) => Promise<ProjectSummary>;
  onCreated: (p: ProjectSummary) => void;
}) {
  const [name, setName] = useState("");
  const [family, setFamily] = useState<string>(NEW_PROJECT_FAMILIES[0].code);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const submit = (e: FormEvent) => {
    e.preventDefault();
    const trimmed = name.trim();
    if (trimmed === "") {
      setProblem("Give the project a name.");
      return;
    }
    setBusy(true);
    setProblem(null);
    create({ name: trimmed, garmentFamily: family }).then(
      (p) => {
        setBusy(false);
        setName("");
        onCreated(p);
      },
      () => {
        setBusy(false);
        setProblem("The project could not be created.");
      },
    );
  };
  return (
    <form className="new-project" onSubmit={submit} aria-label="New project">
      <label>
        Project name
        <input value={name} maxLength={200} onChange={(e) => setName(e.target.value)} placeholder="e.g. Riya — skirt" />
      </label>
      <label>
        Garment
        <select value={family} onChange={(e) => setFamily(e.target.value)}>
          {NEW_PROJECT_FAMILIES.map((f) => (
            <option key={f.code} value={f.code}>
              {f.label}
            </option>
          ))}
        </select>
      </label>
      <button type="submit" disabled={busy}>
        {busy ? "Creating…" : "New project"}
      </button>
      {problem !== null && <p role="alert">{problem}</p>}
    </form>
  );
}
