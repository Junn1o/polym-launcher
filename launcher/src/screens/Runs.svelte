<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import { tick } from "svelte";
  import { errorCode, ipc, type ErrorCode, type RunView } from "../lib/ipc";
  import { messageFor } from "../lib/messages";
  import { closeRun, isLive, logs, runs } from "../lib/runs.svelte";

  let { selected = $bindable() }: { selected: number | null } = $props();

  const tabs = $derived(runs.list.filter((r) => r.console));
  const run = $derived(tabs.find((r) => r.id === selected) ?? tabs.at(-1) ?? null);
  const lines = $derived(run ? (logs.get(run.id) ?? []) : []);

  let box = $state<HTMLPreElement | null>(null);
  let stick = true;
  let copied = $state<"log" | "admin" | null>(null);
  let retryError = $state<ErrorCode | null>(null);

  function onscroll() {
    if (box) stick = box.scrollTop + box.clientHeight >= box.scrollHeight - 4;
  }

  $effect(() => {
    void lines;
    if (stick) tick().then(() => box && (box.scrollTop = box.scrollHeight));
  });

  function ending(r: RunView): string {
    if (r.state === "succeeded") return "Hoàn tất";
    if (r.state === "stopped") return "Đã dừng";
    if (r.state === "start_failed") return messageFor(r.error?.code ?? "TOOL_START_FAILED", undefined, r.tool_name)?.text ?? "";
    return `Kết thúc với lỗi (mã ${r.exit_code ?? "?"})`;
  }

  async function copyLog(r: RunView) {
    const text = (logs.get(r.id) ?? []).map((l) => l.text).join("\n");
    await navigator.clipboard.writeText(text);
    copied = "log";
  }

  async function copyAdmin(r: RunView) {
    await ipc.diagnosticsCopy("TOOL_FAILED", null, { id: r.tool_id, run_id: r.id });
    copied = "admin";
  }

  async function retry(r: RunView) {
    retryError = null;
    try {
      selected = await ipc.toolRun(r.tool_id);
    } catch (e) {
      retryError = errorCode(e);
    }
  }

  function close(r: RunView) {
    closeRun(r.id);
    if (selected === r.id) selected = null;
  }
</script>

<section class="runs">
  <div class="tabs" role="tablist">
    {#each tabs as t (t.id)}
      <div class="tab" class:active={t.id === run?.id} class:live={isLive(t)} class:bad={t.state === "failed" || t.state === "start_failed"}>
        <button role="tab" aria-selected={t.id === run?.id} onclick={() => ((selected = t.id), (copied = null))}>
          {#if isLive(t)}<span class="mark" aria-hidden="true">●</span><span class="sr-only">Đang chạy:</span>
          {:else if t.state === "failed" || t.state === "start_failed"}<span class="mark" aria-hidden="true">✕</span><span class="sr-only">Lỗi:</span>{/if}
          {t.tool_name}
        </button>
        {#if !isLive(t)}
          <button class="x" aria-label="Đóng" title="Đóng" onclick={() => close(t)}><X size={14} /></button>
        {/if}
      </div>
    {/each}
  </div>

  {#if run}
    <pre class="log" bind:this={box} {onscroll}>{#each lines as l, i (i)}<span class:err={l.stream === "err"}>{l.text}
</span>{/each}{#if !isLive(run)}<span class="end">{ending(run)}</span>{/if}</pre>
    <div class="actions">
      {#if isLive(run)}
        <button class="primary" onclick={() => ipc.toolStop(run.id)}>Dừng</button>
      {:else}
        {#if run.state === "failed"}
          <button class="primary" onclick={() => retry(run)}>Thử lại</button>
          <button onclick={() => copyAdmin(run)}>Copy thông tin gửi admin</button>
        {/if}
        <button onclick={() => close(run)}>Đóng</button>
      {/if}
      <button onclick={() => copyLog(run)}>Copy log</button>
      {#if copied}<span class="muted">Đã copy</span>{/if}
      {#if retryError}<span class="muted">{messageFor(retryError, undefined, run.tool_name)?.text}</span>{/if}
    </div>
  {/if}
</section>

<style>
  .runs {
    display: flex;
    flex-direction: column;
    gap: 8px;
    height: calc(100vh - 49px - 48px);
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    border-bottom: 1px solid var(--border);
  }
  .tab {
    display: flex;
    align-items: center;
    border: 1px solid var(--border);
    border-bottom: none;
    border-radius: 6px 6px 0 0;
    background: var(--neutral-bg);
  }
  .tab.active {
    background: var(--panel);
    border-color: var(--accent);
  }
  .tab button {
    border: none;
    background: none;
    padding: 4px 10px;
  }
  .mark {
    margin-right: 4px;
  }
  .tab.live .mark {
    color: var(--ok);
  }
  .tab.bad .mark {
    color: var(--err);
    font-weight: 700;
  }
  .tab .x {
    padding: 4px 8px;
    min-width: 28px;
    display: inline-flex;
    justify-content: center;
  }
  .log {
    flex: 1;
    margin: 0;
    padding: 8px 10px;
    overflow: auto;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 6px;
    font-family: Consolas, "Cascadia Mono", monospace;
    font-size: 13px;
    white-space: pre-wrap;
    word-break: break-all;
  }
  .err {
    color: var(--err);
  }
  .end {
    display: block;
    margin-top: 6px;
    color: var(--muted);
    font-style: italic;
  }
  .actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }
</style>
