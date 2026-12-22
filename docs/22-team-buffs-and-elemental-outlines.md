# Buff đồng đội và viền nguyên tố — 2026-11-03

Đối chiếu Status.as/Unit.as và bốn ảnh tham chiếu người dùng (acid, ice,
fire, zap). Giữ SFH3_datas nguyên vẹn. Đợt này thay phần viền từng bộ phận,
không đổi ngoại hình hoặc chiêu của hero đã lưu.

## Bằng chứng nguồn

| Hiệu ứng | Màu nguồn | Filter khi graphGlow bật |
| --- | --- | --- |
| Fire | #ffb600 | Inner20, strength1.5; outer5, strength1 |
| Acid | #accc00 | Inner20, strength1.5; outer5, strength1 |
| Ice | #ccffff | Inner20, strength1.5; outer5, strength1 |
| Zap | #6666ff | Inner20, strength1.5; outer5, strength1 |
| Rage | Vàng trong, đỏ ngoài | Inner20 #ffff00; outer5 #ff0000 |
| Armor | #ffffff | Inner10 alpha=giáp/tối đa; outer4 alpha=tỉ lệ+0.5 |
| Crit / RoF / Heal | #ff0000 / #ffff00 / #00ff00 | Chỉ inner10, alpha0.8 |

Status.as:657–670,777–932,1006–1052: filter áp lên toàn UnitMC đã ghép,
có cả súng; giữ thứ tự rage, fire, acid, ice, zap, crap, armor, dodge, jug,
crit, aim, regen. Các timer nhấp nháy ở10 tick cuối trước khi giảm bộ đếm.
Khi graphGlow tắt, elemental/rage dùng outer10 strength1.5, armor dùng
outer10 theo arCur/120+0.5; buff vẫn inner10. Tùy chọn Glow nay có tác dụng.
Crap #996600 được giữ như nhánh dormant: không gun gốc nào bật thuộc tính
crap. Không tự thêm hiệu ứng này vào các súng nguyên tố khác.

Unit.as:944–1042: Heal, Armor, RoF, Crit áp lên mọi đồng đội còn sống trong
mode đội, hoặc chỉ người dùng trong FFA; không giới hạn khoảng cách. Heal/
RoF/Crit dùng240 tick với modifier thời lượng nguồn. Khi kích hoạt tạo
healthPickup/surgeGreen, Armor tạo cả armorPickup và shieldHex. Mirror/
Element cũng tạo armorPickup trước shieldHexBlue như Status.repair.
Status.as:1018–1024: Inspire chỉ phát critBoost mỗi5 tick, không có glow
Crit lớn. Boots cập nhật rage5 tick lúc HP dưới40%, giữ thời gian còn lại
sau khi được hồi máu.

## Thay đổi

Renderer ghép alpha của cả pose rồi áp filter, tránh viền giả ở cổ/khuỷu
tay và tránh nhuộm phẳng toàn người. Giữ màu/alpha/blur/strength và thứ tự
nguồn; giáp không xóa hiệu ứng khác. Cache ảnh tái sử dụng theo actor/tick,
không tiêu RNG gameplay. Core giữ snapshot trạng thái dùng để vẽ trước khi
giảm timer, để không đảo nhịp nhấp nháy hoặc mất tick cuối. Bộ đếm mô phỏng
vẫn chạy30Hz.

Converter effects trước đây lấy clip con của BH4189 nhưng bỏ filter đặt
trên instance MC của BH. Nay áp ColorTransform, chuỗi blur/ColorMatrix/glow
rồi matrix nguồn; thêm padding không cắt quầng và giữ pivot. Có metadata
source_filters cùng regression pixel quầng xanh quanh critBoost đỏ, đúng
nguồn SWF. Tests phủ buff trong silhouette, viền ngoài, các màu/nhánh setting,
filter chồng nhau, seam giữa các part và tái dùng image handle.

## Kiểm tra và giới hạn

Kết quả Rust/Python/asset, native capture EXE đóng gói và hash được ghi trong
validation/buff-element-delivery.json. Capture status dùng fixture ba nhân vật
cùng pose; team buff gọi activate_skill thật nhưng không step hoặc thưởng.
Các profile thử đặt trong artifacts, không dùng profile chơi thật.

Chưa có phép so frame/pixel tự động với Flash. Bộ lọc runtime dùng box blur
quality1; bộ lọc SVG của atlas dùng Gaussian cùng phương sai, nên có thể khác
kernel/sampling của Flash. Raster whole-pose và blend cuối cũng có giới hạn
độ phân giải. Các giới hạn vật lý/ánh sáng đã công bố ở báo cáo trước vẫn còn.
