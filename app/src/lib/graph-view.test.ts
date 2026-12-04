import { describe, expect, it } from "vitest";
import type { Neighborhood } from "$lib/types/Neighborhood";
import { graphEdgeKey, graphNodeKey, mergeNeighborhood, toGraphElements } from "./graph-view";

const fixture: Neighborhood = {
  root: { nodeType: "compound", id: "C1", label: "Compound one" },
  nodes: [
    { nodeType: "compound", id: "C1", label: "Compound one" },
    { nodeType: "target", id: "T1", label: "Target one" },
    { nodeType: "gene", id: "G1", label: "GENE1" },
  ],
  edges: [
    { subjectType: "compound", subjectId: "C1", predicate: "has_observation_for", direction: "subject_to_object", objectType: "target", objectId: "T1", traversedReverse: false, sourceKind: "experimental", source: "ChEMBL", sourceRecordId: "activity:1", observationId: 42n, referenceId: 8n, referenceDoi: "10.1000/example", referencePmid: null },
    { subjectType: "target", subjectId: "T1", predicate: "encoded_by", direction: "subject_to_object", objectType: "gene", objectId: "G1", traversedReverse: false, sourceKind: "curated", source: null, sourceRecordId: null, observationId: null, referenceId: null, referenceDoi: null, referencePmid: null },
  ],
  truncated: false,
};

describe("graph view mapping", () => {
  it("keeps semantic edge direction, provenance, and clickable identities", () => {
    const elements = toGraphElements(fixture, new Set(["compound", "target", "gene"]), new Set());
    const edge = elements.find((element) => element.group === "edges");
    expect(edge?.data).toMatchObject({ source: "compound:C1", target: "target:T1", predicate: "has_observation_for", sourceKind: "experimental" });
    expect(graphNodeKey(fixture.root)).toBe("compound:C1");
    expect(graphEdgeKey(fixture.edges[0])).toContain("activity:1");
  });

  it("filters node types and relations without deleting the root", () => {
    const elements = toGraphElements(fixture, new Set(["target"]), new Set(["encoded_by"]));
    expect(elements.filter((element) => element.group === "nodes").map((element) => element.data.id)).toEqual(["compound:C1", "target:T1"]);
    expect(elements.filter((element) => element.group === "edges")).toHaveLength(0);
  });

  it("merges expanded neighborhoods without duplicating nodes or evidence edges", () => {
    const expanded: Neighborhood = {
      root: fixture.nodes[1],
      nodes: [fixture.nodes[1], fixture.nodes[2]],
      edges: [fixture.edges[1]],
      truncated: true,
    };
    const merged = mergeNeighborhood(fixture, expanded);
    expect(graphNodeKey(merged.root)).toBe("compound:C1");
    expect(merged.nodes.map(graphNodeKey).sort()).toEqual(["gene:G1", "target:T1"]);
    expect(merged.edges).toHaveLength(2);
    expect(merged.truncated).toBe(true);
  });
});
