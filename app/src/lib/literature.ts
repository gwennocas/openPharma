import type { LiteratureReferenceSummary } from "./types/LiteratureReferenceSummary";

function bibEscape(value: string): string {
  return value.replaceAll("\\", "\\textbackslash{}").replaceAll("{", "\\{").replaceAll("}", "\\}").replaceAll("&", "\\&").replaceAll("%", "\\%").replaceAll("$", "\\$").replaceAll("#", "\\#").replaceAll("_", "\\_");
}

export function exportBibTeX(reference: LiteratureReferenceSummary): string {
  const key = (reference.doi ?? reference.pmid ?? `openpharma${reference.id}`).replace(/[^A-Za-z0-9]+/g, "_").replace(/^_+|_+$/g, "");
  const fields: [string, string | null][] = [
    ["title", reference.title], ["author", reference.authors.length ? reference.authors.join(" and ") : null],
    ["year", reference.publicationYear === null ? null : String(reference.publicationYear)], ["journal", reference.journal],
    ["doi", reference.doi], ["pmid", reference.pmid],
  ];
  const body = fields.filter((entry): entry is [string, string] => entry[1] !== null).map(([name, value]) => `  ${name} = {${bibEscape(value)}}`).join(",\n");
  return `@article{${key}${body ? `,\n${body}\n` : "\n"}}`;
}

function risEscape(value: string): string { return value.replaceAll("\r", " ").replaceAll("\n", " "); }
export function exportRIS(reference: LiteratureReferenceSummary): string {
  const lines = ["TY  - JOUR"];
  if (reference.title) lines.push(`TI  - ${risEscape(reference.title)}`);
  for (const author of reference.authors) lines.push(`AU  - ${risEscape(author)}`);
  if (reference.journal) lines.push(`JO  - ${risEscape(reference.journal)}`);
  if (reference.publicationYear !== null) lines.push(`PY  - ${reference.publicationYear}`);
  if (reference.doi) lines.push(`DO  - ${risEscape(reference.doi)}`);
  if (reference.pmid) lines.push(`AN  - PMID:${risEscape(reference.pmid)}`);
  lines.push("ER  -", "");
  return lines.join("\n");
}
