# ADR 003: interactive graph rendering

- Status: accepted for the current bounded desktop graph
- Date: 2026-12-04

## Context

T20 needs an interactive, accessible graph that can load neighborhoods on demand and preserve every source-backed edge. Cytoscape.js was the initial candidate. A visual check found its container was initialized before the conditional canvas existed, leaving a 1×1 drawing surface. Initialization now follows the bound host element, and a `ResizeObserver` keeps the viewport fitted after resize.

## Decision

Use Cytoscape.js Canvas2D with a force-directed layout for the current graph. The view colors nodes by type and edges by evidence origin, marks selected evidence, and uses compact identifiers to reduce label collisions. The accessible list retains full labels and each distinct evidence edge; edge details retain their semantic predicate, stored direction, source record, observation, and reference. Neighborhood requests remain bounded at 500 edges and visibly report truncation.

## Measurements

The local Windows desktop displayed the quetiapine graph with 33 nodes and 173 edges. The measured layout/render time was 75.3 ms after compact labels and 113.7 ms during an earlier style run; database expansion was 19.6–23.7 ms. The renderer is acceptable for this bounded view, so a WebGL renderer is deferred. This is a local development measurement, not a GPU benchmark. The API benchmark for increasing edge caps is recorded in [the graph model](../graph-model.md).

## Consequences and follow-up

Canvas2D avoids another graph-renderer dependency and remains usable with the tested Windows WebView. Dense neighborhoods can still have overlapping edges; filters and the accessible evidence list provide alternatives. The app now launches on Arch Linux/Wayland; Linux graph performance, GPU/WebGL/WASM interaction, and packaged-app behavior remain to be checked before release decisions.
