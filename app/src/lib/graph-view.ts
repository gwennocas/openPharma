import type { ElementDefinition } from "cytoscape";
import type { GraphEdge } from "$lib/types/GraphEdge";
import type { GraphNode } from "$lib/types/GraphNode";
import type { Neighborhood } from "$lib/types/Neighborhood";

const nodeColors: Record<string, string> = {
  compound: "#76b7a2", target: "#72a9db", gene: "#d9bb71",
  reference: "#b69bdb", pdb_structure: "#dd956e", external_ligand: "#91b6a0",
};
const evidenceColors: Record<string, string> = {
  experimental: "#3f8e69", clinical: "#7657a5", in_vitro: "#2c8a9a",
  in_vivo: "#397b82", computational: "#bb763a", predicted: "#be6b45",
  application_calculated: "#347ab5", curated: "#7e8790", regulatory: "#567f4c",
  hypothesis: "#aa725e",
};

export function graphNodeKey(node: Pick<GraphNode, "nodeType" | "id">): string {
  return `${node.nodeType}:${node.id}`;
}

export function graphEdgeKey(edge: GraphEdge): string {
  return [edge.subjectType, edge.subjectId, edge.predicate, edge.direction, edge.objectType,
    edge.objectId, edge.sourceKind ?? "", edge.sourceRecordId ?? "", edge.observationId ?? "", edge.referenceId ?? ""].join("|");
}

export function mergeNeighborhood(current: Neighborhood | null, incoming: Neighborhood): Neighborhood {
  if (!current) return incoming;
  const root = current.root;
  const nodes = new Map([root, ...current.nodes].map((node) => [graphNodeKey(node), node]));
  for (const node of [incoming.root, ...incoming.nodes]) nodes.set(graphNodeKey(node), node);
  const edges = new Map(current.edges.map((edge) => [graphEdgeKey(edge), edge]));
  for (const edge of incoming.edges) edges.set(graphEdgeKey(edge), edge);
  nodes.delete(graphNodeKey(root));
  return { root, nodes: [...nodes.values()], edges: [...edges.values()], truncated: current.truncated || incoming.truncated };
}

export function toGraphElements(
  neighborhood: Neighborhood,
  selectedNodeTypes: ReadonlySet<string>,
  selectedRelations: ReadonlySet<string>,
): ElementDefinition[] {
  const nodes = new Map<string, GraphNode>();
  for (const node of [neighborhood.root, ...neighborhood.nodes]) nodes.set(graphNodeKey(node), node);
  const visibleNodeKeys = new Set([...nodes.values()]
    .filter((node) => selectedNodeTypes.has(node.nodeType) || graphNodeKey(node) === graphNodeKey(neighborhood.root))
    .map(graphNodeKey));
  const elements: ElementDefinition[] = [...nodes.values()]
    .filter((node) => visibleNodeKeys.has(graphNodeKey(node)))
    .map((node) => ({ group: "nodes", data: {
      id: graphNodeKey(node), rawId: node.id, type: node.nodeType,
      label: node.label || node.id,
      graphLabel: node.id.length > 13 ? `${node.id.slice(0, 10)}…` : node.id,
      color: nodeColors[node.nodeType] ?? "#82909b",
    } }));
  for (const edge of neighborhood.edges) {
    if (selectedRelations.size > 0 && !selectedRelations.has(edge.predicate)) continue;
    const source = `${edge.subjectType}:${edge.subjectId}`;
    const target = `${edge.objectType}:${edge.objectId}`;
    if (!visibleNodeKeys.has(source) || !visibleNodeKeys.has(target)) continue;
    const sourceColor = edge.sourceKind ? evidenceColors[edge.sourceKind] ?? "#7e8790" : "#7e8790";
    elements.push({ group: "edges", data: {
      id: graphEdgeKey(edge), source, target, label: edge.predicate.replaceAll("_", " "),
      predicate: edge.predicate, direction: edge.direction, traversedReverse: edge.traversedReverse,
      sourceKind: edge.sourceKind ?? "unknown", sourceColor,
    } });
  }
  return elements;
}

export const GRAPH_NODE_TYPES = ["compound", "target", "gene", "reference", "pdb_structure", "external_ligand"];
