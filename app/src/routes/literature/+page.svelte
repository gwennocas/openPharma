<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { preferences } from "$lib/preferences.svelte";
  import type { LiteratureReferenceSummary } from "$lib/types/LiteratureReferenceSummary";
  let query = $state(""); let year = $state(""); let type = $state("");
  let rows = $state<LiteratureReferenceSummary[]>([]); let loading = $state(false); let error = $state("");
  const en = $derived(preferences.locale === "en");
  async function search() { loading = true; error = ""; try { rows = await invoke("search_literature", { query, year: year ? Number(year) : null, publicationType: type || null }); } catch (e) { error = String(e); } finally { loading = false; } }
  $effect(() => { void search(); });
</script>

<svelte:head><title>{en ? "Literature" : "Literatura"} · openPharma</title></svelte:head>
<p class="page-eyebrow">OPENPHARMA · {en ? "LOCAL REFERENCE INDEX" : "ÍNDICE LOCAL DE REFERÊNCIAS"}</p>
<h1 class="page-title">{en ? "Literature" : "Literatura"}</h1>
<p class="page-description">{en ? "Search references already linked to local evidence. Search terms include PMID, DOI, drug, target and source-reported activity text." : "Busque referências já ligadas às evidências locais. Os termos incluem PMID, DOI, fármaco, alvo e texto de atividade informado pela fonte."}</p>
<form class="panel filters" onsubmit={(event) => { event.preventDefault(); void search(); }}>
  <label>{en ? "Search" : "Busca"}<input bind:value={query} type="search" placeholder="PMID, DOI, drug, target…" /></label>
  <label>{en ? "Year" : "Ano"}<input bind:value={year} type="number" min="1000" max="2100" placeholder={en ? "Any" : "Qualquer"} /></label>
  <label>{en ? "Publication type" : "Tipo de publicação"}<input bind:value={type} placeholder={en ? "Only when classified" : "Quando classificado"} /></label>
  <button class="toolbar-button" type="submit">{en ? "Search local index" : "Buscar no índice local"}</button>
</form>
{#if loading}<p role="status">{en ? "Searching local references…" : "Buscando referências locais…"}</p>{:else if error}<p role="alert" class="panel detail-message">{error}</p>{:else if rows.length === 0}<p class="panel empty-state">{en ? "No linked references match this search." : "Nenhuma referência ligada corresponde à busca."}</p>{:else}
  <div class="data-table-wrap"><table class="data-table"><thead><tr><th>{en ? "Reference" : "Referência"}</th><th>{en ? "Authors" : "Autores"}</th><th>{en ? "Journal / year" : "Periódico / ano"}</th><th>{en ? "Evidence links" : "Evidências"}</th></tr></thead><tbody>
  {#each rows as row (row.id)}<tr><td><a href={`/literature/${row.id}`}>{row.title ?? (row.doi ? `DOI ${row.doi}` : `PMID ${row.pmid}`)}</a><div class="mono muted">{row.doi ?? ""}{row.pmid ? ` · PMID ${row.pmid}` : ""}</div></td><td>{row.authors.join(", ") || "—"}</td><td>{row.journal ?? "—"} · {row.publicationYear ?? "—"}</td><td>{row.linkedObservationCount}</td></tr>{/each}
  </tbody></table></div>
{/if}
<style>.filters{display:flex;gap:10px;align-items:end;padding:12px;margin:16px 0;flex-wrap:wrap}.filters label{display:grid;gap:4px;color:var(--text-muted);font-size:12px}.filters input{min-width:150px;min-height:32px;padding:5px 8px;border:1px solid var(--border);border-radius:3px;color:var(--text);background:var(--canvas)}.filters label:first-child{flex:1}.mono{font-family:var(--font-mono,monospace);font-size:11px;overflow-wrap:anywhere}.empty-state{padding:12px}</style>
