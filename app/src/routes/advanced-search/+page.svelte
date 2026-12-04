<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import rdkitWasmUrl from "@rdkit/rdkit/RDKit_minimal.wasm?url";
  import { preferences } from "$lib/preferences.svelte";
  import { formatCalculatedNumber, matchesPropertyFilters, searchStructures, type AdvancedAffinityMatch, type AdvancedSearchCatalog, type Rdkit, type SearchHit, type StructureMode } from "$lib/advanced-search";

  let catalog = $state<AdvancedSearchCatalog>({ structures: [], targets: [] });
  let rdkit = $state<Rdkit | null>(null);
  let query = $state("");
  let mode = $state<StructureMode>("substructure");
  let results = $state<SearchHit[]>([]);
  let affinityMatches = $state<AdvancedAffinityMatch[]>([]);
  let targetId = $state(""); let metric = $state("Ki"); let cutoff = $state("100");
  let minMw = $state(""); let maxMw = $state(""); let minLogP = $state(""); let maxLogP = $state(""); let maxHbd = $state(""); let maxHba = $state("");
  let status = $state("Loading local structure catalog…"); let error = $state(""); let elapsedMs = $state<number | null>(null);
  let searchPerformed = $state(false); let busy = $state(false);
  const visibleResults = $derived(results.filter((hit) => matchesPropertyFilters(hit.properties, {
    minMw: numberOrUndefined(minMw), maxMw: numberOrUndefined(maxMw), minLogP: numberOrUndefined(minLogP), maxLogP: numberOrUndefined(maxLogP),
    maxHbd: numberOrUndefined(maxHbd), maxHba: numberOrUndefined(maxHba),
  })).filter((hit) => !targetId || affinityMatches.some((match) => match.compoundId === hit.compoundId)));

  function numberOrUndefined(value: string): number | undefined { return value.trim() === "" ? undefined : Number(value); }
  function evidenceFor(id: string): AdvancedAffinityMatch[] { return affinityMatches.filter((match) => match.compoundId === id); }
  function startAffinitySearch() {
    if (!targetId) { affinityMatches = []; return; }
    const nM = Number(cutoff);
    if (!Number.isFinite(nM) || nM <= 0) { error = "Enter a positive cutoff in nM."; return; }
    void invoke<AdvancedAffinityMatch[]>("search_affinity_below", { targetId, metric, cutoffNanomolar: nM })
      .then((rows) => { affinityMatches = rows; error = ""; }).catch((cause: unknown) => { error = String(cause); });
  }
  function runSearch() {
    if (!rdkit) return;
    busy = true; error = ""; searchPerformed = true;
    const started = performance.now();
    try {
      results = searchStructures(rdkit, query, catalog.structures, mode);
      elapsedMs = performance.now() - started;
      status = `${results.length} structure matches among ${catalog.structures.length} sourced SMILES.`;
      if (targetId) startAffinitySearch(); else affinityMatches = [];
    } catch (cause) {
      results = []; affinityMatches = []; elapsedMs = performance.now() - started;
      error = cause instanceof Error ? cause.message : String(cause); status = "Search could not be completed.";
    } finally { busy = false; }
  }
  onMount(() => {
    let active = true;
    void Promise.all([
      invoke<AdvancedSearchCatalog>("get_advanced_search_catalog"),
      import("@rdkit/rdkit").then(({ default: init }) => init({ locateFile: () => rdkitWasmUrl }) as Promise<Rdkit>),
    ]).then(([loadedCatalog, loadedRdkit]) => {
      if (!active) return;
      catalog = loadedCatalog; rdkit = loadedRdkit; targetId = "";
      status = `${loadedCatalog.structures.length} source-attributed SMILES available; descriptors are calculated locally by RDKit.js.`;
    }).catch((cause: unknown) => { if (active) { error = String(cause); status = "Could not load advanced search."; } });
    return () => { active = false; };
  });
</script>

<svelte:head><title>Advanced search · openPharma</title><meta name="description" content="Local structure, calculated property, and evidence filters." /></svelte:head>
<header>
  <p class="page-eyebrow">Molecular exploration</p><h1 class="page-title">Advanced search</h1>
  <p class="page-description">Search source-attributed structures with RDKit.js in this application. Molecular weight, logP, H-bond donors, and acceptors are calculated locally and are not experimental observations.</p>
</header>
{#if error}<p class="error" role="alert">{error}</p>{/if}
<section class="page-section panel search-panel" aria-label="Structure search">
  <label>Query SMILES <input bind:value={query} placeholder="Paste a SMILES structure" autocomplete="off" spellcheck="false" /></label>
  <label>Structure matching <select bind:value={mode} onchange={runSearch}><option value="substructure">Substructure</option><option value="similarity">Morgan fingerprint similarity</option></select></label>
  <button class="toolbar-button primary" type="button" disabled={!rdkit || busy || !query.trim()} onclick={runSearch}>{busy ? "Searching…" : "Search local compounds"}</button>
  <p class="hint">The catalog uses database SMILES with source records. Invalid source structures are skipped for the query and are not altered.</p>
</section>
<section class="page-section">
  <h2 class="section-title">Calculated property filters</h2>
  <div class="filters panel">
    <label>MW min <input type="number" min="0" step="any" bind:value={minMw} /></label><label>MW max <input type="number" min="0" step="any" bind:value={maxMw} /></label>
    <label>logP min <input type="number" step="any" bind:value={minLogP} /></label><label>logP max <input type="number" step="any" bind:value={maxLogP} /></label>
    <label>HBD max <input type="number" min="0" step="1" bind:value={maxHbd} /></label><label>HBA max <input type="number" min="0" step="1" bind:value={maxHba} /></label>
  </div>
  <p class="hint">Values are calculated by RDKit.js from each source SMILES (MW in g/mol). These filters do not modify stored source data.</p>
</section>
<section class="page-section">
  <h2 class="section-title">Individual affinity evidence</h2>
  <div class="filters panel affinity-filters">
    <label>Target <select bind:value={targetId} onchange={startAffinitySearch}><option value="">All targets (no affinity filter)</option>{#each catalog.targets as target}<option value={target.id}>{target.name ?? target.id} · {target.id}</option>{/each}</select></label>
    <label>Metric <select bind:value={metric} onchange={startAffinitySearch}><option>Ki</option><option>Kd</option><option>IC50</option><option>EC50</option><option>AC50</option></select></label>
    <label>Strictly below (nM) <input type="number" min="0.000001" step="any" bind:value={cutoff} oninput={startAffinitySearch} /></label>
  </div>
  <p class="hint">Only individual observations that establish a value strictly below the cutoff qualify. “&lt; 10 nM” retains its qualifier; approximate, unqualified, unknown-unit, and greater-than values are excluded. Metrics stay separate.</p>
</section>
<section class="page-section">
  <h2 class="section-title">Results</h2>
  <p class="hint" role="status">{status}{#if elapsedMs !== null} Query evaluation: {formatCalculatedNumber(elapsedMs, 1)} ms on {catalog.structures.length} structures.{/if} Sorted {mode === "similarity" ? "by Morgan fingerprint Tanimoto similarity, then name" : "by compound name"}; property limits and individual target observations narrow the set.</p>
  {#if searchPerformed && visibleResults.length === 0}<p class="panel empty">No compounds match all selected filters.</p>{/if}
  <div class="data-table-wrap"><table class="data-table"><thead><tr><th>Compound</th><th>Source SMILES</th><th>MW calculated (g/mol)</th><th>logP calculated</th><th>HBD calculated</th><th>HBA calculated</th>{#if mode === "similarity"}<th>Tanimoto</th>{/if}{#if targetId}<th>Qualifying {metric} observation</th>{/if}</tr></thead>
    <tbody>{#each visibleResults as hit (`${hit.compoundId}:${hit.smiles}`)}<tr><td><a href={`/compound/${encodeURIComponent(hit.compoundId)}`}>{hit.compoundName ?? hit.compoundId}</a><small>{hit.compoundId}</small></td><td class="mono smiles">{hit.smiles}</td><td>{formatCalculatedNumber(hit.properties.molecularWeight)}</td><td>{formatCalculatedNumber(hit.properties.logP, 3)}</td><td>{hit.properties.hbd}</td><td>{hit.properties.hba}</td>{#if mode === "similarity"}<td>{formatCalculatedNumber(hit.similarity, 3)}</td>{/if}{#if targetId}<td>{#each evidenceFor(hit.compoundId) as evidence}<div><span class="qualifier">{evidence.qualifier ?? ""}</span>{evidence.originalValue ?? `${evidence.lowerBound ?? ""}–${evidence.upperBound ?? ""}`} {evidence.originalUnit ?? ""} · {evidence.metric}<small>{evidence.assayType ?? "Assay type not reported"}{evidence.species ? ` · ${evidence.species}` : ""} · {evidence.sourceKind}{evidence.sourceRecordId !== null ? ` · record ${evidence.sourceRecordId}` : " · source record ID not reported"}</small></div>{/each}</td>{/if}</tr>{/each}</tbody></table></div>
</section>

<style>
  header { margin-bottom: 22px; }
  .search-panel { display: grid; grid-template-columns: minmax(240px, 2fr) minmax(190px, 1fr) auto; align-items: end; gap: 12px; padding: 16px; }
  label { display: grid; gap: 5px; color: var(--text-muted); font-size: 12px; }
  input, select { min-width: 0; height: 36px; padding: 6px 9px; color: var(--text); background: var(--canvas); border: 1px solid var(--border); border-radius: 2px; }
  .primary { color: var(--surface); background: var(--accent); border-color: var(--accent); font-weight: 600; }
  .primary:disabled { opacity: .55; cursor: wait; }
  .filters { display: grid; grid-template-columns: repeat(6, minmax(90px, 1fr)); gap: 12px; padding: 14px; }
  .affinity-filters { grid-template-columns: 2fr 1fr 1fr; }
  .hint { margin: 8px 0 0; color: var(--text-muted); font-size: 12px; }
  .error { padding: 10px 12px; color: var(--warning); background: var(--warning-soft); border: 1px solid var(--border); }
  .empty { padding: 14px; }
  .data-table-wrap { max-height: 55vh; }
  small { display: block; color: var(--text-muted); font-size: 11px; }
  .smiles { max-width: 250px; overflow-wrap: anywhere; }
  .qualifier { color: var(--warning); font-weight: 700; }
  @media (max-width: 850px) { .search-panel { grid-template-columns: 1fr; } .filters { grid-template-columns: repeat(2, 1fr); } }
</style>
