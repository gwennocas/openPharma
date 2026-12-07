import type { ComparisonDatasetStatus } from "./comparison-export";

export const SAVED_COMPARISONS_KEY = "openpharma.saved-comparisons.v1";
export const MAX_SAVED_COMPARISONS = 30;

export type SavedComparison = {
  id: string;
  name: string;
  compoundIds: string[];
  savedAt: string;
  datasetVersion: string | null;
  databaseContentSha256: string | null;
};

export function parseSavedComparisons(raw: string | null): SavedComparison[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter((value): value is SavedComparison => {
      if (!value || typeof value !== "object") return false;
      const item = value as Partial<SavedComparison>;
      return typeof item.id === "string" && item.id.length <= 80 &&
        typeof item.name === "string" && item.name.trim().length > 0 && item.name.length <= 80 &&
        Array.isArray(item.compoundIds) && item.compoundIds.length >= 2 && item.compoundIds.length <= 5 &&
        item.compoundIds.every((id) => typeof id === "string" && id.length > 0 && id.length <= 240) &&
        typeof item.savedAt === "string" &&
        (item.datasetVersion === null || typeof item.datasetVersion === "string") &&
        (item.databaseContentSha256 === null || typeof item.databaseContentSha256 === "string");
    }).slice(0, MAX_SAVED_COMPARISONS);
  } catch {
    return [];
  }
}

export function makeSavedComparison(
  name: string,
  compounds: Array<{ id: string; name: string }>,
  dataset: ComparisonDatasetStatus,
  id: string,
  savedAt: string,
): SavedComparison {
  return {
    id,
    name: name.trim().slice(0, 80),
    compoundIds: compounds.map((compound) => compound.id),
    savedAt,
    datasetVersion: dataset.dataset_version ?? null,
    databaseContentSha256: dataset.database_content_sha256 ?? null,
  };
}

export function putSavedComparison(items: SavedComparison[], item: SavedComparison): SavedComparison[] {
  return [item, ...items.filter((saved) => saved.id !== item.id)].slice(0, MAX_SAVED_COMPARISONS);
}

export function removeSavedComparison(items: SavedComparison[], id: string): SavedComparison[] {
  return items.filter((item) => item.id !== id);
}
