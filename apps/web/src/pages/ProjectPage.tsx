import type { CommandContext, CommandId, InvocationSource } from "@pattern-cad/command-registry";
import { useEffect, useState } from "react";
import { Workspace } from "../cad/Workspace.tsx";
import { PROJECT_STEPS, type ProjectStep, type Route } from "../routes.ts";
import { SYNTHETIC_LABEL, type ProjectSummary, type Services, type TenantSummary } from "../services.ts";
import { EmptyState, LoadingState, SyntheticBanner } from "../shell/StateViews.tsx";

export function ProjectPage({
  services,
  tenant,
  projectId,
  step,
  navigate,
  ctx,
  run,
}: {
  services: Services;
  tenant: TenantSummary;
  projectId: string;
  step: ProjectStep;
  navigate: (r: Route) => void;
  ctx: CommandContext;
  run: (id: CommandId, s: InvocationSource) => void;
}) {
  const [project, setProject] = useState<ProjectSummary | null | undefined>(undefined);
  useEffect(() => {
    services
      .listProjects(tenant.tenantId)
      .then((ps) => setProject(ps.find((p) => p.projectId === projectId) ?? null), () => setProject(null));
  }, [services, tenant, projectId]);
  if (project === undefined) return <LoadingState label="project" />;
  // Same response for missing and other-tenant projects: do not leak existence.
  if (project === null) return <EmptyState title="Project not available" detail="It does not exist or you lack access." />;
  const current = PROJECT_STEPS.find((s) => s.step === step)!;
  return (
    <div className="project">
      {project.restrictionLabels.includes(SYNTHETIC_LABEL) && <SyntheticBanner />}
      <h1>{project.name}</h1>
      <nav aria-label="Project steps">
        <ol className="stepper">
          {PROJECT_STEPS.map((s) => (
            <li key={s.step}>
              <button
                type="button"
                aria-current={s.step === step ? "step" : undefined}
                onClick={() => navigate({ name: "project", projectId, step: s.step })}
              >
                {s.title}
              </button>
            </li>
          ))}
        </ol>
      </nav>
      {step === "pattern" ? (
        <Workspace ctx={ctx} run={run} kernel={services.cadKernel} />
      ) : (
        <EmptyState title={current.title} detail={`Specified; screen implemented by ${current.issue} (${current.owner}).`} />
      )}
    </div>
  );
}
