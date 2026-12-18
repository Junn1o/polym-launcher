<script lang="ts">
  import { flushSync } from "svelte";
  import BadgeCheck from "@lucide/svelte/icons/badge-check";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import House from "@lucide/svelte/icons/house";
  import PenLine from "@lucide/svelte/icons/pen-line";
  import Send from "@lucide/svelte/icons/send";
  import SquareTerminal from "@lucide/svelte/icons/square-terminal";
  import Wrench from "@lucide/svelte/icons/wrench";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import NewPasswordForm from "../components/NewPasswordForm.svelte";
  import ToolGrid from "../components/ToolGrid.svelte";
  import { DRIVE_NAMES, STATE_TEXT } from "../lib/drives";
  import { errorCode, ipc, type DrivesSnapshot, type RunView, type Snapshot, type ToolCard, type ToolsView } from "../lib/ipc";
  import { loadOnline, online } from "../lib/online.svelte";
  import { markSeen, runs } from "../lib/runs.svelte";
  import { transfers } from "../lib/transfers.svelte";
  import { UPDATE_TEXT } from "../lib/update";
  import { openDialog, update } from "../lib/update.svelte";
  import { ADMIN_TEXT, GOOGLE_TEXT, messageFor } from "../lib/messages";
  import { currentGlass } from "../lib/appearance.svelte";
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
  let showOnline = $state(false);

  function toggleOnline() {
    showOnline = !showOnline;
    if (showOnline) loadOnline();
  }

  $effect(() => {
    if (!canSend) {
      online.peers = null;
      return;
    }
    loadOnline();
    const timer = setInterval(loadOnline, 60_000);
    return () => clearInterval(timer);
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

  const userName = $derived(snapshot.account?.name || snapshot.account?.email.split("@")[0] || "Tài khoản");
  const initials = $derived(
    userName
      .split(/[\s._-]+/)
      .filter(Boolean)
      .map((w) => w[0])
      .join("")
      .slice(0, 2)
      .toUpperCase(),
  );

  let nav = $state<HTMLElement>();
  let mainEl = $state<HTMLElement>();
  let wide = $state(false);
  let wideWanted = false;
  let sliding = false;

  // One slide at a time; the last hover/focus wish wins once the current one ends.
  function sync() {
    if (sliding || !nav || !mainEl || wideWanted === wide) return;
    sliding = true;
    LiquidGlass.slide({
      nav,
      main: mainEl,
      glass: currentGlass(),
      change: () => flushSync(() => (wide = wideWanted)),
    });
    setTimeout(() => {
      sliding = false;
      sync();
    }, 260);
  }

  function want(v: boolean) {
    wideWanted = v;
    sync();
  }

  const showInbox = $derived(
    canSend && !!transfers.view && !transfers.view.inbox.hidden && transfers.view.inbox.by_sender.length > 0,
  );
  const showPinned = $derived(!!tools?.supported && tools.pinned.length > 0);
  const showNews = $derived(!!tools?.supported && !!tools.ui.announcement);

  const items = $derived(
    [
      { id: "home", label: "Trang chủ", icon: House, on: true, dot: false },
      { id: "tools", label: "Công cụ", icon: Wrench, on: !!tools?.supported, dot: unseen.length > 0 },
      { id: "runs", label: "Đang chạy", icon: SquareTerminal, on: !!tools?.supported && hasTabs, dot: false },
      { id: "transfer", label: "Gửi file", icon: Send, on: canSend, dot: attention },
      { id: "approve", label: "Duyệt TK", icon: BadgeCheck, on: snapshot.approve_menu, dot: false },
      { id: "drives", label: "Ổ mạng", icon: HardDrive, on: !!drives, dot: false },
      { id: "rename", label: "Đổi tên", icon: PenLine, on: tools?.features.rename_desktop ?? true, dot: false },
    ] as const,
  );

  $effect(() => {
    if (!snapshot.approve_menu && page === "approve") page = "home";
    if (!drives && page === "drives") page = "home";
    if (!tools?.supported && page === "tools") page = "home";
    if (!hasTabs && page === "runs") page = "home";
    if (!canSend && page === "transfer") page = "home";
  });
</script>

<div class="shell" class:wide>
  <nav
    class="side"
    data-glass="nav"
    aria-label="Điều hướng"
    bind:this={nav}
    onmouseenter={() => want(true)}
    onmouseleave={() => want(false)}
    onfocusin={() => want(true)}
    onfocusout={(e) => {
      if (!nav?.contains(e.relatedTarget as Node | null)) want(false);
    }}
  >
    {#each items.filter((i) => i.on) as i (i.id)}
      <button
        class="lg-item nav-item"
        aria-label={i.dot ? `${i.label}, có việc cần xem` : i.label}
        title={i.label}
        aria-current={page === i.id ? "page" : undefined}
        onclick={() => (page = i.id)}
      >
        <i.icon size={20} aria-hidden="true" />
        <span class="nav-label">{i.label}</span>
        {#if i.dot}<span class="badge" aria-hidden="true"></span>{/if}
      </button>
    {/each}
    <button
      class="lg-item nav-user"
      aria-label="Tài khoản: {userName}"
      title="Tài khoản"
      aria-current={page === "account" ? "page" : undefined}
      onclick={() => (page = "account")}
    >
      <span class="avatar" aria-hidden="true">{initials}</span>
      <span class="nav-label">{userName}</span>
    </button>
  </nav>
  <main class="main" bind:this={mainEl}>
    {#if tools?.supported && unseen.length > 0}
    <section class="alerts" data-glass="pane">
    {#each unseen as r (r.id)}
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
    </section>
    {/if}
    {#if page !== "home"}
      <div class="page" data-glass="pane">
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
        {/if}
      </div>
    {:else}
      <div class="grid6">
        {#if snapshot.connected}
          <section class="card status" class:s4={showInbox} class:s6={!showInbox} data-glass="pane">
            <div class="row">
              <div class="grow">
                <h1>Đã kết nối mạng công ty</h1>
                <p class="muted">
                  {snapshot.connected.name || "không rõ"} · <span class="ip">{snapshot.connected.ip || "không rõ"}</span>
                </p>
              </div>
              {#if online.peers}
                <button aria-expanded={showOnline} aria-controls="online-list" onclick={toggleOnline}>
                  {online.peers.length} máy online
                </button>
              {:else}
                <span class="muted">{snapshot.connected.peers_online} máy online</span>
              {/if}
            </div>
            {#if online.peers && showOnline}
              <ul id="online-list" class="online">
                {#each online.peers as p (p.peer_id)}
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
          </section>
          {#if showInbox && transfers.view}
            <section class="card s2 inbox" role="status" data-glass="pane">
              <h2>Hộp thư</h2>
              {#each transfers.view.inbox.by_sender as s (s.name)}
                <p>Bạn có <strong>{s.files} file</strong> từ {s.name}</p>
                <button class="primary" onclick={() => ipc.inboxSave(s.batches).then(() => (page = "transfer"))}>Lưu về máy</button>
              {/each}
              <button class="link" onclick={() => ipc.inboxSkip()}>Bỏ qua</button>
            </section>
          {/if}
          {#if drives}
            <section class="card s6" data-glass="pane">
              <h2>Ổ mạng</h2>
              <ul class="drives">
                {#each drives.drives as d (d.kind)}
                  <li>
                    <button class="drive lg-inner {d.state}" onclick={() => (page = "drives")}>
                      <span class="letter">{d.letter}:</span>
                      <span class="drive-name">{DRIVE_NAMES[d.kind].name}</span>
                      <span class="drive-state">{STATE_TEXT[d.state]}</span>
                    </button>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}
          {#if showPinned && tools}
            <section class="card" class:s4={showNews} class:s6={!showNews} data-glass="pane">
              <h2>Công cụ ghim</h2>
              {#if !tools.drive_ready}<p class="muted">Ổ công cụ chưa sẵn sàng</p>{/if}
              <ToolGrid tools={tools.pinned} running={tools.running} ready={tools.drive_ready} onstarted={started} />
            </section>
          {/if}
          {#if showNews && tools}
            <section class="card announcement" class:s2={showPinned} class:s6={!showPinned} role="status" data-glass="pane">
              <h2>Thông báo</h2>
              <p>{tools.ui.announcement}</p>
            </section>
          {/if}
        {/if}
        <section class="card s6" data-glass="pane">
          {#if tools && !tools.supported}
            <p class="muted">Công cụ chưa hỗ trợ trên Fedora</p>
          {/if}
          <div class="toggles">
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
            {/if}
          </div>
          {#if receiveError}<p class="receive-error" role="alert">{receiveError}</p>{/if}
        </section>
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
  .announcement p {
    white-space: pre-line;
    margin: 0;
  }
  h2 {
    font-size: 14px;
    font-weight: 600;
    margin: 0;
  }
  .shell {
    display: flex;
    align-items: flex-start;
    gap: 14px;
    padding: 0 14px 40px 12px;
  }
  .side {
    position: sticky;
    top: 70px;
    z-index: 13;
    flex: none;
    width: 64px;
    height: calc(100vh - 82px);
    margin-top: 12px;
    padding: 8px 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: hidden;
    border-radius: 16px;
  }
  .wide .side {
    width: 108px;
  }
  .nav-item,
  .nav-user {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-height: 0;
    padding: 10px 4px;
    border: none;
    background: none;
    color: inherit;
    font-size: 12px;
    text-align: center;
    white-space: nowrap;
    position: relative;
  }
  .nav-user {
    margin-top: auto;
    padding: 8px 4px;
  }
  .nav-label {
    display: none;
    max-width: 96px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .wide .nav-label {
    display: block;
  }
  :global(:root:not([data-lg])) .nav-item[aria-current],
  :global(:root:not([data-lg])) .nav-user[aria-current] {
    background: var(--hover);
    box-shadow: inset 2px 0 0 var(--accent);
    font-weight: 600;
  }
  .badge {
    position: absolute;
    left: calc(50% + 6px);
    top: 7px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--err);
  }
  .avatar {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    font-weight: 700;
    font-size: 12px;
    color: var(--on-accent);
    background: var(--accent);
    flex: none;
  }
  .main {
    flex: 1;
    min-width: 0;
    padding-top: 12px;
    display: grid;
    gap: 14px;
    align-content: start;
  }
  .page,
  .alerts {
    padding: 20px 24px;
  }
  .grid6 {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 14px;
  }
  .s2 {
    grid-column: span 2;
  }
  .s4 {
    grid-column: span 4;
  }
  .s6 {
    grid-column: span 6;
  }
  @media (max-width: 760px) {
    .s2,
    .s4 {
      grid-column: span 6;
    }
  }
  .card {
    padding: 16px 18px;
    display: grid;
    gap: 10px;
    align-content: start;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  .status h1 {
    margin: 0;
  }
  .status p {
    margin: 0;
  }
  .online {
    list-style: none;
    margin: 0;
    padding: 0;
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
    gap: 10px;
    margin: 0;
    padding: 0;
  }
  .drive {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 14px;
    align-items: center;
    min-width: 168px;
    padding: 10px 16px 10px 12px;
    border: none;
    background: var(--hover);
    text-align: left;
  }
  .letter {
    grid-row: span 2;
    font-family: var(--mono);
    font-size: 30px;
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
  .inbox p {
    margin: 0;
  }
  .inbox .link {
    justify-self: start;
  }
  .receive-error {
    color: var(--err);
    margin: 0;
  }
  .toggles {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 28px;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 36px;
    margin: 0;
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
