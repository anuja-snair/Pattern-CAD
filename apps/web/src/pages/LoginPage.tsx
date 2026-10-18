export function LoginPage({ onContinue }: { onContinue: () => void }) {
  return (
    <section className="card narrow">
      <h1>Sign in</h1>
      <p>
        Organisation sign-in (OIDC with PKCE) is implemented in P1-031. Body
        measurements and images are processed only for the purpose you confirm
        and are never written to general logs.
      </p>
      <button
        type="button"
        disabled
        title="Single sign-on is not configured yet (P1-031)."
      >
        Sign in with your organisation
      </button>
      <button type="button" className="ghost" onClick={onContinue}>
        Continue in development mode
      </button>
    </section>
  );
}
