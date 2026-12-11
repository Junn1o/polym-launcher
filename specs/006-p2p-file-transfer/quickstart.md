# Quickstart: kiểm tra gửi file

## 1. Tự động

```powershell
cargo test -p polym-core transfer      # giao thức trên loopback, safe_name, resume, hộp thư (thư mục tạm)
cargo test -p polym-gateway users      # GET /users
cargo clippy --workspace --all-targets -- -D warnings
npm --prefix launcher run check; npm --prefix launcher test
```

Test giao thức chạy server thật trên `127.0.0.1` với dải cho phép là `127.0.0.0/8`, và một test dải `100.64.0.0/10`
để kiểm việc từ chối IP ngoài dải (SC-005).

## 2. Chuẩn bị E2E

- Hai máy Windows (A, B) trong VPN, cùng bản launcher mới. Máy dev có thể dùng profile NetBird `test` làm máy thứ
  hai nếu không có máy B (mục 6 handoff).
- `launcher.toml` không có `send_file = false`.
- Kiểm quy tắc tường lửa NetBird trên B:
  `netsh advfirewall firewall show rule name=Netbird` → inbound, LocalIP = IP NetBird của B.
- Kiểm `netbird status -d` để biết A–B đang `P2P` hay `Relayed`.

## 3. Kịch bản

| # | Bước | Kết quả mong đợi | Spec |
|---|---|---|---|
| 1 | B: mở "Gửi file" lần đầu | thẻ mời bật; bấm "Bật" → bật ngay, không UAC; khay đổi tooltip | FR-012a, FR-010a |
| 2 | A: mở "Gửi file" | B có chấm xanh trong ≤ 60 s; A không thấy chính mình | US1 #1, US4 |
| 3 | A gửi 3 file (> 100 MB) cho B | popup trên B có tên, số file, dung lượng, đếm ngược; A "Đang chờ…" | US1 #2 |
| 4 | B chấp nhận | cả hai thấy tiến trình, tốc độ, còn lại; file ở `Downloads\Polym\<A>\`; `Get-FileHash` khớp | US1 #3–4 |
| 5 | Gửi lại cùng file | tên `x (1).ext` | US1 #6 |
| 6 | B từ chối / để hết 60 s | A thấy "đã từ chối" / "không phản hồi" | US1 #5 |
| 7 | Gửi 2 GB, B `netbird down` ở ~50%, 30 s sau `netbird up` | tự tiếp tục từ ~50%, băm khớp | US2 #1, SC-003 |
| 8 | Như 7 nhưng tắt hẳn launcher B, mở lại sau 6 phút | A thấy "Gửi bị gián đoạn"; "Gửi tiếp" → B chấp nhận lại → tiếp từ phần đã có | US2 #2, FR-023a |
| 9 | Trong lúc nhận, mở `Downloads\Polym\<A>\` | không thấy file dở | US2 #4 |
| 10 | A huỷ giữa chừng | B "A đã huỷ", `.polym-incoming\<id>` bị xoá | US2 #5 |
| 11 | B tắt "Nhận file"; `Test-NetConnection <IP B> -Port 47800` từ A | không kết nối được; A thấy gợi ý hộp thư | US4 #2, SC-005 |
| 12 | B tắt launcher; A gửi 2 file vào hộp thư B | file + `polym-meta.json` trong `P:\_inbox\<user_id B>\<batch>\`; ngày sửa là hôm nay | US3 #2 |
| 13 | B mở launcher | ≤ 10 s thấy "Bạn có 2 file từ A" + toast; "Lưu về máy" → file về, batch bị xoá | US3 #3–4, SC-007 |
| 14 | Tab Lịch sử | đủ các lần trên với trạng thái đúng; "Mở thư mục" | US5 |
| 15 | Kéo thư mục vào vùng gửi | câu nén .zip | FR-020 |
| 16 | Đổi thư mục nhận, nhận file | file ở `<thư mục mới>\<A>\` | US4 #4 |

## 4. Đo

- SC-002: chép 2 GB qua `P:` (Explorer) và gửi P2P cùng file khi `P2P` trực tiếp; ghi hai tốc độ.
- Bộ cài NSIS và RAM `polym-launcher.exe` idle (đoạn đo ở `specs/002-register-and-approve/quickstart.md` mục 4),
  RAM WebView2.
- Ghi kết quả vào `docs/spikes.md` mục "E2E của 006".
