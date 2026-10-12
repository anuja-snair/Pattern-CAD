import type { CommandInvocation } from "@pattern-cad/command-registry";
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "./App.tsx";
import { parseRoute, routePath } from "./routes.ts";
import { demoServices, PROTOTYPE_PROJECT_ID } from "./services.ts";

const PROJECT = "5f0c4a8e-7c1b-4d2e-9f3a-1b2c3d4e5f60";

afterEach(cleanup);

async function enterTenant() {
  const btn = await screen.findByRole("button", { name: "Demo Atelier (synthetic)" });
  await userEvent.click(btn);
}

describe("routes", () => {
  it("round-trips every project step and rejects unknown paths", () => {
    const r = parseRoute(`/projects/${PROJECT}/pattern`);
    expect(r).toEqual({ name: "project", projectId: PROJECT, step: "pattern" });
    expect(routePath(r)).toBe(`/projects/${PROJECT}/pattern`);
    expect(parseRoute(`/projects/${PROJECT}/bogus`).name).toBe("not_found");
    expect(parseRoute("/projects/not-an-id/brief").name).toBe("not_found");
  });
});

describe("shell", () => {
  it("requires an explicit tenant before showing projects", async () => {
    render(<App services={demoServices()} initialPath="/projects" />);
    expect(await screen.findByText("Choose an organisation")).toBeTruthy();
    expect(screen.getByText("No organisation selected")).toBeTruthy();
    await enterTenant();
    expect(await screen.findByRole("heading", { name: "Projects" })).toBeTruthy();
  });

  it("shows the synthetic banner and the full stepper on a project", async () => {
    render(<App services={demoServices()} initialPath={`/projects/${PROJECT}/pattern`} />);
    await enterTenant();
    expect(await screen.findByText(/SYNTHETIC — NOT FOR PRODUCTION/)).toBeTruthy();
    const steps = within(screen.getByRole("navigation", { name: "Project steps" })).getAllByRole("button");
    expect(steps.map((s) => s.textContent)).toEqual([
      "Describe", "Measurements", "Style", "Generate", "Pattern", "Validate", "Approve", "Export", "Fit Case",
    ]);
    expect(screen.getByLabelText("Model-space canvas")).toBeTruthy();
  });

  it("shows the internal-prototype draft project with its own kernel projection", async () => {
    render(<App services={demoServices()} initialPath={`/projects/${PROTOTYPE_PROJECT_ID}/pattern`} />);
    await enterTenant();
    expect(await screen.findByRole("heading", { name: /Pleated pants — internal prototype draft/ })).toBeTruthy();
    expect(screen.getByText(/SYNTHETIC — NOT FOR PRODUCTION/)).toBeTruthy();
    expect(await screen.findByText(/pleated-pants internal prototype draft/)).toBeTruthy();
    expect(screen.getByLabelText("Model-space canvas")).toBeTruthy();
  });

  it("explains disabled commands and does not send them", async () => {
    const sent: CommandInvocation[] = [];
    render(<App services={demoServices((i) => sent.push(i))} initialPath={`/projects/${PROJECT}/pattern`} />);
    await enterTenant();
    const undo = await screen.findByRole("button", { name: "Undo" });
    expect(undo.getAttribute("title")).toBe("Nothing to undo.");
    await userEvent.click(undo);
    expect(sent).toHaveLength(0);
    expect(screen.getByRole("status").textContent).toContain("Nothing to undo.");
  });

  it("button, shortcut and palette produce the same invocation", async () => {
    const sent: CommandInvocation[] = [];
    render(<App services={demoServices((i) => sent.push(i))} initialPath={`/projects/${PROJECT}/pattern`} />);
    await enterTenant();
    await userEvent.click(await screen.findByRole("button", { name: "Run validation" }));
    act(() => {
      fireEvent.keyDown(window, { key: "V", ctrlKey: true, shiftKey: true });
    });
    act(() => {
      fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    });
    const dialog = await screen.findByRole("dialog", { name: "Command palette" });
    await userEvent.type(within(dialog).getByLabelText("Search commands"), "validation");
    await userEvent.click(within(dialog).getByRole("button", { name: /Run validation/ }));
    expect(sent).toHaveLength(3);
    expect(new Set(sent.map((s) => JSON.stringify(s))).size).toBe(1);
    expect(sent[0]).toEqual({ commandId: "validation.run", args: {} });
  });

  it("lists all 18 commands in the palette with reasons when disabled", async () => {
    render(<App services={demoServices()} initialPath="/login" />);
    act(() => {
      fireEvent.keyDown(window, { key: "k", ctrlKey: true });
    });
    const dialog = await screen.findByRole("dialog", { name: "Command palette" });
    const buttons = within(dialog).getAllByRole("button");
    expect(buttons).toHaveLength(18);
    for (const b of buttons) {
      if ((b as HTMLButtonElement).disabled) expect(b.getAttribute("title")?.length).toBeGreaterThan(5);
    }
  });
});
