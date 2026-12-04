<script lang="ts">
  let { href, label, source }: { href: string; label: string; source?: string } = $props();
</script>

<a class="source-link" href={href} target="_blank" rel="noreferrer" aria-label={source ? `${source}: ${label}` : label}>{label}</a>
