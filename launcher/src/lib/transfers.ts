import type { HistoryStatus, PeerEntry, TransferState, UserEntry } from "./ipc";

export type Target = { kind: "peer"; peer: PeerEntry } | { kind: "user"; user: UserEntry };

// One or two letters for the round avatar: first letters of the first and last word, or of the email.
export function initials(name: string, email = ""): string {
  const words = (name.trim() || email.split("@")[0] || "?").split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  const first = words[0]?.[0] ?? "?";
  const last = words.length > 1 ? words[words.length - 1][0] : "";
  return (first + last).toLocaleUpperCase("vi");
}

const UNITS = ["B", "KB", "MB", "GB", "TB"];

export function formatBytes(n: number): string {
  let v = n;
  let u = 0;
  while (v >= 1024 && u < UNITS.length - 1) {
    v /= 1024;
    u++;
  }
  const s = u === 0 || v >= 100 ? Math.round(v).toString() : v.toFixed(1).replace(".", ",");
  return `${s} ${UNITS[u]}`;
}

export function formatRate(bytesPerSecond: number): string {
  return `${formatBytes(bytesPerSecond)}/s`;
}

export function formatEta(seconds: number | null): string {
  if (seconds === null) return "";
  if (seconds < 60) return "còn dưới 1 phút";
  const m = Math.round(seconds / 60);
  if (m < 60) return `còn khoảng ${m} phút`;
  return `còn khoảng ${Math.floor(m / 60)} giờ ${m % 60} phút`;
}

export const HISTORY_TEXT: Record<HistoryStatus, string> = {
  Done: "Hoàn tất",
  Declined: "Bị từ chối",
  TimedOut: "Không phản hồi",
  Interrupted: "Gián đoạn",
  Failed: "Lỗi",
  Cancelled: "Đã huỷ",
  Inbox: "Qua hộp thư",
};

export const STATE_TEXT: Record<TransferState, string> = {
  Preparing: "Đang chuẩn bị file…",
  WaitingAccept: "Đang chờ {N} chấp nhận…",
  Sending: "Đang gửi",
  Receiving: "Đang nhận",
  Reconnecting: "Mất kết nối, đang thử lại…",
  Copying: "Đang chép vào hộp thư",
  Done: "Xong",
  Declined: "{N} đã từ chối",
  TimedOut: "{N} không phản hồi",
  Cancelled: "Đã huỷ",
  Interrupted: "Gửi bị gián đoạn",
  Failed: "Lỗi",
};
