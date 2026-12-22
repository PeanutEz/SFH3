# ADR-0001: Rust core độc lập, runtime Bevy qua gate kiểm chứng

- Ngày: 2026-10-29.
- Trạng thái: **Proposed — chờ spike**, chưa có game Rust được triển khai.
- Phạm vi: hướng viết lại Strike Force Heroes 3 từ dữ liệu hiện có.
- Yêu cầu đã xác nhận: gameplay và hình ảnh sát bản gốc.
- Giả định lập kế hoạch: Windows desktop, offline, bàn phím + chuột trước; chưa phải lựa chọn nền tảng do người dùng chốt.

## Bối cảnh

Nguồn có ActionScript và bundle `SFH3_datas/scripts/_assets/assets.swf`; không chỉ có ảnh xuất rời. `Main.as:10` đặt 800×600 ở 30 FPS. `Movement.as:496-503` dùng pixel-mask collision; `Unit.as:562-729` đọc màu surface để đổi movement/damage. `PhysWorld.as` dùng Box2D 1/30 s cho corpse/ragdoll; không phải controller nhân vật sống.

`UnitMC` dựa nested MovieClip, labels và frame callbacks; callback còn đổi trạng thái spawn/reload/rotation. `Arena` đọc placements/names của node timeline, rasterize wall và cập nhật camera theo frame. Do đó chọn engine không giải quyết trực tiếp việc khôi phục Flash semantics. Vấn đề chính là content bridge, thứ tự tick và visual fidelity, không phải khả năng vẽ một sprite.

Dữ liệu raw giữ lại làm tham chiếu; hiện chưa có gameplay oracle/trace đầy đủ đã xác nhận. Không thể kết luận tương đương chỉ từ code decompile.

## Các phương án

| Phương án | Điểm mạnh theo nhu cầu dự án | Chi phí chấp nhận / lý do chưa chọn |
| --- | --- | --- |
| **Bevy shell + Rust core độc lập** | Có hệ thống ECS, render 2D/atlas, UI/audio; core có thể headless và so trace | Quản lý schedule, build và thay đổi API; custom timeline/render adapter vẫn phải tự làm. Đề xuất ưu tiên, cần spike. |
| **macroquad + Rust core độc lập** | Loop trực tiếp, 2D batching và UI tích hợp; thuận tiện port tuần tự | Tự quản nhiều lifecycle/UI/data binding cho toàn game; vẫn cần toàn bộ content bridge. Phương án dự phòng nếu Bevy không đáp ứng spike. |
| **Custom stack từ window/GPU/audio** | Kiểm soát sâu toàn pipeline | Thêm nhiều hạ tầng không tạo trực tiếp gameplay parity; chỉ chọn khi đã chứng minh engine adapter không đáp ứng một yêu cầu cụ thể. |
| **Tự host Flash/AVM trong ứng dụng** | Có thể hỗ trợ nghiên cứu/reference | Không hoàn thành yêu cầu viết lại gameplay bằng Rust; chỉ có thể là công cụ oracle ngoài runtime port. |

Cơ sở tính năng engine lấy từ [Bevy chính thức](https://bevy.org/) và [macroquad chính thức](https://docs.rs/macroquad/latest/macroquad/) ngày tra cứu 2026-10-29. Bảng là đánh giá kiến trúc dự án, không phải benchmark so sánh đã đo.

## Quyết định đề xuất

1. Viết gameplay core bằng Rust thuần, không phụ thuộc ECS/render/window. Core nhận typed definitions, tick commands, random provider và xuất state/events/snapshot.
2. Dùng Bevy làm shell đầu tiên cho màn hình, input, render, audio và debug. Một ordered core tick system được chấp nhận ở bản đầu; chưa chia combat thành các ECS systems song song.
3. Logic giữ **30 tick/s**, đơn vị pixel/tick và `f64` tương ứng `Number`; khung logic 800×600. Render độc lập; có chế độ parity không nội suy và cơ chế letterbox/inverse pointer transform.
4. Port custom movement/mask/material từ source, không thay bằng character controller physics engine mặc định. Ragdoll có adapter riêng; backend cụ thể chỉ chốt sau so sánh fidelity.
5. Trích metadata SWF và AS thành manifest/clip/pose/map definitions có provenance. Giữ pivots, nested affine transforms, depth, labels/durations, frame events, color/filter/blend/mask và font metrics khi cần cho hình ảnh sát gốc. Timeline đang có trong SWF, chưa có nghĩa đã được normalize/validate cho Rust.
6. Tách timeline **logic** 30 Hz khỏi render: event đổi gameplay không dựa render FPS. Giữ camera logic/easing gốc 30 Hz; chỉ presentation interpolation được phép chạy giữa tick.
7. Save profile dùng typed DTO có schema version và ghi file local an toàn. Không serialize ECS trực tiếp. Nhập save Flash/cloud chưa nằm trong cam kết của ADR này.
8. Không chốt phiên bản Rust/engine/crate trước spike build thực tế. Sau gate kỹ thuật M1, ghi toolchain/lockfile và bằng chứng đo. M1 có thể đạt trên mẫu bằng source/binary fixtures để tiếp tục M2 với hướng Bevy có điều kiện. Nếu chưa có reference chạy được cho các mục parity, ADR vẫn `Proposed`, giữ blocker/pending tương ứng; chỉ đổi `Accepted` khi đủ gate bên dưới. Không cần hoàn thành toàn bộ controller/combat/ragdoll ở M1.

Chi tiết module, input, sequence, dữ liệu và validation ở [technical spec](../03-rust-architecture.md).

## Trade-offs được chấp nhận

- Ưu tiên giữ thuật toán, update order và presentation gốc hơn việc thiết kế lại theo idiom ECS ngay từ đầu. Chấp nhận một số mã tuần tự để có thể so trace và tránh thay đổi luật vô ý.
- Cần tự xây bridge Flash → derived assets; engine không có trách nhiệm chạy `MovieClip` gốc. Không viết AVM tổng quát trong runtime port.
- Sử dụng `f64` và thứ tự ổn định hỗ trợ giảm sai lệch, không hứa determinism byte-exact liên runtime/OS. Source dùng `Math.random()`; seed Rust không có nghĩa cùng random với Flash.
- Baked atlas phù hợp cho lớp tĩnh hoặc effect đã kiểm chứng; nhân vật có skin/súng/aim cần giữ parts/attachments hoặc phương án bake có kiểm soát. Chấp nhận chi phí công cụ để bảo toàn hình ảnh.
- Chưa tối ưu đa luồng/binary pack; chỉ làm khi có số đo, giữ baseline parity có thể chạy lại.

## Gate đổi Proposed → Accepted

- Bevy build/run được trên Windows đích; ghi rõ toolchain và dependencies đã khóa.
- Một map thật có layer + exact mask/material + nodes được nạp; một UnitMC có skin/súng/aim và frame callbacks chạy đúng; có một effect, text và audio sample thật.
- Ghi capture/reference cho transform/layer/font/clip duration và callback order. Nếu oracle gốc chưa chạy được, báo gate tương ứng **chưa đạt**, không đổi status bằng suy đoán.
- Ở M1, input/event mẫu 30 Hz trên hai tốc độ render chứng minh bridge không mất/lặp cạnh khi có 0 hoặc nhiều fixed ticks/frame; không đòi toàn combat trước khi bắt đầu M2. Ở M2–M4, cùng Rust input/setup/random tape phải cho cùng gameplay state/events theo tick trên cùng build ở hai tốc độ render.
- Giữ số liệu load time, tick/render time và memory trên máy tham chiếu; chốt mục tiêu hiệu năng trong validation plan sau đo. Kết quả engineering M1 được báo riêng với mức evidence; hình ảnh/gameplay observed parity vẫn theo gate tương ứng M2–M4 và full content ở M5–M7.

## Hệ quả và biện pháp

- Core có thể chạy headless/replay và thay shell mà không port lại luật game; chi phí là phải thiết kế snapshot/event/data boundaries rõ ràng.
- Visual differences như font, color transform và filters phải được ghi nhận cụ thể. Có thể cần shader/offline rasterization; không tự thay art hoặc bỏ effect để tuyên bố hoàn tất.
- Pixel mask chứa semantics vật liệu; importer bắt buộc kiểm màu/alpha/sample rules. Không lấy GPU texture đã đổi color space làm dữ liệu collision.
- Ragdoll/camera có thể lệch ngay cả khi nhân vật sống đúng; có scenario kiểm riêng. M3 cần corpse/ragdoll tối thiểu của slice và M4 kiểm fidelity death/camera; M5 mở rộng backend/constraints/maps/props theo content. Nếu backend Rust mới không đạt, đánh giá port phần solver/constraints tương thích thay vì giảm tiêu chí.
- Các dịch vụ Flash cũ được tách khỏi gameplay core; phạm vi offline không đòi dựng lại analytics/sponsor integration.

## Khi cần xem lại

- Spike cho thấy Bevy không đáp ứng transform/mask/blend/font fidelity hoặc tài nguyên máy đích dù đã thử adapter hợp lý.
- Ngân sách/thời gian nhóm chỉ phù hợp một prototype nhỏ; khi đó cân nhắc macroquad nhưng giữ core/data contracts.
- Người dùng xác nhận web/mobile/gamepad hoặc yêu cầu import save gốc; cần thêm ADR cho ràng buộc mới.
- Bằng chứng runtime gốc bác bỏ giả định scheduling/rounding/coordinate hiện tại; cập nhật semantics trước mở rộng content.
- Có thay đổi fidelity được người dùng yêu cầu rõ ràng; không tự đổi clone thành redesign.

