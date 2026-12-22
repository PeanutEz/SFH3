# Chân dung squad trong trận — 2026-11-03

Sửa theo ảnh người dùng: màu nền thẻ bị lệch trên cảnh đỏ và có chữ số tự
thêm dưới chân dung. Không sửa SFH3_datas hoặc profile đang chơi.

## Source và lỗi đã tìm thấy

Hud.as:212–228 tạo head0..4 từ symbol2076, setSkin theo hero, chọn frame
ceil(unitInfo.status/100), đặt class/selected và ẩn newskill. Hud.as:391–404
chỉ hiện cụm này khi người chơi chết hoặc đang xem đồng đội. Các anchor và
matrix đầu/mask giữ nguyên nguồn; không tự fit hay đổi ngoại hình hero.

| Readiness | Shape | Nền nguồn | Alpha |
| --- | --- | --- | --- |
| 1–100 | 2059 | #ff0000 | 76/255 |
| 101–200 | 2072 | #ff8c00 | 76/255 |
| 201–300 | 2073 | #ffee00 | 76/255 |
| 301–400 | 2074 | #00ff00 | 76/255 |

Màu nền phụ thuộc readiness đã lưu, không phụ thuộc HP hoặc trạng thái chết.
Bản port trước đổi alpha76 thành18 để bù gamma trên nền đen. Phép bù đó
không đúng trên nền bản đồ xám/nâu/đỏ; thẻ có thể bị xỉn hoặc lệch màu.

Các chữ 1–5 và countdown Ns dưới mỗi tile là phần tự thêm trong
hud_kit::squad, không có trong Hud.createHeads. Đã bỏ hai nhóm chữ này.
Giữ countdown Respawn in N chung của AI.as:249–253 và phím1–5 hiện có;
không thêm nhãn mới vào HUD nguồn.

## Cách sửa màu

Giữ RGBA nền nguồn và ghép đủ đầu/face/hair, class với black GlowFilter
(blur4, strength4), mask2060 và selected2069. Khi cụm squad hiện trong
trận, một pass Core2d lấy cảnh đang vẽ làm nền, chuyển linear sang encoded
sRGB, thực hiện source-over theo alpha gốc rồi chuyển về linear để xuất.
Nhờ dùng nền thực tế, không cần ước lượng một màu nền cố định hoặc đọc ảnh
GPU về CPU mỗi frame. Atlas được cache theo ngoại hình/readiness/selection.

Tab, pause và đoạn kết giữ thứ tự overlay; pass không đưa chân dung lên
trên bảng điểm hoặc popup. Menu Heroes giữ compositor riêng, không đổi
palette hay alpha trong menu trong đợt sửa HUD này.

## Kiểm tra và giới hạn

Test màu trên nền đen, xám và đỏ; pixel đầu opaque giữ màu source. Native
capture dùng profile thử riêng, có trạng thái chết/xem đồng đội/sống và các
nền để kiểm tra màu thật từ EXE. Kết quả cùng hash gói nằm trong
validation/hud-squad-delivery.json.

Chưa so pixel tự động với Flash executable. Raster/mask/blur glyph và frame
tĩnh của selected vẫn có sai số so với runtime Flash; không ghi nhận parity
100% từ các test nội bộ này.

## Chữ trong thẻ súng

ItemBox 2377 đặt IMPACT, FIRE RATE, ACCURACY và AMMO bằng DefineText
2351–2354. Các giá trị động dùng cùng baseline của nhãn tương ứng. DPS
dùng baseline của DefineText 2359. Giá trị IMPACT và AMMO giữ mép phải
chung với hai dòng còn lại. Giá trị ba chữ số thu ngang 65% quanh mép phải.
Canh theo baseline nhãn là lựa chọn trình bày của bản port để chữ số không
chạm thanh. Ảnh Intervention trong Store dùng profile thử riêng.

## Hover, Recruit và Spin

ItemBox giữ mask, chiều ngang và timeline của symbol 2380. Giá trị chỉ số
nằm trong cột phải, với baseline số ngang mép dưới từng thanh. Converter giữ filter của hình vật phẩm và trường chữ. Runtime dựng
glow, bóng đổ và bevel trong mask. Bù alpha dùng một nền menu xám tối làm
mốc, nên có thể lệch Flash khi cảnh phía sau sáng hoặc có màu mạnh.

Hero theo mẫu như Sanchez và hero unique dùng perk định sẵn và bỏ lượt
rút perk ngẫu nhiên như Stats_Classes.as. Với Spin, đã đối chiếu các mốc
dừng cuộn 30/35/40, các mốc trả thưởng 70/100/150 và quy tắc chọn thưởng.
Khi bán mod hoặc đồ rác trúng từ Spin, tiền nhận làm tròn lên và điểm
Sell làm tròn xuống như GetItem.as. Kết quả Spin được lưu cùng lúc trừ
tiền để mở lại game vẫn tiếp tục đúng lượt đã trả.
