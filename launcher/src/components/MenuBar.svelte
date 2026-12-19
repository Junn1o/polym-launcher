<script lang="ts">
  import { onMount } from "svelte";
  import ClassicMenu, { type MenuEntry } from "./ClassicMenu.svelte";
  import { ipc } from "../lib/ipc";
  import { PAGE_LABELS } from "../lib/nav";
  import { screen } from "../lib/screen.svelte";

  let { version = null }: { version?: string | null } = $props();

  let open = $state<number | null>(null);
  let keys = $state(false);
  let bar = $state<HTMLElement>();

  const menus = $derived<{ label: string; key: string; at: number; entries: MenuEntry[] }[]>([
    {
      label: "Tệp",
      key: "T",
      at: 0,
      entries: [
        { label: "Làm mới", icon: "refresh", disabled: !screen.refresh, run: () => screen.refresh?.() },
        { label: "Ngắt kết nối", icon: "offline", disabled: !screen.go, run: () => void ipc.disconnect() },
        "separator",
        { label: "Thoát", run: () => void ipc.appQuit() },
      ],
    },
    {
      label: "Xem",
      key: "X",
      at: 0,
      entries: screen.go
        ? [
            ...screen.items
              .filter((i) => i.on)
              .map((i) => ({ label: i.label, icon: i.classicIcon, current: screen.page === i.id, run: () => screen.go?.(i.id) })),
            { label: PAGE_LABELS.account, icon: "account" as const, current: screen.page === "account", run: () => screen.go?.("account") },
          ]
        : [{ label: "Chưa có màn nào để chọn", disabled: true, run: () => {} }],
    },
    {
      label: "Trợ giúp",
      key: "G",
      at: 4,
      entries: [{ label: version ? `Phiên bản ${version}` : "Phiên bản", icon: "info", disabled: true, run: () => {} }],
    },
  ]);

  const tops = () => [...(bar?.querySelectorAll<HTMLButtonElement>(".top") ?? [])];

  function show(i: number) {
    open = (i + menus.length) % menus.length;
    tops()[open]?.focus();
  }

  function onkeydown(e: KeyboardEvent) {
    const at = tops().indexOf(document.activeElement as HTMLButtonElement);
    const cur = open ?? at;
    if (cur < 0) return;
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      e.preventDefault();
      const next = cur + (e.key === "ArrowRight" ? 1 : -1);
      if (open !== null) show(next);
      else tops()[(next + menus.length) % menus.length]?.focus();
    } else if (open === null && (e.key === "ArrowDown" || e.key === "Enter" || e.key === " ")) {
      e.preventDefault();
      show(cur);
    } else if (e.key === "Escape") {
      keys = false;
      (document.activeElement as HTMLElement)?.blur();
    }
  }

  // Alt alone shows the access-key underlines and moves focus to the bar; Alt+letter opens that menu.
  onMount(() => {
    let alone = false;
    const down = (e: KeyboardEvent) => {
      if (e.key === "Alt") {
        alone = true;
        return;
      }
      alone = false;
      if (!e.altKey) return;
      const i = menus.findIndex((m) => m.key.toLowerCase() === e.key.toLowerCase());
      if (i < 0) return;
      e.preventDefault();
      keys = true;
      show(i);
    };
    const up = (e: KeyboardEvent) => {
      if (e.key !== "Alt" || !alone) return;
      e.preventDefault();
      keys = !keys;
      if (keys) tops()[0]?.focus();
      else (document.activeElement as HTMLElement)?.blur();
    };
    addEventListener("keydown", down, true);
    addEventListener("keyup", up, true);
    return () => {
      removeEventListener("keydown", down, true);
      removeEventListener("keyup", up, true);
    };
  });
</script>

<div class="menubar" class:keys role="menubar" aria-label="Thanh menu" tabindex="-1" bind:this={bar} {onkeydown}>
  {#each menus as m, i (m.label)}
    <div class="slot">
      <button
        class="top"
        role="menuitem"
        aria-haspopup="menu"
        aria-expanded={open === i}
        aria-keyshortcuts="Alt+{m.key}"
        tabindex={i === 0 ? 0 : -1}
        onclick={() => (open === i ? (open = null) : show(i))}
        onpointerenter={() => open !== null && open !== i && show(i)}
      >
{m.label.slice(0, m.at)}<u>{m.label[m.at]}</u>{m.label.slice(m.at + 1)}
      </button>
      {#if open === i}
        <ClassicMenu
          entries={m.entries}
          label={m.label}
          onclose={(refocus) => {
            open = null;
            if (refocus) tops()[i]?.focus();
          }}
        />
      {/if}
    </div>
  {/each}
</div>

<style>
  .menubar {
    position: sticky;
    top: 25px;
    z-index: 13;
    display: flex;
    gap: 0;
    margin: 0 3px;
    padding: 1px 0;
    background: var(--c-face);
  }
  .slot {
    position: relative;
  }
  .slot :global(.cmenu) {
    top: 100%;
    left: 0;
  }
  .top {
    border: 0;
    border-radius: 0;
    min-height: 18px;
    padding: 1px 7px;
    background: none;
    box-shadow: none;
  }
  .top:hover,
  .top[aria-expanded="true"] {
    box-shadow: inset -1px -1px var(--c-shadow), inset 1px 1px var(--c-light);
  }
  .top[aria-expanded="true"] {
    box-shadow: inset -1px -1px var(--c-light), inset 1px 1px var(--c-shadow);
    padding: 2px 6px 0 8px;
  }
  .top:focus-visible {
    outline: none;
    background: var(--c-select);
    color: var(--c-select-text);
  }
  u {
    text-decoration: none;
  }
  .keys u {
    text-decoration: underline;
  }
</style>
