import {
  availability,
  COMMANDS_BY_ID,
  type CommandContext,
  type CommandId,
  type InvocationSource,
} from "@pattern-cad/command-registry";
import { useCallback, useEffect, useState } from "react";
import { CadCanvas } from "../cad/CadCanvas.tsx";
import type { CadKernel } from "../cad/kernel.ts";
import type { Pt } from "../cad/camera.ts";
import { PROJECT_STEPS, type ProjectStep, type Route } from "../routes.ts";
import { SYNTHETIC_LABEL, type ProjectSummary, type Services, type TenantSummary } from "../services.ts";
import { EmptyState, LoadingState, SyntheticBanner } from "../shell/StateViews.tsx";

function CommandButton({
  id,
  ctx,
  run,
}: {
  id: CommandId;
  ctx: CommandContext;
  run: (id: CommandId, s: InvocationSource) => void;
}) {
  const def = COMMANDS_BY_ID.get(id)!;
  const a = availability(def, ctx);
  return (
    <button
      type="button"
      data-command-id={id}
      aria-disabled={!a.enabled}
      title={a.enabled ? def.description : a.reason}
      onClick={() => run(id, "button")}
    >
      {def.title}
    </button>
  );
}

function fmt(p: Pt | null): string {
  return p === null ? "—" : `X ${p[0].toFixed(2)} mm · Y ${p[1].toFixed(2)} mm`;
}

function Workspace({
  ctx,
  run,
  kernel,
}: {
  ctx: CommandContext;
  run: (id: CommandId, s: InvocationSource) => void;
  kernel: CadKernel | undefined;
}) {
  const [status, setStatus] = useState<{ zoom: string; cursor: Pt | null; deviationMm: number | null }>({
    zoom: "100%",
    cursor: null,
    deviationMm: null,
  });
  const onStatus = useCallback((s: typeof status) => setStatus(s), []);
  return (
    <div className="workspace">
      <div className="ws-top" role="toolbar" aria-label="Project commands">
        {(["history.undo", "history.redo", "project.save", "validation.run", "view.zoom", "view.fit_piece"] as const).map((id) => (
          <CommandButton key={id} id={id} ctx={ctx} run={run} />
        ))}
      </div>
      <nav className="ws-left" aria-label="Tools">
        {(["selection.piece", "selection.segment", "selection.anchor", "anchor.move", "measure.distance"] as const).map(
          (id) => (
            <CommandButton key={id} id={id} ctx={ctx} run={run} />
          ),
        )}
      </nav>
      <section className="ws-canvas" aria-label="Model-space canvas">
        {kernel === undefined ? (
          <p>No kernel is available in this browser session; open the project in the desktop app.</p>
        ) : (
          <CadCanvas kernel={kernel} onStatus={onStatus} />
        )}
      </section>
      <aside className="ws-right" aria-label="Inspector">
        <h3>Inspector</h3>
        <p>Nothing selected.</p>
      </aside>
      <div className="ws-bottom" aria-label="Prompt rail">
        <span>Choose a tool.</span> <span data-testid="zoom">Zoom {status.zoom}</span> ·{" "}
        <span data-testid="cursor">{fmt(status.cursor)}</span> · Units: mm · Tolerance profile: SYNTHETIC_DEV v1
        {status.deviationMm !== null && <> · Display tolerance {status.deviationMm.toPrecision(2)} mm</>}
      </div>
    </div>
  );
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
