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

  const tip = $derived(tool.description ? `${tool.name}\n${tool.description}` : tool.name);
</script>

<button class="tool" class:disabled {disabled} title={tip} onclick={onrun}>
  {#if running}
    <span class="spin" aria-hidden="true"><LoaderCircle size={16} /></span>
    <span class="sr-only">Đang chạy</span>
  {/if}
  <ToolIcon {tool} />
  <span class="name">{tool.name}</span>
  {#if tool.description}<span class="sr-only">{tool.description}</span>{/if}
</button>

<style>
  .tool {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: 120px;
    min-height: 104px;
    padding: 12px 8px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--panel);
    color: var(--text);
    cursor: pointer;
  }
  .tool:hover:not(:disabled) {
    border-color: var(--accent);
  }
  .tool.disabled {
    opacity: 0.45;
    cursor: default;
  }
  .name {
    width: 100%;
    font-size: 14px;
    text-align: center;
    overflow-wrap: anywhere;
  }
  .spin {
    position: absolute;
    top: 6px;
    right: 6px;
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
