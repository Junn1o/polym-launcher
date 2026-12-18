<script lang="ts">
  import DriveCard from "../components/DriveCard.svelte";
  import { ipc, type DrivesSnapshot } from "../lib/ipc";

  let { drives, online }: { drives: DrivesSnapshot; online: boolean } = $props();
</script>

<section>
  <div class="head">
    <h1>Ổ mạng</h1>
    <button disabled={!online || drives.busy} onclick={() => ipc.drivesReconnect(null)}>
      Kết nối lại tất cả
    </button>
  </div>
  <div class="list">
    {#each drives.drives as drive (drive.kind)}
      <DriveCard {drive} {online} busy={drives.busy} />
    {/each}
  </div>
</section>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 16px;
  }
  .list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(300px, 100%), 1fr));
    gap: 8px;
  }
</style>
