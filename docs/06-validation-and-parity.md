# Validation và parity — kế hoạch đối chiếu

Trạng thái: **đặc tả kiểm chứng, chưa có kết quả chạy game Rust hoặc golden capture từ game gốc**. Audit binary/asset trong bộ tài liệu là bằng chứng dữ liệu, không thay cho runtime parity.

Mục tiêu: phát hiện sai lệch gameplay **và** hình ảnh so với nguồn SFH3 v20.8s. Phải kiểm tra từng cơ chế quyết định hành vi; một trận chơi “có vẻ giống” không đủ để khẳng định tương đương.

## 1. Nguồn reference và giới hạn

Ưu tiên reference từ executable gốc cùng version, rồi runtime/harness có instrument từ source và asset. Mọi reference phải ghi provenance, runtime/version, stage/quality/settings, trạng thái game, input và tick capture. `scripts/_assets/assets.swf` là thư viện asset; không mặc định là executable hoàn chỉnh để chơi/ghi gameplay.

Khi chưa chạy được reference, có thể dùng phép tính/source-level fixture và đọc binary để kiểm tra quy tắc; gắn nhãn `source_only`. Không ghi `observed_parity` cho trường hợp đó. Nếu reference dùng runtime thay thế Flash, lưu sai lệch đã biết của runtime thay thế để không lấy lỗi của nó làm chuẩn mặc định.

Đề xuất trạng thái coverage: `not_ported`, `implemented_unverified`, `source_verified`, `observed_parity`, `known_deviation`, `blocked_reference`. Trạng thái tiến độ và pass/fail của từng lần chạy được lưu riêng. Tên trạng thái này là đề xuất cho tooling sau này, không phải enum của game gốc.

## 2. Fixture và evidence contract

Mỗi scenario cần có:

| Nhóm | Dữ liệu tối thiểu |
|---|---|
| Identity | Scenario ID, source revision/hash, asset manifest hash, Rust build/toolchain/runtime |
| Initial state | Map/mode, tick 0, entities theo ID ổn định, vị trí, velocity, team/class/level, loadout/perk/traits, HP/ammo/status, score |
| Input | Command theo simulation tick, mouse logic coords, pressed/released/held, focus/pause; không chỉ wall-clock timestamp |
| Random/time | RNG algorithm + seed của build Rust hoặc luồng giá trị random ghi lại; clock/date fixture cho daily |
| Environment | Stage 800×600, quality/font/filter settings, render FPS, OS/CPU/GPU cho perf |
| Expected | State/event tick, source function làm căn cứ, ảnh/reference và tolerance của scenario |
| Actual | Trace, event order, ảnh capture, pass/fail, lý do sai và file evidence |

Trace nên có `tick`, entity ID, position/velocity, animation label/frame, input bits, gun state/ammo/reload, HP/status, target/AI action, score/objective và camera. Ghi event khi spawn/hit/damage/death/reload/callback/score/reward; không chỉ snapshot cuối trận.

**Random:** source dùng `Math.random()` qua `UT` và có thể tại các callsite khác. Cùng seed tự chọn trong Rust không làm hai runtime sinh cùng kết quả. Muốn so sánh từng tick phải kiểm soát initial state và ghi/phát lại random draws ở callsite tương ứng, hoặc dùng scenario không có random. Việc chia RNG gameplay/presentation cũng có thể đổi kết quả; ghi rõ là quyết định mới nếu áp dụng.

## 3. Bộ scenario bắt buộc

| ID | Kịch bản | Điều cần khẳng định | Mốc |
|---|---|---|---|
| V-01 | Resolve sample/full manifest, frame refs, map/node links, fonts/audio | Không dangling ID; matrix/depth/pivot/label đúng; mask lossless; source provenance đầy đủ | M1, mở rộng M5–M7 |
| V-02 | Input press/hold/release; mouse + chuột phải theo setting; pause/focus loss; resize | Không kẹt phím/fire; toạ độ ngắm không lệch; gameplay không chạy khi source yêu cầu dừng; resumed state đúng | M2 |
| V-03 | Đi/đổi hướng/brake/crouch/nhảy/air control/climb/platform/landing | Vị trí, velocity, trạng thái và thời điểm callback theo tick; fixture base và modifier khác nhau | M2 |
| V-04 | Samples sát cạnh mask và các RGB surface có trong source | ARGB/raw samples đúng, sampling/casts tương đương, surface modifier/death/hazard đúng; không chỉ collision boolean | M1/M2/M5 |
| V-05 | Bắn liên tục/semi, reload đầy/thiếu/giữa chừng, switch/death khi reload, hết đạn | Shot/reload tick, ammo, unlock và animation event; không fire thêm/thiếu ở boundary | M3, mở rộng M5 |
| V-06 | Line/projectile/melee family; head/body/team/wall/splash/reflect theo rule | Hit order, mask stepping, damage rounding, friendly fire và lifetime; từng family có fixture riêng | M3/M5 |
| V-07 | HP/status timer, DoT, kill/assist, death/respawn/invulnerability, pickup | Timer tick, attribution, reset và sprite/effect đúng; kiểm tra tương tác nhiều status | M3/M5 |
| V-08 | Bot mất/thấy target, waypoint jump/action, LOS qua tường, đổi target/objective | Hành vi có trace căn cứ `AI`/nodes; không mắc kẹt hoặc bắn xuyên do query sai; scenario có random được kiểm soát | M3/M5 |
| V-09 | Score ngay ngưỡng thắng, draw/timer nếu mode có, CTF/dom/gun game/juggernaut | Score/objective/transitions theo source từng mode, kết quả phát một lần, cleanup khi replay | M3/M5 |
| V-10 | Screenshot cùng trạng thái/tick: map + body parts + weapon + HUD + effect | Layer, transform, tint, alpha/blend/filter, camera và text khớp; có diff/crop chi tiết | M1/M4/M7 |
| V-11 | Labels/frame durations + callback table; render 30/60/144 FPS | Animation event gameplay vẫn cùng tick; không phát callback hai lần do interpolation; camera update không đổi theo render FPS | M2/M4 |
| V-12 | Trận → kết quả → XP/level/funds/item/unlock → loadout/shop/workshop → trận kế | Công thức và rounding đúng, reward không lặp, item references không sai class/ID, UI hiện dữ liệu nhất quán | M6 |
| V-13 | Save/reload/restart; migration; file lỗi/ghi gián đoạn; setting + hero/item round-trip | Không mất dữ liệu hợp lệ, schema/version xử lý rõ, backup/atomic write thực sự được thử; import Flash dùng fixture riêng | M6/M7 |
| V-14 | Nhạc/SFX/voice mute/volume/loop/overlap và scene transitions | Event âm thanh đúng nguồn/tick, không lặp/mất khi đổi scene/pause, buffer/rate không sai pitch | M4/M6 |
| V-15 | Nhiều trận/replay, map nhiều effect/projectile, alt-tab, resize, máy sạch | Không crash/leak tích lũy/catch-up vô hạn; p95 tick/render và peak memory được đo với cấu hình/scenario rõ | M3/M7 |

Các branch không có trong fixture slice không bị coi là đã test chỉ vì cùng class implementation. Đặc biệt map-specific behavior, trait/perk kết hợp, projectile variants và mission extras phải được thêm vào coverage.

## 4. Quy tắc tolerance

### Gameplay

- ID, counters, ammo, score, trạng thái và event ordering: **khớp chính xác** trong fixture được kiểm soát; timer/callback không được nới lệch một tick mặc định.
- Mask và màu surface: **raw ARGB khớp chính xác** tại các samples; giữ PNG/memory bytes lossless. Không dùng tolerance ảnh nghệ thuật cho mask.
- Numeric state: ưu tiên cùng phép toán/rounding theo AS3. Có thể dùng epsilon đề xuất `1e-6` cho giá trị liên tục trong unit scenario ngắn, nhưng phải xem drift dài và mọi quyết định branch. Epsilon không cho phép đi xuyên cạnh hoặc thay kết quả hit.
- Trace dài: ghi max/RMS positional error, tick đầu sai và branch đầu khác; không dùng trung bình để che sai lệch collision.
- Ragdoll không deterministic giữa physics engines có thể dùng bounded pose/visual evaluation riêng; chưa mặc định cho qua khác biệt đáng thấy. Nếu đụng gameplay, phải theo gate gameplay.

Các tolerance trên là thiết kế kiểm chứng ban đầu, chưa được hiệu chỉnh bằng reference thực. Trước khi tăng tolerance phải có bằng chứng về nguồn sai lệch và đánh giá ảnh hưởng.

### Hình ảnh

1. Capture ở logical 800×600 với cùng tick/camera/settings, trước khi scale desktop; không resize hai ảnh để che lệch origin.
2. Lưu reference, actual, overlay và absolute diff; tách vùng map, character/weapon, HUD/text và effect động. Vùng bỏ qua phải được khai báo và có lý do; không bỏ qua nhân vật/crosshair để đạt điểm ảnh.
3. Placement/pivot/layer/label/frame không được lệch. Mask vẫn kiểm raw bytes, tách khỏi visual antialiasing.
4. Tính tỷ lệ pixel khác, mean/max error và bounds vùng sai để phát hiện nhanh; **chưa đặt một ngưỡng phần trăm toàn cục rồi tự chấp thuận**. Font/filter/blend khác rasterizer phải review bằng crop và có decision record.
5. Ngoài ảnh tĩnh, xem animation theo thời gian cho chạy/nhảy/fire/reload/death, camera shake và effect để phát hiện sai cadence/part attachment.

Mục tiêu sát bản gốc không đồng nghĩa mặc định chấp nhận redraw hoặc font thay thế. Nếu không đạt bằng engine hiện tại, xem lại pipeline ở M1 thay vì hạ mục tiêu mà không có quyết định.

## 5. Coverage và báo cáo

Coverage matrix tương lai nên có `content_id`, `kind`, `source`, `reachable`, `asset_status`, `implementation_status`, `scenario_ids`, `evidence_level`, `known_deviation`, `owner`. Không đánh dấu all weapon family pass từ một khẩu bắn được.

Mỗi gate báo cáo theo mẫu:

```text
Gate/scenario:
Build + input/asset hashes:
Reference + evidence level:
Passed / failed / not run:
Tick/frame sai đầu tiên + source branch:
Ảnh/trace/perf artifacts:
Known deviations + ảnh hưởng:
Quyết định / task tiếp theo:
```

Phân loại lỗi: blocker (không chơi được/mất save/sai dữ liệu cốt lõi), gameplay (collision/damage/timing/AI/objective), visual/audio (composition/animation/text/sound), packaging/perf. Lỗi visual lớn vẫn chặn M4/M7 theo mục tiêu người dùng, không tự hạ ưu tiên chỉ vì gameplay chạy được.

## 6. Kiểm tra cho chính bộ tài liệu

- Link nội bộ trỏ tới file có thật; bằng chứng tên class/function/ID khớp source.
- Counts audit gắn phương pháp/phạm vi, không nhầm symbol, frame và asset độc nhất.
- Không ghi “thiếu timeline” khi asset SWF còn lưu timeline; cũng không ghi “đã khôi phục animation/map” chỉ vì parse được tag counts.
- Engine/format/tolerance đề xuất tách khỏi facts của game gốc; phiên bản thư viện nếu nhắc phải có nguồn official.
- Mỗi rủi ro quan trọng có task hoặc gate; không có milestone “hoàn tất” chỉ vì đã viết tài liệu.
