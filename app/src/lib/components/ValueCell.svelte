<script lang="ts">
  let {
    value, unit = null, qualifier = null, lowerBound = null, upperBound = null, missingLabel = "Not reported",
  }: {
    value: string | number | null; unit?: string | null; qualifier?: string | null;
    lowerBound?: string | null; upperBound?: string | null; missingLabel?: string;
  } = $props();
  const isMissing = $derived(value === null && lowerBound === null && upperBound === null);
</script>

{#if isMissing}
  <span class="missing-value" data-testid="missing-value" aria-label={missingLabel}>{missingLabel}</span>
{:else if qualifier === "interval"}
  <span class="value-cell" data-testid="observed-value"><span>{lowerBound ?? "?"}</span><span aria-hidden="true">–</span><span>{upperBound ?? "?"}</span>{#if unit}<span>{unit}</span>{/if}</span>
{:else}
  <span class="value-cell" data-testid="observed-value">{#if qualifier}<span class="value-qualifier">{qualifier}</span>{/if}<span>{value}</span>{#if unit}<span>{unit}</span>{/if}</span>
{/if}
