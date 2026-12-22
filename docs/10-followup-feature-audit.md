# Đối chiếu tính năng còn thiếu — 2026-10-31

Phạm vi: đọc sâu các nhánh SlotMachine, squad-code, Cutscene và Options trong ActionScript; tìm consumer tương ứng trong `crates/sfh_app/src` và converter. Đây là audit code, không phải kiểm chứng toàn bộ 524 script hay so sánh frame với Flash. Quét cấu trúc/hash toàn bộ nguồn nằm ở `artifacts/source-coverage-followup.json`. Không sửa `SFH3_datas` trong lượt này.

## Kết quả và thứ tự ưu tiên

| Ưu tiên | Flow người chơi | Bằng chứng nguồn và nơi Rust liên quan | Trạng thái thực tế | Điều kiện hoàn tất |
|---|---|---|---|---|
| P1 | Store → quay thưởng | `SlotMachine.as` constructor, `Init`, `EnterFrame`; `Menu.as:1293,1722,2409`; `inventory_ui.rs`, `profile.rs`, `tools/prepare_ui.py:208` | Chưa có gameplay/transaction quay thưởng. Converter chủ động bỏ `slotmachine`; đèn jackpot được render riêng không chứng minh máy quay hoạt động. | Nút chỉ bật khi đủ tiền; trừ đúng giá một lần; reel dừng ở tick30/35/40; xử lý thua tick70, thắng tick100/150; trả đúng vật phẩm/tiền/readiness; save/reload giữa lượt không mất/trùng thưởng; giữ RNG visual tách kết quả. |
| P1 | Deploy → copy đội; Custom → nhập đội đối thủ | `SD.as:603 createSquadCode`, `698 readSquadCode`, `cc/cc2`; `Menu.as:1031,2060,2213`; `custom_runtime.rs::CustomMatchSettings`, `mission_runtime.rs::roster_with_seed` | Custom hiện có difficulty/enemies/score/modifier, chưa có codec, input/paste/copy hay roster đối thủ từ code. Các preset/random roster đã có không thay thế flow này. | Code gốc hợp lệ 1–5 hero round-trip đủ 23 trường/hero và checksum; xử lý default weapons, perk none, cosmetic; lỗi không đổi roster hoặc deploy; đội import thật sự được dùng trong trận; không nhập vào roster sở hữu. |
| P1 | Options/Pause → đổi chất lượng, particles, lights, bloody screen | `Game.as:142`, `Bullet.as:257–274`, các `Bullet_Proj_*`, `Guns.as:575–582`, `Arena.as:804`, `Hud.as:208,429–452`, `Status.as:162`; `profile.rs::Settings`, `original_ui.rs` preference handler, `effects.rs`, `ambient.rs`, `gameplay_ui.rs` | Có giá trị UI/save nhưng chưa thấy runtime đọc `graph_quality`, `graph_particles`, `graph_lights`, `screen_blood`. Người chơi đổi lựa chọn mà chưa nhận hành vi tương ứng. | Từng setting thay đổi output trong cùng trận, kể cả sau pause/reload; particles không xóa projectile/telegraph cần để chơi; graph quality phải có ý nghĩa render được mô tả vì Bevy không có Flash stage quality; capture On/Off và kiểm tra không đổi simulation/RNG. |
| P2 | Mở game và thắng mission cuối → cutscene/credits | `Main.as:159 logoSky9Done`, `introDone`; `Game.as:629 destroy`; `Cutscene.as::EnterFrame/setFrame/MouseDown`; `main.rs` Screen và `results_ui.rs` | Chưa có Cutscene state/timeline. Title plate, 60 mission preset, Victory/PostGame không thay thế chuỗi này. | Intro frame1–10; ending frame11–19 chỉ khi thắng campaign cuối; 30Hz, camera ease .01, frame duration/fade theo markers; Skip xuất hiện sau45tick; về Splash hoặc PostGame đúng nhánh; không trả reward lần hai. |
| P2 | Voices và glow trạng thái | `SH.as:88 playVoice`, `Hud.as:567,615`; `Status.as:661,781,808,835,879,898,915`; `music.rs`, `effects.rs` | `voices` và `graph_glow` có save nhưng chưa thấy consumer playback/glow tương ứng. UI Lights hiện còn gán cả `graph_glow`, trong khi source nút này chỉ đổi `graphLights`. | Tách đúng ý nghĩa lights/glow; kiểm chứng filter nguồn trước khi dùng effect thay thế. Với voice, xác minh payload/callsite thật trước khi triển khai: API tồn tại không chứng minh export chứa thoại dùng được; không tự tạo voice để đánh dấu hoàn tất. |

## Chi tiết cần giữ khi port

- SlotMachine giá = `UT.getCurvedRange(highestLevel, maxLvl, 70, 1000) * .8` gán vào `int`. Pool kết quả: 35 thua,20 item,4 money,13 poop,3 feast; pool item:3 sfh,5 sky,8 star,13 gun,5 attach,5 armor. Thua cố ý không có ba reel giống nhau. Money trả `cost*2`; feast tăng status mọi hero50, chặn400. Item level clamp highestLevel+random[-3,0] vào1…maxLvl. Source nhánh `armor` chọn `Stats_Perks.perkAr`, cần xác minh bảng này thay vì tự thay bằng armorAr theo tên.
- Squad-code dùng prefix `SFH3[`, số hero,4 ký tự checksum bù10000,23 ký tự mỗi hero, dấu `]`, ký tự mã hóa offset36 và thay `<` bằng `!`. Default weapons cần resolve theo class trước encode. Parser mới nên kiểm tra prefix/range/length trước indexing; không sao chép đường lỗi ActionScript có thể truy cập ngoài bảng.
- Cutscene mặc định150tick/frame; marker short0 trừ80, long0 cộng80, long1 cộng40, long2 cộng60 và fade dài60tick. Camera/scale ease .01; fade thường .4, có nhánh .04/.05. Chụp một plate tĩnh không đáp ứng các hành vi này.

## Những phần đã nối runtime, không đánh dấu thiếu lại

| Setting/hành vi | Consumer thực tế | Giới hạn |
|---|---|---|
| Music và master mute | `music.rs::update` | Không chứng nhận crossfade khớp SH Flash. |
| Sound effects | `main.rs` sound gate, `music.rs::play_source_events`, `progression_ui.rs` | Một số cue nguồn đã nối; không phải tất cả sound script. |
| Camera shake | `camera_motion.rs` đọc `settings.screen_shake` | Cần capture timing để chứng nhận parity. |
| Right click Reload/Killstreak/Swap | `main.rs` input đọc `settings.right_click` | Đã nối input thực. |
| Gore/blood | `main.rs` truyền `settings.blood` vào `ragdoll::spawn`, `ragdoll.rs` joint breaks | Đây là corpse behavior, không phải overlay `screen_blood`. |
| Đạn xuyên đồng đội | `sfh_core::World` trace/projectile filters | Agent combat xác nhận lại và sửa enemy spawn-protected chặn đạn nhưng không nhận damage/status.94 core tests đạt, xem `artifacts/combat-followup-audit.md`. |

## Cách sử dụng báo cáo

Các mục trên vẫn là backlog có bằng chứng; lượt audit này không triển khai chúng và không tuyên bố game đủ tính năng. Sửa UI motion/style và effect canvas được thực hiện ở nhánh khác, cần đọc `artifacts/ui-followup-audit.md` và `artifacts/source-shapes-followup-audit.md` cùng kết quả tích hợp của root. Không lấy catalog có symbol hay file đã hash làm tỷ lệ hoàn thiện runtime.
