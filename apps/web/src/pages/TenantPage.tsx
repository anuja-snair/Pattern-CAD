import { useEffect, useState } from "react";
import type { Services, TenantSummary } from "../services.ts";
import { EmptyState, ErrorState, LoadingState } from "../shell/StateViews.tsx";

export function TenantPage({
  services,
  onSelect,
  autoSelect = false,
}: {
  services: Services;
  onSelect: (t: TenantSummary) => void;
  /** Single-user install: its only organisation is entered without asking. */
  autoSelect?: boolean;
}) {
  const [tenants, setTenants] = useState<readonly TenantSummary[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    services
      .listTenants()
      .then(setTenants, () => setError("Organisations could not be loaded."));
  }, [services]);
  useEffect(() => {
    if (autoSelect && tenants !== null && tenants.length === 1)
      onSelect(tenants[0]!);
  }, [autoSelect, tenants, onSelect]);
  if (autoSelect && (tenants === null || tenants.length === 1))
    return <LoadingState label="workspace" />;
  if (error !== null) return <ErrorState detail={error} />;
  if (tenants === null) return <LoadingState label="organisations" />;
  if (tenants.length === 0)
    return (
      <EmptyState
        title="No organisations"
        detail="Your account is not a member of any organisation."
      />
    );
  return (
    <section className="card narrow">
      <h1>Choose an organisation</h1>
      <p>
        Every action runs inside exactly one organisation. There is no default.
      </p>
      <ul className="list">
        {tenants.map((t) => (
          <li key={t.tenantId}>
            <button type="button" onClick={() => onSelect(t)}>
              {t.displayName}
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
