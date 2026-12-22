# Đặc tả gameplay SFH3 cho bản viết lại bằng Rust

Ngày khảo sát: 2026-10-29. Trạng thái: đặc tả từ mã ActionScript và thư viện asset đang có; chưa chạy đối chiếu game gốc. Mục tiêu là giữ gameplay và hình ảnh sát bản gốc theo yêu cầu người dùng. Đây là tài liệu để triển khai và kiểm chứng, không phải xác nhận bản Rust đã tồn tại.

## 1. Cách đọc và mức độ chắc chắn

- **[V] Đã xác minh:** đọc được trực tiếp trong dữ liệu/mã gốc. Các số dòng dưới đây là số dòng file trong `SFH3_datas/scripts/` tại thời điểm khảo sát; phần lớn trỏ tới khai báo hàm chứa hành vi được mô tả, một số trỏ thẳng tới metadata/hằng/biểu thức cần kiểm tra.
- **[I] Suy luận:** kết luận hợp lý từ nhiều dấu vết nhưng còn cần chạy bản tham chiếu để xác nhận hành vi hiển thị/thời gian thực.
- **[U] Chưa xác minh:** cần trích xuất thêm hoặc đối chiếu runtime; không tự điền bằng thiết kế mới.
- **[R] Yêu cầu bản Rust:** quyết định triển khai/tiêu chí nghiệm thu đề xuất để tái tạo hành vi gốc. Không nhầm với thông tin đã có trong bản gốc.

Một giá trị đọc từ AS3 chứng minh cách mã được viết; không tự chứng minh mọi nhánh đều được dùng trong game thực tế. Khi decompile có biểu thức đáng ngờ, ghi thành vấn đề cần đối chiếu thay vì sửa ngầm hoặc coi là chủ đích.

## 2. Nhận dạng và vòng chơi

**GP-01 — Phạm vi game [V].** Mã tự nhận diện `Strike Force Heroes 3`, phiên bản `v20.8s`; không suy ra đây là bản phát hành mới nhất. `Main.Init` đặt canvas logic 800×600 và đăng ký chuột/bàn phím/`ENTER_FRAME` (`Main.as:47`). Đây là game bắn súng 2D nhìn ngang, nhân vật đi/nhảy giữa các sàn, ngắm bằng chuột và đấu với bot. `AI.EnterFrame` có hai nhánh human/bot (`AI.as:229`). Không thấy yêu cầu multiplayer qua mạng trong các hệ thống gameplay đã khảo sát; squad code chỉ cấu hình đối thủ bot (`MatchSettings.as:105`, `SD.readSquadCode`, `SD.as:698`).

**GP-02 — Vòng chơi [V/R].** Bản Rust phải tái tạo luồng: quản lý hero/trang bị → chọn mission/challenge, quick match hoặc daily → deploy squad → khởi tạo map/nhân vật/HUD → bắt đầu trận → chiến đấu, chết và respawn → đạt điểm thắng/thua → bảng kết quả → nếu thắng: xử lý EXP/tiền/phần thưởng/thể trạng → trở lại quản lý squad. Cơ sở: các trang `Menu.Init` (`Menu.as:409`), `MatchSettings.setupMatch` (`MatchSettings.as:105`), `Game.InitGame` (`Game.as:89`), `Game.startGame/endGame` (`Game.as:185`, `Game.as:191`), `Hud.InitEnd` (`Hud.as:300`), `PostGame` (`PostGame.as:67`). `Game.destroy` chỉ vào PostGame khi `hud.won`, còn thua/quit mặc định quay Menu; thắng stage cuối qua Cutscene rồi PostGame (`Game.as:619`, `Cutscene.as:147`). Không tự phát phần thưởng thắng khi thua hoặc quit. Điểm gọi chuyển cảnh trên timeline và trạng thái save trung gian vẫn cần đối chiếu runtime.

**GP-03 — Nhịp mô phỏng [V/R/U].** Metadata `[SWF(..., frameRate="30")]` cấu hình movie gốc chạy **30 FPS** (`Main.as:10`) [V]. Logic tăng timer theo từng `EnterFrame`, dùng nhiều hằng `30 * số_giây`; vật lý ragdoll đặt `m_timeStep = 0.03333333333333333` (`PhysWorld.as:20`) [V]. Bản Rust dùng **30 tick gameplay/giây** [R]. Chưa đo FPS thực tế, frame delivery, frame drops và thời gian animation trong runtime tham chiếu [U]; đây là khoảng trống đo kiểm, không phải chưa biết FPS cấu hình. Không nhân các hằng chuyển động theo delta time mỗi frame render. Render có thể chạy nhanh hơn, nhưng trạng thái gameplay phải tiến theo tick ổn định và cho phép ghi input/tick để đối chiếu.

**GP-04 — Thứ tự cập nhật [V/R].** `Game.EnterFrame` trả sớm khi pause, chỉ cập nhật HUD (`Game.as:202`). Sau các nhánh kịch bản đặc biệt, thứ tự chính là map particles → arena/camera → physics → killstreak entities → HUD → units → pickups → bullets → dọn bullet → effects → dọn effect → match score → radar → water (`Game.as:202`). `UnitEnterFrame` cập nhật status/gun/animation trước movement (`Unit.as:540`). Port giai đoạn đầu cần giữ thứ tự gây ảnh hưởng tới gameplay; thay đổi thứ tự phải có bằng chứng không đổi kết quả hoặc được ghi rõ trong nhật ký sai khác.

## 3. Điều khiển và squad trong trận

**GP-05 — Binding gốc [V/R].** Binding sau là mặc định cần giữ. Các phím debug trong AS3 không phải tính năng người chơi.

| Hành động | Binding | Nguồn |
|---|---|---|
| Đi trái/phải | A/D hoặc mũi tên trái/phải | `AI.doKey`, `AI.as:679` |
| Nhảy | W, mũi tên lên, Space | `AI.as:679`; `Movement.doJump`, `Movement.as:125` |
| Cúi/chạy cúi | S hoặc mũi tên xuống | `AI.as:679`; `Movement.EnterFrame`, `Movement.as:180` |
| Ngắm | Chuột trong tọa độ arena | `AI.as:229` |
| Bắn | Chuột trái; nhả chuột xóa shot latch | `AI.MouseDown/MouseUp`, `AI.as:632`, `AI.as:664` |
| Nạp đạn | R | `AI.as:679` |
| Đổi primary/secondary | Q, Shift hoặc con lăn | `AI.as:679`; `Game.MouseWheel`, `Game.as:614` |
| Dùng killstreak | E hoặc Ctrl | `AI.as:679` |
| Pause/resume | Esc hoặc P | `AI.as:679`; `Game.togglePause`, `Game.as:579` |
| Chuột phải | Theo tùy chọn: reload / killstreak / đổi súng | `AI.RightMouseDown`, `AI.as:645`; mặc định `SD.as:228` |

`pressedUp` chặn nhảy lặp do key repeat; nhả phím giải latch (`AI.as:679`, `AI.KeyUp`, `AI.as:902`). Aim human được làm mượt về vị trí chuột với hệ số 0.5 mỗi tick, không quay tức thời (`AI.as:229`). Vòng ngắm thể hiện recoil và khoảng cách (`AI.as:229`). [R] Input khi frozen, spawn, chết hoặc pause phải tuân theo guard từng hành động, không gom thành một điều kiện chung làm sai hành vi.

**GP-06 — Squad và đổi nhân vật [V/R].** Các chế độ team cho phép đội tối đa 5 slot trong UI hiện có, mission có số slot theo `team1`; FFA quick match/daily chỉ còn 1 slot (`Menu.as:409`). Slot rỗng dùng `-1`. `Game.InitGame` tạo units từ `useBots`, chọn unit đầu tiên làm player (`Game.as:89`). `Game.setPlayer` bỏ quyền điều khiển unit cũ, cập nhật HUD/camera/gun/status của unit mới (`Game.as:145`). Click chân dung squad trước hết focus một bot bằng `setPlayer(..., false)`; nút select mới trao điều khiển human (`Hud.as:416`). [R] Phải phân biệt **focus/theo dõi** với **điều khiển**, không tự đổi quyền ngay khi click portrait.

**GP-07 — Pause/focus loss [V/R].** Pause hợp lệ sau start và trước end; dừng animation units, ẩn aimer, mở menu pause; resume phục hồi (`Game.as:579`). Khi Flash mất focus, `Game.flashDeactivate` có xử lý pause và release keys (`Game.as:566`). Bản desktop cần xóa trạng thái phím/chuột khi mất focus để tránh bắn/chạy kẹt, và đối chiếu thời điểm pause với bản tham chiếu.

## 4. Di chuyển và va chạm map

**GP-08 — Controller nhân vật [V/R].** Nhân vật dùng controller riêng dựa trên bitmap mask, không dùng cùng rigidbody Box2D với xác chết. Hệ tọa độ gameplay là pixel, trục Y tăng xuống. Hằng mặc định ở `Movement.as:12`:

| Tham số | Giá trị gốc, trước modifier |
|---|---:|
| Gia tốc ngang mặt đất | 1.8 px/tick² |
| Phanh mặt đất | 1.7 px/tick² |
| Phanh khi cúi | 0.5 px/tick² |
| Gia tốc/phanh trên không | 1.4 / 0.4 px/tick² |
| Tốc độ ngang tối đa | 9.5 px/tick |
| Tốc độ ngang tối đa khi cúi | 4 px/tick |
| Gravity | 0.8 px/tick² |
| Vận tốc rơi tối đa | 20 px/tick |
| Xung nhảy | -13 px/tick |
| Nâng vị trí ngay lúc nhảy | -6 px |

`yDjump = 10` tồn tại trong khai báo nhưng **không đủ chứng minh double jump là hành động hỗ trợ**. `doJump` chỉ nhảy thường khi chưa jumping, không cúi, không climb/landHard/spawn (`Movement.as:125`). [R] Không tự thêm double jump, coyote time, dash hoặc jump buffering.

**GP-09 — Collision và bề mặt [V/R].** `Arena.Init` rasterize `wallMC` thành bitmap `wall` (`Arena.as:634`). `Movement.hitTest` đọc `getPixel32`, yêu cầu alpha đặc và có điều kiện lọc màu (`Movement.as:496`). Controller dò điểm chân/trần/hai bên, đẩy ra khỏi tường, điều chỉnh sàn theo bước 0.5 px; không phải kiểm tra AABB đơn thuần (`Movement.as:180`). Khi gặp bậc thấp/cao phù hợp, tự leo theo hướng đi, xung Y -7/-10 và X ±5 (`Movement.as:125`, `Movement.as:180`). Khi rơi lâu ≥1.3×30 tick thì có hard landing (`Movement.as:180`).

Màu mask mang nghĩa gameplay: băng/trượt, lực đẩy, nhảy cưỡng bức, đổi gravity và bề mặt đặc biệt; bảng switch nằm trong `UnitEnterFrame` (`Unit.as:562`). [R] Pipeline map phải giữ nguyên giá trị RGBA ở mask và tọa độ node, tách mask khỏi ảnh nhìn thấy; không antialias/resample mask. Không thay tất cả bằng tilemap collider khi chưa chứng minh tương đương.

**GP-10 — Map và camera [V/R].** Có 13 ID trong `Stats_Maps.Init` (`Stats_Maps.as:13`): `factory`, `street`, `canyon`, `caves`, `forest`, `cavesb`, `cqc`, `frigate`, `construction`, `junkyard`, `temple`, `volcano`, `gorge`. Metadata tách foreground/map, hai background, sky, particles, physics, extra và water (`Stats_Maps.getMap`, `Stats_Maps.as:18`). Arena thu thập spawn, waypoint, AI action box, physbox, pickup, holdpoint, CTF flag và liên kết node từ display list (`Arena.as:634`). Dữ liệu timeline/nodes có trong thư viện `scripts/_assets/assets.swf`; không coi chúng là bị mất chỉ vì thiếu trong file AS3.

Camera theo unit focus và cường độ vision của súng (`Arena.setFocus/EnterFrame`, `Arena.as:824`, `Arena.as:831`), có shake (`Arena.as:808`). [R] Giữ khung nhìn logic 800×600 và bố cục HUD; cửa sổ khác tỉ lệ cần scale/letterbox, đồng thời ánh xạ chuột chính xác. Thông số giới hạn camera/parallax/zoom từng trạng thái cần chốt bằng trace và ảnh tham chiếu [U].

## 5. Vũ khí, đạn, damage, status

**GP-11 — Loadout và data-driven weapons [V/R].** `UnitInfo` có primary, secondary, weaponMod, armorMod; trang bị hợp lệ phụ thuộc class (`Stats_Classes.as:54`). `GunInfo` lưu ID, level gốc, rarity và bitmask upgrades (`GunInfo.as:8`, `GunInfo.createObject`, `GunInfo.as:76`). `Stats_Guns` khai báo 11 nhóm vũ khí chơi được: Pistol, SMG, Blade, Rifle, Dual, Sniper, Shotgun, Machine Gun, Explosive, Elemental, Experimental; Attachment/Equipment là nhóm inventory khác (`Stats_Guns.getGunType`, `Stats_Guns.as:712`). [R] Import mọi thông số và ID như dữ liệu, không viết tay một bộ cân bằng mới.

**GP-12 — Chu kỳ bắn [V/R].** `Guns.shoot` kiểm tra spawn/frozen/cooldown/shot latch/reload/ammo, phát animation, đặt cooldown, trừ `consume`, kiểm tra jam rồi tạo đạn (`Guns.as:528`). `fireType=0` dùng latch bấm một lần; `fireType=2` burst với khoảng cách 3 tick giữa phát; loại còn lại cho phép giữ chuột theo cooldown (`Guns.as:528`, `Guns.as:383`). `rps` là tham số game, **không mặc định đồng nghĩa số viên/giây thực**: mã tính `shootDelay = (10 - rps + 0.2) * 2 + 0.8` sau clamp `rps≤10` (`Stats_Guns.as:732`); một số đường súng tạm cần dùng đúng hàm tính stats. [R] Giữ quy tắc làm tròn/chuyển kiểu timer AS3 khi port; không đổi công thức thành `1/rps`.

**GP-13 — Reload/ammo/recoil [V/R].** Clip và spare độc lập; có noAmmo/noClip/infSpare và một số vũ khí không có magazine (`Guns.setAmmoAmount`, `Guns.as:143`). Reload thủ công bị chặn khi clip đầy hoặc không còn đạn dự trữ; animation reload và callback `reloaded()` hoàn tất chuyển đạn (`Guns.as:671`, `Guns.as:733`, `Guns.as:754`). Đổi súng cũng có thời gian/animation và trạng thái riêng (`Guns.swapGuns`, `Guns.as:216`). Recoil động tăng khi bắn, giảm mỗi tick; crouch giảm hệ số còn 0.6 mặc định, jump và move tăng spread (`Guns.as:383`). [R] Phải trích xuất marker/callback timeline reload/fire/unequip từ SWF trước khi chốt duration, không suy ra chỉ từ độ dài file ảnh.

**GP-14 — Mô hình đạn [V/R].** Có nhiều họ khác nhau: line/hitscan cơ bản, sniper, laser, electric, zapper, bend; projectile basic/bounce/follow/stick/frames; melee và splash. `Stats_Guns.addItem` gắn class cho từng weapon (`Stats_Guns.as:535`); `Guns.makeBullet` tạo class đã cấu hình (`Guns.as:666`). `Bullet` cung cấp hit unit/turret/wall/ragdoll, head marker và splash (`Bullet.as:316`, `Bullet.as:433`, `Bullet.as:439`). [R] Không quy mọi súng về raycast hoặc projectile giống nhau. Vertical slice chỉ cần một bộ đại diện nhưng bản fidelity đầy đủ phải bao phủ các họ dùng trong catalog.

**GP-15 — Damage pipeline [V/R].** `Status.damage` (`Status.as:242`) có trình tự quan trọng:

1. Bỏ qua unit đã chết/spawn protection, trừ khi force damage; áp dụng luck/dodge.
2. Điều chỉnh self damage, human-vs-bot/bot-vs-bot theo level/difficulty, friendly fire, trạng thái và perks. Friendly fire tồn tại; không mặc định tắt team damage (`Status.as:242`).
3. Roll hiệu ứng elemental: fire/acid/ice/zap và trạng thái khác; có duration riêng (`Status.as:242`).
4. Headshot hoặc critical theo nhánh `if ... else if`, **không cộng dồn cả hai**. Headshot mặc định nhân `1.4 + weapon.headDmg + perk`; critical nhân `1.3 + weapon.critDmg + perk`, xác suất từ `unit.crit/100 + weapon.crit` (`Status.as:242`). Giá trị `extra.headMult` được dùng như cờ ở đây, không nhân trực tiếp con số cờ.
5. Splash/perk modifiers; armor hấp thụ trước, phần vượt mới vào HP (`Status.as:242`). Có survival perk giữ 1 HP.
6. HP≤0 → `Unit.die`; reset regen delay về 90 tick, trừ perk thay đổi (`Status.as:242`).

[R] Phải giữ thứ tự/nhánh, RNG và modifier từ dữ liệu để đối chiếu; kiểm thử một phát bắn không đủ xác nhận cân bằng toàn game. Các trạng thái gồm fire, acid, ice, frozen, zap, invis/stealth, tag, beam, buffs, aimbot/wallhack từ kỹ năng và killstreak (`Status.EnterFrame`, `Status.as:603`). Không nên coi aimbot/wallhack là gian lận ngoài game: đây là tên năng lực trong catalog gốc.

**GP-16 — Chết, hồi sinh, pickups [V/R].** Chết tạo ragdoll, kill feed, cập nhật score/EXP, bỏ cờ CTF, ẩn unit và đặt respawn 150 tick trước modifier (`Unit.die`, `Unit.as:348`). AI tick đếm ngược rồi gọi spawn, mặc định không cần bấm phím (`AI.as:229`). Spawn reset movement/status/gun và chọn spawn ngẫu nhiên; CTF hoặc `teamSpawn` dùng spawn theo team (`Unit.as:269`, `Unit.as:318`). Pickup health/armor/ammo có bản thường/lớn; node lấy loại và thời gian spawn từ tên instance, `taken = spawnTime * 30` (`NodePickup.as:21`, `NodePickup.as:74`). Trigger của pickup/flag/holdpoint dùng vùng riêng (`Unit.as:540`). [R] Giữ thời gian bảo vệ spawn và điều kiện nhận pickup theo dữ liệu/timeline; không hồi sinh tại chỗ chết theo thiết kế mới.

**GP-17 — Vật lý xác [V/R].** Box2D dùng gravity `(0,10)`, scale khoảng 30 px/m, 10 velocity iterations/10 position iterations; ragdoll nhận x/y velocity cũ và impulse từ súng/headshot/splash (`PhysWorld.as:16`, `PhysWorld.as:32`, `PhysWorld.as:51`, `PhysWorld.as:73`). [R] Đây là yêu cầu hình ảnh/phản hồi gameplay cần tái tạo sau controller/combat; lựa chọn thư viện vật lý Rust phải thử nghiệm mức tương đồng, không hứa ragdoll y hệt khi chưa có đối chiếu.

## 6. Chế độ và điều kiện thắng

**GP-18 — Chế độ public [V/R].** `Stats_Misc.gameModes` liệt kê 7 mode (`Stats_Misc.as:21`). `MatchSettings.updateScores` xử lý kết thúc bằng ngưỡng `useScore` (`MatchSettings.as:392`):

| ID | Mode | Điểm/thắng đã xác minh | Ngưỡng mặc định trong metadata |
|---|---|---|---:|
| `dm` | Deathmatch | Điểm cá nhân đạt ngưỡng | 10 |
| `tdm` | Team Deathmatch | Tổng điểm team đạt ngưỡng | 25 |
| `gg` | Gun Game | Điểm cá nhân, kill đổi vũ khí | 15 |
| `tgg` | Team Gun Game | Tổng điểm team, đổi vũ khí theo team | 25 |
| `one` | One Man Army | Điểm cá nhân, một unit giữ vai trò Jug | 10 |
| `ctf` | Capture the Flag | Mang cờ đối phương về cờ nhà: +1 | 3 |
| `dom` | Domination | Mỗi holdpoint sở hữu: +1 mỗi 90 tick | 50 |

Các ngưỡng trên là `getGameMode` defaults (`Stats_Misc.as:89`); mission và quick match có thể ghi đè, kể cả quick match khởi tạo `qmScore=10` (`MatchSettings.as:84`). Điểm cho nhóm kill-mode là `kills - suicides - betrayals`, không chỉ kills (`Score.updateScore`, `Score.as:183`). Team score là tổng `pscore` của thành viên (`MatchSettings.as:392`). [R] Kết thúc trận phải chỉ phát sinh một lần (`Game.endGame` guard), không phát thưởng hai lần do nhiều hit cùng tick.

**GP-19 — Mode đặc thù [V/R].** `Game.InitGame` chọn ngẫu nhiên Jug ban đầu khi `one`; `Unit.setJug` đổi mọi người khác sang team 1, Jug sang team 2, hồi máu và tăng scale (`Game.as:89`, `Unit.as:491`). Hạ Jug chuyển vai trò cho killer, tự sát chọn người khác hợp lệ (`Unit.as:348`). CTF random đảo bên cờ/spawn 50% khi init (`Arena.as:634`); lấy cờ tắt invis và đổi súng, carrier chết reset cờ về gốc (`NodeCtfFlag.capture/reset`, `NodeCtfFlag.as:36`, `NodeCtfFlag.as:74`; `Unit.as:348`). Domination tăng `flagPos` theo lượt `capture(unit)`; nhiều unit/thứ tự cập nhật có thể ảnh hưởng tốc độ, cần trace trước khi thay bằng công thức theo team (`NodeHoldpoint.as:34`; `Unit.as:540`).

**GP-20 — Mode có dấu vết nhưng chưa đưa vào cam kết [V/U].** `elim`, `telim`, `zom` có metadata/nhánh score nhưng không nằm trong danh sách public. `MatchSettings.updateScores` thiếu nhánh end-game cho elimination; `Score.addDeath` có biểu thức điều kiện dễ gây hiểu nhầm ưu tiên toán tử (`Score.as:155`). Chưa có bằng chứng đây là các mode được chơi hoàn chỉnh. [R] Không mở chúng trong UI bản clone chỉ vì tìm được chuỗi tên; chỉ đưa vào scope nếu kiểm chứng đường truy cập của bản gốc hoặc user yêu cầu riêng.

## 7. AI

**GP-21 — Di chuyển bot [V/R].** Navigation dùng graph waypoint với IDs/connections trích từ map; spawn gắn waypoint, action box ra lệnh nhảy/cúi/đổi waypoint (`Arena.as:634`; `AI.as:97`, `AI.as:229`). `AI.pathFind/searchNode` duyệt đường không lặp node, xếp hạng theo distance và có chọn ngẫu nhiên trong nhóm đường (`AI.as:196`). Bình thường bot có thể chọn connection ngẫu nhiên, nghỉ/cúi theo xác suất; kẹt khoảng 120 tick thì tìm waypoint gần (`AI.as:119`, `AI.as:229`). [R] Dùng graph gốc trước; thay bằng navmesh/A* tối ưu hơn có thể làm thay đổi hành vi và không được mặc định là fidelity tốt hơn.

**GP-22 — Chọn mục tiêu và bắn [V/R].** Mỗi bot có pha cập nhật target ngẫu nhiên trong chu kỳ 13 tick (`AI.as:54`, `AI.as:229`). Lọc chính mình/đồng đội/chết/invis/spawn; tầm nhìn phụ thuộc weapon range, aimRange, loudness và tag. Khi không wallhack, ray sample wall mỗi 20 px để loại mục tiêu bị che, sau đó chọn gần nhất (`AI.as:229`). Có thể nhắm turret/killstreak shootable khi không thấy unit (`AI.as:229`). Aim nội suy theo aimSpeed; bắn theo xác suất mỗi tick dựa rps/aggro, tự đổi sang melee ở gần, tự dùng killstreak khi ready (`AI.as:229`).

**GP-23 — Stats AI [V/R].** `setDiffStats` tính wait/crouch/shotChance/aimSpeed/aimRange từ mobile, aggro, aim; `diff = level / 30` (`AI.as:62`). Không có bằng chứng mọi slider difficulty là một multiplier duy nhất. [R] Seed RNG trong harness đối chiếu là công cụ thử nghiệm của bản Rust; không tuyên bố game gốc deterministic. Giữ xác suất và thứ tự call RNG trong các golden scenario quan trọng nếu muốn so sánh tick chính xác.

## 8. Hero, inventory và progression

**GP-24 — Classes [V/R].** Tám class thường: Engineer, Elite, Juggernaut, Mercenary, Sniper, Ninja, Medic, Gunslinger. `classesBasic` chỉ gồm Engineer/Juggernaut/Medic/Gunslinger; Knight (`akq`) là class đặc biệt ngoài `classesAll` (`Stats_Classes.as:54`). Mỗi class có curve health/crit/aim/mobile/aggro, size, hai traits, hai streaks, appearance frames, perk groups và loại vũ khí primary/secondary. [R] Không coi Knight là class thường mở sẵn; unlock và cosmetic lấy đúng data/luồng gốc.

**GP-25 — Hero instance [V/R].** Hero có name/level/class/trait/flaw/streak/perks/appearance/gear/EXP/status và các cờ upgrade (`UnitInfo.as:8`; save fields trong `UnitInfo.as:92`). Mỗi hero tạo ba nhóm perks, mỗi nhóm hai lựa chọn và một chỉ số chọn; lựa chọn unlock/upgrade ở level 5/10/15 (`UnitInfo.RandomPerks`, `UnitInfo.as:171`; `UnitInfo.levelUp`, `UnitInfo.as:282`; `Menu.as:409`). `Stats_Misc.maxLvl=30` (`Stats_Misc.as:12`); enemy có đường setup cao hơn cap người chơi. [R] Không dùng một struct class tĩnh thay cho hero instance có tiến trình riêng.

**GP-26 — Thể trạng và captain [V/R].** `prepareForGame` reset earnedExp/earnedFunds, tính stat multiplier: status>300 là 1.0 hoặc 1.15 với captain; >200 là 0.8; >100 là 0.5; còn lại 0.01 (`UnitInfo.as:136`). Sau trận, hero tham chiến giảm status theo `15 + số_stage_đã_mở * 0.25`, nhân squad/skills và tình trạng hiện tại (`PostGame.as:137`). Hero nghỉ hồi +50, tối đa 400 (`PostGame.as:297`). Squad thiếu thành viên tăng `soloTired` 0.2/slot trống trong campaign (`MatchSettings.as:105`). [R] Thể trạng là hệ thống cốt lõi của quản lý đội, không bỏ khỏi clone như phần cosmetic.

**GP-27 — EXP và tiền [V/R].** Kill thưởng EXP dựa level nạn nhân, bị giới hạn bởi level killer+3, có mission/mod multiplier; `UnitInfo.addExp` tăng cả earnedExp và earnedFunds (`Unit.as:348`, `UnitInfo.as:160`). Capture objectives có thưởng riêng cho human (`NodeCtfFlag.as:36`, `NodeHoldpoint.as:34`). PostGame giữ 40% EXP riêng, gom 60% vào pool chia squad, điều chỉnh skill và giới hạn earnedExp theo một ngưỡng next-level (`PostGame.as:67`, `PostGame.as:137`). Level tăng trong quá trình animation postgame, không tăng ngay ở kill (`PostGame.as:215`). Tiền/ngày xử lý ở postgame; ngày bắt đầu 1, quỹ khởi tạo 400 (`PostGame.as:193`; `SD.as:228`). `Game.destroy` không đưa defeat/quit vào postgame (`Game.as:619`). [R] Đối chiếu save trước/sau thắng/thua/quit để xác minh trạng thái trung gian nào vẫn được giữ; không thưởng mission chỉ dựa vào nút back.

**GP-28 — Mission/challenge/daily [V/R].** Campaign/challenge cùng nằm trong `Stats_Missions.itemAr`; `challenge` tách `chalAr/missAr`, có ba reward tiers và override `extra/squadExtra/units` (`Stats_Missions.as:509`). Mục tiêu campaign giới hạn 60 stage (`Stats_Misc.as:14`), không đồng nghĩa 60 map. Mission có thể ẩn mode/map để lấy từ rotation (`Stats_Missions.as:509`). `MatchSettings.matchType`: 0 campaign/challenge, 1 quick match, 2 daily (`MatchSettings.as:105`). Daily lấy UTC day+month để chọn mode/map, không gọi server (`Stats_Missions.as:575`); saved daily key chỉ day-month (`SD.as:310`). [R] Giữ quy tắc lịch gốc trước, ghi nhận giới hạn yearless key thành vấn đề tương thích chứ không tự đổi hệ thống daily.

**GP-29 — Inventory/store/workshop [V/R].** UI có inventory, equip hero, store, workshop craft/upgrade, hire và medals (`Menu.Init`, `Menu.as:409`). `GunInfo` rarity gồm 0–5; rarity 3 đổi tên/perfect params, rarity 4 có jam 0.08 với súng không melee, rarity 5 giảm stats/cost (`Stats_Guns.as:732`). Nâng cấp bitmask có damage/rate/aim/clip/giảm level yêu cầu; xác suất theo số sao là 0.9,0.85,0.75,0.6,0.4 rồi 0 (`Stats_Guns.as:842`). UI trừ phí trước khi roll; nếu thất bại có thêm 30% khả năng mất một nâng cấp đang có (`Menu.as:1750`; `Stats_Guns.as:866`). [R] Tiền, chuyển item/equip, craft và upgrade phải có thao tác nguyên tử trong save bản Rust; biểu thức giá/chance/drop lấy từ source đầy đủ, chưa được coi toàn bộ economy đã trích xuất xong.

## 9. Save và UI/hình ảnh

**GP-30 — Save [V/R].** `SD.saveList` lưu audio/graphics, funds/stages/achievements, blueprints/unlocks, hero/squad/items/store/day (`SD.as:107`). Save local Flash SharedObject qua `convertToObject`, optional Armor Games API khi kết nối (`SD.as:322`, `SD.as:340`). Hero/gun có serializer riêng (`UnitInfo.as:92`, `GunInfo.as:58`). Squad code encode/decode đội dùng trong quick match (`SD.as:603`, `SD.as:698`). [R] Bản Rust cần save local có schema version, lưu nguyên ID/level/rarity/upgrade/status/progression, load lại không reroll. Import save Flash và tương thích squad code là hạng mục cần spike riêng; không hứa đọc trực tiếp SharedObject chỉ vì hiểu struct.

**GP-31 — HUD và màn hình [V/R].** Các phần cần giữ gồm portrait squad và selection, class/level, HP/armor, ammo/gun, killstreak, crosshair/spread, kill feed, radar, score progress, respawn, objective flags, Victory/Defeat và bảng điểm pause/end (`Game.as:145`; `Hud.as:162`, `Hud.as:286`, `Hud.as:300`, `Hud.as:543`). Menu cần giữ các trang missions/heroes/deploy/inventory/store/workshop/options/medals nêu trên. Tùy chọn gốc có quality/effects/glow/music/sound/voices/shake/bloody/gore/rightclick (`Hud.as:286`; `Menu.as:1750`). [R] Khung logic 800×600 và typography, icon, màu rarity/class, layer/order, pivot và frame timing phải đối chiếu bằng asset gốc; placeholder chỉ dùng nội bộ khi spike, không là tiêu chí hoàn thành fidelity.

**GP-32 — Animation/audio [V/U/R].** Mã điều khiển tên animation `idle`, `jump`, `fall`, `duck`, `duckrun`, `climbsmall/big`, `land`, `landhard`, fire/reload/unequip, và các animation khác theo hero/gun (`Movement.as:125`, `Movement.as:180`, `Guns.setFrame`, `Guns.as:484`). SWF asset library giữ timeline; cần giải mã nested transforms, labels, masks, color transforms và frame actions/callback trước khi bake sprite/metadata. Audio có music/effect/voice riêng (`SD.as:228`; `Game.playScreenSound`, `Game.as:472`). [R] Phải ghi manifest liên kết ID/class/symbol → asset đầu ra; không tự thay nhạc/hình/animation bằng nội dung mới khi mục tiêu đã chọn là sát gốc.

**GP-33 — Killstreak [V/R].** Mỗi kill cộng 1 charge trước perk multiplier; ready khi charge≥`streak.val`, còn sống và chưa in-progress. Chết reset charge trừ skill `streak2` (`Score.addStreak/streakReady/addKill/addDeath`, `Score.as:83`, `Score.as:116`, `Score.as:137`, `Score.as:155`). Catalog có 16 streak (`Stats_Perks.as:67`): `rockettur`, `dualtur`, `firebeam`, `icebeam`, `akimbo`, `betsy`, `critboost`, `rofboost`, `aimbot`, `wallhack`, `mirror`, `element`, `armor`, `heal`, `shuriken`, `smoke`. `Unit.useKillstreak` triển khai turret entities, beam có delay, temporary weapon, team buff, hồi armor/HP, reflect/elemental armor và teleport-stealth (`Unit.as:798`). `setTimer` áp dụng duration modifiers (`Unit.as:1091`). Tooltip có thể khác code: aimbot/wallhack ghi 6 giây trong catalog nhưng `useKillstreak` đặt 8×30 tick. [R] Không lấy tooltip làm oracle duy nhất; giữ hành vi runtime đã xác minh, ghi lại sai lệch text-code. AC-G03/G04/G07 phải có kịch bản charge→ready→activate→expire và chết khi đang có charge.

## 10. Tiêu chí nghiệm thu gameplay

Các kịch bản này cần gắn với roadmap và harness ở tài liệu validation; ở giai đoạn tài liệu chúng là **kế hoạch**, chưa có kết quả pass.

| ID | Kịch bản tối thiểu | Bằng chứng nghiệm thu cần có |
|---|---|---|
| AC-G01 | Giữ A/D, thả phím, nhảy/chạm trần/hạ đất, cúi dưới trần thấp, tự leo bậc | Trace position/velocity/state theo tick; so sánh controller gốc hoặc oracle đã xác minh |
| AC-G02 | Ngắm/bắn từng phát, auto, burst; cạn clip, reload, đổi súng | Số đạn, cooldown, marker animation và timestamp shot/reload tương ứng |
| AC-G03 | Damage armor→HP, headshot so với crit, splash/self/friendly, spawn immunity | Bảng modifier và kết quả HP/armor/death; kiểm tra đúng nhánh RNG |
| AC-G04 | Bot bị tường che, target invis/spawn/dead, melee ở gần, đi qua jump/crouch node | Trace target/path/action và video quan sát; không đi xuyên map |
| AC-G05 | Chết/respawn, đổi portrait→focus→take control, mất focus và pause | Không kẹt input; timer và ownership/camera đúng |
| AC-G06 | TDM/DM đạt ngưỡng; CTF lấy/về/chết mang cờ; DOM chiếm/đổi chủ; GG/TGG đổi súng; Jug chuyển vai | Score/event log và duy nhất một kết quả cuối trận |
| AC-G07 | Mission→reward/unlock, EXP chia đội, trạng thái tham chiến/nghỉ, rarity/upgrade | Save diff trước/sau có giải thích; không phát thưởng lặp |
| AC-G08 | Thoát và mở lại game sau equip/progression; dữ liệu save lỗi/phiên bản mới | Không reroll/làm mất tiến trình; migration/khôi phục có kiểm soát |
| AC-G09 | Chụp các trạng thái map/HUD/hero/fire/reload/death/menu trên canvas 800×600 | So sánh ảnh và clip với nguồn gốc; các sai khác được đo/ghi lại |

[R] Chốt tolerance vị trí, ảnh và thời gian sau khi có reference chạy được. Không đặt tùy ý ngưỡng “giống 95%” hoặc coi ảnh tĩnh đúng là animation/combat đã đúng. Kiểm thử trace Rust với chính Rust chỉ chứng minh ổn định nội bộ; muốn tuyên bố fidelity phải có oracle/reference độc lập.

## 11. Các khoảng trống và nghi vấn phải giải quyết

| ID | Tình trạng | Việc cần làm trước khi cam kết parity đầy đủ |
|---|---|---|
| U-G01 | Chưa chạy bản tham chiếu; đã biết FPS cấu hình là 30 | Dùng SWF/runtime gốc nếu có đủ entry movie; ghi nhận khả năng khởi chạy, FPS thực tế/frame drops, input và capture chuẩn. Asset library SWF tự nó chưa chứng minh chạy được toàn game |
| U-G02 | Thông số AS3 có nhưng runtime semantics khác Rust | Ghi quy tắc `uint/int/Number`, modulo, rounding, bit operations, random calls, array mutation trong tick |
| U-G03 | Bảng dữ liệu lớn chưa normalise toàn bộ | Trích catalog mọi gun/perk/class/mission/reward/mod/achievement; đo số lượng, kiểm tra tham chiếu và import failure |
| U-G04 | Callback timeline ảnh hưởng combat | Liên kết frame actions bắn/reload/land/spawn/endgame vào animation metadata có thể thực thi |
| U-G05 | Đã đọc nhánh thắng/thua, chưa trace save trung gian | `Game.destroy` chỉ vào PostGame khi thắng; cần kiểm tra HUD/movie frame scripts và save trước/sau defeat/quit để xác nhận dữ liệu vẫn được giữ |
| U-G06 | AI path CTF có điều kiện đáng ngờ | `AI.as:134` kiểm tra `!path` rồi đọc `path.charAt(0)`; đối chiếu runtime/decompiler trước khi sửa |
| U-G07 | `getDamageAtLevel` có vẻ ghi đè base damage | `Stats_Guns.as:830` dùng phép gán `itemOb[id].dmg = multiplier`, khác `getStatsAtLevel` nhân damage. Cần kiểm tra ảnh hưởng lên DOT/beam; chưa được gọi là bug đã chứng minh |
| U-G08 | DOM nhiều unit gọi capture cùng tick | Đối chiếu tốc độ/ưu tiên contested point theo thứ tự units; tránh tự thêm luật contested/team capture mới |
| U-G09 | Dữ liệu daily key không có năm | Giữ trong hồ sơ tương thích; quyết định sửa chỉ sau khi xác định parity hay sửa lỗi là tiêu chí cho nhánh này |
| U-G10 | Nội dung special/secret/spawn/map extras | Khảo sát hết `Game.EnterFrame`, `Unit.useKillstreak`, `Status`, các `extra` mission và achievement trước milestone parity |

Nguyên tắc thay đổi: giữ hành vi quan sát được ở bản gốc. Lỗi crash/hang/thiếu dữ liệu cần chặn an toàn trong Rust và ghi rõ, không nhân bản mù quáng. Các lỗi balance/logic nghi ngờ chỉ sửa sau khi có bằng chứng và quyết định được ghi lại. Không thay cách chơi hoặc hình ảnh vì thư viện Rust có cách mặc định khác.
