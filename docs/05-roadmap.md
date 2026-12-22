# Roadmap — port theo gate, bảo toàn gameplay và hình ảnh

Baseline kế hoạch ngày 2026-10-29. Workspace hiện đã có bản Rust chơi được; xem [trạng thái triển khai và evidence hiện tại](07-implementation-status.md). Các phần trạng thái bên dưới ghi thời điểm soạn baseline, không phải kết quả nghiệm thu build hiện tại. Các mốc không phải cam kết lịch; gate parity còn cần đối chiếu runtime gốc.

## Phụ thuộc chính

```mermaid
flowchart LR
  M0["M0: Baseline & phạm vi"] --> M1["M1: Asset + runtime spike"]
  M1 --> M2["M2: Core + controller"]
  M2 --> M3["M3: Combat + TDM slice"]
  M3 --> M4["M4: Fidelity slice"]
  M4 --> M5["M5: Maps + combat + modes"]
  M5 --> M6["M6: Metagame + UI + save"]
  M6 --> M7["M7: Parity + packaging"]
```

Asset extraction và đối chiếu tiếp tục ở mọi mốc; M1 chỉ chứng minh phương pháp trên mẫu đại diện, không có nghĩa toàn bộ asset đã được chuyển đúng.

## M0 — Chốt baseline và bộ evidence

**Trạng thái:** docs/audit ban đầu đã được soạn trong đợt này; chưa đạt toàn bộ gate.

**Việc cần làm**

- Xác nhận Windows offline là target đầu, fidelity gameplay + hình ảnh đã được người dùng chọn.
- Ghi inventory/hash của input gốc và provenance AS3/SWF. Chốt ID ổn định, schema version, quy tắc evidence và mức độ tin cậy.
- Xác định reference có thể chạy: executable gốc nếu có, recording, hoặc runtime/instrument harness có thể tái tạo từ nguồn. Phân biệt asset library với executable game.
- Chốt slice `factory`/`tdm`/`eng`, weapon ID hợp lệ và loadout fixture, số bot/score theo scenario; lập coverage matrix từ source, không tự suy thành danh sách tính năng đã hoàn thành.

**Đầu ra:** baseline manifest; danh sách giả định; reference availability; scenario fixture đầu tiên; coverage matrix khởi tạo với mọi mục `not_ported` hoặc `unverified` phù hợp.

**Gate:** mọi đường dẫn reference có thật; version/target không mâu thuẫn; thiếu reference được ghi rõ. Có thể sang spike với source-level evidence, nhưng chưa được tuyên bố runtime parity.

## M1 — Chứng minh chuyển asset và chọn runtime

**Rủi ro cần giải:** Flash display list/timeline không tương đương thư mục PNG. Ảnh composite export có thể lẫn marker hoặc part giữ chỗ. Map art không thay thế mask/spawn/waypoint.

**Việc cần làm**

- Đọc asset contract ở [pipeline](04-asset-pipeline.md), trích xuất thư viện SWF theo ID/label, placements/depth/matrix/color transform và frame deltas; liên kết callback AS3.
- Dựng map `factory`: layer hình sạch, kích thước/origin, wall mask ARGB lossless, spawn theo team, waypoint/action, pickup và metadata objective nếu có.
- Dựng UnitMC mẫu: animation theo label/frame thật, part head/body/arm/weapon, flip/rotation/pivot và callback. Chọn các pose bao phủ đứng/chạy/nhảy/ngồi/reload/spawn theo mapping thực tế.
- Thử một UI panel có font/text và một effect có alpha/blend/filter; kiểm tra ảnh PNG đã xuất so với render tái dựng và nguồn SWF. Xuất audio sample liên kết đúng ID.
- Spike Rust shell nhỏ để render mẫu, input mapping 800×600, resize 4:3, audio và một event theo tick 30 Hz. Đây là bước sau tài liệu, chưa có trong workspace hiện tại.
- So sánh lựa chọn runtime theo ADR; ghi kết quả, dependency versions thực tế và điều kiện chấp nhận. Không khóa engine chỉ vì render được một ảnh PNG.

**Đầu ra:** công cụ extraction có thể chạy lại; manifest cho mẫu; atlas + metadata; ảnh đối chiếu; báo cáo fidelity từng tính năng; ADR cập nhật trạng thái; reference/source provenance.

**Gate kỹ thuật:** không có unresolved reference trong mẫu; node transforms khớp SWF; mask không đổi ARGB ở các điểm kiểm tra; callback mapping khớp frame khai báo; UI mẫu có font/placement đúng theo nguồn và sai lệch rasterization đã được định lượng. Các phần render chưa hỗ trợ phải có phương án kiểm chứng được trước M4.

Nếu chưa chạy được reference gameplay, có thể tiếp tục M2 bằng evidence `source_only` cho phần đã xác minh; ADR vẫn Proposed và callback scheduling/runtime parity vẫn pending. Không coi khai báo frame trong source là bằng chứng thứ tự callback khi chạy thật. Muốn chốt ADR/visual parity phải hoàn tất các phần đối chiếu còn thiếu; gate triển khai kỹ thuật không thay gate parity.

**Nếu không đạt:** tập trung sửa rasterizer/display list/metadata; thử bake có kiểm soát theo part/layer hoặc adapter khác. Không vẽ map/nhân vật tạm rồi coi đã vượt gate fidelity.

## M2 — Core 30 Hz và controller

**Phụ thuộc:** contract asset/mask và origin của M1 ổn định.

**Việc cần làm**

- Tạo workspace Rust theo architecture: mô phỏng độc lập renderer, content loader/validator, input commands và event trace.
- Port semantics số học/coercion quan trọng của AS3, ID/tick và update order trước khi tối ưu.
- Controller theo `Movement`, surface handling theo `Unit`, sample màu/alpha đúng mask; camera 30 Hz, focus/pause và coordinate mapping.
- Timeline event clock cho nhân vật; test driver thay cho loadout/menu đầy đủ.

**Đầu ra:** fixture chuyển động không bot và trace theo tick; render nhân vật thật trên map thật; collision debug overlay có thể tắt.

**Gate:** V-02/03/04 và phần animation V-11 của [validation](06-validation-and-parity.md) đạt; cùng command log không đổi mô phỏng khi render chạy 30/60/144 FPS. Bài kiểm tra mask có cả cạnh/platform/màu đặc biệt, không chỉ nền phẳng.

## M3 — Vertical slice combat có kết quả trận

**Việc cần làm**

- Port một weapon line/hitscan hoặc projectile đúng family thực của loadout đã chọn; reload, ammo, switching, damage/status tối thiểu cần cho slice.
- Bot dùng waypoint/action và LOS của map; spawn, death/respawn, score `tdm`, pickup, HUD và end-match/postgame tối thiểu.
- Port corpse/ragdoll tối thiểu cho loadout của slice, bao gồm pose transfer, impulse, camera theo corpse và tương tác đạn cần thiết. Solver và content rộng hơn tiếp tục ở M5; death trong slice không được để trống tới M5.
- Ghi event/trace sát source; test các ranh giới: bắn ở mép mask, head/body hit, reload cùng switch/death, pause lúc đang fire.
- Chạy trận đầy đủ, chơi lại nhiều vòng, thu frame-time/memory và log entity cleanup.

**Đầu ra:** bản build nội bộ chơi được một trận từ vào trận đến kết quả và chơi lại; báo cáo V-05…09; báo cáo perf đầu tiên có cấu hình máy và scenario.

**Gate:** không mắc kẹt bot/spawn, không cộng score/reward lặp, không bỏ frame callback làm khóa súng; gameplay có trace/evidence. Nếu UI đang tạm, ghi rõ chỉ đạt functional slice, chưa đạt visual slice.

## M4 — Khóa chất lượng hình ảnh/âm thanh của slice

**Việc cần làm**

- Khớp composition map, character parts, layer, pivot, camera, crosshair/HUD, damage/effect, âm thanh và animation; đối chiếu cả death/corpse/ragdoll đã làm ở M3.
- Hoàn thiện các màn tối thiểu cần cho slice bằng asset và layout gốc; thay toàn bộ placeholder nằm trong luồng nghiệm thu.
- Đối chiếu tại 800×600 và resize; thu ảnh cùng trạng thái/tick và review sai lệch bằng overlay/diff.
- Ghi rõ những filter/blend/font chưa tương đương; sửa hoặc xin quyết định fidelity cụ thể khi có ảnh minh họa, không tự chấp nhận.

**Đầu ra:** build slice có fidelity, golden images + trace + capture metadata, danh sách khác biệt có mức độ ảnh hưởng.

**Gate:** V-01/10/11/14 đạt cho slice; không có sai lệch ảnh hưởng collider/aim/layer trọng yếu hoặc placeholder trong đường đi chính. Chỉ sau mốc này mới mở rộng hàng loạt content.

## M5 — Bao phủ hệ chiến đấu, bản đồ và mode

**Việc cần làm theo batch nhỏ**

1. Mở rộng projectile/line/melee families, status, traits/perks/killstreaks và class. Mỗi family có scenario và loadout chứng minh trước khi thêm toàn bộ bảng weapon.
2. Mở rộng map theo khả năng: map ít đặc thù → map có surface/action/physics → scripted/dynamic geometry; mỗi map có art/mask/node/objective/AI validation riêng.
3. Bao phủ 7 mode trong `Stats_Misc.gameModes`: `dm`, `one`, `gg`, `tdm`, `ctf`, `dom`, `tgg`; test scoring/win/tie/respawn theo source từng mode.
4. Catalog metadata/nhánh như Outbreak/Elimination, class Knight và debug/sponsor-only cases: xác định reachable trước khi thêm scope. Không đếm metadata chưa dùng là mode đã port.
5. Mở rộng ragdoll/physics props từ bộ tối thiểu của slice sang toàn content, giữ actor controller dựa mask; bổ sung special scripts, map hazards và interactions.

**Đầu ra:** coverage matrix map × mode hợp lệ; class/weapon family/trait/status/killstreak coverage; các batch evidence tương ứng.

**Gate:** mọi content được đánh dấu `verified` phải resolve asset và có scenario chứng minh hành vi; map/mode pairing không hợp lệ bị từ chối có thông báo. Kiểm tra cả match random lẫn fixture cố định. Không yêu cầu mọi phép tích map×mode nếu source không hỗ trợ.

## M6 — Metagame, UI đầy đủ và save

**Việc cần làm**

- Port menu/squad/hero/loadout/shop/workshop/blueprint, progression/XP/level/funds/rewards và postgame theo spec.
- Port campaign/challenge/daily generation và mission extras theo source; xác minh số record/nhánh thực tế và unlock flow, không dùng `maxMission` thay coverage.
- UI font/layout/animation/cutscene; settings sound/music/voice/graphics/input theo dữ liệu gốc và quyết định native UI cần thiết.
- Save versioned, migration, atomic replace/backup, validation reference và phục hồi file lỗi. Save import Flash chỉ triển khai khi có sample thực và spec mapping; không chặn save Rust cơ bản.
- Test một vòng progression dài và thao tác inventory/reward bất thường, daily theo clock fixture để kiểm soát tính lặp lại.

**Đầu ra:** luồng game đầy đủ qua các session; UI image set; save fixtures/migrations; mission coverage; lỗi data và nội dung chưa resolve.

**Gate:** V-12/13 đạt, không mất hero/item/funds khi round-trip và restart; reward không cộng lặp; công thức/rounding/rarity có fixture; các luồng gốc có thể đi tới bằng UI đã kiểm chứng.

## M7 — Đối chiếu toàn bộ và đóng gói

**Việc cần làm**

- Chạy parity suite đã chốt, regression các boundary/interaction, full content validation và ảnh của mọi màn/map đại diện.
- Đo trên cấu hình máy tham chiếu và máy Windows sạch; đánh giá CPU/GPU/RAM/load time với input/output manifest được ghi hash.
- Soát asset/font/audio còn thiếu và metadata nguồn; giữ dữ liệu gốc tách output build. Chốt phạm vi đóng gói/phát hành khi có nhu cầu thực tế.
- Build tái lập được, ghi lockfile/toolchain/runtime versions và known deviations; tài liệu chạy/controls/save/khắc phục lỗi.

**Đầu ra:** package offline, hướng dẫn chạy, coverage report cuối, known deviations và evidence artifacts.

**Gate:** các FR của project spec có kết quả, không còn blocker về data/collision/timing/save; không có crash trong các luồng nghiệm thu; chạy được không cần Flash/network; sai lệch chưa giải quyết được ghi và có quyết định cụ thể. Thiếu reference gốc vẫn phải nêu trong báo cáo, không tự gắn nhãn “100% parity”.

## Các vai trò triển khai có thể tách song song

| Vai trò | Phần sở hữu | Chỉ bắt đầu khi |
|---|---|---|
| Asset/data | Extractor, manifest, map/node/mask, raster samples | Baseline input M0 xác định |
| Core/gameplay | Tick, numeric semantics, movement, combat, AI | Data contract mẫu M1 đủ dùng |
| Runtime/presentation | Render, input, UI, audio, packaging | Coordinate/event contract đã thống nhất |
| Validation | Source trace, golden capture, scenario/coverage/perf | Có fixture/evidence; thiết kế trước, chạy theo từng milestone |

Không chia agent theo kiểu mỗi bên tự viết một bản schema/map coordinates. Contract và fixture dùng chung phải được review trước khi chạy các luồng song song.

## Backlog đầu tiên, theo thứ tự

| ID | Task | Xong khi |
|---|---|---|
| T-001 | Chốt target, nguồn reference và baseline manifest | Có đường dẫn/hash, giả định và giới hạn đối chiếu |
| T-002 | Inspect/extract `Arena` label `factory` và node transforms | Có map artifact với nguồn từng node/layer/mask |
| T-003 | Khôi phục UnitMC theo part + labels + callback mapping | Pose/event table kiểm tra được, không dùng whole-sheet PNG làm character |
| T-004 | Chuyển weapon/audio/font/UI mẫu và content IDs | Resolve đầy đủ sample refs; ảnh/audio provenance rõ |
| T-005 | Spike Rust shell 800×600 + 30Hz event + resize/input | Có build mẫu và báo cáo ADR/ảnh diff |
| T-006 | Chốt engine/tool versions và schema v1 | Gate M1 đạt; dependencies và unsupported features được ghi |
| T-007 | Port controller + surface semantics | Gate M2 đạt với trace, không chỉ quan sát bằng mắt |

T-002/003/004 có thể chạy song song khi cùng schema nháp; T-005 dùng output mẫu; T-006 phải chờ kết quả spike. Tất cả task trên vẫn là **todo**, ngoại trừ phần khảo sát phục vụ tài liệu đã có.
