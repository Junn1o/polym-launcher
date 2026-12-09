<script lang="ts">
  import ToolGrid from "../components/ToolGrid.svelte";
  import type { ToolCard, ToolsView } from "../lib/ipc";

  let { tools, onstarted }: { tools: ToolsView; onstarted?: (tool: ToolCard, runId: number) => void } = $props();
</script>

<section class="tools">
  <h1>Công cụ</h1>
  {#each tools.categories as cat (cat.id)}
    <h2>{cat.name}</h2>
    <ToolGrid tools={cat.tools} running={tools.running} ready={tools.drive_ready} {onstarted} />
  {/each}
</section>

<style>
  .tools {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  h2 {
    font-size: 15px;
    margin: 8px 0 0;
    color: var(--muted);
  }
</style>
