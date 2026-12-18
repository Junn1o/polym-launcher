<script lang="ts">
  import ArrowLeftRight from "@lucide/svelte/icons/arrow-left-right";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import { DRIVE_NAMES, STATE_TEXT } from "../lib/drives";
  import ErrorPanel from "./ErrorPanel.svelte";
  import { errorCode, ipc, type DriveStatus, type ErrorCode } from "../lib/ipc";

  let { drive, online, busy }: { drive: DriveStatus; online: boolean; busy: boolean } = $props();

  let picking = $state(false);
  let free = $state<string[]>([]);
  let chosen = $state("");
  let changeError = $state<ErrorCode | null>(null);

  const info = $derived(DRIVE_NAMES[drive.kind]);
  // The error panel already offers retry (and the letter change when the letter is taken).
  const inPanel = $derived(drive.state === "error" && !!drive.error);
  const extra = $derived(
    drive.error?.code === "DRIVE_LETTER_TAKEN"
      ? { label: "Đổi ký tự ổ", onclick: startPick }
      : drive.error?.code === "SMB_CONFLICT"
        ? { label: "Gỡ kết nối cũ và thử lại", onclick: () => ipc.drivesClearConflict() }
        : undefined,
  );

  async function startPick() {
    changeError = null;
    free = await ipc.drivesFreeLetters().catch(() => []);
    chosen = free[0] ?? "";
    picking = true;
  }

  async function change() {
    if (!chosen) return;
    try {
      await ipc.drivesChangeLetter(drive.kind, chosen);
      picking = false;
    } catch (e) {
      changeError = errorCode(e);
    }
  }
</script>

<article class="drive {drive.state}">
  <div class="row">
    <button
      class="open"
      disabled={drive.state !== "connected"}
      onclick={() => ipc.drivesOpen(drive.kind)}
      aria-label="Mở ổ {drive.letter}: {info.name}"
      title={drive.state === "connected" ? "Mở trong Explorer" : undefined}
    >
      <span class="tile"><span class="letter">{drive.letter}:</span></span>
      <span class="text">
        <span class="name">{info.name} <span class="access">{info.access}</span></span>
        <span class="desc state">{STATE_TEXT[drive.state]}</span>
      </span>
      {#if drive.state === "connected"}<span class="go" aria-hidden="true"><FolderOpen size={14} /></span>{/if}
    </button>
    <div class="acts">
      {#if !inPanel}
        <button
          class="icon"
          disabled={!online || busy}
          onclick={() => ipc.drivesReconnect(drive.kind)}
          aria-label="Kết nối lại ổ {drive.letter}:"
          title="Kết nối lại"><RefreshCw size={16} aria-hidden="true" /></button
        >
      {/if}
      {#if !(inPanel && drive.error?.code === "DRIVE_LETTER_TAKEN")}
        <button class="icon" disabled={busy} onclick={startPick} aria-label="Đổi ký tự ổ {drive.letter}:" title="Đổi ký tự ổ"
          ><ArrowLeftRight size={16} aria-hidden="true" /></button
        >
      {/if}
    </div>
  </div>
  {#if drive.state === "error" && drive.error}
    <ErrorPanel
      code={drive.error.code}
      letter={drive.letter}
      drive={drive.kind}
      {extra}
      onretry={() => ipc.drivesReconnect(drive.kind)}
    />
  {/if}
  {#if picking}
    <div class="pick">
      {#if free.length === 0}
        <p class="muted">Không còn ký tự ổ trống trên máy</p>
      {:else}
        <label>
          <span class="muted">Ký tự mới</span>
          <select class="lg-field" bind:value={chosen}>
            {#each free as l (l)}
              <option value={l}>{l}:</option>
            {/each}
          </select>
        </label>
        <button class="primary" onclick={change}>Đổi</button>
      {/if}
      <button onclick={() => (picking = false)}>Huỷ</button>
      {#if changeError}
        <ErrorPanel code={changeError} letter={drive.letter} drive={drive.kind} onretry={change} />
      {/if}
    </div>
  {/if}
</article>

<style>
  .drive {
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
    transition: var(--tap);
  }
  .drive:not(.error):has(.open:hover:not(:disabled)) {
    background: color-mix(in srgb, var(--text) 8%, transparent);
    border-color: color-mix(in srgb, var(--accent) 45%, transparent);
  }
  .drive:has(.open:active:not(:disabled)) {
    transform: var(--press-card);
  }
  .drive.error {
    border-color: color-mix(in srgb, var(--err) 45%, transparent);
  }
  .row {
    display: flex;
    align-items: center;
    padding-right: 8px;
  }
  .open {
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
  }
  .drive .open:hover:not(:disabled) {
    background: none;
  }
  .drive .open:active:not(:disabled) {
    transform: none;
  }
  .drive .open:disabled {
    opacity: 1;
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
  .letter {
    font-family: var(--mono);
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.08em;
    color: var(--muted);
  }
  .drive.connected .letter {
    color: var(--ok);
  }
  .drive.error .letter {
    color: var(--err);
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
  .access {
    margin-left: 4px;
    font-weight: 400;
    font-size: 12.5px;
    color: var(--muted);
  }
  .desc {
    color: var(--muted);
    font-size: 12.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .drive.error .state {
    color: var(--err);
    font-weight: 600;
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
    transition: var(--tap);
  }
  .open:is(:hover, :focus-visible) .go {
    opacity: 1;
    transform: none;
  }
  .acts {
    display: flex;
    gap: 2px;
  }
  .drive .icon {
    width: 34px;
    height: 34px;
    min-height: 0;
    padding: 0;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 50%;
    background: none;
    color: var(--muted);
  }
  .drive .icon:hover:not(:disabled) {
    color: var(--text);
  }
  .drive > :global(:not(.row)) {
    margin: 0 12px 12px;
  }
  .pick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding-top: 12px;
    border-top: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
  }
  .pick label {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 auto 0 0;
    font-weight: 400;
  }
  .pick p {
    margin: 0 auto 0 0;
  }
  /* same height and corners as the buttons beside it, in glass and flat modes */
  .pick select.lg-field {
    min-width: 84px;
    min-height: 36px;
    padding: 6px 30px 6px 12px;
    border-radius: var(--radius);
    font-family: var(--mono);
    font-weight: 600;
  }
</style>
