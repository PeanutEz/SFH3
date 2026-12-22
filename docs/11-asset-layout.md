# Cấu trúc asset theo bản gốc SFH3_datas

Đợt sắp xếp ngày 2026-10-31 chia output chuyển đổi trong `assets/derived/`
theo các nhóm thư mục của bản export `SFH3_datas/`. Game và bộ chuyển đổi
cùng dùng đường dẫn mới. Dữ liệu nguồn `SFH3_datas/` được giữ nguyên.

## Phân biệt nguồn và output

`SFH3_datas/` chứa dữ liệu export Flash: `fonts`, `frames`, `images`,
`morphshapes`, `movies`, `scripts`, `shapes`, `sounds`, `sprites`,
`symbolClass`, `texts`. Trong đó `scripts` có ActionScript cùng tài nguyên
nhúng, `sprites` có frame theo symbol, còn `symbolClass/symbols.csv` là
bảng liên kết tên class với symbol.

`assets/derived/` chứa tài nguyên đã chuyển đổi để runtime Rust sử dụng.
Các tên file mô tả như `character_atlas.png`, `ui_heroes.png` được giữ lại:
nhiều file ghép nhiều symbol hoặc biểu diễn biến thể trang phục, nên không
đổi tên chúng thành ID symbol nguồn. Metadata vẫn giữ `source_symbol`,
`source_frame`, hash và đường dẫn nguồn khi catalog tương ứng có thông tin đó.

JSON runtime được đặt trong `assets/derived/scripts/`. Đây là metadata cho
Rust; tên thư mục không có nghĩa các file JSON là ActionScript hay runtime
đã thực thi toàn bộ script gốc. Thư mục `symbolClass` dành cho bảng liên kết
asset. Các nhóm không có output tương ứng không được bổ sung tài nguyên giả.

## Các thư mục output

| Thư mục trong `assets/derived/` | Nội dung |
| --- | --- |
| `fonts/` | Font TTF/OTF nguồn dùng trong runtime. |
| `frames/` | Plate toàn màn hình `ui_heroes`, `ui_title`, HUD, pause, menu và overlay hướng dẫn. |
| `images/` | Art tĩnh: icon, portrait, preview map, ảnh nền và visual/mask map. |
| `sprites/` | Atlas, body/head/tay, part nhân vật, effect/objective/ragdoll; các frame Store, SlotMachine, credit và weapon native/holster. |
| `shapes/` | SVG trung gian tạo từ vector nguồn, chủ yếu các lớp map. |
| `sounds/` | Âm thanh hiệu ứng, reload, shot và nhạc. |
| `scripts/` | Catalog JSON runtime, metadata chuyển đổi, cache và báo cáo đi kèm output. |
| `symbolClass/` | `asset-layout.json`: bảng tra đường dẫn cũ → đường dẫn mới. |
| `texts/` | `README.md` mô tả cấu trúc output. |
| `morphshapes/`, `movies/` | Giữ nhóm thư mục theo nguồn; hiện chưa có payload chuyển đổi riêng. |

Các PNG khác nhau về vai trò được tách theo quy tắc trong
`tools/asset_layout.py`: plate màn hình có danh sách ID rõ ràng; tên atlas,
part và chuỗi animation vào `sprites`; PNG tĩnh còn lại vào `images`.
Không áp dụng quy tắc này lên thư mục nguồn.

## Chuyển output cũ và tra asset

Chạy từ thư mục gốc dự án:

```powershell
python tools/asset_layout.py
python tools/asset_layout.py --check
```

Lệnh đầu di chuyển output phẳng hiện có, cập nhật reference lồng trong JSON,
tính lại hash manifest map và tạo bảng tra. Lệnh `--check` chỉ đọc để phát
hiện file còn nằm ở root, reference phẳng, đường dẫn thiếu hoặc không an toàn.
Có thể chạy lại lệnh di chuyển trên output đã sắp xếp.

Để tìm file từ tên cũ, tra trường `paths` của
`assets/derived/symbolClass/asset-layout.json`. Ví dụ:

```text
derived/ui_heroes.png       → derived/frames/ui_heroes.png
derived/character_atlas.png → derived/sprites/character_atlas.png
derived/factory_visual.png  → derived/images/factory_visual.png
derived/maps.json           → derived/scripts/maps.json
derived/font.ttf            → derived/fonts/font.ttf
```

Không tạo bản sao alias ở root. Bộ đóng gói sao chép cây thư mục mới; các
package đã xuất trước đợt chuyển này giữ nguyên dữ liệu của lần đóng gói đó.
Muốn giao bản chạy với cấu trúc mới, tạo package mới bằng `./package.ps1`.

## Viết đường dẫn trong pipeline

Python dùng `asset_layout.asset_path(name)` để lấy đường dẫn file tuyệt đối,
`asset_layout.asset_ref(name)` để lấy reference tương đối với asset root
(`derived/<nhóm>/<tên>`), và `asset_layout.relative_path(name)` để lấy
`<nhóm>/<tên>`. Không tự ghép `p.OUT / name` hoặc thêm reference phẳng
`derived/<tên>` mới.

Các reference trong JSON luôn tính từ thư mục `assets`, không tính từ thư
mục chứa catalog. Runtime đọc reference đã khai báo, vì vậy catalog trong
`scripts` vẫn có thể tham chiếu texture trong `sprites` hay âm thanh trong
`sounds`. `normalize_references` cập nhật reference `derived/...` lồng nhau;
đường dẫn nguồn như `scripts/Unit.as` vẫn trỏ vào `SFH3_datas`.

## Kiểm tra

```powershell
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/asset-layout-validation.json
python tools/audit_asset_links.py --report artifacts/asset-layout-links.json
python tools/source_integrity.py
```

Kiểm tra asset xác nhận đường dẫn và metadata cần thiết; kiểm tra source
integrity xác nhận byte nguồn không thay đổi. Việc chuyển thư mục không
thay đổi vị trí hiển thị, transform, thứ tự vẽ hoặc luật chơi trong game và
không được tính là chứng nhận parity Flash.
