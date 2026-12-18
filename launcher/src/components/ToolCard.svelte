<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Play from "@lucide/svelte/icons/play";
  import type { ToolCard } from "../lib/ipc";
  import ToolIcon from "./ToolIcon.svelte";

  let {
    tool,
    running,
    disabled,
    onrun,
  }: { tool: ToolCard; running: boolean; disabled: boolean; onrun: () => void } = $props();

</script>

<button class="tool" class:running class:disabled {disabled} onclick={onrun} title={tool.description || tool.name}>
  <span class="tile"><ToolIcon {tool} size={24} /></span>
  <span class="text">
    <span class="name">{tool.name}</span>
    {#if tool.description}<span class="desc">{tool.description}</span>{/if}
  </span>
  {#if running}
    <span class="state"><span class="spin" aria-hidden="true"><LoaderCircle size={14} /></span>Đang chạy</span>
  {:else}
    <span class="go" aria-hidden="true"><Play size={14} /></span>
  {/if}
</button>

<style>
  .tool {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 64px;
    padding: 10px 12px;
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition:
      background-color 0.15s,
      border-color 0.15s,
      transform 0.25s cubic-bezier(0.3, 1.35, 0.5, 1);
  }
  .tool:hover:not(:disabled) {
    background: color-mix(in srgb, var(--text) 8%, transparent);
    border-color: color-mix(in srgb, var(--accent) 45%, transparent);
    transform: translateY(-1px);
  }
  .tool:active:not(:disabled) {
    transform: scale(0.98);
  }
  .tool.running {
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .tool.disabled {
    opacity: 0.55;
    cursor: default;
  }
  .tile {
    width: 44px;
    height: 44px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 12px;
    background: color-mix(in srgb, var(--text) 7%, transparent);
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .desc {
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.35;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .go {
    width: 28px;
    height: 28px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
    opacity: 0;
    transform: translateX(-4px) scale(0.85);
    transition:
      opacity 0.15s,
      transform 0.25s cubic-bezier(0.3, 1.35, 0.5, 1);
  }
  .tool:is(:hover, :focus-visible):not(:disabled) .go {
    opacity: 1;
    transform: none;
  }
  .state {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 9px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }
  .spin {
    display: inline-flex;
    animation: spin 1s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
