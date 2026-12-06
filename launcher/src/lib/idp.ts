import type { Idp } from "./ipc";

export function idpLabel(idp: Idp): string {
  switch (idp) {
    case "google":
      return "Google";
    case "local":
      return "Email";
    default:
      return "Khác";
  }
}
