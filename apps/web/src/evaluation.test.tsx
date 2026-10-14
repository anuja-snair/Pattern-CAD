import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ProjectsPage } from "./pages/ProjectsPage.tsx";
import { demoServices, detectEvaluation, type ProjectSummary, type Services } from "./services.ts";
import { clearPendingStart, peekPendingStart } from "./workflow/startHandoff.ts";

afterEach(cleanup);

const IDENTITY = {
  tenant_id: "3f2b1c4d-5e6f-4a7b-8c9d-0e1f2a3b4c5d",
  display_name: "Evaluation (this computer)",
  actor_id: "6a7b8c9d-0e1f-5a2b-8c3d-4e5f6a7b8c9d",
  roles: "pattern_maker,measurement_operator",
  notice: "Evaluation install",
};

function respond(status: number, body: unknown): typeof fetch {
  return vi.fn(async () => new Response(JSON.stringify(body), { status })) as unknown as typeof fetch;
}

describe("detectEvaluation (SPIKE-004)", () => {
  it("uses a private evaluation install when the server publishes one", async () => {
    expect(await detectEvaluation(respond(200, IDENTITY))).toEqual(IDENTITY);
    const ws = { ...IDENTITY, mode: "workstation" };
    expect(await detectEvaluation(respond(200, ws))).toEqual(ws);
    expect(await detectEvaluation(respond(200, { ...IDENTITY, mode: "other" }))).toEqual(IDENTITY);
  });

  it("falls back to the demo when the endpoint is absent, malformed or unreachable", async () => {
    expect(await detectEvaluation(respond(404, { error: { code: "not_found" } }))).toBeNull();
    expect(await detectEvaluation(respond(200, { ...IDENTITY, tenant_id: "x" }))).toBeNull();
    expect(await detectEvaluation(respond(200, { ...IDENTITY, roles: 3 }))).toBeNull();
    // A static host that answers every path with index.html.
    const html = vi.fn(async () => new Response("<!doctype html>", { status: 200 })) as unknown as typeof fetch;
    expect(await detectEvaluation(html)).toBeNull();
    const down = vi.fn(async () => {
      throw new TypeError("network");
    }) as unknown as typeof fetch;
    expect(await detectEvaluation(down)).toBeNull();
  });
});

describe("ProjectsPage — new pattern", () => {
  const tenant = { tenantId: IDENTITY.tenant_id, displayName: IDENTITY.display_name };
  const created: ProjectSummary = {
    projectId: "11111111-2222-4333-8444-555555555555",
    name: "Riya — skirt",
    garmentFamily: "skirt",
    revisionStatus: "working",
    restrictionLabels: [],
  };

  it("takes only a description, shows no project list and starts the pattern with it", async () => {
    const createProject = vi.fn(async () => created);
    const listProjects = vi.fn(async () => []);
    const services: Services = { ...demoServices(), listProjects, createProject };
    const navigate = vi.fn();
    render(<ProjectsPage services={services} tenant={tenant} navigate={navigate} />);
    // No project list, project name or garment list: just the description.
    expect(await screen.findByLabelText("Garment details")).toBeTruthy();
    expect(screen.queryByLabelText(/Project name/)).toBeNull();
    expect(screen.queryByRole("table")).toBeNull();
    expect(screen.queryByRole("list")).toBeNull();
    expect(listProjects).not.toHaveBeenCalled();
    // Nothing given: asked for a description, nothing created.
    await userEvent.click(screen.getByRole("button", { name: "Start pattern" }));
    expect((await screen.findByRole("alert")).textContent).toContain("Describe the garment");
    expect(createProject).not.toHaveBeenCalled();
    await userEvent.type(screen.getByLabelText("Garment details"), "Salwar kameez for Riya, chest 86 cm");
    await userEvent.click(screen.getByRole("button", { name: "Start pattern" }));
    expect(createProject).toHaveBeenCalledWith(tenant.tenantId, { name: "Salwar kameez for Riya", garmentFamily: "garment" });
    await vi.waitFor(() =>
      expect(navigate).toHaveBeenCalledWith({ name: "project", projectId: created.projectId, step: "brief" }),
    );
    expect(peekPendingStart(created.projectId)).toEqual({ text: "Salwar kameez for Riya, chest 86 cm", draftId: "" });
    clearPendingStart(created.projectId);
  });

  it("the browser demo offers no project creation", async () => {
    render(<ProjectsPage services={demoServices()} tenant={tenant} navigate={() => {}} />);
    expect(await screen.findByText("No projects yet.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Start pattern" })).toBeNull();
  });
});
