import { describe, expect, it, vi } from "vitest";
import { apiWorkflow } from "./apiClient.ts";
import { WorkflowError } from "./types.ts";

function fetchReturning(status: number, body: unknown) {
  return vi.fn(async (_url: string, _init?: RequestInit) => new Response(body === null ? "" : JSON.stringify(body), { status }));
}

describe("apiWorkflow", () => {
  it("sends tenant, bearer and JSON bodies; sensitive text never in the URL", async () => {
    const f = fetchReturning(200, { status: "validated", draft: null, issues: [], questions: [], provider: null, template: null, redactions: {} });
    const w = apiWorkflow("https://api.test/", { tenantId: "t-1", bearer: "tok" }, f as unknown as typeof fetch);
    await w.intakeMeasurements("p-1", "girth a 84 cm, call 07700 900123");
    const [url, init] = f.mock.calls[0]!;
    expect(url).toBe("https://api.test/v1/projects/p-1/intake/measurements");
    expect(url).not.toContain("84");
    const h = init!.headers as Record<string, string>;
    expect(h["X-Tenant-Id"]).toBe("t-1");
    expect(h.Authorization).toBe("Bearer tok");
    expect(JSON.parse(init!.body as string)).toEqual({ text: "girth a 84 cm, call 07700 900123" });
  });

  it("puts the idempotency key on transitions and the reviewed checksum in the body", async () => {
    const f = fetchReturning(200, { revision_id: "r", status: "approved", approval_id: "a", replayed: false });
    const w = apiWorkflow("https://api.test", { tenantId: "t", bearer: null, devHeaders: { "X-Actor-Id": "u", "X-Roles": "pattern_sme" } }, f as unknown as typeof fetch);
    await w.transition("p", "r", "approved", "a".repeat(64), null, "key-12345678");
    const [url, init] = f.mock.calls[0]!;
    expect(url).toBe("https://api.test/v1/projects/p/revisions/r/transitions");
    expect((init!.headers as Record<string, string>)["Idempotency-Key"]).toBe("key-12345678");
    expect(JSON.parse(init!.body as string)).toEqual({ to: "approved", artifact_sha256: "a".repeat(64) });
  });

  it("maps error bodies, 404 latest to null, and network failure to offline", async () => {
    const err = fetchReturning(422, { code: "confirmation_invalid", message: "bad", trace_id: "x", field_errors: [{ field: "f", code: "c", message: "m" }] });
    const w = apiWorkflow("https://api.test", { tenantId: "t", bearer: "b" }, err as unknown as typeof fetch);
    const e = await w.confirmMeasurements("p", []).catch((x: unknown) => x);
    expect(e).toBeInstanceOf(WorkflowError);
    expect((e as WorkflowError).code).toBe("confirmation_invalid");
    expect((e as WorkflowError).field_errors).toHaveLength(1);
    const nf = apiWorkflow("https://api.test", { tenantId: "t", bearer: "b" }, fetchReturning(404, { code: "not_found", message: "x" }) as unknown as typeof fetch);
    expect(await nf.latestBodyProfile("p")).toBeNull();
    const off = apiWorkflow("https://api.test", { tenantId: "t", bearer: "b" }, (async () => {
      throw new TypeError("network");
    }) as unknown as typeof fetch);
    expect(((await off.proposePlan("p", "").catch((x: unknown) => x)) as WorkflowError).code).toBe("offline");
  });
});
