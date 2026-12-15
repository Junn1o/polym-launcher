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
  import { DRIVE_NAMES, STATE_TEXT } from "../lib/drives";
  import { errorCode, ipc, type DrivesSnapshot, type PeerEntry, type RunView, type Snapshot, type ToolCard, type ToolsView } from "../lib/ipc";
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
  let background = $state(true);
  // Same source as the "Gửi file" directory, so the count and the list always agree.
  let online = $state<PeerEntry[] | null>(null);
  let showOnline = $state(false);

  async function loadOnline() {
    try {
      online = (await ipc.transferDirectory()).peers;
    } catch {
      online = null;
      showOnline = false;
    }
  }

  function toggleOnline() {
    showOnline = !showOnline;
    if (showOnline) loadOnline();
  }

  $effect(() => {
    if (canSend && page === "home") loadOnline();
  });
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
      <House size={16} /> Trang chủ
    </button>
    {#if tools?.supported}
      <button class:active={page === "tools"} onclick={() => (page = "tools")}>
        <Wrench size={16} /> Công cụ
      </button>
    {/if}
    {#if tools?.supported && hasTabs}
      <button class:active={page === "runs"} onclick={() => (page = "runs")}>
        <SquareTerminal size={16} /> Đang chạy
      </button>
    {/if}
    {#if canSend}
      <button class:active={page === "transfer"} onclick={() => (page = "transfer")}>
        <Send size={16} /> Gửi file
        {#if attention}<span class="badge" aria-hidden="true"></span><span class="sr-only">Có việc cần xem</span>{/if}
      </button>
    {/if}
    {#if snapshot.approve_menu}
      <button class:active={page === "approve"} onclick={() => (page = "approve")}>
        <BadgeCheck size={16} /> Duyệt TK
      </button>
    {/if}
    {#if drives}
      <button class:active={page === "drives"} onclick={() => (page = "drives")}>
        <HardDrive size={16} /> Ổ mạng
      </button>
    {/if}
    {#if tools?.features.rename_desktop ?? true}
      <button class:active={page === "rename"} onclick={() => (page = "rename")}>
        <PenLine size={16} /> Đổi tên
      </button>
    {/if}
    <button class:active={page === "account"} onclick={() => (page = "account")}>
      <UserRound size={16} /> Tài khoản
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
      <section class="account">
        <h1>Tài khoản</h1>
        {#if !snapshot.account}
          <p class="muted">Chưa đọc được thông tin tài khoản. Launcher sẽ thử lại ở lần kết nối sau.</p>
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
      <section class="status">
        <h1>Đã kết nối mạng công ty</h1>
        <dl class="facts">
          <div><dt>Tên máy</dt><dd>{snapshot.connected.name || "không rõ"}</dd></div>
          <div><dt>Địa chỉ trong mạng</dt><dd>{snapshot.connected.ip || "không rõ"}</dd></div>
          <div>
            <dt>Máy đang online</dt>
            <dd>
              {#if online}
                <button class="count" aria-expanded={showOnline} aria-controls="online-list" onclick={toggleOnline}>
                  {online.length}
                </button>
              {:else}
                {snapshot.connected.peers_online}
              {/if}
            </dd>
          </div>
        </dl>
        {#if online && showOnline}
          <ul id="online-list" class="online">
            {#each online as p (p.peer_id)}
              <li>
                <span class="peer-name">{p.peer_name}</span>
                <span class="muted">{p.user_name}</span>
                <span class="muted ip">{p.ip}</span>
              </li>
            {:else}
              <li class="muted">Chưa có máy đồng nghiệp nào online</li>
            {/each}
          </ul>
        {/if}
        {#if drives}
          <ul class="drives">
            {#each drives.drives as d (d.kind)}
              <li>
                <button class="drive {d.state}" onclick={() => (page = "drives")}>
                  <span class="letter">{d.letter}:</span>
                  <span class="drive-name">{DRIVE_NAMES[d.kind].name}</span>
                  <span class="drive-state">{STATE_TEXT[d.state]}</span>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
      {#if tools?.supported && tools.ui.announcement}
        <section class="block announcement" role="status">{tools.ui.announcement}</section>
      {/if}
      {#if canSend && transfers.view && !transfers.view.inbox.hidden && transfers.view.inbox.by_sender.length > 0}
        <section class="block inbox" role="status">
          {#each transfers.view.inbox.by_sender as s (s.name)}
            <div class="inbox-row">
              <span>Bạn có {s.files} file từ {s.name}</span>
              <button class="primary" onclick={() => ipc.inboxSave(s.batches).then(() => (page = "transfer"))}>Lưu về máy</button>
            </div>
          {/each}
          <button class="link" onclick={() => ipc.inboxSkip()}>Bỏ qua</button>
        </section>
      {/if}
      {#if tools?.supported && tools.pinned.length > 0}
        <section class="block">
          <h2>Công cụ ghim</h2>
          {#if !tools.drive_ready}<p class="muted">Ổ công cụ chưa sẵn sàng</p>{/if}
          <ToolGrid tools={tools.pinned} running={tools.running} ready={tools.drive_ready} onstarted={started} />
        </section>
      {/if}
      {#if tools && !tools.supported}
        <p class="muted">Công cụ chưa hỗ trợ trên Fedora</p>
      {/if}
    {/if}
    {#if page === "home"}
      <div class="block">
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
      </div>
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
    font-size: 13px;
    white-space: pre-wrap;
  }
  .announcement {
    white-space: pre-line;
  }
  h2 {
    font-size: 14px;
    font-weight: 600;
    margin: 0 0 12px;
  }
  .panel {
    display: grid;
    grid-template-columns: minmax(150px, min(184px, 30%)) minmax(0, 1fr);
    height: calc(100vh - 45px);
  }
  nav {
    border-right: 1px solid var(--border);
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 34px;
    padding: 4px 10px;
    border: none;
    background: none;
    color: var(--muted);
    text-align: left;
  }
  nav button.active {
    font-weight: 600;
    color: var(--text);
    background: var(--hover);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  main {
    overflow-y: auto;
    padding: 24px 32px;
    /* content stays 696px wide while the scrollbar sits at the window edge */
    padding-right: max(32px, calc(100% - 728px));
  }
  .status h1 {
    margin: 0 0 12px;
  }
  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 32px;
    margin: 0;
  }
  .facts dt {
    color: var(--muted);
    font-size: 13px;
  }
  .facts dd {
    margin: 0;
    font-weight: 600;
  }
  .count {
    min-height: 0;
    padding: 0 6px;
    margin-left: -6px;
    border: none;
    background: none;
    font-weight: 600;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }
  .online {
    list-style: none;
    margin: 12px 0 0;
    padding: 0;
    max-width: 520px;
  }
  .online li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto;
    gap: 12px;
    padding: 6px 0;
    border-top: 1px solid var(--border);
    overflow-wrap: anywhere;
  }
  .online li:only-child.muted {
    display: block;
  }
  .ip {
    font-family: var(--mono);
    font-size: 13px;
  }
  .drives {
    list-style: none;
    display: flex;
    flex-wrap: wrap;
    margin: 20px 0 0;
    padding: 0;
    border-top: 1px solid var(--border);
  }
  .drives li + li {
    border-left: 1px solid var(--border);
  }
  .drive {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 14px;
    align-items: center;
    min-width: 168px;
    padding: 12px 20px 12px 12px;
    border: none;
    border-radius: 0;
    background: none;
    text-align: left;
  }
  .letter {
    grid-row: span 2;
    font-family: var(--mono);
    font-size: 34px;
    letter-spacing: -0.12em;
    font-weight: 600;
    line-height: 1;
  }
  .drive.connected .letter {
    color: var(--ok);
  }
  .drive-state {
    font-size: 13px;
    color: var(--muted);
  }
  .drive.error .letter,
  .drive.error .drive-state {
    color: var(--err);
    font-weight: 600;
  }
  .block {
    border-top: 1px solid var(--border);
    margin-top: 24px;
    padding-top: 16px;
  }
  .badge {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--err);
    margin-left: 4px;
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
  .toggle {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 36px;
    margin-top: 12px;
    max-width: 520px;
    cursor: pointer;
  }
  .toggle input {
    width: 18px;
    height: 18px;
    accent-color: var(--accent);
  }
  .toggle small {
    display: block;
    font-size: 13px;
  }
  .version-block {
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid var(--border);
  }
</style>
