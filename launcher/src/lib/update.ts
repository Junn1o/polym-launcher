import type { UpdateBlockers } from "./ipc";

// specs/008 contracts/ui-screens.md §Câu chữ
export const UPDATE_TEXT = {
  available: (v: string) => `Có bản mới ${v}`,
  required: "Cần cập nhật để tiếp tục sử dụng",
  updated: (v: string) => `Đã cập nhật lên ${v}`,
  latest: (v: string) => `Bạn đang dùng bản mới nhất (${v})`,
  noNotes: "Không có ghi chú",
  fedoraHint: "Cài xong hãy mở lại Polym",
  checkFailed: "Không kiểm tra được bản mới. Thử lại sau.",
  interrupt: "Cập nhật sẽ đóng Polym. Những việc này sẽ bị gián đoạn:",
};

export function mb(bytes: number): string {
  return `${(bytes / 1048576).toFixed(1).replace(".", ",")} MB`;
}

export function progressText(received: number, total: number): string {
  return `Đang tải… ${mb(received)} / ${mb(total)}`;
}

export function notesText(notes: string): string {
  return notes.trim() || UPDATE_TEXT.noNotes;
}

export function diskText(needed: number): string {
  return `Không đủ chỗ trống để tải bản cập nhật (cần ${mb(needed)})`;
}

export function blockerItems(b: UpdateBlockers): string[] {
  return [...b.transfers, ...b.tools.map((t) => `Công cụ ${t}`)];
}
