# Heroes, tuyển quân và nhịp bắn — đối chiếu source

Đợt kiểm tra này đọc trực tiếp ActionScript trong `SFH3_datas/` và kiểm tra hành vi của bản Rust. Các test Rust chứng minh hành vi của port; chưa có phép đo trực tiếp với executable Flash.

## Giá tuyển hero

- `SFH3_datas/scripts/SD.as:256-258` khởi tạo một hero. `SFH3_datas/scripts/Stats_Classes.as:408-416` trả giá **$0** khi roster có một hero; sau đó giá là `150 + 50 × số hero`.
- `SFH3_datas/scripts/GetItem.as:365` hiển thị giá từ hàm trên và dòng 567 trừ cùng giá. `crates/sfh_app/src/profile.rs:262-268,1158` đã dùng đúng công thức và trừ tiền trong transaction, nên không sửa logic giá. Với hai hero, giá **$250** trong ảnh tham chiếu là đúng nguồn.
- Profile mới có Wesley và 400 credits. Test profile lưu/tải lại và kinh tế roster đã đạt.

## Nhịp bắn và âm thanh

- Đã so `fireType` và RPS của 55 súng thường trong `SFH3_datas/scripts/Stats_Guns.as` với catalog Rust: 55/55 khớp. Công thức shoot delay, rarity, upgrade và giới hạn RPS từ `Stats_Guns.as:730-821` tương ứng `crates/sfh_core/src/lib.rs:740-806`; phép nhân delay và ép về `uint` trong `Guns.as:586-598` tương ứng core.
- Năm súng Elemental tại `Stats_Guns.as:408-449` đều có RPS 10 và `soundFrames=9`. Shoot delay là một tick ở 30 Hz, nên chúng tiếp tục bắn mỗi tick. `Guns.as:623-642` chỉ phát tiếng khi bộ đếm `soundFrames` về 0.
- Core nay giữ bộ đếm âm thanh riêng cho từng unit và đánh dấu sự kiện Shot cần phát tiếng. App dùng dấu đó khi tạo `AudioPlayer`, giữ nguyên tần suất đạn, sát thương và ammo. Test mới xác nhận mỗi khẩu Elemental tạo 18 phát trong 18 tick và tiếng ở tick 0, 9.

## Màn Heroes

`SFH3_datas/scripts/Menu.as:873-877` đặt hai bảng thông tin ban đầu ở x = -235 và x = 1050. `Menu.as:1574-1585` đưa chúng về x = 0 và x = 800 bằng easing 0,3 mỗi frame, đồng thời đưa dải hero lên y = 515 khi chuột ở vùng dưới y > 500 và về y = 572 khi rời vùng đó. `GetItem.as:361-366` cung cấp title và mô tả hộp thuê hero.

Port dùng chuyển động và cập nhật hitbox chọn hero/ô thuê ở `crates/sfh_app/src/ui_motion.rs`, nên không chọn nhầm khi dải ẩn. `tools/prepare_ui.py` tách hai bảng khỏi nền plate Heroes tĩnh rồi tái tạo asset bằng converter. Hộp thuê dùng art nguồn `ui_recruit_modal` từ SWF symbol 2408 frame 148, với title, mô tả và nút đặt theo vùng art hữu hình.

## Kiểm tra trên bản tích hợp

- `./run.ps1 -PrepareAssets` hoàn tất; `python tools/validate_assets.py` đạt 30.804 checks.
- `cargo test --workspace --locked` đạt 207 app + 135 core tests; `python -m unittest discover -s tools/tests -q` đạt 95 tests. Các test cũ cho muzzle effect được mở rộng để duyệt `fire2`, test menu ổn định entity sau khi cache ảnh nạp xong, và test HUD tìm hiệu ứng `headshot` theo ID thay vì vị trí trong danh sách.
- Capture native dùng profile riêng: `artifacts/heroes-hover.png` có 8 portrait khi hover vùng đáy; `artifacts/heroes-recruit-insufficient.png` có giá $250 và trạng thái thiếu tiền; `artifacts/heroes-fire-game.png` chụp smoke test DOM 540 frame, app thoát mã 0.
- Kiểm tra hash `python tools/source_integrity.py` xác nhận 18.595 file nguồn còn nguyên vẹn. Những kết quả này chưa chứng nhận hình/âm thanh tương đương từng frame với Flash.

