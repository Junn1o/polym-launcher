<script lang="ts">
  import type { Snapshot } from "../lib/ipc";

  let { snapshot }: { snapshot: Snapshot } = $props();
</script>

<section class="rename">
  <h2>Đổi tên</h2>
  <article class="card">
    <h3>Tên trong mạng</h3>
  </article>
  <article class="card">
    <h3>Tên máy</h3>
  </article>
</section>