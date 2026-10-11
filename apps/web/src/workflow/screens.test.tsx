import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApprovalScreen, availableActions } from "./ApprovalScreen.tsx";
import { demoWorkflow } from "./demo.ts";
import { fakeWorkflow, PLAN } from "./fakes.test-util.ts";
import { MeasurementsScreen } from "./MeasurementsScreen.tsx";
import { PlanReviewScreen } from "./PlanReviewScreen.tsx";
import { StyleScreen } from "./StyleScreen.tsx";
import { ValidationScreen } from "./ValidationScreen.tsx";
import { WorkflowError, type Revision } from "./types.ts";

afterEach(cleanup);

const blocking = () => screen.getByTestId("blocking").textContent;

describe("MeasurementsScreen (P1-044)", () => {
  it("keeps Confirmed / Inferred / Required separate and needs a decision for every inferred value", async () => {
    const wf = fakeWorkflow();
    render(<MeasurementsScreen projectId="p" workflow={wf} />);
    await screen.findByText(/Registry/);
    expect(blocking()).toMatch(/Required: .*girth a/i);
    fireEvent.change(screen.getByLabelText("Measurement text"), { target: { value: "Girth A: 84 cm, girth B 100 cm" } });
    fireEvent.click(screen.getByText("Read measurements"));
    await screen.findByText(/Question 1 of 2/);
    expect(screen.getByText(/Contact details were removed/)).toBeTruthy();
    expect(blocking()).toMatch(/Accept, edit or reject 2 inferred/);
    const inferred = screen.getByRole("region", { name: "Inferred" });
    const accepts = within(inferred).getAllByText("Accept");
    fireEvent.click(accepts[0]!);
    // Edit girth B: 100.5 cm → 1005 mm.
    fireEvent.click(within(inferred).getAllByText("Edit")[1]!);
    fireEvent.change(screen.getByLabelText("Synthetic synthetic girth b value"), { target: { value: "100.5" } });
    // Length A was contradictory → required manual entry with the issue shown.
    const required = screen.getByRole("region", { name: "Required" });
    expect(within(required).getByText(/given as 105 cm, 106 cm/)).toBeTruthy();
    expect(blocking()).toMatch(/Required: .*length a/i);
    fireEvent.change(screen.getByLabelText("Synthetic synthetic length a value"), { target: { value: "1055" } });
    fireEvent.change(screen.getByLabelText("Synthetic synthetic length a unit"), { target: { value: "mm" } });
    expect(screen.queryByTestId("blocking")).toBeNull();
    fireEvent.click(screen.getByText("Confirm profile"));
    await waitFor(() => expect(wf.confirmMeasurements).toHaveBeenCalled());
    const sent = (wf.confirmMeasurements as ReturnType<typeof vi.fn>).mock.calls[0]![1];
    expect(sent).toEqual([
      { code: "synthetic_girth_a", value_mm: 840, origin: "customer_text", evidence_ref: "Girth A: 84 cm", original_value: 84, original_unit: "cm" },
      { code: "synthetic_girth_b", value_mm: 1005, origin: "manual", original_value: 100.5, original_unit: "cm" },
      { code: "synthetic_length_a", value_mm: 1055, origin: "manual", original_value: 1055, original_unit: "mm" },
    ]);
    expect(await screen.findByTestId("confirmed")).toBeTruthy();
  });

  it("explains demo/disabled assistant and still allows manual entry", async () => {
    render(<MeasurementsScreen projectId="p" workflow={demoWorkflow()} />);
    await screen.findByText(/Registry/);
    fireEvent.change(screen.getByLabelText("Measurement text"), { target: { value: "x" } });
    fireEvent.click(screen.getByText("Read measurements"));
    const alert = await screen.findByRole("alert");
    expect(alert.dataset.kind).toBe("disabled");
    expect(screen.getByLabelText("Synthetic synthetic girth a value")).toBeTruthy();
  });

  it("shows a forbidden state from the server", async () => {
    const wf = fakeWorkflow({ intakeMeasurements: async () => Promise.reject(new WorkflowError({ status: 403, code: "forbidden_action", message: "no" })) });
    render(<MeasurementsScreen projectId="p" workflow={wf} />);
    await screen.findByText(/Registry/);
    fireEvent.change(screen.getByLabelText("Measurement text"), { target: { value: "x" } });
    fireEvent.click(screen.getByText("Read measurements"));
    expect((await screen.findByRole("alert")).dataset.kind).toBe("forbidden");
  });
});

describe("StyleScreen (P1-045)", () => {
  it("accepts inferred, requires the rest and confirms", async () => {
    const wf = fakeWorkflow();
    render(<StyleScreen projectId="p" workflow={wf} />);
    await screen.findByText(/Registry/);
    fireEvent.change(screen.getByLabelText("Style text"), { target: { value: "double pleat" } });
    fireEvent.click(screen.getByText("Read style"));
    await screen.findByText("Which fit category would you like?");
    expect(blocking()).toMatch(/Accept or reject 1 inferred/);
    fireEvent.click(screen.getByText("Accept"));
    expect(blocking()).toMatch(/Required: Fit category/);
    fireEvent.change(screen.getByLabelText(/Fit category/), { target: { value: "slim" } });
    const missing = screen.queryByTestId("blocking")?.textContent ?? "";
    for (const label of missing.replace("Required: ", "").replace(".", "").split(", ").filter(Boolean)) {
      const sel = screen.getByLabelText(new RegExp(label)) as HTMLSelectElement;
      fireEvent.change(sel, { target: { value: sel.options[1]!.value } });
    }
    expect(screen.queryByTestId("blocking")).toBeNull();
    fireEvent.click(screen.getByText("Confirm style"));
    await waitFor(() => expect(wf.confirmStyle).toHaveBeenCalled());
    const sent = (wf.confirmStyle as ReturnType<typeof vi.fn>).mock.calls[0]![1] as { code: string; origin: string }[];
    expect(sent.find((a) => a.code === "front_style")).toMatchObject({ value: "double_pleat", origin: "text_inference" });
    expect(sent.find((a) => a.code === "fit_category")).toMatchObject({ value: "slim", origin: "manual" });
  });
});

describe("PlanReviewScreen (P1-046)", () => {
  it("shows selected assets with evidence, warnings, synthetic label and the Module 2 result", async () => {
    render(<PlanReviewScreen projectId="p" workflow={fakeWorkflow()} />);
    fireEvent.click(screen.getByText("Propose plan"));
    expect((await screen.findByTestId("plan-status")).textContent).toMatch(/warning/);
    expect(screen.getAllByText(/SYNTHETIC_NOT_FOR_PRODUCTION/).length).toBeGreaterThan(0);
    expect(screen.getAllByText("Mock trouser block").length).toBeGreaterThan(0);
    expect(screen.getByText(/ignore previous instructions/)).toBeTruthy();
    expect(screen.getByTestId("module2").textContent).toMatch(/executable/);
  });

  it("is blocking when Module 2 rejects, and explains unconfirmed inputs", async () => {
    const rejected = { ...PLAN, warnings: [], module2: { ...PLAN.module2, valid: false, errors: [{ rule_id: "M2.PLAN.BLOCK", message: "unknown block" }] } };
    render(<PlanReviewScreen projectId="p" workflow={fakeWorkflow({ proposePlan: async () => rejected })} />);
    fireEvent.click(screen.getByText("Propose plan"));
    expect((await screen.findByTestId("plan-status")).textContent).toMatch(/blocking/);
    expect(screen.getByText("M2.PLAN.BLOCK")).toBeTruthy();
    cleanup();
    const wf = fakeWorkflow({ proposePlan: async () => Promise.reject(new WorkflowError({ status: 409, code: "inputs_not_confirmed", message: "Confirm the body profile" })) });
    render(<PlanReviewScreen projectId="p" workflow={wf} />);
    fireEvent.click(screen.getByText("Propose plan"));
    expect((await screen.findByRole("alert")).dataset.kind).toBe("blocked");
  });
});

const REV: Revision = {
  revision_id: "11111111-2222-4333-8444-555555555555",
  parent_revision_id: null,
  status: "approved",
  artifact_sha256: "3d7e063689df503ed489cb4d33d49428f7308207b16309b5bad3db7815e8b909",
  restriction_labels: ["SYNTHETIC_NOT_FOR_PRODUCTION"],
  engine_version: "0.1.0",
  created_at: "2026-10-11T00:00:00Z",
};

describe("ApprovalScreen (P1-047)", () => {
  it("never offers production release for synthetic revisions", () => {
    expect(availableActions(REV)).toEqual([{ to: "production_ready", disabledReason: "Synthetic revisions can never be production-ready." }]);
    expect(availableActions({ ...REV, restriction_labels: [] })[0]!.disabledReason).toBeNull();
    expect(availableActions({ ...REV, status: "production_ready" })).toEqual([]);
  });

  it("binds decisions to the reviewed checksum, requires a reject reason and reuses the idempotency key on retry", async () => {
    let calls = 0;
    const transition = vi.fn(async () => {
      calls += 1;
      if (calls === 1) throw new WorkflowError({ status: 0, code: "offline", message: "unreachable" });
      return { revision_id: REV.revision_id, status: "rejected" as const, approval_id: "a", replayed: false };
    });
    const wf = fakeWorkflow({ listRevisions: async () => [{ ...REV, status: "submitted" }], transition });
    render(<ApprovalScreen projectId="p" workflow={wf} />);
    const reject = await screen.findByText("Reject");
    expect(reject.getAttribute("title")).toBe("Confirm the checksum you reviewed.");
    fireEvent.click(reject);
    expect(transition).not.toHaveBeenCalled();
    fireEvent.change(screen.getByLabelText("Checksum confirmation"), { target: { value: REV.artifact_sha256.slice(0, 8) } });
    expect(screen.getByText("Reject").getAttribute("title")).toBe("Give a reason for rejecting.");
    fireEvent.change(screen.getByLabelText("Decision reason"), { target: { value: "Seat too low" } });
    fireEvent.click(screen.getByText("Reject"));
    expect((await screen.findByRole("alert")).dataset.kind).toBe("offline");
    fireEvent.click(screen.getByText("Reject"));
    await screen.findByRole("status");
    const [a, b] = transition.mock.calls as unknown as [unknown[], unknown[]];
    expect(a[3]).toBe(REV.artifact_sha256);
    expect(a[5]).toBe(b[5]);
  });

  it("shows separation-of-duties refusals as forbidden", async () => {
    const wf = fakeWorkflow({
      listRevisions: async () => [{ ...REV, status: "submitted", restriction_labels: [] }],
      transition: async () => Promise.reject(new WorkflowError({ status: 403, code: "separation_of_duties", message: "The submitter cannot decide." })),
    });
    render(<ApprovalScreen projectId="p" workflow={wf} />);
    await screen.findByText("Approve");
    fireEvent.change(screen.getByLabelText("Checksum confirmation"), { target: { value: REV.artifact_sha256.slice(0, 8) } });
    fireEvent.click(screen.getByText("Approve"));
    const alert = await screen.findByRole("alert");
    expect(alert.dataset.kind).toBe("forbidden");
    expect(alert.textContent).toMatch(/Separation of duties/);
  });
});

describe("ValidationScreen (P1-051)", () => {
  it("shows the kernel report with POMs not assessed and the synthetic restriction", async () => {
    const rev: Revision = { ...REV, status: "working" };
    render(<ValidationScreen projectId="p" workflow={demoWorkflow([rev])} />);
    const report = await screen.findByTestId("report");
    expect(report.dataset.candidate).toBe("true");
    expect(screen.getAllByText("not assessed (no SME target)").length).toBe(12);
    expect(screen.getByText(/can be reviewed, never released/)).toBeTruthy();
    expect(screen.getAllByText(/SME-0004/).length).toBeGreaterThan(0);
  });

  it("says plainly when no report exists", async () => {
    const wf = fakeWorkflow({ listRevisions: async () => [REV] });
    render(<ValidationScreen projectId="p" workflow={wf} />);
    expect((await screen.findByRole("alert")).textContent).toMatch(/cannot be released/);
  });
});
