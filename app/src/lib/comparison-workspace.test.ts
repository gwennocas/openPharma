import { describe, expect, it } from "vitest";
import { makeSavedComparison, parseSavedComparisons, putSavedComparison, removeSavedComparison, type SavedComparison } from "./comparison-workspace";

const base: SavedComparison = {
  id: "saved-1",
  name: "Histamine receptors",
  compoundIds: ["CHEMBL716", "CHEMBL654"],
  savedAt: "2026-12-07T00:00:00.000Z",
  datasetVersion: "starter-1",
  databaseContentSha256: "abc123",
};

describe("saved comparison selections", () => {
  it("stores stable compound IDs with the dataset snapshot reference", () => {
    expect(makeSavedComparison(" My note ", [
      { id: "CHEMBL716", name: "Quetiapine" }, { id: "CHEMBL654", name: "Mirtazapine" },
    ], { dataset_version: "starter-1", database_content_sha256: "abc123" }, "saved-1", base.savedAt)).toEqual({ ...base, name: "My note" });
  });

  it("ignores corrupt storage and invalid saved records", () => {
    expect(parseSavedComparisons("{")).toEqual([]);
    expect(parseSavedComparisons(JSON.stringify([base, { ...base, compoundIds: ["CHEMBL1"] }]))).toEqual([base]);
  });

  it("updates by saved ID, removes entries, and enforces the storage cap", () => {
    expect(putSavedComparison([base], { ...base, name: "Updated" })).toEqual([{ ...base, name: "Updated" }]);
    expect(removeSavedComparison([base], "saved-1")).toEqual([]);
    const many = Array.from({ length: 40 }, (_, index) => ({ ...base, id: `saved-${index}` }));
    expect(putSavedComparison(many, { ...base, id: "saved-new" })).toHaveLength(30);
    expect(putSavedComparison(many, { ...base, id: "saved-new" })[0].id).toBe("saved-new");
  });
});
