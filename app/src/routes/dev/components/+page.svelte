<script lang="ts">
  import DataSourceBadge from "$lib/components/DataSourceBadge.svelte";
  import DataTable from "$lib/components/DataTable.svelte";
  import SourceLink from "$lib/components/SourceLink.svelte";
  import ValueCell from "$lib/components/ValueCell.svelte";
  import { preferences } from "$lib/preferences.svelte";
  const copy = $derived(preferences.locale === "en" ? {
    eyebrow: "Development · shared components", title: "Component catalog",
    description: "Reference states for dense scientific data, provenance and missing measurements.",
    light: "Light theme", dark: "Dark theme", table: "Dense observation table", components: "Provenance and values",
    source: "Source", value: "Reported value", absent: "Missing value", zero: "Reported zero", link: "Reference",
    experimental: "Experimental", computational: "Computational",
    tableCaption: "Illustrative UI states only; not scientific records.",
    disclaimer: "UI rendering fixtures only · not pharmacology records · isolated from the local scientific database",
  } : {
    eyebrow: "Desenvolvimento · componentes compartilhados", title: "Catálogo de componentes",
    description: "Estados de referência para dados científicos densos, proveniência e medidas ausentes.",
    light: "Tema claro", dark: "Tema escuro", table: "Tabela densa de observações", components: "Proveniência e valores",
    source: "Fonte", value: "Valor reportado", absent: "Dado ausente", zero: "Zero reportado", link: "Referência",
    experimental: "Experimental", computational: "Computacional",
    tableCaption: "Estados ilustrativos da interface; não são registros científicos.",
    disclaimer: "Fixtures de interface · não são dados farmacológicos · isoladas do banco científico local",
  });
  const columns = $derived(preferences.locale === "en" ? ["Component", "State", "Presentation"] : ["Componente", "Estado", "Apresentação"]);
  const rows = $derived(preferences.locale === "en" ? [
    ["Value cell", "Source qualifier", "Operator precedes reported text"], ["Value cell", "No value", "Absence differs from a number"],
  ] : [["Célula de valor", "Qualificador da fonte", "Operador antes do texto reportado"], ["Célula de valor", "Sem valor", "Ausência diferente de número"]]);
</script>

<p class="page-eyebrow">{copy.eyebrow}</p>
<h1 class="page-title">{copy.title}</h1>
<p class="page-description">{copy.description}</p>

<section class="page-section">
  <h2 class="section-title">{copy.table}</h2>
  <DataTable columns={columns} rows={rows} caption={copy.tableCaption} />
</section>

<section class="page-section">
  <h2 class="section-title">{copy.components}</h2>
  <div class="catalog-grid">
    {#each [{ name: copy.light, theme: "light" }, { name: copy.dark, theme: "dark" }] as preview}
      <section class={`theme-preview theme-preview--${preview.theme}`} aria-label={preview.name}>
        <h3 class="preview-title">{preview.name}</h3>
        <div class="preview-stack">
          <div class="preview-row"><span class="preview-caption">{copy.source}</span><DataSourceBadge kind="experimental" label={copy.experimental} /><DataSourceBadge kind="computational" label={copy.computational} /></div>
          <div class="preview-row"><span class="preview-caption">{copy.value}</span><ValueCell value="12.4" qualifier="<" unit="nM" /></div>
          <div class="preview-row"><span class="preview-caption">{copy.absent}</span><ValueCell value={null} missingLabel={preferences.locale === "en" ? "Not reported" : "Não reportado"} /></div>
          <div class="preview-row"><span class="preview-caption">{copy.zero}</span><ValueCell value={0} unit="nM" /></div>
          <div class="preview-row"><span class="preview-caption">{copy.link}</span><SourceLink href="https://pubmed.ncbi.nlm.nih.gov/" label="PubMed" source="Reference index" /></div>
        </div>
      </section>
    {/each}
  </div>
</section>
<p class="shell-footer">{copy.disclaimer}</p>
