import { describe, expect, it } from "vitest";
import { buildAuthorizationRequest, codeChallengeS256, newCodeVerifier, parseCallback } from "./pkce.ts";

describe("PKCE", () => {
  it("matches the RFC 7636 example", async () => {
    expect(await codeChallengeS256("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk")).toBe(
      "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
    );
  });

  it("generates fresh verifiers of valid length", () => {
    const a = newCodeVerifier();
    expect(a.length).toBeGreaterThanOrEqual(43);
    expect(a).not.toBe(newCodeVerifier());
  });

  it("builds a public-client S256 request", async () => {
    const r = await buildAuthorizationRequest({ authorizeEndpoint: "https://idp.test/authorize", clientId: "web", redirectUri: "https://app.test/cb" });
    const q = new URL(r.url).searchParams;
    expect(q.get("code_challenge_method")).toBe("S256");
    expect(q.get("code_challenge")).toBe(await codeChallengeS256(r.verifier));
    expect(q.get("state")).toBe(r.state);
    expect(q.has("client_secret")).toBe(false);
  });

  it("rejects state mismatch and provider errors", () => {
    expect(parseCallback("https://app.test/cb?code=abc&state=s1", "s1")).toEqual({ code: "abc" });
    expect(() => parseCallback("https://app.test/cb?code=abc&state=evil", "s1")).toThrow(/state mismatch/);
    expect(() => parseCallback("https://app.test/cb?error=access_denied&state=s1", "s1")).toThrow(/access_denied/);
  });
});
