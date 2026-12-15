<script lang="ts">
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
  <header>
    <strong class="letter">{drive.letter}:</strong>
    <span class="name">{info.name}</span>
    <span class="muted">{info.access}</span>
  </header>
  <p class="state">{STATE_TEXT[drive.state]}</p>
  {#if drive.state === "error" && drive.error}
    <ErrorPanel
      code={drive.error.code}
      letter={drive.letter}
      drive={drive.kind}
      {extra}
      onretry={() => ipc.drivesReconnect(drive.kind)}
    />
  {/if}
  <div class="actions">
    {#if drive.state === "connected"}
      <button onclick={() => ipc.drivesOpen(drive.kind)}>Mở</button>
    {/if}
    {#if !inPanel}
      <button disabled={!online || busy} onclick={() => ipc.drivesReconnect(drive.kind)}>Kết nối lại</button>
    {/if}
    {#if !(inPanel && drive.error?.code === "DRIVE_LETTER_TAKEN")}
      <button class="link" disabled={busy} onclick={startPick}>Đổi ký tự ổ</button>
    {/if}
  </div>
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
    border-top: 1px solid var(--border);
    padding: 18px 0;
    max-width: 640px;
  }
  .drive.error .state {
    color: var(--err);
    font-weight: 600;
  }
  header {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  .letter {
    font-family: var(--mono);
    font-size: 34px;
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
  .state {
    margin: 6px 0 10px;
  }
  .actions,
  .pick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .pick {
    margin-top: 10px;
  }
</style>
