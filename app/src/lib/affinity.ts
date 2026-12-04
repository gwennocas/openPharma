import type { ObservationDetail } from "./types/ObservationDetail";

const CONCENTRATION_FACTORS_TO_NM: Record<string, number> = {
  M: 1e9,
  "mol/L": 1e9,
  mM: 1e6,
  "mmol/L": 1e6,
  uM: 1e3,
  "umol/L": 1e3,
  "µM": 1e3,
  "μM": 1e3,
  nM: 1,
  "nmol/L": 1,
  pM: 1e-3,
  "pmol/L": 1e-3,
  fM: 1e-6,
  "fmol/L": 1e-6,
};

const PX_METRICS: Record<string, string> = {
  pKi: "Ki",
  pKd: "Kd",
  pIC50: "IC50",
  pEC50: "EC50",
  pAC50: "AC50",
};

export type AffinityPoint = {
  observation: ObservationDetail;
  valueNm: number;
  upperNm: number | null;
  qualifier: string;
};

export type AffinityGroup = {
  entityId: string;
  entityName: string;
  metric: string;
  assayType: string | null;
  points: AffinityPoint[];
};

export type DivergenceGroup = {
  entityId: string;
  entityName: string;
  observations: ObservationDetail[];
};

function finitePositive(value: string | null): number | null {
  if (value === null || value.trim() === "") return null;
  const parsed = Number(value);
  return Number.isFinite(parsed) && parsed > 0 ? parsed : null;
}

function finiteNumber(value: string | null): number | null {
  if (value === null || value.trim() === "") return null;
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : null;
}

/** Convert source values to nM for plotting without replacing their stored value. */
export function toAffinityPoint(observation: ObservationDetail): AffinityPoint | null {
  const metric = observation.metric.trim();
  const normalizedMetric = PX_METRICS[metric];
  let qualifier = observation.qualifier ?? "";

  if (normalizedMetric) {
    if (observation.originalUnit !== null) return null;
    const reversed: Record<string, string> = { "<": ">", ">": "<" };
    qualifier = reversed[qualifier] ?? qualifier;
    if (observation.qualifier === "interval") {
      const low = finiteNumber(observation.originalLowerBound);
      const high = finiteNumber(observation.originalUpperBound);
      if (low === null || high === null || low > high) return null;
      const valueNm = 10 ** (9 - high);
      const upperNm = 10 ** (9 - low);
      if (!Number.isFinite(valueNm) || !Number.isFinite(upperNm) || valueNm <= 0 || upperNm < valueNm) return null;
      return { observation, valueNm, upperNm, qualifier };
    }
    const value = finiteNumber(observation.originalValue);
    if (value === null || !["=", "<", ">", "~"].includes(qualifier)) return null;
    const valueNm = 10 ** (9 - value);
    if (!Number.isFinite(valueNm) || valueNm <= 0) return null;
    return { observation, valueNm, upperNm: null, qualifier };
  }

  if (!["Ki", "Kd", "IC50", "EC50", "AC50"].includes(metric)) return null;
  const factor = observation.originalUnit === null ? undefined : CONCENTRATION_FACTORS_TO_NM[observation.originalUnit];
  if (factor === undefined || !["=", "<", ">", "~", "interval"].includes(qualifier)) return null;
  if (qualifier === "interval") {
    const low = finitePositive(observation.originalLowerBound) ?? finitePositive(observation.originalValue);
    const high = finitePositive(observation.originalUpperBound);
    if (low === null || high === null || high < low) return null;
    const valueNm = low * factor;
    const upperNm = high * factor;
    if (!Number.isFinite(valueNm) || !Number.isFinite(upperNm) || valueNm <= 0 || upperNm < valueNm) return null;
    return { observation, valueNm, upperNm, qualifier };
  }
  const value = finitePositive(observation.originalValue);
  if (value === null) return null;
  const valueNm = value * factor;
  if (!Number.isFinite(valueNm) || valueNm <= 0) return null;
  return { observation, valueNm, upperNm: null, qualifier };
}

export function buildAffinityGroups(observations: ObservationDetail[], direction: "target" | "compound"): AffinityGroup[] {
  const groups = new Map<string, AffinityGroup>();
  for (const observation of observations) {
    const point = toAffinityPoint(observation);
    if (!point) continue;
    const entityId = direction === "target" ? observation.targetId : observation.compoundId;
    const entityName = (direction === "target" ? observation.targetName : observation.compoundName) ?? entityId;
    const key = JSON.stringify([entityId, observation.metric, observation.assayType]);
    let group = groups.get(key);
    if (!group) {
      group = { entityId, entityName, metric: observation.metric, assayType: observation.assayType, points: [] };
      groups.set(key, group);
    }
    group.points.push(point);
  }
  return [...groups.values()].sort((a, b) =>
    a.entityName.localeCompare(b.entityName) || a.metric.localeCompare(b.metric) || (a.assayType ?? "").localeCompare(b.assayType ?? ""),
  );
}

export function buildDivergenceGroups(observations: ObservationDetail[], direction: "target" | "compound"): DivergenceGroup[] {
  const groups = new Map<string, DivergenceGroup>();
  for (const observation of observations) {
    const entityId = direction === "target" ? observation.targetId : observation.compoundId;
    const entityName = (direction === "target" ? observation.targetName : observation.compoundName) ?? entityId;
    let group = groups.get(entityId);
    if (!group) {
      group = { entityId, entityName, observations: [] };
      groups.set(entityId, group);
    }
    group.observations.push(observation);
  }
  return [...groups.values()]
    .filter((group) => new Set(group.observations.map((item) => JSON.stringify([
      item.metric, item.assayType, item.originalValue, item.originalLowerBound, item.originalUpperBound, item.originalUnit, item.qualifier,
    ]))).size > 1)
    .sort((a, b) => a.entityName.localeCompare(b.entityName));
}

export function logDomain(points: AffinityPoint[]): { minExponent: number; maxExponent: number } | null {
  const values = points.flatMap((point) => point.upperNm === null ? [point.valueNm] : [point.valueNm, point.upperNm]);
  if (!values.length || values.some((value) => !Number.isFinite(value) || value <= 0)) return null;
  const minExponent = Math.floor(Math.log10(Math.min(...values))) - 1;
  const maxExponent = Math.ceil(Math.log10(Math.max(...values))) + 1;
  return { minExponent, maxExponent };
}
