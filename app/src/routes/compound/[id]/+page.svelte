<script lang="ts">
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import rdkitWasmUrl from "@rdkit/rdkit/RDKit_minimal.wasm?url";
  import AffinityExplorer from "$lib/components/AffinityExplorer.svelte";
  import DataSourceBadge, { type SourceKind } from "$lib/components/DataSourceBadge.svelte";
  import SourceLink from "$lib/components/SourceLink.svelte";
  import ValueCell from "$lib/components/ValueCell.svelte";
  import { preferences } from "$lib/preferences.svelte";
  import type { CompoundDetails } from "$lib/types/CompoundDetails";
  import type { ObservationDetail } from "$lib/types/ObservationDetail";
  import type { PharmacokineticDetail } from "$lib/types/PharmacokineticDetail";

  const pageSize = 25;
  let offset = $state(0);
  let details = $state<CompoundDetails | null>(null);
  let affinityObservations = $state<ObservationDetail[]>([]);
  let affinityLoading = $state(true);
  let affinityError = $state("");
  let loading = $state(true);
  let error = $state("");
  let structureState = $state("");
  let canvas = $state<HTMLCanvasElement>();
  const smiles = $derived(details?.identifiers.find((identifier) => identifier.namespace.toLowerCase() === "smiles")?.identifier ?? null);
  const locale = $derived(preferences.locale);
  const copy = $derived(locale === "en" ? {
    loading: "Loading compound data…", notFound: "Compound record not found", identifiers: "Identifiers",
    synonyms: "Names and synonyms", relationships: "Related compound records", observations: "Experimental observations",
    target: "Target", metric: "Metric", value: "Reported value", assay: "Assay", species: "Species", sourceKind: "Data origin",
    source: "Source", reference: "Reference", qualifier: "Qualifier", noData: "No observations in this snapshot.",
    previous: "Previous", next: "Next", page: "Page", of: "of", noStructure: "No SMILES in the source record",
    drawing: "Drawing 2D structure…", stereoNote: "Stereochemistry is shown only when the source SMILES specifies it; unspecified stereochemistry remains unspecified.", noPharmacokinetics: "No source-backed pharmacokinetic values in this snapshot.",
    pharmacokinetics: "Pharmacokinetics", interactions: "Drug interactions", noInteractions: "No interaction data in this version.",
    returned: "Returned value", sourceRecord: "Source record", possibleDuplicate: "Possible same measurement",
    pkContext: "Study context", pkMissing: "Not reported in these imported label records", pkMissingAbsolute: "Absolute Cmax and AUC values are not reported here. Relative changes are kept separately.", pkNoContext: "No additional context reported", pkReference: "Label and source record",
    interactionAgent: "Coadministered agent", interactionKind: "Interaction type", mechanism: "Mechanism", evidenceType: "Evidence type", sourceClassification: "Source classification", sourceSeverity: "Source severity", observedEffect: "Observed effect", context: "Study context", noImportedInteraction: "No interaction findings are imported for this record. This does not mean no interaction exists.", clinicalNotice: "Educational information only; this tool does not replace an individualized clinical assessment or recommend dose changes.", checkPair: "Check a drug pair",
  } : {
    loading: "Carregando dados do composto…", notFound: "Registro do composto não encontrado", identifiers: "Identificadores",
    synonyms: "Nomes e sinônimos", relationships: "Registros de compostos relacionados", observations: "Observações experimentais",
    target: "Alvo", metric: "Métrica", value: "Valor reportado", assay: "Ensaio", species: "Espécie", sourceKind: "Origem do dado",
    source: "Fonte", reference: "Referência", qualifier: "Qualificador", noData: "Sem observações neste snapshot.",
    previous: "Anterior", next: "Próxima", page: "Página", of: "de", noStructure: "Sem SMILES no registro da fonte",
    drawing: "Desenhando estrutura 2D…", stereoNote: "A estereoquímica aparece apenas quando especificada no SMILES da fonte; o que não foi especificado continua sem atribuição.", noPharmacokinetics: "Sem valores farmacocinéticos com fonte neste snapshot.",
    pharmacokinetics: "Farmacocinética", interactions: "Interações medicamentosas", noInteractions: "Sem dados de interações nesta versão.",
    returned: "Valor de origem", sourceRecord: "Registro na fonte", possibleDuplicate: "Possível mesma medida",
    pkContext: "Contexto do estudo", pkMissing: "Não reportado nos rótulos importados", pkMissingAbsolute: "Valores absolutos de Cmax e AUC não aparecem aqui. Alterações relativas permanecem separadas.", pkNoContext: "Sem contexto adicional reportado", pkReference: "Rótulo e registro da fonte",
    interactionAgent: "Agente coadministrado", interactionKind: "Tipo de interação", mechanism: "Mecanismo", evidenceType: "Tipo de evidência", sourceClassification: "Classificação da fonte", sourceSeverity: "Gravidade na fonte", observedEffect: "Efeito observado", context: "Contexto do estudo", noImportedInteraction: "Nenhum achado de interação foi importado para este registro. Isso não significa que a interação não exista.", clinicalNotice: "Informação educacional; esta ferramenta não substitui uma avaliação clínica individualizada nem recomenda alteração de dose.", checkPair: "Verificar um par de fármacos",
  });

  const pkParameterLabels: Record<string, { en: string; pt: string }> = {
    half_life: { en: "Half-life", pt: "Meia-vida" }, steady_state_time: { en: "Time to steady state", pt: "Tempo até estado de equilíbrio" },
    accumulation: { en: "Accumulation", pt: "Acúmulo" }, tmax: { en: "Tmax", pt: "Tmax" },
    bioavailability_relative: { en: "Bioavailability", pt: "Biodisponibilidade" }, volume_distribution: { en: "Apparent volume of distribution", pt: "Volume aparente de distribuição" },
    protein_binding: { en: "Plasma protein binding", pt: "Ligação a proteínas plasmáticas" }, clearance: { en: "Clearance", pt: "Clearance" },
    renal_clearance_fraction: { en: "Renal clearance fraction", pt: "Fração de clearance renal" }, food_effect: { en: "Food effect", pt: "Efeito de alimento" }, food_effect_cmax: { en: "Food effect on Cmax", pt: "Efeito de alimento sobre Cmax" },
    food_effect_auc: { en: "Food effect on AUC", pt: "Efeito de alimento sobre AUC" }, cmax_relative: { en: "Relative Cmax comparison", pt: "Comparação relativa de Cmax" },
    auc_relative: { en: "Relative AUC comparison", pt: "Comparação relativa de AUC" }, dose_proportionality: { en: "Dose proportionality", pt: "Proporcionalidade com a dose" },
    metabolic_enzyme: { en: "Enzyme involved", pt: "Enzima envolvida" }, metabolic_pathway: { en: "Metabolic pathway", pt: "Via metabólica" }, metabolite: { en: "Metabolite", pt: "Metabólito" },
    dose_recovery_urine: { en: "Urinary dose recovery", pt: "Recuperação urinária da dose" }, dose_recovery_feces: { en: "Fecal dose recovery", pt: "Recuperação fecal da dose" },
    unchanged_excretion: { en: "Unchanged drug excreted", pt: "Fármaco inalterado excretado" },
  };
  const pkExpectedParameters = ["bioavailability_relative", "half_life", "volume_distribution", "clearance", "protein_binding", "tmax", "metabolic_enzyme", "metabolic_pathway", "metabolite", "dose_recovery_urine", "dose_recovery_feces", "unchanged_excretion"];

  const sourceKinds: Record<string, SourceKind> = {
    experimental: "experimental", clinical: "clinical", in_vitro: "inVitro", in_vivo: "inVivo",
    computational: "computational", predicted: "predicted", regulatory: "regulatory", hypothesis: "hypothesis",
    application_calculated: "applicationCalculated",
  };
  function sourceUrl(doi: string | null, pmid: string | null): string | null {
    if (doi) return `https://doi.org/${encodeURIComponent(doi)}`;
    if (pmid) return `https://pubmed.ncbi.nlm.nih.gov/${encodeURIComponent(pmid)}/`;
    return null;
  }
  function formatReason(relationType: string) { return relationType.replaceAll("_", " "); }
  function formatDate(date: string): string {
    return /^\d{8}$/.test(date) ? `${date.slice(0, 4)}-${date.slice(4, 6)}-${date.slice(6, 8)}` : date;
  }
  function pkContext(contextJson: string): string {
    try {
      const context = JSON.parse(contextJson) as Record<string, unknown>;
      return Object.entries(context).map(([key, value]) => `${key.replaceAll("_", " ")}: ${String(value)}`).join(" · ") || copy.pkNoContext;
    } catch { return contextJson; }
  }
  function formatInteractionObject(jsonText: string): string {
    try {
      const value = JSON.parse(jsonText) as Record<string, unknown>;
      return Object.entries(value).map(([key, item]) => {
        const label = key.replaceAll("_", " ");
        if (item && typeof item === "object" && !Array.isArray(item)) {
          const fields = item as Record<string, unknown>;
          return `${label}: ${[fields.direction, fields.value, fields.unit].filter(Boolean).join(" ")}`;
        }
        return `${label}: ${String(item)}`;
      }).join(" · ");
    } catch { return jsonText; }
  }
  function pkParameterLabel(parameter: string): string {
    return pkParameterLabels[parameter]?.[locale === "en" ? "en" : "pt"] ?? parameter.replaceAll("_", " ");
  }

  $effect(() => {
    const id = page.params.id;
    const currentOffset = offset;
    let active = true;
    loading = true;
    error = "";
    void invoke<CompoundDetails>("get_compound_details", { id, offset: currentOffset, limit: pageSize })
      .then((result) => { if (active) details = result; })
      .catch((reason: unknown) => { if (active) { details = null; error = String(reason); } })
      .finally(() => { if (active) loading = false; });
    return () => { active = false; };
  });

  $effect(() => {
    const id = page.params.id;
    let active = true;
    affinityLoading = true;
    affinityError = "";
    void invoke<ObservationDetail[]>("get_compound_observations", { id })
      .then((result) => {
        if (!active) return;
        affinityObservations = result;
        const focusId = page.url.searchParams.get("observationId");
        if (focusId) {
          const focusIndex = result.findIndex((item) => String(item.id) === focusId);
          if (focusIndex >= 0) offset = Math.floor(focusIndex / pageSize) * pageSize;
        }
      })
      .catch((reason: unknown) => { if (active) { affinityObservations = []; affinityError = String(reason); } })
      .finally(() => { if (active) affinityLoading = false; });
    return () => { active = false; };
  });

  $effect(() => {
    const smilesText = smiles;
    if (!smilesText || !canvas) return;
    let active = true;
    let molecule: { delete: () => void; is_valid: () => boolean; draw_to_canvas: (canvas: HTMLCanvasElement, width: number, height: number) => void } | null = null;
    structureState = copy.drawing;
    void (async () => {
      const initRdkit = (await import("@rdkit/rdkit")).default;
      const rdkit = await initRdkit({ locateFile: () => rdkitWasmUrl });
      molecule = rdkit.get_mol(smilesText);
      if (!molecule || !molecule.is_valid()) throw new Error("The source SMILES could not be parsed.");
      if (active) {
        molecule.draw_to_canvas(canvas, canvas.width, canvas.height);
        structureState = "RDKit.js · 2D from source SMILES";
      }
    })().catch((reason: unknown) => { if (active) structureState = String(reason); });
    return () => { active = false; molecule?.delete(); };
  });
</script>

<svelte:head><title>{details?.preferredName ?? page.params.id} · openPharma</title></svelte:head>

{#if loading && !details}
  <p role="status">{copy.loading}</p>
{:else if error || !details}
  <section class="panel detail-message" role="alert"><h1 class="page-title">{copy.notFound}</h1><p>{error}</p><a href="/">{locale === "en" ? "Return to search" : "Voltar à busca"}</a></section>
{:else}
  <p class="page-eyebrow">{locale === "en" ? "Compound record" : "Registro de composto"} · <span class="mono">{details.id}</span></p>
  <h1 class="page-title">{details.preferredName ?? details.id}</h1>
  <p><a class="toolbar-button" href={`/graph/compound/${encodeURIComponent(details.id)}`}>{locale === "en" ? "Open evidence graph" : "Abrir grafo de evidências"}</a></p>
  <div class="detail-grid">
    <section class="panel detail-section">
      <h2>{copy.identifiers}</h2>
      {#if details.identifiers.length}
        <dl class="identifier-list">{#each details.identifiers as identifier (`${identifier.namespace}:${identifier.identifier}`)}<dt>{identifier.namespace}</dt><dd class="mono">{identifier.identifier}</dd>{/each}</dl>
      {:else}<p class="muted">{locale === "en" ? "Not reported" : "Não reportado"}</p>{/if}
    </section>
    <section class="panel detail-section">
      <h2>{copy.synonyms}</h2>
      {#if details.synonyms.length}<ul class="compact-list">{#each details.synonyms as synonym (`${synonym.source}:${synonym.value}`)}<li>{synonym.value}<span class="muted">{synonym.source ?? ""}</span></li>{/each}</ul>
      {:else}<p class="muted">{locale === "en" ? "Not reported" : "Não reportado"}</p>{/if}
    </section>
    <section class="panel detail-section structure-panel">
      <h2>{locale === "en" ? "2D structure" : "Estrutura 2D"}</h2>
      {#if smiles}<canvas bind:this={canvas} width="480" height="270" aria-label={locale === "en" ? "2D structure generated from source SMILES" : "Estrutura 2D gerada a partir do SMILES da fonte"}></canvas><p class="muted">{structureState}</p><p class="muted">{copy.stereoNote}</p>
      {:else}<p class="missing-value">{copy.noStructure}</p>{/if}
      {#if smiles}<p class="mono structure-smiles">{smiles}</p>{/if}
    </section>
  </div>

  {#if details.relationships.length}
    <section class="page-section"><h2 class="section-title">{copy.relationships}</h2>
      <ul class="relationship-list">{#each details.relationships as relationship (`${relationship.relationshipType}:${relationship.relatedCompoundId}`)}
        <li><a href={`/compound/${encodeURIComponent(relationship.relatedCompoundId)}`}>{relationship.relatedCompoundName ?? relationship.relatedCompoundId}</a><span class="relationship-type">{formatReason(relationship.relationshipType)}{relationship.isSubject ? " →" : " ←"}</span><span class="mono muted">{relationship.source ?? ""} {relationship.sourceRecordId ?? ""}</span>
          {#if sourceUrl(relationship.doi, relationship.pmid)}<SourceLink href={sourceUrl(relationship.doi, relationship.pmid) ?? ""} label={relationship.doi ?? `PMID ${relationship.pmid}`} source={relationship.source ?? "Reference"} />{/if}
        </li>
      {/each}</ul>
    </section>
  {/if}

  {#if affinityLoading}
    <section class="page-section"><p class="muted" role="status">{locale === "en" ? "Loading affinity observations…" : "Carregando observações de afinidade…"}</p></section>
  {:else if affinityError}
    <section class="page-section"><p class="missing-value" role="alert">{affinityError}</p></section>
  {:else}
    <AffinityExplorer observations={affinityObservations} direction="target" />
  {/if}

  <section id="observations" class="page-section">
    <div class="section-heading-row"><h2 class="section-title">{copy.observations} <span class="muted">({details.observations.total})</span></h2>{#if loading}<span class="muted" role="status">{copy.loading}</span>{/if}</div>
    {#if details.observations.items.length}
      <div class="data-table-wrap"><table class="data-table observations-table">
        <thead><tr><th scope="col">{copy.target}</th><th scope="col">{copy.value}</th><th scope="col">{copy.metric}</th><th scope="col">{copy.assay}</th><th scope="col">{copy.species}</th><th scope="col">{copy.sourceKind}</th><th scope="col">{copy.source}</th><th scope="col">{copy.reference}</th></tr></thead>
        <tbody>{#each details.observations.items as observation (observation.id)}
          <tr>
            <td><a href={`/target/${encodeURIComponent(observation.targetId)}`}>{observation.targetName ?? observation.targetId}</a><div class="mono muted">{observation.targetId}</div></td>
            <td><ValueCell value={observation.originalValue} unit={observation.originalUnit} qualifier={observation.qualifier} lowerBound={observation.originalLowerBound} upperBound={observation.originalUpperBound} missingLabel={locale === "en" ? "Not reported" : "Não reportado"} />{#if observation.normalizedValue !== null}<div class="muted">{copy.returned}: {observation.normalizedValue} {observation.normalizedUnit}</div>{/if}</td>
            <td>{observation.metric}</td><td>{observation.assayType ?? "—"}</td><td>{observation.species ?? "—"}</td>
            <td>{#if sourceKinds[observation.sourceKind]}<DataSourceBadge kind={sourceKinds[observation.sourceKind]} />{:else}{observation.sourceKind}{/if}</td>
            <td>{observation.source ?? "—"}<div class="mono muted">{observation.sourceRecordId ?? ""}</div></td>
            <td>{#if sourceUrl(observation.doi, observation.pmid)}<SourceLink href={sourceUrl(observation.doi, observation.pmid) ?? ""} label={observation.doi ?? `PMID ${observation.pmid}`} source={observation.source ?? "Reference"} />{:else}—{/if}{#if observation.referenceId}<div><a href={`/literature/${observation.referenceId}`}>{locale === "en" ? "Local reference" : "Referência local"}</a></div>{/if}{#if observation.relations.length}<div class="duplicate-mark" title={copy.possibleDuplicate}>{copy.possibleDuplicate}</div>{/if}</td>
          </tr>
        {/each}</tbody>
      </table></div>
      <div class="pagination"><span>{copy.page} {Math.floor(details.observations.offset / pageSize) + 1} {copy.of} {Math.max(1, Math.ceil(details.observations.total / pageSize))}</span><div><button class="toolbar-button" disabled={offset === 0} onclick={() => offset = Math.max(0, offset - pageSize)}>{copy.previous}</button><button class="toolbar-button" disabled={offset + pageSize >= details.observations.total} onclick={() => offset += pageSize}>{copy.next}</button></div></div>
    {:else}<p class="missing-value">{copy.noData}</p>{/if}
  </section>

  <section class="page-section">
    <h2 class="section-title">{copy.pharmacokinetics}</h2>
    {#if details.pharmacokinetics.length}
      <div class="data-table-wrap"><table class="data-table pk-table">
        <thead><tr><th scope="col">{locale === "en" ? "Parameter" : "Parâmetro"}</th><th scope="col">{locale === "en" ? "Analyte" : "Analito"}</th><th scope="col">{locale === "en" ? "Evidence" : "Evidência"}</th></tr></thead>
        <tbody>{#each details.pharmacokinetics as observation (`${observation.sourceRecordId}:${observation.parameter}:${observation.analyteName}:${observation.originalValue}`)}
          <tr><td>{pkParameterLabel(observation.parameter)}</td><td>{observation.analyteName}</td><td class="pk-context"><span class="mono">{observation.qualifier ?? ""}{observation.originalValue}{observation.originalUnit ? ` ${observation.originalUnit}` : ""}</span><div>{pkContext(observation.contextJson)}</div>
            <a href={observation.sourceUrl} target="_blank" rel="noreferrer">{copy.pkReference}</a><div class="mono muted">{observation.source} · Set ID {observation.sourceRecordId} · Snapshot {observation.sourceSnapshotVersion}{observation.labelVersion ? ` · label ${observation.labelVersion}` : ""} · effective {formatDate(observation.effectiveDate)}</div></td></tr>
        {/each}</tbody>
      </table></div>
      <p class="muted pk-note">{copy.pkMissingAbsolute}</p>
      {@const reportedParameters = new Set(details.pharmacokinetics.map((item) => item.parameter))}
      {@const missingPkParameters = pkExpectedParameters.filter((parameter) => !reportedParameters.has(parameter))}
      {#if missingPkParameters.length}<p class="missing-value">{locale === "en" ? "Parameters with no value in these label records:" : "Parâmetros sem valor nestes rótulos:"} {missingPkParameters.map(pkParameterLabel).join(", ")} — {copy.pkMissing}.</p>{/if}
    {:else}<p class="missing-value">{copy.noPharmacokinetics}</p>{/if}
  </section>
  <section class="page-section">
    <div class="section-heading-row"><h2 class="section-title">{copy.interactions}</h2><a class="toolbar-button" href="/interactions">{copy.checkPair}</a></div>
    {#if details.drugInteractions.length}
      <div class="relationship-list interaction-list">
        {#each details.drugInteractions as finding (`${finding.sourceRecordId}:${finding.interactingAgentName}:${finding.interactionType}`)}
          <article class="panel interaction-item">
            <h3>{finding.subjectCompoundName} · {copy.interactionAgent}: {finding.interactingAgentName}</h3>
            <dl class="interaction-facts">
              <dt>{copy.interactionKind}</dt><dd>{finding.interactionType}</dd>
              <dt>{copy.mechanism}</dt><dd>{finding.mechanism}{finding.sourceClassification ? ` · ${copy.sourceClassification}: ${finding.sourceClassification}` : ""}</dd>
              <dt>{copy.evidenceType}</dt><dd>{finding.evidenceType}</dd>
              {#if finding.sourceSeverity}<dt>{copy.sourceSeverity}</dt><dd>{finding.sourceSeverity}</dd>{/if}
              <dt>{copy.observedEffect}</dt><dd>{formatInteractionObject(finding.observedEffectsJson)}</dd>
              <dt>{copy.context}</dt><dd>{formatInteractionObject(finding.contextJson)}</dd>
            </dl>
            <a href={finding.sourceUrl} target="_blank" rel="noreferrer">{copy.pkReference}</a>
            <div class="mono muted">{finding.source} · Set ID {finding.sourceRecordId} · Snapshot {finding.sourceSnapshotVersion}{finding.labelVersion ? ` · label ${finding.labelVersion}` : ""} · effective {formatDate(finding.effectiveDate)} · {finding.labelSection}</div>
          </article>
        {/each}
      </div>
    {:else}<p class="missing-value">{copy.noImportedInteraction}</p>{/if}
    <p class="interaction-notice">{copy.clinicalNotice}</p>
  </section>
{/if}

<style>
  .detail-message { padding: 18px; }
  .detail-grid { display: grid; grid-template-columns: minmax(0,1fr) minmax(0,1fr); gap: 12px; margin-top: 20px; }
  .detail-section { min-width: 0; padding: 14px; }
  h2 { margin: 0 0 10px; font-size: 14px; font-weight: 600; }
  .identifier-list { display:grid; grid-template-columns: max-content minmax(0,1fr); gap: 5px 12px; margin: 0; }
  .identifier-list dt, .muted { color: var(--text-muted); }
  .identifier-list dd { overflow-wrap:anywhere; margin:0; }
  .compact-list, .relationship-list { display:grid; gap:6px; margin:0; padding:0; list-style:none; }
  .compact-list li { display:flex; justify-content:space-between; gap:12px; }
  .structure-panel { grid-column: 1 / -1; }
  .structure-panel canvas { display:block; width:min(100%,640px); height:auto; margin:auto; background:var(--surface); }
  .structure-smiles { overflow-wrap:anywhere; color:var(--text-muted); }
  .relationship-list li { display:flex; align-items:center; flex-wrap:wrap; gap:8px; padding:8px 10px; background:var(--surface); border:1px solid var(--border); }
  .relationship-type { padding:1px 5px; color:var(--text-muted); background:var(--surface-muted); font-size:11px; }
  .section-heading-row { display:flex; align-items:baseline; justify-content:space-between; gap:12px; }
  .observations-table { min-width:1080px; }
  .pk-table { min-width:680px; }
  .pk-context { min-width:280px; max-width:460px; color:var(--text-muted); }
  .pk-note { font-size:12px; }
  .interaction-list { gap:10px; }
  .interaction-item { padding:14px; }
  .interaction-item h3 { margin:0 0 10px; font-size:14px; }
  .interaction-facts { display:grid; grid-template-columns:minmax(110px,max-content) minmax(0,1fr); gap:4px 12px; margin:0 0 10px; }
  .interaction-facts dt { color:var(--text-muted); }
  .interaction-facts dd { margin:0; overflow-wrap:anywhere; }
  .interaction-notice { margin:10px 0 0; padding:10px 12px; border-left:3px solid var(--warning); color:var(--text-muted); }
  .duplicate-mark { margin-top:4px; color:var(--warning); font-size:10px; }
  .pagination { display:flex; justify-content:space-between; align-items:center; margin-top:10px; color:var(--text-muted); }
  .pagination div { display:flex; gap:6px; }
  @media(max-width:780px){.detail-grid{grid-template-columns:1fr}.structure-panel{grid-column:auto}.detail-grid{margin-top:14px}}
</style>
