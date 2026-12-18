<script lang="ts">
  import ArrowDownLeft from "@lucide/svelte/icons/arrow-down-left";
  import ArrowUpRight from "@lucide/svelte/icons/arrow-up-right";
  import { errorCode, ipc, type TransferView } from "../lib/ipc";
  import { messageFor } from "../lib/messages";
  import { formatBytes, formatEta, formatRate, STATE_TEXT } from "../lib/transfers";

  let { t, oninbox }: { t: TransferView; oninbox?: () => void } = $props();

  let actionError = $state("");
  const pct = (done: number, total: number) => (total === 0 ? 100 : Math.min(100, Math.round((done * 100) / total)));
  const name = $derived(t.user_name || t.peer_name);
  const sending = $derived(t.direction === "Send");
  const running = $derived(["Preparing", "WaitingAccept", "Sending", "Receiving", "Reconnecting", "Copying"].includes(t.state));
  const finished = $derived(["Done", "Declined", "TimedOut", "Cancelled", "Failed"].includes(t.state));
  const status = $derived.by(() => {
    if (t.state === "Done" && sending) return t.via === "Inbox" ? `Đã gửi vào hộp thư của ${name}` : "Đã gửi xong";
    if (t.state === "Done") return `Đã nhận ${t.files.filter((f) => f.state === "Done").length} file từ ${name}`;
    if (t.state === "Cancelled" && !sending) return `${name} đã huỷ`;
    if (t.state === "Failed" && t.error) return messageFor(t.error.code, undefined, undefined, { name })?.text ?? "";
    return STATE_TEXT[t.state].replaceAll("{N}", name);
  });
  const unreachable = $derived(t.error?.code === "P2P_UNREACHABLE" || t.error?.code === "P2P_NOT_RECEIVING");

  async function act(f: () => Promise<unknown>) {
    actionError = "";
    try {
      await f();
    } catch (e) {
      actionError = messageFor(errorCode(e), undefined, undefined, { name })?.text ?? "";
    }
  }

  function fileError(i: number): string {
    const f = t.files[i];
    return f.error ? (messageFor(f.error.code, undefined, undefined, { name, file: f.name })?.text ?? "") : "";
  }
</script>

<article class="card" class:failed={t.state === "Failed"}>
  <header>
    {#if sending}<ArrowUpRight size={18} />{:else}<ArrowDownLeft size={18} />{/if}
    <strong>{sending ? `Gửi cho ${name}` : `Nhận từ ${name}`}</strong>
    <span class="muted">{t.files.length} file · {formatBytes(t.total)}</span>
  </header>
  <p class="status" role="status">{status}</p>
  {#if running || t.state === "Interrupted"}
    <progress max="100" value={pct(t.done, t.total)} aria-label="Tiến trình"></progress>
    <p class="muted small">
      {formatBytes(t.done)} / {formatBytes(t.total)}
      {#if t.rate > 0}· {formatRate(t.rate)} · {formatEta(t.eta)}{/if}
    </p>
  {/if}
  <ul>
    {#each t.files as f, i (i)}
      <li>
        <span class="name">{f.name}</span>
        {#if f.state === "Transferring"}
          <progress max="100" value={pct(f.done, f.size)} aria-label={f.name}></progress>
        {:else if f.state === "Done"}
          <span class="ok">Xong</span>
        {:else if f.state === "Failed"}
          <span class="err">{fileError(i)}</span>
          {#if sending && f.error && ["P2P_HASH_MISMATCH", "P2P_FILE_CHANGED", "P2P_FILE_READ"].includes(f.error.code)}
            <button class="link" onclick={() => act(() => ipc.transferRetryFile(t.id, i))}>Gửi lại file này</button>
          {/if}
        {/if}
      </li>
    {/each}
  </ul>
  <div class="actions">
    {#if sending && running}
      <button onclick={() => act(() => ipc.transferCancel(t.id))}>Huỷ</button>
    {/if}
    {#if sending && t.state === "Interrupted"}
      <button class="primary" onclick={() => act(() => ipc.transferResume(t.id))}>Gửi tiếp</button>
    {/if}
    {#if sending && unreachable && oninbox}
      <button class:primary={t.state !== "Interrupted"} onclick={oninbox}>Gửi vào hộp thư</button>
    {/if}
    {#if t.folder && t.state === "Done" && !sending}
      <button class="primary" onclick={() => act(() => ipc.revealPath(t.folder!))}>Mở thư mục</button>
    {/if}
    {#if finished || (!sending && t.state === "Interrupted")}
      <button class="link" onclick={() => ipc.transferDismiss(t.id)}>Đóng</button>
    {/if}
    {#if t.state === "Failed" && t.error}
      <button class="link" onclick={() => ipc.diagnosticsCopy(t.error!.code, null, null, false, t.id)}>
        Copy thông tin gửi admin
      </button>
    {/if}
  </div>
  {#if actionError}<p class="err small" role="alert">{actionError}</p>{/if}
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .failed .status {
    color: var(--err);
    font-weight: 600;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  header .muted {
    margin-left: auto;
  }
  .status {
    margin: 0;
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
  }
  li progress {
    width: 120px;
  }
  .name {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .ok {
    color: var(--ok);
  }
  .err {
    color: var(--err);
  }
  .small {
    font-size: 13px;
    margin: 0;
  }
</style>
