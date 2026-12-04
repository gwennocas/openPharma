<script lang="ts">
  import { buildAffinityGroups, buildDivergenceGroups, logDomain } from "$lib/affinity";
  import ValueCell from "$lib/components/ValueCell.svelte";
  import { preferences } from "$lib/preferences.svelte";
  import type { ObservationDetail } from "$lib/types/ObservationDetail";

  let { observations, direction }: { observations: ObservationDetail[]; direction: "target" | "compound" } = $props();
  const locale = $derived(preferences.locale);
  const copy = $derived(locale === "en" ? {
    title: "Affinity observations", empty: "No numeric molar affinity observations can be plotted in this snapshot.",
    note: "Each point is one source observation. Concentration values are shown in nM on a logarithmic axis; no values are averaged. pX metrics are converted to nM for position but remain in separate panels. Non-numeric and non-molar records remain in the experimental observations table below.",
    assayBinding: "Binding (B)", assayFunctional: "Functional (F)", unknown: "Unspecified",
    exact: "Reported value", limit: "Limit", approx: "Approximate", interval: "Interval",
    values: "Observation values (table)", qualifier: "Qualifier", source: "Source", record: "Record", reference: "Reference",
    divergence: "Study differences", studies: "observations", metric: "Metric", assay: "Assay", species: "Species", tissue: "Tissue",
    method: "Detection method", conditions: "Conditions", year: "Year", missing: "Not reported", possibleDuplicate: "Possible same measurement",
    thresholdLeft: "Below reported limit", thresholdRight: "Above reported limit",
  } : {
    title: "Observações de afinidade", empty: "Nenhuma observação numérica de afinidade molar pode ser plotada neste snapshot.",
    note: "Cada ponto representa uma observação da fonte. Valores de concentração aparecem em nM em eixo logarítmico; nenhum valor é calculado por média. Métricas pX são convertidas para posição em nM, mas permanecem em painéis separados. Registros não numéricos e não molares continuam na tabela experimental abaixo.",
    assayBinding: "Ligação (B)", assayFunctional: "Funcional (F)", unknown: "Não especificado",
    exact: "Valor reportado", limit: "Limite", approx: "Aproximado", interval: "Intervalo",
    values: "Valores das observações (tabela)", qualifier: "Qualificador", source: "Fonte", record: "Registro", reference: "Referência",
    divergence: "Diferenças entre estudos", studies: "observações", metric: "Métrica", assay: "Ensaio", species: "Espécie", tissue: "Tecido",
    method: "Método de detecção", conditions: "Condições", year: "Ano", missing: "Não reportado", possibleDuplicate: "Possível mesma medida",
    thresholdLeft: "Abaixo do limite reportado", thresholdRight: "Acima do limite reportado",
  });
  const groups = $derived(buildAffinityGroups(observations, direction));
  const divergences = $derived(buildDivergenceGroups(observations, direction));
  function assayLabel(value: string | null) {
    return value === "B" ? copy.assayBinding : value === "F" ? copy.assayFunctional : value ?? copy.unknown;
  }
  function field(value: string | null) { return value?.trim() || copy.missing; }
  function reference(item: ObservationDetail) { return item.doi ?? (item.pmid ? "PMID " + item.pmid : copy.missing); }
  function exponentLabel(exponent: number) {
    const superscript: Record<string, string> = { "-": "⁻", "0": "⁰", "1": "¹", "2": "²", "3": "³", "4": "⁴", "5": "⁵", "6": "⁶", "7": "⁷", "8": "⁸", "9": "⁹" };
    return "10" + String(exponent).split("").map((character) => superscript[character]).join("");
  }
</script>

<section class="page-section affinity-explorer" aria-labelledby="affinity-title">
  <h2 id="affinity-title" class="section-title">{copy.title}</h2>
  <p class="muted explanation">{copy.note}</p>
  {#if groups.length}
    <div class="legend" aria-label={copy.values}>
      <span><i class="exact-marker"></i>{copy.exact}</span><span><i class="limit-marker">◀</i>{copy.limit}</span>
      <span><i class="approx-marker">◆</i>{copy.approx}</span><span><i class="interval-marker"></i>{copy.interval}</span>
    </div>
    <div class="plot-groups">
      {#each groups as group (group.entityId + ":" + group.metric + ":" + (group.assayType ?? ""))}
        {@const domain = logDomain(group.points)}
        {@const plotLeft = 160}
        {@const plotRight = 700}
        {@const plotWidth = plotRight - plotLeft}
        {@const plotTop = 24}
        {@const rowHeight = 26}
        {@const plotHeight = plotTop + group.points.length * rowHeight + 18}
        {@const axis = domain ?? { minExponent: 0, maxExponent: 1 }}
        {@const tickStep = Math.max(1, Math.ceil((axis.maxExponent - axis.minExponent) / 20))}
        {@const ticks = Array.from({ length: Math.ceil((axis.maxExponent - axis.minExponent) / tickStep) + 1 }, (_, index) => axis.minExponent + index * tickStep)}
        <article class="plot-card panel">
          <h3>{group.entityName} <span class="mono muted">{group.entityId}</span></h3>
          <p class="plot-meta">{group.metric} · {assayLabel(group.assayType)} · nM</p>
          <div class="plot-scroll">
            <svg viewBox={"0 0 720 " + plotHeight} role="img" aria-label={group.entityName + ", " + group.metric + ", " + assayLabel(group.assayType) + ", log nM"}>
              {#each ticks as exponent (exponent)}
                {@const x = plotLeft + ((exponent - axis.minExponent) / (axis.maxExponent - axis.minExponent)) * plotWidth}
                <line class="gridline" x1={x} x2={x} y1="12" y2={plotHeight - 20} />
                <text class="tick" x={x} y={plotHeight - 2} text-anchor="middle">{exponentLabel(exponent)}</text>
              {/each}
              {#each group.points as point, index (point.observation.id + ":" + index)}
                {@const y = plotTop + index * rowHeight}
                {@const low = point.upperNm === null ? point.valueNm : Math.min(point.valueNm, point.upperNm)}
                {@const high = point.upperNm === null ? point.valueNm : Math.max(point.valueNm, point.upperNm)}
                {@const x1 = plotLeft + ((Math.log10(low) - axis.minExponent) / (axis.maxExponent - axis.minExponent)) * plotWidth}
                {@const x2 = plotLeft + ((Math.log10(high) - axis.minExponent) / (axis.maxExponent - axis.minExponent)) * plotWidth}
                {@const markX = point.qualifier === ">" ? x2 : x1}
                <text class="row-label" x="4" y={y + 4}>{point.observation.source ?? copy.missing} · {point.observation.sourceRecordId ?? ("#" + point.observation.id)}</text>
                {#if point.upperNm !== null}<line class="interval-line" x1={x1} x2={x2} y1={y} y2={y} /><line class="interval-cap" x1={x1} x2={x1} y1={y - 5} y2={y + 5} /><line class="interval-cap" x1={x2} x2={x2} y1={y - 5} y2={y + 5} />
                {:else if point.qualifier === "<"}<path class="limit-mark" d={"M " + (markX + 6) + " " + (y - 6) + " L " + (markX - 4) + " " + y + " L " + (markX + 6) + " " + (y + 6) + " Z"}><title>{copy.thresholdLeft}</title></path>
                {:else if point.qualifier === ">"}<path class="limit-mark" d={"M " + (markX - 6) + " " + (y - 6) + " L " + (markX + 4) + " " + y + " L " + (markX - 6) + " " + (y + 6) + " Z"}><title>{copy.thresholdRight}</title></path>
                {:else if point.qualifier === "~"}<path class="approx-mark" d={"M " + markX + " " + (y - 6) + " L " + (markX + 6) + " " + y + " L " + markX + " " + (y + 6) + " L " + (markX - 6) + " " + y + " Z"} />
                {:else}<circle class="exact-mark" cx={markX} cy={y} r="5" />{/if}
              {/each}
            </svg>
          </div>
          <details class="plot-table"><summary>{copy.values} · {group.points.length}</summary>
            <div class="data-table-wrap"><table class="data-table"><thead><tr><th scope="col">{copy.exact}</th><th scope="col">{copy.qualifier}</th><th scope="col">{copy.source}</th><th scope="col">{copy.record}</th><th scope="col">{copy.reference}</th></tr></thead>
              <tbody>{#each group.points as point (point.observation.id + ":table")}<tr>
                <td><ValueCell value={point.observation.originalValue} unit={point.observation.originalUnit} qualifier={point.observation.qualifier} lowerBound={point.observation.originalLowerBound} upperBound={point.observation.originalUpperBound} missingLabel={copy.missing} /></td>
                <td>{point.observation.qualifier ?? copy.missing}</td><td>{field(point.observation.source)}</td><td class="mono">{point.observation.sourceRecordId ?? point.observation.id}</td><td>{reference(point.observation)}</td>
              </tr>{/each}</tbody>
            </table></div>
          </details>
        </article>
      {/each}
    </div>
  {:else}<p class="missing-note">{copy.empty}</p>{/if}

  {#if divergences.length}
    <section class="divergence-list" aria-label={copy.divergence}>
      <h3>{copy.divergence}</h3>
      {#each divergences as divergence (divergence.entityId)}
        <details class="panel divergence-card">
          <summary>{divergence.entityName} <span class="mono muted">{divergence.entityId}</span> · {divergence.observations.length} {copy.studies}</summary>
          <div class="data-table-wrap"><table class="data-table divergence-table">
            <thead><tr><th scope="col">{copy.metric}</th><th scope="col">{copy.assay}</th><th scope="col">{copy.exact}</th><th scope="col">{copy.species}</th><th scope="col">{copy.tissue}</th><th scope="col">{copy.method}</th><th scope="col">{copy.conditions}</th><th scope="col">{copy.year}</th><th scope="col">{copy.source}</th><th scope="col">{copy.reference}</th></tr></thead>
            <tbody>{#each divergence.observations as item (divergence.entityId + ":" + item.id)}<tr>
              <td>{item.metric}</td><td>{assayLabel(item.assayType)}</td><td><ValueCell value={item.originalValue} unit={item.originalUnit} qualifier={item.qualifier} lowerBound={item.originalLowerBound} upperBound={item.originalUpperBound} missingLabel={copy.missing} /></td>
              <td>{field(item.species)}</td><td>{field(item.tissue)}</td><td>{field(item.detectionMethod)}</td><td class="conditions">{field(item.conditions)}</td>
              <td>{copy.missing}</td><td>{field(item.source)}<div class="mono">{item.sourceRecordId ?? ""}</div>{#if item.potentialDuplicate === true || item.relations.length}<span class="duplicate-mark">{copy.possibleDuplicate}</span>{/if}</td><td>{reference(item)}</td>
            </tr>{/each}</tbody>
          </table></div>
        </details>
      {/each}
    </section>
  {/if}
</section>

<style>
  .explanation,.plot-meta{margin:6px 0;color:var(--text-muted);font-size:12px}
  .legend{display:flex;flex-wrap:wrap;gap:14px;margin:10px 0;font-size:11px;color:var(--text-muted)}
  .legend span{display:inline-flex;align-items:center;gap:5px}.legend i{display:inline-block;font-style:normal}
  .exact-marker,.exact-mark{width:10px;height:10px;border-radius:50%;background:var(--accent)}
  .limit-marker,.limit-mark{color:var(--warning);fill:var(--warning)}
  .approx-marker,.approx-mark{color:var(--accent);fill:var(--accent)}
  .interval-marker{width:22px;height:2px;background:var(--accent)}
  .plot-groups{display:grid;gap:10px}
  .plot-card{padding:12px;min-width:0}
  .plot-card h3,.divergence-list h3{margin:0;font-size:13px;font-weight:600}
  .plot-scroll{overflow-x:auto}
  svg{display:block;width:100%;min-width:660px;height:auto;overflow:visible}
  .gridline{stroke:var(--border);stroke-width:1;stroke-dasharray:2 3}
  .tick{fill:var(--text-muted);font-size:10px}
  .row-label{fill:var(--text-muted);font-size:9px}
  .exact-mark{fill:var(--accent);stroke:var(--surface);stroke-width:1.5}
  .limit-mark{fill:var(--warning)}
  .approx-mark{fill:var(--accent)}
  .interval-line,.interval-cap{stroke:var(--accent);stroke-width:2}
  .plot-table{margin-top:8px}.plot-table summary,.divergence-card summary{cursor:pointer;padding:6px 0;color:var(--accent)}
  .divergence-list{margin-top:18px}.divergence-list h3{margin:0 0 8px}
  .divergence-card{padding:8px 12px;margin-top:7px}
  .divergence-table{min-width:1320px}
  .conditions{max-width:300px;overflow-wrap:anywhere}
  .duplicate-mark{display:block;margin-top:3px;color:var(--warning);font-size:10px}
  .missing-note{color:var(--text-muted)}
</style>
