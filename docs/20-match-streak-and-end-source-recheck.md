# Ulti, hiệu ứng súng và kết trận — 2026-11-03

Đợt kiểm tra này nối tiếp sửa ItemBox/menu trong báo cáo 19. Giữ nguyên
`SFH3_datas/`; các hình HUD mới do `tools/prepare_match_feedback.py` xuất
từ SWF, được gọi bởi `./run.ps1 -PrepareAssets` qua `prepare_assets.py`.

## Bằng chứng nguồn và thay đổi

- `scripts/Unit.as::useKillstreak`, `startKillstreak`, `endKillstreak`,
  `setKillstreakNum`; `scripts/Score.as::addStreak/streakReady`: icon ulti
  giữ màu trắng; chỉ `hud_bg` có bóng và glow cyan khi sẵn sàng. Bản cũ tô
  vàng icon và áp bóng/glow lên cả HUD. Icon mới giữ matrix của mc_streak
  symbol2034, kể cả filter trước khi scale. Chữ vàng/cam dùng đúng font,
  cỡ, canh phải và glow của txt_streakready3586, raster theo source:
  `<tên> ready!`, `In Progress!`, không ép viết hoa.
- Thanh nạp giữ đầy khi chiêu đang chạy. Source không trừ điểm streak
  lúc kích hoạt; vẫn cộng bộ đếm trong lúc dùng chiêu và xóa khi kết thúc.
  Chiêu tức thời, hết đạn vũ khí tạm và trụ bị hủy cũng xóa bộ đếm.
  Nhân vật người chơi chết cũng hủy ngay trạng thái đang dùng chiêu, kể cả
  Muscle Memory; không giữ nhầm chữ In Progress tới lúc hồi sinh.
- `scripts/Status.as:717–776`: tia lửa/băng đánh lúc còn 2 tick và tiếp tục
  vẽ nét flash tới tick0. Bổ sung `explosionTiny`/`bulletsparkIce` đúng vị
  trí y−50. `Killstreak_Turret.as::end` bổ sung `explosionSmall` tại y−20.
- `scripts/Game.as::endGame/destroy`, `scripts/Hud.as::InitEnd/EndGame`,
  symbol3715 frame101–251: thay hai hình chữ nhật fade ước lượng bằng toàn
  bộ 151 frame của display list. Các lớp3709/3710/3712 ở dưới bảng điểm,
  3713/3714 ở trên; giữ vị trí barCont(242.3,175.35) và txt_win.
  Đợi hết 150 tick rồi tự chuyển màn; bỏ nút Continue tự thêm ở end HUD,
  chặn Enter/Escape/H và click cũ bỏ qua đoạn này. Xóa chữ respawn khi kết trận.
- `Unit.as::die` tạo corpse trước guard `!gameEnded`. Combat tiếp tục trong
  đoạn kết nhưng hạ gục không cộng kills/deaths/score/headshots/XP hoặc killfeed mới.
  Bản port trước chặn toàn bộ sát thương ngay khi kết trận. Core nay cho phép
  sát thương trong `step_after_end`, giữ nguyên kết quả, tách corpse khỏi thưởng.
  `NodePickup.EnterFrame`, `Unit` thu pickup/capture và MatchSettings.EnterFrame
  vẫn chạy; đã bỏ guard dừng chúng. Bảng điểm và trạng thái skull được chụp
  riêng lúc InitEnd, như ScoreBar chỉ có constructor, không cập nhật theo arena.
- `scripts/PostGame.as`: giữ nút CONTINUE nguồn sau state `done`; đếm EXP
  tuần tự rồi tiền. Ngày đổi khi bắt đầu cộng tiền. Bỏ dấu `+` tự thêm trước
  số tiền còn lại; bước có phần thưởng0 vẫn chờ ít nhất một frame như source.

## Các ulti đã đối chiếu trong Unit.useKillstreak

| ID | Tick cơ bản và hành vi |
|---|---|
| rockettur, dualtur | Owner300; trụ360; deploy33. Length và Heavy Turret sửa thời gian như source. |
| firebeam, icebeam | Owner105; khóa beam toàn trận120; đếm mục tiêu90; đánh khi còn2. |
| akimbo | 210; bắn hai lượt theo Guns. |
| betsy, shuriken | Vũ khí tạm, giữ tới hết đạn; khôi phục súng/ammo trước đó. |
| critboost, rofboost, heal | 240; buff cho đồng đội còn sống; heal theo nhịp3 tick. |
| aimbot, wallhack | 240 theo code, dù mô tả ghi6 giây. |
| mirror, element | 210; hồi giáp, phản đạn/lớp nguyên tố theo Status. |
| armor | Hồi giáp đồng đội, kết thúc ngay. |
| smoke | Flash ở nơi đi và nơi tới, chọn spawn nguồn có jitter; stealth60, kết thúc ngay. |

Rà thêm `Status.as`, `Guns.as`, `Bullet*.as`: burn/acid, ice tích lũy tới
freeze, zap tăng sát thương, immunity/coating, splash, phản đạn, súng perfect,
đạn bám/homing/bounce và trail/effect riêng. Các test hiện có tiếp tục kiểm
các nhánh đó. Audit Python mới so cả57 bản ghi Stats_Guns với catalog Rust:
damage/capacity/range/aim/fireType/rps/muzzle, projectile, params, extra và
perfect dạng số. Metadata hiệu ứng riêng từng súng tiếp tục được kiểm với
defaults/family switch/extra của Stats_Guns, không thay bằng một hiệu ứng chung.

## Kiểm tra và giới hạn

- Rust: 244 test app +149 test core; Python:121 test; asset validation39829
  kiểm tra. Có regression cho giữ/xóa charge, timer ulti, beam impact, corpse
  sau kết trận, frame/lớp end HUD, chặn skip, và ngày/zero reward PostGame.
- `SFH3_datas`:18595 file,619428761 byte, SHA256 nguyên vẹn.
- Ảnh capture và hash EXE/assets của bản đóng gói nằm trong `validation/`,
  báo cáo `match-delivery.json` ghi rõ các trường hợp chạy thực tế.
- CLI review chỉ chụp fixture, yêu cầu `--capture` và `--profile` riêng:
  `--preview-match critboost:ready`, `firebeam:active`, `end:43:win` hoặc
  `end:135:loss`. Fixture đứng thời gian để kiểm hình, không phải trận thật.
- Chưa có phép so pixel/frame trực tiếp với executable Flash. Font raster,
  Gaussian filter, alpha trong pipeline tuyến tính, vật lý ragdoll và các giới
  hạn trước đây vẫn cần phân biệt với tương đương runtime Flash hoàn toàn.
- Phần thưởng port vẫn commit một lần tại lúc xác định kết quả để bảo đảm
  receipt/save an toàn. EXP từ capture phát sinh sau kết quả không cộng vào
  phần thưởng đã commit; Flash có thể còn thay earnedExp ở đoạn kết này.
