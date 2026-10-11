/**
 * OIDC Authorization Code + PKCE for public clients (P1-031; M4-110).
 * The browser/desktop never holds a client secret. Verifier, state and nonce
 * live only in memory for the duration of the redirect round trip.
 */

function b64url(bytes: Uint8Array): string {
  let s = "";
  for (const b of bytes) s += String.fromCharCode(b);
  return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

export function randomToken(byteLength = 32): string {
  const bytes = new Uint8Array(byteLength);
  crypto.getRandomValues(bytes);
  return b64url(bytes);
}

/** RFC 7636 code verifier (64 random bytes → 86 characters). */
export function newCodeVerifier(): string {
  return randomToken(64);
}

export async function codeChallengeS256(verifier: string): Promise<string> {
  if (verifier.length < 43 || verifier.length > 128) throw new Error("code_verifier must be 43..128 characters");
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(verifier));
  return b64url(new Uint8Array(digest));
}

export interface AuthRequest {
  readonly url: string;
  readonly verifier: string;
  readonly state: string;
  readonly nonce: string;
}

export async function buildAuthorizationRequest(opts: {
  authorizeEndpoint: string;
  clientId: string;
  redirectUri: string;
  scope?: string;
}): Promise<AuthRequest> {
  const verifier = newCodeVerifier();
  const state = randomToken();
  const nonce = randomToken();
  const params = new URLSearchParams({
    response_type: "code",
    client_id: opts.clientId,
    redirect_uri: opts.redirectUri,
    scope: opts.scope ?? "openid profile",
    state,
    nonce,
    code_challenge: await codeChallengeS256(verifier),
    code_challenge_method: "S256",
  });
  return { url: `${opts.authorizeEndpoint}?${params.toString()}`, verifier, state, nonce };
}

/** Validate the redirect: state must match exactly; errors are surfaced, never ignored. */
export function parseCallback(callbackUrl: string, expectedState: string): { code: string } {
  const q = new URL(callbackUrl).searchParams;
  const error = q.get("error");
  if (error !== null) throw new Error(`Sign-in failed: ${error}`);
  if (q.get("state") !== expectedState) throw new Error("Sign-in state mismatch; request discarded.");
  const code = q.get("code");
  if (code === null || code.length === 0) throw new Error("Sign-in response has no authorization code.");
  return { code };
}
