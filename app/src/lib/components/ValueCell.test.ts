// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import ValueCell from "./ValueCell.svelte";

afterEach(cleanup);

describe("ValueCell", () => {
  it("renders a missing measurement as explicitly absent", () => {
    render(ValueCell, { props: { value: null, missingLabel: "Not reported" } });
    expect(screen.getByTestId("missing-value").textContent).toBe("Not reported");
    expect(screen.queryByTestId("observed-value")).toBeNull();
  });

  it("keeps a reported zero distinct from missing data", () => {
    render(ValueCell, { props: { value: 0, unit: "nM" } });
    expect(screen.getByTestId("observed-value").textContent).toBe("0nM");
    expect(screen.queryByTestId("missing-value")).toBeNull();
  });

  it("preserves the source qualifier and interval bounds", () => {
    render(ValueCell, { props: { value: null, qualifier: "interval", lowerBound: "2", upperBound: "8", unit: "nM" } });
    expect(screen.getByTestId("observed-value").textContent).toContain("2–8nM");
  });
});
