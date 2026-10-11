import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixtureReport from "../../../../fixtures/interchange/mock_trouser_round_trip.json";
import { InterchangeScreen } from "./InterchangeScreen.tsx";
import type { InspectionReport, InterchangeBridge, RoundTripReport } from "./types.ts";

afterEach(cleanup);
const REPORT = fixtureReport as unknown as RoundTripReport;

function bridge(over: Partial<InterchangeBridge> = {}): InterchangeBridge {
  return {
    export: vi.fn(async () => ({ dxf: "0\nEOF\n", report: REPORT })),
    inspect: vi.fn(async (_t, units): Promise<InspectionReport> => ({
      ...REPORT.inspection,
      units: units === null ? REPORT.inspection.units : { resolved: "Centimetre", source: "explicit", header_insunits: 4 },
      ambiguities: units === null ? [] : [{ code: "units_conflict", detail: "operator chose cm but the file declares mm", blocking: false }],
    })),
    ...over,
  };
}

describe("InterchangeScreen (P1-049/P1-050)", () => {
  it("browser without a kernel shows the kernel reference report and disables inspection", () => {
    render(<InterchangeScreen bridge={undefined} />);
    expect(screen.getByRole("note").textContent).toMatch(/desktop kernel/);
    expect(screen.getByText(/Re-read check: passed/)).toBeTruthy();
    expect(screen.getAllByText("anchor identities").length).toBe(2);
    expect(screen.getByLabelText("Units").matches(":disabled")).toBe(true);
  });

  it("exports through the kernel and shows round-trip checks, losses and the synthetic label", async () => {
    const b = bridge();
    render(<InterchangeScreen bridge={b} />);
    fireEvent.click(screen.getByText("Export DXF (PCAD-NEUTRAL)"));
    expect(await screen.findByText(/Re-read check: passed/)).toBeTruthy();
    expect(screen.getByText(/SYNTHETIC_NOT_FOR_PRODUCTION — not for production cutting/)).toBeTruthy();
    expect(screen.getAllByText(/piece name/).length).toBeGreaterThan(0);
    expect(screen.getByText("Save DXF").getAttribute("aria-disabled")).toBe("false");
  });

  it("requires an explicit units decision before inspecting and shows ambiguities", async () => {
    const b = bridge();
    render(<InterchangeScreen bridge={b} />);
    const file = new File(["0\nEOF\n"], "x.dxf");
    fireEvent.change(screen.getByLabelText("DXF file"), { target: { files: [file] } });
    await waitFor(() => expect(screen.getByText("Inspect").getAttribute("title")).toBe("Choose units explicitly."));
    fireEvent.click(screen.getByText("Inspect"));
    expect(b.inspect).not.toHaveBeenCalled();
    fireEvent.change(screen.getByLabelText("Units"), { target: { value: "cm" } });
    fireEvent.click(screen.getByText("Inspect"));
    await waitFor(() => expect(b.inspect).toHaveBeenCalledWith("0\nEOF\n", "cm"));
    expect(await screen.findByText(/units conflict/)).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Units"), { target: { value: "header" } });
    fireEvent.click(screen.getByText("Inspect"));
    await waitFor(() => expect(b.inspect).toHaveBeenLastCalledWith("0\nEOF\n", null));
  });

  it("surfaces kernel refusals", async () => {
    render(<InterchangeScreen bridge={bridge({ export: async () => Promise.reject({ code: "refused", detail: "the project is not a production candidate" }) })} />);
    fireEvent.click(screen.getByText("Export DXF (PCAD-NEUTRAL)"));
    expect((await screen.findByRole("alert")).textContent).toMatch(/production candidate/);
  });
});
