# Inventory, Store, Workshop và thanh trạng thái — 2026-11-02

Yêu cầu tiếp theo bổ sung ba trang quản lý đồ và làm rõ DAY/FUNDS trong ảnh.
Lượt này giữ các sửa Tab/portrait/Heroes của báo cáo17, không sửa nguồn gốc
hoặc profile chơi thật.

## Đối chiếu và sửa

| Vùng | Nguồn | Kết quả |
|---|---|---|
| Cột loại đồ | Menu.as nhánh inventory/heroesInv/workshopInv; symbol2580 frame1/2 | Dùng gradient/nút, icon và font14 Book của nguồn; trạng thái chọn vàng, khóa theo slot/class. Giữ số lượng và All items như tiện ích của port. |
| Lưới Inventory/Store | Menu.as:1180–1320; ItemBox2380 idle1 | Bỏ bảng phủ xám, bỏ các ô rỗng giả. Giữ nền cảnh, nền rarity/type/armor và khung2170; không thêm tên vào ô mà nguồn chỉ hiện súng/stars/level. |
| Súng trong ô | ItemBox.as InitGun; clip_depth12 của2380 với mask2170 | Giữ reg_menu và single/dual matrices; sinh342 PNG cắt theo mask143×80. Súng dài không còn tràn sang ô bên cạnh. |
| Thông tin khi hover | ItemBox.stats2377 frame1, nền/bg2189 | Dùng bảng thông số và track gốc, trường chữ/value thật, dấu sao nâng cấp và so sánh xanh/đỏ. Giữ khung đọc thông tin cạnh lưới để không che các offer khác. Có backing kín để chữ nền không xuyên qua. |
| Workshop nâng cấp | Menu.as:1324–1388; upgradebox2759 frame1–4, label2745 | Bỏ hai bảng xám tự thiết kế. Dùng art gốc cho chọn súng, odds/cost, thiếu tiền, tối đa và khóa đầu campaign; không thêm nút Upgrade thứ hai ngoài nút nguồn. Giữ transaction và UpgradeDisplay. |
| Blueprint | Menu.as::rhymeMereDesire, ItemContainer2345 blueprint1/2/3 | Sinh đủ55×3 trạng thái owned/built/not found, dùng gun và title gốc, INVERT trên lower depths, stamp BUILT ở phía trên. Mỗi trang5 thẻ theo bước75px nguồn; giữ điều hướng trang để đi tới toàn bộ55 blueprint. |
| DAY/FUNDS | Yêu cầu đọc dễ hơn, thay đổi có chủ đích | Bỏ quầng chữ nướng sẵn bằng một dải nền dịu, nhãn đậm rõ và ô số tương phản. Giữ cyan cho ngày, vàng cho tiền, không glow; tiền có dấu hàng nghìn. Animation tiền vẫn dùng cùng counter, không thay giá trị save. |

`tools/prepare_commerce.py` đọc SWF và PNG native đã sinh để tạo catalog,
các state/crop và năm plate liên quan. Full `prepare_assets.py` gọi converter
này sau khi UI/panel/weapon catalog hoàn tất. Không vá tay generated assets.

## Kiểm chứng

Các log cuối có tiền tố `artifacts/commerce-`, kết quả và hash bản giao trong
`artifacts/commerce-delivery.json`. Kiểm tra gồm workspace Rust, Python,
asset validation, source-integrity, ảnh native Inventory/Store/Workshop với
profile fixture riêng, và chạy EXE trong thư mục đóng gói.

Trong kiểm tra tích hợp, một lượt chuẩn bị asset bị ngắt trước khi pipeline
hoàn tất đã ghi lại manifest Factory dạng slice, thiếu cờ CTF. Test catalog
bắt được lỗi; đã tạo lại Factory bằng `prepare_maps.py --map factory` và kiểm
tra lại13 map. Package chỉ lấy cây asset sau kiểm tra cuối.

## Giới hạn hình ảnh còn lại

Đây chưa phải phép so trực tiếp với Flash executable. Trang dùng art, shape,
palette và dữ liệu nguồn, nhưng vị trí/khung thông tin hover, paging, lượng đồ,
All items và footer đọc rõ là lựa chọn trình bày của port. Kích thước thẻ mở
được điều chỉnh để không che lưới; easing/filter/font raster chưa được chứng
nhận giống từng pixel. Blend INVERT của blueprint được làm trong converter;
GPU alpha vẫn có giới hạn sRGB đã ghi ở báo cáo17.
