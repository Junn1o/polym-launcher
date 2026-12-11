<script lang="ts">
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import X from "@lucide/svelte/icons/x";
  import { onMount } from "svelte";
  import PeerList from "../components/PeerList.svelte";
  import TransferCard from "../components/TransferCard.svelte";
  import { errorCode, ipc, type DirectoryView, type ErrorCode, type TransfersView } from "../lib/ipc";
  import { messageFor } from "../lib/messages";
  import { formatBytes, type Target } from "../lib/transfers";

  let { view }: { view: TransfersView } = $props();

  const FOLDER_TEXT = "Hãy nén thư mục thành file .zip rồi gửi";
  let directory = $state<DirectoryView>({ peers: [], others: [], share_ready: false });
  let loading = $state(false);
  let target = $state<Target | null>(null);
  let files = $state<{ path: string; name: string; size: number }[]>([]);
  let note = $state("");
  let error = $state<{ code: ErrorCode; text: string } | null>(null);
  let busy = $state(false);
  let dragging = $state(false);

  const total = $derived(files.reduce((n, f) => n + f.size, 0));
  const name = $derived(target?.kind === "peer" ? target.peer.user_name || target.peer.email : (target?.user.name ?? ""));
  const direct = $derived(target?.kind === "peer" && target.peer.receiving);
  const mailTo = $derived(target?.kind === "peer" ? target.peer.user_id : (target?.user.user_id ?? ""));

  async function load() {
    loading = true;
    try {
      directory = await ipc.transferDirectory();
      if (target?.kind === "peer") {
        const id = target.peer.peer_id;
        const fresh = directory.peers.find((p) => p.peer_id === id);
        if (fresh) target = { kind: "peer", peer: fresh };
      }
    } catch (e) {
      show(errorCode(e));
    } finally {
      loading = false;
    }
  }

  function show(code: ErrorCode) {
    error = { code, text: messageFor(code, undefined, undefined, { name })?.text ?? "" };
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
      show(errorCode(e));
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
      show(errorCode(e));
    } finally {
      busy = false;
    }
  }

  async function toInbox(id: string) {
    error = null;
    try {
      await ipc.transferToInbox(id);
    } catch (e) {
      show(errorCode(e));
    }
  }

  async function toggle(on: boolean) {
    error = null;
    try {
      await ipc.receiveSet(on);
    } catch (e) {
      show(errorCode(e));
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
    <button onclick={changeDir}>Đổi…</button>
  </div>

  {#if error}
    <p class="err" role="alert">{error.text}</p>
  {/if}

  <PeerList
    peers={directory.peers}
    others={directory.others}
    selected={target}
    {loading}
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
      {#if note}<p class="warn">{note}</p>{/if}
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

  {#if view.active.length > 0}
    <h2>Đang gửi/nhận</h2>
    {#each view.active as t (t.id)}
      <TransferCard {t} oninbox={directory.share_ready ? () => toInbox(t.id) : undefined} />
    {/each}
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
    border-left: 4px solid var(--accent);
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .err {
    color: var(--err);
  }
  .warn {
    color: var(--warn);
  }
  h2 {
    font-size: 15px;
    margin: 8px 0 0;
    color: var(--muted);
  }
</style>
