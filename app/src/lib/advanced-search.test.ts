import { describe, expect, it, vi } from "vitest";
import { formatCalculatedNumber, InvalidSmilesError, matchesPropertyFilters, searchStructures, tanimoto, type Molecule, type Rdkit, type StructureCandidate } from "./advanced-search";

const candidate: StructureCandidate = { compoundId: "CHEMBL1", compoundName: "Ethanol", smiles: "CCO" };
function molecule(valid = true, match = "{atoms:[0]}", fp = new Uint8Array([0b00000111])): Molecule {
  return { is_valid: () => valid, delete: vi.fn(), get_descriptors: () => JSON.stringify({ amw: 46.07, CrippenClogP: -0.001, NumHBD: 1, NumHBA: 1 }), get_substruct_match: () => match, get_morgan_fp_as_uint8array: () => fp };
}
function rdkitFor(query: Molecule, target: Molecule): Rdkit { return { get_mol: vi.fn().mockReturnValueOnce(query).mockReturnValue(target) }; }

describe("advanced molecular search", () => {
  it("keeps a missing calculated score separate from a reported zero", () => {
    expect(formatCalculatedNumber(null, 3)).toBe("—");
    expect(formatCalculatedNumber(0, 3)).toBe("0.000");
  });
  it("finds substructures and returns explicitly calculated descriptors", () => {
    const query = molecule(); const target = molecule();
    const hits = searchStructures(rdkitFor(query, target), "C", [candidate], "substructure");
    expect(hits).toHaveLength(1); expect(hits[0]?.properties).toEqual({ molecularWeight: 46.07, logP: -0.001, hbd: 1, hba: 1 });
    expect(query.delete).toHaveBeenCalledOnce(); expect(target.delete).toHaveBeenCalledOnce();
  });
  it("returns a clear error for invalid SMILES", () => {
    expect(() => searchStructures({ get_mol: () => null }, "C1(", [candidate], "substructure")).toThrow(InvalidSmilesError);
  });
  it("sorts Morgan similarity with Tanimoto and filters calculated properties", () => {
    expect(tanimoto(new Uint8Array([0b0011]), new Uint8Array([0b0101]))).toBeCloseTo(1 / 3);
    const hits = searchStructures(rdkitFor(molecule(true, "", new Uint8Array([0b0011])), molecule(true, "", new Uint8Array([0b0101]))), "C", [candidate], "similarity");
    expect(hits[0]?.similarity).toBeCloseTo(1 / 3);
    expect(matchesPropertyFilters(hits[0]!.properties, { maxMw: 50, maxHbd: 1, maxLogP: 0 } )).toBe(true);
    expect(matchesPropertyFilters(hits[0]!.properties, { minMw: 50 })).toBe(false);
  });
});
