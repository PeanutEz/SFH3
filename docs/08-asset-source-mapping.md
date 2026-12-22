# Liên kết asset gốc → code nguồn → runtime Rust

Đối chiếu ngày 2026-10-30. Không thể kết luận “đã dùng hết asset” từ số file được copy hoặc số catalog được nạp. Dự án chưa có trình thực thi ActionScript/timeline tổng quát; một số tài nguyên chỉ phục vụ script hoặc màn hình chưa được port.

## Những kết nối được bổ sung trong lượt này

- **Store**: `Menu` symbol2913, nhãn `store` frame26, có child không tên symbol2722 tại matrix dịch `(152.55,98.6)`. Đây là clip **đèn máy jackpot 19 frame**; nhân viên bán hàng là hình tĩnh trong plate. Trước đây plate giữ frame1 của đèn. `prepare_ui.store_timeline_art()` xuất đầy đủ 19 frame, cùng bounds `(x29.3,y49,width237,height416)`, mật độ2; runtime UI phát ở30Hz. Clip được tách khỏi plate để tránh bóng hình frame1, rồi alpha-composite trong sRGB lên crop nền Store thành patch opaque: tránh Bevy linear blending làm glow sáng quá. Giữ tên tài nguyên lịch sử `store_keeper_*` để tương thích code, metadata ghi đúng `source_role=jackpot_lamp_animation`. Đây là trang trí của Store, không phải logic quay thưởng `SlotMachine` symbol2742.
- **Âm thanh**: `prepare_sounds.py` đọc toàn bộ `S_*.as` và `[Embed]`, copy nguyên byte **125 sound class**, ghi `sounds.json` với hash và mọi chỗ tham chiếu có `source/line/code`. Các reference gồm cả bảng cấu hình; không coi mọi reference là một lần phát âm.
- **Pickup**: `NodePickup.getPickup` gọi `S_Heal`, `S_Equip`, `S_Ammo` cho nhân vật người chơi. Runtime nối đủ sáu loại pickup theo đúng ba nhóm âm, không phát pickup của bot.
- **Killstreak**: `Unit.useKillstreak` ánh xạ16 ID sang `S_Radar`, `S_Skill`, `S_Ammo`, `S_Heal`, `S_Equip`, `S_Powerup`, `S_AcidHit`. `smoke` phát tại vị trí trước teleport; âm tại vị trí dùng cùng kiểm tra viewport của `Game.playScreenSound`. Buff toàn đội phát toàn cục như source. Giữ cài đặt sound/mute.
- **CTF**: `NodeCtfFlag.capture` dùng `S_Equip` khi lấy cờ và `S_Skill` khi ghi điểm, kiểm tra viewport. Các cue này chạy một lần sau tick mô phỏng, không lặp theo frame render.
- **Level-up**: UI dùng `S_Win1` từ cùng catalog theo `PostGame` khi số level đang hiển thị vượt mốc, đi cùng thanh XP tăng.

## Bản đồ các nhóm

| Nhóm / catalog | Code nguồn | Runtime tiêu thụ | Phạm vi / khoảng trống |
|---|---|---|---|
| `maps`, `map_runtime` | `Stats_Maps`, `Arena`, `PhysWorld` | `main.rs`, `ragdoll.rs` | 13 map, visual/mask/background/nav và collision boxes. Chưa thực thi tổng quát cảnh động, ánh sáng hoặc script water. |
| `missions` | `Stats_Missions`, `MatchSettings` | `frontend.rs`, `mission_runtime.rs` | 60 preset. Chuỗi script challenge/cutscene còn thiếu. |
| `gameplay_actors`, `heads` | `Unit`, `Guns`, `Stats_Classes` | `gameplay_actor.rs`, `main.rs` | Body/head/tay/súng/cosmetic và timeline tương ứng. Chưa chứng minh mọi matrix/shear/filter giống Flash. |
| `menu_actors` | `Menu`, `Stats_Classes`, actor2090 | `menu_actor.rs`, `hero_ui.rs` | Readiness poses, cosmetic, holster và đồ đang trang bị. |
| `weapons`, `guns`, `class_weapons`, `weapon_variants` | `Stats_Guns`, `Guns`, `ItemBox` | `main.rs`, `weapon_presentation.rs`, `inventory_ui.rs` | Stats, shot/reload,57 súng×6 rarity và tay theo class. Chưa nối mọi callback impact/reflect. |
| `pickups` | `NodePickup` | `main.rs`, `effects.rs`, `music.rs` | Sáu loại, icon/effect/tài nguyên và âm nguồn. |
| `ui` | `Menu`, `Hud`, `PostGame`, `ItemBox` | `original_ui.rs`, `inventory_ui.rs`, `results_ui.rs`, `progression_ui.rs` | Plates/nodes/icons, XP/funds và Store19frame. Modal quay thưởng SlotMachine và một số màn phụ chưa được triển khai. |
| `effects` | `BH`, `Effect`, `Particle`, `Unit` | `effects.rs` | Clip gắn các event đã port. Có clip trong catalog chưa đủ event để kích hoạt, đặc biệt gore/script. |
| `map_particles` | `Stats_MapParticles`, `Particle` | `ambient.rs`, `effects.rs` | 53 placement emitter. Chưa xác nhận filter/blend/glow và chuỗi random Flash. |
| `objectives`, `radar` | `NodeCtfFlag`, `NodeHoldpoint`, `Radar`, `Hud` | `objectives.rs`, `radar.rs`, `music.rs` | Cờ/holdpoint/radar và âm CTF. Filter blur/glow còn thiếu. |
| `ragdolls` | `PhysActor`, `PhysWorld` | `ragdoll.rs`, `main.rs` | Part/joint/cosmetic descriptors và solver mới trong lượt này. Không coi solver Rust là chứng nhận Box2D parity. |
| `perks` | `Stats_Perks`, `Stats_Classes` | `metagame.rs`, `original_ui.rs`, `hero_ui.rs` | Stats/icon/perk có representation; chưa chứng minh mọi nhánh script. |
| `music` | `SH`, `Stats_Missions` | `music.rs` | Menu,6 track,3 override. Crossfade/voice ducking của SH chưa giống đầy đủ. |
| `sounds`, `support` | `S_*.as`, `SH` và các source reference trong catalog | `main.rs`, `music.rs`, `progression_ui.rs` | Bảo toàn125 class. Runtime mới nối nhóm đã nêu; UI/impact/script cue khác còn chờ. |
| `characters`, `character` | `Unit`, `Stats_Classes` | `main.rs` | Atlas dự phòng tương thích; không phải mọi atlas cũ đều được chọn khi có rig mới. |

## Phần không nên gán asset tùy tiện

`Event::Explosion` hiện thiếu source weapon ID. `Stats_Guns` gán `S_rocketExplode` cho family8, nhưng `bomb` và những event splash khác không đồng nghĩa rocket. Vì vậy không gán chung một âm rocket cho mọi vụ nổ. Cần giữ thêm nguồn phát trong combat event trước khi nối chính xác các hit/reflect cue.

`SH.playVoice` có API và `Hud.setMsg/setCharMsg` nhận `_voice`, nhưng chưa tìm thấy payload voice khác null từ mission script đã export. Không tạo thoại thay thế chỉ vì có công tắc Voices. Tương tự, thư viện có Water/lighting/cutscene không có nghĩa tất cả map đang sử dụng chúng.

## Cách tái lập audit

```powershell
python tools/prepare_sounds.py
python tools/audit_asset_links.py --report artifacts/asset-source-links.json
python -m unittest tools.tests.test_original_sounds tools.tests.test_store_timeline -v
python tools/validate_assets.py --report artifacts/asset-validation-source-links.json
```

`asset-source-links.json` liệt kê15 nhóm, catalog, code nguồn, consumer Rust, tài nguyên khai báo có thể đi tới và file ngoài đồ thị này. Lượt kiểm tra sau cập nhật cosmetic có9.375 file derived,8.260 file nằm trong đồ thị catalog và0 đường dẫn thiếu; đọc timestamp/report mới nhất khi số lượng thay đổi.

**Các con số này đo liên kết khai báo, không đo tỷ lệ sử dụng trong gameplay.** File ngoài đồ thị có thể là tên ghép động, alias, atlas dự phòng, preview/debug, SVG trung gian, báo cáo hoặc tài nguyên chưa dùng. Muốn xác nhận đầy đủ cần trace runtime ở các trạng thái game và so sánh với executable Flash; hiện chưa có bằng chứng đó.
