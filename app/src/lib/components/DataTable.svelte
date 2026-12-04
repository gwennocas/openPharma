<script lang="ts">
  let { columns, rows, caption }: { columns: string[]; rows: string[][]; caption: string } = $props();
</script>

<div class="data-table-wrap">
  <table class="data-table">
    <caption class="visually-hidden">{caption}</caption>
    <thead><tr>{#each columns as column}<th scope="col">{column}</th>{/each}</tr></thead>
    <tbody>{#each rows as row}<tr>{#each row as value}<td>{value}</td>{/each}</tr>{/each}</tbody>
  </table>
</div>

<style>
  .visually-hidden { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }
</style>
