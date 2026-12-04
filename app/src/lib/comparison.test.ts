import { describe, expect, it } from "vitest";
import { buildComparisonData, logPosition } from "./comparison";
import type { ObservationDetail } from "./types/ObservationDetail";

function observation(compoundId: string, overrides: Partial<ObservationDetail> = {}): ObservationDetail {
  return {
    id: 1n, compoundId, compoundName: compoundId, targetId: "T1",
    targetName: "Histamine H1 receptor", originalValue: "10", originalLowerBound: null, originalUpperBound: null,
    originalUnit: "nM", qualifier: "=", metric: "Ki", assayType: "B", species: "Homo sapiens", tissue: null,
    conditions: null, detectionMethod: null, sourceKind: "experimental", normalizedValue: null, normalizedUnit: null,
    source: "ChEMBL", sourceRecordId: null, doi: null, pmid: null, referenceId: null, dataValidityComment: null,
    potentialDuplicate: null, activityComment: null, relations: [], ...overrides,
  };
}

describe("pharmacology comparison", () => {
  it("keeps metric, assay, and species lanes separate and reports methodological differences", () => {
    const data = buildComparisonData([
      { id: "C1", name: "Compound 1", observations: [observation("C1"), observation("C1", { id: 2n, metric: "IC50" })] },
      { id: "C2", name: "Compound 2", observations: [observation("C2", { assayType: "F", species: "Mus musculus" })] },
    ]);
    expect(data.rows).toHaveLength(3);
    expect(data.rows.find((row) => row.metric === "Ki" && row.assayType === "B")?.cells.map((cell) => cell.recordCount)).toEqual([1, 0]);
    expect(data.warnings[0].messages).toContain("Metrics differ; shown in separate rows.");
    expect(data.warnings[0].messages).toContain("Assay types differ or are missing; shown in separate rows.");
    expect(data.warnings[0].messages).toContain("Species differ; shown in separate rows.");
  });

  it("keeps absent cells distinct from records with missing or zero values", () => {
    const data = buildComparisonData([
      { id: "C1", name: "Compound 1", observations: [] },
      { id: "C2", name: "Compound 2", observations: [
        observation("C2", { id: 2n, originalValue: null }),
        observation("C2", { id: 3n, originalValue: "0" }),
      ] },
    ]);
    expect(data.rows).toHaveLength(1);
    expect(data.rows[0].cells[0]).toEqual({ recordCount: 0, points: [] });
    expect(data.rows[0].cells[1]).toEqual({ recordCount: 2, points: [] });
  });

  it("retains every study value, reports excluded metrics, and maps concentrations logarithmically", () => {
    const data = buildComparisonData([{
      id: "C1", name: "Compound 1", observations: [
        observation("C1", { id: 1n, originalValue: "1" }),
        observation("C1", { id: 2n, originalValue: "100" }),
        observation("C1", { id: 3n, metric: "Emax", originalValue: "50", originalUnit: "%" }),
      ],
    }]);
    expect(data.rows[0].cells[0].points.map((point) => point.valueNm)).toEqual([1, 100]);
    expect(data.rows[0].cells[0].recordCount).toBe(2);
    expect(data.excludedCount).toBe(1);
    expect(logPosition(10, 0, 2)).toBe(0.5);
    expect(logPosition(0, 0, 2)).toBe(0);
  });
});
