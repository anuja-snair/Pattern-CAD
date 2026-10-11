/**
 * Browser demo without a control plane: registries come from the synthetic
 * Module 2 fixtures; everything that needs the server (assistant, storing a
 * confirmation, planning, approvals) answers `demo_read_only` instead of
 * imitating server rules in the browser.
 */
import measurementRegistry from "../../../../fixtures/mock_trouser/measurement_registry.json";
import productionReport from "../../../../fixtures/mock_trouser/production_report.json";
import styleRegistry from "../../../../fixtures/mock_trouser/style_registry.json";
import { WorkflowError, type ProductionReport, type Registries, type Revision, type WorkflowServices } from "./types.ts";

const readOnly = (what: string) =>
  Promise.reject(
    new WorkflowError({ status: 503, code: "demo_read_only", message: `${what} needs the control plane; this browser demo is read-only.` }),
  );

interface MDef {
  label: string;
  kind: string;
  requirement: string;
  applies_to?: string[];
  plausible_range?: { minimum_mm: number; maximum_mm: number };
}
interface SDef {
  code: string;
  label: string;
  value_type: { type: "choice" | "flag"; values?: string[] };
  required?: boolean;
}

export function demoRegistries(): Registries {
  const m = measurementRegistry as unknown as { registry_id: string; version: number; definitions: Record<string, MDef> };
  const s = styleRegistry as unknown as { registry_id: string; version: number; definitions: SDef[] };
  return {
    measurement_registry: `${m.registry_id}@${m.version}`,
    style_registry: `${s.registry_id}@${s.version}`,
    measurements: Object.entries(m.definitions)
      .filter(([, d]) => d.kind !== "classification")
      .map(([code, d]) => ({
        code,
        label: d.label,
        required: d.requirement === "required",
        minimum_mm: d.plausible_range?.minimum_mm ?? null,
        maximum_mm: d.plausible_range?.maximum_mm ?? null,
      })),
    style: s.definitions.map((d) => ({
      code: d.code,
      label: d.label,
      type: d.value_type.type,
      values: d.value_type.values ?? [],
      required: d.required === true,
    })),
  };
}

export function demoWorkflow(revisions: readonly Revision[] = []): WorkflowServices {
  return {
    mode: "demo",
    registries: () => Promise.resolve(demoRegistries()),
    intakeMeasurements: () => readOnly("The assistant"),
    confirmMeasurements: () => readOnly("Storing a confirmed profile"),
    latestBodyProfile: () => Promise.resolve(null),
    intakeStyle: () => readOnly("The assistant"),
    confirmStyle: () => readOnly("Storing a confirmed style"),
    latestStyle: () => Promise.resolve(null),
    proposePlan: () => readOnly("Planning"),
    listRevisions: () => Promise.resolve(revisions),
    // Kernel-generated report of the synthetic mock trouser (fixtures/mock_trouser/production_report.json).
    revisionValidation: (_p, rid) =>
      Promise.resolve({ revision_id: rid, production_candidate: true, report: productionReport as unknown as ProductionReport }),
    transition: () => readOnly("Approval"),
  };
}
