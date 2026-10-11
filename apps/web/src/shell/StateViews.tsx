export function EmptyState({ title, detail }: { title: string; detail: string }) {
  return (
    <section className="state" aria-label={title}>
      <h2>{title}</h2>
      <p>{detail}</p>
    </section>
  );
}

export function LoadingState({ label }: { label: string }) {
  return (
    <section className="state" aria-busy="true">
      <p>Loading {label}…</p>
    </section>
  );
}

export function ErrorState({ detail }: { detail: string }) {
  return (
    <section className="state error" role="alert">
      <h2>Something went wrong</h2>
      <p>{detail}</p>
    </section>
  );
}

export function SyntheticBanner() {
  return (
    <div className="synthetic" role="note">
      <strong>SYNTHETIC — NOT FOR PRODUCTION.</strong> This project is pipeline test data. It cannot be
      approved for production or used for cutting.
    </div>
  );
}
