import { DescribeScreen } from "../workflow/DescribeScreen.tsx";
import type {
  CommandContext,
  CommandId,
  InvocationSource,
} from "@pattern-cad/command-registry";
import { useEffect, useState } from "react";
import { Workspace } from "../cad/Workspace.tsx";
import { PROJECT_STEPS, type ProjectStep, type Route } from "../routes.ts";
import {
  SYNTHETIC_LABEL,
  type ProjectSummary,
  type Services,
  type TenantSummary,
} from "../services.ts";
import {
  EmptyState,
  LoadingState,
  SyntheticBanner,
} from "../shell/StateViews.tsx";
import { InterchangeScreen } from "../interchange/InterchangeScreen.tsx";
import { ApprovalScreen } from "../workflow/ApprovalScreen.tsx";
import { MeasurementsScreen } from "../workflow/MeasurementsScreen.tsx";
import { PlanReviewScreen } from "../workflow/PlanReviewScreen.tsx";
import { StyleScreen } from "../workflow/StyleScreen.tsx";
import { ValidationScreen } from "../workflow/ValidationScreen.tsx";
import type { WorkflowServices } from "../workflow/types.ts";

type StepStatus = "complete" | "warning" | "blocking" | "not_started";

/** Step badges derive from typed workflow records, never from UI flags. */
function useStepStatus(
  workflow: WorkflowServices | undefined,
  projectId: string,
  step: ProjectStep,
): Partial<Record<ProjectStep, StepStatus>> {
  const [st, setSt] = useState<Partial<Record<ProjectStep, StepStatus>>>({});
  useEffect(() => {
    if (workflow === undefined) return;
    let live = true;
    Promise.allSettled([
      workflow.latestBodyProfile(projectId),
      workflow.latestStyle(projectId),
    ]).then(([b, s]) => {
      if (!live) return;
      const have = (r: PromiseSettledResult<unknown>) =>
        r.status === "fulfilled" && r.value !== null;
      setSt({
        measurements: have(b) ? "complete" : "blocking",
        style: have(s) ? "complete" : "blocking",
        generation: have(b) && have(s) ? "not_started" : "blocking",
      });
    });
    return () => {
      live = false;
    };
  }, [workflow, projectId, step]);
  return st;
}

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
  const [project, setProject] = useState<ProjectSummary | null | undefined>(
    undefined,
  );
  const [workflow] = useState(() => services.workflow?.(tenant));
  const kernel = services.cadKernelFor?.(projectId) ?? services.cadKernel;
  const status = useStepStatus(workflow, projectId, step);
  useEffect(() => {
    services.listProjects(tenant.tenantId).then(
      (ps) => setProject(ps.find((p) => p.projectId === projectId) ?? null),
      () => setProject(null),
    );
  }, [services, tenant, projectId]);
  if (project === undefined) return <LoadingState label="project" />;
  // Same response for missing and other-tenant projects: do not leak existence.
  if (project === null)
    return (
      <EmptyState
        title="Project not available"
        detail="It does not exist or you lack access."
      />
    );
  const current = PROJECT_STEPS.find((s) => s.step === step)!;
  if (services.simple && workflow !== undefined) {
    // Workstation: just the garment → pattern screen, no project name or steps.
    return (
      <div className="project simple">
        <button
          type="button"
          className="link back"
          onClick={() => navigate({ name: "projects" })}
        >
          ← All garments
        </button>
        <DescribeScreen projectId={projectId} workflow={workflow} />
      </div>
    );
  }
  return (
    <div className="project">
      {project.restrictionLabels.includes(SYNTHETIC_LABEL) && (
        <SyntheticBanner />
      )}
      <h1>{project.name}</h1>
      <nav aria-label="Project steps">
        <ol className="stepper">
          {PROJECT_STEPS.map((s) => (
            <li key={s.step}>
              <button
                type="button"
                aria-current={s.step === step ? "step" : undefined}
                data-status={status[s.step] ?? "not_started"}
                aria-label={`${s.title} — ${(status[s.step] ?? "not_started").replace("_", " ")}`}
                onClick={() =>
                  navigate({ name: "project", projectId, step: s.step })
                }
              >
                {s.title}
              </button>
            </li>
          ))}
        </ol>
      </nav>
      {step === "pattern" ? (
        <Workspace ctx={ctx} run={run} kernel={kernel} />
      ) : step === "export" ? (
        <InterchangeScreen bridge={kernel?.interchange} />
      ) : workflow !== undefined && step === "brief" ? (
        <DescribeScreen projectId={projectId} workflow={workflow} />
      ) : workflow !== undefined && step === "measurements" ? (
        <MeasurementsScreen projectId={projectId} workflow={workflow} />
      ) : workflow !== undefined && step === "style" ? (
        <StyleScreen projectId={projectId} workflow={workflow} />
      ) : workflow !== undefined && step === "generation" ? (
        <PlanReviewScreen projectId={projectId} workflow={workflow} />
      ) : workflow !== undefined && step === "validation" ? (
        <ValidationScreen projectId={projectId} workflow={workflow} />
      ) : workflow !== undefined && step === "approval" ? (
        <ApprovalScreen projectId={projectId} workflow={workflow} />
      ) : (
        <EmptyState
          title={current.title}
          detail={`Specified; screen implemented by ${current.issue} (${current.owner}).`}
        />
      )}
    </div>
  );
}
