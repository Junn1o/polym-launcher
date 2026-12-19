<script lang="ts">
  import { ipc, type Snapshot } from "../lib/ipc";

  let { snapshot }: { snapshot: Snapshot } = $props();
</script>

<section class="screen">
  <h1>Chào bạn</h1>
  {#if snapshot.notice === "session_expired"}
    <p class="notice">Phiên đăng nhập đã hết. Hãy đăng nhập lại</p>
  {:else if snapshot.notice === "login_incomplete"}
    <p class="notice">Đăng nhập chưa xong. Hãy thử lại</p>
  {:else if snapshot.notice === "disconnected"}
    <p class="notice">Đã ngắt kết nối. Bấm "Kết nối" để vào lại</p>
  {/if}
  <p>Đăng nhập để kết nối tới server. Nếu admin gửi cho bạn link mời, hãy chọn "Đăng ký bằng link mời".</p>
  <div class="actions">
    <button class="primary" onclick={() => ipc.loginStart()}
      >{snapshot.notice === "disconnected" ? "Kết nối" : "Đăng nhập"}</button
    >
    <button onclick={() => ipc.registerOpen()}>Đăng ký bằng link mời</button>
  </div>
  <button class="link" onclick={() => ipc.resetOpen()}>Quên mật khẩu?</button>
</section>
