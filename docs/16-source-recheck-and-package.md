# Rà lại nguồn, UI và bản Windows — 2026-11-02

Lượt này tạo ba subagent phụ trách core, UI và asset. Các agent bị giới hạn sử
dụng trước khi bàn giao hoàn chỉnh; nhánh tích hợp tiếp quản các thay đổi,
sửa các lỗi còn dang dở và kiểm tra lại. Không sửa `SFH3_datas` và không dùng
profile chơi thật.

## Phạm vi đối chiếu

`artifacts/recheck-source-coverage.json` kiểm kê/hash toàn bộ **18.595 file**,
đọc cấu trúc **524 ActionScript**, **4.065 symbol SWF**, **49 morphshape**;
không có symbol placement chưa resolve và hash khớp baseline bảo toàn nguồn.
Đây là phép kiểm kê cấu trúc, không phải chạy thử từng nhánh của 524 script.
Các finding lịch sử nhúng trong công cụ inventory không thay thế kết luận
runtime của báo cáo này.

## Các sai lệch đã sửa

| Phần | Nguồn đối chiếu | Thay đổi |
|---|---|---|
| Gun Play | `scripts/Guns.as::reloadOther` | Nạp khẩu còn lại theo clipSize đã tính rarity/upgrade/mod; giữ nguyên súng đang cầm và quy tắc trừ spare nguồn. |
| Ammo mods | `scripts/Guns.as::setGunMods/setAmmoAmount` | Tính spare từ clipSize uint cuối cùng, xử lý Bandolier/noClip và giới hạn tổng 999. |
| Đóng băng | `scripts/AI.as::EnterFrame`, `scripts/Status.as::EnterFrame` | Giữ aim, pose, vận tốc, input skill và gun/reload/streak timer; Status vẫn chạy, gồm hồi máu và thaw. Water/killbox tổng hợp của test giữ là environmental rules riêng. |
| Regen và Inspire | `scripts/Status.as::EnterFrame` | Regen boost còn hiệu lực trong tick cuối; không đồng thời chạy natural regen. Inspire phát mỗi 15 tick và tồn tại thêm sau khi rời phạm vi. |
| Kho khi đổi súng | `scripts/Menu.as` nhánh `heroesInv` | Không đưa súng cũ vào loại kho đã đầy khi đổi sang loại khác; đổi cùng loại vẫn được. Giao dịch lỗi không đổi RAM/file save. |
| Title | `scripts/Logo_Splash.as`, symbol232 và các hero con | Bỏ nền phủ, nút PLAY vàng, pulse và glow tự thiết kế; dùng plate và các trạng thái SimpleButton nguồn, giữ các hero animation. |
| Hộp Hire | `scripts/GetItem.as::InitHire`, symbol2408 frame148/149 | Bỏ kéo giãn dải giữa ra toàn màn hình; giữ stage, letterbox, chữ, nút và frame thiếu tiền nguồn. |
| Hộp Dismiss | `scripts/GetItem.as::InitFire`, symbol2408 frame171 | Thay hộp đỏ tự thiết kế bằng art, chữ và hai nút xác nhận/cancel nguồn; giữ bảo vệ focus và transaction lưu. |
| Missions/Custom | `scripts/Menu.as::Init`, symbol2675 | Bỏ panel, khung, nút và mũi tên tự vẽ; dùng source plate, hitbox và DefineEditText. Giữ route, reward art, map preview, custom selectors và paste squad-code. Tên/mô tả mode theo Stats_Misc. |
| Pause/scoreboard | `scripts/Hud.as::InitPause`, `scripts/MatchSettings.as::showScores`, `scripts/ScoreBar.as` | Khôi phục plate Pause, cả EditText3683 không có instance name, source ScoreBar theo team/player/ai và cột chữ gốc; giữ nút xác nhận Quit/Cancel và settings đúng nguồn. |
| Battle Results | `scripts/PostGame.as`, symbol2106/2083 | Dùng hangar, row frame, nút Back và typography nguồn; không phủ UI vàng/khung tự thiết kế. Tiền/XP animation chỉ trình bày transaction đã lưu. |
| Filter asset | SWF PlaceObject filter metadata; `tools/source_filters.py` | Thêm outer blur/glow/drop-shadow theo màu, strength, góc, khoảng cách và số pass nguồn; chuyển qua resvg khi có Gaussian blur để không bị CairoSVG bỏ qua. Inner filters/bevel chưa hỗ trợ được ghi rõ. |
| Map particles | `scripts/Stats_MapParticles.as` | Các emitter chung một `if(Math.random...)` dùng cùng gate; các if khác nhau giữ độc lập. Vòng `while(i < UT.irand(...))` bốc lại giới hạn mỗi lần kiểm tra. |
| Vỏ đạn | `scripts/Particle.as:99-100` | Jitter hai trục là hai lần random riêng như nguồn; giữ phép đổi hệ góc Flash sang aim Rust. RNG trang trí không đổi RNG mô phỏng. |

Asset được tạo bằng `./run.ps1 -PrepareAssets`, sau đó cập nhật các piece UI
bằng converter, không vá tay JSON/PNG. Bản đóng gói phải lấy binary release
mới cùng asset đã kiểm tra; package cũ không chứng minh trạng thái source này.

## Kiểm chứng của lượt này

Các log dùng tiền tố `artifacts/recheck-`. Kết quả cuối, đường dẫn package và
SHA256 được lưu trong `artifacts/recheck-delivery.json`; chỉ đọc các mục
`passed` đã có bằng chứng, không suy ra kết quả từ tên file.

- `cargo test --workspace --locked`: app, core và tools.
- `python -m unittest discover -s tools/tests -v`: gồm pixel checks cho
  blur/glow/shadow và kiểm tra phạm vi random gate trực tiếp trên source.
- Asset validation và source-integrity sau khi tái sinh.
- Audit mô phỏng map/mode bằng executable tools mới.
- Chạy chính EXE đóng gói với profile test, ảnh title/menu/pause/results/game.

Kết quả cuối của bộ kiểm tra: **374 test Rust** (230 app, 144 core),
**104 test Python** và **31.156 kiểm tra asset** đều đạt. Source-integrity
giữ nguyên 18.595 file, 619.428.761 byte. Các số này xác nhận regression và
tính nhất quán của asset; không thay thế phép so trực tiếp với Flash.

Audit roster nguồn 2v2, 9.000 tick/tổ hợp: **86/91 pass, 5 CTF review** vì
chưa capture. Chạy tiếp 30.000 tick trên 13 map CTF còn **Canyon và Caves**
chưa capture dù có carry, combat và chuyển động. Không đổi AI chỉ để làm xanh
chỉ số này; local approach/khôi phục route còn khác AI Flash và cần đối chiếu
runtime nguồn. Log dài không phải bằng chứng tất cả trận đã hoàn tất mục tiêu.
Quét Arena của đủ 13 map không có placement trực tiếp tên `light`, đúng danh
sách mà `Arena.as:681-683` thu thập cho `toggleLights`; không tạo đèn giả cho
setting này.

## Giới hạn còn lại

Chưa có phép so frame/pixel/audio với executable Flash, nên **chưa thể kết
luận toàn bộ tính năng đã khớp hoặc parity 100%**. Outer filter dùng Gaussian
theo variance của các box pass, chưa khẳng định kernel/rounding của Flash.
Inner glow/shadow, bevel, blend/lighting đầy đủ, publisher movies, cảnh động
map tổng quát và Box2D/contact/joint chính xác còn giới hạn. Voice API có
trong source nhưng payload thoại nhiệm vụ chưa được xác minh. Các lựa chọn
hiển thị có chủ đích trước đây (ví dụ ẩn glow khi còn giáp) và cân bằng class
bot tự sinh vẫn giữ; chúng không phải hành vi Flash đã được chứng nhận.

Kiểm kê toàn bộ nguồn và test hiện tại không đóng các khoảng trống đó.
Đọc các báo cáo 07, 10 và 12–15 cùng báo cáo này; phần lịch sử trong báo cáo
07 không nên được coi là kết quả test mới.
