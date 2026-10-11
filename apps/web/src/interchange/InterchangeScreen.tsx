/**
 * DXF output and Pattern Interchange Inspector (P1-049, P1-050; M1-052, M1-053).
 * Export shows the profile, the pre-export loss report and the semantic
 * round-trip checks before offering the file. The inspector requires an
 * explicit units decision and lists every ambiguity; nothing is guessed.
 */
import { useState } from "react";
import fixtureReport from "../../../../fixtures/interchange/mock_trouser_round_trip.json";
import type { InspectionReport, InterchangeBridge, RoundTripReport, UnitsChoice } from "./types.ts";

const LOSS_ORDER = ["ambiguous", "unsupported", "approximated", "transformed", "exact"] as const;

export function LossTable({ report }: { report: RoundTripReport }) {
  const losses = [...report.export.losses].sort((a, b) => LOSS_ORDER.indexOf(a.classification) - LOSS_ORDER.indexOf(b.classification));
  return (
    <table className="losses">
      <caption>Semantic loss report ({report.export.profile})</caption>
      <thead>
        <tr>
          <th>Piece</th>
          <th>Feature</th>
          <th>Classification</th>
          <th>Detail</th>
        </tr>
      </thead>
      <tbody>
        {losses.map((l, i) => (
          <tr key={i} data-class={l.classification}>
            <td>{l.piece_code}</td>
            <td>{l.feature}</td>
            <td>{l.classification}</td>
            <td>{l.detail}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

export function RoundTrip({ report }: { report: RoundTripReport }) {
  const failed = report.checks.filter((c) => !c.ok);
  return (
    <section aria-label="Round trip" data-passed={report.passed}>
      <h3>Re-read check: {report.passed ? "passed" : `${failed.length} difference(s)`}</h3>
      <p className="muted">
        {report.export.piece_count} piece(s) · units {report.export.units} · curves within {report.export.curve_approximation_mm} mm ·{" "}
        {report.export.tolerance_profile} · SHA-256 <code>{report.export.sha256.slice(0, 16)}…</code>
      </p>
      <ul className="checks">
        {report.checks.map((c, i) => (
          <li key={i} className={c.ok ? "ok" : "bad"}>
            {c.ok ? "✓" : "✗"} {c.piece_code} · {c.check.replaceAll("_", " ")}
            {!c.ok && (
              <>
                : expected <q>{c.expected}</q>, read <q>{c.actual}</q>
              </>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}

export function InspectionView({ report }: { report: InspectionReport }) {
  const blocking = report.ambiguities.filter((a) => a.blocking);
  return (
    <section aria-label="Inspection" data-importable={report.importable}>
      <h3>{report.importable ? "Ready to import" : `${blocking.length} decision(s) needed before import`}</h3>
      <p>
        Units: <strong>{report.units.resolved ?? "not resolved"}</strong> ({report.units.source}
        {report.units.header_insunits !== null ? `; file $INSUNITS = ${report.units.header_insunits}` : "; file declares none"}) · Profile{" "}
        {report.profile}
      </p>
      {report.ambiguities.length > 0 && (
        <ul className="ambiguities">
          {report.ambiguities.map((a, i) => (
            <li key={i} className={a.blocking ? "sev-error" : "sev-warning"}>
              <strong>{a.blocking ? "Blocking" : "Note"}</strong> {a.code.replaceAll("_", " ")}
              {a.piece !== undefined ? ` (${a.piece})` : ""}: {a.detail}
            </li>
          ))}
        </ul>
      )}
      <table>
        <caption>Pieces found</caption>
        <thead>
          <tr>
            <th>Block</th>
            <th>Name</th>
            <th>Code</th>
            <th>Qty</th>
            <th>Perimeter</th>
            <th>Notches</th>
            <th>Drills</th>
            <th>Internal</th>
          </tr>
        </thead>
        <tbody>
          {report.pieces.map((p) => (
            <tr key={p.block}>
              <td>{p.block}</td>
              <td>{p.name ?? <em>missing</em>}</td>
              <td>{p.code ?? "—"}</td>
              <td>{p.cut_quantity ?? "—"}</td>
              <td>
                {p.perimeter === null
                  ? "none"
                  : `${p.perimeter.closed ? "closed" : "OPEN"}, ${p.perimeter.vertex_count} pts${p.perimeter.length_mm !== null ? `, ${p.perimeter.length_mm.toFixed(1)} mm` : ""}`}
              </td>
              <td>{p.counts.notch}</td>
              <td>{p.counts.drill}</td>
              <td>{p.counts.internal}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

export function InterchangeScreen({ bridge }: { bridge: InterchangeBridge | undefined }) {
  const [exported, setExported] = useState<{ dxf: string; report: RoundTripReport } | null>(null);
  const [inspection, setInspection] = useState<InspectionReport | null>(null);
  const [units, setUnits] = useState<UnitsChoice | "">("");
  const [file, setFile] = useState<{ name: string; text: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const run = async <T,>(f: () => Promise<T>, done: (t: T) => void) => {
    setBusy(true);
    setError(null);
    try {
      done(await f());
    } catch (e) {
      setError(typeof e === "object" && e !== null && "detail" in e ? String((e as { detail: unknown }).detail) : String(e));
    } finally {
      setBusy(false);
    }
  };

  const download = () => {
    if (exported === null) return;
    const url = URL.createObjectURL(new Blob([exported.dxf], { type: "application/dxf" }));
    const a = document.createElement("a");
    a.href = url;
    a.download = `pattern-${exported.report.export.source_revision_id.slice(0, 8)}-${exported.report.export.profile}.dxf`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const unitsDecided = units !== "";
  return (
    <section className="screen" aria-labelledby="x-title">
      <h2 id="x-title">DXF output</h2>
      <p className="muted">
        .pattx stays canonical; DXF is interchange. Profile PCAD-NEUTRAL v1 is Pattern CAD's own documented profile — no Gerber or Optitex
        compatibility is claimed.
      </p>
      {error !== null && (
        <p role="alert" className="notice">
          {error}
        </p>
      )}
      {bridge === undefined ? (
        <>
          <p className="notice notice-disabled" role="note">
            Export and inspection run in the desktop kernel. Showing the kernel-generated reference report for the synthetic mock trouser.
          </p>
          <RoundTrip report={fixtureReport as unknown as RoundTripReport} />
          <LossTable report={fixtureReport as unknown as RoundTripReport} />
        </>
      ) : (
        <>
          <div className="actions">
            <button type="button" data-command-id="interchange.export_dxf" disabled={busy} onClick={() => void run(() => bridge.export(), setExported)}>
              Export DXF (PCAD-NEUTRAL)
            </button>
            {exported !== null && (
              <button type="button" onClick={download} aria-disabled={!exported.report.passed} title={exported.report.passed ? "Save the DXF" : "The re-read check failed; fix the differences first."}>
                Save DXF
              </button>
            )}
          </div>
          {exported !== null && (
            <>
              {exported.report.export.restriction_labels.length > 0 && (
                <p className="pill warn" role="note">
                  {exported.report.export.restriction_labels.join(", ")} — not for production cutting.
                </p>
              )}
              <RoundTrip report={exported.report} />
              <LossTable report={exported.report} />
            </>
          )}
        </>
      )}

      <h2>Pattern Interchange Inspector</h2>
      <fieldset disabled={bridge === undefined}>
        <legend>Inspect a DXF file</legend>
        <label>
          File{" "}
          <input
            type="file"
            accept=".dxf"
            aria-label="DXF file"
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f !== undefined) void f.text().then((text) => setFile({ name: f.name, text }));
            }}
          />
        </label>{" "}
        <label>
          Units{" "}
          <select aria-label="Units" value={units ?? ""} onChange={(e) => setUnits(e.target.value === "header" ? null : (e.target.value as UnitsChoice | ""))}>
            <option value="">Choose…</option>
            <option value="header">Use units declared in the file</option>
            <option value="mm">Millimetres</option>
            <option value="cm">Centimetres</option>
            <option value="m">Metres</option>
            <option value="in">Inches</option>
          </select>
        </label>{" "}
        <button
          type="button"
          data-command-id="interchange.inspect_dxf"
          aria-disabled={file === null || !unitsDecided}
          title={bridge === undefined ? "Needs the desktop kernel." : file === null ? "Choose a file." : !unitsDecided ? "Choose units explicitly." : "Inspect"}
          onClick={() => {
            if (bridge !== undefined && file !== null && unitsDecided) void run(() => bridge.inspect(file.text, units), setInspection);
          }}
        >
          Inspect
        </button>
      </fieldset>
      {inspection !== null && <InspectionView report={inspection} />}
    </section>
  );
}
