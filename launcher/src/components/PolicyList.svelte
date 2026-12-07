<script lang="ts">
  import type { PolicyReport } from "../lib/ipc";

  let { report }: { report: PolicyReport } = $props();

  const always: [keyof PolicyReport, string][] = [
    ["min_len", "Ít nhất 8 ký tự"],
    ["upper", "Có chữ hoa"],
    ["digit", "Có chữ số"],
    ["special", "Có ký tự đặc biệt (ví dụ ! @ # hoặc dấu cách)"],
    ["matches", "Hai ô mật khẩu khớp nhau"],
  ];
  const onlyWhenWrong: [keyof PolicyReport, string][] = [
    ["max_len", "Tối đa 128 ký tự"],
    ["no_control", "Không chứa ký tự xuống dòng"],
  ];
</script>

<ul class="policy" aria-live="polite">
  {#each always as [key, label]}
    <li class:ok={report[key]}>
      <span class="mark" aria-hidden="true">{report[key] ? "✓" : "○"}</span>
      {label}
      <span class="sr">{report[key] ? "đã đạt" : "chưa đạt"}</span>
    </li>
  {/each}
  {#each onlyWhenWrong as [key, label]}
    {#if !report[key]}
      <li class="bad"><span class="mark" aria-hidden="true">○</span>{label}</li>
    {/if}
  {/each}
</ul>

<style>
  .policy {
    list-style: none;
    padding: 0;
    margin: 12px 0;
  }
  li {
    color: var(--muted);
    padding: 2px 0;
  }
  li.ok {
    color: var(--ok);
  }
  li.bad {
    color: var(--err);
  }
  .mark {
    display: inline-block;
    width: 22px;
    font-weight: 700;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
