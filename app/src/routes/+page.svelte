<script lang="ts">
  import { preferences } from "$lib/preferences.svelte";
  const copy = $derived(preferences.locale === "en" ? {
    eyebrow: "openPharma · local scientific data", title: "Pharmacology, with evidence attached",
    description: "Explore quantitative evidence from molecules to targets. Each observation retains its experimental context and source.",
    start: "Get started", searchHint: "Use the search bar above to find a compound or target. Try quetiapine or HRH1.", localData: "Local data and licenses", localDataDescription: "See the installed sources or add a data package.",
    tools: "Development tools", catalog: "Component catalog", catalogDescription: "Review shared UI elements in light and dark themes.",
    spike: "Molecular rendering spike", spikeDescription: "Open the T01 Mol* and RDKit.js performance surface.",
    interactionCheck: "Interaction evidence", interactionCheckDescription: "Check source-backed findings for a drug pair.",
    footer: "Educational and scientific use · No individualized dosing advice",
  } : {
    eyebrow: "openPharma · dados científicos locais", title: "Farmacologia com evidência rastreável",
    description: "Explore evidências quantitativas de moléculas a alvos. Cada observação mantém o contexto experimental e a fonte.",
    start: "Primeiros passos", searchHint: "Use a busca acima para encontrar um composto ou alvo. Experimente quetiapine ou HRH1.", localData: "Dados locais e licenças", localDataDescription: "Veja as fontes instaladas ou adicione um pacote de dados.",
    tools: "Ferramentas de desenvolvimento", catalog: "Catálogo de componentes", catalogDescription: "Confira os componentes comuns nos temas claro e escuro.",
    spike: "Teste de visualização molecular", spikeDescription: "Abra a interface de desempenho Mol* e RDKit.js da T01.",
    interactionCheck: "Evidência de interações", interactionCheckDescription: "Consulte achados com fonte para um par de fármacos.",
    footer: "Uso educacional e científico · Sem recomendação individual de dose",
  });
</script>

<p class="page-eyebrow">{copy.eyebrow}</p>
<h1 class="page-title">{copy.title}</h1>
<p class="page-description">{copy.description}</p>
<section class="page-section">
  <h2 class="section-title">{copy.start}</h2>
  <p>{copy.searchHint}</p>
  <a class="panel overview-link" href="/credits"><strong>{copy.localData}</strong><span>{copy.localDataDescription}</span></a>
</section>
{#if import.meta.env.DEV}
<section class="page-section">
  <h2 class="section-title">{copy.tools}</h2>
  <div class="overview-links">
    <a class="panel overview-link" href="/dev/components"><strong>{copy.catalog}</strong><span>{copy.catalogDescription}</span></a>
    <a class="panel overview-link" href="/dev/shell-spike"><strong>{copy.spike}</strong><span>{copy.spikeDescription}</span></a>
  </div>
</section>
{/if}
<section class="page-section">
  <h2 class="section-title">{copy.interactionCheck}</h2>
  <a class="panel overview-link" href="/interactions"><strong>{copy.interactionCheck}</strong><span>{copy.interactionCheckDescription}</span></a>
</section>
<footer class="shell-footer">{copy.footer}</footer>
