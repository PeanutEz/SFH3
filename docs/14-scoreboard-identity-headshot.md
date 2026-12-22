# Bảng điểm, thanh điểm, tên/cấp và Headshot

Ngày: 2026-10-31. Sửa theo hai ảnh báo lỗi và source Flash gốc.

- Pause dùng các row `ScoreBar` symbol3731 tại `barCont` (132.3,135.35),
  thay bảng đen và các cột căn bằng khoảng trắng. Bảng Tab và kết quả dùng
  cùng renderer: đội dẫn trước, điểm cá nhân giảm dần, class icon và trạng
  thái tử trận, màu nền nguồn và từng cột Name/Score/Kills/Deaths.
- Thanh điểm trước đây raster riêng hình chữ nhật rồi bỏ clip mask của
  symbol3596; còn dời fill/cap ra ngoài vùng số. Nay raster nguyên thanh với
  mask3588, foreground và cap theo `Hud.setScoreBar`: rộng tối đa130 pixel
  cục bộ, cap ở `bar.x + bar.width`. Atlas giữ các mức một phần tư pixel,
  sai số lượng tử tối đa0.125 pixel cục bộ. Phân biệt màu FFA thanh1/thanh2.
- Tên và cấp dùng dữ liệu hero thật, màu đội, registration của Unit2040;
  bổ sung viền/bóng đen theo filter nguồn để đọc được trên nền sáng. Có
  kiểm tra nhãn khi nhân vật sống/chết/hồi sinh và khi camera di chuyển.
- `Status.as:456` tạo particle `bigText/headshot`, trước đây converter bỏ
  toàn bộ bigText. Nay xuất đúng symbol4054 frame2, ghi vị trí trúng đầu
  trong core trước khi nhân vật chết, thu theo tick cố định và hiển thị
  chữ nguồn nổi lên1 pixel/tick trong21 tick theo `Particle.text`.
- Chạy native phát hiện loader save v4 từ chối save v3 của bản trước.
  Đã bổ sung đọc/migrate v3 và test giữ nguyên tên, cấp, squad và tiền.
  Không sửa save chơi mặc định trong quá trình kiểm tra.

Kiểm chứng: **161 app +121 core =282 Rust tests**, **90 Python tests**,
**30.222 asset checks** đạt. Hash source được xác minh trong lần ghi cache.
Ảnh/log native và test nằm ở `artifacts/hud-feedback-*`. Tùy chọn kiểm tra
`--capture-event headshot` chụp khi particle Headshot thật đang trong viewport;
không tạo cú bắn hoặc thông báo giả. Đây là kiểm tra nội bộ theo source,
chưa phải chứng nhận pixel parity của toàn bộ Flash runtime.
