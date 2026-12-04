<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";

  type SourceCredit = { name: string; version: string; license: string; url: string | null; source_records?: number; observations?: number };
  type DataStatus = { dataset_version?: string | null; schema_version?: number | null; database_content_sha256?: string | null; database_file_sha256?: string | null; sources?: SourceCredit[] };
  type DependencyLicense = { ecosystem: "Rust" | "JavaScript"; name: string; version: string; license: string | null; homepage?: string | null };
  import dependencyCredits from "$lib/third-party-licenses.json";

  let data = $state<DataStatus | null>(null);
  let error = $state("");
  let message = $state("");
  let busy = $state(false);
  const dependencies = dependencyCredits as DependencyLicense[];

  onMount(() => { void loadDataStatus(); });
  async function loadDataStatus() {
    try { data = await invoke<DataStatus>("get_data_status"); error = ""; }
    catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
  }
  async function installDataPackage() {
    const selection = await open({ title: "Install an openPharma data package", multiple: false, directory: false, filters: [{ name: "openPharma data package", extensions: ["opdata"] }] });
    if (typeof selection !== "string") return;
    busy = true; error = ""; message = "";
    try {
      const version = await invoke<string>("install_data_package", { packagePath: selection });
      message = `Data package ${version} passed its SHA-256 and SQLite checks. Restart openPharma to use it.`;
      await loadDataStatus();
    } catch (cause) { error = cause instanceof Error ? cause.message : String(cause); }
    finally { busy = false; }
  }
</script>

<svelte:head><title>Credits and licenses · openPharma</title><meta name="description" content="Source attribution, dataset version and software dependency licenses." /></svelte:head>
<header><p class="page-eyebrow">About this build</p><h1 class="page-title">Credits and licenses</h1><p class="page-description">Scientific data keep their own source, version, and license. The openPharma software license does not relicense scientific data.</p></header>
{#if error}<p class="notice error" role="alert">{error}</p>{/if}
{#if message}<p class="notice success" role="status">{message}</p>{/if}
<section class="page-section panel dataset-panel">
  <div><h2 class="section-title">Installed data</h2><p>{data?.dataset_version ?? "No versioned data package is installed"}</p>
    <p class="hash">Schema {data?.schema_version ?? "—"} · Content hash <code>{data?.database_content_sha256 ?? "not available"}</code></p>
    {#if data?.database_file_sha256}<p class="hash">SQLite file SHA-256 <code>{data.database_file_sha256}</code></p>{/if}
  </div>
  <button class="toolbar-button primary" type="button" disabled={busy} onclick={installDataPackage}>{busy ? "Verifying package…" : "Install data package…"}</button>
</section>
<p class="hint">Choose a locally available <code>.opdata</code> file. The app checks its SHA-256, opens the SQLite database, checks integrity and schema, and selects it after restart. Package installation does not fetch source data or publish a data bundle.</p>
<section class="page-section"><h2 class="section-title">Included data sources</h2>
  {#if (data?.sources?.length ?? 0) === 0}<p class="panel empty">No source manifest is available for this local database.</p>{:else}
  <div class="data-table-wrap"><table class="data-table"><thead><tr><th>Source</th><th>Snapshot</th><th>License / reuse note</th><th>Records</th><th>Observations</th></tr></thead><tbody>
    {#each data?.sources ?? [] as source (`${source.name}:${source.version}`)}<tr><td>{#if source.url}<a href={source.url} target="_blank" rel="noreferrer">{source.name}</a>{:else}{source.name}{/if}</td><td>{source.version}</td><td>{source.license}</td><td>{source.source_records ?? "—"}</td><td>{source.observations ?? "—"}</td></tr>{/each}
  </tbody></table></div>
  {#if data?.sources?.some((source) => source.name === "ChEMBL" && source.version === "37")}
    <p class="hint">ChEMBL 37 data adapted for openPharma under <a href="https://creativecommons.org/licenses/by-sa/3.0/" target="_blank" rel="noreferrer">CC BY-SA 3.0</a>. See the <a href="https://doi.org/10.6019/CHEMBL.database.37" target="_blank" rel="noreferrer">source release</a> and <a href="https://doi.org/10.1093/nar/gky1075" target="_blank" rel="noreferrer">Mendez et al. (2019)</a>.</p>
  {/if}
  {/if}
</section>
<section class="page-section"><h2 class="section-title">Software dependencies</h2><p class="hint">This inventory is generated from the locked Rust and JavaScript dependency graphs used by the desktop app. Development-only JavaScript packages are not listed.</p>
  <div class="dependency-summary"><strong>{dependencies.length}</strong> packages <span>·</span> {#each [...new Set(dependencies.map((item) => item.license ?? "License not declared"))].sort() as license, i}<span>{#if i > 0}, {/if}{license}</span>{/each}</div>
  <details><summary>Show package-level dependency licenses</summary><div class="data-table-wrap dependency-table"><table class="data-table"><thead><tr><th>Package</th><th>Version</th><th>License expression</th><th>Project</th></tr></thead><tbody>{#each dependencies as dependency (`${dependency.ecosystem}:${dependency.name}:${dependency.version}`)}<tr><td>{dependency.name}<small>{dependency.ecosystem}</small></td><td>{dependency.version}</td><td>{dependency.license ?? "Not declared"}</td><td>{#if dependency.homepage}<a href={dependency.homepage} target="_blank" rel="noreferrer">Project</a>{:else}—{/if}</td></tr>{/each}</tbody></table></div></details>
</section>
<p class="software-license">openPharma application code: Apache-2.0. See the repository <a href="https://www.apache.org/licenses/LICENSE-2.0">license text</a>. Source data and third-party dependencies retain their respective terms.</p>

<style>
  header { margin-bottom: 22px; }
  .dataset-panel { display: flex; justify-content: space-between; align-items: center; gap: 20px; padding: 16px; }
  .dataset-panel p { margin: 4px 0; }
  .section-title { margin-bottom: 8px; }
  .hash { color: var(--text-muted); font-size: 12px; overflow-wrap: anywhere; }
  .notice { padding: 10px 12px; border: 1px solid var(--border); }
  .error { color: var(--warning); background: var(--warning-soft); }
  .success { color: var(--text); background: var(--accent-soft); }
  .primary { color: var(--surface); background: var(--accent); border-color: var(--accent); font-weight: 600; }
  .primary:disabled { opacity: .6; }
  .hint { color: var(--text-muted); font-size: 12px; }
  .empty { padding: 14px; }
  .dependency-summary { display: flex; flex-wrap: wrap; gap: 7px; padding: 12px; background: var(--surface-muted); border: 1px solid var(--border); font-size: 12px; }
  details { margin-top: 12px; }
  summary { cursor: pointer; color: var(--accent); }
  .dependency-table { max-height: 50vh; margin-top: 8px; }
  small { display: block; color: var(--text-muted); font-size: 11px; }
  .software-license { margin-top: 25px; color: var(--text-muted); font-size: 12px; }
  @media (max-width: 760px) { .dataset-panel { align-items: stretch; flex-direction: column; } }
</style>
