import { availability, PHASE1_COMMANDS, type CommandContext, type CommandId } from "@pattern-cad/command-registry";
import { useEffect, useMemo, useRef, useState } from "react";

export function CommandPalette({
  ctx,
  onRun,
  onClose,
}: {
  ctx: CommandContext;
  onRun: (id: CommandId) => void;
  onClose: () => void;
}) {
  const [query, setQuery] = useState("");
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => input.current?.focus(), []);
  const items = useMemo(
    () =>
      PHASE1_COMMANDS.filter((c) => `${c.title} ${c.id}`.toLowerCase().includes(query.toLowerCase())).map(
        (c) => ({ c, a: availability(c, ctx) }),
      ),
    [query, ctx],
  );
  return (
    <div className="palette-backdrop" onClick={onClose}>
      <div
        className="palette"
        role="dialog"
        aria-modal="true"
        aria-label="Command palette"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Escape") onClose();
        }}
      >
        <input
          ref={input}
          aria-label="Search commands"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            const first = items.find((i) => i.a.enabled);
            if (e.key === "Enter" && first !== undefined) onRun(first.c.id);
          }}
        />
        <ul>
          {items.map(({ c, a }) => (
            <li key={c.id}>
              <button
                type="button"
                disabled={!a.enabled}
                title={a.enabled ? c.description : a.reason}
                data-command-id={c.id}
                onClick={() => onRun(c.id)}
              >
                <span>{c.title}</span>
                <code>{c.id}</code>
                {!a.enabled && <small className="reason">{a.reason}</small>}
              </button>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}
