const pad = (n: number) => String(n).padStart(2, "0");

// dd/MM/yyyy HH:mm in the machine's local time zone.
export function formatLocal(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

const rtf = new Intl.RelativeTimeFormat("vi", { numeric: "always" });

// "tạo 3 phút trước", from registered_at_estimate.
export function relativeVi(iso: string, now: Date = new Date()): string {
  const t = new Date(iso).getTime();
  if (Number.isNaN(t)) return "";
  const seconds = Math.round((now.getTime() - t) / 1000);
  if (seconds < 60) return "tạo vừa xong";
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `tạo ${rtf.format(-minutes, "minute")}`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `tạo ${rtf.format(-hours, "hour")}`;
  return `tạo ${rtf.format(-Math.floor(hours / 24), "day")}`;
}
