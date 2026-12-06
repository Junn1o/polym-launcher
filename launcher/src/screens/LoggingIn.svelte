<script lang="ts">
  import { ipc, type Snapshot } from "../lib/ipc";

  let { snapshot }: { snapshot: Snapshot } = $props();
</script>

<section class="screen">
  <h1>Đăng nhập</h1>
  {#if snapshot.email}
    <p>
      Hãy đăng nhập trong cửa sổ trình duyệt bằng email <strong>{snapshot.email}</strong> và mật khẩu bạn vừa
      đặt
    </p>
  {:else}
    <p>Hãy đăng nhập trong cửa sổ trình duyệt vừa mở</p>
  {/if}
  <p class="muted">Đăng nhập xong, launcher sẽ tự kết nối.</p>
  <div class="actions">
    <button class="primary" onclick={() => ipc.loginReopenBrowser()}>Mở lại trình duyệt</button>
  </div>
</section>
