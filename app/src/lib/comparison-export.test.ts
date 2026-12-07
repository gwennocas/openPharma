import { describe, expect, it } from "vitest";
import { buildComparisonData, type CompoundObservations } from "./comparison";
import { comparisonCsv, comparisonJson, type ComparisonDatasetStatus } from "./comparison-export";
import type { ObservationDetail } from "./types/ObservationDetail";

const observation: ObservationDetail = {
  id: 12n,
  compoundId: "CHEMBL1",
  compoundName: "Example, molecule",
  targetId: "CHEMBL_TARGET1",
  targetName: "Histamine H1 receptor",
  originalValue: "10",
  originalLowerBound: null,
  originalUpperBound: null,
  originalUnit: "nM",
  qualifier: "=",
  metric: "Ki",
  assayType: "B",
  species: "Homo sapiens",
  tissue: null,
  conditions: null,
  detectionMethod: null,
  sourceKind: "experimental",
  normalizedValue: 1e-9,
  normalizedUnit: "M",
  source: "ChEMBL",
  sourceRecordId: "CHEMBL_ACT_1",
  doi: "10.1000/example",
  pmid: null,
  referenceId: null,
  dataValidityComment: null,
  potentialDuplicate: false,
  activityComment: "\t=1+1, note",
  relations: [],
};

const compounds: CompoundObservations[] = [{ id: "CHEMBL1", name: "Example, molecule", observations: [observation] }];
const dataset: ComparisonDatasetStatus = {
  dataset_version: "openpharma-chembl37-starter-1",
  schema_version: 14,
  database_content_sha256: "abc123",
  sources: [{ name: "ChEMBL", version: "37", license: "CC BY-SA 3.0", url: "https://www.ebi.ac.uk/chembl/" }],
};

describe("comparison exports", () => {
  it("exports one source observation per CSV row with context, license, and spreadsheet-safe text", () => {
    const csv = comparisonCsv(compounds, dataset);
    const lines = csv.trimEnd().split("\r\n");

    expect(lines).toHaveLength(2);
    expect(lines[0]).toContain('"original_value"');
    expect(lines[1]).toContain('"12"');
    expect(lines[1]).toContain('"\'\t=1+1, note"');
    expect(lines[1]).toContain('"CC BY-SA 3.0"');
    expect(lines[1]).toContain('"Example, molecule"');
    expect(lines[1]).toContain('"10.1000/example"');
  });

  it("exports the exact observation and the comparison's grouping and plotted IDs as JSON", () => {
    const comparison = buildComparisonData(compounds);
    const result = JSON.parse(comparisonJson(compounds, comparison, dataset, "2026-12-07T00:00:00.000Z"));

    expect(result.format).toBe("openpharma-comparison");
    expect(result.dataset.database_content_sha256).toBe("abc123");
    expect(result.dataset.sources[0].license).toBe("CC BY-SA 3.0");
    expect(result.method.rowGrouping).toEqual(["targetId", "metric", "assayType", "species"]);
    expect(result.matrix[0].cells[0]).toEqual({ compoundId: "CHEMBL1", recordCount: 1, plottedPoints: [{ observationId: "12", valueNm: 10, upperNm: null, qualifier: "=" }] });
    expect(result.observations[0].comparisonCompound.id).toBe("CHEMBL1");
    expect(result.observations[0].observation.id).toBe("12");
    expect(result.observations[0].observation.originalValue).toBe("10");
    expect(result.observations[0].observation.activityComment).toBe("\t=1+1, note");
  });
});
