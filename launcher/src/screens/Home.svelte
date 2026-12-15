<script lang="ts">
  import BadgeCheck from "@lucide/svelte/icons/badge-check";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import House from "@lucide/svelte/icons/house";
  import PenLine from "@lucide/svelte/icons/pen-line";
  import Send from "@lucide/svelte/icons/send";
  import SquareTerminal from "@lucide/svelte/icons/square-terminal";
  import UserRound from "@lucide/svelte/icons/user-round";
  import Wrench from "@lucide/svelte/icons/wrench";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import NewPasswordForm from "../components/NewPasswordForm.svelte";
  import ToolGrid from "../components/ToolGrid.svelte";
  import { driveSummary } from "../lib/drives";
  import { errorCode, ipc, type DrivesSnapshot, type RunView, type Snapshot, type ToolCard, type ToolsView } from "../lib/ipc";
  import { markSeen, runs } from "../lib/runs.svelte";
  import { transfers } from "../lib/transfers.svelte";
  import { UPDATE_TEXT } from "../lib/update";
  import { openDialog, update } from "../lib/update.svelte";
  import { ADMIN_TEXT, GOOGLE_TEXT, messageFor } from "../lib/messages";
  import Drives from "./Drives.svelte";
  import Pending from "./Pending.svelte";
  import Rename from "./Rename.svelte";
  import Runs from "./Runs.svelte";
  import Tools from "./Tools.svelte";
  import Transfer from "./Transfer.svelte";

  let {
    snapshot,
    drives,
    tools,
  }: { snapshot: Snapshot; drives: DrivesSnapshot | null; tools: ToolsView | null } = $props();
  let page = $state<"home" | "tools" | "runs" | "transfer" | "approve" | "drives" | "rename" | "account">("home");
  // Hidden on Fedora (supported = false) and when launcher.toml turns send_file off.
  const canSend = $derived(!!transfers.view?.supported && (tools?.features.send_file ?? true));
  // Mail waiting, or a transfer that failed or was cut and is still on screen.
  const attention = $derived(
    !!transfers.view &&
      (transfers.view.inbox.by_sender.length > 0 ||
        transfers.view.active.some((t) => t.state === "Failed" || t.state === "Interrupted")),
  );
  let selectedRun = $state<number | null>(null);
  const hasTabs = $derived(runs.list.some((r) => r.console));
  // Failures of hidden tools wait here until the user dismisses them, even across window reopenings.
  const unseen = $derived(
    runs.list.filter((r) => r.state === "failed" && !r.console && !r.error_seen),
  );

  function started(tool: ToolCard, runId: number) {
    if (tool.console) {
      selectedRun = runId;
      page = "runs";
    }
  }

  async function rerun(r: RunView) {
    try {
      started({ id: r.tool_id, console: r.console } as ToolCard, await ipc.toolRun(r.tool_id));
      markSeen(r.id);
    } catch (e) {
      console.warn(errorCode(e));
    }
  }
  const summary = $derived(driveSummary(drives));
  let background = $state(true);
  let receiveError = $state("");

  async function setReceive(on: boolean) {
    receiveError = "";
    try {
      await ipc.receiveSet(on);
    } catch (e) {
      receiveError = messageFor(errorCode(e))?.text ?? "";
    }
  }
  let editing = $state(false);
  let checking = $state(false);
  let checkNote = $state("");

  // US1 #6: a new version opens the dialog (or the lock screen); otherwise say we are current.
  async function checkUpdate() {
    checking = true;
    checkNote = "";
    try {
      const v = await ipc.updateCheck();
      if (v.available && !v.available.required) openDialog();
      else if (!v.available) checkNote = UPDATE_TEXT.latest(v.current);
    } catch {
      checkNote = UPDATE_TEXT.checkFailed;
    } finally {
      checking = false;
    }
  }

  ipc.backgroundGet().then((v) => (background = v));

  $effect(() => {
    if (!snapshot.approve_menu && page === "approve") page = "home";
    if (!drives && page === "drives") page = "home";
    if (!tools?.supported && page === "tools") page = "home";
    if (!hasTabs && page === "runs") page = "home";
    if (!canSend && page === "transfer") page = "home";
  });
</script>

<div class="panel">
  <nav>
    <button class:active={page === "home"} onclick={() => (page = "home")}>
      <House size={18} /> Trang chủ
    </button>
    {#if tools?.supported}
      <button class:active={page === "tools"} onclick={() => (page = "tools")}>
        <Wrench size={18} /> Công cụ
      </button>
    {/if}
    {#if tools?.supported && hasTabs}
      <button class:active={page === "runs"} onclick={() => (page = "runs")}>
        <SquareTerminal size={18} /> Đang chạy
      </button>
    {/if}
    {#if canSend}
      <button class:active={page === "transfer"} onclick={() => (page = "transfer")}>
        <Send size={18} /> Gửi file
        {#if attention}<span class="badge" aria-hidden="true"></span><span class="sr-only">Có việc cần xem</span>{/if}
      </button>
    {/if}
    {#if snapshot.approve_menu}
      <button class:active={page === "approve"} onclick={() => (page = "approve")}>
        <BadgeCheck size={18} /> Duyệt TK
      </button>
    {/if}
    {#if drives}
      <button class:active={page === "drives"} onclick={() => (page = "drives")}>
        <HardDrive size={18} /> Ổ mạng
      </button>
    {/if}
    {#if tools?.features.rename_desktop ?? true}
      <button class:active={page === "rename"} onclick={() => (page = "rename")}>
        <PenLine size={18} /> Đổi tên
      </button>
    {/if}
    <button class:active={page === "account"} onclick={() => (page = "account")}>
      <UserRound size={18} /> Tài khoản
    </button>
  </nav>
  <main>
    {#each tools?.supported ? unseen : [] as r (r.id)}
      <ErrorPanel
        code="TOOL_FAILED"
        text="{r.tool_name} gặp lỗi."
        tool={{ id: r.tool_id, run_id: r.id }}
        onretry={() => rerun(r)}
        extra={{ label: "Đóng", onclick: () => markSeen(r.id) }}
      />
      {#if r.stderr_tail.length > 0}
        <details class="tail">
          <summary>Xem chi tiết</summary>
          <pre>{r.stderr_tail.join("\n")}</pre>
        </details>
      {/if}
    {/each}
    {#if page === "tools" && tools}
      <Tools {tools} onstarted={started} />
    {:else if page === "runs"}
      <Runs bind:selected={selectedRun} />
    {:else if page === "transfer" && transfers.view}
      <Transfer view={transfers.view} />
    {:else if page === "rename" && (tools?.features.rename_desktop ?? true)}
      <Rename {snapshot} />
    {:else if page === "approve"}
      <Pending origin="menu" />
    {:else if page === "drives" && drives}
      <Drives {drives} online={snapshot.state === "Connected"} />
    {:else if page === "account"}
      <section class="card">
        <h1>Tài khoản</h1>
        {#if !snapshot.account}
          <p class="muted">Đang tải thông tin tài khoản…</p>
        {:else}
          <p>Email: <strong>{snapshot.account.email}</strong></p>
          <p>
            Loại tài khoản:
            <strong>{snapshot.account.idp === "local" ? "Email và mật khẩu" : "Google"}</strong>
          </p>
          {#if !snapshot.account.can_reset}
            <p class="muted">{snapshot.account.idp === "local" ? ADMIN_TEXT : GOOGLE_TEXT}</p>
          {:else if editing}
            <NewPasswordForm
              submitLabel="Đổi"
              busyLabel="Đang đổi…"
              cancelLabel="Huỷ"
              onsubmit={(pw, confirm) => ipc.passwordReset(null, pw, confirm)}
              oncancel={() => (editing = false)}
            />
          {:else}
            <div class="actions">
              <button class="primary" onclick={() => (editing = true)}>Đổi/Đặt lại mật khẩu</button>
            </div>
          {/if}
        {/if}
        <div class="version-block">
          <p>Phiên bản <strong>{update.view?.current ?? ""}</strong></p>
          <button disabled={checking} onclick={checkUpdate}>
            {checking ? "Đang kiểm tra…" : "Kiểm tra cập nhật"}
          </button>
          {#if checkNote}<p class="muted">{checkNote}</p>{/if}
        </div>
      </section>
    {:else if snapshot.connected}
      <h1 class="sr-only">Trang chủ</h1>
      {#if tools?.supported && tools.ui.announcement}
        <section class="card announcement" role="status">{tools.ui.announcement}</section>
      {/if}
      {#if tools?.supported && tools.pinned.length > 0}
        <section class="card">
          <h2>Công cụ ghim</h2>
          {#if !tools.drive_ready}<p class="muted">Ổ công cụ chưa sẵn sàng</p>{/if}
          <ToolGrid tools={tools.pinned} running={tools.running} ready={tools.drive_ready} onstarted={started} />
        </section>
      {/if}
      {#if tools && !tools.supported}
        <p class="muted">Công cụ chưa hỗ trợ trên Fedora</p>
      {/if}
      <section class="card">
        <h2 class="status-title">Đã kết nối mạng công ty</h2>
        <p>Tên máy: <strong>{snapshot.connected.name || "không rõ"}</strong></p>
        <p>Địa chỉ trong mạng: <strong>{snapshot.connected.ip || "không rõ"}</strong></p>
        <p class="muted">{snapshot.connected.peers_online} máy đang online</p>
      </section>
      {#if canSend && transfers.view && !transfers.view.inbox.hidden && transfers.view.inbox.by_sender.length > 0}
        <section class="card inbox" role="status">
          {#each transfers.view.inbox.by_sender as s (s.name)}
            <div class="inbox-row">
              <span>Bạn có {s.files} file từ {s.name}</span>
              <button class="primary" onclick={() => ipc.inboxSave(s.batches).then(() => (page = "transfer"))}>Lưu về máy</button>
            </div>
          {/each}
          <button class="link" onclick={() => ipc.inboxSkip()}>Bỏ qua</button>
        </section>
      {/if}
      {#if drives}
        <button class="card drives-card" class:drive-error={summary?.tone === "error"} onclick={() => (page = "drives")}>
          <HardDrive size={18} />
          <span>Ổ mạng: {summary?.text ?? "Chờ kết nối mạng"}</span>
        </button>
      {/if}
    {/if}
    {#if page === "home"}
      <label class="toggle">
        <input type="checkbox" bind:checked={background} onchange={() => ipc.backgroundSet(background)} />
        <span>
          Chạy nền khi đóng cửa sổ
          <small class="muted">Tắt thì đóng cửa sổ là thoát hẳn Polym</small>
        </span>
      </label>
      {#if canSend && transfers.view}
        <label class="toggle">
          <input
            type="checkbox"
            checked={transfers.view.receiving}
            onchange={(e) => setReceive(e.currentTarget.checked)}
          />
          <span>
            Nhận file
            <small class="muted">Đồng nghiệp gửi file trực tiếp cho bạn</small>
          </span>
        </label>
        {#if receiveError}<p class="receive-error" role="alert">{receiveError}</p>{/if}
      {/if}
    {/if}
  </main>
</div>

<style>
  .tail pre {
    margin: 4px 0 0;
    padding: 8px;
    max-height: 240px;
    overflow: auto;
    background: var(--panel);
    border: 1px solid var(--border);
    font-family: Consolas, "Cascadia Mono", monospace;
    font-size: 12px;
    white-space: pre-wrap;
  }
  .announcement {
    white-space: pre-line;
  }
  h2 {
    font-size: 15px;
    margin: 0 0 12px;
  }
  .panel {
    display: grid;
    grid-template-columns: minmax(150px, min(200px, 30%)) minmax(0, 1fr);
    min-height: calc(100vh - 49px);
  }
  nav {
    border-right: 1px solid var(--border);
    padding: 12px 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 8px;
    border: none;
    background: none;
    text-align: left;
  }
  nav button.active {
    background: var(--neutral-bg);
    font-weight: 600;
  }
  main {
    padding: 24px;
  }
  .card {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 20px 24px;
    max-width: 520px;
  }
  .card + .card {
    margin-top: 12px;
  }
  .status-title {
    font-size: 22px;
    margin: 0 0 8px;
  }
  .badge {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--err);
    margin-left: 4px;
  }
  .drive-error {
    border-color: var(--err);
    color: var(--err);
  }
  .receive-error {
    color: var(--err);
  }
  .inbox {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .inbox-row {
    display: flex;
    align-items: center;
    gap: 12px;
    justify-content: space-between;
  }
  .drives-card {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    text-align: left;
    font: inherit;
    cursor: pointer;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 40px;
    margin-top: 16px;
    max-width: 520px;
    cursor: pointer;
  }
  .toggle input {
    width: 20px;
    height: 20px;
  }
  .toggle small {
    display: block;
    font-size: 14px;
  }
  .version-block {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid var(--border);
  }
</style>
