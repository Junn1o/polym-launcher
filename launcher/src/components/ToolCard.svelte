<script lang="ts">
  import LoaderCircle from "@lucide/svelte/icons/loader-circle";
  import Pin from "@lucide/svelte/icons/pin";
  import Play from "@lucide/svelte/icons/play";
  import type { ToolCard } from "../lib/ipc";
  import ToolIcon from "./ToolIcon.svelte";

  let {
    tool,
    running,
    disabled,
    onrun,
    pinned = false,
    onpin = null,
  }: {
    tool: ToolCard;
    running: boolean;
    disabled: boolean;
    onrun: () => void;
    pinned?: boolean;
    onpin?: (() => void) | null;
  } = $props();

</script>

<div class="tool" class:running class:disabled class:pinned>
<button class="run" {disabled} onclick={onrun} title={tool.description || tool.name}>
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
{#if onpin}
  <button
    class="pin"
    aria-pressed={pinned}
    aria-label={pinned ? `Bỏ ghim ${tool.name} khỏi Trang chủ` : `Ghim ${tool.name} lên Trang chủ`}
    title={pinned ? "Bỏ ghim khỏi Trang chủ" : "Ghim lên Trang chủ"}
    onclick={onpin}
  >
    <Pin size={13} aria-hidden="true" />
  </button>
{/if}
</div>

<style>
  .tool {
    position: relative;
    display: flex;
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
    transition:
      background-color 0.15s,
      border-color 0.15s,
      transform 0.25s cubic-bezier(0.3, 1.35, 0.5, 1);
  }
  .run {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 64px;
    padding: 10px 12px;
    border: none;
    border-radius: 14px;
    background: none;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }
  /* beats the global button hover/press rules: the card itself carries those effects */
  .tool .run:hover:not(:disabled) {
    background: none;
  }
  .tool .run:active:not(:disabled) {
    transform: none;
  }
  .pin {
    position: absolute;
    top: 4px;
    left: 4px;
    width: 22px;
    height: 22px;
    min-height: 0;
    padding: 0;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 50%;
    background: color-mix(in srgb, var(--bg) 75%, transparent);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.25);
    color: var(--muted);
    opacity: 0;
    transition:
      opacity 0.15s,
      color 0.15s,
      transform 0.25s cubic-bezier(0.3, 1.35, 0.5, 1);
  }
  .tool:is(:hover, :focus-within) .pin,
  .pin[aria-pressed="true"] {
    opacity: 1;
  }
  .pin[aria-pressed="true"] {
    color: var(--accent);
    transform: rotate(-30deg);
  }
  .pin:hover {
    color: var(--text);
  }
  .tool:not(.disabled):hover {
    background: color-mix(in srgb, var(--text) 8%, transparent);
    border-color: color-mix(in srgb, var(--accent) 45%, transparent);
    transform: translateY(-1px);
  }
  .tool:not(.disabled):has(.run:active) {
    transform: scale(0.98);
  }
  .tool.running {
    border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .tool.disabled .run {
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
  .tool:not(.disabled):is(:hover, :focus-within) .go {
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
