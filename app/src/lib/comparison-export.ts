import type { CompoundObservations } from "./comparison";
import type { ComparisonData } from "./comparison";
import type { ObservationDetail } from "./types/ObservationDetail";

export type ComparisonDatasetStatus = {
  dataset_version?: string | null;
  schema_version?: number | null;
  database_content_sha256?: string | null;
  database_file_sha256?: string | null;
  sources?: Array<{ name: string; version: string; license: string; url?: string | null }>;
};

const CSV_COLUMNS = [
  "compound_id", "compound_name", "observation_id", "target_id", "target_name", "metric",
  "original_value", "original_lower_bound", "original_upper_bound", "original_unit", "qualifier",
  "assay_type", "species", "tissue", "conditions", "detection_method", "source_kind",
  "normalized_value", "normalized_unit", "source", "source_record_id", "source_version",
  "source_license", "doi", "pmid", "reference_id", "data_validity_comment", "potential_duplicate",
  "activity_comment", "relations_json", "dataset_version", "schema_version", "database_content_sha256",
] as const;

function csvCell(value: unknown): string {
  if (value === null || value === undefined) return "";
  const raw = typeof value === "bigint" ? value.toString() : String(value);
  const safe = /^\s*[=+\-@]/.test(raw) ? `'${raw}` : raw;
  return `"${safe.replaceAll('"', '""')}"`;
}

function serialize(value: unknown): string {
  return JSON.stringify(value, (_key, item: unknown) => typeof item === "bigint" ? item.toString() : item, 2);
}

function sortedObservations(compounds: CompoundObservations[]) {
  return compounds.flatMap((compound) => compound.observations.map((observation) => ({ compound, observation })))
    .sort((a, b) => a.compound.id.localeCompare(b.compound.id) || a.observation.targetId.localeCompare(b.observation.targetId) ||
      a.observation.metric.localeCompare(b.observation.metric) || (a.observation.assayType ?? "").localeCompare(b.observation.assayType ?? "") ||
      (a.observation.species ?? "").localeCompare(b.observation.species ?? "") || (a.observation.id < b.observation.id ? -1 : a.observation.id > b.observation.id ? 1 : 0));
}

function sourceLicense(source: string | null, dataset: ComparisonDatasetStatus) {
  if (!source) return { version: "", license: "" };
  const match = dataset.sources?.find((item) => item.name.toLocaleLowerCase() === source.toLocaleLowerCase());
  return match ? { version: match.version, license: match.license } : { version: "", license: "Not listed in dataset manifest" };
}

function csvObservationRow(
  compound: CompoundObservations,
  item: ObservationDetail,
  dataset: ComparisonDatasetStatus,
): unknown[] {
  const attribution = sourceLicense(item.source, dataset);
  return [
    compound.id, compound.name, item.id, item.targetId, item.targetName, item.metric,
    item.originalValue, item.originalLowerBound, item.originalUpperBound, item.originalUnit, item.qualifier,
    item.assayType, item.species, item.tissue, item.conditions, item.detectionMethod, item.sourceKind,
    item.normalizedValue, item.normalizedUnit, item.source, item.sourceRecordId, attribution.version,
    attribution.license, item.doi, item.pmid, item.referenceId, item.dataValidityComment,
    item.potentialDuplicate, item.activityComment, serialize(item.relations), dataset.dataset_version,
    dataset.schema_version, dataset.database_content_sha256,
  ];
}

export function comparisonCsv(compounds: CompoundObservations[], dataset: ComparisonDatasetStatus): string {
  const header = CSV_COLUMNS.map(csvCell).join(",");
  const records = sortedObservations(compounds).map(({ compound, observation }) =>
    csvObservationRow(compound, observation, dataset).map(csvCell).join(","));
  return [header, ...records].join("\r\n") + "\r\n";
}

export function comparisonJson(
  compounds: CompoundObservations[],
  comparison: ComparisonData,
  dataset: ComparisonDatasetStatus,
  exportedAt: string,
): string {
  const bundle = {
    format: "openpharma-comparison",
    formatVersion: 1,
    exportedAt,
    dataset,
    compounds: compounds.map(({ id, name }) => ({ id, name })),
    method: {
      rowGrouping: ["targetId", "metric", "assayType", "species"],
      excludedRecordCount: comparison.excludedCount,
      note: "Observations are exported individually. The comparison matrix does not average or merge source records.",
    },
    matrix: comparison.rows.map((row) => ({
      targetId: row.targetId,
      targetName: row.targetName,
      metric: row.metric,
      assayType: row.assayType,
      species: row.species,
      cells: row.cells.map((cell, index) => ({
        compoundId: compounds[index]?.id ?? null,
        recordCount: cell.recordCount,
        plottedPoints: cell.points.map((point) => ({
          observationId: point.observation.id.toString(),
          valueNm: point.valueNm,
          upperNm: point.upperNm,
          qualifier: point.qualifier,
        })),
      })),
    })),
    observations: sortedObservations(compounds).map(({ compound, observation }) => ({
      comparisonCompound: { id: compound.id, name: compound.name },
      observation,
    })),
  };
  return serialize(bundle) + "\n";
}
