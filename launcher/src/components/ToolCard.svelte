<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import type { ToolCard } from "../lib/ipc";
  import ToolIcon from "./ToolIcon.svelte";

  let {
    tool,
    running,
    disabled,
    onrun,
  }: { tool: ToolCard; running: boolean; disabled: boolean; onrun: () => void } = $props();

</script>

<button class="tool" class:disabled {disabled} onclick={onrun}>
  <ToolIcon {tool} size={28} />
  <span class="text">
    <span class="name">{tool.name}</span>
    {#if tool.description}<span class="desc">{tool.description}</span>{/if}
  </span>
  {#if running}
    <span class="spin" aria-hidden="true"><LoaderCircle size={16} /></span>
    <span class="sr-only">Đang chạy</span>
  {/if}
</button>

<style>
  .tool {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    min-height: 44px;
    padding: 6px 10px;
    border: none;
    border-radius: var(--radius);
    background: none;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  .tool:hover:not(:disabled) {
    background: var(--neutral-bg);
  }
  .tool.disabled {
    opacity: 0.55;
    cursor: default;
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .name {
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .desc {
    color: var(--muted);
    font-size: 13px;
  }
  .spin {
    margin-left: 4px;
    color: var(--accent);
    display: inline-flex;
    animation: spin 1s linear infinite;
  }
  @media (prefers-reduced-motion: reduce) {
    .spin {
      animation: none;
    }
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
