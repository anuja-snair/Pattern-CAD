import { useEffect, useState } from "react";
import type { Route } from "../routes.ts";
import { SYNTHETIC_LABEL, type ProjectSummary, type Services, type TenantSummary } from "../services.ts";
import { EmptyState, ErrorState, LoadingState } from "../shell/StateViews.tsx";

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
  if (projects.length === 0) return <EmptyState title="No projects yet" detail="Create a project to begin." />;
  return (
    <section className="card">
      <h1>Projects</h1>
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
                  onClick={() => navigate({ name: "project", projectId: p.projectId, step: "brief" })}
                >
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
    </section>
  );
}
