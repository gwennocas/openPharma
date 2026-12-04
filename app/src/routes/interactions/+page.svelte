<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { InteractionPairCheck } from "$lib/types/InteractionPairCheck";
  import { preferences } from "$lib/preferences.svelte";

  let drugA = $state("");
  let drugB = $state("");
  let result = $state<InteractionPairCheck | null>(null);
  let error = $state("");
  let loading = $state(false);
  const copy = $derived(preferences.locale === "en" ? {
    eyebrow: "SOURCE-BACKED EVIDENCE", title: "Check interaction evidence", description: "Enter two drug names to look for an exact coadministration record in the imported sources.",
    drugA: "First drug", drugB: "Second drug", check: "Check imported evidence", checking: "Checking…", observed: "Source-reported finding",
    noRecord: "No interaction record for this pair was found in the sources imported here. This does not mean no interaction exists.",
    notice: "Educational information only. This tool does not replace an individualized clinical assessment and does not recommend dose changes.",
    direction: "The source describes this direction:", kind: "Interaction type", mechanism: "Mechanism", evidence: "Evidence type", classification: "Source classification", severity: "Source severity", effect: "Observed effect", context: "Study context", source: "Open source label", noContext: "No study context reported",
  } : {
    eyebrow: "EVIDÊNCIA COM FONTE", title: "Verificar evidência de interação", description: "Digite dois nomes de fármacos para buscar um registro de coadministração explícito nas fontes importadas.",
    drugA: "Primeiro fármaco", drugB: "Segundo fármaco", check: "Consultar evidências importadas", checking: "Consultando…", observed: "Achado reportado pela fonte",
    noRecord: "Não foi encontrado um registro de interação deste par nas fontes importadas aqui. Isso não significa que a interação não exista.",
    notice: "Informação educacional; esta ferramenta não substitui uma avaliação clínica individualizada e não recomenda alteração de dose.",
    direction: "A fonte descreve esta direção:", kind: "Tipo de interação", mechanism: "Mecanismo", evidence: "Tipo de evidência", classification: "Classificação da fonte", severity: "Gravidade na fonte", effect: "Efeito observado", context: "Contexto do estudo", source: "Abrir rótulo da fonte", noContext: "Sem contexto de estudo reportado",
  });

  function summarizeObject(jsonText: string): string {
    try {
      const value = JSON.parse(jsonText) as Record<string, unknown>;
      return Object.entries(value).map(([key, item]) => {
        if (item && typeof item === "object" && !Array.isArray(item)) {
          const detail = item as Record<string, unknown>;
          return `${key.replaceAll("_", " ")}: ${[detail.direction, detail.value, detail.unit].filter(Boolean).join(" ")}`;
        }
        return `${key.replaceAll("_", " ")}: ${String(item)}`;
      }).join(" · ") || copy.noContext;
    } catch { return jsonText || copy.noContext; }
  }

  async function checkPair(event: SubmitEvent) {
    event.preventDefault();
    error = "";
    result = null;
    loading = true;
    try { result = await invoke<InteractionPairCheck>("check_interaction_pair", { drugA, drugB }); }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { loading = false; }
  }
</script>

<p class="page-eyebrow">{copy.eyebrow}</p>
<h1 class="page-title">{copy.title}</h1>
<p class="page-description">{copy.description}</p>
<form class="page-section interaction-form" onsubmit={checkPair}>
  <label><span>{copy.drugA}</span><input bind:value={drugA} maxlength="120" required autocomplete="off" /></label>
  <label><span>{copy.drugB}</span><input bind:value={drugB} maxlength="120" required autocomplete="off" /></label>
  <button class="toolbar-button" type="submit" disabled={loading}>{loading ? copy.checking : copy.check}</button>
</form>
<p class="interaction-notice">{copy.notice}</p>
{#if error}<p class="panel interaction-error" role="alert">{error}</p>{/if}
{#if result}
  {#if result.noMatchInImportedSources}
    <p class="panel missing-value interaction-no-result">{copy.noRecord}</p>
  {:else}
    <section class="page-section interaction-results" aria-live="polite">
      <h2 class="section-title">{copy.observed}</h2>
      {#each result.interactions as finding (`${finding.sourceRecordId}:${finding.interactingAgentName}:${finding.interactionType}`)}
        <article class="panel interaction-result">
          <p>{copy.direction} <strong>{finding.subjectCompoundName} → {finding.interactingAgentName}</strong></p>
          <dl class="interaction-facts">
            <dt>{copy.kind}</dt><dd>{finding.interactionType}</dd>
            <dt>{copy.mechanism}</dt><dd>{finding.mechanism}{finding.sourceClassification ? ` · ${copy.classification}: ${finding.sourceClassification}` : ""}</dd>
            <dt>{copy.evidence}</dt><dd>{finding.evidenceType}</dd>
            {#if finding.sourceSeverity}<dt>{copy.severity}</dt><dd>{finding.sourceSeverity}</dd>{/if}
            <dt>{copy.effect}</dt><dd>{summarizeObject(finding.observedEffectsJson)}</dd>
            <dt>{copy.context}</dt><dd>{summarizeObject(finding.contextJson)}</dd>
          </dl>
          <a href={finding.sourceUrl} target="_blank" rel="noreferrer">{copy.source}</a>
          <p class="mono muted">{finding.source} · Set ID {finding.sourceRecordId} · Snapshot {finding.sourceSnapshotVersion} · label {finding.labelVersion ?? "—"} · effective {finding.effectiveDate}</p>
        </article>
      {/each}
    </section>
  {/if}
{/if}

<style>
  .interaction-form { display:grid; grid-template-columns:repeat(2,minmax(180px,1fr)) auto; align-items:end; gap:12px; padding:14px; }
  .interaction-form label { display:grid; gap:5px; color:var(--text-muted); font-size:12px; }
  .interaction-form input { min-width:0; padding:8px 10px; border:1px solid var(--border); background:var(--surface); color:var(--text); font:inherit; }
  .interaction-notice { margin:12px 0; padding:10px 12px; border-left:3px solid var(--warning); color:var(--text-muted); }
  .interaction-error, .interaction-no-result, .interaction-result { padding:14px; }
  .interaction-result { margin-bottom:10px; }
  .interaction-result > p:first-child { margin-top:0; }
  .interaction-facts { display:grid; grid-template-columns:minmax(120px,max-content) minmax(0,1fr); gap:5px 12px; margin:0 0 12px; }
  .interaction-facts dt { color:var(--text-muted); }
  .interaction-facts dd { margin:0; overflow-wrap:anywhere; }
  .muted { color:var(--text-muted); }
  @media (max-width:720px) { .interaction-form { grid-template-columns:1fr; } }
</style>
