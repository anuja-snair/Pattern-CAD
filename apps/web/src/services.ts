/**
 * Host-provided services. The shell talks to these interfaces only; the demo
 * implementation is in-memory metadata with NO pattern geometry. Real
 * implementations (API client P1-033, Tauri bridge P1-009) are injected.
 */
import type { CommandInvocation } from "@pattern-cad/command-registry";
import { defaultKernel, prototypeDraftKernel, type CadKernel } from "./cad/kernel.ts";
import { isTauri } from "./nativeBridge.ts";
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
