# Tuyển quân, chữ nút và đoạn kết — 2026-11-03

Sửa các lỗi được chỉ ra ở ảnh người dùng; giữ `SFH3_datas/` nguyên vẹn.
Quảng cáo và nút social/media được bỏ theo yêu cầu riêng, dù có trong source.

## Chữ Dismiss/Back và quảng cáo

SimpleButton2446 chứa EditText2441 `DISMISS`; SimpleButton2584 chứa
EditText2582 `BACK`, đều dùng font2350,14px. Converter cũ bỏ mọi EditText,
kể cả text cố định nằm trong SimpleButton, nên chỉ còn thùng rác/mũi tên.
`UIScene.render` nay raster text cố định đó bằng font nguồn cho cả trạng thái
thường/hover/nhấn. Text động có tên instance vẫn do runtime điền.

Bỏ các logo publisher2485, `_logo1/2` và biến thể, banner/nút quảng cáo
Knight, YouTube/Facebook/Twitter. Loại cả art và hover/hit; giữ title game,
Credits, Settings và các nút âm thanh phục vụ chơi game.

## Tuyển quân

- `Menu.as` phần Heroes dùng `showedPlus = SD.justHired`; sau khi tuyển,
  không còn tile Recruit tới ngày tiếp theo. Port nay kiểm `last_hire_day`
  cho cả hình và hit của tile, đồng thời vẫn chặn tuyển lặp tại ProfileStore.
- `GetItem.as:564–585` chọn lớp từ `SD.bpClasses`, rồi `Stats_Classes.newHero`
  chọn trait/flaw/ulti/ngoại hình và RandomPerks. Port cũ chọn class bằng bản
  sao RNG rồi bỏ trạng thái mới đó; hero tiếp tục dùng RNG chưa tiêu lượt
  chọn class. Nay các lượt chọn dùng chung RNG của candidate được commit
  nguyên tử. Lệnh tuyển bị từ chối không làm đổi RNG hoặc profile.
- `new_hero` theo thứ tự chọn name,trait,flaw,streak,ngoại hình rồi perk nguồn;
  Knight dùng cùng pool trait/ulti/perk của Gunslinger như Stats_Classes.
  Hero đã lưu giữ nguyên kỹ năng, không bị random lại.
- Mỗi class nguồn có hai ulti và cho phép trùng giữa các lần tuyển. Starter2
  là Sanchez với Critical Boost cố định; unique hero cũng có cấu hình nguồn
  riêng. Không thay các trường hợp này bằng lựa chọn ngẫu nhiên.
- Test320 lượt tuyển có lưu/nạp lại profile đã nhận đủ cả16 ulti: Elite26/27,
  Engineer22/17, Gunslinger23/23, Juggernaut19/17, Medic15/21, Mercenary12/12,
  Ninja21/22, Sniper23/20. Đây là kiểm tra bộ RNG của port, không phải cùng
  chuỗi Math.random của Flash.

## Kết trận và đường đạn

`Game.endGame` chỉ đổi `gameEnded` và cho Hud chơi frame101–251; Game.EnterFrame,
AI input, particles, PhysWorld và các đối tượng arena vẫn chạy tới Game.destroy.
Port trước vẫn chạy core nhưng nhiều hệ hiển thị chỉ chấp nhận Screen::Game:
chúng xóa FX/đạn và dừng ragdoll ngay lúc chuyển Results. Nay dùng chung điều
kiện arena còn tồn tại trong150 tick kết trận; input chiến đấu cũng tiếp tục,
còn pause/chuyển màn tuân theo trạng thái end.

Đường đạn hạ gục được giữ riêng tới một lần render nếu nhiều FixedUpdate chạy
trước một render, tránh mất vệt một-tick. Cache chỉ phục vụ hiển thị, không
thay đổi sát thương hay thời gian mô phỏng. Có regression cho ray và particle
ở Results qua một tick phụ và dọn sạch khi timeline hết.

Converter cũ chỉ sửa alpha cho pixel đen tuyệt đối. Morph3709 còn là xám rất
đậm ở frame143 nên không được sửa, tới static3712 ở frame144 mới được sửa;
opacity của điểm kiểm tra nhảy64 mức. Nay áp cùng phép chuyển liên tục cho
toàn dải xám; test kiểm độ mờ tăng đều và không có bước nhảy khi đổi hình.
Thời lượng vẫn theo source: fade nền43 tick, chuyển màn sau150 tick/5 giây.

## Kiểm tra và giới hạn

Kết quả test, native capture từ EXE trong gói, hash executable/assets và ZIP
được ghi trong `validation/recruit-end-delivery.json`. Profile thử nghiệm riêng
đặt dưới `artifacts/`; không dùng save chơi thật.

Chưa có phép so pixel/frame trực tiếp với Flash. Alpha của lớp xám dùng nền
trung tính0.25 và gamma2.2 để chuyển sang blend tuyến tính, nên blend với nền
động bất kỳ vẫn là xấp xỉ. Giới hạn atomic reward/EXP capture sau kết trận của
báo cáo20 không thay đổi.
