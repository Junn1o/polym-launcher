<script lang="ts">
  import DriveCard from "../components/DriveCard.svelte";
  import { ipc, type DrivesSnapshot } from "../lib/ipc";

  let { drives, online }: { drives: DrivesSnapshot; online: boolean } = $props();
</script>

<section>
  <div class="head">
    <h1>Ổ mạng</h1>
    <button class="primary" disabled={!online || drives.busy} onclick={() => ipc.drivesReconnect(null)}>
      Kết nối lại tất cả
    </button>
  </div>
  {#each drives.drives as drive (drive.kind)}
    <DriveCard {drive} {online} busy={drives.busy} />
  {/each}
</section>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    max-width: 520px;
    margin-bottom: 16px;
  }
</style>
