<script lang="ts">
  import { onMount } from "svelte";
  import rdkitWasmUrl from "@rdkit/rdkit/RDKit_minimal.wasm?url";

  const erlotinibSmiles = "COCCOc1cc2ncnc(Nc3cccc(c3)C#C)c2cc1OCCOC";
  let viewerHost: HTMLDivElement;
  let moleculeCanvas: HTMLCanvasElement;
  let structureState = $state("Initializing Mol*…");
  let rdkitState = $state("Loading RDKit.js WebAssembly…");
  let structureLoadMs = $state<number | null>(null);
  let wasmLoadMs = $state<number | null>(null);
  let molecularWeight = $state<number | null>(null);
  let interactionFps = $state<number | null>(null);
  let zoomFps = $state<number | null>(null);
  let errorMessage = $state("");

  onMount(() => {
    let disposed = false;

    async function initialize() {
      try {
        const { Viewer } = await import("molstar/lib/apps/viewer/app");
        await import("molstar/build/viewer/molstar.css");

        const viewer = await Viewer.create(viewerHost, {
          layoutIsExpanded: false,
          layoutShowControls: true,
          layoutShowSequence: false,
          layoutShowLog: false,
          layoutShowLeftPanel: false,
          viewportShowExpand: false,
          viewportShowSelectionMode: false,
          viewportShowAnimation: false,
        });

        structureState = "Loading experimental PDB 1M17 from RCSB…";
        const startedAt = performance.now();
        await viewer.loadPdb("1m17");
        structureLoadMs = performance.now() - startedAt;
        if (!disposed) structureState = "Loaded · PDB 1M17 · 2.6 Å X-ray structure";

        const initRdkit = (await import("@rdkit/rdkit")).default;
        const wasmStartedAt = performance.now();
        const rdkit = await initRdkit({
          locateFile: () => rdkitWasmUrl,
        });
        wasmLoadMs = performance.now() - wasmStartedAt;

        const mol = rdkit.get_mol(erlotinibSmiles);
        if (!mol || !mol.is_valid()) throw new Error("RDKit.js could not parse the erlotinib SMILES.");
        const descriptors = JSON.parse(mol.get_descriptors()) as { amw?: number };
        molecularWeight = descriptors.amw ?? null;
        mol.draw_to_canvas(moleculeCanvas, moleculeCanvas.width, moleculeCanvas.height);
        mol.delete();
        if (!disposed) rdkitState = "Loaded · RDKit.js WASM";
      } catch (error) {
        if (!disposed) {
          errorMessage = error instanceof Error ? error.message : String(error);
          structureState = "Spike failed";
          rdkitState = "Spike failed";
        }
      }
    }

    let frameStartedAt = 0;
    let sampledFrames = 0;
    let sampling = false;
    let frameRequest = 0;
    let wheelTimer: number | undefined;
    const sampleFrame = () => {
      if (!sampling) return;
      sampledFrames += 1;
      frameRequest = requestAnimationFrame(sampleFrame);
    };
    const startSample = () => {
      if (sampling) return;
      sampling = true;
      sampledFrames = 0;
      frameStartedAt = performance.now();
      frameRequest = requestAnimationFrame(sampleFrame);
    };
    const finishSample = (kind: "drag" | "zoom" = "drag") => {
      if (!sampling) return;
      sampling = false;
      cancelAnimationFrame(frameRequest);
      const elapsed = performance.now() - frameStartedAt;
      if (elapsed > 100) {
        const fps = sampledFrames / (elapsed / 1000);
        if (kind === "drag") interactionFps = fps;
        else zoomFps = fps;
      }
    };
    const finishDrag = () => finishSample("drag");
    const sampleWheel = () => {
      startSample();
      window.clearTimeout(wheelTimer);
      wheelTimer = window.setTimeout(() => finishSample("zoom"), 350);
    };
    viewerHost.addEventListener("pointerdown", startSample);
    window.addEventListener("pointerup", finishDrag);
    window.addEventListener("pointercancel", finishDrag);
    viewerHost.addEventListener("wheel", sampleWheel, { passive: true });

    void initialize();
    return () => {
      disposed = true;
      sampling = false;
      cancelAnimationFrame(frameRequest);
      window.clearTimeout(wheelTimer);
      viewerHost?.removeEventListener("pointerdown", startSample);
      window.removeEventListener("pointerup", finishDrag);
      window.removeEventListener("pointercancel", finishDrag);
      viewerHost?.removeEventListener("wheel", sampleWheel);
    };
  });
</script>

<svelte:head>
  <title>openPharma · Shell spike</title>
  <meta name="description" content="Tauri shell spike with Mol* and RDKit.js." />
</svelte:head>

<section class="spike">
  <header>
    <div>
      <p class="eyebrow">OPENPHARMA · T01 SHELL SPIKE</p>
      <h1>Structure and ligand rendering</h1>
    </div>
    <p class="source">Experimental structure from <a href="https://www.rcsb.org/structure/1M17" target="_blank" rel="noreferrer">RCSB PDB 1M17</a></p>
  </header>

  <section class="workspace" aria-label="Molecular structure spike">
    <article class="structure-panel">
      <div class="panel-heading">
        <div><h2>EGFR kinase · Erlotinib</h2><p>{structureState}</p></div>
        {#if structureLoadMs !== null}<span class="metric">PDB {(structureLoadMs / 1000).toFixed(2)} s{#if interactionFps !== null}<br />Drag {interactionFps.toFixed(0)} FPS{/if}{#if zoomFps !== null}<br />Zoom {zoomFps.toFixed(0)} FPS{/if}</span>{/if}
      </div>
      <div class="viewer-frame" bind:this={viewerHost} aria-label="Interactive 3D molecular structure"></div>
      <p class="hint">Drag to rotate · scroll to zoom</p>
    </article>

    <article class="ligand-panel">
      <div class="panel-heading">
        <div><h2>Erlotinib · AQ4</h2><p>{rdkitState}</p></div>
        {#if wasmLoadMs !== null}<span class="metric">WASM {(wasmLoadMs / 1000).toFixed(2)} s</span>{/if}
      </div>
      <div class="molecule-frame"><canvas bind:this={moleculeCanvas} width="480" height="320" aria-label="2D erlotinib structure"></canvas></div>
      <div class="compound-data"><span>SMILES from RCSB CCD AQ4 · molecular weight calculated by RDKit.js</span><strong>{molecularWeight === null ? "Molecular weight pending" : `${molecularWeight.toFixed(2)} g/mol`}</strong></div>
    </article>
  </section>

  <footer>Measurements are captured in this WebView. Structure: X-ray diffraction, 1M17. Ligand SMILES: RCSB Chemical Component Dictionary AQ4.</footer>
  {#if errorMessage}<p class="error" role="alert">{errorMessage}</p>{/if}
</section>

<style>
  .spike { color-scheme: light; color: #182725; background: #f3f5f5; max-width: 1440px; margin: 0 auto; padding: 28px 32px 18px; }
  header { display: flex; justify-content: space-between; align-items: end; gap: 24px; border-bottom: 1px solid #ccd5d3; padding-bottom: 18px; }
  .eyebrow { margin: 0 0 7px; color: #387e70; font-size: 11px; font-weight: 700; letter-spacing: .12em; }
  h1 { margin: 0; color: inherit; font-size: 24px; font-weight: 600; letter-spacing: -.02em; }
  h2 { margin: 0; color: inherit; font-size: 16px; font-weight: 650; }
  .source { margin: 0 0 2px; color: #657471; }
  a { color: #176d61; }
  .workspace { display: grid; grid-template-columns: minmax(0, 1.65fr) minmax(330px, 1fr); gap: 16px; padding-top: 18px; }
  article { min-width: 0; border: 1px solid #d3dcda; background: #fff; }
  .panel-heading { min-height: 66px; display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 13px 16px; border-bottom: 1px solid #e2e8e6; }
  .panel-heading p { margin: 5px 0 0; color: #697875; font-size: 12px; }
  .metric { color: #296e63; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .viewer-frame { height: min(68vh, 660px); min-height: 440px; background: #f7faf9; position: relative; }
  .viewer-frame :global(.msp-plugin) { height: 100%; }
  .viewer-frame :global(.msp-layout-standard) { border: 0; }
  .hint { margin: 0; padding: 8px 16px; border-top: 1px solid #e2e8e6; color: #6e7b78; font-size: 12px; }
  .molecule-frame { min-height: 440px; display: grid; place-items: center; padding: 22px; background: #fff; }
  canvas { display: block; width: 100%; height: auto; max-height: 410px; object-fit: contain; }
  .compound-data { display: grid; gap: 6px; padding: 12px 16px; border-top: 1px solid #e2e8e6; color: #697875; font-size: 12px; }
  .compound-data strong { color: #20332f; font-size: 14px; font-weight: 600; }
  footer { padding-top: 14px; color: #687572; font-size: 12px; }
  .error { padding: 10px 12px; color: #8b2d2d; background: #fff1f1; }
  @media (max-width: 850px) { .spike { padding: 18px 14px; } header { align-items: start; flex-direction: column; gap: 12px; } .workspace { grid-template-columns: 1fr; } .viewer-frame { min-height: 360px; height: 56vh; } .molecule-frame { min-height: 330px; } }
</style>
