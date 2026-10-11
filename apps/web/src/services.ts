/**
 * Host-provided services. The shell talks to these interfaces only; the demo
 * implementation is in-memory metadata with NO pattern geometry. Real
 * implementations (API client P1-033, Tauri bridge P1-009) are injected.
 */
import type { CommandInvocation } from "@pattern-cad/command-registry";
import { defaultKernel, type CadKernel } from "./cad/kernel.ts";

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
}

export const SYNTHETIC_LABEL = "SYNTHETIC_NOT_FOR_PRODUCTION";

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
  ];
  return {
    listTenants: () => Promise.resolve(tenants),
    listProjects: (tenantId) =>
      Promise.resolve(tenants.some((t) => t.tenantId === tenantId) ? projects : []),
    sendCommand: sink,
    cadKernel: defaultKernel(),
  };
}
