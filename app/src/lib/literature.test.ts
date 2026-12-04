import { describe, expect, it } from "vitest";
import { exportBibTeX, exportRIS } from "./literature";
import type { LiteratureReferenceSummary } from "./types/LiteratureReferenceSummary";

const partial: LiteratureReferenceSummary = { id: 3, doi: null, pmid: "12345", title: null, authors: [], publicationYear: null, journal: null, publicationTypes: [], linkedObservationCount: 2 };
describe("literature exports", () => {
  it("exports only reported fields and leaves incomplete citation values absent", () => {
    expect(exportBibTeX(partial)).toBe("@article{12345,\n  pmid = {12345}\n}");
    expect(exportRIS(partial)).toBe("TY  - JOUR\nAN  - PMID:12345\nER  -\n");
  });
  it("escapes BibTeX special characters and retains authors and identifiers in RIS", () => {
    const full = { ...partial, doi: "10.1000/a_b", title: "Drug & target", authors: ["A, One", "B Two"], publicationYear: 2024, journal: "J%" };
    expect(exportBibTeX(full)).toContain("Drug \\& target");
    expect(exportBibTeX(full)).toContain("A, One and B Two");
    expect(exportRIS(full)).toContain("DO  - 10.1000/a_b");
  });
});
