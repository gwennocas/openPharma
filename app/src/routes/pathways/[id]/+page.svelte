<script lang="ts">
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import { preferences } from "$lib/preferences.svelte";
  import type { TargetDetails } from "$lib/types/TargetDetails";

  let target = $state<TargetDetails | null>(null);
  let loading = $state(true);
  let error = $state("");
  const locale = $derived(preferences.locale);
  const copy = $derived(locale === "en" ? {
    loading: "Loading pathway evidence…", title: "Signaling pathway evidence", missing: "No signaling pathway records were imported for this target.",
    target: "Target", branches: "Source-reported events", source: "Source", record: "Source record", evidence: "Evidence type", species: "Species", tissue: "Tissue", context: "Context", reference: "References", noContext: "Not specified by this source.",
    disclaimer: "This educational pathway is a curated join across sources. The Reactome steps describe general human Gq/PLC signaling and are not individually annotated as H1-specific. Tissue and ligand context are shown only where reported; the pathway does not predict a clinical effect.", back: "Back to target",
  } : {
    loading: "Carregando evidências da via…", title: "Evidência da via de sinalização", missing: "Nenhum registro de via de sinalização foi importado para este alvo.",
    target: "Alvo", branches: "Eventos reportados pelas fontes", source: "Fonte", record: "Registro na fonte", evidence: "Tipo de evidência", species: "Espécie", tissue: "Tecido", context: "Contexto", reference: "Referências", noContext: "Não especificado por esta fonte.",
    disclaimer: "Esta via educacional é uma composição curada entre fontes. Os passos Reactome descrevem sinalização humana genérica por Gq/PLC e não estão individualmente anotados como específicos de H1. Tecido e contexto do ligante aparecem somente quando reportados; a via não prevê efeito clínico.", back: "Voltar ao alvo",
  });

  $effect(() => {
    const id = page.params.id;
    let active = true;
    loading = true;
    error = "";
    void invoke<TargetDetails>("get_target_details", { id, offset: 0, limit: 1 })
      .then((result) => { if (active) target = result; })
      .catch((reason: unknown) => { if (active) { target = null; error = String(reason); } })
      .finally(() => { if (active) loading = false; });
    return () => { active = false; };
  });
</script>

<svelte:head><title>{copy.title} · openPharma</title></svelte:head>

{#if loading}
  <p role="status">{copy.loading}</p>
{:else if error || !target}
  <section class="panel detail-message" role="alert"><h1 class="page-title">{copy.title}</h1><p>{error}</p></section>
{:else}
  <p class="page-eyebrow">{copy.title}</p>
  <h1 class="page-title">{target.preferredName ?? target.id}</h1>
  <p class="page-description">{copy.target}: <span class="mono">{target.id}</span> · {target.organism ?? "—"}</p>
  <p><a class="toolbar-button" href={`/target/${encodeURIComponent(target.id)}`}>{copy.back}</a></p>
  <aside class="panel pathway-disclaimer">{#each target.signalingPathways as pathway (pathway.pathwayKey)}<p><strong>{pathway.pathwayName}</strong></p><p>{pathway.scopeNote}</p>{/each}<p>{copy.disclaimer}</p></aside>

  {#if target.signalingPathways.length}
    {#each target.signalingPathways as pathway (pathway.pathwayKey)}
      <section class="page-section pathway-panel">
        <h2 class="section-title">{copy.branches}</h2>
        <p>{copy.species}: {pathway.organism} · {copy.tissue}: {pathway.tissue ?? copy.noContext} · {pathway.ligandName ?? (locale === "en" ? "Ligand not specified" : "Ligante não especificado")}</p>
        <ol class="event-flow">
          {#each pathway.edges as edge (`${edge.sourceRecordId}:${edge.ordinal}:${edge.branch}`)}
            <li class="panel event-step">
              <span class="branch-label">{edge.branch}</span>
              <div class="event-transition"><strong>{edge.fromEntity}</strong><span aria-hidden="true">→</span><strong>{edge.toEntity}</strong></div>
              <p>{edge.relation}</p>
              <dl><dt>{copy.evidence}</dt><dd>{edge.evidenceType}</dd><dt>{copy.source}</dt><dd><a href={edge.sourceUrl} target="_blank" rel="noreferrer">{edge.source}</a></dd><dt>{copy.record}</dt><dd class="mono">{edge.sourceRecordId}</dd><dt>{copy.context}</dt><dd>{edge.contextNote ?? copy.noContext} {edge.tissue ? `· ${copy.tissue}: ${edge.tissue}` : ""}</dd><dt>{copy.reference}</dt><dd>{#each edge.references as reference, index (reference)}{#if index > 0} · {/if}<a href={`https://pubmed.ncbi.nlm.nih.gov/${encodeURIComponent(reference.replace("PMID:", ""))}/`} target="_blank" rel="noreferrer">{reference}</a>{/each}</dd></dl>
            </li>
          {/each}
        </ol>
      </section>
    {/each}
  {:else}<p class="missing-note">{copy.missing}</p>{/if}
{/if}

<style>
  .pathway-disclaimer{padding:12px;border-left:3px solid var(--warning);font-size:12px}.pathway-disclaimer p{margin:4px 0}.pathway-panel>p{font-size:12px;color:var(--text-muted)}.event-flow{display:grid;gap:8px;margin:10px 0;padding:0;list-style:none}.event-step{padding:12px;min-width:0}.branch-label{display:block;margin-bottom:8px;color:var(--text-muted);font-size:11px;text-transform:uppercase;letter-spacing:.06em}.event-transition{display:flex;align-items:center;flex-wrap:wrap;gap:8px}.event-transition span{color:var(--accent)}.event-step>p{margin:6px 0;font-size:12px}.event-step dl{display:grid;grid-template-columns:minmax(95px,max-content) minmax(0,1fr);gap:4px 10px;margin:10px 0 0;font-size:11px}.event-step dt{color:var(--text-muted)}.event-step dd{margin:0;overflow-wrap:anywhere}.mono{font-family:var(--font-mono,monospace)}
</style>
