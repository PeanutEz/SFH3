# Kiến trúc và technical spec Rust

Ngày soạn: 2026-10-29. Trạng thái: thiết kế trước triển khai, chưa có runtime Rust hoặc benchmark.

Ưu tiên đã xác nhận: giữ **gameplay và hình ảnh sát bản gốc**. Phạm vi và thứ tự bàn giao xem [project spec](00-project-spec.md), [gameplay spec](02-gameplay-spec.md), [asset pipeline](04-asset-pipeline.md), [roadmap](05-roadmap.md) và [parity plan](06-validation-and-parity.md).

## 1. Ràng buộc từ dữ liệu gốc

Các đường dẫn bên dưới tính từ gốc repo; số dòng dùng để tra cứu bản dữ liệu đang có.

| Bằng chứng | Hệ quả thiết kế |
| --- | --- |
| `SFH3_datas/scripts/Main.as:10`, `:57-59`: SWF 800×600, 30 FPS, `v20.8s` | Khung hình logic 30 Hz; viewport tham chiếu 800×600. Không đổi sang 60 tick/s rồi dùng nguyên hằng số. |
| `Main.as:176-188`: mỗi `ENTER_FRAME` gọi lớp màn hình hiện tại và sound handler | Tách lifecycle màn hình khỏi mô phỏng trận; giữ thứ tự gọi có chủ ý. |
| `Movement.as:13-37`, `:180-503`: gia tốc/vận tốc theo frame, va chạm lấy pixel | Port controller và mask sampling theo thuật toán gốc; không thay bằng controller rigid body mặc định. |
| `Unit.as:562-729`: mã RGB mặt đất sửa modifiers/damage | Mask cần giữ thông tin ARGB/màu vật liệu, không chỉ một bit solid. |
| `PhysWorld.as:16-20`, `:37-40`, `:59-64`, `:164-176`: Box2D 1/30 s; hệ số 30 pixel/đơn vị | Tách vật lý corpse khỏi controller nhân vật. Chỉ adapter ragdoll đổi pixel ↔ đơn vị vật lý. |
| `Arena.as:623-654`, `:690-737`: rasterize timeline wall/image và tìm node trong display list | Trích placement, instance name, transform, mask và node từ SWF; ảnh map đẹp không đủ để chơi. |
| `Arena.as:831-917`: camera/shake/parallax phụ thuộc frame | Camera logic cũng chạy 30 Hz; render có thể nội suy snapshot, không đổi thuật toán easing. |
| `UnitMC.as:115-119`, `:225-335`, các `frame*`: timeline callback đổi state | Animation event là một phần logic. Không giao reload/spawn/landing cho FPS render. |
| `SD.as:322-355`: `SharedObject`, tùy chọn AGI cloud | Rust cần save local riêng; tương thích save Flash là công việc riêng, chưa có bằng chứng đã nhập được `.sol`. |
| `UT.as:102-110`, `:188-190`; `AI.as` nhiều chỗ: `Math.random()` | Seed Rust giúp lặp lại trong Rust, không tự tạo được cùng chuỗi random với bản gốc. |

`SFH3_datas/scripts/_assets/assets.swf` thực sự có trong dữ liệu. Timeline không được coi là đã mất. Chưa có manifest JSON chuẩn hóa cho Rust; phải trích xuất và kiểm tra theo [source audit](01-source-audit.md). Không mặc định SWF asset bundle là executable game đầy đủ để thu oracle gameplay.

## 2. Giả định lập kế hoạch và quyết định runtime

Giả định tạm: Windows desktop, bàn phím + chuột, offline trước. Đây không phải yêu cầu nền tảng đã được người dùng xác nhận; không dùng nó để loại bỏ khả năng hỗ trợ nền tảng sau này. Không có yêu cầu multiplayer/network trong phạm vi đã biết.

Đề xuất **Bevy cho lớp ứng dụng/render/audio/UI, Rust thuần cho core mô phỏng**. Quyết định ở trạng thái *proposed*, có gate bằng spike. Xem [ADR-0001](adr/0001-runtime-and-port-strategy.md). Không pin phiên bản Rust/Bevy/crate trong tài liệu này: khi bắt đầu implementation, chọn bộ phiên bản ổn định hỗ trợ lẫn nhau, build trên máy đích rồi ghi vào lockfile/toolchain và ADR. M1 có thể đạt gate kỹ thuật trên mẫu bằng source/binary fixtures và cho phép sang M2 trong phạm vi đã kiểm chứng; khi thiếu executable/trace gốc, ADR vẫn `Proposed`, các mục observed parity vẫn pending hoặc `blocked_reference`, không được ghi là đã đạt parity.

| Lựa chọn | Phù hợp | Chi phí/rủi ro trong dự án này |
| --- | --- | --- |
| Bevy shell + core độc lập | Cần nhiều màn hình, atlas, entity hiển thị, audio và công cụ debug | Phải quy định schedule rõ; cập nhật API cần quản lý. ECS không được tự thay đổi thứ tự combat. |
| macroquad + core độc lập | Vòng lặp trực tiếp, 2D batching, công cụ xem asset nhỏ | Phải tự quản nhiều lifecycle/UI/asset orchestration cho toàn game. Có thể là phương án đổi shell nếu spike Bevy thất bại. |
| Custom renderer/window/audio từ nền thấp | Cần kiểm soát pipeline đặc thù mà các engine không đáp ứng | Tăng phần việc ngoài parity gameplay; chỉ cân nhắc khi có lỗi fidelity cụ thể không giải quyết được qua adapter/shader. |

Bevy công bố ECS, sprite sheets/atlas, UI và audio trong [tài liệu chính thức](https://bevy.org/). macroquad công bố 2D batching, immediate UI và hỗ trợ desktop trong [API docs chính thức](https://docs.rs/macroquad/latest/macroquad/). Đây là cơ sở năng lực; đánh giá độ phù hợp trong bảng là quyết định thiết kế, chưa phải kết quả benchmark dự án.

## 3. Cấu trúc module dự kiến

Đây là cấu trúc đề xuất, chưa có các crate/file Rust này:

```text
crates/
  sfh_core/          # world, input command, movement, combat, AI, match, progression
  sfh_data/          # schema, definition IDs, validate/load normalized content
  sfh_app/           # Bevy app, screens, input/audio/render/save adapters
  sfh_tools/         # extract/normalize/validate CLI và xem dữ liệu khi triển khai
assets/derived/     # generated output, không chỉnh tay đè lên nguồn gốc
fixtures/           # captured state/event traces và input dùng kiểm chứng
```

Bắt đầu bằng các ranh giới trên; chỉ tách thêm crate nếu cần dependency/build boundary. Core không import Bevy, GPU, font, đường dẫn save hệ điều hành hoặc `MovieClip`. Dữ liệu định nghĩa immutable sau load; state từng trận và state hồ sơ người chơi tách riêng.

| Module | Đầu vào | Trách nhiệm/đầu ra |
| --- | --- | --- |
| `content` | Map/weapon/class/perk/mission definitions đã validate | Catalog theo ID gốc; lỗi tham chiếu phải báo trước vào trận |
| `simulation` | Catalog + match setup + tick input + random provider | `WorldState`, tick counter và domain events |
| `movement` | Lệnh điều khiển, mask/material, modifiers | Vị trí, vận tốc, grounded/climb/crouch, animation intent |
| `combat` | Aim/fire/reload/switch, stats, projectile states | Damage/death/ammo/projectile/score events |
| `ai` | World snapshot và waypoint/action graph | Cùng kiểu lệnh như người chơi, không sửa transform render |
| `timeline_logic` | Clip ID/label, frame cursor 30 Hz | Gameplay callbacks đã port rõ nghĩa, đúng một lần khi frame thực sự được vào |
| `match` | Setup, score/objectives, tick events | Start/end, respawn, reward request |
| `progression` | Profile + kết quả trận/lệnh menu | Profile mới, inventory/currency/progress transactions |
| `presentation` | Previous/current snapshots + visual events | Display tree/atlas sprites/HUD/audio; không quyết định hit hoặc hết reload |
| `persistence` | Profile DTO đã validate | Save schema có version, ghi file an toàn, tải/migrate |

Sử dụng ID ổn định riêng cho entity gameplay; entity ID của engine chỉ là liên kết hiển thị tạm. Giữ thứ tự spawn/update gốc bằng sequence hoặc ordered vector; không lấy thứ tự iteration hash map/ECS làm luật game.

## 4. Hợp đồng tick và thứ tự mô phỏng

### 4.1 Đồng hồ

- Tick mô phỏng = 1/30 giây; timer gốc tính frame giữ đơn vị integer tick. Vận tốc `9.5` trong `Movement` vẫn là pixel/tick, không phải pixel/s.
- Dùng `f64` trong core cho các giá trị tương ứng ActionScript `Number`, integer/bitmask có conversion chủ ý theo semantics gốc. Đây giảm sai lệch số học, không bảo đảm byte-identical giữa runtime.
- Render/OS input chạy theo frame ứng dụng. Lấy snapshot trước/sau tick; ở chế độ parity xuất đúng snapshot ở ranh giới tick. Nội suy render là tùy chọn riêng và phải tắt được để so hình.
- Camera easing, shake, clip gameplay, cooldown, AI và logical effects có ảnh hưởng gameplay đều dùng tick. Chỉ smoothing thuần trình bày được phép dùng thời gian render.
- Pause ngừng tiến tick trận và timeline logic của trận, UI pause vẫn đáp ứng. Mất focus xóa held input và vào pause theo luật màn hình; không bù toàn bộ thời gian ứng dụng mất focus.
- Khi máy chậm, giới hạn số tick bù mỗi frame ở cấu hình ứng dụng, giữ phần thời gian còn nợ và báo quá tải. Không âm thầm tăng dt hay bỏ gameplay tick. Replay headless tiến tick theo input, không phụ thuộc wall clock.

Bevy có clock fixed và schedule riêng; cần đặt rõ 30 Hz vì default không phải 30 Hz. Thiết kế thu input trước fixed loop và lấy snapshot sau được hỗ trợ bởi [ví dụ chính thức](https://bevy.org/examples-webgpu/movement/physics-in-fixed-timestep/) và [tài liệu Fixed](https://docs.rs/bevy/latest/bevy/prelude/struct.Fixed.html).

### 4.2 Thứ tự

`Game.as:202-463` thể hiện sequence có nghĩa: guard pause → script/map update → arena/camera → ragdoll → killstreaks → HUD → từng unit → pickups → bullets → cleanup → effects → match/radar/water. `AI.EnterFrame` còn phân nhánh người/bot/chết/đóng băng; `UnitEnterFrame` có status/gun/timeline/movement theo thứ tự riêng.

Bản port đầu ưu tiên giữ call graph và unit order gốc. Không gộp mọi movement của toàn bộ unit rồi mới xử lý mọi combat khi chưa chứng minh tương đương. Trong Bevy có thể chạy một ordered core tick system; ECS chịu trách nhiệm presentation. Sau có trace parity mới cân nhắc chia system hoặc song song hóa.

Animation Flash tiến/callback và `ENTER_FRAME` có thứ tự runtime cần đo bằng reference harness; script decompile chỉ cho biết callback tồn tại, chưa đủ chứng minh toàn bộ event ordering của player Flash. Spike/harness phải ghi clip/frame/event/tick ở spawn, shoot, reload, land, death trước khi chốt scheduling đã quan sát. Khi thiếu reference, M2 vẫn dùng scheduling tạm từ source để triển khai và ghi rõ phần chưa chứng minh. Callback được port thành handler Rust theo whitelist; không thực thi AVM/AS trong game Rust.

Domain event mang `tick`, `sequence_in_tick`, `actor_id`, payload cụ thể. Presentation tiêu thụ mỗi event một lần; tick bù nhiều lần không được phát lại event cũ. Phần kết quả trận/reward phải idempotent theo match ID.

## 5. Input và hệ tọa độ

`TickInput` dự kiến gồm tick, controlled unit ID, held action bitmask, danh sách cạnh press/release có thứ tự, pointer trong không gian logic 800×600 và lệnh wheel/switch. Key bindings nằm trong settings, mapping hành động lấy từ gameplay spec.

Input adapter lưu sự kiện kể cả khi frame render không chạy tick. Một cạnh nhấn được consume đúng một lần; không gọi `just_pressed` mỗi tick bù để nhân đôi jump/switch/reload. Nếu cần tương thích phản ứng trực tiếp `KeyDown` gốc, chuyển thành command ở pha đầu tick và ghi pha này trong trace. Pointer ngoài letterbox không thành cú click UI/game giả.

- Core: gốc tọa độ trên trái, +X sang phải, +Y xuống dưới; pixel là đơn vị logic. Pivot nhân vật và offsets lấy từ source/extraction, không gán tâm sprite mặc định.
- Viewport: scale đồng nhất `s = min(window_w/800, window_h/600)`, letterbox căn giữa. Chuyển pointer bằng inverse của viewport transform, rồi inverse của arena/camera transform để ra world aim.
- Bevy shell: thực hiện flip trục Y/chiều góc đúng một lần ở render adapter. Không rải phép đảo dấu vào controller, projectile và asset metadata.
- Transform SWF là affine 2D đầy đủ: translation, scale, rotation/skew, pivot/registration. Không xấp xỉ skew thành rotation nếu ảnh khác reference.
- Lớp hiển thị dùng thứ tự depth/container gốc. Skin/body parts, arm/head aiming, súng và hiệu ứng phải giữ local transforms và attachment points; không bake toàn bộ nhân vật vào sprite tĩnh duy nhất.

Camera trong `Arena` còn quyết định world mouse/aim; replay cần cùng pointer + camera tick state. Không lấy camera đã nội suy hiển thị làm authoritative world aim.

## 6. Collision, combat và vật lý

Giữ mask ARGB CPU đọc độc lập với texture GPU. `Movement.hitTest` kiểm alpha và chuỗi màu theo cách cụ thể; `Unit` đọc thêm RGB để áp vật liệu. Bộ chuyển đổi phải giữ màu nguyên bản, không resize, lọc tuyến tính, premultiply hoặc đổi color space làm lệch byte mask.

Cần fixture cho transparent, black, opaque material colors, rìa antialias, tọa độ âm/lẻ/ngoài bounds để xác minh conversion và hành vi `getPixel32` của reference. Chưa đo thì đánh dấu semantics tương ứng unresolved; không thay bằng quy tắc `alpha > 0`.

Movement custom giữ gia tốc/phanh/nhảy/climb/sliding/surface modifiers và thứ tự resolve trong source. Các vòng while resolve có guard chống treo trên dữ liệu lỗi; guard không được làm khác kết quả fixture hợp lệ. Map mutable wall frame phải đổi mask/material cùng tick với hình tương ứng.

Combat tách các kiểu line/hitscan, projectile, bounce/follow/stick, splash, melee theo class gốc. Broad phase có thể tối ưu sau; narrow phase, thứ tự candidate, headshot/teamkill/armor/modifiers phải theo spec. Muzzle/arm/head anchors cần pose timeline phục vụ logic, không suy ra từ vị trí sprite sau nội suy.

Ragdoll: nguồn dùng Box2D cho corpse; không áp một physics engine mới cho toàn gameplay. Spike so sánh impulse/joint/scale với bản gốc trước chọn backend Rust. Có thể phải port solver/logic tương thích nếu backend khác gây lệch rõ rệt; chưa chốt crate vật lý. Corpse còn được camera theo dõi và bị đạn tác động (`PhysWorld.hitCorpse`), nên không được loại khỏi phép so hình/chuyển động vì gọi là trang trí.

## 7. Asset bridge và data contracts

Pipeline authoritative: source AS + `assets.swf` + media export → extraction có provenance → normalized validated manifest → derived textures/audio/fonts/clip data → runtime. Chi tiết công đoạn và trạng thái metadata ở [asset pipeline](04-asset-pipeline.md).

| Contract dự kiến | Trường tối thiểu / invariant |
| --- | --- |
| `SourceRef` | relative path, SHA-256, symbol ID/class/function/frame nếu có, extractor version; không dùng basename làm ID duy nhất |
| `AssetCatalog` | schema version, source hash, ID ổn định, loại asset, derived path/hash, dependencies; tham chiếu phải resolve |
| `ClipDef` | symbol ID, labels, frame range/index convention, frame placements/depths, local matrices, color transforms, filters/blend/masks, authored events |
| `PoseFrame` | frame index + named attachments/matrices + visible child instances; runtime có thể dùng chung transform cho vẽ và anchors |
| `MapDef` | original map ID, image layers/transforms, dimensions, ARGB mask/frame variants, spawns/team, waypoint graph, action boxes, pickups/objectives, physboxes |
| `WeaponDef` | source ID, behavior enum + numeric params, ammo/cadence/reload info, visual/audio IDs; preserve raw source value bên cạnh normalized value khi chuyển đơn vị |
| `MatchSetup` | map/mode/mod/difficulty, ordered participants/loadouts/teams, scripted extras, rules revision |
| `ProfileSave` | schema version, content revision, profile ID, heroes/items/squad/progress/currency/settings; ID references được validate |
| `ReplayCase` | rules/content revision, initial state/setup, ordered tick input, RNG seed hoặc recorded random tape, expected state/events/captures |

Đây là hợp đồng thiết kế, chưa phải JSON schema đã triển khai. Chọn JSON cho manifest dễ review trước; binary packing chỉ khi có số đo load/memory chứng minh cần thiết. Không parse AS bằng vài regex rồi coi toàn bộ stats là đúng: initializer có hàm/formula/override phải kiểm chứng bằng extractor/harness hoặc chuyển tay có traceability.

Hình ảnh sát bản gốc đòi hỏi cả: pivots, timeline durations/labels, nested placement, color transform, clipping/mask, filter/blend, font metrics/layout, dynamic skins và paint/effects. Atlas phải có trim offset/padding/pivot để crop không làm trôi attachment. Baked frames dùng cho lớp tĩnh/hiệu ứng phù hợp; bộ phận nhân vật đổi skin/aim ưu tiên pose + parts hoặc bake có giới hạn được kiểm chứng. Không mặc định sprite sheet đủ thay mọi timeline.

Font extraction/runtime rendering cần so line breaks, baseline, kerning và text boxes; không tự đổi sang font hệ thống. Audio mapping lấy class/symbol/path, kiểm codec và loop points trên runtime đã chọn; transcode derived nếu cần, giữ file gốc.

## 8. Save, progression và randomness

Profile persistence dự kiến dùng dữ liệu typed có version, serialize JSON và migration có fixture. Lưu vào thư mục dữ liệu người dùng bằng adapter OS; đường dẫn chính xác chốt ở implementation. Quy trình: validate DTO → ghi temp cùng thư mục → flush/close → thay thế file theo cơ chế hỗ trợ trên Windows → giữ backup hợp lệ. Thử lỗi ghi/tệp hỏng và khôi phục, không khởi tạo new game đè lên save hỏng ngay.

Giữ ID gốc cho gun/class/perk/mission. Không serialize toàn bộ ECS scene làm save profile. Save tại mốc commit menu/kết quả trận theo luật source; không tự phục hồi trận giữa tick nếu spec chưa yêu cầu. Nhập `.sol`/AGI cloud, nếu cần, sẽ có adapter riêng và mẫu file thực để test; hiện chưa có cam kết tương thích.

Inject clock cho daily/date-dependent rules để test đúng UTC logic gốc (`SD.saveDaily`). Giữ gameplay random provider có thể seed hoặc nạp recorded random tape. Để so với bản gốc có `Math.random`, cần capture kết quả/call order hoặc cô lập scenario không ngẫu nhiên. Việc dùng seed trong Rust **không** chứng minh cả trận trùng ngẫu nhiên với Flash. Giữ thứ tự RNG calls trong pha port parity; chỉ tách luồng RNG cosmetics sau khi đánh giá ảnh hưởng.

## 9. Gate chấp nhận kỹ thuật trước triển khai rộng

Các gate được phân theo roadmap: M1 chứng minh mẫu/engine bridge; M2–M4 chứng minh core và slice; M5 mở rộng nội dung. M1 không yêu cầu dựng toàn gameplay/ragdoll trước khi có core. Nếu chưa có reference chạy được, báo riêng kết quả kỹ thuật `source_verified` và observed parity chưa kiểm chứng; chỉ được tiếp tục trong phạm vi engineering đã xác minh, không đổi pending thành pass.

1. **Asset bridge spike**: load một map thực với mask/material/nodes, một nhân vật có skin/súng/aim, một effect, font và audio từ dữ liệu gốc. So pose/offset/layer/font/collision với reference; không dùng placeholder để tuyên bố asset pipeline đạt.
2. **Runtime spike**: Bevy build/run trên Windows, viewport/input, fixed30 và render snapshot hoạt động; ghi toolchain/dependency lock. Đo thời gian tick/render, memory và loading trên máy tham chiếu được ghi cấu hình, chưa đặt lời hứa FPS cho mọi máy.
3. **Scheduling/semantic spike**: ở M1 xác minh callback/frame mapping bằng AS3 + SWF và fixture mẫu; capture callback animation/`ENTER_FRAME` và đo mask sample semantics qua reference khi có. Thiếu reference không chặn M2 port core nhưng phải giữ mục runtime ordering/sampling chưa quan sát là pending; không tuyên bố full content đạt parity khi reload/spawn timing hoặc material semantics còn mơ hồ.
4. **Vertical slice**: M3 có corpse/ragdoll tối thiểu cần cho death/camera của slice và M4 kiểm hình/chuyển động tương ứng; M5 mở rộng physics/maps/props. Scenario movement/combat/reload/death/respawn/map objectives đủ kiểm chứng; ít nhất hai cấu hình render FPS cho cùng input Rust cho state/events giống nhau trên cùng build.
5. **Parity review**: kết quả ghi ở [validation plan](06-validation-and-parity.md), mỗi sai khác có evidence và quyết định rõ. Gameplay và hình ảnh đều là gate; không coi UI mới đẹp hơn là đáp ứng clone sát gốc.

Không bảo đảm determinism đa nền tảng/phiên bản compiler chỉ nhờ fixed tick. Có thể yêu cầu trace ổn định trên một build trước; bit-exact liên runtime là mục tiêu riêng cần bằng chứng. Hiện chưa có executable oracle/recorded trace gameplay được xác nhận, nên các gate so gốc chưa được coi là đạt.

## 10. Những việc cần chốt qua bằng chứng

- Khả năng chạy bản game gốc/reference harness; `assets.swf` là nguồn timeline quan trọng nhưng không tự đủ chứng minh gameplay chạy hoàn chỉnh.
- Tất cả script frame/nested timelines và thứ tự callbacks có ảnh hưởng gameplay.
- Map mask/material exact rasterization, font/filter/blend parity; extract metadata từ SWF và render so sánh.
- Backend ragdoll đáp ứng fidelity; bộ toolchain/engine version sau spike; máy tham chiếu cho performance.
- Người dùng có cần nhập save gốc, đóng gói các OS khác, điều khiển gamepad hoặc đổi resolution ngoài viewport gốc không. Các mục này không chặn soạn docs; không tự đưa vào MVP hiện tại.



