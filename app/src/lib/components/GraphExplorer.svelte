<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import cytoscape, { type Core } from "cytoscape";
  import type { GraphEdge } from "$lib/types/GraphEdge";
  import type { GraphNode } from "$lib/types/GraphNode";
  import type { Neighborhood } from "$lib/types/Neighborhood";
  import { graphEdgeKey, graphNodeKey, GRAPH_NODE_TYPES, mergeNeighborhood, toGraphElements } from "$lib/graph-view";

  let { rootNodeType, rootNodeId, locale }: { rootNodeType: "compound" | "target"; rootNodeId: string; locale: "pt-BR" | "en" } = $props();
  let graphHost = $state<HTMLDivElement>();
  let cy = $state<Core | null>(null);
  let initializedHost: HTMLDivElement | null = null;
  let neighborhood = $state<Neighborhood | null>(null);
  let loading = $state(true);
  let expanding = $state(false);
  let error = $state("");
  let selectedNode = $state<GraphNode | null>(null);
  let selectedEdge = $state<GraphEdge | null>(null);
  let visibleNodeTypes = $state<string[]>([...GRAPH_NODE_TYPES]);
  let visibleRelations = $state<string[]>([]);
  let expandedNodes = $state<string[]>([]);
  let truncated = $state(false);
  let lastFetchMs = $state<number | null>(null);
  let lastRenderMs = $state<number | null>(null);

  const copy = $derived(locale === "en" ? {
    title: "Evidence graph", loading: "Loading local graph neighborhood…", error: "Could not load this graph neighborhood",
    expand: "Expand connections", expanding: "Expanding…", nodeFilters: "Node types", relationFilters: "Relations",
    allRelations: "No relation filters means all relation types", noNodes: "No nodes match the selected filters.",
    selectedNode: "Selected node", selectedEdge: "Evidence for selected edge", noSelection: "Select a node or edge to inspect it.",
    storedDirection: "Stored semantic direction", reverseNote: "This edge was reached while traversing in reverse; its stored direction is unchanged.",
    origin: "Evidence origin", source: "Source", record: "Source record", observation: "Observation", reference: "Reference",
    notReported: "Not reported", none: "No source-backed relation is available from this node.",
    truncated: "This neighborhood reached the 500-edge limit. Filter visible types or expand a nearby node to continue.",
    counts: "Visible graph", nodes: "nodes", edges: "edges", fetch: "Last expansion", render: "Last render",
    list: "Accessible node and edge list", root: "Root", openRecord: "Open record", noReference: "No linked reference in this record.",
    noObservation: "No observation record is attached to this edge.", causal: "Edges keep their source meaning; an association is not a causal claim.",
    expandPrompt: "Select a node, then expand its direct connections. The app loads each neighborhood on demand.",
  } : {
    title: "Grafo de evidências", loading: "Carregando vizinhança local…", error: "Não foi possível carregar esta vizinhança",
    expand: "Expandir conexões", expanding: "Expandindo…", nodeFilters: "Tipos de nó", relationFilters: "Relações",
    allRelations: "Sem filtros de relação, todos os tipos são exibidos", noNodes: "Nenhum nó corresponde aos filtros selecionados.",
    selectedNode: "Nó selecionado", selectedEdge: "Evidência da aresta selecionada", noSelection: "Selecione um nó ou aresta para inspecionar.",
    storedDirection: "Direção semântica armazenada", reverseNote: "Esta aresta foi alcançada na travessia reversa; sua direção armazenada permanece igual.",
    origin: "Origem da evidência", source: "Fonte", record: "Registro na fonte", observation: "Observação", reference: "Referência",
    notReported: "Não reportado", none: "Nenhuma relação com fonte foi encontrada para este nó.",
    truncated: "A vizinhança chegou ao limite de 500 arestas. Filtre tipos visíveis ou expanda um nó próximo para continuar.",
    counts: "Grafo visível", nodes: "nós", edges: "arestas", fetch: "Última expansão", render: "Última renderização",
    list: "Lista acessível de nós e arestas", root: "Raiz", openRecord: "Abrir registro", noReference: "Sem referência vinculada a este registro.",
    noObservation: "Sem registro de observação associado a esta aresta.", causal: "As arestas mantêm o significado da fonte; associação não é uma afirmação causal.",
    expandPrompt: "Selecione um nó e expanda suas conexões diretas. O app carrega cada vizinhança sob demanda.",
  });

  const nodeTypeLabels: Record<string, { en: string; pt: string }> = {
    compound: { en: "Compounds", pt: "Compostos" }, target: { en: "Targets", pt: "Alvos" },
    gene: { en: "Genes", pt: "Genes" }, reference: { en: "References", pt: "Referências" },
    pdb_structure: { en: "PDB structures", pt: "Estruturas PDB" }, external_ligand: { en: "External ligands", pt: "Ligantes externos" },
  };
  const sourceKindLabels: Record<string, { en: string; pt: string }> = {
    experimental: { en: "Experimental", pt: "Experimental" }, clinical: { en: "Clinical", pt: "Clínica" },
    in_vitro: { en: "In vitro", pt: "In vitro" }, in_vivo: { en: "In vivo", pt: "In vivo" },
    computational: { en: "Computational", pt: "Computacional" }, predicted: { en: "Predicted", pt: "Predito" },
    application_calculated: { en: "Calculated by application", pt: "Calculado pela aplicação" },
    curated: { en: "Curated mapping", pt: "Mapeamento curado" },
  };

  const allNodes = $derived(neighborhood ? [...new Map([neighborhood.root, ...neighborhood.nodes].map((node) => [graphNodeKey(node), node])).values()] : []);
  const allRelations = $derived([...new Set(neighborhood?.edges.map((edge) => edge.predicate) ?? [])].sort());
  const visibleElements = $derived(neighborhood
    ? toGraphElements(neighborhood, new Set(visibleNodeTypes), new Set(visibleRelations))
    : []);
  const visibleNodeKeys = $derived(new Set(visibleElements.filter((item) => item.group === "nodes").map((item) => String(item.data?.id))));
  const visibleNodes = $derived(allNodes.filter((node) => visibleNodeKeys.has(graphNodeKey(node))));
  const visibleEdges = $derived(neighborhood?.edges.filter((edge) => {
    if (visibleRelations.length && !visibleRelations.includes(edge.predicate)) return false;
    return visibleNodeKeys.has(`${edge.subjectType}:${edge.subjectId}`) && visibleNodeKeys.has(`${edge.objectType}:${edge.objectId}`);
  }) ?? []);
  const selectionEdge = $derived(selectedEdge ? graphEdgeKey(selectedEdge) : "");
  const selectedWasExpanded = $derived(selectedNode ? expandedNodes.includes(graphNodeKey(selectedNode)) : false);

  function nodeUrl(node: GraphNode): string | null {
    if (node.nodeType === "compound" || node.nodeType === "target") return `/${node.nodeType}/${encodeURIComponent(node.id)}`;
    if (node.nodeType === "pdb_structure") return `https://www.rcsb.org/structure/${encodeURIComponent(node.id)}`;
    if (node.nodeType === "reference" && /^\d+$/.test(node.id)) return `https://pubmed.ncbi.nlm.nih.gov/${encodeURIComponent(node.id)}/`;
    return null;
  }
  function observationUrl(edge: GraphEdge): string | null {
    if (edge.observationId === null) return null;
    const nodeType = edge.subjectType === "compound" ? "compound" : edge.objectType === "target" ? "target" : null;
    const nodeId = nodeType === "compound" ? edge.subjectId : nodeType === "target" ? edge.objectId : null;
    return nodeType && nodeId ? `/${nodeType}/${encodeURIComponent(nodeId)}?observationId=${edge.observationId}#observations` : null;
  }
  function referenceUrl(edge: GraphEdge): string | null {
    if (edge.referenceDoi) return `https://doi.org/${encodeURIComponent(edge.referenceDoi)}`;
    if (edge.referencePmid) return `https://pubmed.ncbi.nlm.nih.gov/${encodeURIComponent(edge.referencePmid)}/`;
    return null;
  }
  function directionLabel(edge: GraphEdge): string {
    if (edge.direction === "symmetric") return "↔";
    if (edge.direction === "object_to_subject") return `${edge.objectType}:${edge.objectId} → ${edge.subjectType}:${edge.subjectId}`;
    return `${edge.subjectType}:${edge.subjectId} → ${edge.objectType}:${edge.objectId}`;
  }
  async function requestNeighborhood(node: GraphNode) {
    return invoke<Neighborhood>("get_neighborhood", { nodeType: node.nodeType, nodeId: node.id, depth: 1, relationTypes: [], limit: 500 });
  }
  async function loadRoot() {
    loading = true;
    error = "";
    const started = performance.now();
    try {
      const data = await requestNeighborhood({ nodeType: rootNodeType, id: rootNodeId, label: null });
      neighborhood = data;
      selectedNode = data.root;
      truncated = data.truncated;
      expandedNodes = [graphNodeKey(data.root)];
      lastFetchMs = performance.now() - started;
    } catch (reason) {
      neighborhood = null;
      error = String(reason);
    } finally { loading = false; }
  }
  async function expandSelectedNode() {
    if (!selectedNode || selectedWasExpanded) return;
    expanding = true;
    error = "";
    const started = performance.now();
    try {
      const data = await requestNeighborhood(selectedNode);
      neighborhood = mergeNeighborhood(neighborhood, data);
      truncated = truncated || data.truncated;
      expandedNodes = [...expandedNodes, graphNodeKey(selectedNode)];
      lastFetchMs = performance.now() - started;
    } catch (reason) { error = String(reason); }
    finally { expanding = false; }
  }
  function selectNode(node: GraphNode) { selectedNode = node; selectedEdge = null; }
  function selectEdge(edge: GraphEdge) {
    selectedEdge = edge;
    selectedNode = null;
    cy?.getElementById(graphEdgeKey(edge)).select();
  }

  onMount(() => { void loadRoot(); });

  $effect(() => {
    const host = graphHost;
    if (!host || initializedHost === host) return;
    initializedHost = host;
    const current = cytoscape({
      container: host,
      elements: [],
      minZoom: 0.15,
      maxZoom: 3,
      style: [
        { selector: "node", style: { label: "data(graphLabel)", color: "#ffffff", "font-size": "8px", width: "36px", height: "36px", "background-color": "data(color)", "text-wrap": "wrap", "text-max-width": "76px", "text-valign": "bottom", "text-margin-y": 4, "text-background-color": "#111916", "text-background-opacity": 0.82, "text-background-padding": "2px" } },
        { selector: "node:selected", style: { label: "data(label)", "border-width": "4px", "border-color": "#f3d36b" } },
        { selector: "edge", style: { width: "1.5px", "line-color": "data(sourceColor)", "target-arrow-color": "data(sourceColor)", "target-arrow-shape": "triangle", "curve-style": "bezier", opacity: 0.65 } },
        { selector: "edge[predicate = 'metabolite']", style: { "line-style": "dashed" } },
        { selector: "edge[sourceKind = 'computational']", style: { "line-style": "dotted" } },
        { selector: "edge:selected", style: { width: "4px", opacity: 1 } },
      ],
      layout: { name: "cose", padding: 24, animate: false, idealEdgeLength: 95, nodeRepulsion: 14000, gravity: 0.15, numIter: 500 },
    });
    cy = current;
    current.on("tap", "node", (event) => {
      const id = String(event.target.data("id"));
      const node = allNodes.find((item) => graphNodeKey(item) === id);
      if (node) selectNode(node);
    });
    current.on("tap", "edge", (event) => {
      const id = String(event.target.data("id"));
      const edge = neighborhood?.edges.find((item) => graphEdgeKey(item) === id);
      if (edge) selectEdge(edge);
    });
    const observer = new ResizeObserver(() => {
      current.resize();
      if (current.nodes().length) current.fit(current.elements(), 24);
    });
    observer.observe(host);
    return () => { observer.disconnect(); current.destroy(); if (cy === current) cy = null; initializedHost = null; };
  });

  $effect(() => {
    const current = cy;
    const data = visibleElements;
    if (!current) return;
    const started = performance.now();
    current.resize();
    current.batch(() => { current.elements().remove(); current.add(data); });
    if (!data.length) return;
    const rootId = `${rootNodeType}:${rootNodeId}`;
    const layout = current.layout({ name: "cose", padding: 24, animate: false, idealEdgeLength: 95, nodeRepulsion: 14000, gravity: 0.15, numIter: 500, fit: true });
    layout.one("layoutstop", () => {
      if (cy === current) {
        lastRenderMs = performance.now() - started;
      }
    });
    layout.run();
  });
</script>

<svelte:head><title>{copy.title} · openPharma</title></svelte:head>
<p class="page-eyebrow">{copy.title} · <span class="mono">{rootNodeType}:{rootNodeId}</span></p>
<h1 class="page-title">{neighborhood?.root.label ?? rootNodeId}</h1>
<p class="page-description">{copy.causal}</p>

{#if loading}<p class="panel graph-message" role="status">{copy.loading}</p>
{:else if error && !neighborhood}<p class="panel graph-message" role="alert">{copy.error}: {error}</p>
{:else if neighborhood}
  <div class="graph-toolbar panel">
    <fieldset><legend>{copy.nodeFilters}</legend>{#each allNodes.length ? [...new Set(allNodes.map((node) => node.nodeType))].sort() : GRAPH_NODE_TYPES as nodeType (nodeType)}
      <label><input type="checkbox" bind:group={visibleNodeTypes} value={nodeType} />{nodeTypeLabels[nodeType]?.[locale === "en" ? "en" : "pt"] ?? nodeType}</label>
    {/each}</fieldset>
    <fieldset><legend>{copy.relationFilters}</legend>{#each allRelations as relation (relation)}
      <label><input type="checkbox" bind:group={visibleRelations} value={relation} />{relation.replaceAll("_", " ")}</label>
    {/each}<small>{copy.allRelations}</small></fieldset>
    <div class="graph-counts"><strong>{copy.counts}</strong><span>{visibleNodes.length} {copy.nodes} · {visibleEdges.length} {copy.edges}</span>
      {#if lastFetchMs !== null}<span>{copy.fetch}: {lastFetchMs.toFixed(1)} ms</span>{/if}
      {#if lastRenderMs !== null}<span>{copy.render}: {lastRenderMs.toFixed(1)} ms</span>{/if}
    </div>
  </div>
  {#if (truncated || neighborhood.truncated)}<p class="graph-warning" role="status">{copy.truncated}</p>{/if}
  {#if error}<p class="graph-warning" role="alert">{error}</p>{/if}
  <div class="graph-layout">
    <section class="panel graph-canvas-panel">
      <div bind:this={graphHost} class="graph-canvas" role="img" aria-label={copy.title}></div>
      <p class="muted graph-help">{copy.expandPrompt}</p>
    </section>
    <aside class="panel graph-inspector">
      {#if selectedNode}
        <h2>{copy.selectedNode}</h2>
        <p><strong>{selectedNode.label ?? selectedNode.id}</strong><br /><span class="mono muted">{selectedNode.nodeType}:{selectedNode.id}</span></p>
        {#if nodeUrl(selectedNode)}<a class="toolbar-button" href={`/${selectedNode.nodeType}/${encodeURIComponent(selectedNode.id)}`} target={selectedNode.nodeType === "compound" || selectedNode.nodeType === "target" ? undefined : "_blank"} rel={selectedNode.nodeType === "compound" || selectedNode.nodeType === "target" ? undefined : "noreferrer"}>{copy.openRecord}</a>{/if}
        <button class="toolbar-button" type="button" disabled={expanding || selectedWasExpanded} onclick={expandSelectedNode}>{expanding ? copy.expanding : copy.expand}</button>
      {:else if selectedEdge}
        <h2>{copy.selectedEdge}</h2>
        <dl class="edge-evidence">
          <dt>{locale === "en" ? "Semantic relation" : "Relação semântica"}</dt><dd>{selectedEdge.predicate.replaceAll("_", " ")}</dd>
          <dt>{copy.storedDirection}</dt><dd>{directionLabel(selectedEdge)}{#if selectedEdge.traversedReverse}<p class="muted">{copy.reverseNote}</p>{/if}</dd>
          <dt>{copy.origin}</dt><dd><span class="evidence-dot" style={`--edge-evidence-color: ${selectedEdge.sourceKind ? ({ experimental: "#3f8e69", clinical: "#7657a5", computational: "#bb763a", predicted: "#be6b45", application_calculated: "#347ab5", curated: "#7e8790" } as Record<string,string>)[selectedEdge.sourceKind] ?? "#7e8790" : "#7e8790"}`}></span>{sourceKindLabels[selectedEdge.sourceKind ?? ""]?.[locale === "en" ? "en" : "pt"] ?? selectedEdge.sourceKind ?? copy.notReported}</dd>
          <dt>{copy.source}</dt><dd>{selectedEdge.source ?? copy.notReported}</dd>
          <dt>{copy.record}</dt><dd class="mono">{selectedEdge.sourceRecordId ?? copy.notReported}</dd>
          <dt>{copy.observation}</dt><dd>{#if observationUrl(selectedEdge)}<a href={observationUrl(selectedEdge) ?? ""}>{copy.openRecord} #{selectedEdge.observationId}</a>{:else}{copy.noObservation}{/if}</dd>
          <dt>{copy.reference}</dt><dd>{#if referenceUrl(selectedEdge)}<a href={referenceUrl(selectedEdge) ?? ""} target="_blank" rel="noreferrer">{selectedEdge.referenceDoi ?? `PMID ${selectedEdge.referencePmid}`}</a>{:else}{copy.noReference}{/if}</dd>
        </dl>
      {:else}<p>{copy.noSelection}</p>{/if}
    </aside>
  </div>
  <section class="panel graph-list-section">
    <h2>{copy.list}</h2>
    <ul class="graph-node-list">{#each visibleNodes as node (graphNodeKey(node))}
      <li><button class="graph-select" type="button" onclick={() => selectNode(node)}><span class="node-type-badge">{node.nodeType}</span><span>{node.label ?? node.id}</span><span class="mono muted">{node.id}</span></button>{#if !expandedNodes.includes(graphNodeKey(node))}<button class="toolbar-button graph-expand-small" type="button" aria-label={`${copy.expand}: ${node.label ?? node.id}`} onclick={() => { selectNode(node); void expandSelectedNode(); }}>+</button>{/if}</li>
    {/each}</ul>
    {#if !visibleNodes.length}<p class="muted">{copy.noNodes}</p>{/if}
    <h3>{locale === "en" ? "Visible evidence edges" : "Arestas de evidência visíveis"}</h3>
    <ul class="graph-edge-list">{#each visibleEdges as edge (graphEdgeKey(edge))}
      <li><button class="graph-edge-select" type="button" class:selected={selectionEdge === graphEdgeKey(edge)} onclick={() => selectEdge(edge)}>
        <span class="edge-predicate">{edge.predicate.replaceAll("_", " ")}</span><span>{edge.subjectType}:{edge.subjectId} → {edge.objectType}:{edge.objectId}</span>
        <span class="edge-origin">{sourceKindLabels[edge.sourceKind ?? ""]?.[locale === "en" ? "en" : "pt"] ?? edge.sourceKind ?? copy.notReported}</span>
      </button></li>
    {/each}</ul>
  </section>
{/if}

<style>
  .graph-toolbar{display:grid;grid-template-columns:1fr 1.5fr auto;gap:12px;padding:10px;margin-bottom:10px;align-items:start}
  fieldset{display:flex;flex-wrap:wrap;gap:5px 10px;border:0;padding:0;margin:0;min-width:0}legend{width:100%;font-size:12px;font-weight:600;margin-bottom:4px}fieldset label{display:flex;align-items:center;gap:4px;font-size:11px;color:var(--text-muted)}fieldset input{accent-color:var(--accent)}fieldset small{width:100%;color:var(--text-muted);font-size:10px}
  .graph-counts{display:grid;gap:3px;font-size:11px;color:var(--text-muted)}.graph-counts strong{color:var(--text)}
  .graph-warning{padding:8px 10px;color:var(--warning);background:var(--surface);border-left:3px solid var(--warning);font-size:12px}
  .graph-layout{display:grid;grid-template-columns:minmax(0,2fr) minmax(240px,1fr);gap:10px;align-items:start}.graph-canvas-panel{min-width:0;padding:8px}.graph-canvas{position:relative;overflow:hidden;height:480px;width:100%;background:var(--canvas);border:1px solid var(--border);outline-color:var(--accent)}.graph-help{font-size:11px;margin:7px 2px 0}.graph-inspector{padding:12px;min-height:160px;overflow-wrap:anywhere}.graph-inspector h2,.graph-list-section h2{margin:0 0 9px;font-size:14px}.graph-inspector p{font-size:12px}.graph-inspector .toolbar-button{display:inline-flex;margin:4px 5px 4px 0;text-decoration:none;align-items:center}
  .edge-evidence{display:grid;grid-template-columns:minmax(90px,0.7fr) minmax(0,1.3fr);gap:7px 10px;font-size:11px;margin:10px 0}.edge-evidence dt{color:var(--text-muted)}.edge-evidence dd{margin:0}.edge-evidence p{margin:4px 0}.evidence-dot{display:inline-block;width:8px;height:8px;border-radius:50%;background:var(--edge-evidence-color);margin-right:5px}
  .graph-list-section{padding:12px;margin-top:10px}.graph-node-list,.graph-edge-list{display:grid;gap:4px;margin:0 0 12px;padding:0;list-style:none}.graph-node-list li{display:flex;gap:4px;min-width:0}.graph-select,.graph-edge-select{display:flex;align-items:center;gap:8px;min-width:0;width:100%;padding:6px 8px;text-align:left;color:var(--text);background:var(--canvas);border:1px solid var(--border);font-size:11px;cursor:pointer}.graph-select span:nth-child(2){font-weight:600}.graph-select .mono{overflow:hidden;text-overflow:ellipsis}.graph-expand-small{flex:0 0 32px}.node-type-badge,.edge-origin{color:var(--text-muted);font-size:10px}.node-type-badge{min-width:95px}.graph-edge-select{display:grid;grid-template-columns:minmax(100px,0.7fr) minmax(0,2fr) minmax(100px,0.7fr)}.graph-edge-select.selected{border-color:var(--accent);background:var(--surface-muted)}.edge-predicate{font-weight:600}.edge-origin{text-align:right}
  .graph-message{padding:12px}.graph-list-section h3{font-size:12px;margin:12px 0 6px}
  @media(max-width:800px){.graph-toolbar{grid-template-columns:1fr}.graph-layout{grid-template-columns:1fr}.graph-canvas{height:390px}.node-type-badge{min-width:75px}}
</style>
