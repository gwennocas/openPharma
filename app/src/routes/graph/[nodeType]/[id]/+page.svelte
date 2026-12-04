<script lang="ts">
  import { page } from "$app/state";
  import GraphExplorer from "$lib/components/GraphExplorer.svelte";
  import { preferences } from "$lib/preferences.svelte";

  const locale = $derived(preferences.locale);
  const nodeType = $derived(page.params.nodeType);
  const rootNodeId = $derived(page.params.id);
</script>

<svelte:head><title>{locale === "en" ? "Evidence graph" : "Grafo de evidências"} · openPharma</title></svelte:head>

{#if (nodeType === "compound" || nodeType === "target") && rootNodeId}
  <GraphExplorer rootNodeType={nodeType} {rootNodeId} {locale} />
{:else}
  <section class="panel detail-message" role="alert">
    <h1 class="page-title">{locale === "en" ? "Graph not found" : "Grafo não encontrado"}</h1>
    <p>{locale === "en" ? "Graphs can only start from a compound or target record." : "O grafo só pode começar em um registro de composto ou alvo."}</p>
    <a href="/">{locale === "en" ? "Return to search" : "Voltar à busca"}</a>
  </section>
{/if}
