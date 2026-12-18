<script lang="ts">
  import RefreshButton from "../components/RefreshButton.svelte";
  import { pinnedIds, togglePin } from "../lib/pins.svelte";
  import ToolGrid from "../components/ToolGrid.svelte";
  import { ipc, type ToolCard, type ToolsView } from "../lib/ipc";
  import { filterTools } from "../lib/search";

  let { tools, onstarted }: { tools: ToolsView; onstarted?: (tool: ToolCard, runId: number) => void } = $props();
  let query = $state("");
  let copied = $state(false);
  const empty = $derived(tools.categories.length === 0);

  async function copy() {
    await ipc.diagnosticsCopy("TOOL_CONFIG", null, null, true);
    copied = true;
  }
  const found = $derived(query.trim() ? filterTools(tools.categories, query) : null);
</script>

<section class="tools">
  <div class="head">
    <h1>Công cụ</h1>
    <RefreshButton run={() => ipc.toolsRefresh()} />
  </div>
  {#if tools.config_error}
    <div class="banner" role="status">
      {#if tools.config_error.unsupported_schema}
        Cấu hình công cụ dùng phiên bản không được hỗ trợ
      {:else}
        Cấu hình công cụ có lỗi (dòng {tools.config_error.lines.join(", ")})
      {/if}
      <span class="banner-actions">
        <RefreshButton run={() => ipc.toolsRefresh()} />
        <button onclick={copy}>Copy thông tin gửi admin</button>
        {#if copied}<span class="muted">Đã copy</span>{/if}
      </span>
    </div>
  {/if}
  {#if !tools.drive_ready && !empty}
    <p class="muted">Ổ công cụ chưa sẵn sàng</p>
  {/if}
  {#if empty}
    <p class="muted">Chưa có công cụ nào. Hãy báo admin</p>
  {:else}
  <input type="search" placeholder="Tìm công cụ…" aria-label="Tìm công cụ" bind:value={query} />
  {#if found}
    {#if found.length > 0}
      <ToolGrid tools={found} running={tools.running} ready={tools.drive_ready} {onstarted} pinned={pinnedIds(tools)} onpin={(id) => togglePin(tools, id)} />
    {:else}
      <p class="muted">Không tìm thấy công cụ nào</p>
    {/if}
  {:else}
    {#each tools.categories as cat (cat.id)}
      <h2>{cat.name} <span class="count">{cat.tools.length}</span></h2>
      <ToolGrid tools={cat.tools} running={tools.running} ready={tools.drive_ready} {onstarted} pinned={pinnedIds(tools)} onpin={(id) => togglePin(tools, id)} />
    {/each}
  {/if}
  {/if}
</section>

<style>
  .tools {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border-left: 4px solid var(--warn);
    background: var(--warn-bg);
  }
  .banner-actions {
    display: flex;
    gap: 8px;
    margin-left: auto;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 15px;
    font-weight: 650;
    margin: 10px 0 0;
  }
  .count {
    min-width: 22px;
    padding: 0 7px;
    border-radius: 999px;
    font-size: 12px;
    line-height: 20px;
    text-align: center;
    color: var(--muted);
    background: color-mix(in srgb, var(--text) 8%, transparent);
  }
</style>
