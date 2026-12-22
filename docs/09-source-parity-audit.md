# Quét toàn bộ SFH3_datas và đối chiếu nơi sử dụng

Ngày kiểm tra: 2026-10-30. Công cụ tái lập: `tools/audit_source_coverage.py`; kết quả đầy đủ: `artifacts/source-coverage.json`.

## Phạm vi đã thực hiện

Đã đọc và SHA256 toàn bộ **18.595 file, 619.428.761 byte** trong `SFH3_datas`. Hash khớp manifest bảo toàn nguồn hiện có. Không sửa tài nguyên gốc. Đã đọc văn bản **524 file ActionScript**, liệt kê class, method, dòng method, Embed, tham chiếu class và dấu vết tham chiếu trong converter. Đã giải mã **4.065 định nghĩa SWF**, mọi PlaceObject2/3 trong 424 sprite và hình ở tất cả trạng thái button; duyệt đệ quy các symbol được catalog khai báo.

Đây là quét cấu trúc toàn bộ và đọc sâu các nhánh được nêu bên dưới. Không có tuyên bố rằng 524 script đã được kiểm chứng tương đương từng nhánh với Rust. Chưa chạy executable Flash để đối chiếu timing/pixel hoặc trace toàn bộ tải tài nguyên trong game.

| Thư mục gốc | Số file | Nội dung |
|---|---:|---|
| `fonts` | 18 | TTF |
| `frames` | 25 | Ảnh frame stage |
| `images` | 35 | Bitmap PNG/JPG |
| `morphshapes` | 49 | SVG có biến hình/animate |
| `scripts` | 646 | 524 AS, 121 MP3, 1 assets.swf |
| `shapes` | 3.019 | Vector SVG |
| `sounds` | 122 | 121 MP3, 1 WAV |
| `sprites` | 14.199 | Frame PNG của sprite |
| `symbolClass` | 1 | Liên kết ID → class |
| `texts` | 481 | Nội dung text nguồn |

Phân nhóm script theo quy tắc tự động: 69 game/display logic; 9 bảng dữ liệu/rules; 55 script timeline sinh tự động; 135 wrapper âm thanh; 57 wrapper display; 93 dependency Box2D; 106 dependency UI/thư viện. Một script chưa có mapping không đồng nghĩa thiếu tính năng: có thể là wrapper, thư viện Flash được thay bằng Bevy, hoặc hàm đã chia sang nhiều module Rust.

## Đọc kết quả đúng cách

Mỗi file có `path/bytes/sha256`; mỗi script có methods và source-class references. `converter_literal_evidence` ghi **dòng tham chiếu văn bản**, kể cả comment, không phải chứng minh converter đã chạy. `reviewed_group_runtime_candidates` chỉ vị trí Rust cần đối chiếu ở mức nhóm chức năng; không chứng nhận toàn bộ script đã port.

Mỗi symbol có loại, class, Embed script, file SVG nguồn nếu có, cha/con của mọi timeline, catalog khai báo trực tiếp và catalog có thể đi tới qua đồ thị. Các nhóm catalog bao gồm maps, missions, gameplay/menu actor, weapons, pickup, UI, effects, ambient, objectives/radar, ragdoll, perk, music/sounds và actor dự phòng. Mối liên kết chi tiết nhóm nằm trong `docs/08-asset-source-mapping.md`.

**Đi tới qua đồ thị không có nghĩa đang hiển thị trong game.** Ví dụ catalog UI khai báo Menu2913 nên cả hình của SlotMachine2742 cũng đi tới được, trong khi logic trả tiền/quay/thưởng chưa được port. Vì vậy không lấy số symbol/file đã có trong catalog để công bố tỷ lệ hoàn thiện. `unresolved_sprite_placement_ids=[]` chỉ xác nhận mọi ID được sprite/button đặt đều có định nghĩa SWF, không xác nhận renderer đã vẽ chúng.

Đồ thị tập hợp tất cả frame để tìm phụ thuộc; không mô phỏng frame callback, điều kiện visibility, lựa chọn ngoại hình, bitmap-fill, liên kết font hay sự kiện ActionScript. Placement ratio/filter/blend được lưu riêng để biết chỗ cần renderer hỗ trợ.

## Khoảng trống shapes được xác định cụ thể

Bản nguồn chứa 3.019 shape thường và **49 morphshape**. Trước lượt sửa này, `Scene.leaf` trong `tools/prepare_assets.py` chỉ tìm `shapes/{id}.svg`; khi gặp morphshape thì trả group rỗng với cảnh báo missing shape. `swf_extract.placement` có đọc `ratio` nhưng renderer chưa sử dụng. Đây là lỗi triển khai cụ thể, khác với thiếu tài nguyên trong bộ export.

**Đã sửa converter trong cùng lượt:** `Scene.leaf` chọn `morphshapes/` cho SWF46/84, `freeze_morph` nội suy theo ratio0…65535, `UIScene` truyền ratio của placement và bounds giữ cả hai endpoint. `tools/tests/test_morph_shapes.py` kiểm tra corpus nguồn. Các consumer cần tái sinh là effects/BH atlases, UI plates/icons/level-up và background map có LampSwing. Trạng thái tái sinh/bằng chứng native nằm trong báo cáo giao bản hiện tại. Moving scenery vẫn giữ một pose tĩnh; chưa có trình thực thi morph/timeline tổng quát trong game.

| Hình/hiệu ứng nguồn | Symbol cha | Morph bị ảnh hưởng |
|---|---|---|
| `BH.laserhit`, frame23 | 4027 | 4023, 4024, 4025 |
| `BH.useStreak`, frame39 | 4111 | 4101, 4102, 4103, 4104, 4106, 4108, 4110 |
| `BH.fire/fireRed`, frame52/53 | 4153 | 4148, 4149, 4150 |
| `BH.ember`, frame54 | 3909 | 3907 |
| `BH.gas_small`, frame59 | 4171 | 4168, 4169 |
| `LampSwing`, tại Canyon/Gorge của Arena3454 | 3224 | 3215–3222 |
| `LevelUpanimation` | 2102 | 2098, 2100 |
| HUD start/end và các frame trung gian | 3715 | 3700, 3703, 3704, 3705, 3709, 3713 |
| Splash/logo/credits | 232, 2930, 2934, 2948, 3806 | Phần còn lại trong JSON |

Việc vẽ lại atlas lấy ratio của đúng placement/frame và nội suy đường nét/màu/transform của export; không thay bằng hình tự tạo hoặc sao chép tùy ý sang `shapes`. Vẫn cần đối chiếu với Flash cho animation và filter/blend ngoài phạm vi nội suy này.

## Tính năng và hành vi cần tiếp tục đối chiếu

| Ưu tiên | Tính năng | Bằng chứng source | Nơi Rust liên quan / giới hạn |
|---|---|---|---|
| P1 | SlotMachine đầy đủ | `Menu.as:1293,1722,2409`; `SlotMachine.as:153–351` | Store chỉ có trang trí đèn và mua offer. Source có giá cong theo level, quay, dừng reel tick30/35/40, chờ thưởng tick100/150, tiền/item/rarity/readiness; cần transaction/save chống trả thưởng lặp. |
| P1 | Custom đấu squad-code | `Menu.as:838,1032,2060,2213`; `SD.as:603–795` | `custom_runtime.rs`, `profile.rs`. Source encode đủ đội, checksum, import squad và copy code; hiện chưa có flow tương đương. |
| P1 | Intro/cutscene/credits | `Main.as:159`; `Cutscene.as:54–157` | `frontend.rs`, `main.rs`. Source có camera easing0.01, fade, thời lượng từng frame, skip sau45tick, chuyển scene/credits. Không được coi 60 mission preset là đầy đủ chuỗi script. |
| P1 | Filter/blend/lighting | `Arena.as:681–804`; `Water.as:24,167–168`; SWF filter kinds0/1/2/3/6 | `prepare_assets.py`, `swf_extract.py`, rendering app. ColorMatrix có hỗ trợ; glow/blur/shadow/bevel và mọi blend chưa đạt parity. Ambient đã có runtime; không kết luận thiếu chỉ từ metadata cũ. |
| P2 | Corpse/physics | `PhysActor.as:221–246`; `PhysWorld.as` | `ragdoll.rs` dùng solver cục bộ với descriptor nguồn; khác Box2D gốc, cần so sánh frame/contact/joint thay vì chỉ đếm parts. |
| P2 | Voice/thoại theo script | `Hud.as:567,615`; `SH.as:88` | API nguồn có voice nhưng chưa thấy payload khác null từ mission export. Không tự tạo thoại thay thế để đánh dấu đã đủ tính năng. |

`reviewed_feature_gaps` trong JSON ghi dòng và đoạn code nguồn của các mục trên. Va chạm đồng đội và UI easing/scroll đang được xử lý ở hai nhánh khác; xem `artifacts/combat-parity-audit.md`, `artifacts/ui-parity-audit.md` khi bàn giao. `Hud.as`/`Score.as` được bổ sung mapping sang `killfeed.rs` và metadata killfeed core trong lượt này. Báo cáo này không tự xác nhận test của hai nhánh đó.

Metadata map trước lượt này còn chuỗi lịch sử “no original particles” dù `ambient.rs` đã thực thi emitter. Đã sửa `prepare_maps.py` và tái sinh13 map để phân biệt cảnh tĩnh/lighting còn thiếu với ambient runtime đã có. Thư viện Water có API không chứng minh13 map trích hiện tại có placement nước hoạt động.

## Tái lập

```powershell
python tools/audit_source_coverage.py --report artifacts/source-coverage.json
python -m unittest tools.tests.test_source_coverage -v
python -m unittest tools.tests.test_morph_shapes -v
python tools/source_integrity.py
```

Audit không cần Flash, mạng hay package Python bổ sung. Test bảo vệ duyệt đồ thị có chu trình, phụ thuộc button ở nhiều trạng thái, nhận ID symbol có kiểu số đúng, phân biệt token class và phân nhóm dependency. Mỗi lần chạy sẽ SHA256 lại toàn bộ file nguồn và so với baseline; report có timestamp riêng.
