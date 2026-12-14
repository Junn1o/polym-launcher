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

<header class="bar {tone}">
  <span class="brand">{title}</span>
  <span class="dot"></span>
  <span class="text">{text}</span>
  {#if drives}
    <span class="drives" class:drive-error={drives.tone === "error"}>· {drives.text}</span>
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
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 16px;
    min-height: 48px;
    border-bottom: 1px solid var(--border);
    background: var(--neutral-bg);
  }
  .brand {
    text-transform: uppercase;
    font-weight: 700;
    letter-spacing: 0.08em;
    margin-right: 8px;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--muted);
  }
  .ok {
    background: var(--ok-bg);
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
    font-size: 12px;
  }
</style>
