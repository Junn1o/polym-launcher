<script lang="ts">
  import type { Tone } from "../lib/ipc";
  import { look } from "../lib/appearance.svelte";
  import WindowButtons from "./WindowButtons.svelte";
  import { iconSvg } from "../lib/classicIcons";
  import { screen } from "../lib/screen.svelte";

  let {
    tone,
    text,
    drives = null,
    title = "Polym",
    version = null,
    onupdate = null,
    onfix,
  }: {
    tone: Tone;
    text: string;
    drives?: { tone: Tone; text: string } | null;
    title?: string;
    version?: string | null;
    onupdate?: (() => void) | null;
    onfix: () => void;
  } = $props();
  // undefined drops the attribute, so a "native" frame (research R2, option B) leaves the bar inert.
  $effect(() => {
    const set = () => document.documentElement.toggleAttribute("data-inactive", !document.hasFocus());
    set();
    addEventListener("focus", set);
    addEventListener("blur", set);
    return () => {
      removeEventListener("focus", set);
      removeEventListener("blur", set);
    };
  });
  const drag = $derived(look.frame === "custom" ? "" : undefined);
</script>

{#if look.decision.mode === "classic"}
  <!-- Classic: a plain title bar; the status moves to the taskbar tray (contracts/classic-ui.md). -->
  <header class="ctitle" data-tauri-drag-region={drag}>
    <span class="cicon" aria-hidden="true">{@html iconSvg("logo")}</span>
    <span class="cname" data-tauri-drag-region={drag}>{title}{screen.name ? ` – ${screen.name}` : ""}</span>
    {#if look.frame === "custom"}<WindowButtons classic />{/if}
  </header>
{:else}
<header class="bar {tone}" data-glass="bar" data-tauri-drag-region={drag}>
  <span class="brand" data-tauri-drag-region={drag}>{title}</span>
  <span class="dot"></span>
  <span class="text" title={text} data-tauri-drag-region={drag}>{text}</span>
  {#if drives}
    <span class="drives" title={drives.text} class:drive-error={drives.tone === "error"} data-tauri-drag-region={drag}
      >· {drives.text}</span
    >
  {/if}
  {#if tone === "error"}
    <button class="fix" onclick={onfix}>Sửa giúp tôi</button>
  {/if}
  <span class="end" data-tauri-drag-region={drag}>
    {#if onupdate}<button class="link" onclick={onupdate}>Có bản mới</button>{/if}
    {#if version}<span class="version muted" data-tauri-drag-region={drag}>v{version}</span>{/if}
  </span>
  {#if look.frame === "custom"}<WindowButtons />{/if}
</header>
{/if}

<style>
  .ctitle {
    position: sticky;
    top: 0;
    z-index: 14;
    display: flex;
    align-items: center;
    gap: 3px;
    height: 22px;
    margin: 3px 3px 0;
    padding: 0 2px 0 3px;
    background: linear-gradient(90deg, var(--c-title-a), var(--c-title-b));
    color: #fff;
    font-weight: 700;
    user-select: none;
  }
  :global(:root[data-inactive]) .ctitle {
    background: linear-gradient(90deg, var(--c-title-off-a), var(--c-title-off-b));
  }
  .cicon {
    display: grid;
    flex: none;
    width: 16px;
    height: 16px;
  }
  .cname {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .bar {
    position: sticky;
    top: 10px;
    z-index: 14;
    margin: 10px 12px 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 8px 8px 18px;
    min-height: 48px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--bg);
  }
  .brand {
    text-transform: uppercase;
    font-weight: 600;
    letter-spacing: 0.08em;
    margin-right: 8px;
  }
  .text,
  .drives {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .brand,
  .dot,
  .fix,
  .end {
    flex: none;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--muted);
  }
  .ok .dot {
    background: var(--ok);
  }
  .warning {
    background: var(--warn-bg);
  }
  .warning .dot {
    background: var(--warn);
  }
  .error {
    background: var(--err-bg);
  }
  .error .dot {
    background: var(--err);
  }
  .drive-error {
    color: var(--err);
    font-weight: 600;
  }
  .fix {
    margin-left: auto;
  }
  .end {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .fix + .end {
    margin-left: 8px;
  }
  .end + :global(.win-buttons) {
    margin-left: 4px;
  }
  .version {
    font-size: 13px;
  }
</style>
