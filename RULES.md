# RULES — luật trận đấu và AI của SFH3

Lập ngày 2026-12-22 trên commit `e583294c`. Người dùng duyệt ngày 2026-12-22, gồm mọi đề nghị ở mục 9. Mục 8 mô tả code **trước khi sửa**; kết quả sau khi sửa nằm trong `TEST_REPORT.md`.

## 0. Chuẩn để đối chiếu

- Yêu cầu để trống mục "nguồn luật đúng", nên file này lấy mã ActionScript gốc trong `SFH3_datas/scripts/` làm chuẩn. Code Rust hiện tại **không** được dùng làm chuẩn.
- Mỗi luật có mã (`M-01`, `D-03`…) để test ở bước 3 trỏ về.
- Tên file `.as` là file trong `SFH3_datas/scripts/`; số sau dấu hai chấm là số dòng.
- Chưa chạy được bản Flash gốc, nên mọi kết luận là "khớp mã gốc", không phải "khớp bản Flash khi chơi".

Đây là game bắn súng thời gian thực, không có lượt đi. Các từ trong yêu cầu được hiểu như sau:

| Yêu cầu | Trong SFH3 |
|---|---|
| Lượt, nước đi | Một tick, 1/30 giây |
| Đi trước | Lính có số thứ tự nhỏ hơn, được xử lý trước trong cùng tick; và phe 1 so với phe 2 |
| Thời gian mỗi nước | Thời gian máy tính xử lý một tick; phải dưới 33,3 ms |
| Mức độ AI | Cấp (level) của lính địch; xem mục 7 |

## 1. Thứ tự xử lý trong một tick

Nguồn: `Game.as` `EnterFrame`, `AI.as:229-330`, `Unit.as` `UnitEnterFrame`.

- **T-01** Tạm dừng: không cập nhật trận, chỉ HUD.
- **T-02** Thứ tự pha: turret → lính theo số thứ tự → đồng hồ vật phẩm → đạn bay → hiệu ứng → điểm chiếm cứ → nước.
- **T-03** Trong lượt của mỗi lính: ngắm và bắn → trạng thái (cháy, độc, hồi máu…) → súng → di chuyển → nhặt đồ, chiếm điểm, cướp cờ.
- **T-04** Đạn tia và cận chiến gây sát thương ngay trong lượt của người bắn (`Bullet_Line_Basic.as`, `Bullet_Melee_Basic.as`). Đạn bay (`Bullet_Proj_*`) di chuyển ở pha đạn. Vì vậy khi hai lính cùng bắn hạ nhau bằng đạn tia, lính có số nhỏ hơn thắng.
- **T-05** Lính chết chỉ đếm giờ hồi sinh. Lính đóng băng chỉ cập nhật trạng thái rồi thoát, **không** ngắm, bắn, di chuyển, nhặt đồ, chiếm điểm hay cướp cờ (`AI.as:294-297`).
- **T-06** Trước khi trận bắt đầu (`gameStarted`): không bắn, không di chuyển, không chiếm điểm; vẫn ngắm được.

## 2. Thắng, thua, hòa

Nguồn: `MatchSettings.as` `updateScores`, `Score.as`, `Stats_Misc.as` `gameModes`.

| Chế độ | Phe | Điểm mặc định | Mức điểm chọn được | Cách ghi điểm |
|---|---|---|---|---|
| `dm` | Không | 10 | 5, 10, 15, 25, 50 | Hạ địch +1 |
| `tdm` | 2 | 25 | 10, 15, 25, 50, 100 | Hạ địch +1 cho phe |
| `ctf` | 2 | 3 | 3, 5, 7, 10, 15 | Mang cờ địch về nhà +1 |
| `dom` | 2 | 50 | 50, 75, 100, 150, 200 | Mỗi điểm đang giữ +1 sau mỗi 90 tick |
| `one` | Jug đấu còn lại | 10 | 5, 10, 25, 50, 100 | Hạ địch +1 |
| `gg` | Không | 15 | 10, 15, 25, 50, 75 | Hạ địch +1, đổi súng |
| `tgg` | 2 | 25 | 10, 15, 25, 50, 75 | Hạ địch +1, cả phe đổi súng |

- **M-01** Chế độ hạ địch: điểm = số hạ − tự sát − hạ đồng đội. Điểm có thể âm.
- **M-02** `ctf`, `dom`: hạ địch, tự sát và hạ đồng đội không đổi điểm.
- **M-03** Chế độ cá nhân (`dm`, `gg`, `one`): ai đạt mức điểm trước thì trận kết thúc; người chơi thắng khi chính họ đạt.
- **M-04** Chế độ phe: tổng điểm phe đạt mức thì trận kết thúc. Phe 1 được xét trước, nên nếu hai phe cùng đạt trong một lần xét thì phe 1 thắng.
- **M-05** Kết quả đầu tiên được giữ, các lần gọi sau bị bỏ qua (`gameEnded`). Sau khi kết thúc, lính vẫn đánh nhau trên nền nhưng điểm không đổi.
- **M-06** **Không có hòa và không có giới hạn thời gian** trong bản gốc.
- **M-07** Đa mạng: hai lần hạ cách nhau tối đa 105 tick. Chết thì chuỗi hạ và điểm streak về 0; perk `streak2` giữ điểm streak cho bot.
- **M-08** Điểm streak mỗi lần hạ là 1, nhân `streak0` 0,8, `streak1` 1,2, `streak2` 0,5. Không cộng thêm khi streak đã sẵn sàng.

### Luật riêng từng chế độ

- **C-01** Cướp cờ: chạm cờ địch khi chưa mang cờ. Khi đó mất tàng hình và chuyển sang súng phụ (`NodeCtfFlag.as:49`).
- **C-02** Ghi điểm khi mang cờ địch về chỗ cờ nhà. Cờ nhà **không** cần đang ở nhà.
- **C-03** Người mang cờ chết: cờ về chỗ cũ ngay.
- **C-04** Mỗi trận có 50% đổi chỗ cờ và chỗ hồi sinh của hai phe (`Arena.as:672-677`).
- **P-01** Chiếm điểm: cờ ở vị trí −65. Mỗi lính địch trong vùng ±120 × ±100 đẩy +1 mỗi tick; mỗi lính phe chủ kéo −1, không thấp hơn −65.
- **P-02** Vị trí đạt −10 thì đổi chủ và đặt lại −15. Điểm thưởng sau đó tính cho người vừa chiếm.
- **J-01** One Man Army: đầu trận chọn ngẫu nhiên một Jug. Jug ở phe 2, mọi người khác ở phe 1.
- **J-02** Jug to thêm 0,3, được hồi đầy máu, chỉ nhận 70% sát thương.
- **J-03** Ai hạ Jug thành Jug mới. Jug tự sát thì chọn ngẫu nhiên lính khác còn sống và đã hết bảo vệ hồi sinh.
- **G-01** Gun Game: súng theo điểm hiện tại, giới hạn trong thang súng; súng có dấu `$` là độ hiếm 3; đạn dự trữ vô hạn; không có súng phụ. `tgg` đổi súng cả phe.
- **G-02** Mỗi súng mới quay 5 nâng cấp, mỗi nâng cấp 10% (`GunInfo`), kể cả trong Gun Game.

## 3. Hồi sinh và vật phẩm

- **R-01** Chờ 150 tick; `spawn0` +60, `spawn1` −60 (`Unit.as:458-466`). Đếm về 0 rồi hồi sinh ở tick sau, tức 151 tick (`AI.as:249-279`).
- **R-02** Chỗ hồi sinh chọn **đều** trong danh sách; `ctf` dùng danh sách riêng của phe. Vị trí lệch ngang ±5.
- **R-03** Vừa hồi sinh: miễn sát thương, không bắn và không di chuyển, cho tới khi hết hoạt cảnh.
- **R-04** Hồi sinh thì đầy máu, giáp về 0, hết hiệu ứng, súng trở về trang bị ban đầu.
- **R-05** Perk `love`: mô tả ghi đồng đội gần đó hồi sinh nhanh gấp 3, nhưng code gốc **cộng** 2 tick mỗi tick (`AI.as:256-273`), nên đồng đội không hồi sinh chừng nào người có perk còn đứng gần xác (dưới 200). Đây là lỗi của bản gốc.
- **K-01** Vật phẩm máu, giáp, đạn: loại thường 50%, loại lớn 100%; `pickup1` ×1,4, `pickup0` ×0,7. Vùng nhặt x ±40, y −80 đến +70, không tính biên.
- **K-02** Vật phẩm xuất hiện lại sau thời gian riêng × 30 tick. Perk `energy` không nhặt được đạn.

## 4. Sát thương

Nguồn: `Status.as` `damage` (từ dòng 240). Thứ tự áp dụng:

- **D-01** Bỏ qua nếu nạn nhân đã chết hoặc đang được bảo vệ hồi sinh, trừ sát thương cưỡng bức.
- **D-02** `luck1` 5% tránh; `dodge` 7% tránh.
- **D-03** Người bắn cấp 0: ×0,5.
- **D-04** Tự gây: bot ×0,3 (súng nhóm 9 là 0), nhân `selfDmg` của súng, `self0` 1,25, `self1` 0,6. Bot đang thuộc phe 1 hoặc 2 còn bị ×0,3 lần nữa (`Status.as:311`).
- **D-05** Nạn nhân là người chơi: ×(0,6 + 0,4·d). `d` = phần nguyên của cấp/30, nên bằng 0 khi cấp dưới 30.
- **D-06** Bot bắn bot trong campaign: nạn nhân phe 1 ×(0,6 + 0,4·d), phe khác ×(0,7 + 0,3·d). Ngoài campaign luôn ×(0,7 + 0,3·d).
- **D-07** Người chơi bắn bot: không bị nhân giảm. Người chơi được lợi thế này có chủ đích.
- **D-08** Trúng đồng đội: ×0,3 (`Status.as:378`); nếu người bắn là bot thì ×0,3 lần nữa (`Status.as:311`). Đạn thẳng xuyên qua đồng đội, chỉ nổ lan mới trúng.
- **D-09** Bạo kích và bắn đầu không cộng dồn: bắn đầu ×(1,4 + `headDmg`), nếu không thì bạo kích ×(1,3 + `critDmg`).
- **D-10** Nổ lan: tâm nổ cách (x, y−45) dưới bán kính và điểm cách tâm 10 px về phía nạn nhân không phải tường.
- **D-11** Giáp hấp thụ trước, phần dư trừ vào máu. `adren` giữ lại 1 máu nếu trước đòn đó còn trên 20 máu và trên 30%.
- **D-12** Một lần quay ngẫu nhiên cho mọi hiệu ứng: cháy 60 tick, độc 300, lạnh 60, điện 60. Không áp lên chính mình.
- **D-13** Cháy, độc gây sát thương mỗi 10 tick. Lạnh liên tục 60 tick thì đóng băng 60 tick.
- **D-14** Hồi máu 1% mỗi 9 tick sau 90 tick không trúng đòn; `regen2` mỗi 3 tick, `regen0` không hồi, `regen1` không phải chờ.

Chỉ số từng súng, perk và lớp nhân vật lấy thẳng từ `Stats_Guns.as`, `Stats_Perks.as`, `Stats_Classes.as`; không chép lại ở đây.

## 5. Dựng trận

- **S-01** Campaign: cấp địch = làm tròn(yêu cầu × ngẫu nhiên 0,8–1,2), giới hạn 1–35, rồi cộng `raiseLvl` (`MatchSettings.as:172-181`).
- **S-02** Daily: yêu cầu + ngẫu nhiên 1–2, làm tròn, giới hạn 1–35. Custom: cấp chọn × ngẫu nhiên 0,8–1,2, giới hạn 1–35.
- **S-03** Lớp của địch được bốc ngẫu nhiên **độc lập** cho từng lính, nên có thể trùng (`UT.randEl`).
- **S-04** Custom chế độ phe tối đa 5 địch, chế độ cá nhân tối đa 9.

## 6. AI bot

Nguồn: `AI.as`. "Chỉ số" là aim, mobility, aggression của lính, chạy từ 1 đến 9.

- **A-01** Quét mục tiêu mỗi 13 tick, lệch pha ngẫu nhiên giữa các bot.
- **A-02** Chỉ chọn địch còn sống, hết bảo vệ hồi sinh, không tàng hình hoàn toàn, trong tầm và không bị tường che. Lấy địch **gần nhất**.
- **A-03** Tầm phát hiện = nhỏ hơn giữa tầm súng và (tầm nhìn − 100 + độ ồn của địch), sàn 100. Địch bị `tag` cộng 150.
- **A-04** Không có lính nào thì nhắm turret địch thấy được.
- **A-05** Xác suất bắn mỗi tick = (0,06 + 0,006 × tốc độ bắn) × hệ số aggression. Súng nhóm 9 luôn bắn.
- **A-06** Địch trong tầm cận chiến + 30: đổi sang vũ khí cận chiến nếu có.
- **A-07** Streak sẵn sàng thì dùng.
- **A-08** Đi theo đồ thị waypoint, chọn ngẫu nhiên nhánh kế. Kẹt 120 tick thì tìm lại waypoint gần nhất cùng tầng.
- **A-09** `ctf`: mỗi lần tới waypoint có 30% bắt đầu đường tới cờ địch, chọn ngẫu nhiên trong 6 đường ngắn nhất. Mang cờ thì đi về nhà.
- **A-10** `dom`: dừng 30–240 tick trong điểm chưa thuộc phe mình.

## 7. Mục tiêu của từng mức độ AI

Bản gốc **không** có "AI dễ/khó" riêng. Độ khó chỉ đổi **cấp** của địch; cấp đổi chỉ số, còn chỉ số đổi hành vi.

| Độ khó | Cấp yêu cầu ở màn `n` (đếm từ 0) |
|---|---|
| FUN | 0 (sát thương gây ra ×0,5) |
| NORMAL | làm tròn lên((n+1) × 0,3) |
| HARD | mức NORMAL + 10 |
| INSANE | 30 (không còn bị giảm sát thương ở D-05, D-06) |

| Hành vi | Chỉ số 1 | Chỉ số 9 |
|---|---|---|
| Hệ số bắn (aggression) | 1 | 4 |
| Tốc độ xoay ngắm mỗi tick (aim) | 0,09 | 0,9 |
| Tầm nhìn (aim) | 400 | 650 |
| Hệ số thời gian đứng chờ (mobility) | 0,8 | 0,2 |

Mục tiêu đề nghị cho bước 3, đấu `tdm` 5v5 cùng đội hình, đổi phe:

- **L-01** Cấp cao hơn 2 bậc trở lên: cận dưới khoảng tin cậy 95% của tỷ lệ thắng phải trên 50%.
- **L-02** Cấp cao hơn 10 bậc trở lên: cận dưới phải trên 80%.
- **L-03** Cùng cấp, đổi phe và đổi chỗ người chơi: khoảng tin cậy 95% của tỷ lệ thắng phe 1 phải chứa 50% hoặc lệch không quá 3 điểm phần trăm.

## 8. Đối chiếu code hiện tại

Đo bằng chương trình thử tạm nằm ngoài repo, dùng thẳng `sfh_core` và map thật. "Đã chạy" là có số liệu; "Đọc code" là mới thấy qua so hai phía, cần test ở bước 3.

### 8.1 Chỗ lệch với bản gốc

| Mã | Luật | Lệch gì | Chứng cứ | Ảnh hưởng |
|---|---|---|---|---|
| X-01 | T-05 | Lính đóng băng vẫn nhặt đồ, cướp cờ, chiếm điểm (`lib.rs:1823`, `lib.rs:2130`) | Đã chạy: cả ba đều xảy ra với lính đóng băng 60 tick | Vừa |
| X-02 | R-02 | `ctf` chọn chỗ hồi sinh không đều (`lib.rs:3397`) | Đã chạy 24.000 lần trên `street`: 4 chỗ khoảng 4.000 lần, 4 chỗ khoảng 2.000 lần. Theo số nút, 12/13 map bị; chỉ `junkyard` chia đều | Vừa |
| X-03 | M-08 | Hạ địch sau khi đã chết: điểm streak bị xóa lúc hồi sinh, bản gốc giữ | Đã chạy: 1 lúc đang chết, 0 sau hồi sinh | Nhỏ |
| X-04 | J-02 | Người đang chết mà thành Jug thì mất phần to thêm sau hồi sinh | Đã chạy: 0,3 thành 0 | Nhỏ |
| X-05 | R-01 | Hồi sinh sau 150 tick, bản gốc 151 | Đã chạy: chết tick 20, hồi sinh tick 170 | Rất nhỏ |
| X-06 | D-06 | One Man Army trong campaign (3 màn): bot bắn nhau ở phe 1 nhân 0,7, bản gốc 0,6 (`lib.rs:3075`) | Đọc code | Nhỏ |
| X-07 | S-03 | Địch được chia đều các lớp, bản gốc bốc độc lập (`mission_runtime.rs:158`) | Đọc code; ghi chú trong code cho thấy là chủ ý | Vừa |
| X-08 | G-02 | Súng Gun Game không quay nâng cấp | Đọc code | Nhỏ |
| X-09 | A-03 | Hệ số tầm nhìn ×1,3 tính lại theo súng đang cầm; bản gốc chốt theo súng ban đầu (`ai.rs:154`) | Đọc code | Nhỏ |
| X-10 | A-02 | Mục tiêu vừa chết: bot ngắm chỗ chết, bản gốc ngắm theo xác tới lần quét sau | Đọc code | Rất nhỏ |
| X-11 | D-09 | Súng `noHead` kèm `aimbot` hoặc `magnet`: bản gốc vẫn tính là bắn đầu cho perk `head0`/`head1` (`Status.as:448-481`), port bỏ | Đọc code | Rất nhỏ |
| X-12 | C-01 | Cướp cờ khi đang cầm súng streak: port ép sang ô súng phụ, bản gốc giữ súng streak | Đọc code | Nhỏ |
| X-13 | T-02 | Port xử lý trạng thái sau khi mọi lính đi xong, turret sau đạn bay, vật phẩm và mục tiêu ở cuối tick | Đọc code | Nhỏ, có thể đổi người thắng khi sát nút |
| X-15 | R-05, `aura` | Trong One Man Army, perk `aura` và `love` không chạy; bản gốc chạy vì mọi người đều có phe (`Status.as:1092`, `AI.as:264`). Port chỉ xét chế độ phe (`abilities.rs`, `update_abilities`) | Đọc code | Nhỏ |
| X-14 | A-09 | Cách bot tìm đường tới cờ là bản viết riêng của port | Đọc code, `docs/12`, và số liệu 8.3 | **Lớn** |
| X-16 | C-01 | Bot chết khi streak còn đang chạy: bản gốc không xóa bộ đếm (chỉ người chơi gọi `endKillstreak`, `Unit.as:467-469`), nên chưa có streak mới tới khi đếm hết; port xóa khi hồi sinh. Phát hiện ở bước 4, sửa theo Q1–Q3 | Đọc code, test fail trước | Nhỏ |
| X-17 | C-01 | Hết đạn súng streak: bản gốc luôn về súng chính (súng phụ nếu đang giữ cờ, `Guns.as` `checkReload` đặt `curGun = null`), port về súng cầm trước đó. Phát hiện ở bước 4, sửa theo Q1–Q3 | Đọc code, test fail trước | Nhỏ |
| X-18 | One Man Army | Người giết Jug khi chính mình đã chết (hạ nhau cùng lúc): port vẫn hồi đầy máu cho xác. Bản gốc `heal(999)` bỏ qua lính đã chết (`Status.as:186-191`) | Đã chạy: 47/546 trận gặp trạng thái "chết mà còn máu" | Vừa |
| X-19 | A-09 | Ô hành động của bot (nhảy, cúi) trong 13 map rộng 164 px; đúng ra 85,5 px. Bộ trích đặt hai khung chữ của symbol 3020 sai chỗ nên nhân đôi bề rộng (`tools/prepare_assets.py`) | Đọc SWF: khung chữ nằm trong x 0–62, hình vuông x −1–68 | **Lớn** |

**Trạng thái (2026-12-22):** đã sửa X-01 đến X-19. X-14 viết lại theo `AI.as:101-325`; số đo trước và sau nằm trong `TEST_REPORT.md`.

Đặc điểm của dữ liệu gốc, giữ nguyên theo Q2: trên map `street`, bốn ô nhảy từ tầng dưới lên (hai ô `e`, hai ô `d`) kết thúc ở y = 902,06–904,06, còn chân bot trên sàn ở khoảng y = 904,5–905. Bot vì vậy không bao giờ ở trong ô và không lên được từ tầng dưới; trận `ctf` toàn bot ở đây luôn 0–0. **Quyết định (2026-12-22): giữ như gốc, không dời ô nhảy.** Màn `street` của bản gốc chỉ dùng `tdm`, `gg`, `tgg`. **Chưa rõ** Flash thật có đúng như vậy không, vì không có bản Flash để đối chiếu.

### 8.2 Có trong port, không có trong bản gốc

| Mã | Nội dung |
|---|---|
| E-01 | Giới hạn thời gian và kết quả hòa. Chỉ bật bằng tham số `--seconds` và công cụ kiểm tra, người chơi bình thường không gặp |
| E-02 | `bot_difficulty`: code ghi là hệ số bắn của bot nhưng **không được dùng**. Đã chạy: 0,25 và 3 cho kết quả giống hệt sau 3.000 tick. **Quyết định (2026-12-22): giữ lại, chưa nối vào AI** |
| E-03 | Khi Jug tự sát mà không còn ai hợp lệ, port bỏ qua; bản gốc lặp vô hạn (treo game) |
| E-04 | Tùy chọn tắt sát thương đồng đội (`friendly_fire`), mặc định bật như bản gốc |

### 8.3 Số liệu chạy thử

Quy mô nhỏ, chỉ để ước lượng. Bước 3 mới chạy đủ 10.000 trận.

| Phép đo | Kết quả |
|---|---|
| Cùng seed cho cùng kết quả | Đúng, 1 cặp, 3.000 tick |
| `tdm` cấp 20 đấu cấp 5, đổi phe | Cấp 20 thắng 156/156 |
| `tdm` cấp 10 đấu cấp 8, đổi phe | Cấp 10 thắng 209/260 (80%, khoảng 75–85%) |
| `tdm` cùng cấp 10, lợi thế phe 1 | Phe 1 thắng 512/1.040 (49%, khoảng 46–52%): chưa thấy lợi thế đi trước |
| `tdm` cùng cấp 10, phe có chỗ người chơi | Thắng 794/1.040 (76%, khoảng 74–79%) do luật D-05, D-07 |
| Trận không kết thúc, 6 chế độ ngoài `ctf` | 0/156 |
| Trận `ctf` không kết thúc | 16/26 sau 30.000 tick (khoảng 17 phút chơi) |
| Thời gian một tick, 6 chế độ ngoài `ctf` | Trung bình 7–17 µs |
| Thời gian một tick, `ctf` | Trung bình 223 µs, tệ nhất 31,9 ms (máy đang chạy nhiều luồng), sát ngưỡng 33,3 ms |

Hai điều cần nhớ khi mô phỏng:

- Bot ngồi chỗ người chơi vẫn được hưởng D-05 và D-07. Mô phỏng phải đổi chỗ này giữa hai phe, nếu không sẽ tưởng nhầm là lợi thế đi trước.
- Chưa biết bot bản gốc có hoàn thành `ctf` tốt hơn không, vì chưa chạy được bản Flash.

### 8.4 Khả năng test hiện nay

- Logic trận đã tách khỏi giao diện (`sfh_core` không phụ thuộc thư viện nào), dùng một bộ sinh ngẫu nhiên có seed và thời gian theo tick. Có 152 test.
- Còn thiếu cho bước 2:
  - Không tạo được trận toàn bot: bỏ chỗ người chơi thì chương trình dừng vì lỗi chỉ số mảng (`lib.rs:3076`, đã gặp khi chạy).
  - Trận thật dùng hai seed lấy từ đồng hồ (đội hình và trận) nhưng không thấy chỗ ghi lại, nên không tái hiện được. Thao tác người chơi cũng không được lưu.
  - Lệnh mô phỏng hiện có chạy một seed cố định, chưa chạy hàng loạt.

## 9. Chưa rõ, cần quyết định

| # | Câu hỏi | Đề nghị |
|---|---|---|
| Q1 | Mã ActionScript trong `SFH3_datas` có phải chuẩn đúng không? | Có |
| Q2 | Lỗi của bản gốc giữ hay sửa? Ví dụ R-05 (`love` làm chậm hồi sinh) và perk `bzap` thêm độc thay vì điện (`Guns.as:104-107`) | Giữ như gốc, trừ lỗi treo game E-03 |
| Q3 | X-01 đến X-13 và X-15: sửa cho khớp bản gốc? X-07 làm đội hình địch có thể trùng lớp | Sửa hết, mỗi lỗi một test fail trước |
| Q4 | X-14 `ctf`: viết lại tìm đường theo bản gốc? Có thể đổi rõ cách bot chơi | Có, rồi đo lại; giữ bản cũ nếu số trận xong giảm và báo bạn |
| Q5 | E-01 giữ cho công cụ test, E-02 bỏ? | Giữ E-01; đề xuất bỏ E-02 nhưng người dùng chọn **giữ `bot_difficulty`** |
| Q6 | Ngưỡng L-01 đến L-03 có đúng ý bạn không? | Dùng như trên |
| Q7 | Tải thư viện `proptest` và các thư viện nó cần từ crates.io, chỉ dùng khi test | Cho phép |
