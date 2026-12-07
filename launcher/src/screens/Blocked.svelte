<script lang="ts">
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import { ipc } from "../lib/ipc";
</script>

<section class="screen">
  <h1>Tài khoản bị khoá</h1>
  <ErrorPanel code="ACCOUNT_BLOCKED" onretry={() => ipc.retry()} />
</section>
