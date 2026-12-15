<script lang="ts">
  import type { DriveKind, ErrorCode, RenameDiag, ToolRef } from "../lib/ipc";
  import { ipc } from "../lib/ipc";
  import { messageFor } from "../lib/messages";

  let {
    code,
    onretry,
    onlogin,
    text,
    letter,
    drive,
    tool,
    extra,
    update = false,
    rename,
  }: {
    code: ErrorCode;
    onretry: () => void;
    onlogin?: () => void;
    text?: string;
    letter?: string;
    drive?: DriveKind;
    tool?: ToolRef;
    extra?: { label: string; onclick: () => void };
    update?: boolean;
    rename?: RenameDiag;
  } = $props();

  let copied = $state(false);
  const msg = $derived(messageFor(code, letter));

  async function copy() {
    try {
      await ipc.diagnosticsCopy(code, drive ?? null, tool ?? null, false, null, update, rename ?? null);
      copied = true;
    } catch {
      copied = false;
    }
  }
</script>

{#if msg}
  <div class="error-panel" role="alert">
    <p class="text">{text ?? msg.text}</p>
    <div class="actions">
      {#if msg.primary === "login" && onlogin}
        <button type="button" class="primary" onclick={onlogin}>Đăng nhập</button>
        <button type="button" onclick={onretry}>Thử lại</button>
        <button type="button" class="link" onclick={copy}>Copy thông tin gửi admin</button>
      {:else if msg.primary === "copy"}
        <button type="button" class="primary" onclick={copy}>Copy thông tin gửi admin</button>
        <button type="button" onclick={onretry}>Thử lại</button>
      {:else}
        <button type="button" class="primary" onclick={onretry}>Thử lại</button>
        <button type="button" class="link" onclick={copy}>Copy thông tin gửi admin</button>
      {/if}
      {#if extra}<button type="button" onclick={extra.onclick}>{extra.label}</button>{/if}
      {#if copied}<span class="muted">Đã copy</span>{/if}
    </div>
  </div>
{/if}

<style>
  .error-panel {
    border-left: 4px solid var(--err);
    background: var(--err-bg);
    padding: 12px 16px;
    border-radius: var(--radius);
    margin: 12px 0;
  }
  .text {
    margin: 0;
    font-weight: 600;
  }
  .actions {
    margin-top: 12px;
  }
</style>
