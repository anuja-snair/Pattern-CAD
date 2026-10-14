/**
 * Host-provided services. The shell talks to these interfaces only; the demo
 * implementation is in-memory metadata with NO pattern geometry. Real
 * implementations (API client P1-033, Tauri bridge P1-009) are injected.
 */
import type { CommandInvocation } from "@pattern-cad/command-registry";
import { defaultKernel, prototypeDraftKernel, type CadKernel } from "./cad/kernel.ts";
import { isTauri } from "./nativeBridge.ts";
import { apiWorkflow } from "./workflow/apiClient.ts";
import { demoWorkflow } from "./workflow/demo.ts";
import type { WorkflowServices } from "./workflow/types.ts";

export interface TenantSummary {
  readonly tenantId: string;
  readonly displayName: string;
}

export interface ProjectSummary {
  readonly projectId: string;
  readonly name: string;
  readonly garmentFamily: string;
  readonly revisionStatus: "working" | "submitted" | "approved" | "production_ready" | "superseded" | "rejected";
  readonly restrictionLabels: readonly string[];
}

export interface Services {
  listTenants(): Promise<readonly TenantSummary[]>;
  listProjects(tenantId: string): Promise<readonly ProjectSummary[]>;
  /** Receives every dispatched command invocation (bridge to the Rust kernel). */
  sendCommand(invocation: CommandInvocation): void;
  /** Source of canvas projections (desktop kernel or the synthetic fixture). */
  readonly cadKernel?: CadKernel;
  /** Per-project projection source; falls back to `cadKernel`. */
  readonly cadKernelFor?: (projectId: string) => CadKernel | undefined;
  /** Operator workflow API for the selected tenant (explicit tenant context). */
  readonly workflow?: (tenant: TenantSummary) => WorkflowServices;
  /** Create a project (live control plane only; absent in the browser demo). */
  readonly createProject?: (tenantId: string, input: NewProject) => Promise<ProjectSummary>;
  /** Workstation: describe → pattern only; projects and workflow steps are not shown. */
  readonly simple?: boolean;
}

export interface NewProject {
  readonly name: string;
  readonly garmentFamily: string;
}

export const SYNTHETIC_LABEL = "SYNTHETIC_NOT_FOR_PRODUCTION";
/** SPIKE-001 internal-prototype draft project (browser demo only). */
export const PROTOTYPE_PROJECT_ID = "9d2b7c40-5a1e-4f3b-8c6d-2e7f1a0b3c94";

export function demoServices(sink: (i: CommandInvocation) => void = () => {}): Services {
  const tenants: TenantSummary[] = [
    { tenantId: "0b6f2c56-1d7e-4c51-9a0d-5d1f0d1a3a01", displayName: "Demo Atelier (synthetic)" },
  ];
  const projects: ProjectSummary[] = [
    {
      projectId: "5f0c4a8e-7c1b-4d2e-9f3a-1b2c3d4e5f60",
      name: "Mock trouser — pipeline fixture",
      garmentFamily: "trouser",
      revisionStatus: "working",
      restrictionLabels: [SYNTHETIC_LABEL],
    },
    {
      projectId: PROTOTYPE_PROJECT_ID,
      name: "Pleated pants — internal prototype draft (not for production)",
      garmentFamily: "trouser",
      revisionStatus: "working",
      restrictionLabels: [SYNTHETIC_LABEL],
    },
  ];
  const prototype = isTauri() ? undefined : prototypeDraftKernel();
  return {
    listTenants: () => Promise.resolve(tenants),
    listProjects: (tenantId) =>
      Promise.resolve(tenants.some((t) => t.tenantId === tenantId) ? projects : []),
    sendCommand: sink,
    cadKernel: defaultKernel(),
    cadKernelFor: (projectId) => (projectId === PROTOTYPE_PROJECT_ID ? prototype : undefined),
    workflow: () =>
      demoWorkflow([
        {
          revision_id: "7b1d9c2e-0f4a-4d6b-8e3c-5a2f1b0c9d81",
          parent_revision_id: null,
          status: "working",
          // SHA-256 of fixtures/mock_trouser/mock_trouser_phase1.pattx.
          artifact_sha256: "3d7e063689df503ed489cb4d33d49428f7308207b16309b5bad3db7815e8b909",
          restriction_labels: [SYNTHETIC_LABEL],
          engine_version: "0.1.0",
          created_at: "2026-10-11T00:00:00Z",
        },
      ]),
  };
}

/**
 * Development only: talk to a local control plane with development identity
 * headers (the server refuses that mode in production; R-0009 keeps the
 * shipped web UI in demo mode until an identity provider is chosen).
 */
export interface DevApiConfig {
  readonly baseUrl: string;
  readonly tenantId: string;
  readonly actorId: string;
  readonly roles: string;
  /** Shown as the organisation name (defaults to the development label). */
  readonly displayName?: string;
  /** The single-user workstation install (see `Services.simple`). */
  readonly simple?: boolean;
}

export function devApiServices(cfg: DevApiConfig, sink: (i: CommandInvocation) => void = () => {}): Services {
  const devHeaders = { "X-Actor-Id": cfg.actorId, "X-Roles": cfg.roles };
  const wf = apiWorkflow(cfg.baseUrl, { tenantId: cfg.tenantId, bearer: null, devHeaders });
  const base = cfg.baseUrl.replace(/\/+$/, "");
  return {
    listTenants: () =>
      Promise.resolve([{ tenantId: cfg.tenantId, displayName: cfg.displayName ?? "Development tenant (local API)" }]),
    listProjects: async (tenantId) => {
      const res = await fetch(`${base}/v1/projects`, { headers: { "X-Tenant-Id": tenantId, ...devHeaders } });
      if (!res.ok) throw new Error(`projects: HTTP ${res.status}`);
      const page = (await res.json()) as { items: ApiProject[] };
      return page.items.map(toSummary);
    },
    createProject: async (tenantId, input) => {
      const res = await fetch(`${base}/v1/projects`, {
        method: "POST",
        headers: { "X-Tenant-Id": tenantId, "Content-Type": "application/json", ...devHeaders },
        body: JSON.stringify({ name: input.name, garment_family: input.garmentFamily }),
      });
      if (!res.ok) throw new Error(`create project: HTTP ${res.status}`);
      return toSummary((await res.json()) as ApiProject);
    },
    sendCommand: sink,
    cadKernel: defaultKernel(),
    workflow: () => wf,
    ...(cfg.simple ? { simple: true } : {}),
  };
}

interface ApiProject {
  project_id: string;
  name: string;
  garment_family: string;
  restriction_labels: string[];
}

function toSummary(p: ApiProject): ProjectSummary {
  return {
    projectId: p.project_id,
    name: p.name,
    garmentFamily: p.garment_family,
    revisionStatus: "working",
    restrictionLabels: p.restriction_labels,
  };
}

/** What `GET /v1/evaluation/identity` returns on a private evaluation install. */
export interface EvaluationIdentity {
  readonly tenant_id: string;
  readonly display_name: string;
  readonly actor_id: string;
  readonly roles: string;
  readonly notice: string;
  readonly mode?: "evaluation" | "workstation";
}

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/**
 * SPIKE-004: a web UI served by a private evaluation install (localhost,
 * development identity) runs the live workflow; anywhere else the endpoint is
 * absent (404) and the read-only demo is used. Never throws.
 */
export async function detectEvaluation(f: typeof fetch = fetch): Promise<EvaluationIdentity | null> {
  try {
    const res = await f("/v1/evaluation/identity", { headers: { Accept: "application/json" } });
    if (!res.ok) return null;
    const body = (await res.json()) as Partial<EvaluationIdentity>;
    if (typeof body.tenant_id !== "string" || !UUID.test(body.tenant_id)) return null;
    if (typeof body.actor_id !== "string" || !UUID.test(body.actor_id)) return null;
    if (typeof body.roles !== "string" || typeof body.display_name !== "string") return null;
    return {
      tenant_id: body.tenant_id,
      actor_id: body.actor_id,
      roles: body.roles,
      display_name: body.display_name,
      notice: typeof body.notice === "string" ? body.notice : "",
      ...(body.mode === "workstation" ? { mode: "workstation" as const } : {}),
    };
  } catch {
    return null;
  }
}
