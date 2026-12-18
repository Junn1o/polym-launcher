# Bàn giao phiên làm việc — 2026-12-19 (001–011 đã merge; 0.2.4 đã phát hành; 0.2.5 chờ merge PR rồi phát hành)

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- `master` ở `ce6269c` (PR #15, #16 của 011 đã merge, CI xanh). Nhánh hiện tại `release-0.2.5` (từ `master`): commit
  `release: 0.2.5` (version `Cargo.toml` + `Cargo.lock`) và handoff. PR #17 `release-0.2.5` → `master` đã mở 2026-12-19,
  **người dùng sẽ merge ở session mới**; không tự merge.
- Phát hành 0.2.5 (sau khi merge, người dùng chạy vì cần mật khẩu khoá):
  `powershell -NoProfile -ExecutionPolicy Bypass -File E:\Project\Project\polym-launcher\scripts\release.ps1 -Version 0.2.5
  -MinSupported 0.2.2 -NotesFile G:\DATA\Project\ProjectCache\polym-launcher\release-notes-0.2.5.md
  -Key F:\Data\Project\polym-launcher\updater.key`. Ghi chú phát hành (tiếng Việt, hiện trong hộp thoại cập nhật)
  ở đường dẫn trên, người dùng chưa duyệt. Trước khi phát hành nên mở thử bộ cài trên máy dev (T035 chưa kiểm).
- Nhánh `011-liquid-glass-ui`, `handoff-20261218` đã vào `master` (trừ commit handoff `173327f`, đã cherry-pick sang
  `release-0.2.5`): xoá được. PR từ nay viết tiếng Anh (memory `commit-and-branch`).
- `git stash@{0}` "trial: transparent panes 30%, clear 97": thử nghiệm nền Trong suốt chưa chốt (mục 4h). Đừng drop
  khi chưa hỏi người dùng.
- 008: E2E 11 bỏ (người dùng chọn 2026-12-18, cùng E2E 9). Không cần hỏi lại.
- Server: 0.2.4 đã phát hành (`Polym_0.2.4_x64-setup.exe`, manifest `min_supported` 0.2.2, bản cũ
  `manifest.20261218-005409.json`, bản chuẩn `/tmp/manifest-024.good`). Gateway 010 đã deploy (mục 4g). Repo trên
  server (`/disk/polym-launcher`) ở `master`, có `server/bin/` chưa track.
- NetBird server 0.85.1 (image `:latest`, nên ghim tag), đã vào `SUPPORTED_NETBIRD_VERSIONS`. Client máy dev 0.85.1.
- Push nhánh feature: được tự làm (người dùng cho phép, memory `commit-and-branch`). Mở PR, merge: người dùng đã cho
  phép trong phiên 2026-12-17 cho PR #14; PR sau vẫn hỏi trước. `MEMORY.md` đã sửa lỗi mã hoá.
- Repo GitHub public, Actions `allowed_actions: selected` (action GitHub + `dtolnay/rust-toolchain@*`,
  `Swatinem/rust-cache@*`). Thêm action ngoài khác thì CI ra `startup_failure`: người dùng phải thêm vào danh sách.
- Ổ C: còn ~76 GB trống. Build/test/log tạm vẫn đặt `TMP`/`TEMP` = `G:/DATA/Project/ProjectCache/polym-launcher/tmp`
  (memory `temp-off-c-drive`).
- 008: E2E đạt 1–8, 10; 9 và 11 bỏ; 12 không đạt khi ngắt lúc đang chép (R7 đã chấp nhận).
- Việc còn mở khác: 004 (mục 4b: `1219`, R4, đổi ký tự ổ, cài/gỡ NSIS thật). 007: mục 4e. 006: kịch bản P2P hai máy.
- Thư mục build ở `G:\DATA\Project\ProjectCache\polym-launcher\target` (`.cargo/config.toml` chỉ có trên máy dev, bỏ
  qua qua `.git/info/exclude`). Bộ cài: `<target>\release-launcher\bundle\nsis\`.
- `launcher.toml` server vẫn bản E2E của 005 (21 tool).
- `gh` chỉ có trên server. Mở PR qua
  `ssh local 'cd /disk/polym-launcher && gh pr create … --body-file -' < body.md` (cần push nhánh trước). `gh` trên
  server bản cũ: `gh run list` không có `-s`, lọc bằng `--json conclusion -q`. Run `startup_failure` không rerun được:
  đóng rồi mở lại PR (`gh pr close N && gh pr reopen N`).
- Quy tắc comment ở `~/.claude/CLAUDE.md` mục `# Code comments`. `README.md` ở gốc repo: setup server, build, client,
  phát hành, xử lý sự cố.
- Graphify CLI + Obsidian đã cài (`graphify-out/` trong `.git/info/exclude`); hook commit dựng lại đồ thị ở nền.
  Người dùng chọn (2026-12-18): chỉ cập nhật phần code (AST, `graphify update .`), không trích tài liệu bằng LLM.
  Đồ thị 2026-12-19: 5500 node, 10852 cạnh, 287 cộng đồng.
- Plugin `lot-map`: `terminalView = "picture"` trong `~/.claude/settings.json` (người dùng yêu cầu).

## 4h. 011-liquid-glass-ui: giao diện kính lỏng (2026-12-18)

Nhánh `011-liquid-glass-ui` (đã push). Spec, plan, tasks xong: `specs/011-liquid-glass-ui/` (`plan.md`, `research.md`
R1–R10, `data-model.md`, `contracts/appearance-ipc.md`, `contracts/glass-layers.md`, `quickstart.md` 18 kịch bản,
`tasks.md` 41 task). `.specify/feature.json` trỏ 011 (gitignore). Số 011 (bỏ 010 để khỏi trùng nhánh cũ).

Quyết định (spec/plan):
- Bộ web skill `liquid-glass` chép nguyên vào `launcher/src/vendor/liquid-glass/` (không sửa), thông số `PRESETS.chuan`.
- Mặc định HTML phẳng; kính chỉ bật khi lựa chọn là Kính + WebGL2 có tăng tốc (`failIfMajorPerformanceCaveat`) + không
  High Contrast + không giảm trong suốt (media query và registry `EnableTransparency`). Mất ngữ cảnh WebGL → phẳng tới
  hết phiên.
- Nền: 4 cảnh (`nui` mặc định), "Không ảnh" (`none`), "Trong suốt" (`transparent`: Mica qua `set_effects`, chỉ
  Windows 11, kính chỉ CSS `noWebGL`, panes `solid` đặc 90 %, `clear` 0; test minFill chứng minh ≥ 4,5:1 trên desktop
  trắng/đen).
- Bố cục A1 (`mockup-home.html`): bar kính trên cùng; rail trái 64 px / 108 px khi hover/focus (icon trên chữ dưới,
  tài khoản ở chân); Trang chủ lưới ô 6 cột. Màn khác giữ bố cục 009, chỉ đổi chất liệu.

Đã làm (2026-12-18/19, tasks [X]: T001–T014, T021–T027, T029–T034; 41 task, còn 14):
- Nền: `bfdb74c` (Rust `Appearance`, `appearance.rs`, lệnh `appearance_*`, `lib/appearance*.ts`, vendor kit). Bẫy:
  Vite 8 không minify `::picker(select)::-webkit-scrollbar` của vendor → `main.ts` nạp CSS vendor bằng `?raw`; khối
  `prefers-reduced-motion` của vendor bị cắt lúc nạp (chuỗi regex trong `main.ts`), `app.css` áp lại theo lựa chọn.
- Khung (`App.svelte`, `StatusBar.svelte`, `screens/Home.svelte`): cả trang cuộn (`.lg-fade-top` dùng `scroll(root)`),
  host kính = `body`. Bar `sticky`. `body { display: flow-root }` (margin bar làm lớp kính dôi 10 px).
- Rail (người dùng chốt sau 3 lần đổi): `position: fixed`, rộng cố định 76 px, icon trên chữ dưới, KHÔNG mở rộng khi
  hover (mở rộng thì đẩy làm chữ xuống dòng hoặc che trang). Bo 20 px (bằng pane), mục bo 14 px. Vệt chọn trượt
  (`.pill`). Lăn chuột trên rail = chuyển mục (ngưỡng 40, nghỉ 220 ms). Tràn thì rail tự cuộn.
- Trang con: khung `.page` `data-glass="pane"` cao tối đa cửa sổ, cuộn bên trong; tiêu đề (`.head`/`header`/`h1` đầu
  `section`) `sticky top:-20px` (Chrome trừ padding khung cuộn). `--head-h` đo bằng ResizeObserver để rãnh cuộn bắt
  đầu dưới tiêu đề; dải nền vẽ đè lên rãnh cuộn (background `.page`). Nút lên đầu trang tự cuộn bằng rAF (WebView2 tắt
  `behavior: smooth` khi Windows tắt Animation effects).
- Trang chủ: lưới 6 cột, tiêu đề widget có ô icon accent + meta + "Xem ›"; danh sách máy online cột cố định
  200 px / 1fr / 128 px, nút có chấm xanh + mũi tên, mở bằng `slide` + từng dòng `fly|global`.
- "Ngôn ngữ thẻ" chung (Công cụ, Ổ mạng, Đổi tên, Tài khoản): nền `--text` 4 %, viền 8 %, bo 14 px, ô icon 44 px xám.
  `ToolCard`/`DriveCard`: wrapper div + nút chính chiếm cả thẻ + nút phụ tuyệt đối (không lồng button).
- Gửi file: 2 cột (danh bạ | khung gửi `sticky` + tab), header có công tắc Nhận file.
- Chuyển động: token `--spring`, `--tap`, `--press` (0,96), `--press-card` (0,98) trong `app.css`; nút chính có hover
  sáng + bóng accent. Công tắc `role="switch"` thay checkbox. `RefreshButton` (quay ≥ 0,7 s, ✓ khi xong).
- Giao diện (T034, trang Tài khoản): Kiểu, Chủ đề (Theo Windows/Sáng/Tối → `data-theme`), Độ mờ, Nền (ô ảnh xem
  trước), Chuyển động (Theo Windows/Luôn bật/Tắt; "Luôn bật" bọc `window.matchMedia` cho câu reduced-motion và đặt
  `html[data-reduce-motion]`). `Appearance` thêm `motion`, `theme` (serde default).
- Cảnh nền riêng "Hoàng hôn neon" (`lib/scenes.ts`, SVG ngày/đêm, không sửa vendor). Người dùng xin theme "GTA VI":
  đã từ chối dùng tên/hình GTA, làm cảnh gốc thay thế.
- Nền Trong suốt: Acrylic thay Mica (người dùng chọn, research R5 đã ghi), pane 70 %. `--lg-clear` của vendor là thang
  0–100 (test đã sửa công thức). Thử nghiệm 30 % đang ở stash, người dùng chưa chốt (30 % làm 2 test tương phản đỏ).
- Công cụ ghim: người dùng toàn quyền. `settings.json` `pinned_tools`: `null` = theo `[ui] home_pinned` của admin,
  mảng = danh sách riêng. Lệnh `pins_get/pins_set`, `lib/pins.svelte.ts`.
- Cửa sổ mặc định 800 × 638 (người dùng chọn). Bản debug tự mở CDP 9222 (`main.rs`, `cfg(debug_assertions)`).
- Kiểm 2026-12-19: vitest 44/44, svelte-check 0, `cargo test -p polym-launcher` 7 đạt, clippy `-D warnings` sạch,
  fmt sạch. Chưa chạy test các crate khác (không đổi).

Phiên 2026-12-19 (chiều, T015–T020, T028, T036–T038, T040; 3 task còn mở):
- Màn luồng ngoài (Welcome, Register, …, UpdateRequired) bọc một lần trong `App.svelte`: `main.outer
  data-glass="pane"`. Hộp thoại và thông báo "đã cập nhật" là `pop`. Danh sách máy online giữ bung trong ô.
- FR-016: quy tắc `:has(.error-panel button.primary)` trong `app.css` hạ nút chính khác cùng vùng.
- Token `--tile` (thẻ con); kính tối lót nền tối cho thẻ. `--muted` khai lại trong `[data-glass]` để nhận mực đậm của
  vendor; `--link`, `--ok` dùng `light-dark()` ở kính. Probe tương phản ở `G:/…/uicheck/contrast.mjs` (cần app dev
  mở CDP 9222; `ONLY=glass/light node contrast.mjs`).
- Chấm "máy online" chỉ nhấp 3 lần (đứng yên không vẽ khung). Bố cục hẹp (200 %): lưới `minmax(min(300px, 100%), 1fr)`.
- Số đo: `docs/spikes.md` mục 011. Bộ cài 5,45 MiB. Lần build này ghi đè `Polym_0.2.4_x64-setup.exe` trong thư mục
  bundle (file `.sig` cạnh nó giờ không khớp; bản phát hành thật trên server không đổi).
- Còn: T035 (khung lộ desktop lúc khởi động, cần người dùng nhìn), T039 (E2E 002–009 đầy đủ), T041 (người dùng cuộn
  thử). Tiêu đề và mô tả PR từ nay viết tiếng Anh (người dùng dặn).

Câu hỏi đang chờ người dùng:
1. Nền Trong suốt: giữ 30 % (sửa test + ghi R5), 50 %, hay 70 % (bỏ stash)?
2. Bỏ thanh tiêu đề Windows, dùng StatusBar làm title bar (`decorations: false`, nút cửa sổ tự vẽ, mất Snap Layouts)?
3. CI: thay npm bằng bun? Đã giải thích (cần thêm `oven-sh/setup-bun` vào allowed actions; chỗ chậm có thể là
   `apt/dnf install nodejs`); đề xuất đo thời gian từng bước trước, người dùng chưa trả lời.

Việc còn lại (`tasks.md`): T015–T019 (luồng ngoài Welcome/Register/…, hộp thoại `pop`, thẻ con, 1 primary/vùng),
T020/T036 quickstart, T028 so focus kính/phẳng, T035 khung lộ desktop với cửa sổ `transparent`, T037–T041 (tương
phản, bộ cài/RAM, đứng yên 10 s, test toàn bộ, người dùng thử máy thật). Chưa kiểm: thẻ ổ khi lỗi trong lưới 2 cột,
màn hẹp < 720 px, danh sách dropdown kính đang mở.

## 4e. 007-rename-device: đã làm và việc còn lại

PR #12 đã merge vào `master`. Tài liệu: `specs/007-rename-device/` (plan, research R1–R11, data-model,
contracts/ 4 file, quickstart 16 kịch bản, tasks 37 task). `.specify/feature.json` trỏ 007.

Quyết định: dựng `polym-helper.exe` (người dùng chọn, đúng hiến chương II), chỉ lệnh `rename-computer`. Gateway không
sửa: `PUT /peer-name` của 001 đã từ chối tên trùng (409 `NAME_TAKEN`).

Code:
- `crates/polym-names`: quy tắc tên mạng / Windows / Linux, gợi ý bỏ dấu, `sync_name`. Dùng ở UI (lệnh
  `rename_check`), core và helper.
- `helper/`: logic ở `src/lib.rs` (test chạy không cần UAC), `src/main.rs` mỏng. Manifest `requireAdministrator`
  nhúng bằng `embed-resource` chỉ cho bin (`compile_for`); bin có `test = false`. Cờ linker `/MANIFESTUAC` không
  dùng được vì máy dev build bằng toolchain `x86_64-pc-windows-gnu`.
- `crates/polym-core/src/rename/`: `HostOs`, `RenameView`, `rename_network`, `rename_host`. `Private::rename_peer`.
  `AccountInfo.peer_name`. 6 mã lỗi (`NAME_TAKEN`, `RENAME_*`). `diag::rename_line`.
- `launcher/src-tauri/src/rename_win.rs` (`ShellExecuteExW runas`, `NV Hostname`, `NetGetJoinInformation`,
  `shutdown /r`), `rename_linux.rs` (`pkexec hostnamectl`). `commands.rs`: `rename_check/view/network/host/restart`.
- UI: `screens/Rename.svelte`, `components/RuleList.svelte`, mục "Đổi tên" ở `Home.svelte`.

**Build trên Windows cần helper trước**: `tauri-build` báo `resource path binaries\polym-helper-<triple>.exe doesn't
exist` nếu thiếu. Chạy `npm --prefix launcher run helper` trước mọi `cargo build/test/clippy` có `polym-launcher`
(`tauri build` tự chạy qua `beforeBuildCommand` trong `tauri.windows.conf.json`). CI đã thêm bước này.

Trạng thái (2026-12-14): T001–T021, T023–T029, T031, T032, T034, T036 xong. `cargo fmt`, `clippy -D warnings`, test
`polym-pwpolicy/names/helper/core/launcher` và `polym-gateway peer_name` xanh; vitest 34/34; `svelte-check` 0 lỗi. Bộ cài
release 5,42 MiB (trước 5,23 MiB), NSIS cài `polym-helper.exe` cạnh `polym-launcher.exe` và xoá khi gỡ. Test `#[ignore]`
đọc máy dev: `Junnio-PC`, không tên chờ, không domain.

E2E 2026-12-14 (`docs/spikes.md` "E2E của 007", bản 007 cài trên máy dev, UI lái qua CDP): đạt 1–4, 6–15; R2 = 5,7 s
(không cần fallback); RAM 9,2 MB private working set. Kịch bản 5 không tái hiện được: `netbird down` đưa launcher về
Welcome, Home chỉ hiện khi `Connected` nên thẻ mạng mờ không xuất hiện trên UI. 16 (Fedora) chưa kiểm. R8: sau khởi
động lại NetBird giữ tên peer do gateway đặt (`ketoan-test`), không ghi đè bằng hostname.

Ghi chú từ E2E:
- Sau "Huỷ" ở hộp "Khởi động lại", màn Đổi tên không còn nút khởi động lại (chỉ còn dòng chờ). Lần E2E đã gọi thẳng
  lệnh `rename_restart` để khởi động lại.
- Lỗi nhỏ chưa sửa: sau khi đổi tên Windows, dòng log đồng bộ tên mạng ghi `old=` rỗng (`rename_host` gọi
  `rename_network(p, None, …)`). Sửa thì phải đổi chữ ký `rename_host` và 8 lệnh gọi trong `tests/rename.rs`; hỏi người dùng.
- Đổi tên Windows trong lúc UAC chưa bấm, hộp UAC tự đóng sau một lúc thì kết quả là "không được cấp quyền".

Trạng thái tên máy dev sau E2E: Windows `Junnio-PC`, tên trong mạng `junnio-pc` (FQDN `junnio-pc.netbird.selfhosted`).
Lần đồng bộ đầu bị `NAME_TAKEN` vì peer offline `100.89.243.251` giữ tên `Junnio-PC`; người dùng đã xử lý peer đó trên
dashboard, "Thử lại" đạt (2026-12-14 14:56Z).

Bản sửa lỗi test resume (CI `master` đỏ): `c07664f` trên `fix/transfer-stalled-put` (PR #11), đã cherry-pick vào 007
(`34a7f69`). Nguyên nhân: test gọi `send` trên runtime của test nên A1 không chết; bên nhận cho hai `PUT` cùng append
vào `.part`. Sửa bằng thế hệ người ghi (`Live.writer`), test mới `a_stalled_put_cannot_write_after_a_newer_one`.

Task: 37/37 xong (T033 ghi "chưa kiểm" vì không có máy Fedora).

PR #11 và #12 đã merge (`master` ở `be1d40f`, CI xanh cả hai job). Nhánh `fix/transfer-stalled-put`,
`007-rename-device` đã xoá cả local và remote. Hai commit sau lúc mở PR #12 (`809d18f` graphify merge driver,
`6c691a7` handoff) không vào PR, đã rebase sang nhánh `ui-unslop-copy`.

Việc còn lại: hỏi người dùng sửa log `old=` rỗng hay để sau.

## 4f. 009-unslop-ui: dọn giao diện bằng unslop-anything

Nhánh `009-unslop-ui` (tạo từ `ui-unslop-copy`, gộp luôn phần dọn chữ và vạch màu mép), PR #13, đã push. Tài liệu:
`specs/009-unslop-ui/` (spec, plan, research R1–R8, data-model, contracts/ 2 file, quickstart, tasks 44 task).
Dữ liệu skill ở `.unslop-anything/` (chart, config, wiring, visits).

Đợt 1 (luồng lần đầu + Trang chủ): 13 -> 17 -> 19/24 (visit `2132`, `2144`, `2212`, `2218`). Đợt 2 (Công cụ, Đang
chạy, Gửi file, Ổ mạng, Đổi tên, hộp thoại) review ở visit `2159-*` và đã sửa: `<dialog>` giữ focus + Esc, danh bạ lỗi không
hiện như rỗng, lỗi Gửi file có Thử lại/Copy, tên dài xuống dòng, bỏ vạch mép. Sau đó chủ dự án thấy vẫn "slop" và
duyệt làm lại bố cục: nền phẳng, Trang chủ mở bằng khối trạng thái + chữ cái ổ P: R: T: (`--mono`, dấu riêng), công cụ
dạng danh sách, màn lần đầu căn trái. Chart đã cập nhật (Signature, Layout). vitest 37/37, svelte-check 0, probe 0 lỗi
tương phản. Bộ cài 5,42 MiB, RAM 8,5 MB (đo trước đợt 2, `docs/spikes.md`).

Phiên tối 2026-12-15 (commit `de845a6..bc8f48c`, đã push vào PR #13, chưa xem CI):
- `de845a6` sửa "Thử lại" ở khung lỗi Gửi file (`{@const e}` thành null sau khi xoá `error`).
- `ddc5bbb` **style monochrome** (unslop-anything, chủ dự án duyệt, cho đổi bố cục): token trong `app.css` (nền
  trắng/`#0a0a0a`, xám trung tính, `--hover`, `--radius` 6px, chữ 14px, `tabular-nums`, nút/ô 36px); thanh trạng
  thái không tô xanh khi OK; điều hướng dày hơn; ổ ở Trang chủ thành dải kẻ; màn Ổ mạng mỗi ổ một hàng; icon tool
  màu xám. Chart ghi `Style: monochrome`; visit `2026-12-15-2300-style-monochrome.md`.
- `05d973a` chỉ `main` cuộn (`.panel` cao `100vh - 45px`), điều hướng và thanh trạng thái đứng yên.
- `01e75b5`, `ad7083c` "Máy đang online" ở Trang chủ là nút mở danh sách máy (tên máy, người dùng, IP) từ danh
  bạ gateway (`transfer_directory`), store dùng chung `launcher/src/lib/online.svelte.ts`, nạp lại 60 s. Thanh
  trạng thái: Rust (`flow/state.rs`) chỉ còn "Đã kết nối · <tên>", UI ghép " · N máy online" từ danh bạ; không đọc
  được danh bạ (Fedora, tắt gửi file, gateway lỗi) thì dùng số `peers_connected` của NetBird. **Chưa xem trên
  app** (phiên bị ngắt lúc app dev build lại); svelte-check, vitest 37/37, fmt, test `supervisor` xanh. Danh sách có
  máy chưa kiểm (không có đồng nghiệp online).
- Review Trang chủ 19/24 (visit `2026-12-15-2330-home.md`), chưa sửa:
  - `crates/polym-core/src/drives/worker.rs:275`: không lấy được credential nhưng còn `old_ip` thì vẫn gắn ổ và
    báo `SMB_AUTH`; nên dừng và báo lỗi gateway (`UPSTREAM_UNAVAILABLE`).
  - `Home.svelte` nút điều hướng thiếu `aria-current="page"`.
  - Hỏi trước: bấm chữ cái ổ ở Trang chủ mở thẳng Explorer khi ổ đã kết nối (hiện sang màn Ổ mạng).

Phiên 2026-12-16: `a8ad8b7` (CI bỏ qua push chỉ sửa tài liệu) đã push vào PR #13. `2225875` (job Linux sang runner
tự host) commit trên `009-unslop-ui` nhưng **chưa push**; nằm luôn trong `010-release-distribution`.

Việc còn lại:
1. PR #13 `009-unslop-ui` -> `master` đã mở, chờ CI và review.
2. Màn chào còn trống: cần tên/logo công ty từ `launcher.toml` (cơ chế chưa có), hỏi chủ dự án.
3. Minor để sau: cột Pending 680px; email đậm cùng dòng nhãn ở Tài khoản; Blocked, NotInstalled, ResetPassword,
   ErrorScreen chỉ đọc mã.

Ghi chú:
- Chạy bản dev: thoát bản Polym đã cài trước (single-instance), `npm --prefix launcher run helper`, rồi
  `npm --prefix launcher run tauri dev`.
- Log vite lặp cảnh báo Svelte `assignment_value_stale` ở `src/lib/transfers.svelte.ts:4` (có từ trước, chưa xem).
- Chụp màn hình bản dev: chạy `tauri dev` với `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`.
  Đổi kích thước bằng CDP `Emulation.setDeviceMetricsOverride` và **luôn** gọi
  `Emulation.clearDeviceMetricsOverride` sau đó (`page.setViewportSize(null)` không trả lại, cửa sổ người dùng bị
  ép kích thước). Script mẫu từng nằm ở scratchpad (`shot.mjs`, `home.mjs`), không giữ lại.

`.gitattributes` có dòng `graphify-out/graph.json merge=graphify` (người dùng chọn giữ, commit `809d18f` trong PR #12).
Commit trên máy dev chạy hook graphify dựng lại đồ thị ở nền (log `%USERPROFILE%\.cache\graphify-rebuild.log`).

## 4g. CI và 010-release-distribution (2026-12-16)

Nhánh `010-release-distribution` (từ `009-unslop-ui`): PR #14 đã merge (`c6e2dae`), nhánh đã xoá.
Commit: `0acb122` (trang tải công khai + nút "Tải NetBird"), `50f593d` (workflow `release`).

CI (`gateway.yml`, `launcher.yml`):
- `push` chỉ chạy trên `master`; `paths` thêm `"!**/*.md"`; `concurrency` huỷ run cũ.
- Job `changes` (`ubuntu-latest`) so `github.event.before` với head của PR; push vào PR không đụng file build thì
  các job build bị bỏ qua. Lý do: `pull_request` lọc `paths` theo cả diff PR so với `master`. Để `changes` trên GitHub
  vì job chạy thẳng trên host dùng chung `_work` với job container (file root) sẽ hỏng checkout.
- Job Linux (`rust`, `server-scripts`, `fedora`) chạy `runs-on: [self-hosted, Linux, X64]`, vẫn trong container.
  `windows` giữ `windows-latest` (test Win32, bộ cài).
- Runner: `polym-launcher` trên server, service systemd `actions.runner.Junn1o-polym-launcher.polym-launcher`, thư mục
  `/disk/project/actions-runner`, user `junnio` (group `docker`, `sudo`). Server có 3 runner khác cho repo khác. Server
  không có `cargo`; gateway chạy thẳng bằng systemd (`/usr/local/bin/polym-gateway`), không qua Docker.
- Giảm tải server (2026-12-17, chưa chạy thử trên runner): job trên runner bỏ `Swatinem/rust-cache`, mount
  `/disk/project/docker/ci-cache/<image>` vào `/ci-cache` (`CARGO_HOME`, `CARGO_TARGET_DIR`, Fedora thêm `RUSTUP_HOME`);
  `--cpus=4 --memory=8g`, `CARGO_BUILD_JOBS=4` (server 8 nhân, 31 GB, chung với NetBird/gateway/Samba). Build release
  gateway và RPM chỉ chạy khi `push` lên `master`: artifact `polym-gateway-linux-x86_64` chỉ có ở run của `master`.
  Workflow `release` dùng cache riêng `release-*` (job PR ghi vào cache CI, `publish` có khoá ký). `/disk/project/docker/ci-cache`
  chủ `junnio`, `755`, đã bỏ ACL; thư mục con do Docker tạo (root). Cache không tự dọn: theo dõi dung lượng.
- Job `fedora` của `launcher.yml` tắt (`if: false && …`) và `release` mặc định `rpm: false` (2026-12-18, người dùng
  chọn): `dnf install` trên server mất ~49 phút. Bật lại khi có image dựng sẵn.
- Đề xuất chưa làm: image Fedora dựng sẵn thư viện (bỏ `dnf install` mỗi lần), job `lint` nhanh, dọn Docker định kỳ.

Trang tải (bước 1, 2):
- `gateway/src/download.rs`, gắn vào `onboard_router` bằng `merge` (axum 0.8: `/` lồng trong `nest` không khớp
  đường dẫn có `/` cuối). `/polym/download` và `/polym/download/`: HTML (link NetBird
  `https://pkgs.netbird.io/windows/msi/x64`, docs Linux, bản mới nhất theo `manifest.json`, hướng dẫn "Run anyway",
  link mời). `/polym/download/windows|fedora`: file manifest trỏ tới, `content-disposition: attachment`; tên qua
  `valid_file_name`. Test `gateway/tests/contract_download.rs`.
- Traefik: router `polym-download` trong `server/templates/traefik-polym.yaml`; `traefik_checks_pass` cần thêm
  `/polym/download/` = 200.
- Launcher: lệnh `download_page_open` mở `https://<domain>/polym/download/`; `NotInstalled.svelte` có nút "Tải NetBird";
  `NETBIRD_NOT_INSTALLED` giờ "Máy chưa cài NetBird. Hãy tải và cài NetBird rồi bấm Thử lại", nút chính "Thử lại".
  Spec 002 `contracts/ui-screens.md` đã sửa. Chưa xem nút trên app thật.
- Kiểm: gateway clippy + 15 bộ test xanh; launcher clippy, svelte-check 0, vitest 37/37. Bats chạy local trên Git
  Bash: 21 ok, ca 6 và 12 không đạt (ca 6 do `chmod` không có tác dụng trên NTFS; ca 12 chưa xem, chưa so với trước
  thay đổi). Để CI Debian kiểm.
- Deploy (người dùng, sudo): lấy artifact `polym-gateway-linux-x86_64` bằng `gh run download`, rồi
  `sudo ./server/install.sh --bin-dir <dir>`. **Chặn**: preflight từ chối NetBird 0.85.1 (mục 1).

Workflow `release` (bước 3, người dùng chọn cách B: khoá chỉ nằm trên server):
- `workflow_dispatch` trên `master`, input `min_supported`, `notes`, `rpm`. `version` (đọc `Cargo.toml`, từ chối nếu
  tag `v<version>` đã có) -> `windows` (build NSIS không ký) + `fedora` (RPM, runner) -> `publish` (runner, Environment
  `release`, container `rust:1-bookworm` mount `/etc/polym/updater.key`, `/etc/polym/updater.pass` chỉ đọc và
  `/disk/polym/release/launcher`): `tauri signer sign`, `release_manifest`, lưu manifest cũ, chép (`755`/`644`), đổi tên
  manifest, gắn tag.
- Người dùng cần làm: chép khoá + mật khẩu lên server (`0600`, chủ `junnio`; lệnh ở README), tạo Environment `release`
  có Required reviewers + giới hạn `master`, giữ bản sao offline của khoá. Không bao giờ đọc file khoá riêng.
- Chưa chạy thử (chỉ chạy được sau khi merge vào `master`); chưa thử `tauri signer sign` với Node 18 của Debian.
- `scripts/release.ps1` giữ làm đường dự phòng. README mục "Phát hành bản mới" và "Cài trên máy client" đã sửa.

Ký và build (2026-12-17, người dùng chọn): làm xong trên Windows trước, Linux sau. Máy dev dual boot Win 11 + Linux.
Hướng đang bàn: CI build gói, máy dev chỉ tải artifact về và ký (khoá trên USB, không để trên server, bỏ job
`publish`); chưa chốt. Build NSIS trên Linux cần sửa `launcher/scripts/helper.mjs` (thoát khi không phải win32, lấy
triple của host) + mingw-w64, `nsis`, target `x86_64-pc-windows-gnu`; chưa làm.

Đã xong (2026-12-17/18):
- PR #13, #14 merge (`master` `c6e2dae`, CI xanh; Actions repo: `allowed_actions: selected`, action GitHub +
  `dtolnay/rust-toolchain@*`, `Swatinem/rust-cache@*`). Job `rust` trên runner ~5 phút.
- NetBird 0.85.1 kiểm lại (`docs/spikes.md`), đã vào `SUPPORTED_NETBIRD_VERSIONS`.
- Deploy gateway + Traefik (backup `/var/backups/polym/20261218-004244`, binary cũ `~/polym-backup/gateway-20261218/`).
  `/polym/download/` 200, `/windows` trả `Polym_0.2.4_x64-setup.exe`, `/fedora` 404 `Chưa có bản phát hành`.
  Repo trên server giờ ở `master`.
- 0.2.4 phát hành bằng `release.ps1` (cách 1), khoá ở `F:\Data\Project\polym-launcher\updater.key` (`-Key`),
  `min_supported` 0.2.2. Ghi chú: `G:\DATA\Project\ProjectCache\polym-launcher\release-notes-0.2.4.md`. Bản chuẩn
  của manifest: `/tmp/manifest-024.good` trên server. Không có tag git.

Việc tiếp theo:
1. E2E 11 của 008 (đang chạy): 00:56 +07 ngày 18 mở launcher 0.2.3 khi manifest tạm là 0.2.3 (log `result` = mới
   nhất), rồi trả manifest 0.2.4. Lần kiểm định kỳ ~06:56 phải hiện toast "Có bản mới" một lần, không popup. Không có
   biến môi trường rút ngắn `period`.
2. E2E 9 của 008: bỏ (người dùng chọn, 2026-12-18).
3. Fedora: dựng image sẵn thư viện rồi bật lại job `fedora` và `rpm`. Linux build/ký: sau khi xây UI (người dùng).

## 4d. 008-launcher-self-update: đã làm và việc còn lại

Tài liệu: `specs/008-launcher-self-update/` (spec có Clarifications 4 câu, plan, research R1–R13, data-model,
contracts/ 5 file, quickstart 12 kịch bản, tasks 49 task). `docs/design.md` 3.11 đã sửa theo 008.

Quyết định (clarify):
- "Kiểm tra cập nhật" và số phiên bản ở màn Tài khoản (không có màn Cài đặt); StatusBar hiện `v<x>`.
- Kiểm khi kết nối lần đầu, mỗi 6 giờ, khi bấm nút; thấy bản mới thì tải nền và kiểm chữ ký ngay. Bản tuỳ chọn tìm
  thấy định kỳ: toast một lần, không popup.
- Fedora chỉ thông báo, nút "Tải bản mới" mở RPM trên gateway bằng trình duyệt.
- Ký trên máy dev: khoá `%USERPROFILE%\.polym\updater.key` (có mật khẩu, người dùng giữ; key id `974FC63681C5256F`).
  Không bao giờ đọc file khoá riêng. Khoá công khai ở `tauri.conf.json` và `UPDATE_PUBKEY` (test giữ khớp).

Code:
- `crates/polym-core/src/update/`: `manifest.rs` (parse/build/decide), `verify.rs` (minisign qua base64),
  `download.rs` (tải tiếp `.part` bằng Range, kiểm chữ ký, dọn bản cũ), `worker.rs` (actor: lịch, tải nền, install,
  `required()`, `gate()` tắt nhận file khi bắt buộc). `private.rs`: `UpdateSource` cho `PrivateClient` (client tải
  riêng, không timeout tổng, `read_timeout` 30 s). 5 mã `UPDATE_*`. `diag::update_line`.
- `launcher/src-tauri/src/update_app.rs`: `AppInstaller` (plugin: `check()` rồi `install(bytes)`), `AppOs`.
  `commands.rs`: 6 lệnh `update_*`, chặn `tool_run`/`transfer_send*`/`transfer_resume`/`inbox_save` bằng
  `UPDATE_REQUIRED`, `forward_update` (toast, áp lại công tắc nhận file). `settings.rs`: `updated_from`.
  `windows/hooks.nsh`: bỏ `--cleanup-drives` khi `$UpdateMode = 1`.
- UI: `components/UpdateDialog.svelte`, `screens/UpdateRequired.svelte`, `lib/update.ts`, `lib/update.svelte.ts`,
  StatusBar (`v<x>`, "Có bản mới"), khối phiên bản ở Tài khoản (`Home.svelte`), `ConfirmDialog` có `items`.
- `scripts/release.ps1` (UTF-8 có BOM, PowerShell 5.1) + `crates/polym-core/examples/release_manifest.rs`.
- Test: `crates/polym-core/tests/update_{manifest,decide,verify,worker}.rs`, `private_release.rs`,
  `support/update.rs`, fixture `tests/fixtures/update/` (khoá test, khoá riêng đã huỷ), `launcher/tests/update.test.ts`.
- CI nhánh xanh ở `46b25d3`; `268049e` đỏ vì `cargo fmt` (sửa `0b13e6d`).

Đã xác minh từ mã nguồn (plugin 2.14.1, template NSIS trong `@tauri-apps/cli`): plugin bỏ qua trường lạ
(`fedora`, `min_supported`); bộ cài nhận `/P /UPDATE /R`; khi cài đè, bộ cài chạy uninstaller cũ với `/UPDATE` nên
hook 004 sẽ gỡ ổ nếu không chặn. Hook nằm trong uninstaller bản **cũ**: lần cài đè lên bản chưa có hook mới vẫn gỡ ổ.

Lỗi tìm ở E2E (2026-12-14): **0.2.0 và 0.2.1 panic lúc khởi động** —
`PluginInitialization("updater", "... endpoint must use a secure protocol like https")`. Sửa `a492205`: bật
`plugins.updater.dangerousInsecureTransportProtocol` (gateway http trong VPN, gói luôn kiểm chữ ký); test
`update_verify.rs` giữ cờ đi cùng endpoint http. Bài học: sau khi đổi cấu hình plugin, **mở thử bản build** trước khi
nhờ người dùng phát hành (test không bắt được lỗi khởi tạo plugin). Bắt panic của bản release:
`Start-Process <exe> -RedirectStandardError <file>`.

Version: workspace đang `0.2.3`. Đổi version thì chạy `cargo update -q --workspace` để `Cargo.lock`
khớp, rồi commit cả hai (script phát hành từ chối cây git chưa sạch, bỏ qua file chưa track).

Việc còn lại, theo thứ tự:
1. Xác nhận CI `master` xanh sau merge (cả job Fedora).
2. Lần phát hành kế tiếp (0.2.4): E2E lại kịch bản 9 không mở lại launcher (sửa `76e7c81`), và 11 nếu để máy chạy
   6 giờ. Lệnh phát hành: `powershell -NoProfile -ExecutionPolicy Bypass -File
   E:\Project\Project\polym-launcher\scripts\release.ps1 -Version <v> -MinSupported <v> -NotesFile <file>` (người
   dùng chạy, cần mật khẩu khoá).

Mẹo E2E 008: cài lại bản cũ bằng bộ cài NSIS `/S`, sửa `manifest.json` trên server (giữ gói đã ký) thay vì phát hành
bản mới; bộ cài updater chạy tên `Polym-<v>-installer.exe` trong `%TEMP%\Polym-<v>-updater-*\`; gói 5 MiB tải < 1 s,
muốn ngắt giữa chừng thì dùng file giả lớn (`truncate -s 6G`) rồi trả manifest về bản chuẩn.

Ghi chú khác:
- Thư mục release của server có ACL mặc định `other::rwx`: file mới tạo ngoài script ai cũng ghi được. Từ `77bc5c7`
  script đặt `755` cho gói (Samba chặn chạy exe thiếu bit `x`, làm hỏng đường khôi phục `R:\launcher\`) và `644` cho
  manifest. Nên siết ACL qua `server/install.sh` (việc riêng, hỏi người dùng).
- `tauri.conf.json` không bật `createUpdaterArtifacts`; script bật bằng `--config <file JSON>` (PowerShell 5.1 làm
  hỏng chuỗi JSON truyền thẳng cho exe).
- Bản 0.1.0 đang cài ở các máy khác không có updater: bản đầu tiên có 008 phải cài tay.

## 2. Quy tắc bắt buộc (từ người dùng)

- Trả lời bằng tiếng Việt, ngắn gọn.
- Tự commit sau mỗi bước, tự tạo nhánh feature, **tự push nhánh feature khi cần**. Hỏi trước khi mở PR hoặc
  merge. Không force-push.
- Commit và PR: không có `Co-Authored-By`, không ghi chú AI dưới bất kỳ hình thức nào. Comment trong code cũng vậy.
- Không đưa email người dùng vào request ra dịch vụ ngoài. Không commit PAT, mật khẩu Samba, fixture có email thật.
- **Server thật:** cấu hình hệ thống chỉ đổi qua `server/install.sh`. Từ 2026-12-10 người dùng cho Claude ghi qua
  SSH (không sudo) để dựng dữ liệu E2E, vd. `/disk/polym/tool/`. Lệnh `sudo` bị chế độ auto chặn.
- Không thêm user `polym-gw` vào group `docker`.
- Yêu cầu có hai cách hiểu khác nhau về phạm vi thì hỏi trước (như "chạy nền" ở 002).

## 3. Bản đồ repo

```
gateway/                 polym-gateway (axum, SQLite) + bin polym-admin; đã có recovery/enroll, password/reset
crates/polym-toolcfg/    parser launcher.toml
crates/polym-pwpolicy/   policy mật khẩu dùng chung (gateway check_policy + launcher PolicyList)
crates/polym-core/       logic launcher, không phụ thuộc Tauri
  src/netbird/           trait NetbirdCli, parser status --json, classify, ProcessNetbirdCli
  src/flow/              AppState/Snapshot, Supervisor (task tokio) và Handle (cửa vào cho UI)
  src/invite/            parse_invite_input, InviteClient (gọi thẳng management, không PAT)
  src/onboard.rs         client /polym/onboard (pending, approve, password/reset)
  src/private.rs         client gateway private (/me, /recovery/enroll, /password/reset)
  src/recovery.rs        RecoveryEntries, AccountInfo, trait MachineStore, ResetOptions
  src/features.rs        FileFeatureSource đọc [features] từ POLYM_LAUNCHER_TOML
  src/diag.rs            gói "Copy thông tin gửi admin", che nbi_…, dòng ổ (drive_line)
  src/drives/            ổ mạng 004: DriveOs/DriveConfig, reconcile, worker, cleanup
  tests/support/         FakeCli, FakeOnboard, FakeInvites, Harness (tokio time pause)
launcher/                app Tauri 2 + Svelte 5 (TypeScript 5)
  src-tauri/src/main.rs  khay "Mở Polym"/"Thoát"; giữ app khi đóng cửa sổ nếu chạy nền bật
  src-tauri/src/settings.rs  settings.json (run_in_background, device_id, last_account) cạnh thư mục log
  src-tauri/src/keystore.rs  OsStore: khoá trong Credential Manager / Secret Service
  src-tauri/src/drives_win.rs  WinDriveOs (Win32), test #[ignore] cần VPN
  src/screens/           Checking, NotInstalled, Welcome, Register, ResetPassword, LoggingIn, Connecting, Pending, Blocked, Home, Drives, ErrorScreen
  src/components/        StatusBar, ErrorPanel, PolicyList, NewPasswordForm, PendingCard, ConfirmDialog, DriveCard
.github/workflows/       gateway.yml (giới hạn -p), launcher.yml
```

Build bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`.

## 4. 005-tool-panel-runner: đã làm và việc còn lại

Thiết kế: `docs/design.md` 3.8, chi tiết `specs/005-tool-panel-runner/research.md`. Fedora ẩn bảng công cụ.

Đã có:
- `crates/polym-toolcfg`: `parse` trả `LineError { line, message, unsupported_schema }`; `order` là `Option`.
- `crates/polym-core/src/tools/`: `view.rs` (dựng nhóm, ghim), `launch.rs` (lệnh chạy python/exe/bat, env
  `POLYM_*`), `runs.rs` (`RunRegistry`, 10.000 dòng, giữ 10 lần đã xong, không xoá lỗi ẩn chưa xem, `decode`),
  `worker.rs` (đọc `T:\launcher.toml` khi ổ `Connected`, 10 s timeout, một lần đọc một lúc, cache
  `%LOCALAPPDATA%\Polym\tools\launcher.toml`, nạp lại 300 s/Làm mới/đổi ổ, icon ≤ 512 KB png/svg/ico).
  `features.rs`: `SharedFeatures`; supervisor có `Command::FeaturesChanged`.
- `launcher/src-tauri/src/tools_win.rs`: job object (suspended → assign → resume), dừng = `TerminateJobObject`,
  pipe đọc bằng thread, giải mã OEM khi không phải UTF-8, tool ẩn ghi stderr ra `runs\<id>.err` (giữ 19 file).
  Test `#[ignore]` chạy thật: `cargo test -p polym-launcher -- --ignored`.
- `commands.rs`: `tools_get/refresh`, `tool_run/stop/icon`, `tool_runs`, `run_log/close/seen`; `diagnostics_copy`
  nhận `tool` và `tool_config`; toast khi tool ẩn lỗi lúc cửa sổ ẩn; tiêu đề cửa sổ theo `ui.title`.
- UI: `screens/Tools.svelte` (nhóm, tìm không dấu, dải lỗi cấu hình), `screens/Runs.svelte` (tab "Đang chạy"),
  `components/ToolGrid.svelte`/`ToolCard.svelte`/`ToolIcon.svelte`, `lib/runs.svelte.ts`, `lib/search.ts`,
  `lib/icons.ts` (Lucide tải lười); Trang chủ có thông báo, thẻ ghim, lỗi tool ẩn chưa xem.

Trạng thái ổ tool trên server (`/disk/polym/tool/`, dựng cho E2E):
- `_runtime/python-3.12/` (embeddable 3.12.10 + `requests`, `Pillow`, đã compileall), `demo/` (`hello.py`,
  `fail.py`, `fail_late.py` chờ 5 s rồi lỗi, `spam.py`, `s5.py`, `child.bat`, `data.txt`, `app/app.exe` của người
  dùng, `chmod 755`), `icons/hello.png`, `icons/fail.svg`.
- `launcher.toml` hiện có 21 tool (12 tool giả để thử tìm kiếm), `foo = 1` trong `[ui]`, `approve_pending = false`,
  `announcement = ""`. Bản trước từng bước: `/tmp/launcher.toml.orig`, `.good`, `.pre-search` trên server.
- Kiểm cấu hình không cần sudo: `scp` file về rồi
  `cargo run -q -p polym-gateway --bin polym-admin -- --config server/templates/gateway.toml.example validate-tools <file>`.

Đã xác minh ở E2E: bấm toast không mở cửa sổ (R9), lỗi chưa xem hiện khi mở lại. Chưa xác minh: pipe của tool
console gãy khi launcher thoát hẳn (comment `shortcut:` trong `tools_win.rs`).
- `diagnostics_copy` cho lỗi cấu hình dùng mã `TOOL_CONFIG` (chỉ là chuỗi trong bản copy, không có trong `ALL`).

## 4c. 006-p2p-file-transfer: đã làm và việc còn lại

Tài liệu: `specs/006-p2p-file-transfer/` (spec có mục Clarifications, plan, research R1–R16, data-model, contracts/,
quickstart, tasks). `docs/design.md` 3.3, 3.9 đã sửa theo 006.

Quyết định (clarify + plan):
- Không làm `polym-helper`, không UAC: NetBird client tự tạo quy tắc tường lửa `Netbird` (inbound, LocalIP = IP
  NetBird, mọi profile). Đã kiểm trên máy dev (client 0.85) và `/netbird-docs`. Người dùng chọn bỏ helper.
- Fedora ẩn cả mục "Gửi file". "Nhận file" mặc định tắt, mục "Gửi file" có thẻ mời bật. Không có màn Cài đặt:
  công tắc và thư mục nhận ở đầu mục "Gửi file", thêm công tắc ở Trang chủ.
- Hộp thư theo người dùng: `P:\_inbox\<user_id NetBird>\<batch>\` + `polym-meta.json` (ghi sau cùng). Chép bằng luồng
  để mtime là ngày gửi (cron 001 xoá `_inbox` theo mtime, mặc định 30 ngày; spec cũ ghi 7 đã sửa).
- Trạng thái lần truyền lưu ở `%LOCALAPPDATA%\Polym\transfers\<id>.json` (cả hai bên), "Gửi tiếp" trong 24 giờ kể cả
  sau khi launcher thoát. Lịch sử ở `transfers\history.json` (500 mục / 90 ngày).
- Khác plan: dải IP cố định `100.64.0.0/10` (Snapshot không có prefix); `GET /peers` thêm `user_id`; hộp thoại chọn
  file/thư mục gọi từ Rust (`files_pick`, `folder_pick`), không thêm gói npm, không cần capability dialog.

Code:
- `crates/polym-core/src/transfer/`: `mod.rs` (kiểu, trait `Directory`/`ReceiveOs`/`ReceiveSettings`/`Notify`),
  `names.rs` (`safe_name`, `unique_path`), `net.rs` (`Cidr`), `server.rs` (hyper, `/v1/offer`, `HEAD/PUT/DELETE
  /v1/transfer/...`), `client.rs` (băm, offer, PUT, thử lại 2/4/8/16/30 s trong 5 phút), `store.rs` (file trạng thái,
  `History`), `inbox.rs` (hộp thư), `worker.rs` (`Shared`, `TransferHandle`, vòng đời listener, presence 30 s, quét
  hộp thư khi ổ share Connected và mỗi 5 phút).
- `error.rs` thêm 16 mã `P2P_*`, `INBOX_*`, `FILE_GONE`; `LauncherError` giờ Deserialize được. `AccountInfo.user_id`.
  `diag::transfer_line`.
- Gateway: `GET /users`, `/peers` thêm `user_id` (`gateway/src/private/peers.rs`).
- Tauri: `transfer_win.rs` (`WinReceiveOs`, `TauriNotify`), `settings.rs` 3 khoá `receive_*`, `commands.rs` ~20 lệnh,
  `main.rs` (`start_transfers`, chấm xanh trên icon khay khi nhận).
- UI: `screens/Transfer.svelte`, `components/PeerList.svelte`, `TransferCard.svelte`, `OfferDialog.svelte` (ở
  `App.svelte`), `lib/transfers.ts`, `lib/transfers.svelte.ts`; Trang chủ có thẻ hộp thư, công tắc, chấm đỏ.
- Test: `crates/polym-core/tests/transfer_*.rs`, `private_directory.rs`, `support/transfer.rs` (`node()`, fake),
  ca mới trong `redaction.rs`, `gateway/tests/contract_private.rs`, `launcher/tests/transfers.test.ts`.

Việc còn lại (cập nhật 2026-12-13): T052 xong, T068 xong. T066 thiếu cài máy thứ hai; T067 thiếu kịch bản 2–11,
15, 16, SC-002 (cần máy B; kịch bản 7 người dùng cho phép Claude chạy `netbird down`/`up`). Repo trên server giờ ở
nhánh `006-p2p-file-transfer`. Máy dev: profile `test` là tài khoản Google, `test1` là user local `test1` (không có
profile cho user `test`). Phần dưới là ghi chú gốc.

1. **T052 — gateway trên server** (cần cho hộp thư và `user_id`). Push nhánh trước. Cách deploy của 001–005 chưa ghi
   ở đây: xem lại `server/lib/gateway.sh` (`install.sh --bin-dir <thư mục có polym-gateway, polym-admin>` chép vào
   `/usr/local/bin`). Trước khi người dùng chạy (sudo bị chế độ auto chặn): ghi vào `docs/spikes.md` lệnh backup
   binary cũ và lệnh rollback. Sau đó kiểm `GET /users` qua VPN.
2. **T066 — bộ cài**: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`, so
   kích thước với 4,19 MiB.
3. **T067 — E2E** theo `specs/006-p2p-file-transfer/quickstart.md` mục 3 (16 kịch bản) và 4 (SC-002 tốc độ P2P so
   với SMB, RAM). Cần hai máy Windows; thiếu máy thì dùng profile NetBird `test`. Chưa xác minh: cửa sổ có nổi lên khi
   offer tới lúc người nhận đang dùng app khác (R10, fallback là toast); popup offer, toast cần người dùng nhìn/bấm.
4. **T068** — ghi `docs/spikes.md` mục "E2E của 006", đánh dấu task, hỏi người dùng trước khi mở PR.

Bẫy gặp khi viết test 006:
- Giả lập launcher thoát: chạy node trên runtime riêng tạo trong `std::thread`, rồi `rt.shutdown_background()`.
  Dữ liệu còn đệm trong proxy test vẫn tới bên nhận: cắt luôn proxy (`down = true`) cùng lúc.
- Truyền trên loopback rất nhanh: cần `Proxy.slow_ms` để kịp thao tác giữa chừng.
- Dừng listener: `abort()` rồi `await` JoinHandle, nếu không cổng chưa đóng ngay khi hàm trả về.
- File 0 byte: `received = 0 = size`, không được coi là đã nhận xong.
- Cache danh bạ 30 s: test đổi `peer_id` phải đặt `directory_ttl = 0`.
- `cargo test --workspace` chạy hơn 10 phút: chạy nền, ghi log ra scratchpad rồi grep `FAILED|panicked`.

## 4b. 004-network-drives: đã làm và việc còn lại

Quyết định clarify: Fedora ẩn phần ổ mạng (làm ở feature sau); gỡ cài đặt dọn ổ, credential, mục Intranet; mục
"Ổ mạng" trên thanh điều hướng, không có màn Cài đặt; launcher chạy elevated thì báo mở lại bình thường
(`DRIVE_ELEVATED`). Thiết kế: `docs/design.md` 3.7, chi tiết `specs/004-network-drives/research.md` R1–R11.

Đã có:
- `crates/polym-core/src/drives/`: `mod.rs` (DriveKind, Letters, trait `DriveOs`/`DriveConfig`), `errors.rs`
  (Win32 → 9 mã lỗi mới), `reconcile.rs` (Keep/Map/Remap/Taken; chỉ đụng ổ `\\<ip>\polym-*`), `worker.rs` (task
  theo dõi Snapshot, thử lại 2/4/8/16 s khi `SMB_UNREACHABLE`, lấy lại credential một lần khi `SMB_AUTH`, đổi ký tự
  ổ, gỡ kết nối cũ), `cleanup.rs` (gỡ cài đặt). `private.rs` thêm `smb_credential()`.
- `launcher/src-tauri/src/drives_win.rs`: `WinDriveOs` bằng `windows-sys` (WNetAddConnection2W/CancelConnection2W,
  CredWriteW kiểu domain target `<ip>`, ZoneMap `Ranges\Polym`, nhãn `MountPoints2\##<ip>#<share>`).
  `--cleanup-drives` chạy trước single-instance; hook NSIS `launcher/src-tauri/windows/hooks.nsh`.
- UI: `screens/Drives.svelte`, `components/DriveCard.svelte`, thẻ ở Trang chủ, chữ trên StatusBar, lỗi qua
  `ErrorPanel` (nút phụ "Đổi ký tự ổ", "Gỡ kết nối cũ và thử lại"). Gói admin có dòng
  `Ổ: T: (polym-tool) — Máy chủ: <ip> — Mã Windows: <n>`.

E2E trên máy thật (2026-12-09, bản release):
- Đạt: P:/R:/T: tự gắn trong 0,4 s sau Connected; credential `Domain Password` user `polym` LOCAL_MACHINE; ZoneMap
  `:Range=100.89.253.110`, `file=1`; Explorer hiện "Polym Share (P:)", "Polym Release (R:)", "Polym Tool (T:)" (R5);
  ghi P: được, R: bị từ chối; test `#[ignore]` thật của `drives_win.rs` đạt (chạy khi máy đã có credential, không
  thì ra 86). Bộ cài NSIS 4,19 MiB; `polym-launcher.exe` 8,6 MB private working set sau 137 s (cổng 80 MB),
  WebView2 ~174 MB.
- `smb-rotate`: ổ đang gắn vẫn chạy (phiên SMB cũ còn sống). Sau khi gắn mới (`action=Map`) đăng nhập được bằng
  mật khẩu mới.
- **Vấn đề mở 1 — `1219` sau khi VPN nối lại.** Launcher thấy ổ không tới được nên `Remap` (gỡ rồi gắn với user +
  mật khẩu ghi rõ) và gặp `SMB_CONFLICT` (1219); phải bấm "Gỡ kết nối cũ và thử lại". Giả thuyết: Windows đã tự nối
  lại bằng phiên của nó. Hướng sửa chưa làm: gặp 1219 thì gắn lại một lần không truyền user/mật khẩu. Kiểm lại
  trước: `netbird down`, chờ 15 s, `netbird up`, xem log.
- **Vấn đề mở 2 — tự gỡ ổ khi mất mạng (FR-015a, T042) đã TẮT.** Code giữ trong worker (`drop_ours`, test
  `losing_the_network_puts_every_drive_on_hold_then_drops_ours`); app truyền `offline_grace: None` trong
  `launcher/src-tauri/src/main.rs`. Lý do: gỡ ổ T: còn cửa sổ/file mở khi server mất làm `WNetCancelConnection2W`
  chờ ~45 s và Explorer treo theo. Bật lại: `Some(OFFLINE_GRACE)` (10 s), sau khi tìm cách gỡ không khoá Explorer.
- Chưa kiểm: R4 (mở file trên T: có hiện "Open File – Security Warning" không), R8 mã nhóm bảo mật, đổi ký tự ổ
  trên máy thật, cài/gỡ bằng bộ cài NSIS thật (mới chạy `--cleanup-drives` trên bản debug, thoát 0).

Bước tiếp theo:
1. Kiểm lại 1219 (xem trên), sửa nếu còn.
2. Phần chưa kiểm ở trên, theo `specs/004-network-drives/quickstart.md` §2–§7.
3. T041: ghi kết quả vào `docs/spikes.md` (mục "E2E của 004") và cập nhật file này; đánh dấu T040, T041.
4. Hỏi người dùng trước khi push và mở PR `004-network-drives` → `master`.

## 5. Việc còn nợ từ 002 và 003

- Trình duyệt còn phiên Google thì link đăng nhập của `netbird up` nhảy thẳng sang Google, người dùng local không
  chọn được email/mật khẩu. Cách tạm: log out dashboard trước. Gợi ý: nút "Copy link" ở màn đăng nhập.
- Có lần thấy một `up` thừa ngay sau khi vào Connected (Connected → LoggingIn → Connected trong 0,2 giây). Chưa rõ
  do bấm nút hay do supervisor.
- Lỗi gateway private được log dưới target `polym_core::onboard` (dùng chung `error_from`); dễ đọc nhầm.
- Chưa kiểm: mật khẩu cũ bị từ chối sau khi đổi; khoá `Polym/recovery` còn qua cài lại; câu Google/admin trên
  màn Tài khoản (logic đã kiểm qua `/me`); khay "Thoát" bằng tay; kho bí mật trên máy Fedora thật.
- 002: chưa có fixture thật (`invite-*.json`, chuỗi `netbird up` khi pending/blocked); lần E2E kế tiếp nên lưu.
- Admin cần xoá hoặc khoá tài khoản local test của E2E 003. Máy dev còn profile NetBird `test`, `test1` và mục
  `Polym/recovery` của tài khoản test (`cmdkey /delete:Polym/recovery`).

- Máy dev còn ổ P:/R:/T:, credential `100.89.253.110`, ZoneMap `Ranges\Polym` và nhãn MountPoints2 của E2E 004;
  dọn bằng `<target>\release-launcher\polym-launcher.exe --cleanup-drives` nếu cần.

Số đo 003 (bản release, Windows): bộ cài NSIS 4,15 MiB; `polym-launcher.exe` 8,3 MB private working set ở màn
đã kết nối (cổng 80 MB); WebView2 tổng ~178 MB private bytes. E2E 003: `docs/spikes.md` mục "E2E của 003".

## 6. Mẹo môi trường (Windows dev)

- Shell chính PowerShell 5.1; Git Bash dùng được cho script POSIX. Python trên Windows ghi CRLF khi mở file
  text mặc định: dùng `newline=''`, hoặc `sed -i 's/\r$//'` sau đó.
- Log launcher: `%LOCALAPPDATA%\Polym\logs\launcher.<ngày>.log` (UTF-8, PowerShell 5.1 cần `-Encoding UTF8`).
  Cài đặt: `%LOCALAPPDATA%\Polym\settings.json`.
- Đo RAM: đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4. Script `.ps1` bị execution
  policy chặn: chạy `powershell -NoProfile -ExecutionPolicy Bypass -File <script>`.
- **Bản debug tự mở CDP cổng 9222** (`main.rs`, `cfg(debug_assertions)`). MCP `chrome-devtools` (scope local,
  `--browserUrl http://127.0.0.1:9222`) nối thẳng vào app dev: chụp, bấm, đọc console. Script dự phòng:
  `G:/DATA/Project/ProjectCache/polym-launcher/uicheck/shot.mjs`.
- **Tự test UI không cần người dùng bấm:** mở launcher với
  `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"; Start-Process <exe>` (cài ở
  `%LOCALAPPDATA%\Polym\polym-launcher.exe`), `npm i playwright-core` trong scratchpad, `chromium.connectOverCDP
  ("http://127.0.0.1:9222")`, trang đầu của context đầu. Không gọi `browser.close()` (có thể đóng webview); thoát
  bằng `process.exit`. Gọi thẳng backend: `window.__TAURI_INTERNALS__.invoke("tool_runs")`, `run_log`. Nav dùng
  `getByRole("button", { name: "Công cụ", exact: true })`. Toast và menu khay vẫn cần người dùng. Cổng 9222 mở cho
  mọi tiến trình local khi chạy kiểu này: chỉ dùng lúc test.
- Ép relay: người dùng chạy (admin) `netbird service reconfigure --service-env NB_FORCE_RELAY=true` / `=false`;
  sau đó daemon Idle, launcher về Welcome, bấm "Đăng nhập".
- bats local (đặt `TMPDIR` trên G:, xem mục 1): `npm i bats@1.11.0` vào thư mục tạm rồi `bash <dir>/node_modules/bats/bin/bats <đường dẫn tuyệt đối>`.
- Bit thực thi: `git update-index --chmod=+x <file>`.
- Skill `netbird-docs` tra docs NetBird ở `../docs/netbird-docs` (không có `Claude.md` trong skill; đọc
  `CLAUDE.md` của repo docs rồi grep `src/pages/`). Server 0.85.0, client máy dev 0.85.0.
- SSH vào server: `/c/Windows/System32/OpenSSH/ssh.exe -o BatchMode=yes local '<lệnh>'`. Báo `Permission denied
  (publickey)` thì người dùng nạp lại khoá bằng `C:\Windows\System32\OpenSSH\ssh-add.exe`. `sudo` và
  `journalctl -u polym-gateway` cần người dùng chạy; lệnh admin trên server thật (kể cả chạy thử) bị chế độ auto
  chặn, nhờ người dùng chạy.
- Test bằng tài khoản khác trên máy dev: `netbird profile add <tên>` / `netbird profile select <tên>`
  (`netbird logout` bị server từ chối `PermissionDenied`). Quay về: `netbird profile select default`.
- Sửa file bằng script: PowerShell có alias `R` (= `Invoke-History`), đừng đặt tên hàm như vậy. File trong repo
  lẫn LF và CRLF (vd. `launcher/src/App.svelte` CRLF trong working tree): script thay chuỗi phải tự nhận kiểu
  xuống dòng.

## 7. Bẫy đã gặp

- systemd tự bật NoNewPrivileges cho service chạy `User=` khác root khi có `RestrictAddressFamilies`,
  `ProtectKernelTunables`, `ProtectKernelModules`, `LockPersonality` (và các mục liệt kê trong comment của unit),
  dù đã ghi `NoNewPrivileges=no`. Khi đó `sudo` trong gateway hỏng. `install.bats` chặn các mục này.
- Test của server/gateway dùng stub cho `sudo`/`docker`: đường đổi mật khẩu chỉ lộ lỗi khi chạy trên server thật.
  Feature nào gọi wrapper hay lệnh hệ thống mới thì E2E phải chạy thật.

- reqwest đưa URL vào thông báo lỗi → luôn `e.without_url()` trước khi log (test `redaction.rs` bắt được).
- `tokio::time::pause` + wiremock dễ làm timeout reqwest tự chạy; test supervisor dùng fake trait.
- TypeScript 7 làm hỏng svelte-check → giữ `typescript@^5`.
- Cargo không cho đặt `lto`/`panic` theo package → profile riêng `release-launcher`.
- Supervisor của 002 viết code trước test (lệch constitution X). Ở 003 viết test trước cho client gateway,
  sinh `device_id`, và nhánh supervisor mới.
- Chạy nền bật thì đóng cửa sổ không thoát app. Muốn dừng hẳn khi test: "Thoát" trên khay hoặc
  `Stop-Process -Name polym-launcher`.
- `tmpfile` trong `$(...)` mất mảng dọn dẹp; `[ -f x ] && …` cuối hàm dưới `set -e`; SIGPIPE với `pipefail`
  (từ 001, vẫn đúng cho `server/`).
- Test tools dùng thời gian thật, thời lượng ngắn; `tokio::time::pause` cộng `spawn_blocking` gây timeout giả.
- Git Bash đổi `/v`, `/delete`, `/c` thành đường dẫn khi gọi `reg`, `net`, `cmd`: dùng `//v` hoặc PowerShell.
  Heredoc bash nuốt `\\` trong raw string Rust: sửa chuỗi có backslash bằng công cụ Edit/Write.
- Ổ mạng: phiên SMB đã đăng nhập sống qua `smb-rotate`; gắn lại với user + mật khẩu ghi rõ khi Windows còn phiên
  khác ra 1219. `GetFileAttributesW` trên ổ chết treo tới timeout SMB: đừng dò ổ chết trên luồng chính hay trước
  khi gỡ (`DriveOs::remote` chỉ đọc đích, không chạm mạng).
- Không `sleep` dài trong lệnh chạy trước mặt (bị chặn): chạy nền rồi chờ thông báo.
