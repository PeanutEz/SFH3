# Lỗi giao diện tìm được khi dùng thử

Ngày 2026-12-22. Chạy game thật trên Windows 11 (màn 1920×1080, tỷ lệ 100%), bấm chuột và phím qua từng màn hình, chụp và xem ảnh. Kiểu dáng bản gốc được giữ nguyên; chỉ sửa chỗ hỏng, khó đọc hoặc khác bản gốc.

Dữ liệu thử là hồ sơ riêng, không phải hồ sơ người chơi: một hồ sơ mới tinh và một hồ sơ đầy (10 hero, tên dài 16 ký tự, 171 súng, 57 trang bị, ngày 365).

Mức: **P0** không dùng được, **P1** khó dùng, **P2** xấu. Không gặp lỗi P0 nào.

## Đã sửa

| # | Màn hình | Vấn đề | Mức | Ảnh trước/sau |
|---|---|---|---|---|
| 1 | Heroes, Deploy, bảng điểm, Battle Results | Tên hero dài đè lên cấp, cột điểm hoặc thẻ bên cạnh | P1 | [Heroes](docs/ui-issues/01-ten-dai.jpg), [Battle Results](docs/ui-issues/02-ket-qua-tran.jpg) |
| 2 | Tất cả | Chữ mờ khi phóng to cửa sổ | P1 | [ảnh](docs/ui-issues/03-chu-net.jpg) |
| 3 | Options | Vùng bấm BACK nằm đè lên biểu tượng Medals và Info; chữ BACK bị che | P1 | [ảnh](docs/ui-issues/04-options.jpg) |
| 4 | Hộp thoại sa thải hero | Chữ DISMISS đỏ trên nền đỏ | P1 | [ảnh](docs/ui-issues/05-sa-thai.jpg) |
| 5 | Pause, Recruit, Dismiss, Deploy, Battle Results | Rê chuột vào nút thì nền thành xám trắng, chữ trắng biến mất. Công cụ tạo ảnh làm mất màu riêng của nút | P1 | [ảnh](docs/ui-issues/06-nut-tam-dung.jpg) |
| 6 | Daily Mission | Mũi tên độ khó đè lên dòng phần thưởng; bản gốc ẩn mũi tên này (`Menu.as:771`) | P1 | [ảnh](docs/ui-issues/07-daily.jpg) |
| 7 | Trang con | Esc nhảy thẳng về Title thay vì lùi một cấp | P1 | Có test |
| 8 | Medals | Mô tả của huy chương đã đạt là chữ trắng trên nền xám nhạt | P1 | [ảnh](docs/ui-issues/11-medals.jpg) |
| 9 | Cửa sổ | Thu nhỏ được tới mức không đọc được chữ. Nay tối thiểu 640×480 | P1 | |
| 10 | Cửa sổ | Lúc mở có thể cao hơn màn hình khi Windows để tỷ lệ 150%. Nay tự thu cho vừa | P1 | |
| 11 | Custom, Squad Code | Dòng hướng dẫn chạy ra ngoài khung, mất phần cuối | P2 | [ảnh](docs/ui-issues/08-squad-code.jpg) |
| 12 | Deploy | Mã đội hình tràn ra ngoài dải và nằm dưới nút COPY CODE | P2 | [ảnh](docs/ui-issues/09-deploy.jpg) |
| 13 | Workshop | Hộp thoại Build thiếu ảnh súng; chú thích còn đè lên hộp thoại | P2 | [ảnh](docs/ui-issues/10-workshop.jpg) |
| 14 | Workshop | Thông báo nâng cấp che nút lật trang và lặp lại nội dung trên TV; khung rê chuột rộng hơn ô blueprint | P2 | |
| 15 | Kho và chọn đồ | Mục không có đồ thì để trống, không nói gì. Nay có dòng thông báo | P2 | |
| 16 | Hồ sơ mới | Rê vào chỗ tab chưa mở khóa (đang ẩn) vẫn hiện chú thích | P2 | Có test |

Phần dùng chung: `ui_theme::FitWidth` thu hẹp chữ dài ở mọi màn hình; `viewport` đặt tỷ lệ chữ theo cửa sổ; màu nút khi rê chuột sửa trong `tools/prepare_ui.py` và tạo lại ảnh bằng `tools/resvg_exports/export_hover_buttons.py`.

## Chưa sửa

| Màn hình | Vấn đề | Lý do |
|---|---|---|
| Options | "Lights and Glows" không có tác dụng | Bản gốc cũng vậy: `Arena.toggleLights` tìm các clip tên "light", nhưng không map nào trong SWF có clip tên đó |
| Máy quay thưởng | Có chữ "..." ở chỗ nút bên trái khi kho đầy | Có thể nằm sẵn trong ảnh gốc, chưa xác minh |
| Đổi tên hero | Chỉ nhận chữ và số không dấu; gõ tiếng Việt thì bị bỏ qua, không báo | Chưa kiểm tra phông gốc có đủ dấu tiếng Việt không |
| Trong trận | Tên trên đầu nhân vật nhỏ; tên phe xanh trên nền trời xanh khó đọc | Theo màu và cỡ bản gốc |
| Workshop | Chữ vàng trên màn TV xanh nhạt, tương phản thấp | Theo bản gốc |
| Battle Results | Chữ trạng thái chạm thanh XP | Theo tọa độ bản gốc |
| Credits | Mục "Sponsors" trống | Quảng cáo đã bỏ theo yêu cầu trước |
| Nhiệm vụ đầu | Dòng hướng dẫn nằm đè lên banner App Store | Banner giữ theo yêu cầu trước |

## Chưa kiểm tra được

- Màn hình thật ở tỷ lệ 150%. Chỉ thử bằng cách mở cửa sổ 1500×1125 trên màn 1080p: game thu lại còn 1195×896 và nằm gọn trong màn hình.
- Chuột thật: con trỏ được đưa vào game qua bản dựng thử nghiệm, không qua Windows.
- macOS và Linux.
- Một lần cửa sổ game biến mất khi đang tự động thử Workshop. Log không có lỗi, Windows không ghi nhận sập, và hai lần chạy lại không lặp lại. Chưa rõ nguyên nhân.
- Game không có giao diện sáng/tối và không dùng mạng, nên không có hai mục này.
