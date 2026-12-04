<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { preferences } from "$lib/preferences.svelte";
  import type { TargetSignalingCatalogEntry } from "$lib/types/TargetSignalingCatalogEntry";

  let entries = $state<TargetSignalingCatalogEntry[]>([]);
  let loading = $state(true);
  let error = $state("");
  const locale = $derived(preferences.locale);
  const copy = $derived(locale === "en" ? {
    title: "Signaling pathways", description: "Browse imported, source-linked pathway evidence by molecular target.", loading: "Loading signaling pathways…", empty: "No signaling pathways have been imported in this database.", target: "Target", ligand: "Ligand", organism: "Organism", tissue: "Tissue", events: "sourced events", open: "Open pathway evidence", source: "Sources", noTissue: "Not reported",
  } : {
    title: "Vias de sinalização", description: "Explore evidências de vias importadas e vinculadas às fontes por alvo molecular.", loading: "Carregando vias de sinalização…", empty: "Nenhuma via de sinalização foi importada neste banco.", target: "Alvo", ligand: "Ligante", organism: "Organismo", tissue: "Tecido", events: "eventos com fonte", open: "Abrir evidências da via", source: "Fontes", noTissue: "Não reportado",
  });

  $effect(() => {
    let active = true;
    loading = true;
    error = "";
    void invoke<TargetSignalingCatalogEntry[]>("get_signaling_catalog")
      .then((result) => { if (active) entries = result; })
      .catch((reason: unknown) => { if (active) { entries = []; error = String(reason); } })
      .finally(() => { if (active) loading = false; });
    return () => { active = false; };
  });
</script>

<svelte:head><title>{copy.title} · openPharma</title></svelte:head>

<p class="page-eyebrow">OPENPHARMA · {locale === "en" ? "SOURCE-LINKED BIOLOGY" : "BIOLOGIA COM FONTE"}</p>
<h1 class="page-title">{copy.title}</h1>
<p class="page-description">{copy.description}</p>

{#if loading}
  <p role="status">{copy.loading}</p>
{:else if error}
  <p class="panel detail-message" role="alert">{error}</p>
{:else if entries.length === 0}
  <p class="panel empty-state">{copy.empty}</p>
{:else}
  <div class="catalog-list">
    {#each entries as entry (`${entry.targetId}:${entry.pathways.map((pathway) => pathway.pathwayKey).join(",")}`)}
      {#each entry.pathways as pathway (pathway.pathwayKey)}
        <article class="panel pathway-card">
          <h2>{pathway.pathwayName}</h2>
          <p class="target-line">{copy.target}: <a href={`/target/${encodeURIComponent(entry.targetId)}`}>{entry.targetName ?? entry.targetId}</a> <span class="mono">{entry.targetId}</span></p>
          <dl><dt>{copy.ligand}</dt><dd>{pathway.ligandName ?? copy.noTissue}</dd><dt>{copy.organism}</dt><dd>{pathway.organism}</dd><dt>{copy.tissue}</dt><dd>{pathway.tissue ?? copy.noTissue}</dd><dt>{copy.events}</dt><dd>{pathway.edges.length}</dd><dt>{copy.source}</dt><dd>{[...new Set(pathway.edges.map((edge) => edge.source))].join(" · ")}</dd></dl>
          <p><a class="toolbar-button" href={`/pathways/${encodeURIComponent(entry.targetId)}`}>{copy.open}</a></p>
        </article>
      {/each}
    {/each}
  </div>
{/if}

<style>
  .catalog-list{display:grid;gap:10px;margin-top:18px}.pathway-card{padding:14px}.pathway-card h2{margin:0 0 8px;font-size:16px}.pathway-card p{font-size:12px}.target-line{display:flex;gap:8px;align-items:baseline;flex-wrap:wrap}.mono{font-family:var(--font-mono,monospace);color:var(--text-muted);font-size:11px}.pathway-card dl{display:grid;grid-template-columns:max-content minmax(0,1fr);gap:5px 12px;margin:10px 0;font-size:12px}.pathway-card dt{color:var(--text-muted)}.pathway-card dd{margin:0;overflow-wrap:anywhere}.empty-state{padding:12px}
</style>
