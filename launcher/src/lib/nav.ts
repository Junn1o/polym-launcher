import BadgeCheck from "@lucide/svelte/icons/badge-check";
import HardDrive from "@lucide/svelte/icons/hard-drive";
import House from "@lucide/svelte/icons/house";
import PenLine from "@lucide/svelte/icons/pen-line";
import Send from "@lucide/svelte/icons/send";
import SquareTerminal from "@lucide/svelte/icons/square-terminal";
import Wrench from "@lucide/svelte/icons/wrench";
import type { ClassicIcon } from "./classicIcons";

export type PageId = "home" | "tools" | "runs" | "transfer" | "approve" | "drives" | "rename" | "account";

export type NavFlags = {
  tools: boolean;
  toolAlerts: boolean;
  runs: boolean;
  send: boolean;
  sendAlert: boolean;
  approve: boolean;
  drives: boolean;
  rename: boolean;
};

export const PAGE_LABELS: Record<PageId, string> = {
  home: "Trang chủ",
  tools: "Công cụ",
  runs: "Đang chạy",
  transfer: "Gửi file",
  approve: "Duyệt TK",
  drives: "Ổ mạng",
  rename: "Đổi tên",
  account: "Tài khoản",
};

export const navItems = (f: NavFlags) =>
  [
    { id: "home", icon: House, classicIcon: "home", on: true, dot: false },
    { id: "tools", icon: Wrench, classicIcon: "tools", on: f.tools, dot: f.toolAlerts },
    { id: "runs", icon: SquareTerminal, classicIcon: "runs", on: f.runs, dot: false },
    { id: "transfer", icon: Send, classicIcon: "transfer", on: f.send, dot: f.sendAlert },
    { id: "approve", icon: BadgeCheck, classicIcon: "approve", on: f.approve, dot: false },
    { id: "drives", icon: HardDrive, classicIcon: "drives", on: f.drives, dot: false },
    { id: "rename", icon: PenLine, classicIcon: "rename", on: f.rename, dot: false },
  ].map((i) => ({ ...i, label: PAGE_LABELS[i.id as PageId] })) as {
    id: PageId;
    label: string;
    icon: typeof House;
    classicIcon: ClassicIcon;
    on: boolean;
    dot: boolean;
  }[];
