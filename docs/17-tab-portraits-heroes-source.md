# Tab, portrait HUD và Heroes — 2026-11-02

Đối chiếu theo hai ảnh người dùng gửi. Ba agent kiểm tra bảng điểm, portrait
và Heroes; nhánh tích hợp tiếp quản phần còn dang dở khi agent hết lượt,
kiểm tra lại và build bản giao. Không sửa `SFH3_datas`, không thử bằng save thật.

## Những phần đã sửa

| Phần | Nguyên nhân / bằng chứng nguồn | Sửa |
|---|---|---|
| Chữ phía sau bảng Tab | `main.rs::present` tiếp tục dựng bảng `SOLDIER/YOU/BOT`; HUD lại cho label đó hiện, trong khi OriginalUi đã vẽ ScoreBar. `Hud.as:286–305`, `MatchSettings.as:454–524`, `ScoreBar.as:29–76` chỉ dựng một bảng. | Xóa nội dung và ẩn label cũ; HUD ẩn toàn bộ label cũ. Test giữ, nhả, mở lại Tab xác nhận chỉ một bảng. |
| Đầu trong ô squad nhỏ | `gameplay_actor::head_tile` tự fit toàn bộ đầu vào 37×37. Source2076 dùng head scale **1.4733581543**, vị trí **(-6.2,11.25)**, mask2060 **[-19.3,19.6]×[-19.95,19.95]**. `Hud.as:212–226` gọi `Stats_Classes.setSkin` cho chính tile đó. | HUD dùng chung compositor tile2076 với Heroes, giữ đầu/face/skin/hair/costume của hero và crop theo mask, không tự fit. Giữ anchor đủ 5 slot, kể cả slot5 x517.55. |
| Màu nền portrait quá chói | Shape2059/2072/2073/2074 có nền đỏ/cam/vàng/xanh alpha76/255. GPU blend tuyến tính làm xanh trên đen hiện khoảng148/255 thay vì76/255 của blend sRGB. | Chỉ alpha lớp nền được bù bằng sRGB→linear; màu pixel tóc/da/trang phục giữ nguyên. Đây là phép bù chính xác trên nền đen, xấp xỉ trên cảnh màu khác, chưa phải renderer Flash đầy đủ. |
| Khung chọn và nút tuyển | Native outline và hình người/plus tự vẽ khác source2069/2075. Source2069 có radial burst rộng nhưng chỉ hiện trong mask2065 khoảng40×40. | Dùng shape nguồn, crop theo mask để vòng chọn không bị thu nhỏ bởi bounds142px của radial burst. |
| Hai bảng Heroes | Native panel/row/header che art gốc và tự thêm READY, XP, Colour, tên súng/DEFAULT, viền swatch. Source Menu box_left2470 tại(0,136), box_right2447 tại(800,136). | Dùng bảng và divider nguồn, source text fields/font/màu, icon stat, thanh XP/stat, swatch với alpha chọn1/không chọn0.5. Bỏ các nhãn/khung tự thêm. |
| Ô súng/perk/mod | `ItemBox.as::InitGun/InitPerk`, idle2/idle4: alpha nền51/256, rarity/type/armor frame, scale riêng của item. | Giữ hình nền loại/rarity, glyph DEFAULT/none, lock và selection gốc. Súng dùng texture native và reg_menu, single/dual matrices nguồn thay cho fit128×64. Không thêm tên/default weapon giả vào ô rỗng. |
| Status/dismiss/roster | Menu source mc_status2435, bt_dismiss2446, heroCont2473, selected2069, recruit2075. | Dùng art và typography nguồn, chỉ hiện status/dismiss theo trạng thái; giữ tên hero và thao tác save hiện tại. |
| Bấm khi bảng Heroes đang trượt | Art có easing nhưng hitbox sidebar đứng ở tọa độ cuối. | Hitbox theo cùng offset với art, hover đổi về hệ tọa độ local; không cộng dồn offset sau redraw. Rename kiểm tra vùng bấm đang hiển thị. |
| Hover perk khóa | Thẻ vẽ lock nhưng tooltip lộ tên perk thật. `Menu.as:952–957` dùng lock0/1/2 cho ItemBox chưa đủ level. | Hover dùng cùng lock ID; tooltip dùng source stats frame2 và trường chữ nguồn. |

## Pipeline và kiểm chứng

`prepare_ui_panels.py` xuất các mảnh source riêng có pivot và text node ở
tọa độ stage; `prepare_weapon_variants.py --item-layout-only` cập nhật ma trận
ItemBox cho toàn bộ342 variant mà không render lại texture không đổi.
Các output đều sinh qua converter. Lệnh `./run.ps1 -PrepareAssets` tiếp tục
là entry point đầy đủ; cache được ghi lại sau các converter độc lập.

Test Rust bao gồm lỗi bảng Tab chồng, crop/màu source2076, marker cleanup/cache
HUD, single/dual weapon registration, font/hitbox nguồn Heroes, chuyển động
sidebar và hitbox không trôi qua redraw. Test Python đối chiếu font/vị trí
trực tiếp với SWF, crop selected/default glyph và ma trận đủ342 variant.

Kết quả build, test, ảnh native và hash bản giao nằm trong
`artifacts/portraits-delivery.json`; log của lượt này có tiền tố `portraits-`.

## Giới hạn

Chưa có phép so frame/pixel trực tiếp với Flash executable. Bù alpha trên nền
cảnh màu khác vẫn xấp xỉ; glow nền roster, font raster và chuyển động mở rộng
ItemBox chưa được chứng nhận pixel parity. Những giới hạn gameplay/physics/CTF
đã nêu ở báo cáo16 vẫn còn; lượt này tập trung ba lỗi hình ảnh người dùng gửi.
