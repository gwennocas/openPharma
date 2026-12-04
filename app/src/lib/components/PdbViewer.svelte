<script lang="ts">
  let { pdbId, ligandId, locale }: { pdbId: string; ligandId?: string; locale: "pt-BR" | "en" } = $props();
  let host: HTMLDivElement;
  let status = $state("");
  let error = $state("");

  $effect(() => {
    const selectedPdb = pdbId;
    const selectedLigand = ligandId;
    let disposed = false;
    let viewer: import("molstar/lib/apps/viewer/app").Viewer | undefined;
    status = locale === "en" ? "Loading Mol*…" : "Carregando Mol*…";
    error = "";
    void (async () => {
      try {
        const { Viewer } = await import("molstar/lib/apps/viewer/app");
        await import("molstar/build/viewer/molstar.css");
        if (disposed) return;
        viewer = await Viewer.create(host, {
          layoutIsExpanded: false, layoutShowControls: true, layoutShowSequence: false,
          layoutShowLog: false, layoutShowLeftPanel: false, viewportShowExpand: false,
          viewportShowSelectionMode: false, viewportShowAnimation: false,
        });
        if (disposed) {
          viewer.dispose();
          return;
        }
        await viewer.loadPdb(selectedPdb.toLowerCase());
        if (selectedLigand) {
          const { MolScriptBuilder: MS } = await import("molstar/lib/mol-script/language/builder");
          const { StructureSelectionQuery } = await import("molstar/lib/mol-plugin-state/helpers/structure-selection-query");
          const selection = StructureSelectionQuery(`PDB ligand ${selectedLigand}`, MS.struct.generator.atomGroups({
            "residue-test": MS.core.rel.eq([MS.ammp("label_comp_id"), selectedLigand]),
          }), { description: "Deposited PDB ligand component selected for this calculated binding site." });
          await viewer.plugin.managers.structure.component.add({
            selection, representation: "ball-and-stick",
            options: { checkExisting: true, label: `PDB ligand ${selectedLigand}` },
          });
        }
        if (!disposed) status = "";
      } catch (reason) {
        if (!disposed) {
          error = reason instanceof Error ? reason.message : String(reason);
          status = "";
        }
      }
    })();
    return () => {
      disposed = true;
      viewer?.dispose();
    };
  });
</script>

<div class="viewer-wrap" bind:this={host}>
  {#if status}<p class="viewer-status" role="status">{status}</p>{/if}
  {#if error}<p class="viewer-error" role="alert">{locale === "en" ? "Mol* could not render this structure on this graphics setup" : "O Mol* não conseguiu exibir esta estrutura neste sistema gráfico"}: {error}</p>{/if}
</div>

<style>
  .viewer-wrap{position:relative;width:100%;height:380px;min-height:280px;background:var(--canvas);border:1px solid var(--border)}
  .viewer-status,.viewer-error{position:absolute;z-index:1;left:10px;top:8px;padding:4px 7px;background:var(--surface);color:var(--text-muted);font-size:12px}
  .viewer-error{color:var(--warning)}
</style>
