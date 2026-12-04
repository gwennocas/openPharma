import { describe, expect, it } from "vitest";
import { buildAffinityGroups, buildDivergenceGroups, toAffinityPoint } from "./affinity";
import type { ObservationDetail } from "./types/ObservationDetail";

function observation(overrides: Partial<ObservationDetail> = {}): ObservationDetail {
  return {
    id: 1n, compoundId: "CHEMBL716", compoundName: "Quetiapine", targetId: "CHEMBL231",
    targetName: "Histamine H1 receptor", originalValue: "10", originalLowerBound: null,
    originalUpperBound: null, originalUnit: "nM", qualifier: "=", metric: "Ki", assayType: "B",
    species: "Homo sapiens", tissue: null, conditions: null, detectionMethod: null,
    sourceKind: "experimental", normalizedValue: null, normalizedUnit: null, source: "ChEMBL",
    sourceRecordId: "activity:1", doi: null, pmid: null, referenceId: null, dataValidityComment: null,
    potentialDuplicate: null, activityComment: null, relations: [],
    ...overrides,
  };
}

describe("affinity visualization", () => {
  it("converts concentration units for a logarithmic axis and preserves limit direction", () => {
    const point = toAffinityPoint(observation({ originalValue: "0.01", originalUnit: "uM", qualifier: "<" }));
    expect(point?.valueNm).toBe(10);
    expect(point?.qualifier).toBe("<");
  });

  it("converts pKi to nM while reversing concentration-limit direction", () => {
    const point = toAffinityPoint(observation({ originalValue: "8", originalUnit: null, qualifier: "<", metric: "pKi" }));
    expect(point?.valueNm).toBe(10);
    expect(point?.qualifier).toBe(">");
    expect(toAffinityPoint(observation({ originalValue: "-1", originalUnit: null, metric: "pKi" }))?.valueNm).toBe(1e10);
  });

  it("plots intervals as ranges and rejects missing, zero, and incompatible values", () => {
    const interval = toAffinityPoint(observation({
      originalValue: null, originalLowerBound: "2", originalUpperBound: "5", qualifier: "interval",
    }));
    expect(interval).toMatchObject({ valueNm: 2, upperNm: 5, qualifier: "interval" });
    expect(toAffinityPoint(observation({ originalValue: null }))).toBeNull();
    expect(toAffinityPoint(observation({ originalValue: "0" }))).toBeNull();
    expect(toAffinityPoint(observation({ originalUnit: "%" }))).toBeNull();
  });

  it("keeps metrics and assay types in independent groups without averaging observations", () => {
    const groups = buildAffinityGroups([
      observation({ id: 1n, originalValue: "10" }),
      observation({ id: 2n, originalValue: "100" }),
      observation({ id: 3n, metric: "IC50", assayType: "F", originalValue: "50" }),
    ], "target");
    expect(groups).toHaveLength(2);
    expect(groups.find((group) => group.metric === "Ki")?.points.map((point) => point.valueNm)).toEqual([10, 100]);
    expect(groups.find((group) => group.metric === "IC50")?.assayType).toBe("F");
  });

  it("shows a divergence group for distinct reported observations and keeps duplicates distinguishable", () => {
    const groups = buildDivergenceGroups([
      observation({ id: 1n, originalValue: "10" }),
      observation({ id: 2n, originalValue: "100", species: null }),
      observation({ id: 3n, originalValue: "10", potentialDuplicate: true }),
    ], "target");
    expect(groups).toHaveLength(1);
    expect(groups[0].observations).toHaveLength(3);
    expect(groups[0].observations[1].species).toBeNull();
    expect(groups[0].observations[2].potentialDuplicate).toBe(true);
  });
});
