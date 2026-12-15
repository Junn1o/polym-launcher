<script lang="ts">
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import X from "@lucide/svelte/icons/x";
  import { onMount } from "svelte";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import PeerList from "../components/PeerList.svelte";
  import TransferCard from "../components/TransferCard.svelte";
  import { errorCode, ipc, type DirectoryView, type ErrorCode, type HistoryEntry, type TransfersView } from "../lib/ipc";
  import { messageFor } from "../lib/messages";
  import { formatLocal } from "../lib/time";
  import { formatBytes, HISTORY_TEXT, type Target } from "../lib/transfers";

  let { view }: { view: TransfersView } = $props();

  const FOLDER_TEXT = "Hãy nén thư mục thành file .zip rồi gửi";
  let directory = $state<DirectoryView>({ peers: [], others: [], share_ready: false });
  let loading = $state(false);
  let dirFailed = $state(false);
  let target = $state<Target | null>(null);
  let files = $state<{ path: string; name: string; size: number }[]>([]);
  let note = $state("");
  let error = $state<{ code: ErrorCode; text: string; retry: () => void } | null>(null);
  let busy = $state(false);
  let dragging = $state(false);
  let tab = $state<"active" | "history">("active");
  let history = $state<HistoryEntry[]>([]);
  let gone = $state<string | null>(null);

  async function showHistory() {
    tab = "history";
    history = await ipc.transferHistory();
  }

  async function reveal(e: HistoryEntry) {
    gone = null;
    const path = e.files.find((f) => f.saved_as)?.saved_as ?? e.folder;
    if (!path) return;
    try {
      await ipc.revealPath(path);
    } catch (err) {
      gone = e.id;
      show(errorCode(err), () => reveal(e));
    }
  }

  const total = $derived(files.reduce((n, f) => n + f.size, 0));
  const name = $derived(target?.kind === "peer" ? target.peer.user_name || target.peer.email : (target?.user.name ?? ""));
  const direct = $derived(target?.kind === "peer" && target.peer.receiving);
  const mailTo = $derived(target?.kind === "peer" ? target.peer.user_id : (target?.user.user_id ?? ""));

  async function load() {
    loading = true;
    try {
      directory = await ipc.transferDirectory();
      dirFailed = false;
      if (target?.kind === "peer") {
        const id = target.peer.peer_id;
        const fresh = directory.peers.find((p) => p.peer_id === id);
        if (fresh) target = { kind: "peer", peer: fresh };
      }
    } catch (e) {
      dirFailed = true;
      show(errorCode(e));
    } finally {
      loading = false;
    }
  }

  function show(code: ErrorCode, retry: () => void = load) {
    error = { code, text: messageFor(code, undefined, undefined, { name })?.text ?? "", retry };
  }

  function add(picked: { files: { path: string; name: string; size: number }[]; folders: string[] }) {
    note = picked.folders.length > 0 ? FOLDER_TEXT : "";
    const known = new Set(files.map((f) => f.path));
    files = [...files, ...picked.files.filter((f) => !known.has(f.path))];
  }

  async function send() {
    if (target?.kind !== "peer" || files.length === 0) return;
    busy = true;
    error = null;
    try {
      await ipc.transferSend(target.peer.peer_id, files.map((f) => f.path));
      files = [];
    } catch (e) {
      show(errorCode(e), send);
    } finally {
      busy = false;
    }
  }

  async function sendInbox() {
    if (!mailTo || files.length === 0) return;
    busy = true;
    error = null;
    try {
      await ipc.transferSendInbox(mailTo, files.map((f) => f.path));
      files = [];
    } catch (e) {
      show(errorCode(e), sendInbox);
    } finally {
      busy = false;
    }
  }

  async function toInbox(id: string) {
    error = null;
    try {
      await ipc.transferToInbox(id);
    } catch (e) {
      show(errorCode(e), () => toInbox(id));
    }
  }

  async function toggle(on: boolean) {
    error = null;
    try {
      await ipc.receiveSet(on);
    } catch (e) {
      show(errorCode(e), () => toggle(on));
    }
  }

  async function changeDir() {
    const dir = await ipc.folderPick();
    if (dir) await ipc.receiveDirSet(dir);
  }

  onMount(() => {
    load();
    const every = setInterval(load, 30_000);
    const unlisten = getCurrentWebview().onDragDropEvent(async (e) => {
      if (e.payload.type === "over" || e.payload.type === "enter") dragging = true;
      else if (e.payload.type === "leave") dragging = false;
      else if (e.payload.type === "drop") {
        dragging = false;
        if (target) add(await ipc.pathsInspect(e.payload.paths));
      }
    });
    return () => {
      clearInterval(every);
      unlisten.then((f) => f());
    };
  });
</script>

<section class="transfer">
  <h1>Gửi file</h1>

  {#if view.invite}
    <div class="card invite" role="status">
      <span>Bật nhận file để đồng nghiệp gửi trực tiếp cho bạn</span>
      <button class="primary" onclick={() => toggle(true)}>Bật</button>
      <button class="link" aria-label="Đóng" onclick={() => ipc.receiveInviteDismiss()}><X size={16} /></button>
    </div>
  {/if}

  <div class="settings">
    <label class="toggle">
      <input type="checkbox" checked={view.receiving} onchange={(e) => toggle(e.currentTarget.checked)} />
      <span>Nhận file</span>
    </label>
    <span class="muted dir" title={view.receive_dir}>Lưu vào: {view.receive_dir}</span>
    <button onclick={changeDir}>Đổi thư mục</button>
  </div>

  {#if error}
    {@const e = error}
    <ErrorPanel
      code={e.code}
      text={e.text || undefined}
      onretry={() => {
        const retry = e.retry;
        error = null;
        retry();
      }}
    />
  {/if}

  <PeerList
    peers={directory.peers}
    others={directory.others}
    selected={target}
    {loading}
    failed={dirFailed}
    onselect={(t) => {
      target = t;
      error = null;
    }}
    onrefresh={load}
  />

  {#if target}
    <div class="card drop" class:dragging>
      <p>Kéo-thả file vào đây hoặc</p>
      <button onclick={async () => add(await ipc.filesPick())}>Chọn file</button>
      {#if note}<p class="notice">{note}</p>{/if}
      {#if files.length > 0}
        <ul>
          {#each files as f (f.path)}
            <li>
              <span class="name">{f.name}</span>
              <span class="muted">{formatBytes(f.size)}</span>
              <button class="link" aria-label="Bỏ {f.name}" onclick={() => (files = files.filter((x) => x.path !== f.path))}>
                <X size={14} />
              </button>
            </li>
          {/each}
        </ul>
        <p class="muted">{files.length} file · {formatBytes(total)}</p>
      {/if}
      <div class="actions">
        {#if direct}
          <button class="primary" disabled={busy || files.length === 0} onclick={send}>Gửi</button>
        {:else}
          <button
            class="primary"
            disabled={busy || files.length === 0 || !directory.share_ready || !mailTo}
            onclick={sendInbox}>Gửi vào hộp thư</button
          >
          <p class="muted">
            {#if directory.share_ready}
              {name} sẽ nhận khi mở launcher. File trong hộp thư nằm trên ổ chung và tự xoá sau 30 ngày
            {:else}
              Ổ chung chưa sẵn sàng
            {/if}
          </p>
        {/if}
      </div>
    </div>
  {/if}

  <div class="tabs" role="tablist">
    <button role="tab" aria-selected={tab === "active"} class:active={tab === "active"} onclick={() => (tab = "active")}>
      Đang gửi/nhận
    </button>
    <button role="tab" aria-selected={tab === "history"} class:active={tab === "history"} onclick={showHistory}>
      Lịch sử
    </button>
  </div>
  {#if tab === "active"}
    {#if view.active.length === 0}
      <p class="muted">Chưa có lần gửi hoặc nhận nào</p>
    {/if}
    {#each view.active as t (t.id)}
      <TransferCard {t} oninbox={directory.share_ready ? () => toInbox(t.id) : undefined} />
    {/each}
  {:else}
    {#if history.length === 0}
      <p class="muted">Chưa có lịch sử</p>
    {/if}
    <ul class="history">
      {#each history as e (e.id)}
        <li>
          <span class="dir">{e.direction === "Send" ? "Gửi cho" : "Nhận từ"} {e.peer_name}</span>
          <span class="files" title={e.files.map((f) => f.name).join(", ")}>
            {e.files.length} file: {e.files.map((f) => f.name).join(", ")}
          </span>
          <span class="muted">{formatBytes(e.total)} · {formatLocal(new Date(e.at * 1000).toISOString())}</span>
          <span class="status">{HISTORY_TEXT[e.status]}</span>
          {#if e.direction === "Receive" && e.status === "Done"}
            <button class="link" onclick={() => reveal(e)}>Mở thư mục</button>
          {/if}
          {#if gone === e.id}<span class="err">File không còn ở vị trí cũ</span>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .transfer {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .invite {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .invite span {
    flex: 1;
  }
  .settings {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .dir {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
  }
  .toggle input {
    width: 20px;
    height: 20px;
  }
  .drop {
    border: 2px dashed var(--border);
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
  }
  .drop.dragging {
    border-color: var(--accent);
  }
  .drop p {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    width: 100%;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    flex: 1;
    overflow-wrap: anywhere;
  }
  .err {
    color: var(--err);
  }
  .tabs {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    background: none;
  }
  .tabs button.active {
    border-bottom-color: var(--accent);
    font-weight: 600;
  }
  .history {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .history li {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    padding: 6px 0;
    border-bottom: 1px solid var(--border);
  }
  .history .files {
    flex: 1 1 100%;
    overflow-wrap: anywhere;
    font-size: 13px;
  }
</style>
