<script lang="ts">
  import { tick, untrack } from "svelte";
  import { fade, fly, slide } from "svelte/transition";
  import ArrowUp from "@lucide/svelte/icons/arrow-up";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import { cubicOut } from "svelte/easing";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import InboxIcon from "@lucide/svelte/icons/inbox";
  import Megaphone from "@lucide/svelte/icons/megaphone";
  import Pin from "@lucide/svelte/icons/pin";
  import KeyRound from "@lucide/svelte/icons/key-round";
  import Unplug from "@lucide/svelte/icons/unplug";
  import Package from "@lucide/svelte/icons/package";
  import Palette from "@lucide/svelte/icons/palette";
  import RefreshButton from "../components/RefreshButton.svelte";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import Send from "@lucide/svelte/icons/send";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import NewPasswordForm from "../components/NewPasswordForm.svelte";
  import ToolGrid from "../components/ToolGrid.svelte";
  import { DRIVE_NAMES, STATE_TEXT } from "../lib/drives";
  import { PAGE_LABELS, navItems, type PageId } from "../lib/nav";
  import { closeOpen, screen, syncOpen } from "../lib/screen.svelte";
  import { errorCode, ipc, type DrivesSnapshot, type RunView, type Snapshot, type ToolCard, type ToolsView } from "../lib/ipc";
  import { loadOnline, online } from "../lib/online.svelte";
  import { markSeen, runs } from "../lib/runs.svelte";
  import { transfers } from "../lib/transfers.svelte";
  import { initials } from "../lib/transfers";
  import { loadPins, pinnedCards, pinnedIds, togglePin } from "../lib/pins.svelte";
  import { UPDATE_TEXT } from "../lib/update";
  import { openDialog, update } from "../lib/update.svelte";
  import { ADMIN_TEXT, GOOGLE_TEXT, messageFor } from "../lib/messages";
  import { currentGlass, look, resetAppearance, setAppearance } from "../lib/appearance.svelte";
  import { sceneLabels, sceneUrls } from "../lib/scenes";
  import { BLOCK_TEXT, MAX_BLUR, MOTION_LABELS, THEME_LABELS, NO_IMAGE, TRANSPARENT, TRANSPARENT_BLOCK_TEXT } from "../lib/appearance";
  import type { Motion, Theme } from "../lib/ipc";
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
  let page = $state<PageId>("home");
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
    currentGlass()?.kick(420);
  }
  const drop = () => ({ duration: still() ? 0 : 320, easing: cubicOut });
  const row = (i: number) => ({ y: -6, duration: still() ? 0 : 220, delay: still() ? 0 : 60 + i * 35, easing: cubicOut });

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
  let checkNote = $state("");

  // US1 #6: a new version opens the dialog (or the lock screen); otherwise say we are current.
  async function checkUpdate() {
    checkNote = "";
    try {
      const v = await ipc.updateCheck();
      if (v.available && !v.available.required) openDialog();
      else if (!v.available) checkNote = UPDATE_TEXT.latest(v.current);
    } catch (e) {
      checkNote = UPDATE_TEXT.checkFailed;
      throw e;
    }
  }

  ipc.backgroundGet().then((v) => (background = v));

  const userName = $derived(snapshot.account?.name || snapshot.account?.email.split("@")[0] || "Tài khoản");
  const userInitials = $derived(initials(userName));

  let nav = $state<HTMLElement>();

  const walls = $derived([
    ...Object.entries(sceneLabels()),
    [NO_IMAGE, "Không ảnh"],
    [TRANSPARENT, "Trong suốt"],
  ]);
  const dark = $derived(
    look.appearance.theme === "dark" ||
      (look.appearance.theme === "system" && matchMedia("(prefers-color-scheme: dark)").matches),
  );
  const thumb = (id: string) => (id in sceneLabels() ? `url(${sceneUrls(id)[dark ? "night" : "day"]})` : undefined);
  const machineFlat = $derived(look.decision.mode === "flat" && look.decision.reason !== "user" ? look.decision.reason : null);
  const isGlass = $derived(look.decision.mode === "glass");

  const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  const enter = () => ({ y: 10, duration: still() ? 0 : 260, opacity: 0 });
  const open = () => ({ duration: still() ? 0 : 200 });

  let pill = $state({ y: 0, h: 0, show: false });
  // The selection mark slides to the open page; it follows item height when labels appear.
  $effect(() => {
    void page;
    void items;
    tick().then(() => {
      const el = nav?.querySelector<HTMLElement>('[aria-current="page"]');
      pill = el ? { y: el.offsetTop, h: el.offsetHeight, show: true } : { ...pill, show: false };
    });
  });

  $effect(() => {
    void page;
    currentGlass()?.kick(320);
  });

  let pageEl = $state<HTMLElement>();
  let headH = $state(0);
  // The pane's scrollbar starts under the title row, whose height differs per page.
  $effect(() => {
    const head = pageEl?.querySelector<HTMLElement>(":scope > section > :is(.head, header, h1:first-child)");
    if (!head) return void (headH = 0);
    const ro = new ResizeObserver(() => (headH = head.offsetHeight));
    ro.observe(head);
    return () => ro.disconnect();
  });

  // Wheel over the rail steps through the sections, one per notch or touchpad swipe.
  $effect(() => {
    const el = nav;
    if (!el) return;
    let acc = 0;
    let last = 0;
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      if (Math.sign(e.deltaY) !== Math.sign(acc)) acc = 0;
      acc += e.deltaY;
      const now = performance.now();
      if (Math.abs(acc) < 40 || now - last < 220) return;
      const order = [...items.filter((i) => i.on).map((i) => i.id), "account" as const];
      const next = order[Math.min(order.length - 1, Math.max(0, order.indexOf(page) + Math.sign(acc)))];
      acc = 0;
      last = now;
      if (next === page) return;
      page = next;
      tick().then(() => el.querySelector('[aria-current="page"]')?.scrollIntoView({ block: "nearest" }));
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => el.removeEventListener("wheel", onWheel);
  });

  let scrolled = $state(false);
  let scroller: Element | Window = window;
  const offset = (t: Element | Window) => (t instanceof Element ? t.scrollTop : window.scrollY);
  // Sub-pages scroll inside their pane, the home grid scrolls the window: the button follows whichever moved last.
  $effect(() => {
    const on = (e: Event) => {
      const t = e.target instanceof Element && e.target !== document.documentElement ? e.target : window;
      scroller = t;
      scrolled = offset(t) > 300;
    };
    document.addEventListener("scroll", on, { capture: true, passive: true });
    return () => document.removeEventListener("scroll", on, { capture: true });
  });
  $effect(() => {
    void page;
    scroller = window;
    scrolled = window.scrollY > 300;
  });
  // WebView2 drops native smooth scrolling when Windows animation effects are off, so ease it by hand.
  function toTop() {
    const el = scroller;
    const from = offset(el);
    if (still() || from === 0) return el.scrollTo(0, 0);
    const ms = Math.min(700, 250 + from / 4);
    let t0 = 0;
    const step = (now: number) => {
      t0 ||= now;
      const t = Math.min(1, (now - t0) / ms);
      el.scrollTo(0, from * (1 - (1 - (1 - t) ** 3)));
      if (t < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  const drivesUp = $derived(drives ? drives.drives.filter((d) => d.state === "connected").length : 0);

  const showInbox = $derived(
    canSend && !!transfers.view && !transfers.view.inbox.hidden && transfers.view.inbox.by_sender.length > 0,
  );
  loadPins();
  const pinnedTools = $derived(tools ? pinnedCards(tools) : []);
  const showPinned = $derived(!!tools?.supported && pinnedTools.length > 0);
  const showNews = $derived(!!tools?.supported && !!tools.ui.announcement);

  const items = $derived(
    navItems({
      tools: !!tools?.supported,
      toolAlerts: unseen.length > 0,
      runs: !!tools?.supported && hasTabs,
      send: canSend,
      sendAlert: attention,
      approve: snapshot.approve_menu,
      drives: !!drives,
      rename: tools?.features.rename_desktop ?? true,
    }),
  );

  $effect(() => {
    screen.items = items;
    screen.page = page;
    screen.name = PAGE_LABELS[page];
    screen.go = (id) => (page = id);
    screen.close = (id) => {
      const r = closeOpen(screen.open, page, id);
      screen.open = r.open;
      page = r.page;
    };
  });
  $effect(() => {
    const on = new Set<PageId>(["account", ...items.filter((i) => i.on).map((i) => i.id)]);
    const prev = untrack(() => screen.open);
    const next = syncOpen(prev, page, (id) => on.has(id));
    if (next.join() !== prev.join()) screen.open = next;
  });
  $effect(() => () => {
    screen.items = [];
    screen.page = null;
    screen.go = null;
    screen.refresh = null;
    screen.open = [];
    screen.close = null;
  });

  $effect(() => {
    if (!snapshot.approve_menu && page === "approve") page = "home";
    if (!drives && page === "drives") page = "home";
    if (!tools?.supported && page === "tools") page = "home";
    if (!hasTabs && page === "runs") page = "home";
    if (!canSend && page === "transfer") page = "home";
  });
</script>

{#snippet head(Icon: typeof Pin, text: string, meta = "", go: (() => void) | null = null)}
  <div class="w-head">
    <span class="w-icon" aria-hidden="true"><Icon size={16} /></span>
    <h2>{text}</h2>
    {#if meta}<span class="w-meta">{meta}</span>{/if}
    {#if go}
      <button class="w-go" onclick={go} aria-label="Mở {text}">Xem<ChevronRight size={14} aria-hidden="true" /></button>
    {/if}
  </div>
{/snippet}

<div class="shell">
  {#if look.decision.mode !== "classic"}
  <nav
    class="side"
    data-glass="nav"
    aria-label="Điều hướng"
    bind:this={nav}
  >
    <span
      class="pill"
      class:show={pill.show}
      style="transform: translateY({pill.y}px); height: {pill.h}px"
      aria-hidden="true"
    ></span>
    {#each items.filter((i) => i.on) as i (i.id)}
      <button
        class="nav-item"
        aria-label={i.dot ? `${i.label}, có việc cần xem` : i.label}
        aria-current={page === i.id ? "page" : undefined}
        onclick={() => (page = i.id)}
      >
        <i.icon size={20} aria-hidden="true" />
        <span class="nav-label">{i.label}</span>
        {#if i.dot}<span class="badge" aria-hidden="true"></span>{/if}
      </button>
    {/each}
    <button
      class="nav-user"
      aria-label="Tài khoản: {userName}"
      title={userName}
      aria-current={page === "account" ? "page" : undefined}
      onclick={() => (page = "account")}
    >
      <span class="avatar" aria-hidden="true">{userInitials}</span>
      <span class="nav-label">{userName}</span>
    </button>
  </nav>
  {/if}
  <main class="main">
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
    {#key page}
    {#if page !== "home"}
      <div class="page" data-glass="pane" in:fly={enter()} bind:this={pageEl} style:--head-h="{headH}px">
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
            <div class="acc-grid">
              <article class="acard">
                <div class="acard-head">
                  <span class="tile avatar-tile" aria-hidden="true">{userInitials}</span>
                  <div class="acard-title">
                    <h2>{userName}</h2>
                    {#if snapshot.account}<p class="muted">{snapshot.account.email}</p>{/if}
                  </div>
                </div>
                {#if !snapshot.account}
                  <p class="muted">Chưa đọc được thông tin tài khoản. Launcher sẽ thử lại ở lần kết nối sau.</p>
                {:else}
                  <div class="set-row">
                    <span class="set-label">Loại tài khoản</span>
                    <span>{snapshot.account.idp === "local" ? "Email và mật khẩu" : "Google"}</span>
                  </div>
                  <div class="set-row">
                    <span class="set-label">Mật khẩu</span>
                    {#if !snapshot.account.can_reset}
                      <span class="muted">Không đổi qua launcher</span>
                    {:else if !editing}
                      <span><button onclick={() => (editing = true)}><KeyRound size={15} aria-hidden="true" />Đổi mật khẩu</button></span>
                    {/if}
                  </div>
                  {#if !snapshot.account.can_reset}
                    <p class="muted small">{snapshot.account.idp === "local" ? ADMIN_TEXT : GOOGLE_TEXT}</p>
                  {/if}
                  {#if snapshot.account.can_reset && editing}
                    <NewPasswordForm
                      submitLabel="Đổi"
                      busyLabel="Đang đổi…"
                      cancelLabel="Huỷ"
                      onsubmit={(pw, confirm) => ipc.passwordReset(null, pw, confirm)}
                      oncancel={() => (editing = false)}
                    />
                  {/if}
                {/if}
                <div class="set-row">
                  <span class="set-label">Kết nối</span>
                  <span><button onclick={() => ipc.disconnect()}><Unplug size={15} aria-hidden="true" />Ngắt kết nối</button></span>
                </div>
              </article>

              <article class="acard">
                <div class="acard-head">
                  <span class="tile" aria-hidden="true"><Package size={20} /></span>
                  <div class="acard-title">
                    <h2>Phiên bản</h2>
                    <p class="muted">Flow launcher</p>
                  </div>
                </div>
                <strong class="version">{update.view?.current ?? ""}</strong>
                <div class="acts">
                  <RefreshButton run={checkUpdate} label="Kiểm tra cập nhật" />
                </div>
                {#if checkNote}<p class="muted small">{checkNote}</p>{/if}
              </article>

              <article class="acard wide">
                <div class="acard-head">
                  <span class="tile" aria-hidden="true"><Palette size={20} /></span>
                  <div class="acard-title">
                    <h2>Giao diện</h2>
                    <p class="muted">Chỉ áp dụng trên máy này</p>
                  </div>
                  <button class="head-btn" onclick={resetAppearance}>Về mặc định</button>
                </div>
                <div class="set-row">
                  <span class="set-label">Kiểu</span>
                  <div class="lg-seg seg" role="group" aria-label="Kiểu giao diện">
                    <button
                      aria-pressed={look.appearance.mode === "glass"}
                      disabled={!!machineFlat}
                      onclick={() => setAppearance({ mode: "glass", motion: "on" })}>Kính</button
                    >
                    <button aria-pressed={look.appearance.mode === "flat"} onclick={() => setAppearance({ mode: "flat", motion: "on" })}
                      >Phẳng</button
                    >
                    <button
                      aria-pressed={look.appearance.mode === "classic"}
                      onclick={() => setAppearance({ mode: "classic", motion: "off" })}>Cổ điển</button
                    >
                  </div>
                </div>
                {#if machineFlat}<p class="muted small indent">{BLOCK_TEXT[machineFlat]}</p>{/if}
                <div class="set-row">
                  <span class="set-label">Chủ đề</span>
                  <div class="lg-seg seg" role="group" aria-label="Chủ đề">
                    {#each Object.entries(THEME_LABELS) as [id, label] (id)}
                      <button
                        aria-pressed={look.appearance.theme === id}
                        onclick={() => setAppearance({ theme: id as Theme })}>{label}</button
                      >
                    {/each}
                  </div>
                </div>
                {#if look.appearance.mode === "classic"}
                  <p class="muted small indent">Độ mờ và Nền không dùng với kiểu Cổ điển.</p>
                {:else}
                  <label class="set-row">
                    <span class="set-label">Độ mờ</span>
                    <span class="range">
                      <input
                        class="lg-range"
                        type="range"
                        min="0"
                        max={MAX_BLUR}
                        value={look.appearance.blur}
                        disabled={!isGlass}
                        onchange={(e) => setAppearance({ blur: Number(e.currentTarget.value) })}
                      />
                      <span class="muted">{look.appearance.blur}</span>
                    </span>
                  </label>
                  <div class="set-row top">
                    <span class="set-label">Nền</span>
                    <div class="swatches" role="group" aria-label="Hình nền">
                      {#each walls as [id, label] (id)}
                        {@const off = !isGlass || (id === TRANSPARENT && !look.caps.transparent_backdrop)}
                        <button
                          class="swatch"
                          aria-pressed={look.appearance.wallpaper === id}
                          disabled={off}
                          title={id === TRANSPARENT && !look.caps.transparent_backdrop ? TRANSPARENT_BLOCK_TEXT : label}
                          onclick={() => setAppearance({ wallpaper: id })}
                        >
                          <span class="thumb {id === NO_IMAGE ? 'none' : id === TRANSPARENT ? 'clear' : ''}" style:background-image={thumb(id)}></span>
                          <span class="swatch-label">{label}</span>
                        </button>
                      {/each}
                    </div>
                  </div>
                {/if}
                <div class="set-row">
                  <span class="set-label">Chuyển động</span>
                  <div class="lg-seg seg" role="group" aria-label="Chuyển động">
                    {#each Object.entries(MOTION_LABELS) as [id, label] (id)}
                      <button
                        aria-pressed={look.appearance.motion === id}
                        onclick={() => setAppearance({ motion: id as Motion })}>{label}</button
                      >
                    {/each}
                  </div>
                </div>
              </article>
            </div>
          </section>
        {/if}
      </div>
    {:else}
      <div class="grid6" in:fly={enter()}>
        {#if snapshot.connected}
          <section class="card status" class:s4={showInbox} class:s6={!showInbox} data-glass="pane">
            <div class="row">
              <div class="grow">
                <h1>Đã kết nối server</h1>
                <p class="muted">
                  {snapshot.connected.name || "không rõ"} · <span class="ip">{snapshot.connected.ip || "không rõ"}</span>
                </p>
              </div>
              {#if online.peers}
                <button class="online-btn" aria-expanded={showOnline} aria-controls="online-list" onclick={toggleOnline}>
                  <span class="live" aria-hidden="true"></span>
                  {online.peers.length} máy online
                  <span class="chev" aria-hidden="true"><ChevronDown size={16} /></span>
                </button>
              {:else}
                <span class="muted">{snapshot.connected.peers_online} máy online</span>
              {/if}
            </div>
            {#if online.peers && showOnline}
              <ul id="online-list" class="online" transition:slide={drop()}>
                {#each online.peers as p, i (p.peer_id)}
                  <li in:fly|global={row(i)}>
                    <span class="peer-name" title={p.peer_name}>{p.peer_name}</span>
                    <span class="muted" title={p.user_name}>{p.user_name}</span>
                    <span class="muted ip">{p.ip}</span>
                  </li>
                {:else}
                  <li class="muted">Chưa có máy nào khác online</li>
                {/each}
              </ul>
            {/if}
          </section>
          {#if showInbox && transfers.view}
            <section class="card s2 inbox" role="status" data-glass="pane">
              {@render head(InboxIcon, "Hộp thư", `${transfers.view.inbox.by_sender.reduce((n, s) => n + s.files, 0)} file`)}
              {#each transfers.view.inbox.by_sender as s (s.name)}
                <p>Bạn có <strong>{s.files} file</strong> từ {s.name}</p>
                <button class="primary" onclick={() => ipc.inboxSave(s.batches).then(() => (page = "transfer"))}>Lưu về máy</button>
              {/each}
              <button class="link" onclick={() => ipc.inboxSkip()}>Bỏ qua</button>
            </section>
          {/if}
          {#if drives}
            <section class="card s6" data-glass="pane">
              {@render head(HardDrive, "Ổ mạng", `${drivesUp}/${drives.drives.length} đã kết nối`, () => (page = "drives"))}
              <ul class="drives">
                {#each drives.drives as d (d.kind)}
                  <li>
                    <button class="drive lg-inner {d.state}" onclick={() => (page = "drives")}>
                      <span class="letter">{d.letter}:</span>
                      <span class="drive-name" data-letter="{d.letter}:">{DRIVE_NAMES[d.kind].name}</span>
                      <span class="drive-state">{STATE_TEXT[d.state]}</span>
                    </button>
                  </li>
                {/each}
              </ul>
            </section>
          {/if}
          {#if showPinned && tools}
            <section class="card" class:s4={showNews} class:s6={!showNews} data-glass="pane">
              {@render head(Pin, "Công cụ ghim", "", () => (page = "tools"))}
              {#if !tools.drive_ready}<p class="muted">Ổ công cụ chưa sẵn sàng</p>{/if}
              <ToolGrid
                tools={pinnedTools}
                running={tools.running}
                ready={tools.drive_ready}
                onstarted={started}
                pinned={pinnedIds(tools)}
                onpin={(id) => togglePin(tools, id)}
              />
            </section>
          {/if}
          {#if showNews && tools}
            <section class="card announcement" class:s2={showPinned} class:s6={!showPinned} role="status" data-glass="pane">
              {@render head(Megaphone, "Thông báo")}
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
              <input type="checkbox" role="switch" bind:checked={background} onchange={() => ipc.backgroundSet(background)} />
              <span>
                Chạy nền khi đóng cửa sổ
                <small class="muted">Tắt thì đóng cửa sổ là thoát hẳn Flow</small>
              </span>
            </label>
            {#if canSend && transfers.view}
              <label class="toggle">
                <input
                  type="checkbox"
                  role="switch"
                  checked={transfers.view.receiving}
                  onchange={(e) => setReceive(e.currentTarget.checked)}
                />
                <span>
                  Nhận file
                  <small class="muted">Người khác gửi file trực tiếp cho bạn</small>
                </span>
              </label>
            {/if}
          </div>
          {#if receiveError}<p class="receive-error" role="alert">{receiveError}</p>{/if}
        </section>
      </div>
    {/if}
    {/key}
  </main>
  {#if scrolled}
    <button class="to-top" data-glass="pop" aria-label="Lên đầu trang" title="Lên đầu trang" onclick={toTop} transition:fade={open()}>
      <ArrowUp size={20} aria-hidden="true" />
    </button>
  {/if}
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
  /* Fixed rail: sticky ends with the page, so a long page would carry the rail up with it. */
  .shell {
    display: flex;
    align-items: flex-start;
    padding: 0 14px 12px 102px;
  }
  .side {
    position: fixed;
    top: 70px;
    bottom: 12px;
    left: 12px;
    z-index: 13;
    width: 76px;
    padding: 8px 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    /* scrolls on its own when the window is too short for every item; the wheel stays in the rail */
    overflow-x: hidden;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: none;
    /* same radius as the panes; items inside use 20 - 6px padding so the corners stay concentric */
    --lg-r-nav: 20px;
    border-radius: 20px;
  }
  .pill {
    position: absolute;
    top: 0;
    left: 6px;
    right: 6px;
    border-radius: 14px;
    background: color-mix(in srgb, var(--accent) 22%, transparent);
    opacity: 0;
    pointer-events: none;
    transition:
      transform 0.42s var(--spring),
      height 0.3s ease,
      opacity 0.2s;
  }
  .pill.show {
    opacity: 1;
  }
  :global(html[data-lg-moving]) .pill {
    transition: none;
  }
  .nav-item,
  .nav-user {
    flex: none;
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
    font-size: 11px;
    line-height: 1.3;
    text-align: center;
    white-space: nowrap;
    position: relative;
    border-radius: 14px;
    transition: var(--tap);
  }
  .nav-item:hover,
  .nav-user:hover {
    background: color-mix(in srgb, currentColor 8%, transparent);
  }
  .nav-item[aria-current],
  .nav-user[aria-current] {
    font-weight: 600;
  }
  .nav-user {
    margin-top: auto;
    padding: 8px 4px;
  }
  .nav-label {
    max-width: 62px;
    overflow: hidden;
    text-overflow: ellipsis;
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
  /* A sub-page scrolls inside its own pane, under a title row that stays put. */
  .page {
    --head-bg: color-mix(in srgb, var(--lg-surface, var(--bg)) 82%, transparent);
    max-height: calc(100vh - 82px);
    overflow-y: auto;
  }
  /* Paints the title row across the scrollbar gutter; a pane background does not scroll with the content. */
  :global(:root) .page[data-glass] {
    background-image:
      linear-gradient(var(--border), var(--border)),
      linear-gradient(var(--head-bg), var(--head-bg)) !important;
    background-position:
      right 0 top calc(var(--head-h, 0px) - 1px),
      right top !important;
    background-size:
      10px 1px,
      10px calc(var(--head-h, 0px) - 1px) !important;
    background-repeat: no-repeat !important;
  }
  :global(:root) .page::-webkit-scrollbar {
    width: 10px;
    background: transparent;
  }
  :global(:root) .page::-webkit-scrollbar-track {
    background: transparent;
    margin: calc(var(--head-h, 0px) + 4px) 0 12px;
  }
  :global(:root) .page::-webkit-scrollbar-thumb {
    border: 3px solid transparent;
    border-radius: 999px;
    background: color-mix(in srgb, var(--text) 30%, transparent) content-box;
    min-height: 44px;
  }
  :global(:root) .page::-webkit-scrollbar-thumb:hover {
    border-width: 2px;
  }
  .page > :global(section > :is(.head, header, h1:first-child)) {
    position: sticky;
    top: -20px;
    z-index: 5;
    max-width: none;
    margin: -20px -24px 12px;
    padding: 16px 24px 12px;
    border-radius: 16px 0 0 0;
    border-bottom: 1px solid var(--border);
    background: var(--head-bg);
    -webkit-backdrop-filter: blur(18px) saturate(1.4);
    backdrop-filter: blur(18px) saturate(1.4);
  }
  .page > :global(section > h1:first-child) {
    margin-bottom: 12px;
  }
  .to-top {
    position: fixed;
    right: 20px;
    bottom: 20px;
    z-index: 15;
    width: 44px;
    height: 44px;
    min-height: 0;
    padding: 0;
    display: grid;
    place-items: center;
    border-radius: 50%;
    box-shadow: 0 6px 20px rgb(0 0 0 / 0.25);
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
  .w-head {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 32px;
  }
  .w-head h2 {
    white-space: nowrap;
    font-size: 15px;
    font-weight: 650;
    letter-spacing: -0.01em;
    margin: 0;
  }
  .w-icon {
    width: 30px;
    height: 30px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 9px;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .w-meta {
    color: var(--muted);
    font-size: 13px;
  }
  .w-go {
    margin-left: auto;
    display: inline-flex;
    align-items: center;
    gap: 2px;
    min-height: 0;
    padding: 4px 6px 4px 10px;
    border: none;
    border-radius: 999px;
    background: none;
    color: var(--muted);
    font-size: 13px;
  }
  .w-go:hover {
    color: var(--text);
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
    flex: 1 1 220px;
    min-width: 0;
  }
  .status h1 {
    margin: 0;
  }
  .status p {
    margin: 0;
  }
  .online-btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding-right: 10px;
  }
  .live {
    position: relative;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ok);
  }
  .live::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: var(--ok);
    /* finite: an idle window draws no frames (SC-005) */
    animation: live 2s ease-out 3;
  }
  @keyframes live {
    to {
      transform: scale(2.6);
      opacity: 0;
    }
  }
  .chev {
    display: inline-grid;
    color: var(--muted);
    transition: transform 0.3s var(--spring);
  }
  .online-btn[aria-expanded="true"] .chev {
    transform: rotate(180deg);
  }
  .online {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  /* Fixed columns so every row lines up whatever the name lengths; long names end in an ellipsis. */
  .online li {
    display: grid;
    grid-template-columns: 200px minmax(0, 1fr) 128px;
    gap: 16px;
    padding: 6px 0;
    border-top: 1px solid var(--border);
  }
  .online li > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
  .toggle small {
    display: block;
    font-size: 13px;
  }
  .acc-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(280px, 100%), 1fr));
    gap: 14px;
    align-items: start;
  }
  .acard {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px 14px 14px;
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: var(--tile);
  }
  .acard.wide {
    grid-column: 1 / -1;
  }
  .acard p {
    margin: 0;
  }
  .acard-head {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 6px;
  }
  .acard-title {
    min-width: 0;
    flex: 1;
  }
  .acard-title h2 {
    font-size: 14px;
    font-weight: 600;
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .acard-title p {
    font-size: 12.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tile {
    width: 44px;
    height: 44px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 12px;
    color: var(--muted);
    background: color-mix(in srgb, var(--text) 7%, transparent);
  }
  .avatar-tile {
    color: var(--on-accent);
    background: var(--accent);
    font-weight: 700;
  }
  .head-btn {
    flex: none;
  }
  .version {
    font-size: 26px;
    font-weight: 650;
    font-family: var(--mono);
    letter-spacing: -0.02em;
  }
  .acts {
    margin-top: 6px;
  }
  .small {
    font-size: 12.5px;
  }
  .set-row {
    display: grid;
    grid-template-columns: 110px minmax(0, 1fr);
    align-items: center;
    gap: 12px;
    min-height: 48px;
    padding: 6px 0;
    margin: 0;
    font-weight: 400;
    border-top: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
  }
  .set-row.top {
    align-items: start;
    padding-top: 12px;
  }
  .set-label {
    font-weight: 600;
  }
  .set-row button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .indent {
    margin: -4px 0 6px 122px;
  }
  .range {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .range input {
    width: 240px;
    min-height: 0;
    padding: 0;
    accent-color: var(--accent);
  }
  .seg {
    display: flex;
    gap: 4px;
    justify-self: start;
  }
  .seg button[aria-pressed="true"] {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  .swatches {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(92px, 1fr));
    gap: 10px;
  }
  .swatches .swatch {
    display: grid;
    gap: 5px;
    min-height: 0;
    padding: 0;
    border: none;
    background: none;
    font-size: 12px;
    color: var(--muted);
    text-align: center;
  }
  .swatch:hover:not(:disabled) {
    background: none;
    color: var(--text);
  }
  .thumb {
    display: block;
    aspect-ratio: 16 / 10;
    border-radius: 10px;
    background: center / cover no-repeat;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text) 14%, transparent);
    transition: var(--tap);
  }
  .thumb.none {
    background-image: linear-gradient(168deg, var(--lg-sky-1, #b9d3f0), var(--lg-sky-2, #e9eef7) 46%, var(--lg-sky-3, #f5e9e2));
  }
  .thumb.clear {
    background-image: repeating-conic-gradient(
      color-mix(in srgb, var(--text) 22%, transparent) 0 25%,
      transparent 0 50%
    );
    background-size: 14px 14px;
  }
  .swatch[aria-pressed="true"] {
    color: var(--text);
    font-weight: 600;
  }
  .swatch[aria-pressed="true"] .thumb {
    box-shadow:
      0 0 0 2px var(--accent),
      0 4px 14px color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .swatch:hover:not(:disabled) .thumb {
    transform: translateY(-2px);
  }
</style>
