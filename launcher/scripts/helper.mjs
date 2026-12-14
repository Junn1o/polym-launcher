// Builds polym-helper and places it where tauri.windows.conf.json `externalBin` expects it.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

if (process.platform !== "win32") process.exit(0);

const here = dirname(fileURLToPath(import.meta.url));
const run = (cmd, args) => execFileSync(cmd, args, { cwd: here, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });

const profile = process.argv[2] ?? "release-launcher";
run("cargo", ["build", "-q", "-p", "polym-helper", "--profile", profile]);
const target = JSON.parse(run("cargo", ["metadata", "--format-version", "1", "--no-deps"])).target_directory;
const triple = /^host: (\S+)$/m.exec(run("rustc", ["-vV"]))[1];
const dir = profile === "dev" ? "debug" : profile;
const out = join(here, "..", "src-tauri", "binaries");
mkdirSync(out, { recursive: true });
copyFileSync(join(target, dir, "polym-helper.exe"), join(out, `polym-helper-${triple}.exe`));