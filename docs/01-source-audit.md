# Khảo sát nguồn Strike Force Heroes 3

Ngày khảo sát: 29/10/2026. Phạm vi: đọc toàn bộ inventory của `SFH3_datas`, kiểm tra binary asset library, đọc các class liên quan và xem trực tiếp ba PNG đại diện. Chưa chạy game Flash, chưa chạy lại gameplay và chưa chuyển đổi asset sang Rust.

Quy ước: **đã xác minh** có bằng chứng trực tiếp trong file; **suy luận** là kết luận thiết kế cần kiểm chứng; **chưa xác minh** là đầu việc mở. Yêu cầu sản phẩm là giữ gameplay và hình ảnh sát bản gốc.

## 1. Kết luận phục vụ quyết định

Nguồn hiện có phong phú hơn một bộ ảnh rời: có ActionScript đã export, ảnh vector/raster, âm thanh/font, bản raster từng frame của sprite, CSV ánh xạ class và một SWF thư viện vẫn giữ timeline/display-list. Có thể dùng làm nguồn cho dự án viết lại bằng Rust, nhưng **chưa đủ bằng chứng để cam kết clone tương đương** trước khi chứng minh pipeline khôi phục scene và hành vi timeline.

Đừng xem `scripts/_assets/assets.swf` là bản game chạy được. Kiểm tra binary không thấy các tag thực thi ActionScript DoAction, DoInitAction, DoABC cũ/mới (12, 59, 72, 82) trong root và các timeline DefineSprite đã duyệt. Logic game nằm trong `.as`; asset library có một root frame. Không tìm thấy `.fla` hoặc bản SWF game khác trong dữ liệu được cấp.

Đừng dùng PNG `Arena` làm background cuối cùng: ảnh xuất chứa cả collision và marker biên tập; đừng lấy nguyên PNG `UnitMC` làm nhân vật cuối cùng: ảnh preview có các phần giữ chỗ ở ngoài thân. Muốn sát gốc cần ghép đúng child instance, transform, frame và callback của `.as`.

## 2. Inventory đã đếm

| Thư mục | Số file | Dung lượng byte | Nội dung thực tế |
|---|---:|---:|---|
| `fonts` | 18 | 349.092 | 18 TTF |
| `frames` | 25 | 97.939 | 25 PNG timeline root |
| `images` | 35 | 9.788.143 | 13 JPG, 22 PNG bitmap |
| `morphshapes` | 49 | 232.789 | 49 SVG |
| `movies` | 0 | 0 | Thư mục rỗng |
| `scripts` | 646 | 23.314.562 | 524 AS, 121 MP3, 1 SWF |
| `shapes` | 3.019 | 57.065.946 | 3.019 SVG |
| `sounds` | 122 | 7.388.028 | 121 MP3, 1 WAV |
| `sprites` | 14.199 | 521.173.463 | 14.199 PNG frame |
| `symbolClass` | 1 | 6.718 | `symbols.csv`, dấu phân tách `;` |
| `texts` | 481 | 12.081 | Text export theo ID |

Các con số tính cả bản MP3 nằm dưới `scripts/_assets`, không phải số lượng asset duy nhất. Xem [inventory máy đọc](data/source-inventory.json) để lấy tổng, SHA-256 của SWF, danh sách symbol, frame label và đối chiếu bản MP3 trùng byte.

Tổng: **18.595 file, 619.428.761 byte (~590,73 MiB)**. CSV có 271 mapping. Cả 121 MP3 dưới `_assets` đều trùng tên và SHA-256 với bản trong `sounds`; không cần đóng gói hai lần.

**Export raster chưa đầy đủ:** trong 424 sprite được định nghĩa ở SWF, 285 có PNG, 139 không có PNG; 283 khớp số frame, 141 lệch số lượng. Cụ thể `Arena` có 14 frame nhưng chỉ có `1.png` đến `9.png`; `Bg`/3514 có 23 frame nhưng không có PNG. Sprite 2913 có 75 SWF frame nhưng 76 PNG, gồm file tên `60(1).png`. Không tự chọn một bản frame 60 hoặc coi PNG thiếu là frame trống. Chưa biết nguyên nhân export thiếu/trùng; cần xuất lại từ definition SWF và đối chiếu. Asset SWF tương ứng vẫn tồn tại nên chưa kết luận dữ liệu gốc đã mất.

Chạy lại từ thư mục repo bằng `python tools/audit_source.py`. Công cụ chỉ đọc `SFH3_datas`, ghi lại `docs/data/source-inventory.json`; không render hoặc thực thi Flash. File inventory không chứng nhận chất lượng hay tính đầy đủ của toàn bộ nội dung hình ảnh.

## 3. Nhận dạng phiên bản và cấu trúc nguồn

**Đã xác minh:**

- `scripts/Main.as:10`: stage 800×600, 30 fps; `Main.as:59`: `VERSION = "v20.8s"`; `Main.as:50`: đường dẫn analytics có tên Strike Force Heroes 3.
- Đây là ActionScript 3 theo cấu trúc `package`, import `flash.*`, `MovieClip`, `[Embed]`. `shapes/1.svg` có namespace `ffdec`, phù hợp export từ FFDec. Chưa xác minh chính xác phiên bản/cấu hình exporter.
- Có code game trong class cấp root (`Game`, `Unit`, `Movement`, `AI`, `Guns`, `Stats_*`, `SD`), class timeline trong `scripts/MBFZ3_Mar23MERGED__fla`, thư viện `Box2D`, `fl`, `com`.
- `symbolClass/symbols.csv` ánh xạ ID gốc sang class như `1970;"UnitMC"`, `3454;"Arena"`, `0;"Main"`. ID 0 là document class trong CSV, không phải sprite frame có thể render bằng filename.
- `scripts/UnitMC.as:5` dùng `[Embed(source="/_assets/assets.swf", symbol="symbol1970")]`. Tên `symbol1970` của export library và tên class `UnitMC` phải được giữ trong manifest cùng ID 1970.

Tên thư mục `MBFZ3_Mar23MERGED__fla` không chứng minh có file dự án FLA. Không có file FLA trong inventory.

## 4. Những gì còn trong SWF

`scripts/_assets/assets.swf`: 14.048.330 byte, chữ ký `FWS`, version byte 15, header 30 fps, một root frame. Số `DefineSprite` cấp root: **424**. Các shape tag cấp root cộng lại đúng 3.019; morph tag cộng lại đúng 49. Có PlaceObject2/3, RemoveObject2, ShowFrame và FrameLabel trong timeline con.

| Symbol | Bằng chứng binary | Bằng chứng `.as` | Hệ quả |
|---|---|---|---|
| `Arena` / 3454 | 14 frame, 13 nhãn map; 1.515 PlaceObject2, 2 PlaceObject3 | `Arena.as:601–619`, `Stats_Maps.as:16` | Map là scene timeline, không phải tilemap được khai báo sẵn |
| `UnitMC` / 1970 | 499 frame, 23 nhãn; 4.876 PlaceObject2 | `UnitMC.as:41`, `:225`, các `frame*` | Chuyển animation phải kèm event và cấu trúc parts |
| `Bg` / 3514 | Xem frame/label cụ thể trong inventory | `Bg.as:5`, `Arena.as:610–619` | Các layer parallax dùng frame label riêng |
| `image_factory_205` / 3118 | Symbol riêng | `MBFZ3_Mar23MERGED__fla/image_factory_205.as:5` | Có visual map tách khỏi collision/marker |

Nhãn `Arena`: `street`, `factory`, `caves`, `canyon`, `forest`, `cavesb`, `cqc`, `frigate`, `construction`, `junkyard`, `temple`, `volcano`, `gorge`.

Nhãn `UnitMC`: `idle`, `spawn`, `run1`, `landrun1`, `runback1`, `landrunback1`, `run2`, `landrun2`, `runback2`, `landrunback2`, `jump`, `fall`, `fallloop`, `land`, `slide`, `duck`, `duckloop`, `duckrun`, `duckrunback`, `getup`, `climbsmall`, `climbbig`, `landhard`.

**Không có nhãn `death` trong UnitMC.** `Unit.as:348–352` gọi `PhysWorld.createCorpse`; `PhysWorld.as:73` tạo `PhysActor`. Đặc tả chết phải dựa vào ragdoll/parts và lực vật lý thay vì tự thêm animation death sprite.

Kiểm tra tag và label hiện tại chưa giải mã từng record placement, matrix, color transform, clipping/filter hoặc các dependency shape. Không được hiểu “có tag” thành “đã khôi phục scene chính xác”. Quy cách binary dựa trên tài liệu gốc [Adobe SWF File Format Specification v19, bản lưu](https://open-flash.github.io/mirrors/swf-spec-19.pdf), các chương display list, control tags và sprites.

## 5. Scene, marker và collision

**Đã xác minh từ code:**

- `Arena.as:634–655` raster `wallMC` thành `BitmapData`, ẩn `wallMC`, raster `imageMC` bằng matrix chứa vị trí rồi thay bằng bitmap.
- `Arena.as:679–796` duyệt instance theo type: `NodeSpawn`, `NodeWaypoint`, `NodeAiAction`, `NodePhysBox`, `NodePickup`, `NodeHoldpoint`, `NodeCtfFlag`; thiết lập waypoint và graph sau khi duyệt.
- `NodeSpawn.as:23` lấy ID/team từ tên instance; `NodeWaypoint.as:29` lấy ID/connectors từ tên instance. Chỉ có tên class hoặc ảnh của marker là chưa đủ; cần giữ tên instance và tọa độ.
- `Movement.as:496` đọc màu/alpha qua `getPixel32`; điều kiện va chạm khác với kiểm tra “pixel có alpha”. `Bullet.as:316`, `:433` dùng mask này với các nhánh riêng; màu trả về được dùng tiếp cho hit effect. Không gộp mask collision thành ảnh trắng đen trước khi phân tích các giá trị.
- `Arena.as:623` thay frame của `wallMC` và vẽ lại mask; pipeline cần thống kê biến thể collision, không chỉ frame đầu.

**Đã xem trực tiếp:**

| File | Quan sát |
|---|---|
| `sprites/DefineSprite_3454_Arena/3.png` | Map Factory cùng nền đỏ collision và nhiều marker spawn/waypoint/capture; 5.024×2.671 px |
| `sprites/DefineSprite_3118_MBFZ3_Mar23MERGED__fla.image_factory_205/1.png` | Hình Factory không có các lớp debug trên; 3.347×1.375 px |
| `sprites/DefineSprite_1970_UnitMC/1.png` | Preview 303×629 px chứa thân và thêm head/arm ở trên; không tương đương render runtime đã apply `UnitMC.EnterFrame()`/ẩn holder |

Chênh lệch kích thước preview không cho phép suy ra tọa độ world hoặc hệ số scale đúng. Cần phục hồi bounds và transform từ scene.

## 6. Tài nguyên có thể dùng lại và phần phải xử lý

| Nguồn | Có thể dùng làm gì | Việc còn thiếu |
|---|---|---|
| PNG/JPG bitmap | Texture hoặc tham chiếu render | Mapping theo symbol, bounds, alpha, cách dùng trong fill |
| SVG shape/morph | Nguồn vector để raster/chuyển đổi offline | Fill rule, gradient, bitmap fill, transform, morph ratio; đối chiếu renderer |
| Sprite frame PNG | Tham chiếu frame và PoC nhỏ | Pivot/trim origin, label range, composition, runtime customization/callback |
| SWF asset library | Nguồn scene graph/timeline/dependency | Extractor chưa được viết; cần đánh giá output render từng mẫu |
| `.as` + `Stats_*` | Logic, dữ liệu balance và sự kiện timeline | Dịch có kiểm chứng, thay API Flash bằng Rust; chưa khẳng định có thể compile lại nguyên trạng |
| MP3/WAV | Nguồn âm thanh gốc | ID/class mapping, cue/reload timing, gain/loop, decode tương thích runtime |
| TTF + text fields | Font và nội dung UI | Không suy ra coverage đầy đủ từ tên font; đo glyph, text bounds, autosize, stroke, kerning |
| `texts/*.txt` | Tra cứu text tĩnh | Không phải toàn bộ localization: string còn có trong `.as`, và text format/position nằm nơi khác |

Không có manifest Rust/atlas/animation/map schema được cấp sẵn. Không có fixture replay, ảnh chụp runtime đã chuẩn hóa hoặc bản game chạy độc lập đã xác minh. Chưa biết renderer runtime hiện đại có tái hiện chính xác filter/morph/font của mọi symbol hay không.

## 7. Rủi ro và đầu việc ưu tiên

1. **P0 — Khôi phục scene:** chứng minh đúng Factory visual, collision, marker, tọa độ và parallax. Nếu thất bại, sửa extractor trước khi viết AI hoặc mở rộng map.
2. **P0 — Nhân vật ghép parts:** chứng minh idle/run/aim/shoot/reload và chuyển sang ragdoll; ghi callback theo đúng frame. Không chọn giải pháp raster toàn bộ tổ hợp loadout vì số tổ hợp lớn và mất khả năng aim.
3. **P0 — Mốc so sánh:** cần một reference runtime có thể thực thi logic `.as` hoặc bản game gốc phù hợp v20.8s; đến lúc đó chỉ có thể xác minh asset/source parity, chưa thể ký gameplay parity end-to-end.
4. **P1 — Content extraction:** đưa balance/map names/mission data ra schema versioned với truy vết class và field, không viết lại thông số bằng trí nhớ.
5. **P1 — UI và âm thanh:** kiểm chứng menu ở 800×600, font và cue; không thiết kế lại giao diện vì mục tiêu là sát bản gốc.

Kế hoạch chuyển đổi, hợp đồng manifest và tiêu chí PoC ở [asset pipeline](04-asset-pipeline.md).
