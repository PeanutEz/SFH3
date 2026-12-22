# Đặc tả pipeline tài nguyên

Trạng thái: thiết kế để triển khai sau giai đoạn docs/specs. Đầu vào hiện tại đã kiểm kê trong [source audit](01-source-audit.md) và [source-inventory.json](data/source-inventory.json). **Chưa có converter, atlas, manifest runtime hay bản render Rust được nghiệm thu.** `tools/audit_source.py` chỉ là công cụ kiểm kê.

Mục tiêu: giữ hình ảnh, bố cục, animation và âm thanh sát SFH3 v20.8s, đưa asset sang định dạng Rust có thể tải mà không cần Flash runtime. Mọi khác biệt có chủ đích phải được ghi riêng; không redraw art hoặc redesign UI làm mặc định.

## 1. Nguyên tắc nguồn

- `SFH3_datas` là nguồn chỉ đọc; output đặt ngoài thư mục đó.
- Mọi asset chuyển đổi phải có `source_path`, symbol ID/class nếu có, frame/label và dependency để truy ngược.
- Giữ ID gốc tách với ID runtime, tên class tách với tên instance. Ví dụ `UnitMC`, `symbol1970`, ID 1970 và instance `headhold` có vai trò khác nhau.
- Lưu hash nguồn và phiên bản converter trong manifest; build lại cùng nguồn phải cho cùng metadata/output đã chuẩn hóa.
- Dùng sprite PNG hiện có làm tham chiếu ban đầu; ưu tiên dependency/placement từ SWF để phục hồi pivot và ghép parts. Không suy ra pivot bằng nửa chiều rộng ảnh.
- Chỉ raster visual; giữ marker và mask collision thành dữ liệu riêng. Không dùng ảnh chứa marker làm hình gameplay.

## 2. Luồng xử lý đề xuất

```mermaid
flowchart LR
  A[SWF + AS + symbols.csv] --> B[Inventory và dependency graph]
  B --> C[Display list và timeline theo frame]
  C --> D[Visual parts + atlas]
  C --> E[Map transforms + mask + node graph]
  A --> F[Balance + callbacks + audio cues]
  D --> G[Manifest có version và source mapping]
  E --> G
  F --> G
  G --> H[Asset validation và render đối chiếu]
```

Đây là pipeline offline đề xuất; không yêu cầu nhúng một trình thông dịch AS3 trong game Rust.

## 3. Các bước và output

### A0 — Inventory khóa đầu vào

Đã có công cụ Python chuẩn, chạy `python tools/audit_source.py` tại repo root. Output `docs/data/source-inventory.json` chứa số file/byte theo thư mục, SHA-256 SWF, mapping CSV, `[Embed]` của AS, số frame/label/tag của 424 sprite, kích thước PNG và đối chiếu MP3. Khi dữ liệu đầu vào thay đổi phải xem diff inventory trước khi chạy conversion.

Phải đối chiếu từng sprite, không chỉ tổng 14.199 PNG. Hiện 139/424 sprite không có PNG, Arena chỉ có frame 1–9 trong khi SWF có 14; sprite 2913 có thêm `60(1).png`. Re-extract phần thiếu/trùng từ SWF và ghi báo cáo trước khi dùng PNG làm nguồn chuyển đổi; không gắn index tuần tự từ thứ tự file theo tên vì `10.png` có thể đứng trước `2.png`.

### A1 — Symbol graph và display list

Đầu ra tương lai: `assets/derived/source-manifest.json`, `scene-symbols.json`.

Extractor cần đọc definition, export names, `PlaceObject2/3`, `RemoveObject2`, `ShowFrame`, `FrameLabel`, matrix, color transform, morph ratio, clip-depth, blend/filter và text/font records. Duy trì trạng thái display-list qua frame, kể cả lệnh move chỉ thay một số thuộc tính; không coi mỗi frame là scene độc lập chứa đủ thuộc tính.

Kiểm tra các tính năng thực sự xuất hiện trước khi quyết định hỗ trợ; thông tin PlaceObject3/filter trong inventory chỉ chứng minh có tag, chưa chứng minh filter nào. Unsupported feature phải làm build fail hoặc xuất báo cáo rõ, không âm thầm bỏ qua.

Lưu đơn vị tọa độ nguồn và phép đổi 20 twips = 1 pixel. Khi runtime dùng trục Y hướng lên, áp dụng một phép biến đổi có định nghĩa ở biên renderer; data map/gameplay vẫn dùng hệ pixel gốc Y xuống để port collision và aim dễ đối chiếu. Các record matrix/display-list tra theo [Adobe SWF File Format Specification v19, chương 1–4 và 13](https://open-flash.github.io/mirrors/swf-spec-19.pdf).

### A2 — Visual và animation

Đầu ra tương lai: texture pages, atlas metadata, part definitions, animation metadata và timeline events.

- Giữ registration point và bounds âm/dương; nếu trim ảnh, lưu offset để khôi phục vị trí. Mọi frame dùng cùng hệ tọa độ gốc; không căn giữa mỗi ảnh riêng.
- Khôi phục depth order, transform lồng nhau, alpha/color transform và mask. Raster các phần không thay đổi; để đầu, thân, tay, gun/clip và các bộ phận tùy biến là phần riêng khi code gốc thay chúng.
- Giữ thời gian nguồn theo 30 frame/giây; render có thể nhanh hơn nhưng callback chỉ chạy đúng một lần tại tick/frame đã định nghĩa. Không dùng FPS màn hình để tăng tốc shoot/reload.
- Frame label chỉ xác định điểm vào. Điểm kết thúc/loop/stop/transition còn nằm trong `addFrameScript` và hàm `frame*` của `.as`. Chuyển callback thành sự kiện dữ liệu có kiểu rõ ràng; không chạy string AS tùy ý trong Rust.
- Atlas padding, filtering và alpha là tham số có version; chọn theo kiểm chứng ảnh ở scale gốc, không tự bật nearest-neighbor/pixel-art cho art vector này. Kiểm tra viền trong suốt và premultiplied alpha để tránh halo.
- Giữ texture lớn/map thành layer hoặc chunk nếu giới hạn GPU yêu cầu; phép chia chunk không được thay vị trí và blending của hình gốc.

`UnitMC.EnterFrame()` cập nhật `head`/`arm1`/`arm2` từ holder (`UnitMC.as:48`). `prepareSpawn`, `showGuns`, `setClip`, `setClipFrame` và `goto` thay trạng thái runtime. Class `MBFZ3_Mar23MERGED__fla/arm1_453.as` có hàng loạt callback shoot/reload; đây là phần spec animation cần port cùng gameplay, không chỉ frame pictures.

### A3 — Map, collision và navigation

Đầu ra tương lai: mỗi map có visual layers, mask RGBA không mất dữ liệu, bounds/origin, spawns, waypoints/connectors, AI action zones, pickups, holdpoints/flags, physics boxes và biến thể collision.

- Chọn frame `Arena` theo nhãn đã được `Stats_Maps.getMap()` sử dụng. Với Factory là `factory`, tương ứng frame 3 trong SWF hiện tại. Đây không phải suy luận từ thứ tự tên file.
- `Arena.Init()` ẩn `wallMC`, tạo ảnh từ `imageMC` và ẩn marker dựa type/mode. Importer phải mô phỏng các bước scene setup cần thiết hoặc ghi các layer ra tách biệt để runtime dựng lại.
- Giữ matrix và bounds thật của `wallMC`/`imageMC`; metadata không được lấy kích thước screenshot tổng hợp làm kích thước map.
- Collision gốc là `getPixel32`, có kiểm tra màu và alpha khác nhau cho movement/bullet (`Movement.as:496`; `Bullet.as:316`, `:433`). Bản đầu lưu RGBA nguyên vẹn và thực hiện cùng điều kiện; chỉ chuyển sang semantic masks sau khi đã liệt kê đầy đủ các màu/consumer và chứng minh tương đương.
- Không antialias, rescale, lossy-compress hoặc áp alpha threshold tùy ý lên collision. Nếu dùng renderer để xuất `wallMC`, phải xác minh cách raster khớp `BitmapData.draw`.
- `Arena.changeWallFrame()` yêu cầu xử lý thay collision runtime; các map có physics/extra/water theo `Stats_Maps` cần output tương ứng, không hardcode Factory cho tất cả.
- Tên marker chứa dữ liệu: `NodeSpawn` tách ID/team từ dấu `_`; `NodeWaypoint` tách ID và danh sách connector; `NodeAiAction`, `NodePickup`, `NodePhysBox*`, `NodeHoldpoint`, `NodeCtfFlag` phải được audit theo class trước export. Kiểm tra tất cả reference waypoint tồn tại và giữ thứ tự khi logic gốc phụ thuộc thứ tự duyệt/sort.

### A4 — Audio, font, UI và balance

Đầu ra tương lai: audio manifest, font/text style records, UI layout và content tables có source provenance.

- Ví dụ xác minh được: `S_AK12.as:5` embed `_assets/143_S_AK12.mp3`; không chọn âm thanh chỉ qua tên gần giống. Đối chiếu hash để tránh đóng gói hai bản cùng âm thanh trong `sounds` và `_assets`.
- Giữ cue thời điểm bắn/reload, loop, volume và giới hạn voice dựa `SH.as`/call-site. Nếu transcode cần output deterministic và đo duration/leading silence, không tự cắt khoảng đầu.
- Đọc layout text từ SWF và string từ cả `.as` lẫn `texts`; giữ font, size, alignment, bounds, auto-size và thứ tự layer. Các TTF export có thể là subset: đo coverage thực tế trước khi thêm tiếng Việt vào UI game.
- `Stats_Guns`, `Stats_Classes`, `Stats_Perks`, `Stats_Missions`, `Stats_Maps`, `Stats_Info`, `Stats_Misc` là nguồn balance; phải chuyển kiểu và giá trị như nguồn, phân biệt biểu thức runtime với hằng số. Không dùng regex đơn giản để đánh giá mọi ActionScript.

## 4. Hợp đồng dữ liệu đề xuất

Các trường dưới đây là **schema dự kiến**, chưa phải file đã sinh:

| Record | Các trường tối thiểu |
|---|---|
| Header | `schema_version`, `source_sha256`, `converter_version`, `source_fps`, `coordinate_space` |
| Symbol | `source_id`, `source_class`, `export_name`, `dependencies`, `source_bounds` |
| Frame/part | `source_frame`, `source_label`, `duration_ticks`, `image/atlas_rect`, `registration`, `trim_offset`, `depth`, `matrix`, `color_transform`, `mask/filter` |
| Timeline event | `tick/frame`, `event_kind`, `typed_payload`, `source_script`, `source_function` |
| Map | `source_label/frame`, `world_bounds`, `visual_layers`, `collision_rgba`, `collision_variants`, `nodes`, `physics_boxes` |
| Node | `instance_name`, `type`, `id`, `team`, `position`, `bounds`, `connectors`, `source_symbol` |
| Audio | `class`, `source_path/hash`, `runtime_path`, `duration`, `loop`, `cue_mapping` |
| UI text | `source_symbol/instance`, `font`, `font_size`, `text`, `bounds`, `format`, `auto_size` |

Giữ frame nguồn **1-based** trong metadata và chuyển sang index 0-based tại một chỗ khi runtime cần. `addFrameScript` nhận index 0-based trong AS, ví dụ `29 → frame30`; converter không được trộn hai quy ước.

## 5. PoC bắt buộc trước mở rộng content

| Mẫu | Nguồn cụ thể | Bằng chứng cần nộp |
|---|---|---|
| Factory | Arena 3454 nhãn `factory`, frame 3; image 3118; `Stats_Maps.getMap("factory")` | Render sạch ở hệ tọa độ gốc; visual/collision tách; tất cả spawn/waypoint/action/pickup đúng tên và vị trí; parallax `factory1`, `factory2`, sky `factory` đúng |
| Unit idle/run | UnitMC 1970: `idle`, `run1/run2`, `runback1/runback2` | Parts/head/arm/gun đúng holder và pivot; vòng lặp đúng 30 fps; không lộ holder dư; xác định `unitInfo.runType` |
| Aim/shoot/reload | UnitMC + arm1 symbol1965 + class `arm1_453`, gun có ID thực từ Stats_Guns | Aim theo góc chuột; clip/gun/rarity đúng; callback `doneShoot`, `doneReload`, `reloadSound` cùng tick với nguồn |
| Chết/ragdoll | `Unit.die`, `PhysWorld.createCorpse`, `PhysActor`, `PhysHead/Body/...` | M1: xác định đường chuyển trạng thái chết và trích xuất transform pose/parts/attachments mẫu; không tự tạo nhãn death trong UnitMC. M3: port corpse tối thiểu của slice; M4: đối chiếu death/camera/solver của slice; M5: mở rộng lực, khớp, va chạm và physics props theo toàn content |
| Âm thanh | `S_AK12` → `143_S_AK12.mp3` | Mapping và hash đúng; âm bắn/reload phát đúng cue, không phát lại theo render frame |
| UI/menu | MovieClip `Menu`, font/text style tương ứng | 800×600 cùng bố cục, font, thứ tự layer; text không overflow; hover/click đúng frame/state |

**Gate P0 / M1:** manifest mẫu không có reference treo; symbol được dùng không có feature unsupported bị bỏ im lặng; các mẫu trên đã xuất theo phạm vi M1 và có báo cáo sai khác. Với ragdoll, gate này chỉ chốt khả năng lấy pose/parts và hợp đồng chuyển trạng thái; slice cần corpse ở M3 và fidelity ở M4, toàn content ở M5. Việc gọi “đạt” phải kèm artifact so sánh, không chỉ “load không crash”. Gate không đòi chuyển đúng toàn bộ asset ngay ở M1; coverage tăng dần theo roadmap.

Nếu chưa có reference runtime đầy đủ, dùng PNG/SWF-source render và `.as` làm mốc kiểm tra từng phần; đánh dấu rõ đây là asset/source parity, chưa phải gameplay parity. Không chốt con số pixel-diff threshold tùy ý khi chưa biết khác biệt antialias của reference: giữ báo cáo raw diff, đăng ký ngưỡng sau baseline cùng renderer/scale, và ghi rõ sai khác được chấp nhận. Collision và node metadata phải khớp chính xác; sai khác raster collision phải được giải quyết trước gameplay.

## 6. Lỗi cần chặn tự động khi triển khai converter

1. Symbol/texture/audio reference không tồn tại, waypoint connector không resolve hoặc ID trùng ngoài chủ đích.
2. Mất frame label/callback cần dùng, khoảng animation rỗng, stop/loop bị thay nhầm.
3. Origin/trim/matrix hoặc mask bounds không hợp lệ; số frame xuất không giải thích được so với SWF.
4. Font thiếu glyph trong text gốc; đổi alpha/color-space làm hỏng mask; asset feature không hỗ trợ.
5. Hash đầu vào thay nhưng manifest vẫn dùng cache cũ; output runtime ghi đè vào `SFH3_datas`.

## 7. Điểm chưa xác minh

- Chưa chạy reference game để ghi hình, âm thanh, input replay và trạng thái runtime.
- Chưa giải mã các placement matrix và color/filter records; chưa dựng dependency graph thật dù SWF còn các tag nguồn.
- Chưa đánh giá completeness của `.as`, decompiler artifacts, coverage font hay độ tương đương renderer vector.
- Chưa chọn công cụ raster/converter sau PoC; quyết định cần đánh giá chất lượng output trên các mẫu ở trên trước khi áp dụng toàn bộ 14.199 PNG.

Các điểm này là đầu việc có thể thực hiện tiếp, không phải lý do tự thay art hoặc đơn giản hóa gameplay.
