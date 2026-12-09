<script lang="ts">
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import ToolGrid from "../components/ToolGrid.svelte";
  import { ipc, type ToolCard, type ToolsView } from "../lib/ipc";

  let { tools, onstarted }: { tools: ToolsView; onstarted?: (tool: ToolCard, runId: number) => void } = $props();
</script>

<section class="tools">
  <div class="head">
    <h1>Công cụ</h1>
    <button onclick={() => ipc.toolsRefresh()}><RefreshCw size={16} /> Làm mới</button>
  </div>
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
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    font-size: 15px;
    margin: 8px 0 0;
    color: var(--muted);
  }
</style>
