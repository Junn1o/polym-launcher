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
    <strong class="letter">{drive.letter}:</strong>
    <div class="info">
      <span class="name">{info.name}</span>
      <span class="muted">{info.access}</span>
      <p class="state">{STATE_TEXT[drive.state]}</p>
    </div>
    <div class="actions">
      {#if drive.state === "connected"}
        <button class="primary" onclick={() => ipc.drivesOpen(drive.kind)}><FolderOpen size={15} aria-hidden="true" />Mở</button>
      {/if}
      {#if !inPanel}
        <button disabled={!online || busy} onclick={() => ipc.drivesReconnect(drive.kind)}
          ><RefreshCw size={15} aria-hidden="true" />Kết nối lại</button
        >
      {/if}
      {#if !(inPanel && drive.error?.code === "DRIVE_LETTER_TAKEN")}
        <button disabled={busy} onclick={startPick}><ArrowLeftRight size={15} aria-hidden="true" />Đổi ký tự ổ</button>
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
          Ký tự mới
          <select bind:value={chosen}>
            {#each free as l (l)}
              <option value={l}>{l}:</option>
            {/each}
          </select>
        </label>
        <button onclick={change}>Đổi</button>
      {/if}
      <button class="link" onclick={() => (picking = false)}>Huỷ</button>
      {#if changeError}
        <ErrorPanel code={changeError} letter={drive.letter} drive={drive.kind} onretry={change} />
      {/if}
    </div>
  {/if}
</article>

<style>
  .drive {
    padding: 14px 16px;
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }
  .drive.error {
    border-color: color-mix(in srgb, var(--err) 45%, transparent);
  }
  .row {
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr) auto;
    align-items: center;
    column-gap: 14px;
  }
  @media (max-width: 760px) {
    .row {
      grid-template-columns: 56px minmax(0, 1fr);
      row-gap: 10px;
    }
    .actions {
      grid-column: 1 / -1;
      justify-content: flex-start !important;
    }
  }
  .actions button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .drive.error .state {
    color: var(--err);
    font-weight: 600;
  }
  .letter {
    display: grid;
    place-items: center;
    width: 56px;
    height: 56px;
    border-radius: 12px;
    background: color-mix(in srgb, currentColor 12%, transparent);
    font-family: var(--mono);
    font-size: 28px;
    letter-spacing: -0.12em;
    font-weight: 600;
    line-height: 1;
  }
  .drive.connected .letter {
    color: var(--ok);
  }
  .drive.error .letter {
    color: var(--err);
  }
  .name {
    font-weight: 600;
    margin-right: 6px;
  }
  .state {
    margin: 0;
    font-size: 13px;
    color: var(--muted);
  }
  .actions,
  .pick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .actions {
    justify-content: flex-end;
    margin-top: 0;
  }
  .pick {
    margin: 12px 0 0 70px;
  }
</style>
