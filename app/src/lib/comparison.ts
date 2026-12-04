import { toAffinityPoint, type AffinityPoint } from "./affinity";
import type { ObservationDetail } from "./types/ObservationDetail";

const COMPARABLE_METRICS = new Set(["Ki", "Kd", "IC50", "EC50", "AC50", "pKi", "pKd", "pIC50", "pEC50", "pAC50"]);

export type CompoundObservations = { id: string; name: string; observations: ObservationDetail[] };
export type ComparisonCell = { recordCount: number; points: AffinityPoint[] };
export type ComparisonRow = {
  key: string;
  targetId: string;
  targetName: string;
  metric: string;
  assayType: string | null;
  species: string | null;
  cells: ComparisonCell[];
};
export type ComparisonWarning = { targetId: string; targetName: string; messages: string[] };
export type ComparisonData = { rows: ComparisonRow[]; warnings: ComparisonWarning[]; excludedCount: number };

function distinct(values: Array<string | null>): Array<string | null> {
  return [...new Set(values)];
}

export function buildComparisonData(compounds: CompoundObservations[]): ComparisonData {
  const grouped = new Map<string, { targetId: string; targetName: string; metric: string; assayType: string | null; species: string | null; byCompound: Map<string, ObservationDetail[]> }>();
  const targetObservations = new Map<string, ObservationDetail[]>();
  let excludedCount = 0;

  for (const compound of compounds) {
    for (const observation of compound.observations) {
      const targetItems = targetObservations.get(observation.targetId) ?? [];
      targetItems.push(observation);
      targetObservations.set(observation.targetId, targetItems);
      if (!COMPARABLE_METRICS.has(observation.metric)) {
        excludedCount += 1;
        continue;
      }
      const key = JSON.stringify([observation.targetId, observation.metric, observation.assayType, observation.species]);
      let row = grouped.get(key);
      if (!row) {
        row = {
          targetId: observation.targetId, targetName: observation.targetName ?? observation.targetId,
          metric: observation.metric, assayType: observation.assayType, species: observation.species, byCompound: new Map(),
        };
        grouped.set(key, row);
      }
      const records = row.byCompound.get(compound.id) ?? [];
      records.push(observation);
      row.byCompound.set(compound.id, records);
    }
  }

  const rows: ComparisonRow[] = [...grouped.entries()].map(([key, row]) => ({
    key, targetId: row.targetId, targetName: row.targetName, metric: row.metric, assayType: row.assayType, species: row.species,
    cells: compounds.map((compound) => {
      const records = row.byCompound.get(compound.id) ?? [];
      return { recordCount: records.length, points: records.map(toAffinityPoint).filter((point): point is AffinityPoint => point !== null) };
    }),
  })).sort((a, b) =>
    a.targetName.localeCompare(b.targetName) || a.metric.localeCompare(b.metric) ||
    (a.assayType ?? "").localeCompare(b.assayType ?? "") || (a.species ?? "").localeCompare(b.species ?? ""),
  );

  const warnings: ComparisonWarning[] = [];
  for (const [targetId, observations] of targetObservations) {
    const relevant = observations.filter((item) => COMPARABLE_METRICS.has(item.metric));
    const messages: string[] = [];
    if (distinct(relevant.map((item) => item.metric)).length > 1) messages.push("Metrics differ; shown in separate rows.");
    if (distinct(relevant.map((item) => item.assayType)).length > 1) messages.push("Assay types differ or are missing; shown in separate rows.");
    const species = distinct(relevant.map((item) => item.species));
    if (species.filter(Boolean).length > 1) messages.push("Species differ; shown in separate rows.");
    if (species.includes(null)) messages.push("Species is not reported for some records.");
    if (messages.length) warnings.push({ targetId, targetName: relevant[0]?.targetName ?? targetId, messages });
  }

  return { rows, warnings, excludedCount };
}

export function logPosition(valueNm: number, minExponent: number, maxExponent: number): number {
  if (!Number.isFinite(valueNm) || valueNm <= 0 || minExponent >= maxExponent) return 0;
  const position = (Math.log10(valueNm) - minExponent) / (maxExponent - minExponent);
  return Math.max(0, Math.min(1, position));
}
