# Đối chiếu VFX khi bắn: bản gốc và bản Rust (2026-12-23)

Đã sửa #1 đến #20 và lỗi vệt tóc sau khi được duyệt. Cột "Hiện tại" là trạng thái **trước khi sửa**.

- Bản gốc: ActionScript và asset đã export trong `SFH3_datas/`. Không chạy được Flash và không có video, nên **mọi dòng KHỚP đều là "chỉ khớp data"**.
- Bản trước khi sửa: `feature/phase-3-p0`, `8b93b975`.
- Brief không điền case sai cụ thể, nên Bước 1 trace đường đi chung của mọi súng.

## 1. Logic chọn VFX

| Bước | Bản gốc | Bản Rust |
|---|---|---|
| Mặc định | `Stats_Guns.addItem`: smoke / bulletspark / pistol | `tools/prepare_effects.py` xuất ra `effects.json` |
| Theo loại súng | `switch(type)` ghi đè (sniper, shotgun, rocket: bigsmoke…) | như trên |
| Theo từng súng | object `extra` ghi đè cuối cùng | như trên |
| Độ hiếm Custom | `extraPerf` ghi đè số viên, burst, params, cls | `WeaponStats::from_source` |
| Phụ kiện | Không phụ kiện nào đổi clip VFX. Chỉ đổi nhịp bắn, tầm, độ tản, bán kính nổ, hiệu ứng trạng thái | `Unit::gun_stats` |
| Thiếu data | `effShoot`/`effHit`/`effShell` rỗng thì không tạo | như vậy |

Game không có suppressor. Mỗi hero chỉ có một ô phụ kiện (`weaponMod`), nên không có tổ hợp nhiều phụ kiện.

## 2. Kết quả

"Mọi" ở cột Phụ kiện nghĩa là 17 phụ kiện và cả khi không gắn.

| # | Súng | Phụ kiện | Hiệu ứng | Bản gốc | Hiện tại | Nguyên nhân | Cách sửa | Trạng thái |
|---|---|---|---|---|---|---|---|---|
| 1 | Tất cả, gồm cận chiến | Mọi | Người bắn lóe sáng | BevelFilter 1 khung mỗi phát, màu FFFFCC hoặc FFFF99, theo hướng ngắm (`Guns.as:582`) | Không có | Chưa port | Thêm vào bộ filter chung ở `gameplay_status.rs` | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 2 | Mọi súng có khói, tia lửa, nổ, máu, đạn phun | Mọi | Góc xoay clip | Chọn ngẫu nhiên 2 góc (0/180°) hoặc 3 góc (0/120/240°) (`Effect.as`, `BH.as`) | Luôn 0°, trừ `gas_rocket` | Chỉ viết riêng cho `gas_rocket` | Xuất số góc của từng clip vào `effects.json`, dùng chung khi vẽ | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 3 | 42 súng có vỏ đạn | Mọi | Vỏ đạn xoay | Chạy lặp 15 khung | Một khung ngẫu nhiên, đứng yên | `step_shells` không tăng khung | Bắt đầu ở khung 1, tăng mỗi tick | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 4 | 42 súng có vỏ đạn | Mọi | Vị trí vỏ đạn | x = `unit.x` + 28 px theo hướng ngắm | Cộng thêm x của khớp tay (lệch 4,5 px với khớp thử) | Dùng `aim_pivot.x` | Sửa công thức trong `fire_from` | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 5 | 42 súng có vỏ đạn, độ hiếm gây kẹt đạn | Mọi | Phát bị kẹt | Vẫn văng vỏ, lóe sáng, chạy animation bắn | Không có gì | `fire_from` thoát sớm | Phát các event đó trước khi xét kẹt | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 6 | Intervention, Lynx, L115, MK14, G36R, Rail Gun, Ion Cannon, Betsy, M202 Custom | Mọi | Tia bền, khung đầu | Vẽ 2 lượt: alpha 1, rồi nét đã mờ (0,97 với súng bắn tỉa) | Chỉ có nét đã mờ | Tia bị làm già ngay trong tick bắn | Giữ thêm lượt vẽ đầu | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 7 | Mọi súng không cận chiến | Mọi | Trúng lính phản đạn | Thêm một `bulletspark` ở điểm chạm | Thiếu | Chưa port | Thêm vào nhánh phản đạn chung | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 8 | Tesla, Laser Cutter, Rail Gun, Ion Cannon, Pulse Rifle, DSR1, 3 súng phun | Mọi | Trúng xác | Vẫn có `bloodmist` | Không có | Lọc nhầm theo `noBlood` | Bỏ điều kiện này ở nhánh xác | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 9 | Súng Line_Basic, cận chiến, SMAWG, M202, Panzer, MK32 | Mọi | Vị trí `effHit` khi trúng xác | Lùi một bước (10 px với đạn tia, 5 px với rocket) | Ngay điểm chạm | `corpse_impact` không lùi | Truyền vị trí đã lùi | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 10 | GL06 | Mọi | Lựu đạn trúng xác | Dính vào xác, nổ khi hết giờ | Nổ ngay | Nhánh xác không xét `Proj_Stick` | Cho dính vào xác | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 11 | Flame Thrower, Freeze Ray, Acid Hound | Mọi | Lửa/băng/axit tại điểm trúng | Ảnh đạn chạy nốt animation (`createEffectAtFrame`) | Tắt ngay | Chưa port | Thêm event có khung bắt đầu | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 12 | SMAWG, M202, Panzer, MK32, Shuriken, Pulse Rifle, DSR1, 3 súng phun | Mọi | Bắn sát nòng | Trúng hai lần: lúc tạo đạn và ngay khung đó | Một lần | Port không xét va chạm lúc tạo đạn | Xét va chạm lúc tạo. **Sẽ tăng cả sát thương sát nòng** | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 13 | Five Seven, MTAR, ARX 160, DB12 | Auto Trigger (súng chính) | Nhịp VFX | Tự động đều | Vẫn bắn loạt | `burst` không bị tắt | Xóa `burst` khi có `auto` | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 14 | 5 vũ khí cận chiến | Burst Module | Nhịp VFX | Chém 3 lần | 1 lần | Bỏ qua vì là cận chiến | Áp dụng `burst` cho mọi vũ khí | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 15 | Mọi súng bắn loạt | Burst Module, hoặc súng có sẵn burst | Nhịp trong loạt | Khung 0, 2, 5 | Khung 0, 3, 6 | Bộ đếm gốc giảm ngay trong khung bắn | Khoảng cách đầu là 2 | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 16 | Súng có tầm lẻ sau khi nhân | Advanced Rifling | Độ dài vệt đạn | `range` là số nguyên, bị cắt ở mỗi phép nhân | Giữ số lẻ, có lúc dài hơn 10 px (25/8.496 lần đo) | Khác kiểu số | Cắt số nguyên như gốc | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 17 | Mọi đạn tia, khi trúng tường tuyết | Mọi | Thứ tự vẽ | `effHit` rồi `snowSplash` | Ngược lại | Thứ tự trong `combat_bursts` | Đổi thứ tự | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 18 | Tháp shotgun, tháp rocket | Không có | Khói nòng, vị trí đạn | `smoke`, đạn xuất phát trước tâm tối đa 30 px | Không khói, đạn từ tâm | Không phát event Muzzle | Dùng chung hàm nòng súng | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 19 | Tháp rocket | Không có | Nổ khi trúng | `bulletspark` | `explosionSmall` và tiếng nổ | Mượn dữ liệu của Panzer | Dùng dòng `sentry` | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 20 | Tháp shotgun, tháp rocket | Không có | Đầu tháp khi bắn | Animation 7 khung, có lửa nòng | Ảnh tĩnh | Chỉ xuất khung đầu | Xuất đủ 7 khung | ĐÃ SỬA, KHỚP (chỉ khớp data) |
| 21 | Tất cả | Mọi | Tên `effShoot`, `effHit`, `effShell`, cls, params (width, color, alpha), số viên, shootDelay, xOff/yOff, splash, jam, độ giật | – | Giống hệt | – | – | KHỚP (chỉ khớp data) |
| 22 | 52 súng có lửa nòng hoặc vệt chém | Mọi | Lửa nòng trong timeline tay | – | 68 clip bắn, 0 khung lệch về symbol và ma trận | – | – | KHỚP (chỉ khớp data, hình đã xem vài khung) |
| 23 | Tất cả | Mọi | 59 clip: symbol, số khung, scale, 30 fps | – | Giống hệt | – | – | KHỚP (chỉ khớp data) |
| 24 | Tất cả | Mọi | Vị trí khói nòng, điểm chạm | – | Giống hệt | – | – | KHỚP (chỉ khớp data) |
| 25 | Tất cả | Mọi | Trúng tường, lính, giáp, lính đang hồi sinh, tháp súng | – | Giống clip và vị trí (đạn bay: xem giới hạn) | – | – | KHỚP (chỉ khớp data) |
| 26 | Rocket, lựu đạn, súng phun | Mọi | Vệt khói từng khung | – | Giống hệt, trừ ca #10 | – | – | KHỚP (chỉ khớp data) |
| 27 | Tất cả | bfire, bice, bacid, bzap | Hiệu ứng trạng thái trên nạn nhân | `Status.as` | Chưa đưa vào script | – | – | CHƯA XÁC MINH |
| 28 | Tất cả | Mọi | `mud_splash`, `leaf_splash` | Có gọi, nhưng thư viện clip không có | Bỏ qua | Không map nào có màu tường kích hoạt | Không cần | CHƯA XÁC MINH |
| 29 | Tất cả | Mọi | Màu, blur, độ mịn so với Flash đang chạy | Không chạy được Flash | – | – | Cần video hoặc ảnh chụp bản gốc | CHƯA XÁC MINH |

Hiệu ứng ánh sáng (light) riêng khi bắn: không thấy trong code bắn của bản gốc.

### Thay đổi ảnh hưởng gameplay

- Bắn sát nòng bằng rocket, lựu đạn MK32, Shuriken, Pulse Rifle, DSR1 và súng phun trúng hai lần, nên sát thương cũng gấp đôi (#12).
- Burst Module: vũ khí cận chiến chém 3 lần, nhịp loạt là khung 0, 2, 5 (#14, #15).
- Auto Trigger đổi Five Seven, MTAR, ARX 160, DB12 thành bắn tự động đều (#13).
- Tầm bắn bị cắt xuống bội số của 10 px sau mỗi phép nhân (#16).
- GL06 dính vào xác rồi mới nổ (#10). Đạn tháp súng xuất phát trước tâm tháp (#18).

## 3. Hình ảnh

Đã chạy bản release với hồ sơ thử, chụp 3 map và trang Heroes. Ảnh map temple có người bắn lóe sáng ở phía nòng (#1). Đã xem ảnh export 7 khung đầu tháp súng (#20), **chưa chụp tháp đang bắn trong game**. Góc xoay clip, vỏ đạn xoay và lửa cháy nốt (#2, #3, #11) mới kiểm bằng test và dữ liệu. Không có khung Flash cùng góc máy để so.

## 4. Vệt vàng trên tóc

Đây là lỗi khi xuất ảnh, không phải nét vẽ. Hai mảng màu cạnh nhau được khử răng cưa riêng, nên đường nối bị hở bán trong suốt và lộ màu da đầu bên dưới.

`sfh_tools rasterize --seamless` vẽ ở cỡ 8 lần, không khử răng cưa từng mảng, rồi thu nhỏ. Đã xuất lại 3.404 ảnh bộ phận nhân vật, 561 ảnh súng cầm tay, ảnh súng của 342 biến thể trong menu và ảnh xác theo lớp. Trên mẫu 284 ảnh bộ phận, số điểm hở giảm từ 135.030 còn 33.984; 229 ảnh về 0. Các ảnh còn nhiều điểm nhất mà mình mở xem là mảng vốn bán trong suốt. Kích thước ảnh bộ phận giữ nguyên; ảnh súng đổi tối đa 3 điểm ảnh ở viền cắt.

Atlas hiệu ứng, UI và bản đồ chưa xuất lại bằng cách này. Vẽ lại ảnh bộ phận: đặt `SFH_REDRAW_PARTS=1` rồi chạy `prepare_menu_actors.py`, `prepare_gameplay_actors.py`, `prepare_ragdolls.py`.

## 5. Số tổ hợp

- Bảng chỉ số và bắn vào khoảng trống: **12.312 / 12.312** (57 súng × 6 độ hiếm × 18 lựa chọn phụ kiện × 2 ô súng).
- Bắn vào mục tiêu (10 tình huống, gồm Akimbo): **6.156 / 6.156** tổ hợp ở ô súng chính. Ô súng phụ không chạy phần này.
- Sau khi sửa: **436.417 phép so, 0 lệch**. Trước khi sửa: 423.877 phép so, 40.215 lệch.
- #1, #2, #3, #18, #19, #20 không nằm trong 436.417 phép so này. Chúng được kiểm bằng test riêng, dữ liệu export hoặc ảnh.

Giới hạn:

- Kỳ vọng của bản gốc do script tính lại từ công thức ActionScript, không phải do Flash chạy ra. Trong lúc sửa, script cũng phải sửa theo vài chỗ nó mô phỏng chưa đủ: lựu đạn dính ngay khi tạo, đạn bị phản, số khung của lửa cháy nốt, lính mục tiêu chết sau lần trúng đầu.
- Đạn bay trúng mục tiêu chỉ so được khi phát đầu chạm đích. GL06 và Shuriken bản Custom bắn nhiều viên nên chỉ so bảng chỉ số và số lần tạo khói.
- GL06 trúng tường và tháp súng: CHƯA XÁC MINH.
- Lựu đạn dính vào lính phản đạn: bản gốc để nó nằm lại mãi, bản Rust xóa nó đi.
- Hạt môi trường (tuyết, khí, lửa nền) trong bản gốc cũng xoay ngẫu nhiên; chưa làm vì ngoài phạm vi.
- Nâng cấp ở Workshop không nằm trong phép thử.
- `tools/source_integrity.py` báo 4 file `com/google/analytics` trong `SFH3_datas/` khác mã băm đã ghi. File mới nhất trong thư mục có giờ 13:46 ngày 22/12, trước đợt sửa này. Chưa rõ vì sao; game không dùng 4 file đó.

Bằng chứng nằm trong `artifacts/vfx-audit/` (git bỏ qua): `vfx-diff.csv` là bảng đầy đủ theo từng súng sau khi sửa, kèm script và ảnh (`after_*.png`).
