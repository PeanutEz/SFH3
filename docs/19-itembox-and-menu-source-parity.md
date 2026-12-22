# Heroes, Inventory, Store: ItemBox và lớp che roster

Lượt này thay phần thẻ/tooltip đã được thích ứng ở báo cáo17–18 bằng cấu trúc
nguồn. Các mô tả cũ về popup đặt cạnh lưới, All items, số lượng category và
card tự chia header không còn mô tả đường vẽ đang chạy.

## Bằng chứng và các đường vẽ đã đối chiếu

| Vùng | Nguồn đọc lại | Runtime mới |
|---|---|---|
| Khởi tạo thẻ | `SFH3_datas/scripts/ItemBox.as::Init/InitGun/InitPerk` | Phân biệt 4 mode idle1/2/3/4; nền rarity/type/armor, gun/dual registration, DEFAULT/none, stars và cảnh báo level theo source. Grid Init có hệ số màu0.8; Heroes gọi trực tiếp InitGun/InitPerk, chỉ dim sau khi đóng. |
| Timeline mở/đóng | Symbol2380, đủ47 frame; `setOpen`, `EnterFrame`; symbol2346 | Chạy nhãn open/close và ma trận từng frame ở30Hz; vị trí/scale easing0.5; súng bob theo110 frame hover nguồn. Giữ hitbox ở ô gốc, không mở rộng thành nút mua/trang bị tự thêm. |
| Popup súng | `ItemBox.as::InitGun/compareGun/setStat`; symbol2377 frame1 | Vị trí tên, DPS, impact/fire rate/accuracy/ammo, các bar/arrow, sao, rarity, type icon, mô tả và giá từ field nguồn. So sánh dùng giá trị chưa làm tròn và chung maximum impact. Giá trị3 chữ số dùng scaleX0.65 đúng nguồn. CUSTOM có mô tả vàng và glow đen; BROKEN có mô tả đỏ. |
| Popup perk/mod | `ItemBox.as::InitPerk`; symbol2377 frame2; `Stats_Perks.as::setType` | Dùng tên/armorname, mô tả, màu/tag đúng type, icon với pivot/scale nguồn và giá mua/bán khi có. Trait, flaw, streak, perk khóa và hai mod Heroes dùng cùng renderer. |
| Mask | Symbol2380 có2 mask2170;2170 chứa shape224 fill-alpha0 | Mask dùng hình học path, không lấy alpha0 của hình hit-test làm coverage. Mọi lớp, kể cả chữ và chỉ số, được cắt trước khi ghép. Test raster kiểm tra khả năng nhìn thấy và không lọt mask qua các frame mở/đóng của hai loại súng. |
| Heroes | `Menu.as:875–980,1574–1637`; symbol2470/2447 | Giữ13 placement nguồn, gồm trait/perk scale0.5343, grow0.9, offset+50 ở cột đầu và armor offset−40. Thẻ mở tại vị trí gốc thay vì bảng bên cạnh; không còn tooltip perk tách rời. |
| Inventory/Store | `Menu.as:1140–1320,1692–1743,2268–2425` | 24 ô/4 cột và12 offer/2 cột; Store.cont vềx503 đúng EnterFrame. Đẩy thẻ ở mép theo chỉ số nguồn, kể cả ánh xạ store i→2i+(i%2). Bỏ All items/count/page label ở kho bình thường. Giữ pager chỉ để đọc save cũ vượt24 item/category. |
| Cột loại đồ | Symbol2580 frame1/2, bt2338 over; `Menu.Init` | Chữ đen font Book14 của nguồn, icon trắng, trạng thái chọn và hover từ source. Dòng đã chọn/khóa không còn hit; toàn dòng khóa được giảm alpha. Unequip có glyph gun13 và trạng thái Inventory Full. |
| InfoBox | `Menu.as:1486–1530`; `Stats_Info.as`; symbol2547 frame1/3/5 | Một tooltip nguồn với anchor/frame/field nguồn, box cao theo số dòng và fade0.1/−0.3. Bỏ tooltip category tự thêm đè lên InfoBox. |
| Xác nhận và thưởng | `GetItem.as::InitItem/setBuy/setSell`;2408 item matrix | Buy/Sell/Get dùng ItemBox mở tại(395.5,338.6), scale1.2, cùng thẻ với lưới; jackpot giữ depth modal của slot machine. Nút trả lời và transaction hiện có được giữ. Sau mua ở lại Store và bỏ offer, đúng GetItem.MouseDown, thay cho việc tự chuyển sang Inventory/all-items. |
| Roster và footer | Menu2913: heroCont depth1239; footer ở trên, fields depth1659/1661 | Tách footer gốc và vẽ trên portrait khi roster thu vềy572; hitbox portrait bị cắt ởy572. Footer và phần DAY/FUNDS đọc rõ có depth riêng, tránh thứ tự texture làm chữ cũ nổi lên. |

## Pipeline, kiểm tra và bản giao

`tools/prepare_itembox.py` xuất `itembox.json`, ma trận, mask, icon và atlas
glyph từ TTF gốc. Không sửa file trong `SFH3_datas` và không vá generated PNG.
Full pipeline gọi converter sau `prepare_commerce.py`. `run.ps1` và
`package.ps1` yêu cầu cả `ui_panels` và `itembox`, tránh chạy với bộ asset cũ
thiếu card. Các converter được chạy lại, xác nhận asset/source rồi ghi cache;
entry `run.ps1 -PrepareAssets` được thử với profile riêng và capture hữu hạn.

Tests đối chiếu toàn bộ47 display list, ma trận/alpha/mask,13 placement Heroes,
font/field/glyph,342 gun variant, cả4 mode, easing/mép lưới và đường mua/bán.
Ảnh native dùng profile fixture riêng: roster thu/mở, gun/perk/armor Heroes,
Inventory đầu/cuối lưới/category tooltip, Store đầu/cuối lưới và Sell prompt.
Kết quả cuối, hash EXE/asset và ZIP: `artifacts/itembox-delivery.json`;
log và ảnh cùng tiền tố `itembox-`.

## Giới hạn xác nhận

Chưa chạy phép so frame/pixel trực tiếp với executable Flash. Geometry và màu
đầu vào lấy từ source; raster glyph TTF, Gaussian glow và blend alpha của GPU
còn có thể khác Flash. Việc ghép các lớp trong ItemBox dùng sRGB; ghép texture
cuối lên nền Bevy vẫn có giới hạn linear blending. Footer DAY/FUNDS rõ chữ là
điều chỉnh được yêu cầu ở lượt trước, tiếp tục được giữ. Không tuyên bố parity
100% hoặc thay đổi các giới hạn gameplay đã công bố ở báo cáo07/16.
