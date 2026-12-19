<script lang="ts">
  import { onMount } from "svelte";
  import ClassicMenu, { type MenuEntry } from "./ClassicMenu.svelte";
  import { iconSvg } from "../lib/classicIcons";
  import { ipc, type Tone } from "../lib/ipc";
  import { PAGE_LABELS } from "../lib/nav";
  import { screen } from "../lib/screen.svelte";

  let {
    tone,
    text,
    drives = null,
    version = null,
    onupdate = null,
    onfix = null,
  }: {
    tone: Tone;
    text: string;
    drives?: { tone: Tone; text: string } | null;
    version?: string | null;
    onupdate?: (() => void) | null;
    onfix?: (() => void) | null;
  } = $props();

  let open = $state(false);
  let startBtn = $state<HTMLButtonElement>();
  let clock = $state("");

  const go = (id: Parameters<NonNullable<typeof screen.go>>[0]) => () => screen.go?.(id);
  const entries = $derived<MenuEntry[]>([
    ...screen.items
      .filter((i) => i.on)
      .map((i) => ({ label: i.label, icon: i.classicIcon, dot: i.dot, current: screen.page === i.id, run: go(i.id) })),
    ...(screen.go
      ? [{ label: PAGE_LABELS.account, icon: "account" as const, current: screen.page === "account", run: go("account") }]
      : []),
    ...(screen.go ? ["separator" as const] : []),
    { label: "Thoát", run: () => void ipc.appQuit() },
  ]);
  const tabs = $derived(
    screen.open.map((id) => {
      const i = screen.items.find((x) => x.id === id);
      return { id, label: PAGE_LABELS[id], icon: i?.classicIcon ?? ("account" as const) };
    }),
  );
  const tray = $derived([text, drives?.text, version ? `Phiên bản ${version}` : ""].filter(Boolean).join("\n"));

  // Ctrl+W closes the page on show, as the × on its button does; home stays (FR-005b).
  onMount(() => {
    const onkey = (e: KeyboardEvent) => {
      if (!e.ctrlKey || e.altKey || e.shiftKey || e.metaKey || e.key.toLowerCase() !== "w") return;
      e.preventDefault();
      if (screen.page && screen.page !== "home") screen.close?.(screen.page);
    };
    addEventListener("keydown", onkey);
    return () => removeEventListener("keydown", onkey);
  });

  // Minute ticks only: the idle window repaints once a minute at most (FR-018).
  onMount(() => {
    let t: ReturnType<typeof setTimeout>;
    const tickClock = () => {
      const now = new Date();
      clock = now.toLocaleTimeString("vi-VN", { hour: "2-digit", minute: "2-digit" });
      t = setTimeout(tickClock, 60_000 - (now.getSeconds() * 1000 + now.getMilliseconds()));
    };
    tickClock();
    return () => clearTimeout(t);
  });
</script>

<div class="taskbar" role="toolbar" aria-label="Thanh tác vụ">
  <div class="start-wrap">
    <button
      class="start"
      bind:this={startBtn}
      aria-haspopup="menu"
      aria-expanded={open}
      aria-pressed={open}
      onclick={() => (open = !open)}
    >
      <span class="ti" aria-hidden="true">{@html iconSvg("logo")}</span>Flow
    </button>
    {#if open}
      <div class="start-menu" class:banded={entries.length > 3}>
        {#if entries.length > 3}<span class="band" aria-hidden="true"><span>Flow</span></span>{/if}
        <ClassicMenu
          {entries}
          label="Menu Flow"
          big
          onclose={(refocus) => {
            open = false;
            if (refocus) startBtn?.focus();
          }}
        />
      </div>
    {/if}
  </div>
  <span class="grip" aria-hidden="true"></span>
  <div class="tasks">
    {#each tabs as t (t.id)}
      <div class="task" class:on={screen.page === t.id}>
        <button
          class="task-go"
          aria-current={screen.page === t.id ? "page" : undefined}
          title={t.label}
          onclick={() => screen.go?.(t.id)}
        >
          <span class="ti" aria-hidden="true">{@html iconSvg(t.icon)}</span><span class="tl">{t.label}</span>
        </button>
        {#if t.id !== "home"}
          <button
            class="task-x"
            aria-label="Đóng {t.label}"
            aria-keyshortcuts={screen.page === t.id ? "Control+W" : undefined}
            title="Đóng (Ctrl+W)"
            onclick={() => screen.close?.(t.id)}>
            {@html iconSvg("close")}
          </button>
        {/if}
      </div>
    {/each}
  </div>
  <div class="tray" title={tray}>
    {#if tone === "error" && onfix}<button class="fix" onclick={onfix}>Sửa giúp tôi</button>{/if}
    {#if onupdate}<button class="tray-btn" onclick={onupdate} title="Có bản mới">Có bản mới</button>{/if}
    <span class="ti" role="img" aria-label={text}>{@html iconSvg(tone === "ok" ? "online" : "offline")}</span>
    {#if drives?.tone === "error"}
      <span class="ti" role="img" aria-label={drives.text}>{@html iconSvg("warning")}</span>
    {/if}
    <span class="sr-only">{text}{drives ? `. ${drives.text}` : ""}</span>
    <span class="clock">{clock}</span>
  </div>
</div>

<style>
  .taskbar {
    position: fixed;
    z-index: 30;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: 4px;
    height: 28px;
    padding: 2px;
    background: var(--c-face);
    box-shadow: inset 0 1px var(--c-hi2), inset 0 2px var(--c-light);
  }
  .start-wrap {
    position: relative;
  }
  .start {
    display: flex;
    align-items: center;
    gap: 3px;
    height: 22px;
    min-height: 0;
    padding: 2px 6px 2px 3px;
    font-weight: 700;
  }
  .start-menu {
    position: absolute;
    bottom: 26px;
    left: 0;
    display: flex;
  }
  .start-menu :global(.cmenu) {
    position: relative;
  }
  .banded :global(.cmenu) {
    padding-left: 28px;
  }
  .band {
    position: absolute;
    z-index: 41;
    left: 3px;
    top: 3px;
    bottom: 3px;
    width: 24px;
    display: flex;
    align-items: center;
    justify-content: flex-start;
    padding-bottom: 8px;
    background: linear-gradient(0deg, var(--c-title-a), var(--c-title-b));
    color: #fff;
    font-size: 24px;
    line-height: 24px;
    letter-spacing: 2px;
    text-shadow: 2px 0 0 currentColor;
    writing-mode: sideways-lr;
    pointer-events: none;
  }
  .band > span {
    filter: url(#crisp-text);
  }
  .grip {
    width: 3px;
    height: 20px;
    box-shadow: inset 1px 0 var(--c-light), inset -1px 0 var(--c-shadow);
  }
  .tasks {
    display: flex;
    flex: 1;
    gap: 3px;
    min-width: 0;
    overflow: hidden;
  }
  .task {
    position: relative;
    display: flex;
    flex: 0 1 160px;
    min-width: 44px;
    height: 22px;
  }
  .task-go {
    display: flex;
    align-items: center;
    gap: 3px;
    width: 100%;
    min-width: 0;
    height: 22px;
    min-height: 0;
    padding: 3px 22px 3px 3px;
    font-weight: 700;
  }
  .task:not(:has(.task-x)) .task-go {
    padding-right: 6px;
  }
  .task-x {
    position: absolute;
    top: 4px;
    right: 3px;
    display: flex;
    align-items: center;
    justify-content: flex-start;
    width: 16px;
    height: 14px;
    min-height: 0;
    padding: 0 0 0 3px;
  }
  .task-x :global(svg) {
    width: 8px;
    height: 8px;
  }
  .tl {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .ti {
    display: grid;
    flex: none;
    width: 16px;
    height: 16px;
  }
  .tray {
    display: flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    margin-left: auto;
    padding: 0 6px 0 4px;
    box-shadow: inset -1px -1px var(--c-light), inset 1px 1px var(--c-shadow);
  }
  .tray-btn,
  .fix {
    height: 18px;
    min-height: 0;
    padding: 0 6px;
  }
  .clock {
    min-width: 34px;
    text-align: right;
  }
  @media (max-width: 719px) {
    .task {
      flex-basis: 44px;
    }
    .tl {
      display: none;
    }
  }
</style>
