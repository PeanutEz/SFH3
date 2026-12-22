# Strike Force Heroes 3 — Rust

Bản port Rust chạy offline trên Windows, dùng dữ liệu gốc trong `SFH3_datas/`: 13 bản đồ, 7 luật chơi, 60 preset nhiệm vụ, 55 súng gốc, 8 class, squad tối đa 5 hero, shop, inventory, workshop, tuyển quân và lưu tiến trình. Có trait/perk/killstreak, rarity/upgrade, 32 attachment/armor mod, daily và achievement. Trạng thái hiện tại của source và các phần chưa đạt parity Flash nằm trong [báo cáo triển khai](docs/07-implementation-status.md).

## Chạy game

Bản đóng gói trong `artifacts/packages/`: mở thư mục mới nhất rồi chạy `SFH3-Rust.exe`. Giữ thư mục `assets` cạnh executable. Bản Windows mặc định dùng Vulkan. `Play-compatible.cmd` thử DX12 rồi render bằng CPU khi gặp lỗi khởi tạo đồ họa. Gói cũng có launcher riêng cho từng backend và ghi log GPU vào `%TEMP%`. Không cần Rust, Python, Flash hoặc mạng để chơi bản này.

Chạy từ source khi đã cài Rust và Visual Studio C++ Build Tools:

```powershell
./run.ps1
```

Tái tạo asset từ dữ liệu nguồn:

```powershell
./run.ps1 -PrepareAssets
```

Dependencies/cách chuyển đổi nằm trong [hướng dẫn asset](tools/ASSET-CONVERTER.md). Gói cho ba hệ điều hành: [25 — Đóng gói](docs/25-packaging.md). Trên Windows, đóng gói bằng `./package.ps1`; thêm `-NoBuild` để dùng executable vừa biên dịch, hoặc `-Release` để build release.

Bản gửi một file là `artifacts/packages/SFH3-Portable.exe`. Lần đầu mở, launcher tự giải nén vào `%LOCALAPPDATA%/SFH3-Rust/packages`, sau đó chạy game. Các lần mở sau dùng lại bộ assets đã giải nén. Máy nhận cần Windows 64-bit, một backend đồ họa phù hợp và khoảng 4 GB trống ngoài dung lượng file tải về.

Để tạo lại bản một file từ một gói vừa build, chạy tại thư mục gốc:

```powershell
. ./tools/enter-msvc.ps1
rustc --edition 2024 -O -C target-feature=+crt-static tools/portable_launcher.rs -o target/sfh3-portable-launcher.exe
python tools/package_single_exe.py target/sfh3-portable-launcher.exe <thu-muc-goi> artifacts/packages/SFH3-Portable.exe --runtime C:/Windows/System32/vcruntime140.dll
```

## Điều khiển

| Trong trận | Phím |
|---|---|
| Di chuyển, nhảy, ngồi | A/D hoặc trái/phải; W/Space/lên; S/xuống |
| Ngắm, bắn, nạp đạn | Chuột; chuột trái; R |
| Đổi primary/secondary | Q, Shift hoặc lăn chuột |
| Dùng killstreak đã nạp | E |
| Chuyển hero đang điều khiển | 1–5 hoặc click portrait squad trên HUD |
| Chuột phải | Reload / Killstreak / Swap Gun, theo Options |
| Tạm dừng, bảng điểm, âm thanh | Esc/P; giữ Tab; M |
| Đổi nhạc trận | [ / ] |
| Về menu khi pause/kết quả | H |

Menu dùng chuột: Missions/Custom/Daily để chọn trận; Heroes để quản lý squad, perk và ngoại hình; Inventory/Store để mua, trang bị hoặc bán; Workshop để build blueprint và nâng súng. Blueprint class và hero đặc biệt nhận từ campaign. Perk mở ở level 5/10/15; nâng súng có xác suất thành công và có thể mất sao theo source. Trong menu, H mở Heroes, I Inventory, S Store, W Workshop, C Custom; trái/phải chọn map/nhiệm vụ, lên/xuống chọn mode, F đổi độ khó. Enter chọn/deploy qua màn hình xác nhận squad.

Custom có selector map, mode, 6 mức khó nguồn, số địch, score limit và modifier. Pack Mule giữ spare ammo khi reload, Wizardry không tiêu ammo khi bắn; modifier giảm kill XP và tiền theo hệ số nguồn. Tin Man/Wizardry/Fiesta mở qua secret achievement. Sky9/Tin Man áp dụng lên ragdoll theo force/joint nguồn; solver cục bộ chưa được chứng nhận tương đương Box2D. Fiesta giữ mô tả/hệ số nguồn nhưng export không có nhánh random-weapon-on-spawn. Xem giới hạn chi tiết trong báo cáo triển khai.

Pause dùng plate gốc với scoreboard và options; click Resume hoặc Enter để tiếp tục, Quit hoặc H để về menu. Màn hình kết quả dùng plate PostGame nguồn, hiển thị level/readiness từng hero và tiền đã lưu; click Continue, Enter, Escape hoặc H để về menu. Phần thưởng được lưu khi trận kết thúc, trước khi bấm Continue.

Presentation có rig body/head/tay/súng theo frame nguồn, preview trang bị thật, minimap nguồn, hướng dẫn đầu game, ambient emitter và camera shake có công tắc trong Options. Corpse dùng 14 bộ phận/13 khớp và display list PhysActor, giữ ngoại hình hero, lực súng và physics boxes nguồn. Solver cục bộ, cutscene, voice playback và đầy đủ lighting/gore còn có giới hạn được ghi riêng trong báo cáo triển khai.

Nhân vật trong trận ghép từng bộ phận nguồn từ `gameplay_actors.json`, dùng body/head/color/face/skin/hair của hero đã lưu, kể cả tay áo và bàn tay. Menu giữ sprite animation và chữ HUD giữa các frame; hover có phản hồi sáng/nhấn. Các hiệu ứng pickup, killstreak, cháy/acid/buff dùng clip nguồn. HUD hiện chữ START và thanh quét khi trận bắt đầu; viền điện/lửa/băng/độc ghép cả nhân vật và súng, có inner/outer glow; buff đồng đội dùng inner glow đỏ/vàng/xanh, giáp trắng theo lượng giáp và giữ các filter chồng nhau. Giới hạn so với filter Flash được ghi trong báo cáo triển khai.

Save mặc định: `%LOCALAPPDATA%/SFH3-Rust/profile.json`, có bản sao thế hệ trước `.bak`. Lưu riêng XP/level/readiness/perk/trang bị/ngoại hình từng hero, squad, tiền, item, shop, blueprint, campaign, daily, achievement và options. Match receipt ngăn trả thưởng trùng; daily nhận thưởng thắng một lần mỗi ngày theo ngày Asia/Saigon. Save có atomic rename, phục hồi backup, migration version cũ, OS lock và kiểm tra thay đổi từ instance khác trước khi ghi. Nếu một cửa sổ khác đã cập nhật cùng profile, lần ghi từ dữ liệu cũ bị từ chối; mở lại game để nạp tiến trình mới. Có thể dùng save riêng bằng `--profile PATH`.

## Kiểm tra

```powershell
. ./tools/enter-msvc.ps1
cargo test --workspace --locked
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/asset-validation.json
cargo run -p sfh_tools -- audit assets 9000 artifacts/map-mode-audit.json
```

`SFH3_datas/` (game gốc) chỉ có trên máy phát triển, không có trong git. Dựng và chạy game không cần thư mục này. Thiếu nó thì các phép so với script gốc trong test Rust tự bỏ qua, còn converter, test Python và rasterizer không chạy được. Bảng số liệu nằm trong `crates/sfh_app/src/source_tables/`, tái sinh bằng `python tools/prepare_source_tables.py`.

Mô phỏng bot đấu bot và phát lại một trận theo seed (luật ở [RULES.md](RULES.md), kết quả ở [TEST_REPORT.md](TEST_REPORT.md)):

```powershell
cargo run --release --locked -p sfh_tools -- matches assets --games 1820 --threads 6
cargo run --release --locked -p sfh_tools -- replay assets --map gorge --mode ctf --seed 100350
```

Chạy kiểm tra cửa sổ với asset thật, tự chụp ảnh và thoát:

```powershell
./run.ps1 --smoke-test --map frigate --mode dom --frames 540 --capture artifacts/game.png --profile artifacts/test-profile.json
```

Các tùy chọn: `--map ID`, `--mode ID`, `--score N`, `--seconds N`, `--start` (vào trận ngay), `--demo` (bot điều khiển player, không thưởng), `--asset-root PATH`, `--frames N`, `--capture PATH`. Tests và ảnh chứng minh hành vi nội bộ; không chứng minh parity runtime gốc.

## Tài liệu nguồn

Chân dung squad trong trận đã bỏ số/thời gian tự thêm dưới tile và sửa hòa màu trên nền cảnh. Xem [23 — Màu squad HUD](docs/23-hud-squad-source-colors.md).

Buff đồng đội và viền elemental đã được đối chiếu lại với Status/Unit và ảnh tham chiếu. Xem [22 — Buff và viền nguyên tố](docs/22-team-buffs-and-elemental-outlines.md).

Đã sửa chữ Dismiss/Back, ẩn Recruit sau khi tuyển trong ngày, dùng chung RNG
đã lưu cho tuyển quân, giữ FX/đường đạn/ragdoll qua đoạn kết và bỏ quảng cáo,
social/media theo yêu cầu. Xem [21 — Tuyển quân và đoạn kết](docs/21-recruit-buttons-end-and-offline-ui.md).

Ulti và kết trận đã được rà lại theo Unit/Score/Status/Hud/PostGame nguồn:
icon, glow, thanh nạp, hiệu ứng beam/trụ và đủ151 frame kết trận.
Xem [20 — Ulti, hiệu ứng súng và kết trận](docs/20-match-streak-and-end-source-recheck.md).

Thẻ súng/perk và hover Heroes/Inventory/Store đã chuyển sang display list,
mask, timeline và typography ItemBox nguồn; footer che roster đang thu.
Xem [19 — ItemBox và menu nguồn](docs/19-itembox-and-menu-source-parity.md),
thay cho mô tả popup đặt cạnh lưới ở các lượt trước.

Inventory, Store và Workshop đã được rà lại shape/card/mask nguồn; thanh
DAY/FUNDS dùng chữ sắc nét và số có phân cách hàng nghìn theo yêu cầu đọc rõ.
Xem [18 — Quản lý đồ và thanh trạng thái](docs/18-commerce-and-readable-footer.md).

Lượt sửa Tab/portrait/Heroes khử bảng điểm cũ chồng lên ScoreBar, giữ zoom và
mask đầu nhân vật nguồn, giảm nền portrait quá chói và thay panel/card Heroes
bằng art/text field nguồn. Xem [17 — Tab, portrait và Heroes](docs/17-tab-portraits-heroes-source.md).

Đợt rà lại 2026-11-02 khôi phục art nguồn cho title, Missions/Custom, Pause,
scoreboard và Battle Results; sửa các sai lệch ammo, đóng băng, hiệu ứng và
giới hạn kho. Xem [16 — Rà lại nguồn, UI và bản Windows](docs/16-source-recheck-and-package.md)
để biết phạm vi đã kiểm tra và các phần chưa thể công bố parity Flash.

Giá hire, chuyển động Heroes/hộp Hire và nhịp tiếng súng Elemental đã được
đối chiếu lại với ActionScript; xem
[15 — Heroes, tuyển quân và nhịp bắn](docs/15-heroes-hire-fire-source-check.md).

Hover/nhấn dùng trạng thái nút gốc; chớp đầu nòng, khói, máu và hiệu ứng
va chạm theo từng súng đã được nối vào runtime. Xem
[13 — Hover và hiệu ứng bắn/trúng đạn](docs/13-hover-combat-feedback.md).

Bảng điểm Pause/Tab, mask thanh điểm, tên/cấp trên đầu và chữ Headshot đã
được đối chiếu lại; xem [14 — HUD và Headshot](docs/14-scoreboard-identity-headshot.md).

Đợt sửa bot/đạn/dây đu đối chiếu trực tiếp `AI.as`, `Guns.as`, `Bullet*.as`
và timeline `UnitMC`: lịch nhận mục tiêu/tư thế của bot, đầu nòng và vệt đạn
riêng từng súng, cùng dây/tay bám dây gốc khi xuất hiện. Xem
[12 — Bot, đường đạn và dây đu](docs/12-bot-projectile-rappel-parity.md)
để biết bằng chứng kiểm tra và phần chưa thể chứng nhận tương đương Flash.

Đợt 2026-10-31 bổ sung SlotMachine có save chờ nhận thưởng, Custom squad-code
copy/paste và intro/ending/credits theo source, cùng sửa bitmap ColorTransform.
Xem [báo cáo đối chiếu mới](docs/10-source-parity-delivery.md) để phân biệt phần
đã chạy với các khoảng trống còn lại; chưa có chứng nhận parity Flash 100%.

Các specs/roadmap ban đầu được giữ làm baseline thiết kế. Trạng thái triển khai hiện tại nằm ở [07 — Implementation status](docs/07-implementation-status.md).

- [00 — Project spec](docs/00-project-spec.md)
- [01 — Source audit](docs/01-source-audit.md)
- [02 — Gameplay spec](docs/02-gameplay-spec.md)
- [03 — Rust architecture](docs/03-rust-architecture.md)
- [04 — Asset pipeline](docs/04-asset-pipeline.md)
- [05 — Roadmap](docs/05-roadmap.md)
- [06 — Validation and parity](docs/06-validation-and-parity.md)
- [08 — Liên kết asset, code nguồn và runtime](docs/08-asset-source-mapping.md)
- [09 — Quét toàn bộ source và khoảng trống còn lại](docs/09-source-parity-audit.md)
- [10 — Triển khai SlotMachine, squad-code, cinematic và bitmap rendering](docs/10-source-parity-delivery.md)
- [11 — Cấu trúc asset theo bản gốc](docs/11-asset-layout.md)
- [ADR 0001](docs/adr/0001-runtime-and-port-strategy.md)

Nguồn nhận diện SFH3 v20.8s, stage 800×600, mô phỏng 30Hz. Asset gốc không bị sửa; output chuyển đổi nằm trong `assets/derived/`, được chia theo các nhóm thư mục của `SFH3_datas`. Xem [11 — Cấu trúc asset theo bản gốc](docs/11-asset-layout.md) để tra đường dẫn và quy tắc phân loại. Các catalog runtime nằm trong `assets/derived/scripts/`.

UI mới có Options với Back/xác nhận xóa, hộp tuyển hero ngẫu nhiên một lần mỗi ngày, Victory scoreboard → Battle Results → Missions. Nhấn HEROES để mở roster; các tab bổ sung xuất hiện sau giai đoạn hướng dẫn.
