/** Wire types of pattern_interchange reports (interchange-inspection/0.1, interchange-round-trip/0.1). */

export type Units = "Millimetre" | "Centimetre" | "Metre" | "Inch";

export interface Ambiguity {
  readonly code: string;
  readonly piece?: string;
  readonly detail: string;
  readonly blocking: boolean;
}

export interface CandidatePiece {
  readonly block: string;
  readonly name: string | null;
  readonly code: string | null;
  readonly cut_quantity: string | null;
  readonly material: string | null;
  readonly mirror: string | null;
  readonly piece_id: string | null;
  readonly inserts: number;
  readonly perimeter: { readonly closed: boolean; readonly vertex_count: number; readonly has_arcs: boolean; readonly length_mm: number | null } | null;
  readonly counts: { readonly internal: number; readonly grain: number; readonly notch: number; readonly drill: number; readonly text: number };
  readonly annotations: readonly string[];
  readonly unclassified_layers: Readonly<Record<string, number>>;
}

export interface InspectionReport {
  readonly schema_version: "interchange-inspection/0.1";
  readonly profile: string;
  readonly units: { readonly resolved: Units | null; readonly source: "explicit" | "header" | "unresolved"; readonly header_insunits: number | null };
  readonly pieces: readonly CandidatePiece[];
  readonly ambiguities: readonly Ambiguity[];
  readonly unsupported_entities: Readonly<Record<string, number>>;
  readonly warnings: readonly string[];
  readonly importable: boolean;
}

export interface Loss {
  readonly piece_code: string;
  readonly feature: string;
  readonly classification: "exact" | "transformed" | "approximated" | "unsupported" | "ambiguous";
  readonly detail: string;
}

export interface RoundTripReport {
  readonly schema_version: "interchange-round-trip/0.1";
  readonly export: {
    readonly profile: string;
    readonly units: string;
    readonly source_revision_id: string;
    readonly engine_version: string;
    readonly tolerance_profile: string;
    readonly curve_approximation_mm: number;
    readonly piece_count: number;
    readonly restriction_labels: readonly string[];
    readonly losses: readonly Loss[];
    readonly sha256: string;
  };
  readonly inspection: InspectionReport;
  readonly checks: readonly { piece_code: string; check: string; expected: string; actual: string; ok: boolean }[];
  readonly perimeter_length_delta_mm: readonly (readonly [string, number])[];
  readonly passed: boolean;
}

export type UnitsChoice = "mm" | "cm" | "m" | "in" | null;

export interface InterchangeBridge {
  inspect(text: string, units: UnitsChoice): Promise<InspectionReport>;
  export(): Promise<{ dxf: string; report: RoundTripReport }>;
}
