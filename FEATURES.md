# FEATURES — đối chiếu app gốc và bản Rust

Khảo sát ngày 2026-12-22, commit `95a5deb1`. Đã sửa F-01, giảm bộ nhớ (F-02), hỏi trước khi thoát, báo lỗi file lưu, báo thiếu hoặc hỏng tài nguyên, đường dẫn lưu, clipboard và script đóng gói; các dòng khác chưa sửa. Giao diện giữ như bản gốc theo quyết định của người dùng; không làm các đề xuất chỉnh giao diện trong `docs/24-ui-ux-review.md`. Lỗi hiển thị và thao tác đã sửa hoặc còn lại nằm trong `UI_ISSUES.md`.

## Cách đọc

- **Đủ**: đã kiểm chứng bằng build và chạy thật.
- **Một phần**: có trong bản Rust nhưng còn khoảng thiếu đã xác định.
- **Thiếu**: app gốc có, bản Rust không có.
- **Chưa rõ**: có code tương ứng (thường kèm test) nhưng chưa kiểm chứng được, hoặc chưa đủ chứng cứ về app gốc.
- Nguồn gốc nằm trong `SFH3_datas/scripts/`; file Rust nằm trong `crates/`. "BC nn" là báo cáo `docs/nn-*.md`; đây là lời khai của các đợt trước, chưa được chạy lại.
- P0: không chạy hoặc không phát hành được. P1: người chơi thấy rõ. P2: tinh chỉnh.

## 1. Nền tảng và phát hành

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| F-01 Khởi động ổn định | Trước: sập trong khoảng 3 giây, `memory allocation of 8388608 bytes failed`. Sau khi thêm `asset_reader.rs` và bỏ bản sao RAM của ảnh giao diện: 9/9 lần chạy bản cuối không sập (một lần mở như người chơi, 20 giây), 410 test Rust đạt. Mới thử trên một máy (RTX 3060, 16 GB RAM); đỉnh bộ nhớ cam kết 6,7–7,5 GB nên máy ít RAM vẫn có thể sập, xem F-02 | Một phần | P0 | Trung bình |
| F-02 Giảm bộ nhớ ảnh | Hoạt cảnh lớn và cắt cảnh nay nạp theo màn hình (`on_demand_art.rs`). Đo trên một máy: mức ổn định 5,3 xuống 4,3 GB, đỉnh 6,4–6,6 xuống 5,1–5,6 GB. Phần ảnh còn lại vẫn nạp lúc mở; chưa thử máy 8 GB RAM | Một phần | P0 | Khó |
| F-03 Build, clippy, test trên máy này | rustc 1.100.1 và VS Build Tools 2022. Build, fmt, `clippy -D warnings` và 423 test Rust đạt. Hai luật `too_many_arguments`, `type_complexity` tắt trong `Cargo.toml` vì không hợp với Bevy. 19/24 file test Python còn lỗi vì thiếu thư viện hệ thống Cairo (`libcairo-2.dll`) | Một phần | P0 | Dễ |
| F-04 CI và gói cho 3 hệ điều hành | `.github/workflows/packages.yml` và `packaging/`. Mới dựng và chạy thử thư mục portable Windows trên máy phát triển; workflow chưa chạy lần nào, xem `docs/25-packaging.md` | Một phần | P0 | Khó |
| F-05 Quyền phân phối tài nguyên gốc | Gói game chứa hình, âm thanh, font của SFH3; repo không có giấy phép | Chưa rõ | P0 | Chưa rõ |
| F-06 Dung lượng gói | Game không đọc SVG; bỏ 3,1 GB SVG thì gói Windows giải nén còn 567 MB (`packaging/copy-assets.sh`, `package.ps1`) | Đủ | P1 | Trung bình |
| F-07 Đường dẫn save theo từng OS | `profile.rs` `data_dir`: Windows `%LOCALAPPDATA%`, macOS `~/Library/Application Support`, Linux `$XDG_DATA_HOME` hoặc `~/.local/share`. Có test; chưa chạy trên macOS và Linux thật | Một phần | P1 | Dễ |
| F-08 Clipboard trên macOS và Linux | `clipboard.rs` gọi `pbcopy`/`pbpaste`, `wl-clipboard`, `xclip` hoặc `xsel`; thiếu cả ba thì báo cần cài gì. Chưa chạy trên macOS và Linux thật | Một phần | P1 | Trung bình |
| F-09 Báo lỗi khi thiếu hoặc hỏng tài nguyên | Thiếu file hoặc danh mục JSON hỏng: mở cửa sổ nêu tên file và cách sửa. Map hỏng khi vào trận: hiện thông báo, menu vẫn dùng được. Đã thử cả ba trong game thật trên Windows. Ảnh hoặc âm thanh lẻ bị hỏng chỉ ghi ra console | Một phần | P1 | Trung bình |
| F-10 Không chặn luồng giao diện | Nạp map vẫn chạy trên luồng chính nhưng chỉ mất 5–26 ms cho 13 map (đo trên một máy, bản dev, file đã nằm trong cache), nên không tách luồng. Ổ đĩa chậm có thể lâu hơn | Một phần | P1 | Trung bình |

## 2. Mở game

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| Màn hình tải có phần trăm | `LoaderScreen.as`; Rust `title_ui.rs:171-456`. Tự bỏ qua sau 10 giây dù chưa tải xong | Một phần | P1 | Dễ |
| Nút PLAY trên màn hình tải | `LoaderScreen.as` MouseDown; Rust tự chuyển tiếp | Một phần | P2 | Dễ |
| Logo Armor Games, Not Doppler, Sky9 | `Main.as` renderDone đến logoSky9Done; không thấy trong Rust | Thiếu | P2 | Trung bình |
| Intro, bỏ qua được | `Cutscene.as:147`; `cinematics.rs:131`, BC 10 | Chưa rõ | P1 | Dễ |
| Title và nút PLAY | `Logo_Splash.as`; `title_ui.rs`, `original_ui.rs:2412` | Chưa rõ | P1 | Dễ |
| Hỏi trước khi thoát (phần thêm, app gốc chạy trong trình duyệt) | `dialog_ui.rs`; duyệt ở `docs/24-ui-ux-review.md` mục 1. Đã thử bằng bàn phím trên game thật; chuột chưa thử | Một phần | P0 | Dễ |

## 3. Menu

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| Bản đồ chiến dịch, 48 nhiệm vụ và 12 challenge | `Menu.as:500-850`; `mission_ui.rs`, BC 07 | Chưa rõ | P1 | Trung bình |
| Độ khó Normal, Hard, Insane | `Menu.as` MouseDown "missions"; `frontend.rs:71` | Chưa rõ | P1 | Dễ |
| Độ khó FUN (mức 0) | `Menu.as` có nhãn và nhánh daily, nhưng hai nút đổi bị ẩn ở daily, nên có vẻ người chơi không tới được | Chưa rõ | P2 | Dễ |
| Custom: chế độ, map, điểm, số địch, độ khó, modifier | `Menu.as` case 1; `custom_runtime.rs`, `frontend.rs` | Chưa rõ | P1 | Dễ |
| Custom đấu mã đội, báo mã sai | `SD.as:603`, `Menu.as` txt_codedesc; `squad_code.rs:54,145` | Một phần (chỉ dán được trên Windows) | P1 | Dễ |
| Daily và trạng thái đã hoàn thành | `SD.as:310`; `metagame.rs:115` | Chưa rõ | P1 | Dễ |
| Hướng dẫn lần đầu trong menu | `Menu.as:500-540` tutorial 1, 2, 4; `mission_ui.rs`, `flow_ui.rs` | Chưa rõ | P1 | Dễ |
| Heroes: roster 15, perk, ngoại hình, đổi tên, sa thải | `Menu.as:855`; `hero_ui.rs`, `profile.rs:1294` | Chưa rõ | P1 | Trung bình |
| Tuyển quân ngẫu nhiên mỗi ngày | `GetItem.as` "hire"; `profile.rs:1177` | Chưa rõ | P1 | Dễ |
| Chọn đội, bắt buộc có captain, copy mã đội | `Menu.as:981`; BC 07 | Chưa rõ | P1 | Dễ |
| Inventory, trang bị, bán | `Menu.as:1149,1246`; `inventory_ui.rs` | Chưa rõ | P1 | Dễ |
| Store 12 món, mua có xác nhận | `SD.as:540`; `profile.rs:398` | Chưa rõ | P1 | Dễ |
| Máy quay thưởng | `SlotMachine.as`; `slot_machine.rs` | Chưa rõ | P1 | Dễ |
| Workshop: chế tạo và nâng cấp | `Menu.as:1316,2430`; `metagame.rs:447` | Chưa rõ | P1 | Dễ |
| Medals, medal bí mật, popup đạt được | `Menu.as:1435`; `metagame.rs:182`, `original_ui.rs:4723` | Chưa rõ | P1 | Dễ |
| Hộp nhận thưởng, bán ngay | `GetItem.as:131-140`; `flow_ui.rs`, `profile.rs:1135` | Chưa rõ | P1 | Dễ |
| Hero thưởng `$akq` | `Menu.as` bt_akqhero; `original_ui.rs:213` | Chưa rõ | P2 | Dễ |
| App Store, mạng xã hội, đăng nhập Armor Games | `Menu.as` "appstore", `AGI.as`; đã bỏ theo yêu cầu trước (BC 21), nhưng banner Extraction/App Store vẫn hiện ở Missions và Custom | Thiếu (có chủ đích) | P2 | Dễ |

## 4. Trong trận

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| 7 chế độ: DM, One Man Army, Gun Game, TDM, CTF, Domination, Team Gun Game | `Stats_Misc.as:23`; `sfh_core/src/lib.rs:20` | Chưa rõ | P1 | Trung bình |
| Elimination, Team Elimination, Outbreak | `Stats_Misc.as` có định nghĩa nhưng danh sách `gameModes` không đưa vào | Chưa rõ | P2 | Khó |
| 13 map và va chạm | BC 07 | Chưa rõ | P1 | Trung bình |
| Bot hoàn thành CTF | BC 12, 16: Canyon và Caves chưa ghi cờ sau 30.000 tick | Một phần | P1 | Khó |
| 55 súng, 8 class, trait, perk, killstreak | `Stats_Guns.as`, `Stats_Classes.as`, `Stats_Perks.as`; BC 07, 15, 20 | Chưa rõ | P1 | Trung bình |
| Nhân vật chết, văng xác | `PhysWorld.as` dùng Box2D; `ragdoll.rs` là xấp xỉ | Một phần | P2 | Khó |
| Hướng dẫn trong trận | `Game.as` tut1, tut2; `mission_runtime.rs:682` | Chưa rõ | P1 | Dễ |
| Trận trùm Mike và Justin | `Game.as:320-400`; `mission_runtime.rs:574` | Chưa rõ | P1 | Dễ |
| HUD, killfeed, radar, Headshot | `Hud.as`, `Radar.as`; `gameplay_ui.rs`, `killfeed.rs`, `radar.rs` | Chưa rõ | P1 | Trung bình |
| Đổi hero khi chết | `Hud.as:505-535`; `main.rs:1895-1935` | Chưa rõ | P1 | Dễ |
| Tạm dừng, xác nhận thoát, đổi nhạc | `Hud.as:416-500`; `original_ui.rs` | Chưa rõ | P1 | Dễ |
| Tự dừng khi cửa sổ mất focus | `Game.as` flashDeactivate; `main.rs:1732` | Chưa rõ | P1 | Dễ |
| Cảnh động trên bản đồ | `Arena.as:650-656`, symbol 3454; `map_decor.rs`. Đã xem trên game thật ở Factory, Caves, Temple, Frigate, Volcano | Một phần (dung nham lớn 15 hình/giây) | P2 | Trung bình |
| Glow, blend như Flash | BC 16, 22: bevel, blend chưa đủ | Một phần | P2 | Khó |
| Kết trận, XP, tiền, lên cấp | `PostGame.as`; `results_ui.rs`, `progression_ui.rs` | Chưa rõ | P1 | Dễ |
| Ending và credits | `Game.as` destroy; `cinematics.rs:134` | Chưa rõ | P1 | Dễ |

## 5. Phím tắt

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| Di chuyển, nhảy, ngồi: WASD, mũi tên, Space | `AI.as:674-935`; `main.rs:1937-1942` | Chưa rõ | P1 | Dễ |
| R nạp đạn; Q hoặc Shift hoặc lăn chuột đổi súng; E hoặc Ctrl killstreak; Esc hoặc P dừng | `AI.as` doKey, `Game.as:614`; `main.rs:1945-1957,1702` | Chưa rõ | P1 | Dễ |
| Chuột phải theo cài đặt | `SD.rightclick`; `main.rs:1945-1957` | Chưa rõ | P1 | Dễ |
| Phím không thấy trong app gốc: Tab, M, `[` `]`, 1–5, H, phím tắt menu, Enter | `Menu.as` KeyDown chỉ có phím debug; `original_ui.rs:1508-1640` | Chưa rõ (cần bạn quyết giữ hay bỏ) | P2 | Dễ |
| Điều hướng toàn menu bằng bàn phím | App gốc không có; Rust mới có một phần phím tắt. Thuộc Giai đoạn 2 | Một phần | P1 | Trung bình |

## 6. Cài đặt

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| Quality | `Menu.as:2473`; Rust đổi MSAA (`main.rs:710`) | Chưa rõ | P2 | Dễ |
| Effects, Gore, Bloody screen, Screen shake | `Menu.as:2477-2500`; `effects.rs:1309`, `main.rs:2479`, `original_ui.rs:3896`, `camera_motion.rs` | Chưa rõ | P1 | Dễ |
| Lights | Rust lưu nhưng không dùng. Theo BC 16, 13 map gốc cũng không có đèn, nên nút có thể vốn không tác dụng | Chưa rõ | P2 | Dễ |
| Music, Sound | `SH.as`; `music.rs`. Thanh âm lượng là phần thêm của bản Rust | Chưa rõ | P1 | Dễ |
| Voices | Chỉ có nút và giá trị lưu; chưa tìm thấy file thoại trong nguồn (BC 09, 16) | Chưa rõ | P2 | Chưa rõ |
| Giảm nhạc khi có lời thoại | `SH.as` EnterFrame hạ còn 0,4; `music.rs` fade không có nhánh này | Thiếu | P2 | Dễ |
| Xóa dữ liệu có xác nhận | `Menu.as` bt_delete; `original_ui.rs` ResetPrompt | Chưa rõ | P1 | Dễ |

## 7. Trạng thái rỗng, đang tải, lỗi

| Tính năng | Nguồn chứng cứ | Trạng thái | Ưu tiên | Độ khó |
|---|---|---|---|---|
| Slot đội trống, thiếu captain | `Menu.as:981-1148,1638`; BC 07 | Chưa rõ | P1 | Dễ |
| Thiếu tiền, không đủ level, kho đầy | `GetItem.as`, `ItemBox.as`; BC 07, 15 | Chưa rõ | P1 | Dễ |
| Save lỗi, hỏng hoặc từ bản mới hơn | `profile.rs` `load_at`, `problem_message`; hộp thoại `dialog_ui.rs`. Đã thử trên game thật: file hỏng (giữ bản `.corrupt-…`), khôi phục từ `.bak`, file từ bản mới hơn (không bị ghi đè). Chưa có nút Retry khi lưu lỗi | Một phần | P1 | Dễ |
| Chuyển vào trận khi map chưa tải xong | Rust nạp map ngay lúc deploy (`main.rs:1814`); không thấy màn hình chờ riêng | Một phần | P1 | Trung bình |

## 8. Kết quả kiểm tra lần này

| Kiểm tra | Kết quả |
|---|---|
| `cargo build/fmt/clippy/test` | Build, fmt đạt; 410 test đạt; clippy `-D warnings` không đạt (khoảng 200 cảnh báo có sẵn) |
| Test Python | 24 file: 5 đạt, 19 lỗi vì thiếu `libcairo-2.dll`. `cairosvg` đã cài nhưng không kèm thư viện này trên Windows |
| `validate_assets.py` | Đạt |
| `source_integrity.py` | Không đạt: 18.591/18.595 file khớp. 4 file lệch thuộc thư viện Google Analytics, không phải code game; nghi do `core.autocrlf=true` |
| Chạy bản đóng gói 03/11 | Sập khi mở. Chưa đóng gói lại; bản build từ mã nguồn hiện tại đã mở được |
| So trực tiếp với app gốc | Chưa làm được: không có Flash; `assets.swf` là thư viện tài nguyên |

**Nguyên nhân F-01:** (1) mỗi file đang đọc giữ một bộ đệm 8 MiB của crate `blocking`, và Windows không giới hạn số file mở; (2) ảnh giao diện giữ thêm một bản trên RAM. Đã sửa cả hai. Không dùng `RenderAssetBytesPerFrame` của Bevy 0.20.1: khi bật, 5/6 lần chụp mất ảnh nền; tắt thì 3/3 lần đúng. Chưa rõ cơ chế bên trong Bevy.

Ghi chú: `CLAUDE.md` trỏ tới `AGENT.md`, nhưng file thật là `AGENTS.md`.

## 9. Cần bạn quyết định

1. Bạn có quyền phân phối tài nguyên SFH3 không? Câu trả lời quyết định có phát hành công khai được hay không.
2. Giữ hay bỏ các phần bản Rust tự thêm: phím tắt ở mục 5 và thanh âm lượng?
3. Có cần ba logo nhà phát hành lúc mở game không?
4. Bạn có file thoại hoặc bản SFH3 chạy được để đối chiếu không?
5. Bỏ qua Elimination, Team Elimination, Outbreak và độ khó FUN vì người chơi gốc có vẻ không tới được?
