# Đánh giá và đề xuất UI/UX

Ngày 2026-12-22. Trạng thái: **dừng**. Người dùng quyết định giữ giao diện như bản gốc, không chỉnh thêm. Các mục P1 và P2 về giao diện bên dưới không làm nữa. Ba phần P0 đã làm vẫn còn: hỏi trước khi thoát, báo lỗi file lưu, báo thiếu tài nguyên.

Sau đó người dùng yêu cầu dùng thử và tự sửa lỗi giao diện. Kết quả, gồm cả các mục 6 và 7 bên dưới, nằm trong `UI_ISSUES.md`; kiểu dáng bản gốc vẫn giữ.

## Cách kiểm tra

- Chụp 20 màn hình từ bản build hiện tại, cửa sổ 1000×750, bằng hồ sơ mới tạo.
- Đổi cỡ cửa sổ của game đang chạy: 1900×1040, 1900×950, 640×480, 360×270.
- Gửi phím vào game đang chạy, mở game với file lưu hỏng và với thư mục thiếu tài nguyên.
- Tương phản đo từ điểm ảnh trên ảnh chụp, nên là số gần đúng. Mốc tham khảo là WCAG AA: 4,5:1 cho chữ thường.

**Chưa kiểm tra:** thao tác chuột (chuột giả lập không tới được game), màn hình thật có tỷ lệ 125–200%, macOS, Linux, Inventory và Workshop khi có nhiều đồ, và màn hình tải.

## Nguyên tắc

Giữ hình nền, bố cục và phông của bản gốc. Chỉ sửa chỗ khó đọc, chồng nhau, thiếu phản hồi hoặc không dùng được bằng bàn phím. Không đổi framework, không thêm dependency.

## Vấn đề theo màn hình

Mức: **A** là gây mất dữ liệu, thoát nhầm hoặc không hiểu lỗi; **B** là khó dùng; **C** là tinh chỉnh.

| # | Màn hình | Vấn đề | Chứng cứ | Mức |
|---|---|---|---|---|
| 1 | Mọi menu | Nhấn Esc hai lần là thoát game, không hỏi | Đã thử: lần 1 về Title, lần 2 game đóng. `original_ui.rs:1572` | A |
| 2 | Missions | File lưu hỏng: cảnh báo bị dòng gợi ý đè lên, chỉ hiện đầu đường dẫn, rồi tự mất sau vài giây. Người chơi chỉ thấy một hồ sơ mới | Đã thử. `original_ui.rs:2471`, `:2961` | A |
| 3 | Khởi động | Thiếu tài nguyên: game in lỗi ra console rồi thoát, không có cửa sổ báo lỗi | Đã thử, mã thoát 1. `main.rs:569` | A |
| 4 | Missions | Phím mũi tên chọn được nhiệm vụ khóa nhưng nút vẫn ghi SELECT SQUAD. Nhấn Enter thì thông báo "MISSION LOCKED" bị gợi ý che | Đã thử | B |
| 5 | Missions, Custom | Còn banner Extraction và App Store, dù báo cáo 21 ghi đã bỏ quảng cáo. Dòng gợi ý nằm đè lên banner | Ảnh chụp | B |
| 6 | Options | Chữ BACK nằm dưới biểu tượng medal và thông tin. Vùng bấm của ba nút cũng giao nhau theo tọa độ trong code | Ảnh chụp. `flow_ui.rs:200` | B |
| 7 | Dismiss, Unlock, Recruit | Nền hộp thoại trong suốt nên chữ phía sau lẫn vào nội dung. Nút DISMISS chữ đỏ trên nền đỏ, 1,8:1 | Ảnh chụp | B |
| 8 | Pause, kết trận | Tên trắng trên hàng cam 2,0:1, trên hàng xanh 2,5:1 | Đo | B |
| 9 | Heroes | Ô vũ khí trống ghi DEFAULT 1,5:1. Năm chỉ số chỉ có biểu tượng, không có tên | Đo, ảnh chụp | B |
| 10 | Deploy | "Select a HERO" 2,9:1. Mã đội hiện thành một thanh xám trống | Đo, ảnh chụp | B |
| 11 | Store | Không thấy giá trên lưới, phải chọn từng món. "Lv 1" 3,2:1 | Đo, ảnh chụp | B |
| 12 | Inventory | Nhóm trống chỉ có hình nền, không nói vì sao trống hoặc kiếm đồ ở đâu | Ảnh chụp | B |
| 13 | Medals | Mô tả khoảng 8–9 px ở khung 800×600, khó đọc | Ảnh chụp | B |
| 14 | Heroes chọn đồ | Nhóm không dùng được chỉ còn biểu tượng mờ, không có tên | Ảnh chụp | C |
| 15 | Options | "Lights and Glows" bật tắt được nhưng code không dùng giá trị này | `settings.graph_lights` | C |
| 16 | Title | Không có nút Options và Quit | Ảnh chụp | C |

## Bàn phím

- Không có con trỏ chọn. Tab không làm gì trong menu; chỉ có phím tắt rời rạc (H, I, S, W, C, F, M).
- Không thể chỉ dùng bàn phím để bấm các nút trong Options, Store, Inventory hay Workshop.

**Đề xuất:** một khung chọn vàng dùng chung danh sách vùng bấm `ui.hits` sẵn có.

| Phím | Tác dụng |
|---|---|
| Mũi tên | Sang nút gần nhất theo hướng đó |
| Tab / Shift+Tab | Nút kế tiếp / trước đó |
| Enter hoặc Space | Bấm nút đang chọn |
| Esc | Lùi một cấp; ở Title thì hỏi "Quit game?" |
| Q / E | Đổi tab chính |

- Mở hộp thoại thì khung chọn nằm trong hộp và bắt đầu ở nút an toàn (Cancel).
- Di chuột thì ẩn khung chọn; nhấn phím thì hiện lại.
- Đổi hành vi hiện tại: ở Missions, mũi tên sẽ di chuyển khung chọn thay vì đổi nhiệm vụ ngay. Nhấn trái/phải khi khung đang ở ô độ khó hoặc chế độ thì đổi giá trị.
- Phím tắt cũ vẫn giữ.

## Cửa sổ và HiDPI

- Khung 4:3 co giãn đúng ở cả bốn cỡ, thừa ngang thì có viền trống hai bên.
- **Chữ do game vẽ bị nhòe khi phóng to.** Ở 1900×1040, "ENGINEER" và số chỉ số nhòe, còn chữ nằm sẵn trong ảnh vẫn nét.
- Ở 360×270 chữ không đọc được; cửa sổ chưa có cỡ tối thiểu.
- Chưa có toàn màn hình.

**Đề xuất:** vẽ chữ theo độ phân giải thật của khung hình rồi thu về đúng cỡ; đặt cỡ tối thiểu 800×600; thêm F11 và một dòng Fullscreen trong Options, lưu vào hồ sơ. Giữ 4:3 vì tầm nhìn trong trận phụ thuộc tỷ lệ này.

## Design token

Mở rộng `ui_theme.rs`, không tạo hệ thống mới. Cột tương phản tính trên nền `surface`, trừ khi ghi khác.

| Token | Giá trị | Dùng cho | Tương phản |
|---|---|---|---|
| `surface` | `#1F2326` | Nền hộp thoại, thông báo; đục 96% | – |
| `text` | `#FFFFFF` | Chữ chính | 15,8 |
| `text_muted` | `#CCCCCC` | Chữ phụ | 9,9 |
| `text_disabled` | `#999999` | Bị khóa, ô trống | 5,6 |
| `accent` / `focus` | `#FFCC00` | Tab đang mở, khung chọn 2 px | 10,5 |
| `primary` + chữ `#0B1F1B` | `#2ED3B4` | SELECT SQUAD, START MISSION | 9,0 (chữ trắng: 1,9) |
| `danger_bg` + chữ trắng | `#B3261E` | Dismiss, Delete, Quit | 6,5 |
| `danger_text` | `#FF5F61` | Chữ cảnh báo | 5,3 |
| `row_text_dark` | `#1A1A1A` | Tên trên hàng xanh / cam nhạt / cam đậm | 5,8 / 7,9 / 5,9 |

| Nhóm | Giá trị ở khung 800×600 |
|---|---|
| Cỡ chữ | 11 nhỏ nhất, 12 thân, 14 nhãn, 16 tiêu đề, 22 tiêu đề lớn |
| Phông | Giữ QType Square: Medium cho thân, Bold cho nhãn, Black cho nút |
| Khoảng cách | 4, 8, 12, 16, 24 |
| Vùng bấm | Tối thiểu 24 px chiều cao cho nút mới |
| Chuyển động | Giữ 0,12–0,22 giây; tắt khi Screen Shake tắt, như hiện nay |

**Dark/light:** đề xuất chỉ giữ giao diện tối. Hình nền tối nằm sẵn trong ảnh gốc; bản sáng cần vẽ lại gần như toàn bộ và sẽ khác bản gốc.

## Bố cục đề xuất

- **Thanh dưới:** Options có nút BACK riêng ở góc trên trái, giống Deploy và Workshop.
- **Vùng thông báo:** đặt ngay trên thanh dưới, cao hơn mọi lớp trừ hộp thoại. Khi có thông báo thì ẩn dòng gợi ý.
- **Missions và Custom:** bỏ banner; gợi ý dùng chỗ trống đó. Nhiệm vụ khóa thì nút chuyển thành LOCKED, màu xám, kèm "Complete Mission N first".
- **Hộp thoại:** nền `surface` gần đục; nút nguy hiểm tách khỏi nút Cancel.
- **Store:** hiện giá ở góc dưới trái mỗi ô, đỏ khi không đủ tiền.
- **Heroes:** tên chỉ số hiện khi rê chuột hoặc khi khung chọn dừng ở đó.
- **Inventory trống:** "No pistols yet. Buy one in Store or build one in Workshop."
- **Title:** thêm OPTIONS và QUIT nhỏ dưới PLAY. Đây là phần thêm, app gốc không có vì chạy trong trình duyệt.

## Khi tải và khi lỗi

| Tình huống | Hiện tại | Đề xuất |
|---|---|---|
| Mở game | Có phần trăm, theo code tự bỏ qua sau 10 giây | Chờ tải xong; quá 10 giây thì đổi chữ thành "Still loading…" |
| Vào trận | Nạp map ngay trên luồng giao diện, không có màn chờ | Nạp nền, hiện tên map và chế độ trong lúc chờ |
| File lưu hỏng | Dòng chữ bị che, tự mất | Hộp thoại phải bấm: chuyện gì đã xảy ra, đã khôi phục bản nào, file cũ nằm ở đâu |
| Không lưu được | Dòng chữ giữ lại | Giữ dòng chữ, thêm nút Retry |
| Thiếu tài nguyên | Chỉ có console | Cửa sổ báo lỗi có tên file thiếu và cách sửa |

## Thứ tự triển khai

Mỗi mục là một commit, kèm test và ảnh trước/sau.

| Đợt | Nội dung | Vấn đề | Độ khó |
|---|---|---|---|
| P0 | Hỏi trước khi thoát | 1 | Dễ |
| P0 | Vùng thông báo và hộp thoại file lưu hỏng | 2, 4 | Dễ |
| P0 | Cửa sổ báo thiếu tài nguyên | 3 | Trung bình |
| P1 | Bỏ banner, sửa BACK, nút LOCKED | 4, 5, 6 | Dễ |
| P1 | Token màu, hộp thoại đục, tương phản | 7–11 | Trung bình |
| P1 | Chữ nét, cỡ tối thiểu, toàn màn hình | HiDPI | Trung bình |
| P1 | Khung chọn bàn phím | Bàn phím | Khó |
| P1 | Nạp map nền và màn chờ | Tải | Trung bình |
| P2 | Trạng thái trống, Medals, Title, Lights | 12–16 | Dễ |

Việc giảm bộ nhớ lúc mở (F-02 trong `FEATURES.md`) cũng là P0 và nên làm trước đợt này.

## Cần bạn quyết định

1. Chỉ giữ giao diện tối? Đề xuất: có.
2. Cho mũi tên ở Missions di chuyển khung chọn thay vì đổi nhiệm vụ ngay? Đề xuất: có.
3. Thêm OPTIONS và QUIT ở Title, giá trên lưới Store, chế độ toàn màn hình? App gốc không có các phần này. Đề xuất: có.
4. "Lights and Glows": ẩn nút hay giữ như bản gốc dù không có tác dụng? Đề xuất: ẩn.
