# Project spec — SFH3 viết lại bằng Rust

Ngày khảo sát: **2026-10-29**. Trạng thái: đặc tả ban đầu từ dữ liệu local; chưa chạy bản game gốc để đối chiếu hành vi. Người dùng đã xác nhận hướng **giữ gameplay và hình ảnh sát bản gốc**.

## 1. Mục tiêu và nền tảng bằng chứng

Viết một game Rust chạy native, tái hiện Strike Force Heroes 3 từ AS3 và asset có sẵn. Giữ các quy tắc, thông số, nhịp animation, bố cục UI, hình ảnh và âm thanh của dữ liệu gốc trong phạm vi đã port. Một demo bắn súng với asset SFH3 chưa được coi là bản clone hoàn chỉnh.

Các nguồn chính:

| Nguồn | Điều đã biết |
|---|---|
| `SFH3_datas/scripts/Main.as`, `Init`, `EnterFrame` | Tên game qua analytics path; version `v20.8s`; stage 800×600; metadata 30 FPS; điều phối update theo frame |
| `Stats_Maps.as`, `Stats_Misc.as` | 13 map ID trong `mapOrder`; 7 mode trong danh sách public; `maxMission=60`, `maxLvl=30` là hằng số, chưa phải bằng chứng mọi nhánh đều chơi được |
| `Game.as`, `Unit.as`, `AI.as`, `Movement.as`, `Guns.as`, `Status.as` | Vòng đấu, nhân vật, bot, controller, súng và trạng thái |
| `BH.as`, `UnitMC.as`, `Arena.as`, `scripts/_assets/assets.swf` | Quy trình rasterize, animation event, bản đồ và display list Flash |
| `SD.as`, `UnitInfo.as`, `GunInfo.as`, `PostGame.as` | Cấu trúc save và chuyển trạng thái sau trận |

Quy ước đọc toàn bộ docs:

- **Đã xác minh**: có trong file hoặc binary đã kiểm tra; không tự suy ra đã chạy đúng trong runtime.
- **Suy luận**: diễn giải từ nhiều nguồn, cần chạy/trace để xác nhận.
- **Đề xuất**: thiết kế mới của bản Rust, không gán thành hành vi game gốc.
- **Chưa biết**: còn thiếu evidence hoặc chưa kiểm tra; phải có task kiểm chứng.

## 2. Quyết định và giả định

| Nội dung | Trạng thái | Hệ quả |
|---|---|---|
| Viết lại bằng Rust | Người dùng yêu cầu | Không chỉ đóng gói một Flash player thành sản phẩm cuối |
| Gameplay và hình ảnh sát bản gốc | Người dùng xác nhận | Không tự đổi balance, controller, layout UI, art style |
| Docs/specs/roadmap trước | Người dùng yêu cầu | Đợt này không triển khai game/runtime Rust |
| Windows desktop, offline, bàn phím + chuột | Giả định lập kế hoạch | Xác nhận lại khi chốt M0; tránh phát sinh backend/multiplayer |
| Stage logic 800×600; mô phỏng 30 Hz | Đề xuất bảo toàn từ source | Render có thể chạy nhanh hơn; timer và callback gameplay vẫn theo tick gốc |
| Bevy làm shell; core gameplay tách engine | Đề xuất có điều kiện | Xem ADR; chỉ chấp nhận sau spike render/input/asset |
| Dùng asset gốc local làm nguồn | Theo yêu cầu | Mỗi output có provenance; chưa suy ra phạm vi phát hành công khai |

## 3. Phạm vi sản phẩm theo tầng

### Vertical slice đầu tiên

Đề xuất: map `factory`, Team Deathmatch (`tdm`), Engineer (`eng`) cho player và bot, một súng thuộc primary hợp lệ, súng secondary hợp lệ nếu cần luồng đổi súng. ID weapon chốt qua kiểm tra dữ liệu ở M1, không chọn chỉ theo tên file ảnh. Loadout fixture cố định để giảm nhiễu; không đổi luật của các nội dung được chọn.

Luồng cần chơi được: mở game → màn vào trận tối thiểu → di chuyển/nhảy/ngồi/ngắm/bắn/reload → gặp bot → chết/respawn → đạt score mục tiêu → kết quả → chơi lại/thoát. Màn tạm chỉ là công cụ phát triển; chưa đạt fidelity UI của bản hoàn chỉnh.

Slice phải dùng map art, character parts, weapon, animation và âm thanh đã map từ dữ liệu thật. Placeholder chỉ được dùng trong spike kỹ thuật và phải được ghi trong báo cáo, không được tính đạt visual gate.

### Bản clone đầy đủ theo dữ liệu đã xác minh

- Các map và mode có trong danh sách được sử dụng thực tế, bao gồm điều kiện thắng, spawn, waypoint, pickup và map-specific behavior.
- Class, weapon families, stats scaling, trait/perk/killstreak, status effect và AI liên quan.
- Squad, tuyển/hired hero, inventory, shop, workshop/blueprint, campaign/challenge/daily và postgame theo evidence của source.
- Các màn UI, HUD, text, font, animation và audio cần cho các luồng trên; cutscene và scripted encounter theo thứ tự roadmap.
- Save/load bằng format Rust có version; giữ ý nghĩa dữ liệu. Import save Flash cũ là hạng mục riêng cần fixture thực.

“Đầy đủ” được đo bằng coverage matrix của dữ liệu thật, không chỉ bằng một con số nhiệm vụ hoặc số asset.

### Chưa đưa vào baseline

Online multiplayer, server, tài khoản/cloud, mobile, console, mod editor, thiết kế lại UI, cân bằng mới, nội dung mới. Các tích hợp Flash bên ngoài như analytics/sponsor API cần catalog riêng và không là điều kiện để chơi offline. Mode có metadata nhưng chưa chứng minh reachable không tự động trở thành tính năng bắt buộc; phân loại tại M5.

## 4. Yêu cầu có thể nghiệm thu

| ID | Yêu cầu | Gate/kiểm chứng |
|---|---|---|
| FR-01 | Mọi input gameplay được xử lý đúng nhịp, kể cả mouse, chuột phải theo setting, focus loss và pause | V-02, M2 |
| FR-02 | Controller giữ acceleration, braking, jump, crouch, climb và surface modifier trong source | V-03/04, M2 |
| FR-03 | Combat giữ cadence, ammo/reload, hit classification, damage, status, death và respawn | V-05/06/07, M3 |
| FR-04 | Bot dùng cấu trúc waypoint/action, line of sight và quyết định có evidence; không thay bằng bot đi ngẫu nhiên | V-08, M3/M5 |
| FR-05 | Match settings, score, objective, kết quả và cleanup đúng mode | V-09, M3/M5 |
| FR-06 | Hình ảnh giữ composition, transform, pivot, layer, frame label và callback có ảnh hưởng gameplay | V-01/10/11, M1/M4 |
| FR-07 | Progression cập nhật hero, item, tiền, mission và reward nhất quán; không phát reward lặp khi mở lại kết quả | V-12/13, M6 |
| FR-08 | Save có schema version, ghi an toàn, phục hồi lỗi có kiểm soát; không phá save đang dùng | V-13, M6 |
| FR-09 | Asset hoặc content reference không resolve phải báo lỗi rõ ID và nguồn, không âm thầm đổi thành asset khác | V-01, M1 trở đi |
| FR-10 | Full clone có coverage từng map/mode/content và các nhánh script thực sự dùng | M5–M7, coverage matrix |

## 5. Yêu cầu kỹ thuật và fidelity

- Mô phỏng fixed 30 Hz. Vị trí/tốc độ trong source là theo frame; không nhân thêm delta time render vào cùng công thức. Giữ thứ tự update và semantics AS3 quan trọng theo technical spec.
- Mask là dữ liệu gameplay ARGB, không dùng ảnh nén mất dữ liệu hoặc lọc texture để query. Alpha/RGB, rounding và sample offsets phải theo source. Không thay mask bằng collision polygon như một tối ưu mặc định.
- Animation callback như mở khóa reload/spawn cần timeline event tick, không phụ thuộc FPS trình bày. Camera easing/shake cũng có nhịp cập nhật riêng từ source.
- Resize cửa sổ phải giữ tỉ lệ 4:3, ánh xạ chuột qua viewport logic. Không mở rộng tầm nhìn trận khi đổi màn hình nếu chưa có quyết định sản phẩm.
- Core phải có khả năng chạy scenario không cần window để thu trace; không hứa deterministic tuyệt đối giữa kiến trúc CPU. Seed Rust phục vụ lặp lại trong cùng build, chưa là seed tương đương Flash.
- Ngưỡng hiệu năng đề xuất để đo ở M3/M7: tại 800×600 trên máy tham chiếu được ghi cấu hình, render 60 FPS có p95 frame time ≤16,7 ms và simulation p95 ≤33,3 ms/tick trong scenario đông nhất đã chốt. Chưa có benchmark; không thể coi đây là hiệu năng đã đạt.
- Không hứa pixel-perfect toàn bộ trước khi kiểm chứng blend/filter/font/rasterizer. Mọi sai lệch được ghi bằng ảnh và mức độ ảnh hưởng; sai lệch không tự động được chấp thuận do engine khác.

## 6. Các đầu vào còn cần và cách xử lý

| Chưa biết | Tiến hành được ngay | Điều kiện cần trước khi chốt |
|---|---|---|
| Bản executable gốc/recording tham chiếu có sẵn không | Phân tích AS3 + asset library; tạo fixture và source trace theo hàm | Trace từ runtime gốc hoặc bản instrument có căn cứ trước khi tuyên bố parity quan sát được |
| Có thể render toàn bộ SWF filter/text đúng không | Spike ít symbol khó, có ảnh so sánh | M1 đạt đủ transform/mask/event; nếu không, lập fallback theo từng symbol |
| OS khác Windows và cấu hình tối thiểu | Kiến trúc không khóa core vào window | Chốt trong M0 trước đóng gói |
| Có save Flash thật để import không | Spec save Rust độc lập | Sample save + xác nhận mapping tại M6; chưa hứa tương thích binary |
| Nhân lực và deadline | Roadmap theo gate và phụ thuộc | Chỉ ước lượng ngày sau M1, khi biết chi phí pipeline |

Thiếu executable gốc không chặn soạn spec hoặc spike asset; nó giới hạn khả năng chứng minh game feel và parity runtime.

## 7. Định nghĩa hoàn thành

**Đợt tài liệu này:** có inventory kiểm tra lại được, gameplay spec có nguồn, kiến trúc/ADR nêu trade-off, asset contract, roadmap có gate và bộ kịch bản validation. Đánh dấu rõ quyết định/giả định và chưa đạt kiểm chứng gameplay.

**Vertical slice:** M1–M4 đạt với evidence tương ứng, không có blocker asset/mask/timer; hoàn thành một trận từ đầu tới kết quả và chơi lại; không chỉ demo render hoặc bot đứng yên. Nếu mới có source-only verification và thiếu reference runtime, chỉ được ghi functional/source-verified slice; phần observed fidelity của M4 vẫn chưa đạt.

**Bản clone đầy đủ:** M5–M7 đạt, coverage dữ liệu và luồng đã đối chiếu, sai lệch còn lại được ghi rõ và xét duyệt; đóng gói chạy trên máy sạch và giữ save qua các lần mở. Không dùng chữ “giống hoàn toàn” khi thiếu reference chứng minh.
