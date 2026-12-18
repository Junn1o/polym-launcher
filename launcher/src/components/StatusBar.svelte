<script lang="ts">
  import type { Tone } from "../lib/ipc";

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
</script>

<header class="bar {tone}" data-glass="bar">
  <span class="brand">{title}</span>
  <span class="dot"></span>
  <span class="text" title={text}>{text}</span>
  {#if drives}
    <span class="drives" title={drives.text} class:drive-error={drives.tone === "error"}>· {drives.text}</span>
  {/if}
  {#if tone === "error"}
    <button class="fix" onclick={onfix}>Sửa giúp tôi</button>
  {/if}
  <span class="end">
    {#if onupdate}<button class="link" onclick={onupdate}>Có bản mới</button>{/if}
    {#if version}<span class="version muted">v{version}</span>{/if}
  </span>
</header>

<style>
  .bar {
    position: sticky;
    top: 10px;
    z-index: 14;
    margin: 10px 12px 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 8px 18px;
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
  .version {
    font-size: 13px;
  }
</style>
