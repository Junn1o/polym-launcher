<script lang="ts">
  import { errorCode, ipc, type ErrorCode, type ToolCard as Tool } from "../lib/ipc";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import ErrorPanel from "./ErrorPanel.svelte";
  import ToolCard from "./ToolCard.svelte";

  let {
    tools,
    running,
    ready,
    onstarted,
    pinned = null,
    onpin,
  }: {
    tools: Tool[];
    running: string[];
    ready: boolean;
    onstarted?: (tool: Tool, runId: number) => void;
    pinned?: string[] | null;
    onpin?: (id: string) => void;
  } = $props();

  let confirming = $state<Tool | null>(null);
  let failed = $state<{ tool: Tool; code: ErrorCode } | null>(null);
  let busy = $state(false);

  function click(tool: Tool) {
    if (running.includes(tool.id)) confirming = tool;
    else start(tool);
  }

  async function start(tool: Tool) {
    confirming = null;
    failed = null;
    busy = true;
    try {
      onstarted?.(tool, await ipc.toolRun(tool.id));
    } catch (e) {
      failed = { tool, code: errorCode(e) };
    } finally {
      busy = false;
    }
  }
</script>

{#if failed}
  {@const f = failed}
  <ErrorPanel code={f.code} onretry={() => start(f.tool)} />
{/if}
<div class="grid">
  {#each tools as tool (tool.id)}
    <ToolCard
      {tool}
      running={running.includes(tool.id)}
      disabled={!ready || busy}
      onrun={() => click(tool)}
      pinned={!!pinned?.includes(tool.id)}
      onpin={onpin ? () => onpin(tool.id) : null}
    />
  {/each}
</div>
{#if confirming}
  {@const t = confirming}
  <ConfirmDialog
    text="Công cụ đang chạy. Chạy thêm một lần nữa?"
    confirmLabel="Chạy thêm"
    cancelLabel="Thôi"
    busy={false}
    onconfirm={() => start(t)}
    oncancel={() => (confirming = null)}
  />
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 8px;
  }
</style>
