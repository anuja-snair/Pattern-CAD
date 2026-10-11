import type { Inspector } from "./editor.ts";

const mm = (v: number | null | undefined, d = 2) => (v === null || v === undefined ? "—" : `${v.toFixed(d)} mm`);

function Row({ k, v }: { k: string; v: string }) {
  return (
    <>
      <dt>{k}</dt>
      <dd>{v}</dd>
    </>
  );
}

/** Read-only numeric/semantic properties from the kernel inspector (P1-042). */
export function InspectorPanel({ data, editable }: { data: Inspector | null; editable: boolean }) {
  if (data === null)
    return (
      <p className="muted">
        {editable ? "Nothing selected. Click a piece, segment or anchor." : "Selection needs the desktop kernel."}
      </p>
    );
  return (
    <div className="inspector" data-kind={data.kind}>
      <dl>
        {data.kind === "piece" && (
          <>
            <Row k="Piece" v={data.name} />
            <Row k="Code" v={data.piece_code} />
            <Row k="Cut quantity" v={String(data.cut_quantity)} />
            <Row k="Mirror" v={data.mirror_policy} />
            <Row k="Perimeter" v={mm(data.perimeter_length_mm)} />
            <Row k="Area" v={data.area_mm2 === null ? "—" : `${(data.area_mm2 / 100).toFixed(1)} cm²`} />
            <Row k="Anchors / segments" v={`${data.anchor_count} / ${data.segment_count}`} />
          </>
        )}
        {data.kind === "segment" && (
          <>
            <Row k="Segment" v={`${data.geometry} · ${data.role}${data.on_perimeter ? " · perimeter" : ""}`} />
            <Row k="Length" v={mm(data.length_mm)} />
            <Row k="Start" v={`${data.start[0].toFixed(2)}, ${data.start[1].toFixed(2)} mm`} />
            <Row k="End" v={`${data.end[0].toFixed(2)}, ${data.end[1].toFixed(2)} mm`} />
          </>
        )}
        {data.kind === "anchor" && (
          <>
            <Row k="Anchor" v={data.semantic_code ?? data.anchor_kind} />
            <Row k="X" v={mm(data.x_mm, 3)} />
            <Row k="Y" v={mm(data.y_mm, 3)} />
            <Row k="Segments" v={String(data.connected_segments.length)} />
          </>
        )}
      </dl>
      <h4>Validation</h4>
      {data.findings.length === 0 ? (
        <p className="muted">No findings.</p>
      ) : (
        <ul className="findings">
          {data.findings.map((f, i) => (
            <li key={i} className={`sev-${f.severity}`}>
              <strong>{f.rule_id}</strong> {f.message} <em>{f.operator_action}</em>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
