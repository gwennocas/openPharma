<script lang="ts">
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import { preferences } from "$lib/preferences.svelte";
  import { exportBibTeX, exportRIS } from "$lib/literature";
  import type { LiteratureReferenceDetail } from "$lib/types/LiteratureReferenceDetail";
  import type { LiteratureMetadata } from "$lib/types/LiteratureMetadata";
  import type { LiteratureReferenceSummary } from "$lib/types/LiteratureReferenceSummary";
  let detail = $state<LiteratureReferenceDetail | null>(null); let error = $state(""); let loading = $state(true); let updating = $state(false); let updateMessage = $state("");
  const en = $derived(preferences.locale === "en");
  $effect(() => { const id = Number(page.params.id); let active = true; loading = true; void invoke<LiteratureReferenceDetail>("get_literature_reference", { id }).then((value) => { if (active) detail = value; }).catch((reason: unknown) => { if (active) { detail = null; error = String(reason); } }).finally(() => { if (active) loading = false; }); return () => { active = false; }; });
  function saveFile(filename: string, text: string, type: string) { const url = URL.createObjectURL(new Blob([text], { type })); const a = document.createElement("a"); a.href = url; a.download = filename; a.click(); URL.revokeObjectURL(url); }
  function exportEntry(format: "bib" | "ris") { if (!detail) return; const ref = detail.reference; const content = format === "bib" ? exportBibTeX(ref) : exportRIS(ref); saveFile(`${ref.pmid ?? ref.doi ?? `reference-${ref.id}`}.${format === "bib" ? "bib" : "ris"}`, content, "text/plain;charset=utf-8"); }
  async function updateMetadata() {
    if (!detail) return; const ref = detail.reference; const identifier = ref.pmid ? `EXT_ID:${encodeURIComponent(ref.pmid)} AND SRC:MED` : `DOI:${encodeURIComponent(ref.doi ?? "")}`;
    updating = true; updateMessage = "";
    try {
      const response = await fetch(`https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=${identifier}&format=json&resultType=core`);
      if (!response.ok) throw new Error(`Europe PMC returned HTTP ${response.status}`);
      const payload = await response.json() as { resultList?: { result?: Record<string, unknown>[] } };
      const record = payload.resultList?.result?.[0]; if (!record) throw new Error("Europe PMC returned no matching record.");
      const str = (value: unknown) => typeof value === "string" && value.trim() ? value.trim() : null;
      const list = (value: unknown, key: string) => { const raw = (value as Record<string, unknown> | null)?.[key]; const items = Array.isArray(raw) ? raw : raw ? [raw] : []; return items.flatMap((item) => { if (typeof item === "string") return [item]; if (item && typeof item === "object") { const name = (item as Record<string, unknown>).fullName; return typeof name === "string" ? [name] : []; } return []; }); };
      const yearText = str(record.firstPublicationDate)?.slice(0,4) ?? str(record.pubYear);
      const metadata: LiteratureMetadata = {
        doi: str(record.doi), pmid: str(record.pmid), title: str(record.title), authors: list(record.authorList, "author"),
        publicationYear: yearText && /^\d{4}$/.test(yearText) ? Number(yearText) : null,
        journal: str((record.journalInfo as Record<string, unknown> | undefined)?.journal && (((record.journalInfo as Record<string, unknown>).journal as Record<string, unknown>).title)) ?? str(record.journalTitle),
        volume: str((record.journalInfo as Record<string, unknown> | undefined)?.volume) ?? str(record.journalVolume),
        issue: str((record.journalInfo as Record<string, unknown> | undefined)?.issue) ?? str(record.issue), pages: str(record.pageInfo),
        publicationTypes: list(record.pubTypeList, "pubType"), sourceRecordId: str(record.id) ?? str(record.pmid) ?? "",
        sourceUrl: str(record.pmid) ? `https://europepmc.org/article/MED/${encodeURIComponent(str(record.pmid)!)}` : `https://europepmc.org/article/MED/${encodeURIComponent(str(record.doi) ?? "")}`,
        retrievedAt: new Date().toISOString(), license: null,
      };
      await invoke("save_literature_metadata", { id: ref.id, metadata });
      detail = await invoke<LiteratureReferenceDetail>("get_literature_reference", { id: ref.id }); updateMessage = en ? "Bibliographic metadata updated from Europe PMC. No abstract was stored." : "Metadados bibliográficos atualizados via Europe PMC. Nenhum resumo foi armazenado.";
    } catch (reason) { updateMessage = String(reason); } finally { updating = false; }
  }
  function originalUrl(ref: LiteratureReferenceSummary) { return ref.pmid ? `https://pubmed.ncbi.nlm.nih.gov/${encodeURIComponent(ref.pmid)}/` : ref.doi ? `https://doi.org/${encodeURIComponent(ref.doi)}` : null; }
</script>

<svelte:head><title>{detail?.reference.title ?? (en ? "Reference" : "Referência")} · openPharma</title></svelte:head>
{#if loading}<p role="status">{en ? "Loading local reference…" : "Carregando referência local…"}</p>{:else if error || !detail}<section class="panel detail-message" role="alert"><h1 class="page-title">{en ? "Reference unavailable" : "Referência indisponível"}</h1><p>{error}</p><a href="/literature">{en ? "Back to literature" : "Voltar à literatura"}</a></section>{:else}
  {@const ref = detail.reference}
  <p class="page-eyebrow">OPENPHARMA · {en ? "REFERENCE" : "REFERÊNCIA"} · <span class="mono">{ref.pmid ? `PMID ${ref.pmid}` : ref.doi}</span></p>
  <h1 class="page-title">{ref.title ?? (en ? "Title not reported" : "Título não informado")}</h1>
  <p class="page-description">{ref.authors.join(", ") || (en ? "Authors not reported" : "Autores não informados")} · {ref.journal ?? (en ? "Journal not reported" : "Periódico não informado")} · {ref.publicationYear ?? (en ? "Year not reported" : "Ano não informado")}</p>
  <div class="actions"><a class="toolbar-button" href="/literature">{en ? "Back to literature" : "Voltar à literatura"}</a>{#if originalUrl(ref)}<a class="toolbar-button" href={originalUrl(ref) ?? ""} target="_blank" rel="noreferrer">{en ? "Open official publication record" : "Abrir registro oficial"}</a>{/if}<button class="toolbar-button" onclick={() => exportEntry("bib")}>BibTeX</button><button class="toolbar-button" onclick={() => exportEntry("ris")}>RIS</button><button class="toolbar-button" disabled={updating || (!ref.pmid && !ref.doi)} onclick={updateMetadata}>{updating ? (en ? "Updating…" : "Atualizando…") : (en ? "Update metadata from Europe PMC" : "Atualizar metadados via Europe PMC")}</button></div>
  {#if updateMessage}<p role="status" class="update-message">{updateMessage}</p>{/if}
  <p class="muted">{detail.sourceName ? `${detail.sourceName} · ${detail.sourceRecordId} · ${detail.retrievedAt}` : (en ? "Bibliographic metadata has not been fetched. This page uses the local evidence index." : "Os metadados bibliográficos ainda não foram buscados. Esta página usa o índice local de evidências.")}</p>
  <section class="page-section"><h2 class="section-title">{en ? "Linked observations" : "Observações ligadas"} <span class="muted">({detail.observations.length})</span></h2>
    {#if detail.observations.length}<div class="data-table-wrap"><table class="data-table"><thead><tr><th>{en ? "Compound" : "Composto"}</th><th>{en ? "Target" : "Alvo"}</th><th>{en ? "Reported result" : "Resultado informado"}</th><th>{en ? "Assay / context" : "Ensaio / contexto"}</th><th>{en ? "Data source" : "Fonte de dados"}</th></tr></thead><tbody>{#each detail.observations as observation (observation.id)}<tr><td><a href={`/compound/${encodeURIComponent(observation.compoundId)}`}>{observation.compoundName ?? observation.compoundId}</a></td><td><a href={`/target/${encodeURIComponent(observation.targetId)}`}>{observation.targetName ?? observation.targetId}</a></td><td>{observation.qualifier ?? ""}{observation.originalValue ?? "—"} {observation.originalUnit ?? ""} · {observation.metric}</td><td>{observation.assayType ?? "—"} · {observation.species ?? "—"} · {observation.tissue ?? "—"}</td><td>{observation.source ?? "—"} · {observation.sourceRecordId ?? ""}</td></tr>{/each}</tbody></table></div>{:else}<p class="panel empty-state">{en ? "No local observation is linked to this reference." : "Nenhuma observação local está ligada a esta referência."}</p>{/if}
  </section>
  <p class="muted">{en ? "Abstracts are not cached. Access to the publisher's official record may be required." : "Resumos não são armazenados em cache. O registro oficial pode exigir acesso pelo editor."}</p>
{/if}
<style>.actions{display:flex;flex-wrap:wrap;gap:7px;margin:12px 0}.mono{font-family:var(--font-mono,monospace);font-size:12px}.muted{color:var(--text-muted);font-size:12px}.update-message{font-size:12px}.empty-state{padding:12px}</style>
