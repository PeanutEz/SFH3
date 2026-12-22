# Hover và hiệu ứng bắn/trúng đạn

Ngày kiểm tra: 2026-10-31. Đối chiếu source Flash trong `SFH3_datas`, không sửa
file nguồn gốc.

## UI

Converter trước đây chỉ xuất trạng thái `up` của SimpleButton. Bản này xuất
330 cặp `over`/`down` từ display list SWF, giữ màu, kích thước, registration
và hình nền phía sau từng nút. Renderer thay đúng trạng thái khi rê/nhấn chuột
trên Title, navigation, Custom, Options, Pause, kết quả và modal tuyển hero.
Modal dùng đúng lớp vẽ và không bật hover của nút tuyển đang bị vô hiệu hóa.
Thẻ ItemBox tiếp tục dùng easing `.5` ở 30 Hz theo `ItemBox.as`.

## Nòng súng và đường đạn

- `Unit.as:784–785` và `Guns.as:666–668` dùng cùng registration để tính góc
  ngắm. Renderer trước đây tính góc từ vai đã biến đổi, gây lệch khi nhân vật
  xoay trên dốc hoặc đổi kích thước class; nay dùng pivot nguồn.
- Converter/renderer trước đây bỏ toàn bộ node tay/súng không có tên. Đã
  khôi phục 29 symbol/47 frame gốc: chớp đầu nòng súng trường 916, pistol 848,
  vỏ đạn và vệt cận chiến. Sprite đi theo matrix/depth của tay/súng.
- `Bullet_Line_Basic.as` chủ động bắt đầu vệt đứt ở vị trí ngẫu nhiên
  0–100 pixel sau đầu nòng. Khoảng hở này được giữ theo source; chớp/khói
  đầu nòng nay cung cấp hiệu ứng bắn vốn bị thiếu.

## Bắn trúng

`Bullet.as` tạo `effShoot` ở `ox/oy`, sau đó xử lý hiệu ứng tại điểm va chạm.
Runtime nay ghi vị trí đầu đạn, vị trí va chạm, vị trí lùi của `effHit`,
loại bề mặt và trạng thái giáp/spawn trước khi gây damage. Không suy ngược
từ vị trí nhân vật sau khi đã di chuyển hoặc chết.

- Trúng người: `bloodmist` khi bật máu; trúng giáp dùng `bulletspark`.
- Tôn trọng spawn protection và `noBlood` của súng nguyên tố.
- Trúng tường/vật cản: `effHit` riêng từng súng; tuyết thêm `snowSplash`
  khi bật particles. Trúng turret tạo tia lửa và hiệu ứng súng.
- Catalog hiệu ứng đọc defaults/type/extra từ `Stats_Guns.as` cho 66 item,
  giữ khác biệt smoke/bigsmoke/beam/shard, spark/băng/acid/lửa/nổ.
- Thu hiệu ứng trong `FixedUpdate` sau simulation để không mất sự kiện khi
  nhiều tick chạy giữa hai lần render; đổi camera vẫn cập nhật vị trí hiệu ứng.

## Kiểm chứng

- 157 app + 120 core = **277 Rust tests** đạt.
- **88 Python tests**, **30.186 kiểm tra asset** đạt, bao gồm toàn bộ ảnh
  trạng thái nút và sprite chớp đầu nòng mới.
- SHA256 xác nhận **18.595 file nguồn gốc** nguyên vẹn.
- Chạy native với profile kiểm thử riêng; ảnh/log trong
  `artifacts/hover-combat-*`. `SFH_COMBAT_FX` ghi số hiệu ứng đã thu trong
  vòng lặp thật; ảnh Title idle/hover cho phép xem trực tiếp trạng thái gốc.

Các kiểm tra này không chứng nhận pixel parity với Flash. `Bullet.as` còn
tham chiếu `mud_splash`/`leaf_splash`, nhưng hai clip đó không tồn tại trong
BH export hiện có; bề mặt tương ứng vẫn có hiệu ứng va chạm của súng.
Va chạm vào xác ragdoll và đầy đủ particle lá/vỏ đạn theo physics nguồn vẫn
nằm ngoài lượt sửa này.
