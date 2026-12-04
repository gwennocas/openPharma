import type { AffinityTarget } from "./types/AffinityTarget";
import type { AdvancedAffinityMatch } from "./types/AdvancedAffinityMatch";
import type { AdvancedSearchCatalog } from "./types/AdvancedSearchCatalog";
import type { StructureCandidate } from "./types/StructureCandidate";
export type { AffinityTarget, AdvancedAffinityMatch, AdvancedSearchCatalog, StructureCandidate };
export type CalculatedProperties = { molecularWeight: number; logP: number; hbd: number; hba: number };
export type SearchHit = StructureCandidate & { properties: CalculatedProperties; similarity: number | null };

export interface Molecule {
  is_valid(): boolean;
  delete(): void;
  get_descriptors(): string;
  get_substruct_match(query: Molecule): string;
  get_morgan_fp_as_uint8array(): Uint8Array;
}
export interface Rdkit { get_mol(smiles: string): Molecule | null }

export class InvalidSmilesError extends Error {
  constructor(message = "Enter a valid SMILES structure.") { super(message); this.name = "InvalidSmilesError"; }
}

function createMolecule(rdkit: Rdkit, smiles: string): Molecule {
  let molecule: Molecule | null = null;
  try { molecule = rdkit.get_mol(smiles); } catch { /* RDKit parser may throw for malformed input. */ }
  if (!molecule || !molecule.is_valid()) { molecule?.delete(); throw new InvalidSmilesError(); }
  return molecule;
}

function getProperties(molecule: Molecule): CalculatedProperties {
  const data = JSON.parse(molecule.get_descriptors()) as Record<string, unknown>;
  const molecularWeight = Number(data.amw);
  const logP = Number(data.CrippenClogP);
  const hbd = Number(data.NumHBD);
  const hba = Number(data.NumHBA);
  if (![molecularWeight, logP, hbd, hba].every(Number.isFinite)) throw new Error("RDKit.js did not return all requested calculated properties.");
  return { molecularWeight, logP, hbd, hba };
}

export type StructureMode = "substructure" | "similarity";
export function formatCalculatedNumber(value: number | null, digits = 2): string {
  return value !== null && Number.isFinite(value) ? value.toFixed(digits) : "—";
}
function compareNames(a: SearchHit, b: SearchHit): number {
  return (a.compoundName ?? a.compoundId).localeCompare(b.compoundName ?? b.compoundId);
}
function compareSimilarity(a: SearchHit, b: SearchHit): number {
  if (a.similarity === null) return b.similarity === null ? compareNames(a, b) : 1;
  if (b.similarity === null) return -1;
  return b.similarity - a.similarity || compareNames(a, b);
}

export function searchStructures(rdkit: Rdkit, querySmiles: string, candidates: StructureCandidate[], mode: StructureMode): SearchHit[] {
  const query = createMolecule(rdkit, querySmiles.trim());
  try {
    const queryFingerprint = mode === "similarity" ? query.get_morgan_fp_as_uint8array() : null;
    const results: SearchHit[] = [];
    for (const candidate of candidates) {
      let molecule: Molecule | null = null;
      try {
        molecule = rdkit.get_mol(candidate.smiles);
        if (!molecule || !molecule.is_valid()) continue;
        const properties = getProperties(molecule);
        if (mode === "substructure") {
          const match = molecule.get_substruct_match(query);
          if (!match || match === "{}" || match === "[]") continue;
          results.push({ ...candidate, properties, similarity: null });
        } else {
          const fingerprint = molecule.get_morgan_fp_as_uint8array();
          const score = tanimoto(queryFingerprint!, fingerprint);
          results.push({ ...candidate, properties, similarity: score });
        }
      } catch { /* Invalid source structures are omitted and remain visible in the source catalog. */ }
      finally { molecule?.delete(); }
    }
    return results.sort((a, b) => mode === "similarity" ? compareSimilarity(a, b) : compareNames(a, b));
  } finally { query.delete(); }
}

export function tanimoto(a: Uint8Array, b: Uint8Array): number {
  if (a.length !== b.length || a.length === 0) throw new Error("Fingerprint lengths do not match.");
  let intersection = 0; let union = 0;
  for (let i = 0; i < a.length; i += 1) {
    const common = a[i]! & b[i]!;
    const either = a[i]! | b[i]!;
    intersection += popcount(common); union += popcount(either);
  }
  return union === 0 ? 1 : intersection / union;
}
function popcount(value: number): number {
  let n = value; n -= (n >>> 1) & 0x55; n = (n & 0x33) + ((n >>> 2) & 0x33); return (((n + (n >>> 4)) & 0x0f) * 0x01) >>> 0;
}

export function matchesPropertyFilters(properties: CalculatedProperties, filters: { minMw?: number; maxMw?: number; minLogP?: number; maxLogP?: number; maxHbd?: number; maxHba?: number }): boolean {
  return (filters.minMw === undefined || properties.molecularWeight >= filters.minMw)
    && (filters.maxMw === undefined || properties.molecularWeight <= filters.maxMw)
    && (filters.minLogP === undefined || properties.logP >= filters.minLogP)
    && (filters.maxLogP === undefined || properties.logP <= filters.maxLogP)
    && (filters.maxHbd === undefined || properties.hbd <= filters.maxHbd)
    && (filters.maxHba === undefined || properties.hba <= filters.maxHba);
}
