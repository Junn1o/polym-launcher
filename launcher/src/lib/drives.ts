import type { DriveKind, DriveState, DrivesSnapshot, Tone } from "./ipc";

// contracts/ui-screens.md "Thanh trạng thái"; null when nothing about the drives is worth showing.
export function driveSummary(d: DrivesSnapshot | null): { tone: Tone; text: string } | null {
  if (!d) return null;
  const failed = d.drives.filter((x) => x.state === "error");
  if (failed.length > 0) return { tone: "error", text: `⚠ Ổ ${failed.map((x) => `${x.letter}:`).join(" ")} lỗi` };
  if (d.drives.some((x) => x.state === "connecting")) return { tone: "warning", text: "Đang kết nối ổ…" };
  if (d.drives.every((x) => x.state === "connected")) {
    return { tone: "ok", text: `Ổ ${d.drives.map((x) => `${x.letter}:`).join(" ")} ✓` };
  }
  return null;
}

export const DRIVE_NAMES: Record<DriveKind, { name: string; access: string }> = {
  share: { name: "Share", access: "Đọc và ghi" },
  release: { name: "Release", access: "Chỉ đọc" },
  tool: { name: "Tool", access: "Chỉ đọc" },
};

export const STATE_TEXT: Record<DriveState, string> = {
  connected: "Đã kết nối",
  connecting: "Đang kết nối…",
  waiting: "Chờ kết nối mạng",
  error: "Lỗi",
};
