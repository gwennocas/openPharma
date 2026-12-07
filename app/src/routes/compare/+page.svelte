<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import ValueCell from "$lib/components/ValueCell.svelte";
  import { buildComparisonData, logPosition, type ComparisonRow, type CompoundObservations } from "$lib/comparison";
  import { comparisonCsv, comparisonJson, type ComparisonDatasetStatus } from "$lib/comparison-export";
  import { makeSavedComparison, parseSavedComparisons, putSavedComparison, removeSavedComparison, SAVED_COMPARISONS_KEY, type SavedComparison } from "$lib/comparison-workspace";
  import { toAffinityPoint } from "$lib/affinity";
  import type { ObservationDetail } from "$lib/types/ObservationDetail";
  import type { SearchResult } from "$lib/types/SearchResult";
  import { preferences } from "$lib/preferences.svelte";

  type CompoundChoice = { id: string; name: string };
  const demos: Array<{ name: string; compounds: CompoundChoice[] }> = [
    { name: "Quetiapine × Mirtazapine", compounds: [{ id: "CHEMBL716", name: "QUETIAPINE" }, { id: "CHEMBL654", name: "MIRTAZAPINE" }] },
    { name: "Vortioxetine × Escitalopram", compounds: [{ id: "CHEMBL2104993", name: "VORTIOXETINE" }, { id: "CHEMBL1508", name: "ESCITALOPRAM" }] },
    { name: "Promethazine × Hydroxyzine", compounds: [{ id: "CHEMBL643", name: "PROMETHAZINE" }, { id: "CHEMBL896", name: "HYDROXYZINE" }] },
    { name: "Fluoxetine × Sertraline", compounds: [{ id: "CHEMBL41", name: "FLUOXETINE" }, { id: "CHEMBL809", name: "SERTRALINE" }] },
    { name: "Propranolol × Metoprolol", compounds: [{ id: "CHEMBL27", name: "PROPRANOLOL" }, { id: "CHEMBL13", name: "METOPROLOL" }] },
  ];
  const locale = $derived(preferences.locale);
  const copy = $derived(locale === "en" ? {
    eyebrow: "Pharmacology workspace", title: "Compare drug observations",
    description: "Compare reported affinity observations while preserving study counts, assay context, qualifiers, and source links.",
    demos: "Demonstration pairs", selection: "Compounds to compare", addTitle: "Add a compound",
    saveName: "Name this selection", savePlaceholder: "e.g. H1 / 5-HT2A screening", saveSelection: "Save selection",
    savedSelections: "Saved selections", chooseSaved: "Choose a saved selection", loadSaved: "Load", deleteSaved: "Delete",
    noSaved: "No saved selections yet.", activeDataset: "Loaded IDs now use the active local dataset.",
    savedNote: "This stores compound IDs and a snapshot hash in this app profile, not scientific records. Export JSON for a record-level bundle.",
    changedDataset: "The active dataset differs from the saved selection's snapshot. This load uses current records.",
    savedSuccess: "Selection saved locally.", savedError: "Could not save this selection in local storage.",
    exportCsv: "Export source records (CSV)", exportJson: "Export research bundle (JSON)",
    exportNote: "CSV has one row per source observation, including records not plotted. Formula-like text gets a leading apostrophe for spreadsheet safety. JSON preserves exact text and includes the data manifest and displayed matrix. Source reuse terms still apply.",
    exportError: "Could not prepare the export.",
    addPlaceholder: "Search a compound name or ChEMBL ID", add: "Add", remove: "Remove",
    property: "Property", affinity: "Experimental affinity", noPhyschem: "Physicochemical descriptors are not present in the available database.",
    loading: "Loading observations…", error: "Could not load comparison data", noRows: "No numeric affinity rows are available for these selections.",
    warnings: "Method limits", warningIntro: "Metrics, assay types, and species are kept in separate rows. Missing context is shown explicitly.",
    matrix: "Affinity matrix and selectivity profile", plotNote: "Each mark is one reported observation on a shared logarithmic nM scale for its row. Color indicates concentration position only; it is not an efficacy or clinical ranking.",
    target: "Target", metric: "Metric", assay: "Assay", species: "Species", evidence: "Evidence",
    noRecords: "No records", noNumeric: "Records exist, but no supported positive molar value is available for plotting.",
    span: "Reported-position span", studySingular: "study record", studyPlural: "study records", pointSingular: "numeric point", pointPlural: "numeric points",
    sourceValue: "Source value", qualifier: "Qualifier", source: "Source", reference: "Reference",
    missing: "Not reported", possibleDuplicate: "Possible same measurement", unsupported: "Other metrics and non-molar records are not plotted; source records remain available on compound pages.",
    minCompounds: "Select at least two compounds.", maxCompounds: "Up to five compounds can be compared.",
    searchFailed: "Compound search failed.", noResults: "No compound matches.",
  } : {
    eyebrow: "Ambiente de farmacologia", title: "Comparar observações de fármacos",
    description: "Compare observações de afinidade reportadas preservando contagem de estudos, contexto do ensaio, qualificadores e fontes.",
    demos: "Pares de demonstração", selection: "Fármacos selecionados", addTitle: "Adicionar um fármaco",
    saveName: "Nome desta seleção", savePlaceholder: "ex.: triagem H1 / 5-HT2A", saveSelection: "Salvar seleção",
    savedSelections: "Seleções salvas", chooseSaved: "Escolha uma seleção salva", loadSaved: "Carregar", deleteSaved: "Excluir",
    noSaved: "Nenhuma seleção salva ainda.", activeDataset: "Os IDs carregados agora usam o banco local ativo.",
    savedNote: "Isto guarda IDs de compostos e o hash do snapshot neste perfil do app, não os registros científicos. Exporte JSON para obter os registros.",
    changedDataset: "O banco ativo difere do snapshot da seleção salva. Esta carga usa os dados atuais.",
    savedSuccess: "Seleção salva localmente.", savedError: "Não foi possível salvar no armazenamento local.",
    exportCsv: "Exportar registros de origem (CSV)", exportJson: "Exportar pacote de pesquisa (JSON)",
    exportNote: "O CSV tem uma linha por observação de origem, inclusive registros não plotados. Textos que poderiam virar fórmulas recebem apóstrofo inicial para segurança em planilhas. O JSON preserva o texto exato e inclui o manifesto do banco e a matriz exibida. Os termos de reutilização de cada fonte continuam valendo.",
    exportError: "Não foi possível preparar a exportação.",
    addPlaceholder: "Buscar nome do fármaco ou ID ChEMBL", add: "Adicionar", remove: "Remover",
    property: "Propriedade", affinity: "Afinidade experimental", noPhyschem: "Descritores físico-químicos não estão disponíveis neste banco.",
    loading: "Carregando observações…", error: "Não foi possível carregar os dados", noRows: "Não há linhas numéricas de afinidade para estas seleções.",
    warnings: "Limites metodológicos", warningIntro: "Métricas, tipos de ensaio e espécies permanecem em linhas separadas. Contexto ausente é indicado.",
    matrix: "Matriz de afinidade e perfil de observações", plotNote: "Cada marca é uma observação reportada em escala logarítmica comum de nM por linha. A cor indica apenas a posição da concentração; não classifica eficácia ou resultado clínico.",
    target: "Alvo", metric: "Métrica", assay: "Ensaio", species: "Espécie", evidence: "Evidência",
    noRecords: "Sem registros", noNumeric: "Há registros, mas nenhum valor molar positivo compatível pode ser plotado.",
    span: "Extensão das posições reportadas", studySingular: "registro de estudo", studyPlural: "registros de estudo", pointSingular: "ponto numérico", pointPlural: "pontos numéricos",
    sourceValue: "Valor da fonte", qualifier: "Qualificador", source: "Fonte", reference: "Referência",
    missing: "Não reportado", possibleDuplicate: "Possível mesma medida", unsupported: "Outras métricas e registros não molares não são plotados; os registros originais continuam disponíveis nas páginas dos compostos.",
    minCompounds: "Selecione pelo menos dois fármacos.", maxCompounds: "É possível comparar até cinco fármacos.",
    searchFailed: "Falha na busca por fármaco.", noResults: "Nenhum composto encontrado.",
  });

  let demoIndex = $state(0);
  let selected = $state<CompoundChoice[]>(demos[0].compounds);
  let searchQuery = $state("");
  let searchResults = $state<SearchResult[]>([]);
  let searchError = $state("");
  let loaded = $state<CompoundObservations[]>([]);
  let datasetStatus = $state<ComparisonDatasetStatus>({});
  let savedItems = $state<SavedComparison[]>([]);
  let savedName = $state("");
  let savedId = $state("");
  let savedMessage = $state("");
  let savedError = $state("");
  let exportError = $state("");
  let loading = $state(true);
  let loadError = $state("");
  let searchInput: HTMLInputElement;
  const comparison = $derived(buildComparisonData(loaded));

  onMount(() => {
    try { savedItems = parseSavedComparisons(window.localStorage.getItem(SAVED_COMPARISONS_KEY)); }
    catch { savedItems = []; }
    void invoke<ComparisonDatasetStatus>("get_data_status").then((status) => { datasetStatus = status; }).catch(() => { datasetStatus = {}; });
  });

  function persistSavedItems(items: SavedComparison[]) {
    try {
      window.localStorage.setItem(SAVED_COMPARISONS_KEY, JSON.stringify(items));
      savedItems = items;
      savedError = "";
      return true;
    } catch {
      savedError = copy.savedError;
      return false;
    }
  }

  function saveSelection() {
    const name = savedName.trim();
    if (!name || selected.length < 2) return;
    const item = makeSavedComparison(name, selected, datasetStatus, globalThis.crypto?.randomUUID?.() ?? `saved-${Date.now()}-${Math.random().toString(36).slice(2)}`, new Date().toISOString());
    if (!persistSavedItems(putSavedComparison(savedItems, item))) return;
    savedId = item.id;
    savedName = "";
    savedMessage = copy.savedSuccess;
  }

  function loadSavedSelection() {
    const item = savedItems.find((saved) => saved.id === savedId);
    if (!item) return;
    selected = item.compoundIds.map((id) => ({ id, name: id }));
    demoIndex = -1;
    savedMessage = item.databaseContentSha256 && datasetStatus.database_content_sha256 && item.databaseContentSha256 !== datasetStatus.database_content_sha256
      ? copy.changedDataset
      : copy.activeDataset;
  }

  function deleteSavedSelection() {
    if (!savedId) return;
    if (persistSavedItems(removeSavedComparison(savedItems, savedId))) {
      savedId = "";
      savedMessage = "";
    }
  }

  function exportSelection(format: "csv" | "json") {
    try {
      const content = format === "csv" ? comparisonCsv(loaded, datasetStatus) : comparisonJson(loaded, comparison, datasetStatus, new Date().toISOString());
      const blob = new Blob([content], { type: format === "csv" ? "text/csv;charset=utf-8" : "application/json;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      const ids = selected.map((item) => item.id.replace(/[^a-zA-Z0-9-]/g, "_")).join("-");
      const timestamp = new Date().toISOString().replace(/[:.]/g, "-");
      link.href = url;
      link.download = `openpharma-comparison-${ids}-${timestamp}.${format}`;
      document.body.appendChild(link);
      link.click();
      link.remove();
      window.setTimeout(() => URL.revokeObjectURL(url), 1000);
      exportError = "";
    } catch {
      exportError = copy.exportError;
    }
  }

  function chooseDemo(value: string) {
    const index = Number(value);
    if (!Number.isInteger(index) || !demos[index]) return;
    demoIndex = index;
    selected = demos[index].compounds;
    searchQuery = "";
    searchResults = [];
  }
  function addCompound(result: SearchResult) {
    if (result.entityType !== "compound" || selected.some((item) => item.id === result.id)) return;
    if (selected.length >= 5) { searchError = copy.maxCompounds; return; }
    selected = [...selected, { id: result.id, name: result.name }];
    searchQuery = "";
    searchResults = [];
    searchInput?.focus();
  }
  function removeCompound(id: string) {
    if (selected.length <= 2) return;
    selected = selected.filter((item) => item.id !== id);
    demoIndex = -1;
  }
  function assayLabel(value: string | null) {
    if (value === "B") return locale === "en" ? "Binding (B)" : "Ligação (B)";
    if (value === "F") return locale === "en" ? "Functional (F)" : "Funcional (F)";
    return value ?? copy.missing;
  }
  function warningLabel(message: string) {
    if (locale === "en") return message;
    if (message.startsWith("Metrics differ")) return "As métricas diferem; são mostradas em linhas separadas.";
    if (message.startsWith("Assay types differ")) return "Os tipos de ensaio diferem ou não foram informados; são mostrados em linhas separadas.";
    if (message.startsWith("Species differ")) return "As espécies diferem; são mostradas em linhas separadas.";
    if (message.startsWith("Species is not reported")) return "A espécie não foi informada em alguns registros.";
    return message;
  }
  function studyCountLabel(count: number) { return count + " " + (count === 1 ? copy.studySingular : copy.studyPlural); }
  function pointCountLabel(count: number) { return count + " " + (count === 1 ? copy.pointSingular : copy.pointPlural); }
  function contextLabel(value: string | null) { return value ?? copy.missing; }
  function logRange(row: ComparisonRow) {
    const values = row.cells.flatMap((cell) => cell.points.flatMap((point) => point.upperNm === null ? [point.valueNm] : [point.valueNm, point.upperNm]));
    if (!values.length) return null;
    return { min: Math.floor(Math.log10(Math.min(...values))) - 0.2, max: Math.ceil(Math.log10(Math.max(...values))) + 0.2 };
  }
  function pointTitle(point: NonNullable<ReturnType<typeof toAffinityPoint>>) {
    const item = point.observation;
    return (item.qualifier ?? "") + " " + (item.originalValue ?? copy.missing) + (item.originalUnit ? " " + item.originalUnit : "") + " · " + (item.source ?? copy.missing) + " · " + (item.sourceRecordId ?? "");
  }
  function reportedSpan(points: ReturnType<typeof toAffinityPoint>[]) {
    const values = points.flatMap((point) => point ? point.upperNm === null ? [point.valueNm] : [point.valueNm, point.upperNm] : []);
    if (!values.length) return copy.missing;
    const minimum = Math.min(...values);
    const maximum = Math.max(...values);
    return (minimum === maximum ? minimum.toPrecision(3) : minimum.toPrecision(3) + "–" + maximum.toPrecision(3)) + " nM";
  }
  function sourceUrl(item: ObservationDetail) {
    return item.doi ? "https://doi.org/" + encodeURIComponent(item.doi) : item.pmid ? "https://pubmed.ncbi.nlm.nih.gov/" + encodeURIComponent(item.pmid) + "/" : null;
  }

  $effect(() => {
    const query = searchQuery.trim();
    let active = true;
    searchError = "";
    if (query.length < 2) { searchResults = []; return; }
    const timer = window.setTimeout(() => {
      void invoke<SearchResult[]>("search_records", { query }).then((results) => {
        if (active) { searchResults = results.filter((item) => item.entityType === "compound"); searchError = ""; }
      }).catch(() => { if (active) { searchResults = []; searchError = copy.searchFailed; } });
    }, 140);
    return () => { active = false; window.clearTimeout(timer); };
  });

  $effect(() => {
    const compounds = [...selected];
    let active = true;
    loading = true;
    loadError = "";
    void Promise.all(compounds.map(async (compound) => {
      const observations = await invoke<ObservationDetail[]>("get_compound_observations", { id: compound.id });
      const name = observations.find((item) => item.compoundName)?.compoundName ?? compound.name;
      return { id: compound.id, name, observations };
    })).then((result) => { if (active) loaded = result; })
      .catch((reason: unknown) => { if (active) { loaded = []; loadError = String(reason); } })
      .finally(() => { if (active) loading = false; });
    return () => { active = false; };
  });
</script>

<svelte:head><title>{copy.title} · openPharma</title></svelte:head>

<p class="page-eyebrow">{copy.eyebrow}</p>
<h1 class="page-title">{copy.title}</h1>
<p class="page-description">{copy.description}</p>

<section class="page-section controls panel">
  <label for="demo-pair"><strong>{copy.demos}</strong></label>
  <select id="demo-pair" value={demoIndex} onchange={(event) => chooseDemo(event.currentTarget.value)}>
    {#each demos as demo, index (demo.name)}<option value={index}>{demo.name}</option>{/each}
    <option value="-1">{locale === "en" ? "Custom selection" : "Seleção personalizada"}</option>
  </select>
  <div class="saved-panel">
    <div class="saved-create">
      <label for="saved-name"><strong>{copy.saveName}</strong></label>
      <input id="saved-name" bind:value={savedName} maxlength="80" type="text" placeholder={copy.savePlaceholder} />
      <button class="toolbar-button" type="button" disabled={!savedName.trim() || loading} onclick={saveSelection}>{copy.saveSelection}</button>
    </div>
    <div class="saved-load">
      <label for="saved-selection"><strong>{copy.savedSelections}</strong></label>
      <div class="saved-actions">
        <select id="saved-selection" bind:value={savedId}>
          <option value="">{savedItems.length ? copy.chooseSaved : copy.noSaved}</option>
          {#each savedItems as item (item.id)}<option value={item.id}>{item.name} · {item.compoundIds.join(" × ")}</option>{/each}
        </select>
        <button class="toolbar-button" type="button" disabled={!savedId} onclick={loadSavedSelection}>{copy.loadSaved}</button>
        <button class="toolbar-button" type="button" disabled={!savedId} onclick={deleteSavedSelection}>{copy.deleteSaved}</button>
      </div>
    </div>
    {#if savedError}<p class="missing-note" role="alert">{savedError}</p>{/if}
    {#if savedMessage}<p class="muted" role="status">{savedMessage}</p>{/if}
    <p class="muted saved-note">{copy.savedNote}</p>
  </div>
  <h2>{copy.selection} · {selected.length}/5</h2>
  <ul class="selected-list">{#each selected as compound (compound.id)}
    <li><span>{compound.name} <span class="mono muted">{compound.id}</span></span>
      <button class="toolbar-button" type="button" disabled={selected.length <= 2} aria-label={copy.remove + " " + compound.name} onclick={() => removeCompound(compound.id)}>{copy.remove}</button></li>
  {/each}</ul>
  <div class="add-box">
    <label for="compound-query"><strong>{copy.addTitle}</strong></label>
    <input id="compound-query" bind:this={searchInput} bind:value={searchQuery} type="search" placeholder={copy.addPlaceholder} aria-autocomplete="list" aria-controls="compound-results" />
    {#if searchError}<p class="missing-note" role="alert">{searchError}</p>{/if}
    {#if searchQuery.trim().length >= 2}
      <div id="compound-results" class="candidate-list panel" role="listbox" aria-label={copy.addTitle}>
        {#if searchResults.length === 0 && !searchError}<p class="muted">{copy.noResults}</p>{/if}
        {#each searchResults as result (result.id)}
          <button class="candidate" type="button" role="option" aria-selected="false" disabled={selected.length >= 5 || selected.some((item) => item.id === result.id)} onclick={() => addCompound(result)}>
            <strong>{result.name}</strong><span class="mono muted">{result.id}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
  <div class="property-line"><strong>{copy.property}:</strong> <span>{copy.affinity}</span><span class="muted">{copy.noPhyschem}</span></div>
</section>

{#if selected.length < 2}<p class="missing-note">{copy.minCompounds}</p>
{:else if loading}<p class="page-section muted" role="status">{copy.loading}</p>
{:else if loadError}<p class="page-section missing-note" role="alert">{copy.error}: {loadError}</p>
{:else if comparison.rows.length === 0}<p class="page-section missing-note">{copy.noRows}</p>
{:else}
  {#if comparison.warnings.length}
    <section class="page-section warnings panel">
      <h2>{copy.warnings}</h2><p>{copy.warningIntro}</p>
      <ul>{#each comparison.warnings as warning (warning.targetId)}<li><strong>{warning.targetName}</strong> <span class="mono">{warning.targetId}</span>: {warning.messages.map(warningLabel).join(" ")}</li>{/each}</ul>
    </section>
  {/if}
  <section class="page-section">
    <h2 class="section-title">{copy.matrix}</h2>
    <p class="muted plot-note">{copy.plotNote}</p>
    <div class="export-box panel">
      <div class="export-actions">
        <button class="toolbar-button" type="button" onclick={() => exportSelection("csv")}>{copy.exportCsv}</button>
        <button class="toolbar-button" type="button" onclick={() => exportSelection("json")}>{copy.exportJson}</button>
      </div>
      <p class="muted">{copy.exportNote}</p>
      {#if exportError}<p class="missing-note" role="alert">{exportError}</p>{/if}
    </div>
    <div class="data-table-wrap"><table class="data-table comparison-table">
      <thead><tr><th scope="col">{copy.target}</th><th scope="col">{copy.metric}</th><th scope="col">{copy.assay}</th><th scope="col">{copy.species}</th>
        {#each loaded as compound (compound.id)}<th scope="col">{compound.name}<div class="mono">{compound.id}</div></th>{/each}
      </tr></thead>
      <tbody>{#each comparison.rows as row (row.key)}
        {@const domain = logRange(row)}
        <tr>
          <th scope="row"><a href={"/target/" + encodeURIComponent(row.targetId) + "#observations"}>{row.targetName}</a><div class="mono muted">{row.targetId}</div></th>
          <td>{row.metric}{#if domain}<small class="axis-range">log nM · {Math.pow(10, domain.min).toPrecision(2)}–{Math.pow(10, domain.max).toPrecision(2)}</small>{/if}</td><td>{assayLabel(row.assayType)}</td><td>{contextLabel(row.species)}</td>
          {#each row.cells as cell, cellIndex (row.key + ":" + cellIndex)}
            <td class="comparison-cell">
              {#if cell.recordCount === 0}<span class="missing-value">{copy.noRecords}</span>
              {:else if cell.points.length === 0}<span class="missing-value">{copy.noNumeric}</span>
              {:else}
                {@const positions = cell.points.flatMap((point) => point.upperNm === null ? [point.valueNm] : [point.valueNm, point.upperNm])}
                {@const minimum = domain?.min ?? Math.floor(Math.log10(Math.min(...positions))) - 1}
                {@const maximum = domain?.max ?? Math.ceil(Math.log10(Math.max(...positions))) + 1}
                <div class="heat-track" role="img" aria-label={pointCountLabel(cell.points.length) + "; " + reportedSpan(cell.points)}>
                  {#each cell.points as point, pointIndex (row.key + ":" + cellIndex + ":" + point.observation.id + ":" + pointIndex)}
                    {@const position = logPosition(point.valueNm, minimum, maximum) * 100}
                    {@const hue = 200 - position * 150}
                    <span class:limit-lower={point.qualifier === "<"} class:limit-upper={point.qualifier === ">"} class="heat-mark" style={"left:" + position + "%;top:" + (3 + (pointIndex % 4) * 4) + "px;background-color:hsl(" + hue + " 52% 45%)"} title={pointTitle(point)}></span>
                  {/each}
                </div>
                <strong class="reported-span">{reportedSpan(cell.points)}</strong>
                <small>{studyCountLabel(cell.recordCount)} · {pointCountLabel(cell.points.length)}</small>
                <details class="cell-evidence"><summary>{copy.evidence}</summary>
                  <ul>{#each cell.points as point (row.key + ":" + cellIndex + ":" + point.observation.id)}
                    <li><ValueCell value={point.observation.originalValue} unit={point.observation.originalUnit} qualifier={point.observation.qualifier} lowerBound={point.observation.originalLowerBound} upperBound={point.observation.originalUpperBound} missingLabel={copy.missing} />
                      <span class="mono">{point.observation.sourceRecordId ?? point.observation.id}</span> · {point.observation.source ?? copy.missing}
                      {#if point.observation.potentialDuplicate === true || point.observation.relations.length}<span class="duplicate-mark">{copy.possibleDuplicate}</span>{/if}
                      {#if sourceUrl(point.observation)}<a href={sourceUrl(point.observation) ?? ""} target="_blank" rel="noreferrer">{point.observation.doi ?? "PMID " + point.observation.pmid}</a>{/if}
                      <a href={"/compound/" + encodeURIComponent(loaded[cellIndex].id) + "?observationId=" + point.observation.id + "#observations"}>{locale === "en" ? "Compound observation" : "Observação do fármaco"}</a>
                      <a href={"/target/" + encodeURIComponent(row.targetId) + "?observationId=" + point.observation.id + "#observations"}>{locale === "en" ? "Target observation" : "Observação do alvo"}</a>
                    </li>
                  {/each}</ul>
                </details>
              {/if}
            </td>
          {/each}
        </tr>
      {/each}</tbody>
    </table></div>
    <p class="muted note-foot">{copy.unsupported} {comparison.excludedCount ? " (" + comparison.excludedCount + ")" : ""}</p>
  </section>
{/if}

<style>
  .controls{padding:16px;display:grid;gap:10px}
  .controls h2{margin:8px 0 0;font-size:14px}
  select,.add-box input,.saved-create input{max-width:520px;min-height:36px;padding:6px 9px;color:var(--text);background:var(--canvas);border:1px solid var(--border);border-radius:3px}
  .saved-panel{display:grid;grid-template-columns:minmax(220px,1fr) minmax(300px,2fr);gap:10px 16px;padding:12px;background:var(--surface-muted);border:1px solid var(--border)}
  .saved-create,.saved-load{display:grid;align-content:start;gap:6px}
  .saved-actions{display:flex;flex-wrap:wrap;gap:6px}
  .saved-actions select{flex:1;min-width:190px}
  .saved-note,.saved-panel p{grid-column:1/-1;margin:0;font-size:11px}
  .selected-list{display:grid;gap:5px;margin:0;padding:0;list-style:none}
  .selected-list li{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:6px 8px;background:var(--canvas);border:1px solid var(--border)}
  .add-box{position:relative;display:grid;gap:6px;max-width:520px}
  .candidate-list{position:absolute;z-index:4;top:100%;left:0;right:0;max-height:300px;overflow:auto;padding:5px}
  .candidate{display:flex;width:100%;justify-content:space-between;gap:10px;padding:8px;color:var(--text);background:transparent;border:0;text-align:left;cursor:pointer}
  .candidate:hover,.candidate:focus-visible{background:var(--surface-muted)}
  .candidate:disabled{opacity:.55;cursor:not-allowed}
  .property-line{display:flex;flex-wrap:wrap;gap:5px 10px;color:var(--text-muted);font-size:12px}
  .warnings{padding:14px;border-color:var(--warning)}
  .warnings h2{margin:0;color:var(--warning);font-size:14px}
  .warnings p{margin:5px 0}
  .warnings ul{margin:7px 0 0;padding-left:20px}
  .warnings li+li{margin-top:4px}
  .plot-note,.note-foot{margin:0 0 9px;font-size:12px}
  .export-box{display:grid;gap:8px;margin:0 0 10px;padding:12px}
  .export-box p{margin:0;font-size:11px}
  .export-actions{display:flex;flex-wrap:wrap;gap:7px}
  .comparison-table{min-width:1100px}
  .comparison-table th[scope="row"]{min-width:230px}
  .comparison-cell{min-width:235px;max-width:330px}
  .heat-track{position:relative;height:22px;margin:2px 0 5px;background:linear-gradient(90deg,var(--surface-muted),var(--canvas));border:1px solid var(--border)}
  .heat-mark{position:absolute;width:8px;height:13px;transform:translateX(-50%);border:1px solid var(--surface);border-radius:1px}
  .heat-mark.limit-lower{clip-path:polygon(100% 0,0 50%,100% 100%)}
  .heat-mark.limit-upper{clip-path:polygon(0 0,100% 50%,0 100%)}
  .reported-span{display:block;font-size:12px;font-variant-numeric:tabular-nums}
  .axis-range{display:block;color:var(--text-muted);font-size:10px}
  .comparison-cell small{display:block;color:var(--text-muted);font-size:10px}
  .cell-evidence{margin-top:5px;font-size:11px}
  .cell-evidence summary{color:var(--accent);cursor:pointer}
  .cell-evidence ul{display:grid;gap:6px;margin:5px 0;padding-left:14px}
  .cell-evidence li{overflow-wrap:anywhere}
  .duplicate-mark{display:inline-block;margin-left:5px;color:var(--warning)}
  .note-foot{margin-top:8px}
  .missing-note{color:var(--warning)}
  @media (max-width:760px){.saved-panel{grid-template-columns:1fr}}
</style>
