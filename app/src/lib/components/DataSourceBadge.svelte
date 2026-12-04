<script lang="ts">
  export type SourceKind = "experimental" | "clinical" | "inVitro" | "inVivo" | "computational" | "predicted" | "regulatory" | "hypothesis" | "applicationCalculated";
  let { kind, label }: { kind: SourceKind; label?: string } = $props();
  const labels: Record<SourceKind, string> = {
    experimental: "Experimental", clinical: "Clinical", inVitro: "In vitro", inVivo: "In vivo",
    computational: "Computational", predicted: "Predicted", regulatory: "Regulatory",
    hypothesis: "Hypothesis", applicationCalculated: "Calculated by app",
  };
  const className = $derived(kind.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`));
</script>

<span class={`source-badge source-badge--${className}`} data-source-kind={kind}>{label ?? labels[kind]}</span>
