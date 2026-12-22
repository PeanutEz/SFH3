# Đối chiếu và triển khai nguồn SFH3_datas — 2026-10-31

Đợt này dùng ba subagent độc lập cho SlotMachine, cinematic và pipeline asset;
nhánh tích hợp thực hiện squad-code, input, save, kiểm tra và đóng gói.
Không sửa tài nguyên trong `SFH3_datas`.

## Phạm vi quét

Inventory đọc/hash 18.595 file, 619.428.761 byte và khớp baseline bảo toàn
nguồn. Đọc cấu trúc 524 ActionScript và đồ thị 4.065 định nghĩa SWF. Kiểm tra
3.068 SVG (3.019 shape + 49 morphshape), 47 image reference nhúng và header
14.259 raster (14.246 PNG, 13 JPEG). Bộ đọc fill-style SWF phát hiện 42 shape
có bitmap fill, liên kết đủ 35 bitmap nguồn, kể cả fill vô hình không xuất hiện
trong SVG. Đây là kiểm kê cấu trúc và dependency; không phải chứng nhận mọi
nhánh ActionScript đã chạy tương đương trong Rust.

JSON chi tiết: `artifacts/source-coverage-current.json`. Đối chiếu giới hạn
của phép quét: `artifacts/asset-rendering-parity-audit.md`.

## Những phần đã nối vào game

| Nhánh nguồn | Triển khai |
| --- | --- |
| SD.createSquadCode/readSquadCode | Mã `SFH3[...]`, 23 trường/lính, checksum, escape `!` thay `<`, đội 1–5 người, class/súng/perk/mod/ngoại hình. Copy ở Deploy, paste bằng click/Ctrl+V ở Custom; mã lỗi chặn deploy. Squad nhập chỉ là cấu hình đối thủ, không thêm hero/item vào save. |
| MatchSettings squad-code | Opponent thực đi vào roster/config/world, có tên `EnemySquad N`. Không đưa độ khó hoặc jitter của bot tự sinh vào đối thủ đã nhập; campaign/daily giữ roster riêng. |
| SlotMachine/Menu/GetItem | Giá, phân bố kết quả, stop reel, thời điểm kết thúc và phần thưởng lấy từ nguồn. Trạng thái trả tiền/quay/nhận hoặc bán vật phẩm được lưu bằng transaction; restart không mất lượt đã trả tiền hoặc trả thưởng lặp. UI dùng asset máy/reel/icon nguồn. |
| Cutscene/CutsceneBg/CreditsMC | Intro, ending khi thắng nhiệm vụ cuối, credits cuộn đủ 1.821 frame; camera/fade/timing/callback âm thanh nguồn. Scanner/turret/blood/muzzle dùng timeline lồng gốc. Input nền và nhạc thường nhường cho cinematic. Trang Credits tĩnh trong menu vẫn giữ riêng. |
| Bitmap-fill ColorTransform | Phép đổi màu/alpha áp dụng vào pixel ảnh nhúng và bitmap trực tiếp. Tái sinh UI/cinematic và texture Stun Baton liên quan. |
| Metadata filter | Giải mã trường của shadow/blur/glow/bevel để audit rõ giá trị, giữ raw bytes. Việc giải mã không được ghi nhận thành hỗ trợ render tương đương Flash. |

Save version 4 bảo toàn trạng thái SlotMachine; save phiên bản 1–3 được migrate.
Bản cũ không hiểu version 4 sẽ từ chối ghi để tránh làm mất lượt quay đã trả tiền.

Chi tiết từng nhánh: `artifacts/slot-machine-parity-audit.md`,
`artifacts/cinematics-parity-audit.md`, `artifacts/asset-rendering-parity-audit.md`.

## Kiểm tra và bản chạy

Các lệnh kiểm tra dùng trên bản tích hợp:

Kết quả: **242 Rust tests (148 app + 94 core)**, **75 Python tests** và
**26.997 asset checks** đạt; kiểm tra bảo toàn nguồn xác nhận đủ 18.595 file.

```powershell
. ./tools/enter-msvc.ps1
cargo test --workspace --locked
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/source-parity-asset-validation.json
python tools/source_integrity.py
```

Log tổng hợp và ảnh native mang tiền tố `artifacts/source-parity-`,
`artifacts/parity-` và `artifacts/cinematic-native-`. Các capture dùng profile
fixture riêng. Bản đóng gói mới nằm trong `artifacts/packages/`, kèm báo cáo
kiểm tra của đúng đợt build; package cũ không tự nhận source hoặc asset mới.

Bản giao: `artifacts/packages/SFH3-Rust-20261031-015457/SFH3-Rust.exe`.
Đã chạy executable trong chính thư mục package, tự tìm asset cạnh executable,
vào mô phỏng và chụp `artifacts/parity-portable.png`; exit 0, stderr rỗng.
SHA256 executable đóng gói khớp binary vừa build. Kiểm tra này xác nhận khả
năng mở/tải asset, không phải chứng nhận hoàn thành trận hay parity Flash.

## Điều kiện chưa đạt để công bố 100%

Chưa có đối chiếu frame/pixel/audio với executable Flash. Full source inventory,
asset validation và test Rust/Python không đủ để công bố runtime parity 100%.

Những khoảng trống còn được xác định: renderer filter/blend/lighting đầy đủ,
publisher startup movies và title transition động,
moving map scenery/timeline tổng quát, Box2D/contact/joint và hit-test gốc,
gore/graphics preference đầy đủ, semantics của mọi nhánh script nhiệm vụ và
AI nguồn. Các giới hạn chi tiết trong `docs/07-implementation-status.md` vẫn áp
dụng trừ những mục đã được cập nhật ở đầu báo cáo đó. Voice API có trong source
nhưng chưa xác định được payload thoại nhiệm vụ để phát; không tạo nội dung
thay thế để đánh dấu hoàn thành.

Squad-code cố ý giữ tính mất dữ liệu của định dạng gốc: không mang tên, trait,
readiness hay bit upgrade súng. Armor perk từ jackpot không có `iTypeArmor`
được ép về chỉ số 0 khi export như tham số `int` của ActionScript.
