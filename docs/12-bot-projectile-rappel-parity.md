# Đối chiếu bot, đường đạn và dây đu với source gốc

> Cập nhật 2026-12-22: đường đi của bot đã viết lại theo `AI.as:101-325`, bỏ phần
> tiếp cận và phục hồi riêng của port. Số liệu CTF ở dưới là của bản cũ; số liệu
> mới ở [TEST_REPORT.md](../TEST_REPORT.md).

Ngày: 2026-10-31. Nguồn đối chiếu là ActionScript và display list SWF trong
`SFH3_datas`, giữ nguyên toàn bộ file nguồn.

## Bot

`crates/sfh_core/src/ai.rs` tách bộ điều khiển bot khỏi vòng lặp mô phỏng.
Đối chiếu trực tiếp `AI.as:setDiffStats`, `EnterFrame`, `getClosestWp`,
`getNextWaypoint` và `pathFind`:

- Tìm mục tiêu theo lịch 13 tick với pha riêng; lọc tầm nhìn, tiếng động,
  tag, tàng hình, spawn protection và đường nhìn trước khi chọn địch gần nhất.
- Làm mượt điểm ngắm, xác suất bóp cò theo RPS/aggro, chọn vũ khí cận chiến,
  lịch chờ/ngồi và vùng phòng thủ cờ/holdpoint theo các nhánh nguồn.
- Tiếp tục đi qua các waypoint liên kết khi không có địch; xử lý action box
  `j`, `c`, `fc`, `fp`, `fd`, `fx`; xếp đường theo độ dài hình học.
- Bot gọi nhảy lại từ vùng action khi đang chạm đất như `mov.doJump`, kể cả
  khi lần nhảy trước bị trần chặn; không dùng khóa nhấn phím của người chơi.
- Giữ liên kết `NodeSpawn.id → waypoint` từ map gốc khi xuất hiện/hồi sinh.
- Khi không có địch để chọn, nhận turret có thể bắn được theo thứ tự fallback
  của source; giữ nhận diện mục tiêu khi danh sách turret thay đổi.

Chế độ `--demo`/`--smoke-test` của app dùng cùng bộ điều khiển bot như mô phỏng
headless, thay cho bộ input trình diễn riêng trước đây.

## Đạn

Đối chiếu `Guns.as:makeBullet`, constructor `Bullet.as`, `hitTestAll`,
`Bullet_Line_Basic.as` và các lớp ray:

- Đọc `xOff`/`yOff` theo từng súng từ `Stats_Guns.as`.
- Giữ sự khác nhau giữa điểm tính góc ngắm và điểm tạo viên đạn trong source;
  registration lấy từ `arm1hold` của frame nhân vật hiện tại.
- Dò đoạn từ gốc đến đầu nòng theo bước 5 pixel và ray theo bước 10 pixel;
  giữ độ lệch range ngẫu nhiên và khoảng lùi tại điểm trúng của source.
- Vệt đạn thường dùng các cặp nét đứt và từng lớp màu/độ dày/alpha của súng,
  tồn tại một tick 30 Hz. Không vẽ vệt vàng chung chồng lên laser, điện,
  sniper, đạn bay hoặc melee.
- Giữ hai biên recoil bất đối xứng trong `Guns.makeBullet`.
- Đạn bay kiểm tra điểm cuối từng bước theo source; homing, bounce, bước bay
  cuối animation và khoảng bay được đối chiếu lại với các lớp `Bullet_Proj_*`.
  Ray điện/zapper giữ công thức jitter/lift/độ dày và cập nhật sau bước bắn.

## Dây đu

Renderer trước đây bỏ qua node tên `rope` và luôn dùng tay cầm súng.
Converter nay xuất symbol 1967 nguyên gốc và display list tay bám dây 1924.
Runtime ghép dây theo matrix, depth và thời điểm xuất hiện/gỡ node trong
timeline `UnitMC`:

- Giữ tư thế `arm1hold`/`headhold` của `prepareSpawn`.
- Frame 52 cho phép xoay; frame 58 chuyển sang tay/súng đang trang bị;
  frame 64 kết thúc spawn protection theo callback nguồn.
- Dây tự biến mất khi timeline gỡ node; không thay bằng đường thẳng tự vẽ
  hoặc timer riêng.

## Kiểm chứng và giới hạn

Các regression đối chiếu hành vi bot, công thức/va chạm đường đạn và toàn bộ
34 frame spawn. Python kiểm tra display list/matrix/depth và registration
asset với SWF; Rust kiểm tra renderer và mô phỏng. Asset validation kiểm tra
đường dẫn/metadata; source integrity xác nhận 18.595 file nguồn nguyên vẹn.

Log và ảnh của lượt sửa dùng tiền tố `artifacts/bot-projectile-rope-`.
Build cuối đạt **150 app + 115 core = 265 Rust tests**, **85 Python tests**,
**26.997 kiểm tra asset**. Native smoke xác nhận dây ở tick 12; CQC có
57 phát bắn được quan sát, vệt đạn đã xuất hiện và hai lượt chết ở tick 465.

Quét 13 map × 7 mode × 9.000 tick: **85/91 kịch bản đạt**, không có actor
đứng yên trên 900 tick. Sáu dòng cần xem tiếp là CTF chưa ghi điểm trên
street/canyon/caves/forest/construction và DOM cavesb chưa ghi điểm trong
cửa sổ đó. Chạy CTF đến 60.000 tick ghi nhận cướp cờ trên 10/13 map;
canyon/caves/construction vẫn chưa có capture. DOM cavesb đạt ở tick 11.700.
Báo cáo đầy đủ và giới hạn AI ở `artifacts/bot-projectile-rope-ai-audit.md`;
không coi kết thúc do timeout là thành công nhiệm vụ.

Các kiểm tra này chưa phải replay đối chiếu với executable Flash gốc.
Điều hướng mục tiêu CTF/DOM còn có xử lý tiếp cận/phục hồi riêng của port;
điểm bắn đã giữ vị trí trước movement nhưng damage còn được giải quyết sau
movement. Trail bitmap nhiều lần paint trong một tick, luồng RNG Flash,
thứ tự callback/tick đầy đủ, Box2D/corpse collision và pixel rendering toàn
bộ game chưa được chứng nhận tương đương 100%.
