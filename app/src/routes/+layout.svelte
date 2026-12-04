<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { SearchResult } from "$lib/types/SearchResult";
  import { preferences } from "$lib/preferences.svelte";
  import "../app.css";

  let { children }: { children: Snippet } = $props();
  let searchField: HTMLInputElement;
  let searchQuery = $state("");
  let searchResults = $state<SearchResult[]>([]);
  let searchError = $state("");
  let searchFocused = $state(false);
  let maximized = $state(false);
  const appWindow = getCurrentWindow();
  const text = $derived(preferences.locale === "en" ? {
    workspace: "Scientific workspace", home: "Overview", compare: "Compare drugs", interactions: "Check interactions", signaling: "Signaling pathways", literature: "Literature", advanced: "Advanced search", credits: "Credits and licenses", components: "Component catalog", spike: "Shell spike",
    theme: "Theme", language: "Language", search: "Search compounds, targets, IDs…", group: "Workspace", development: "Development",
    toggleTheme: "Switch to dark theme", toggleLight: "Switch to light theme", toggleLanguage: "Change language to Brazilian Portuguese",
    minimize: "Minimize window", maximize: "Maximize window", restore: "Restore window", close: "Close window",
  } : {
    workspace: "Ambiente científico", home: "Visão geral", compare: "Comparar fármacos", interactions: "Verificar interações", signaling: "Vias de sinalização", literature: "Literatura", advanced: "Busca avançada", credits: "Créditos e licenças", components: "Catálogo de componentes", spike: "Teste do shell",
    theme: "Tema", language: "Idioma", search: "Buscar compostos, alvos, IDs…", group: "Espaço de trabalho", development: "Desenvolvimento",
    toggleTheme: "Mudar para o tema escuro", toggleLight: "Mudar para o tema claro", toggleLanguage: "Mudar o idioma para inglês",
    minimize: "Minimizar janela", maximize: "Maximizar janela", restore: "Restaurar janela", close: "Fechar janela",
  });

  function applyPreferences() {
    document.documentElement.dataset.theme = preferences.theme;
    document.documentElement.lang = preferences.locale;
    localStorage.setItem("openpharma-theme", preferences.theme);
    localStorage.setItem("openpharma-locale", preferences.locale);
  }
  function toggleTheme() { preferences.theme = preferences.theme === "light" ? "dark" : "light"; applyPreferences(); }
  function toggleLocale() { preferences.locale = preferences.locale === "en" ? "pt-BR" : "en"; applyPreferences(); }
  async function toggleMaximized() {
    await appWindow.toggleMaximize();
    maximized = await appWindow.isMaximized();
  }
  function handleShortcut(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") { event.preventDefault(); searchField?.focus(); }
    if (event.key === "Escape" && document.activeElement === searchField) { searchField.blur(); searchFocused = false; }
  }
  function matchLabel(result: SearchResult): string {
    const en: Record<SearchResult["matchKind"], string> = {
      exactIdentifier: "Exact ID", exactGeneIdentifier: "Exact gene ID", exactGeneSymbol: "Exact gene symbol",
      exactPreferredName: "Exact name", exactSynonym: "Exact synonym", prefixIdentifier: "ID prefix",
      prefixGeneIdentifier: "Gene ID prefix", prefixGeneSymbol: "Gene prefix", prefixPreferredName: "Name prefix", prefixSynonym: "Synonym prefix",
    };
    const pt: Record<SearchResult["matchKind"], string> = {
      exactIdentifier: "ID exato", exactGeneIdentifier: "ID gênico exato", exactGeneSymbol: "Símbolo gênico exato",
      exactPreferredName: "Nome exato", exactSynonym: "Sinônimo exato", prefixIdentifier: "Prefixo de ID",
      prefixGeneIdentifier: "Prefixo de ID gênico", prefixGeneSymbol: "Prefixo de gene", prefixPreferredName: "Prefixo de nome", prefixSynonym: "Prefixo de sinônimo",
    };
    return (preferences.locale === "en" ? en : pt)[result.matchKind];
  }
  function closeSearch() { searchFocused = false; searchField?.blur(); }
  function handleSearchKeydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown" && searchResults.length > 0) {
      event.preventDefault();
      document.querySelector<HTMLAnchorElement>(".search-result")?.focus();
    }
    if (event.key === "Enter" && searchResults.length > 0) {
      event.preventDefault();
      document.querySelector<HTMLAnchorElement>(".search-result")?.click();
    }
  }
  $effect(() => {
    const query = searchQuery.trim();
    let active = true;
    if (!query) { searchResults = []; searchError = ""; return; }
    const timer = window.setTimeout(() => {
      void invoke<SearchResult[]>("search_records", { query }).then((results) => {
        if (active) { searchResults = results; searchError = ""; }
      }).catch((error: unknown) => {
        if (active) { searchResults = []; searchError = String(error); }
      });
    }, 140);
    return () => { active = false; window.clearTimeout(timer); };
  });
  onMount(() => {
    const savedTheme = localStorage.getItem("openpharma-theme");
    const savedLocale = localStorage.getItem("openpharma-locale");
    if (savedTheme === "light" || savedTheme === "dark") preferences.theme = savedTheme;
    if (savedLocale === "en" || savedLocale === "pt-BR") preferences.locale = savedLocale;
    applyPreferences();
    void appWindow.isMaximized().then((value) => maximized = value);
    let unlistenResize: (() => void) | undefined;
    void appWindow.onResized(() => { void appWindow.isMaximized().then((value) => maximized = value); })
      .then((unlisten) => unlistenResize = unlisten);
    window.addEventListener("keydown", handleShortcut);
    return () => { window.removeEventListener("keydown", handleShortcut); unlistenResize?.(); };
  });
</script>

<svelte:head><title>openPharma · {text.workspace}</title><meta name="description" content="A local scientific pharmacology workspace." /></svelte:head>

<div class="app-shell">
  <header class="topbar">
    <a class="brand" href="/" aria-label="openPharma home"><span class="brand-mark" aria-hidden="true">oP</span>openPharma</a>
    <div class="search-container">
      <label class="global-search"><span class="visually-hidden">{text.search}</span><input bind:this={searchField} bind:value={searchQuery} type="search" role="combobox" aria-autocomplete="list" placeholder={text.search} aria-keyshortcuts="Control+K Meta+K" aria-expanded={searchFocused && searchQuery.trim().length > 0} aria-controls="search-results" onfocus={() => searchFocused = true} onblur={() => window.setTimeout(() => searchFocused = false, 180)} onkeydown={handleSearchKeydown} /><span class="shortcut-hint" aria-hidden="true">Ctrl K</span></label>
      {#if searchFocused && searchQuery.trim().length > 0}
        <div class="search-results panel" id="search-results" role="listbox" aria-label={text.search}>
          {#if searchError}<p class="search-empty" role="alert">{searchError}</p>
          {:else if searchResults.length === 0}<p class="search-empty">{preferences.locale === "en" ? "No matching records" : "Nenhum registro encontrado"}</p>
          {:else}
            {#each [{ type: "compound", title: preferences.locale === "en" ? "Compounds" : "Compostos", items: searchResults.filter((result) => result.entityType === "compound") }, { type: "target", title: preferences.locale === "en" ? "Targets" : "Alvos", items: searchResults.filter((result) => result.entityType === "target") }] as group (group.type)}
              {#if group.items.length > 0}
                <p class="search-group-title">{group.title}</p>
                {#each group.items as result (`${result.entityType}:${result.id}`)}
                  <a class="search-result" role="option" aria-selected="false" href={`/${result.entityType === "compound" ? "compound" : "target"}/${encodeURIComponent(result.id)}`} onclick={closeSearch}>
                    <span class="search-result-name">{result.name}</span><span class="search-result-meta"><span class="mono">{result.id}</span><span>{matchLabel(result)}</span></span>
                  </a>
                {/each}
              {/if}
            {/each}
          {/if}
        </div>
      {/if}
    </div>
    <div class="window-drag-region" data-tauri-drag-region aria-hidden="true"></div>
    <div class="top-actions">
      <button class="toolbar-button" type="button" onclick={toggleTheme} aria-label={preferences.theme === "light" ? text.toggleTheme : text.toggleLight} title={text.theme}>{preferences.theme === "light" ? "☾" : "☼"}</button>
      <button class="toolbar-button" type="button" onclick={toggleLocale} aria-label={text.toggleLanguage} title={text.language}>{preferences.locale === "en" ? "EN" : "PT"}</button>
      <div class="window-controls" aria-label={preferences.locale === "en" ? "Window controls" : "Controles da janela"}>
        <button class="window-control" type="button" onclick={() => void appWindow.minimize()} aria-label={text.minimize} title={text.minimize}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 8h10" /></svg>
        </button>
        <button class="window-control" type="button" onclick={toggleMaximized} aria-label={maximized ? text.restore : text.maximize} title={maximized ? text.restore : text.maximize}>
          {#if maximized}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5.5 3.5h7v7h-2M3.5 5.5v7h7v-7z" /></svg>
          {:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 3.5h9v9h-9z" /></svg>{/if}
        </button>
        <button class="window-control window-control--close" type="button" onclick={() => void appWindow.close()} aria-label={text.close} title={text.close}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="m4 4 8 8m0-8-8 8" /></svg>
        </button>
      </div>
    </div>
  </header>
  <div class="app-body">
    <aside class="sidebar">
      <p class="sidebar-label">{text.group}</p>
      <nav class="nav-list" aria-label={text.group}>
        <a class="nav-link" href="/" aria-current={page.url.pathname === "/" ? "page" : undefined}>{text.home}</a>
        <a class="nav-link" href="/compare" aria-current={page.url.pathname.startsWith("/compare") ? "page" : undefined}>{text.compare}</a>
        <a class="nav-link" href="/interactions" aria-current={page.url.pathname.startsWith("/interactions") ? "page" : undefined}>{text.interactions}</a>
        <a class="nav-link" href="/pathways" aria-current={page.url.pathname.startsWith("/pathways") ? "page" : undefined}>{text.signaling}</a>
        <a class="nav-link" href="/literature" aria-current={page.url.pathname.startsWith("/literature") ? "page" : undefined}>{text.literature}</a>
        <a class="nav-link" href="/advanced-search" aria-current={page.url.pathname.startsWith("/advanced-search") ? "page" : undefined}>{text.advanced}</a>
        <a class="nav-link" href="/credits" aria-current={page.url.pathname.startsWith("/credits") ? "page" : undefined}>{text.credits}</a>
      </nav>
      {#if import.meta.env.DEV}
      <p class="sidebar-label nav-secondary">{text.development}</p>
      <nav class="nav-list nav-links-secondary" aria-label={text.development}>
        <a class="nav-link" href="/dev/components" aria-current={page.url.pathname.startsWith("/dev/components") ? "page" : undefined}>{text.components}</a>
        <a class="nav-link" href="/dev/shell-spike" aria-current={page.url.pathname.startsWith("/dev/shell-spike") ? "page" : undefined}>{text.spike}</a>
      </nav>
      {/if}
    </aside>
    <main class="content">{@render children()}</main>
  </div>
</div>

<style>
  .visually-hidden { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }
</style>
