<script lang="ts" module>
  import type { ClassicIcon } from "../lib/classicIcons";

  export type MenuEntry =
    | { label: string; icon?: ClassicIcon; dot?: boolean; disabled?: boolean; current?: boolean; run: () => void }
    | "separator";
</script>

<script lang="ts">
  import { onMount, tick } from "svelte";
  import { iconSvg } from "../lib/classicIcons";

  let {
    entries,
    label,
    onclose,
    big = false,
  }: { entries: MenuEntry[]; label: string; onclose: (refocus: boolean) => void; big?: boolean } = $props();
  let list = $state<HTMLElement>();

  const items = () => [...(list?.querySelectorAll<HTMLElement>('[role="menuitem"]:not([aria-disabled="true"])') ?? [])];

  function move(step: number | "first" | "last") {
    const all = items();
    if (!all.length) return;
    const at = all.indexOf(document.activeElement as HTMLElement);
    const next = step === "first" ? 0 : step === "last" ? all.length - 1 : (at + step + all.length) % all.length;
    all[next].focus();
  }

  function onkeydown(e: KeyboardEvent) {
    const keys: Record<string, () => void> = {
      ArrowDown: () => move(1),
      ArrowUp: () => move(-1),
      Home: () => move("first"),
      End: () => move("last"),
      Escape: () => onclose(true),
      Tab: () => onclose(false),
    };
    const k = keys[e.key];
    if (!k) return;
    if (e.key !== "Tab") e.preventDefault();
    e.stopPropagation();
    k();
  }

  onMount(() => {
    void tick().then(() => move("first"));
    const outside = (e: PointerEvent) => {
      if (!list?.parentElement?.contains(e.target as Node)) onclose(false);
    };
    document.addEventListener("pointerdown", outside, true);
    return () => document.removeEventListener("pointerdown", outside, true);
  });
</script>

<div class="cmenu" class:big role="menu" aria-label={label} tabindex="-1" bind:this={list} {onkeydown}>
  {#each entries as e, i (i)}
    {#if e === "separator"}
      <div class="sep" role="separator"></div>
    {:else}
      <button
        role="menuitem"
        class:current={e.current}
        aria-disabled={e.disabled ? "true" : undefined}
        tabindex="-1"
        onpointerenter={(ev) => !e.disabled && ev.currentTarget.focus()}
        onclick={() => {
          if (e.disabled) return;
          onclose(false);
          e.run();
        }}
      >
        {#if e.icon}<span class="mi" aria-hidden="true">{@html iconSvg(e.icon)}</span>{/if}
        <span class="ml">{e.label}</span>
        {#if e.dot}<span class="mdot" aria-label="có việc cần xem"></span>{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .cmenu {
    position: absolute;
    z-index: 40;
    display: flex;
    flex-direction: column;
    min-width: 160px;
    padding: 3px;
    background: var(--c-face);
    box-shadow: var(--raised), 1px 1px 0 var(--c-dark);
    color: var(--c-text);
  }
  .cmenu button {
    border: 0;
    border-radius: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 20px;
    padding: 2px 20px 2px 6px;
    background: none;
    box-shadow: none;
    text-align: left;
    white-space: nowrap;
  }
  .big button {
    min-height: 32px;
    padding: 4px 24px 4px 6px;
  }
  :global(:root) .cmenu button[role="menuitem"]:is(:hover, :focus) {
    background: var(--c-select);
    color: var(--c-select-text);
    box-shadow: none;
    outline: none;
  }
  .cmenu button[aria-disabled="true"] {
    color: var(--c-shadow);
    text-shadow: 1px 1px var(--c-light);
  }
  :global(:root) .cmenu button[role="menuitem"][aria-disabled="true"]:is(:hover, :focus) {
    background: none;
    color: var(--c-shadow);
  }
  .cmenu button.current .ml {
    font-weight: 700;
  }
  .mi {
    display: grid;
    width: 16px;
    height: 16px;
  }
  .big .mi {
    width: 24px;
    height: 24px;
  }
  .mdot {
    width: 6px;
    height: 6px;
    margin-left: auto;
    background: #c00000;
  }
  .sep {
    height: 2px;
    margin: 3px 2px;
    box-shadow: inset 0 1px var(--c-shadow), inset 0 -1px var(--c-light);
  }
</style>
