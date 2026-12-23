# Trạng thái triển khai — 2026-12-22

## File hỏng, thư mục lưu, clipboard và đóng gói

Danh mục hỏng mở cửa sổ nêu tên file; map hỏng chỉ hiện thông báo. macOS lưu ở
`~/Library/Application Support`. Copy/paste mã đội dùng chương trình có sẵn của
macOS và Linux. Có script và workflow đóng gói ba hệ điều hành; mới chạy thử
thư mục portable trên Windows. Chi tiết: [25 — Đóng gói](25-packaging.md).

## Dismiss/Back, Recruit, đoạn kết và giao diện offline

Sửa text cố định bị mất trong nút nguồn, tile Recruit sau khi đã tuyển, RNG
chọn class/hero dùng chung trạng thái lưu. Các hệ FX, tracer, ragdoll, pickup,
mục tiêu và input tiếp tục trong end HUD; giữ đường đạn hạ gục qua batch tick.
Sửa bước nhảy opacity143→144. Bỏ quảng cáo và social/media theo yêu cầu riêng.
Chi tiết và giới hạn: [21 — Tuyển quân và đoạn kết](21-recruit-buttons-end-and-offline-ui.md).

## Ulti, hiệu ứng súng và kết trận

HUD ulti dùng matrix/filter/chữ nguồn; thanh nạp giữ đầy lúc dùng chiêu.
Kết trận dùng đủ frame101–251, tự chuyển màn sau150 tick và vẫn có combat/corpse
phía sau, giữ kết quả/thưởng. PostGame chờ đếm xong mới Continue; ngày đổi lúc
bắt đầu cộng tiền. Đối chiếu cả16 ulti và57 bản ghi súng; chi tiết, test và
giới hạn ở [20 — Kiểm tra trận đấu](20-match-streak-and-end-source-recheck.md).

## ItemBox, hover và lớp che roster

Heroes/Inventory/Store dùng renderer ItemBox2380 với timeline, mask, field,
registration và palette nguồn; popup mở tại thẻ, bỏ bố cục thông tin bên cạnh
và tiện ích All items/count. Footer che portrait khi roster thu xuống.
Chi tiết kiểm tra và giới hạn: [19 — ItemBox và menu nguồn](19-itembox-and-menu-source-parity.md).

## Inventory, Store, Workshop và DAY/FUNDS

Đã bỏ các bảng phủ tự thiết kế ở ba trang quản lý đồ, dùng category/ItemBox,
mask súng, nâng cấp và blueprint nguồn. Thanh DAY/FUNDS đọc rõ hơn với ô số
tương phản và dấu hàng nghìn theo yêu cầu. Các phần thích ứng để đọc dễ và
giới hạn còn lại: [18 — Quản lý đồ và footer](18-commerce-and-readable-footer.md).

## Tab, portrait và Heroes

Đã sửa bảng điểm legacy chồng phía sau Tab, dùng crop/zoom source2076 cho
portrait squad, bù alpha nền quá chói trong renderer tuyến tính và chuyển
Heroes sang panel/card/field/font nguồn. Hitbox sidebar đi theo chuyển động.
Chi tiết và giới hạn blend màu: [17 — Tab, portrait và Heroes](17-tab-portraits-heroes-source.md).

## Rà lại nguồn và khôi phục UI nguồn

Lượt mới khôi phục PLAY, Missions/Custom, Pause, ScoreBar và Battle Results
bằng plate/shape/SimpleButton cùng font và trường chữ nguồn; bỏ các panel,
viền và nút tự thiết kế đang phủ lên art đó. Sửa Gun Play, tính ammo mod,
đóng băng/regen/Inspire, giới hạn kho khi đổi súng, random gate/burst của map
particles và jitter vỏ đạn. Converter bổ sung outer blur/glow/drop-shadow qua
resvg; inner filter/bevel và pixel parity Flash vẫn chưa được chứng nhận.

Bằng chứng nguồn, kiểm tra của build mới và giới hạn còn lại:
[16 — Rà lại nguồn, UI và bản Windows](16-source-recheck-and-package.md).
Log mới dùng tiền tố `artifacts/recheck-`; các số liệu bên dưới là lịch sử.

## Hiệu ứng trạng thái và chữ START khi vào trận

Bot tự sinh ưu tiên ngẫu nhiên giữa các class có số lượng thấp nhất trong đội: Custom có 5 bot sẽ có 5 class khác nhau khi pool đủ 8 class. Khi đội lớn hơn pool, số lượng mỗi class chênh tối đa 1. Daily giữ pool class đã mở; preset mission và squad-code giữ đội hình được chỉ định. Đây là điều chỉnh đa dạng đội hình theo yêu cầu, khác cách bốc độc lập của `MatchSettings.as`.

Chỉ điện/lửa/băng/độc dùng silhouette alpha được Gaussian blur (sigma 1.6 theo đơn vị asset, padding 6), màu nguồn từ `Status.as:777-886` pha trắng nhẹ 12%, chỉ vẽ phía sau silhouette, không phủ màu lên bên trong nhân vật. Bỏ các vòng viền cứng và lớp pastel 42% của đợt trước cho bốn trạng thái này. Buff/rage/Juggernaut trở về vòng viền màu nguồn, không phủ pastel toàn người; alpha vòng giảm để viền mờ hơn. Khi giáp hiện tại >0 vẫn không vẽ viền theo yêu cầu trước. Flash thực tế có filter trắng cho giáp (`Status.as:913-922`); đây là lựa chọn hiển thị của bản port, chưa chứng nhận pixel parity.

HUD bắt đầu trận dùng hai ảnh chữ START và thanh quét đã xuất từ timeline `Hud` symbol 3715. `Hud.as:165-170,779-786` phát nhãn `start` và gọi `Game.startGame()` ở frame 70; bản Rust hiển thị các frame 70–99 theo nhịp 30 Hz sau thời điểm mở khóa mô phỏng. Ảnh lấy từ `assets/derived/images/hud_start_*.png` và transform từng frame trong `assets/derived/scripts/hud_feedback.json`.

## Đối chiếu Heroes, tuyển quân và âm thanh Elemental

Giá hire trong Rust đã khớp nguồn: hero thứ hai miễn phí, sau đó giá
`150 + 50 × số hero` (hai hero thì lượt tiếp theo $250). Heroes dùng chuyển
động hai bảng bên, dải roster hiện lên khi hover vùng đáy và art nguồn của hộp
Hire. Bộ đếm `soundFrames=9` của năm súng Elemental nay giới hạn số lần phát
tiếng trong app; tốc độ bắn một phát/tick giữ nguyên theo nguồn. Đã đối chiếu
`fireType` và RPS của đủ 55 súng thường, không thấy sai lệch dữ liệu.

Đường dẫn source, phạm vi test và giới hạn xác nhận nằm trong
[15 — Heroes, tuyển quân và nhịp bắn](15-heroes-hire-fire-source-check.md).

## Cập nhật bot, đường đạn và dây đu

Đã đối chiếu lại bộ điều khiển `AI.as`, công thức/kiểu vệt đạn từ
`Guns.as`/`Bullet*.as` và timeline dây/tay bám dây của `UnitMC`.
Renderer giữ dây vector gốc, callback chuyển tay/súng và tư thế đầu khi
xuất hiện. Bắt đầu mô phỏng sau khi tải đủ asset spawn của squad để tránh
bỏ lỡ animation. Xem [12 — Bot, đường đạn và dây đu](12-bot-projectile-rappel-parity.md)
cho thay đổi, kiểm chứng và giới hạn còn lại; các số liệu bên dưới thuộc
những build trước.

## Cập nhật quét toàn bộ nguồn và tích hợp SlotMachine / squad-code / cinematic

Đợt mới đã kiểm kê lại 18.595 file nguồn và xác nhận hash nguyên vẹn; đọc cấu
trúc 524 script, 4.065 định nghĩa SWF, 17.909 frame sprite, 3.068 SVG và header
14.259 raster. Đồ thị bitmap-fill bổ sung 42 shape trỏ tới đủ 35 bitmap. Đây
là inventory/dependency audit, không chứng minh parity semantics của mọi script.

Custom đã nhận squad-code định dạng SD.as, xác minh checksum và toàn bộ 23
trường mỗi lính. Deploy có Copy; Custom Squad Code có paste qua click/Ctrl+V.
Đối thủ nhập đi vào config/world với súng, mod/perk và ngoại hình, không ghi
thành roster/item của người chơi. Campaign/daily không dùng squad nhập.

SlotMachine đã có giá/weight/outcome/payout theo source và transaction trả
tiền → quay → nhận/bán thưởng. Save version 4 giữ lượt quay/vật phẩm chờ nhận
qua restart, bảo vệ against payout trùng và concurrent save. UI dùng máy,
reel/icon và GetItem nguồn; callback âm thanh theo mốc tick. Chi tiết và các
sai khác còn lại ở `artifacts/slot-machine-parity-audit.md`.

Intro/ending/credits đã có runtime riêng với camera/fade/timing và âm thanh
nguồn, đủ 1.821 frame credits cùng scanner/turret/blood/muzzle timeline lồng.
Ending được gọi sau scoreboard thắng nhiệm vụ cuối. Publisher startup movies
và title transition động vẫn chưa hoàn chỉnh; audit chỉ rõ countdown glyph
mask, independent clocks và embedded audio stream còn cần hỗ trợ. Không thay
chúng bằng pose tĩnh để coi là đã port.

Converter sửa ColorTransform ảnh nhúng và bitmap trực tiếp; tái sinh UI/perks,
Stun Baton rarity/live parts và cinematic liên quan. Shadow/blur/glow/bevel
được giải mã metadata đầy đủ hơn nhưng chưa có renderer tương đương Flash.

Bản tích hợp đã đạt 148 app + 94 core = 242 Rust tests, 75 Python tests và
26.997 asset checks. Log mới dùng tiền tố `artifacts/source-parity-`.

Báo cáo mới nhất và hướng dẫn đọc bằng chứng: [10 — Source parity delivery](10-source-parity-delivery.md).
Các count và khoảng trống bên dưới là lịch sử; mục SlotMachine/squad-code/
cinematic “chưa triển khai” ở các phần lịch sử đã được cập nhật bởi phần này.

## Quét toàn bộ nguồn, morphshape, UI và đạn đồng đội

Đã quét/hash 18.595 file, đọc cấu trúc 524 script và truy vết 4.065 định nghĩa SWF. Báo cáo có đường dẫn script/method/dòng nguồn, symbol cha/con và consumer ứng viên trong [09 — Source parity audit](09-source-parity-audit.md), dữ liệu đầy đủ tại `artifacts/source-coverage.json`. Đây là inventory và đối chiếu sâu các nhánh đã sửa, không phải chứng nhận mọi nhánh của 524 script đã được port.

Đạn trực tiếp, melee, sniper/laser và cả năm dạng projectile bỏ qua đồng đội theo `Bullet.hitTestAll`, kể cả khi bật friendly fire. Splash vẫn có thể gây sát thương đồng đội/tự sát theo nguồn. Event killfeed giữ súng thực sự gây chết từ hit context, kể cả projectile trễ sau khi đổi súng; hazard không có metadata thì không đoán tên súng.

Campaign giữ sprite/đường đi/hitbox khi cuộn, easing theo hệ số 0.3 tại 30 Hz của Menu.as; có kéo bằng chuột, cuộn ngược trái, fog nguồn và shield bob 3 px. Qua các vùng hover không dựng lại toàn menu. Tutorial trong trận giữ entity khi nội dung không đổi. Feed khôi phục tối đa 13 dòng/90 tick, màu riêng người chơi/đồng đội/địch, súng gây chết, suicide, killstreak, CTF/DOM và One Man Army; text dùng font nguồn. Những thay đổi này có regression về hành vi và entity retention, chưa có benchmark FPS hoặc chứng nhận pixel parity với Flash.

Converter đã hỗ trợ 49 morphshape SWF 46/84: path, màu, alpha, gradient transform và placement ratio 0…65535, giữ registration/bounds hai đầu. Đã tái sinh effects, UI và toàn bộ 13 map. Test raster kiểm tra cả 49 shape và 847 animation node; không có nhánh morph nguồn báo unsupported trong bộ này. Asset trên màn chưa được port vẫn chưa tự xuất hiện chỉ vì converter đã đọc được shape. LampSwing/cảnh động đã chạy từ 2026-12-22 (xem mục "Cảnh động" cuối file); level-up timeline, cutscene/credits, SlotMachine và squad-code đầy đủ vẫn cần runtime riêng.

Kiểm tra cuối lượt: 128 app + 92 core = 220 Rust tests, 57 Python tests và 23.990 asset checks đạt; 18.595 file nguồn nguyên vẹn. Logs/ảnh của lượt này có tiền tố `artifacts/source-scan-`. Các số và bằng chứng ở phần lịch sử phía dưới thuộc những build trước.

## Cập nhật XP/Store, PhysActor và liên kết asset

XP hiển thị tăng lần lượt mỗi hero trong 30 frame nguồn, đổi level và phát S_Win1; sau đó tiền đếm trong 60 frame. Mua/bán cũng chuyển số tiền và phản hồi màu. Đây là presentation trên phần thưởng đã lưu, không ghi thêm XP/tiền theo frame. Continue có thể bỏ qua animation mà không trả thưởng lại.

Store giữ grid nguồn 12 offer, khôi phục clip đèn jackpot symbol2722 đủ 19 frame ở 30Hz, trượt grid và mở card theo hệ số Menu/ItemBox. Clip tách khỏi plate để tránh bóng frame tĩnh; nhân viên Store nằm trong nền nguồn. Logic quay thưởng SlotMachine chưa được port.

Corpse chính đã thay rigid pose bằng solver khớp cục bộ dùng 14 bộ phận/13 khớp PhysActor, static physics boxes, force/bodBreak của súng, gravity/lifetime nguồn, cosmetic và holster. Kiểm tra độ ổn định bao phủ hai spawn trên toàn bộ 13 map; chưa có chứng nhận tương đương Box2D hoặc đối chiếu frame với Flash. Lực từ lethal projectile/splash và tương tác bắn corpse còn thiếu metadata/event.

Catalog âm mới bảo toàn 125 sound class và các chỗ tham chiếu ActionScript. Đã nối các cue pickup, 16 killstreak, CTF và level-up theo source. [Bản đồ asset → source → runtime](08-asset-source-mapping.md) mô tả 15 nhóm và phần còn thiếu; số asset trong catalog không được coi là tỷ lệ sử dụng runtime.

Secret1 tại Gorge đã nối theo vị trí torso của corpse người chơi và biên strict UT.inBox nguồn, theo hero đang điều khiển kể cả sau chuyển hero; unlock được lưu cùng receipt cuối trận. Đèn Store được ghép sRGB lên crop nền nguồn để tránh quầng sáng quá mức do linear alpha blend trong renderer.

Test ragdoll bao phủ14parts/13joints, mirror/blood/modifier, gravity, contact/joint stability và149tick tại hai spawn trên13map; cosmetic lookup bao phủ costume/màu/da/mặt/tóc. Có test Secret1 cho biên vùng, bot và chuyển hero. Báo cáo mới nằm trong `artifacts/subagent-final-*` và `artifacts/asset-source-links.json`.

Build cuối đạt116 app +87 core =203 Rust tests,44 Python tests và23.990 kiểm tra asset. Native smoke đã mở Store/Battle Results và trận có corpse thật; log ghi rõ số death/ragdoll tại lúc chụp. Asset cache được ghi lại sau khi xác minh source không thay đổi.

Bản source hiện tại chạy offline trên Windows và đã mở rộng đáng kể so với build sáu súng ban đầu. Các mục dưới đây mô tả code hiện có; package cũ không tự nhận thay đổi mới. Chưa có kết quả chạy đối chiếu executable Flash để chứng nhận runtime hoặc pixel parity.

## Gameplay và nội dung đang hoạt động

- Bevy 0.20.1, viewport 800×600 giữ 4:3, mô phỏng 30 Hz, bàn phím/chuột, pause, bảng điểm, kết quả và quay về menu. Menu/HUD/pause/results dùng plate, icon và font được trích từ source, với hit target và text do Rust xử lý.
- Trong trận, phím 1–5 hoặc portrait HUD đổi hero đang điều khiển trong squad. Pause có Resume/Quit, scoreboard và options; PostGame hiển thị per-hero level/readiness và tiền sau commit, rồi Continue về menu.
- 13 map nguồn, collision RGBA, waypoint/action, spawn, CTF flag, domination point và pickup. Static physics boxes được nạp riêng từ manifest; collision surface, vùng nước/killbox có đường xử lý trong core. Bộ 13 map trích hiện tại không có active water hoặc named killbox placement.
- 7 mode: DM, TDM, CTF, Domination, One Man Army, Gun Game, Team Gun Game. Gun Game dùng các bảng nguồn cho score 10/15/25/50/75 và hai challenge reverse/rocket; score tùy ý ngoài bảng có compatibility ladder và diagnostic.
- 55 vũ khí nguồn, cùng Betsy/Shuriken cho killstreak; hitscan, shotgun, melee, projectile/splash, elemental status, level/rarity/upgrade, clip/spare ammo, fire/reload/swap. Core giữ các giá trị và một số hành vi khác tooltip trong source thay vì tự sửa cân bằng.
- 8 class tuyển được; mỗi hero có XP/level/readiness, trait, flaw, 3 cặp perk, primary/secondary và 2 slot mod. Core cũng có Knight cho template đặc biệt. Có critical/headshot, armor, invisibility, healing/buffs, sentry/turret, elemental beam và các killstreak khác.
- Renderer trong trận ghép display list UnitMC1970 và tay1965/928 với texture từng bộ phận; body/head/color/face/skin/hair lấy từ HeroConfig đã lưu, gồm tay áo, bàn tay và costume đặc biệt. Atlas cũ chỉ còn làm đường tương thích khi thiếu catalog mới.
- Live rig ghép head, front/back arm vào shoulder/head anchor của từng body frame, áp dụng facing, aim, body rotation và scale. Preview hero/deploy dùng tay/súng thực đã trang bị thay cho một pose súng mẫu. Đây là rig sprite theo source frame, không phải chứng nhận toàn bộ transform/timing Flash.
- Pickup health/healthbig, armor/armorbig, ammo/ammobig, timer respawn và giới hạn cộng tài nguyên nguồn. Projectile/ray, effect timeline và turret có presentation riêng. Nhạc menu,6 track trận và special track được nạp từ music catalog.
- Map emitter catalog có 53 placement nguồn; ambient runtime xử lý rain/waterdrop, snow, fish/fairy, spark/geiser và animation đầy đủ của moving effect, với collision/splash, timer, camera culling và giới hạn population. Camera shake đã chạy trong game, dùng amplitude lớn nhất và decay 0.2 mỗi tick nguồn, tắt được bằng Options.

## Campaign và metagame

- Đọc đủ 60 Stats_Missions.addItem:48 nhiệm vụ thường và 12 challenge. Giữ map/mode/score/quân số, preset enemy, named hero, class, appearance, trait/flaw, equipment và extras. Challenge là nhánh tùy chọn: hoàn thành nhiệm vụ thường có thể mở cả challenge lẫn nhiệm vụ thường kế tiếp.
- Roster setup phân biệt preset rỗng với enemy ngẫu nhiên. Preset u("", "", ...) là Engineer với súng mặc định level 1; opponent tự sinh mới dùng class pool và equipment ngẫu nhiên. Campaign/daily/custom có class pool và quy tắc level riêng.
- Custom có selector nguồn map/mode/score/enemies và 6 mức khó riêng: Very Easy/Easy/Medium/Hard/Very Hard/Insane, tương ứng qmLevel integer 1/6/12/18/24/30 trước jitter. Các lựa chọn này thuộc session MatchSettings, không ghi vào profile như một phần tiến trình.
- Custom modifier theo đúng thứ tự unlock nguồn: None/Sky9/Pack Mule có sẵn, Tin Man từ secret1, Wizardry từ secret2, Fiesta từ secret3. Pack Mule giữ spare ammo qua reload; Wizardry không trừ ammo và bỏ qua jam khi bắn. Kill XP được truncate trước addExp với hệ số 1/1/0.4/1/0.2/0.7, nên earned funds cũng giảm; objective XP không bị nhân. Campaign và daily không nhận modifier custom còn lưu trong menu.
- Campaign level dùng jitter nguồn rồi clamp trước raiseLvl; bonus mission và bonus preset áp dụng lên cả hero lẫn owned guns. Level 0 tutorial và enemy vượt 35 được giữ. extra.levelUp chỉ cộng hero sau setup; các slot súng chưa sở hữu vẫn dùng fallback level 1. Stats_Missions.u thay hoàn toàn template extras, nên Doctors of Doom không tự giữ extra skill eMed khi đã có object thay thế.
- Bắt đầu với Wesley và 400 credits. Roster tối đa 15 hero, squad tối đa 5; có recruit, class unlock, named recruit, equipment transfer, perk ở level 5/10/15 và source cosmetic fields. Shop luân phiên 13 category, tổng 12 offer, thay 2 offer sau trận hoặc bù slot đã mua.
- Inventory chứa item riêng với ID ổn định, gun level/rarity/5-bit upgrade và 32 mod:17 weapon attachment,15 armor variant. Giá gun dùng source curved range, giá mod dùng source linear lvlCost; mod không có equip-level gate. Có mua/bán, kiểm tra slot/class/level, cap 24 cho category mod chưa trang bị và source upgrade success/failure/de-star.
- Campaign thưởng blueprint/class/credits/named recruit theo tier và item ngẫu nhiên theo distribution nguồn. Build blueprint trả giá 150×costMod, mở gun vào pool và cấp prototype level 1.
- Trận ghi raw XP từng hero, source exp/gold modifiers, chia 60% XP trong squad, giới hạn earned XP mỗi trận, fatigue và hồi readiness cho hero nghỉ. XP capture CTF/DOM được cộng từ event. Global XP cũ vẫn tồn tại để tương thích save/summary cũ.
- Daily dùng công thức ngày + tháng zero-based của source để chọn map/mode/score/quân số, với ngày Asia/Saigon do app cung cấp. Full calendar date được giữ làm receipt để tránh trùng năm; thưởng thắng tối đa một lần/ngày, qua cả restart.
- Catalog 21 achievement có tên/description/target nguồn; profile tự theo dõi mua/bán, class, level 30,5-star và mốc campaign. Các counter combat theo class được nối từ damage/kill/skill event, gồm turret kill Engineer, unaware kill Ninja và damage trước armor của Juggernaut. Secret2/3 dùng trigger surface/projectile nguồn; Secret1 dùng torso corpse PhysActor tại Gorge theo vùng nguồn. Achievement và secret unlock commit với receipt chung của trận.

## Save và options

- JSON version 3 đọc/migrate version 1/2; giữ tiền, aggregate XP, legacy ownership, per-hero state và equipment. Cosmetic thiếu trong save cũ được bổ sung ổn định mà không tiêu RNG shop/reward.
- Ghi temp + sync + atomic rename, backup generation trước, bảo toàn primary hỏng, phục hồi backup và bảo vệ save version mới. Reward, economy và receipt commit cùng transaction; lỗi ghi không đổi state trong bộ nhớ.
- Sidecar dùng OS file lock và kiểm tra exact bytes đã nạp để phát hiện concurrent writer. Instance dùng dữ liệu cũ bị từ chối ghi thay vì đè tiến trình mới. Lock được OS giải phóng khi process thoát/crash; file sidecar còn lại không tự khóa save.
- Mute tổng, music/sound/voices riêng, right-click action và source graphics/blood/shake preferences được lưu. Music, sound, right-click và camera shake đã được nối runtime; không coi preference được lưu là bằng chứng renderer/voice feature tương ứng đã đầy đủ.

## Những khoảng cách còn lại so với Flash

- Không có general ActionScript/timeline interpreter. Tutorial, cutscene, dynamic map scripts/props và trình tự challenge đặc biệt chưa được chứng minh đầy đủ. Việc nạp hết preset và extras không tương đương hoàn thành 60 nhiệm vụ với parity source.
- Roster dùng RNG có seed để tái lập; không tái tạo chuỗi Math.random() của executable Flash. Một số source event/state chưa có representation tương đương. Custom chưa có opponent squad-code import của Flash.
- Sky9 và Tin Man chỉ thay corpse impulse/joint trong source, không thay gravity/jump/HP của lính sống. Runtime ragdoll mới áp dụng force/joint nguồn qua solver cục bộ, chưa chứng nhận tương đương PhysWorld/Box2D. Fiesta có metadata “Random weapons, every spawn” và hệ số XP 0.7 trong Stats_Misc; export không có nhánh gameplay kiểm tra party, nên không tự thêm random weapon như một công thức mới.
- Corpse chính dùng 14 bộ phận/13 khớp PhysActor, display list/cosmetic/holster, gravity và lifetime150tick nguồn, lực súng và static physics boxes. Solver khớp/va chạm cục bộ chưa phải Box2D; đường rigid pose chỉ còn fallback khi thiếu catalog. Hitbox gameplay không phải pixel/ragdoll hit test của Flash. Moving scenery, blur/glow/blend, lighting và gore chưa đạt parity; ambient emitter có runtime nhưng chưa so sánh frame-by-frame với Flash.
- Composition face/skin/hair và sleeve dùng cùng dữ liệu với menu; chưa có chứng nhận pixel parity với executable Flash, gồm shear/filter và kerning. Options chất lượng/particle/lighting/blood và voices có phần mới chỉ được lưu/UI, chưa có đầy đủ runtime behavior.
- Achievement/counter hiện commit khi kết thúc trận, còn source có thao tác lưu ngay lúc nhận achievement. Secret modifier unlock chưa đồng nghĩa mọi custom match modifier đã thực thi.
- Bot đi theo `AI.as` (cập nhật 2026-12-22, xem cuối file), chưa so với Flash chạy thật. Phần audit sau đây là của bản cũ. Audit cuối gồm 91 tình huống compatibility và 91 tình huống dùng roster có class, súng, stats và fire/reload timing nguồn. Cả hai bộ đều có capture ở toàn bộ 13 map CTF và 13 map DOM; số pass/review cụ thể nằm trong JSON được đóng kèm. Việc giữ điểm hoặc đấu súng trong khoảng hẹp có thể bị heuristic đánh dấu đứng yên, nên không tự đổi tiêu chí để che review.
- Mask rasterize bằng CairoSVG và background bằng resvg, chưa so sánh BitmapData.draw Flash. Chưa có benchmark chính thức hay xác nhận trên một máy Windows/GPU sạch ngoài máy phát triển.

## Kiểm tra có thể tái lập

```powershell
. ./tools/enter-msvc.ps1
cargo test --workspace --locked
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/asset-validation.json
python tools/source_integrity.py
cargo run -p sfh_tools -- audit assets 9000 artifacts/map-mode-audit.json
```

Các nhóm regression gồm profile, roster, custom match, input, camera, ambient/effect và production catalog/schema. Profile kiểm tra migration, economy, roster/perk/appearance, attachment effects, daily, achievement, reward preview, rollback, atomic replace và concurrent save. Roster kiểm tra 180 tổ hợp campaign preset/difficulty, template replacement, level 0/>35, default-vs-owned weapon levels, daily/custom class pool và tính tái lập theo seed. Custom kiểm tra unlock modifier, source difficulty/score lists, enemy limit, XP penalty và cô lập khỏi campaign/daily. Chạy riêng bằng `cargo test -p sfh_app mission_runtime::tests`, `cargo test -p sfh_app frontend::` hoặc `cargo test -p sfh_app profile::tests`.

Các file như artifacts/original-rust-tests.txt, original-heroes-first.png và original-battle-first.png là evidence có timestamp của các build tương ứng. Báo cáo cuối của build nằm ở `current-rust-tests.txt`, `map-mode-audit-summary.json`, `source-roster-audit-summary.json` và `current-delivery-validation.json`. Package ngày 2026-10-29 và các log cũ giữ lại làm lịch sử; không dùng chúng như kết quả của build hiện tại. Tests, asset checks và ảnh nội bộ không thay thế kiểm tra visual/runtime parity với Flash.

Kiểm tra tích hợp input chạy hệ thống thật, không tạo sự kiện bàn phím hệ điều hành: Esc mở/đóng pause, Title → Mission → Squad → Game, chặn deploy khi save được bảo vệ và custom configuration. Tổng số test/check của từng build phải đọc cùng timestamp từ `artifacts/current-rust-tests.txt`, `artifacts/asset-validation.json` và `artifacts/map-mode-audit-summary.json`; không dùng count của build cũ như kết quả của code mới.

Lượt trước khi cập nhật UI tham chiếu: 86 core + 56 app test đều đạt; 19 converter test và 10.667 asset check đạt. Native EXE đã được chạy với asset thật, chụp HUD/nhân vật/custom/results, ghi một receipt trận và mở lại không cộng thưởng trùng. Campaign fatigue tính thêm 0.2 cho mỗi deployment slot trống, trước trait và readiness multiplier; chỉ hero thực sự tham gia chia XP/nhận fatigue, hero nghỉ phục hồi readiness.

Audit cuối: compatibility 87/91 pass, 4 review; source roster 88/91 pass, 3 review. Source roster đạt score limit ở cả 13 map CTF; compatibility có 12 score-limit win và Forest hòa 1/1 khi hết giờ. Cả hai bộ đều có capture ở 13 map DOM, mọi vị trí hữu hạn. Các review còn lại liên quan no-shots/stationary heuristic; chi tiết và hash nguồn/binary ở JSON đóng kèm.


## UI theo ảnh tham chiếu bổ sung — 2026-10-30

Heroes/Deploy dùng Menu actor2090 thay cho gameplay UnitMC: 6.144 record body/skin, 412 frame trong 7 pose, tách face/hair, 1.975 PNG dùng chung, registration nguồn và súng/holster đang trang bị. Readiness dùng đúng thứ tự pose TIRED/INJURED/CRITICAL của Menu.as. Roster có status portraits, màu áo, trait/flaw/streak/perk icons và mod slots. Deploy có hai trạng thái nguồn: info card y415 và Start khi bình thường; khi chọn thành viên card dịch lên20, Start ẩn, roster xuất hiện y515. Chọn captain, thay/xóa thành viên và xác nhận dismiss được kiểm tra qua input system thật.

Inventory có 24 ô (4×6); Store 12 offer (2×6), thẻ súng và sao nâng cấp nguồn, 342 presentation (57 weapon×6 rarity), font nguồn. Thẻ Rehab fixture khớp Lv30/DPS449/Impact73/FireRate7/Accuracy99/Ammo6/$3837. Hover không làm mất nút thao tác của thẻ đang chọn. Workshop dùng picker, blueprint và upgrade state thực.

Missions bỏ lưới nút tạm, dùng nền chiến dịch nguồn, 48 điểm đường chính +12 challenge, trạng thái khóa/chọn/hoàn thành và cuộn ngang. Custom dùng đúng panel frame2 và các mũi tên mode/score/map/mod/enemy/difficulty, enemy-level range nguồn. Đường cong đi qua control points nguồn nhưng nội suy Catmull–Rom trong Rust vì thư viện SplineMethod ngoài không có trong export; fog/alpha/scroll easing chưa giống đầy đủ. Squad-code import chưa triển khai.

HUD sửa phông/căn chữ, số HP ceil, ammo spare ba chữ số, tên custom weapon và thông báo killstreak; bỏ banner/timer cố định không có trong ảnh tham chiếu. Minimap Radar đã bổ sung trong lượt sau; killfeed nhiều màu/từng dòng còn thiếu. Cutscene, ragdoll, voice và các khoảng cách gameplay ở trên vẫn tồn tại; cập nhật UI không chứng nhận game hoàn chỉnh giống Flash.

Kiểm tra tài nguyên lượt UI: 26 Python tests, 23.288 asset checks; 18.595 file nguồn nguyên vẹn. Test Rust và ảnh chụp native của build cuối nằm trong artifacts/current-rust-tests.txt và artifacts/reference-*.png. Fixture đối chiếu nằm riêng artifacts/reference-fixtures, không sửa save chơi mặc định.

Build UI cuối: 86 core +74 app =160 Rust tests đạt; 26 Python tests và23.288 asset checks đạt. Native capture campaign/custom/Heroes/Inventory/Deploy/HUD đã mở với assets thật; vẫn giữ các giới hạn nêu trên.


## UI/UX theo 8 ảnh mới — 2026-10-30

Options dùng nền máy tính xanh, không giữ hitbox navigation ẩn; có Back về trang trước, toggle preference và Delete Data mở xác nhận riêng. Enter không xác nhận xóa. Dữ liệu chỉ reset khi người chơi click nút xác nhận; fixture kiểm thử và save chơi mặc định tách riêng.

Onboarding menu dùng overlay/hình bàn tay nguồn, các tab giai đoạn đầu, phần thưởng class có biểu tượng vector độ phân giải cao. Heroes có nút HEROES mở/đóng roster, slot súng mặc định ghi DEFAULT. Hộp tuyển hero dùng silhouettes và nút Recruit/Cancel nguồn, class ngẫu nhiên từ pool đã mở và giới hạn một lượt thuê mỗi ngày game. last_hire_day được lưu tương thích profile version3. API recruit_hero dùng nội bộ/tests vẫn cho tạo hero trực tiếp; UI dùng transaction hire_random_hero có giới hạn ngày.

Kết thúc trận: bảng score/kills/deaths trên chiến trường tối, Enter/Continue chuyển Battle Results hangar có portrait, XP, EMPTY slot, hero unarmed quay trái và Day/Funds. Enter lần nữa về Missions; reward vẫn commit đúng một lần lúc trận kết thúc. Mở class đầu tiên có modal New Class khi về menu.

Radar dùng wall frame50 và BH glyph nguồn trên13 map, giữ transform/tint/mask, camera quanh hero đang điều khiển; chỉ hiển thị player/ally/objective theo nguồn. Có tên/class/level trên đầu nhân vật, hướng dẫn trận đầu theo ngưỡng điểm nguồn. Blur/glow và font8pt-st chưa chứng nhận pixel parity. Tutorial script/physics/cutscene đầy đủ vẫn là khoảng cách đã nêu ở trên.

36 plate/overlay fullscreen render density2, giữ hitbox800×600; RAM texture giải mã riêng nhóm này khoảng264MiB. Asset catalog/cỡ PNG được kiểm tra theo density. Kiểm thử build này:84 app +86 core =170 Rust tests;33 Python tests;23.511 asset checks. Các báo cáo artifacts/current-* vàuiux-*.png là bằng chứng build này; báo cáo audit bot cũ vẫn còn giá trị vì core không đổi, không dùng để chứng nhận UI parity.

## Sửa animation, hover và nhận diện hero — 2026-10-30

Menu Heroes/Deploy giữ sprite và cập nhật timeline riêng ở30Hz; chữ HUD, tên/level trên đầu hero, radar và pickup cập nhật entity hiện có. Hover theo vùng tương tác, có chuyển sáng và phản hồi khi nhấn; pause/results chỉ dựng lại khi nội dung đổi. Kiểm thử render thật kiểm tra entity ID giữ nguyên trong hover, animation, thay giá trị HUD và di chuyển camera.

`gameplay_actors.json` giữ325 display list body nguồn,57 bộ timeline tay/súng, rarity và vị trí súng đeo. Renderer chọn từng bộ phận bằng body/head/color/face/skin/hair đã lưu; không đổi da theo class hoặc tên Wesley. Texture được nạp trước để tránh chớp khi reload/đổi súng, sprite được tái sử dụng; corpse giữ cùng ngoại hình. Các costume thường và costume đặc biệt,8 màu da,3 khuôn mặt và13 lựa chọn tóc có kiểm tra coverage. Phép tách rotation/scale của matrix chưa tương đương mọi shear/filter Flash; corpse vẫn dùng chuyển động đơn giản.

HUD dùng icon vector mật độ4× với transform/pivot nguồn; bổ sung cờ DOM A/B/C và trạng thái cờ CTF theo Hud.as. Hiệu ứng pickup, killstreak, Juggernaut, fire/acid và buff dùng clip nguồn. Smoke ghi vị trí trước teleport trong event để render flash cả nơi đi và nơi đến; không đổi RNG/gameplay. DOM/CTF giữ đúng thứ tự layer, CTF stand dim/freeze/resume khi cờ bị mang đi.

Ảnh và log kiểm tra lượt này dùng tiền tố `artifacts/effects-`; profile fixture riêng không sửa save chơi mặc định. Các kiểm tra và đối chiếu source không thay thế chứng nhận pixel parity với executable Flash.

Kiểm tra cuối lượt sửa:104 app +86 core =190 Rust tests và40 Python tests đạt. Có regression qua serialize save → roster → deploy → đổi hero → respawn → reset, kiểm tra đủ57 súng×6 rarity,864 tổ hợp cosmetic, render giữ entity ID và portrait không phụ thuộc tên Wesley. Catalog/texture được xác thực lại; cache asset đã ghi lại sau khi sinh toàn bộ tài nguyên mới.

## Icon category cho sidebar Inventory — 2026-11-01

Sidebar của Inventory, Workshop inventory và Heroes equipment giờ vẽ icon cho từng category, lấy từ art nguồn đã export (`assets/derived/scripts/ui.json`, mảng `icons`, symbol 2034): `gun0`..`gun12` theo đúng thứ tự type ở `Stats_Guns.as:712-715` và cách `Menu.as:1157` chọn frame (`inv{i}.mc_icon.gotoAndStop("gun" + i)`); hàng Unequip dùng `gun13` (`Menu.as:1168`). Không phải sửa `tools/`, không chạy lại `-PrepareAssets`; `SFH3_datas/` nguyên vẹn.

Vòng ngắm (reticle) trong ảnh gốc là hoạ tiết của tấm nền bake-in chứ không phải `mc_icon`, và bản port đã che tấm nền đó, nên sidebar chỉ vẽ glyph. Ô icon `[9, y+1, 20, 20]` nằm trong row (row port bắt đầu ở x 6 thay vì mép nút nguồn −48.55) để không đè thanh ACCENT 3 đơn vị của hàng đang chọn; label dời 16 → 33, cột số lượng giữ nguyên. Glyph giữ đúng tỉ lệ riêng (letterbox theo `badge_geometry`, không kéo giãn) và tint theo trạng thái hàng: `TEXT` bình thường, `DISABLED` khi slot không dùng được, `DANGER` cho "Inventory full".

Kiểm thử: 129 core + 181 app = 310 Rust tests đạt. `sidebar_category_icons_exist_in_exported_ui_art` đối chiếu từng `gun{kind}` có trong `ui.json` cùng `OriginalUi.badges`/`badge_geometry` với kích thước = width/density (`gun13` chỉ kiểm tồn tại), và `sidebar_renders_every_category_glyph_between_row_and_label` render thật để chắc mỗi glyph được vẽ ở z 106.6 giữa row và label — nếu bỏ lời gọi vẽ thì test đỏ. Ảnh chụp native: `artifacts/ui-category-icons/`. Vị trí/cỡ icon là xấp xỉ theo nguồn (nguồn vẽ ở scale 1.4995, port letterbox trong ô 20 đơn vị, neo giữa thay vì theo pivot); chưa có kiểm thử ảnh tự động và không phải chứng nhận pixel parity với Flash.

## Tooltip sidebar và panel mission — 2026-11-01

Hover một dòng category từng hiện **hai** tooltip chồng nhau: `inventory_ui::sidebar` vẽ tooltip themed (`category_help`, có "N in storage") còn InfoBox mô phỏng Flash vẫn vẽ tiếp vì node `weap0..weap12` còn trong `ui.screens` dù tấm nền đã bị che. Nay `original_ui::info_hover` bỏ qua các entry `STATS_INFO` có id bắt đầu bằng `weap`, nên mỗi dòng chỉ còn một tooltip; `$class`, `$status`, các cột stat và 5 tab giữ nguyên hành vi. Phạm vi thực tế chỉ `inventory`, `heroesInv`, `workshopInv` — ba screen duy nhất có node `weapN`; store và workshop không có node này nên chưa từng bị.

Panel chi tiết mission được restyle theo ảnh tham chiếu: tiêu đề căn giữa màu amber (`#ffcc00`, cỡ theo node `box_mission.txt_mission`), MODE/TEAMS bỏ chip và căn value tại một cột (x 622.15), header REWARD kèm kẻ sáng hết bề rộng, ENEMY LEVEL value căn trái, DIFFICULTY dùng tam giác phẳng vẽ từ sprite (`#b2b2b2`) thay nút chevron, nút SELECT SQUAD bỏ chevron. Phần thưởng không còn tile/viền do code vẽ: runtime vẽ thẳng art `box_mission.item` (ItemContainer symbol 2345) theo nhánh Menu.as:691-760 cho tier đang hiển thị — `none`, `random` (đã thắng độ khó này), `random2`, `gold`, `features`, `class2` (icon class trắng glow đen + "New Class"), `class3` (unique hero `$cls`: glow cam `#ff9900` + "Unique Hero" vàng `#ffcc00`, chỉ có ở tier INSANE trong dữ liệu) và `blueprint` (GunMC trên thẻ blueprint, depth 19 blend INVERT, "BLUEPRINT <Stats_Guns.i>"). Art do `prepare_ui.mission_card_art()` sinh (`mission_item_*`, `mission_mode_*` trong `ui.json`; resvg: `tools/resvg_exports/export_mission_card.py`); glow/drop shadow của Flash được nướng xấp xỉ bằng một lượt box blur, chưa so pixel với Flash. Icon mode (`mc_mode`, x2 kèm drop shadow) và tên map (`txt_map`, chữ phải kèm glow đen giả lập bằng 8 bản lệch) nằm thẳng trên preview, không còn hộp nền/viền. `mc_diffshield` dùng frame curDiff+1 (khiên đỏ / H / H cánh) và `txt_diff` dùng màu nguồn (trắng / `#ffcc00` / `#cc3300`); `mc_beatshield` (x0.6) hiện khiên hoàn thành tốt nhất hoặc dấu "!"/check của daily; daily ẩn stepper/khiên và hiện "+10x Better reward chance!" / "Already completed."; tiêu đề challenge màu `#ff6600`, `txt_special` màu `#ffcc33`. Khi bỏ qua tier, port vẫn trả mọi tier như PostGame.as nhưng thẻ chỉ hiện tier cao nhất như nguồn. Hit rect và `Action` của stepper/`bt_play` không đổi; tam giác mang `NativeButtonVisual` nên vẫn sáng lên khi hover dù không còn hộp nút. Nhánh Custom dùng chung kiểu tiêu đề/stepper.

Kiểm thử: 129 core + 182 app = 311 Rust tests đạt, thêm `original_ui::info_tooltip_tests::sidebar_category_rows_raise_only_the_themed_tooltip` (3 trang × 13 hàng không còn InfoBox; tab `missions`, cột `health` vẫn trả đúng). Ảnh đối chiếu: `artifacts/recon/panel-compare.png` (trái: port, phải: ảnh đích), `missions-final.png`, `custom-after.png`. Chưa khớp: font nguồn hẹp hơn font trong ảnh Flash, tile "?" chỉ hiện khi chưa biết phần thưởng (port giữ hiển thị phần thưởng đã biết), vài hàng lệch ~3px do dùng toạ độ node của plate; không phải pixel parity.

## Đội địch Custom đổi mỗi trận và nội dung Store — 2026-11-01

`MatchSettings.setupMatch()` chạy lại mỗi lần deploy và sinh bot địch bằng `Stats_Classes.newHero(UT.randEl(classesAll),"enemy")` + level `clamp(qmLevel*UT.rand(0.8,1.2),1,40)`; `UT.rand/randEl` là `Math.random()`, không seed, không lưu vào save (`MatchSettings.as:283-300`, `UT.as:102-105`). Port trước đây dùng seed cố định `((mission+1)*997)` nên chơi lại Custom vẫn ra đúng đội cũ. Nay `mission_runtime::roster` lấy seed từ entropy của tiến trình cộng bộ đếm `AtomicU64` tăng mỗi lần setup (`next_match_seed`), còn `roster_with_seed` giữ nguyên để replay/test; `--demo`/`--smoke-test` dùng `capture_seed` nên ảnh chụp vẫn ổn định. Không thêm field save, không đụng `profile.rng_state`, không đổi trả thưởng. Vì nguồn cũng jitter campaign/daily, các chế độ đó cũng đổi đội mỗi trận như Flash; test cũ được chuyển sang `fixed_roster` (seed cố định) để không flaky, và test tích hợp tự disarm bot trước khi kiểm Pack Mule.

Store: đối chiếu `SD.as:534-588` (`createStoreRow`/`nextStoreRow`) và `Stats_Perks.as:194-258` cho thấy nguồn chỉ bán 11 category súng + `weapAr` (type 5, 17 weapon mod) + `armorAr` (15 món equipment có `armorName`); skill/killstreak là type 6 trong `streakAr` và **không bao giờ** là hàng store. `attachment_catalog()` của port đã lọc đúng 32 món đó, nên không có skill nào bị bán — thứ dễ nhầm là 15 món equipment dùng chung id perk của hero và hiện icon perk (tên card vẫn là tên equipment, ví dụ `damage1` → "E.M. Shield", `reload` → "Tactical Ammo"). Hai lỗi thật đã sửa: `refresh_shop` dừng cả vòng khi một category không có blueprint đã build (store kẹt dưới 12 offer vĩnh viễn) nay bỏ qua draw đó và xoay tiếp như `createStoreRow`, có guard 13 draw rỗng; `validate_metagame` xoá item khi id trùng giữa các list (làm store của save cũ biến mất) nay cấp id mới, chỉ loại món không resolve được rồi refill store về 12. Không đổi schema, `SAVE_VERSION` vẫn 4.

Kiểm thử: 129 core + 188 app = 317 Rust tests đạt, thêm test reroll roster, pool store đúng 17+15, 400 lần roll store luôn 12 offer và không có skill, category rỗng vẫn đủ 12, save cũ có id trùng được renumber thay vì mất item. Ảnh: `artifacts/store-check/store-before.png` (trống) và `store-after.png` (đủ 12 offer: 10 súng + GEAR + MOD). Chưa làm: art `_<sprite>` của equipment chưa được export nên card vẫn dùng icon perk (muốn khớp tuyệt đối phải sửa `tools/prepare_perks.py` rồi chạy lại `-PrepareAssets`); nhãn type trên card đã được bỏ theo yêu cầu, xem mục dưới.

## Bỏ nhãn type trên Store, xác nhận hàng store không phải skill — 2026-11-01

Theo yêu cầu, ô Store và card mở không còn vẽ nhãn type `Stats_Perks.setType` (`UTILITY`, `ATTACHMENT`, `DEFENSIVE`...) hay dòng "ATTACHMENT/EQUIPMENT - any class". Shelf giờ chỉ có icon + tên đúng như frame `idle` của `ItemBox`; card mở chỉ còn tên, icon và mô tả. Đây là khác biệt có chủ đích so với `ItemBox.as:385` (nguồn vẫn đặt `stats.txt_rarity` khi mở card); `AttachmentDefinition::type_name/type_rgb` vẫn giữ để đối chiếu nguồn và test pool. Ba món trong ảnh người dùng gửi vẫn là hàng nguồn, không phải skill: `Sharpened Edge` = `addItem(5,"dmg2",...)` (`Stats_Perks.as:150`), `Nitrogen Rounds` = `addItem(5,"bice",...)` (`:162`), `Optic Camo` = `addItem(0,"detect1","Silent","Optic Camo",...)` (`:91`) có `armorName` nên vào `armorAr`; cả ba được `SD.as:534-588` đưa vào 12 offer như `weapAr`/`armorAr`, không phải `streakAr` (skill/killstreak). Ảnh kiểm: `artifacts/store-capture.png` (ô Optic Camo không còn pill `UTILITY`). `cargo test -p sfh_app --locked`: 194 test đạt.


## Dải chọn đồng đội khi chết — 2026-11-01

`Hud.createHeads()` (`Hud.as:212-230`) dựng 5 ô `head0..head4` và vẽ **đầu nhân vật thật** bằng `Stats_Classes.setSkin(head, unitInfo, true)`, khung đổi theo `ceil(status/100)`, chỉ hiện khi `player.dead` (`Hud.as:400`), bấm để đổi người điều khiển (`:505-526`). Port trước đây vẽ badge class trong các ô đó. Nay `gameplay_ui::squad` dựng đầu bằng đúng các lớp mà actor trong thế giới dùng (`GameplayActors::head_tile`: head + face + hair theo `head_frame/color/face/skin/hair` đã lưu), khung màu theo trạng thái lấy từ `menu_actor::status` và ACCENT cho ô đang điều khiển; đồng đội đã chết vẫn hiện mặt (alpha 0.75) kèm đồng hồ hồi sinh đặt dưới ô để không che mặt; nếu actor chưa sẵn sàng thì fallback về texture đầu bake trong `heads.json`, cuối cùng mới tới badge class. Vị trí/kích thước hit và hành vi phím 1-5 giữ nguyên.

Kiểm thử: 129 core + 189 app = 318 Rust tests đạt, thêm `hud_squad_heads_use_the_hero_head_art_while_dead` (dead → ô vẽ đầu nhân vật, không chỉ badge). Ảnh: `artifacts/hud-ref/port-dead.png` (trước), `source-dead.png` (nguồn), `after-dead-hud.png`, và `after-cosmetics-zoom.png` (đổi hair/face/skin thì đầu trong ô đổi theo — chứng minh dùng đúng cosmetic đã lưu). Vẫn chưa có test ảnh tự động; `heads.json` chỉ bake face1/skin1/hair1 nên chỉ dùng làm fallback.

## Scoreboard không bắn và đường đạn cannon/hóa học — 2026-11-01

Bảng điểm (Tab) chỉ là overlay, thế giới vẫn mô phỏng; trước đây `collect_input` vẫn nhận cú click nên đóng bảng là vừa bắn một phát. Nay khi `menu.scoreboard` bật, `fire`/`skill` và `queued_fire` bị xoá (giữ aim/movement để nhân vật không quay đầu); test `scoreboard_overlay_never_fires_the_weapon` kiểm click trong lúc mở bảng không tạo phát bắn nào.

Đường đạn: đọc `Bullet_Proj_*.as` cho thấy cannon/rocket (SMAWG, M202, Panzer, GL06/MK32, DSR1, Shuriken) **không** có sprite đạn hay line — mỗi bước bay gọi `Game.createEffect(x, y, params[0])` (SMAWG 7 bước/tick, M202/Panzer 2, GL06 3) và mỗi effect tự chạy hết clip (`Effect.as:38-50`) nên thành vệt khói dày; còn hóa học (Acid Hound, Flame, Freeze — `Bullet_Proj_Frames.as:21-57`) là `bitscreen.paint` bitmap tại nửa bước, frame 1-based tăng mỗi lần, không xoay, bitscreen xoá mỗi frame. Port trước đây vẽ **một sprite** `visual_id` ở vị trí cuối, frame theo `age_ticks` và xoay theo vận tốc — sai cả hai nhóm. Nay core phát `Event::Effect` cho từng mẫu bước và `Event::Paint` cho paint của Proj_Frames, app dựng burst giữ đúng độ dài clip và paint sống một tick, bỏ hẳn sprite đạn đơn. Nhóm line (Line_Basic, Line_Bend Ion Cannon, Line_Electric Rail Gun, Line_Zapper Tesla) giữ nguyên hành vi đã đúng và được khoá bằng test.

Kiểm thử: 133 core + 191 app = 324 Rust tests đạt. Thêm test cho Effect/tick của từng nhóm projectile, paint 0/1-based của acid, Ion Cannon hai lớp màu/độ dày/alpha và tàn 10 frame, cùng test scoreboard. Chưa khớp: mật độ graphPart mới map theo `graph_particles`, chưa mô phỏng cull ngoài màn hình và biến thể xoay `rotAmt`; chưa so pixel với Flash và ảnh chụp CLI không bắt được cảnh rocket bay (bot trong `--demo` không nổ súng), nên phần trail mới chỉ được kiểm bằng test + đối chiếu source.

## Killfeed, Resume và số hồi sinh — 2026-11-01

Killfeed bỏ tấm nền đen: nguồn chỉ vẽ text (`Hud.killCont`), nên dòng kill giờ trong suốt và nhìn xuyên qua trận đấu. Nút RESUME ở menu tạm dừng trước đây vẫn bắn một phát vì cú click còn giữ trạng thái `pressed` ở frame đầu sau khi unpause; nay `Match.suppress_fire` bật khi Resume và chỉ nhả sau khi chuột được thả, nên không có phát bắn nào từ cú bấm đó (`collect_input`, `Action::Resume`). Số hồi sinh của đồng đội đã chết trước đây vẽ dưới ô (y 589..599) nên bị cắt ở mép stage 600; nay chip phím và số đếm nằm chung hàng dưới trong ô (chip 12×11 bên trái, "Ns" bên phải), luôn hiện đủ.

Kiểm thử: 133 core + 192 app = 325 Rust tests đạt, thêm `the_click_that_dismisses_pause_never_fires` (giữ chuột → không bắn, thả rồi bấm lại → bắn bình thường) bên cạnh test scoreboard. Ảnh: `artifacts/hud-ref/squad-numbers-zoom.png` cho bố cục ô mới; killfeed chưa có ảnh chụp vì CLI không tạo được cảnh có kill.

Dòng killfeed "Suicide" của nguồn dùng màu `0xff99ff` (`Hud.addKillFeed`), nhưng `killfeed::theme_rgb` lại map màu đó sang `palette::TEXT` nên chữ ra trắng. Nay giữ đúng hồng `#ff99ff` và test khoá lại (`theme_rgb(0xff99ff)` phải đỏ>0.9, xanh lá<0.7, xanh dương>0.9 và khác `palette::TEXT`).

## Mũi tên killstreak và tên của nhân vật tàng hình — 2026-11-01

`Unit.startKillstreak` bật `Hud.mc_streakarrow` (symbol 3570, node `x 741.4 / y 465.45 / 31×36.85`) cùng dòng "… ready!" và tắt trong `endKillstreak`/`setKillstreakNum` khi chưa đầy. Port trước đây chỉ đổi màu badge và chữ "[E] READY". Nay `gameplay_ui::weapon_card` vẽ mũi tên xuống màu amber đúng vị trí node nguồn, nhấp nhô nhẹ theo tick cho dễ thấy; art của clip không được export nên hình được dựng lại từ primitive (thân + tam giác) có `StreakArrowArt` để test khoá (`ready` mới có, đang nạp thì không).

Tên trên đầu: nguồn giữ `txt_name` **bên trong** clip của unit (`Unit.as`), nên khi tàng hình (alpha clip về 0) tên biến mất theo. Port vẽ nhãn tên thành entity riêng nên vẫn hiện. Nay `gameplay_ui::draw` bỏ qua unit có `status.invisibility >= 0.7` (cùng ngưỡng `effects.rs` dùng cho trạng thái vô hình), nhãn cũ được đặt Hidden và tự hiện lại khi hết tàng hình.

Kiểm thử: 133 core + 194 app = 327 Rust tests đạt, thêm `ready_killstreaks_raise_the_source_down_arrow` và `cloaked_units_hide_their_name_tags` (test lọc `UnitLabelShadow` vì shadow là entity con giữ Visibility riêng). Ảnh: `artifacts/hud-ref/streak-arrow-zoom.png` (dùng probe ép streak ready, đã revert). Chưa khớp: mũi tên là hình dựng lại, không phải art symbol 3570; nhịp nhấp nhô là xấp xỉ, chưa đo theo timeline clip nguồn.

## Nhãn trên đầu khi ninja tàng hình (sửa lại) — 2026-11-01

Bản sửa trước (ẩn tên khi `invisibility >= 0.7` cho mọi unit) chưa đúng nguồn. `Status.as:934-947`: unit đang điều khiển (`focused`) hoặc team 1 chỉ mờ `Unit.MC` (`1 - sInvis*0.8`), còn `txt_name`/`txt_level`/`icon`/`mc_hp` nằm cạnh `MC` trong symbol2040 (`Unit.as:14-24,148-149`) nên vẫn rõ; unit khác mờ cả clip (`alpha = 1 - sInvis`), mất cả tên, cấp, icon lớp và thanh máu. Ngưỡng 0.7 chỉ dùng cho hiệu ứng trạng thái/chữ "focus" (`Status.as:611-1074`), không dùng cho nhãn. Team 1 nguồn tương ứng team 0 của port ở chế độ đội và One Man Army; chế độ cá nhân mọi unit là team 0 nguồn (`MatchSettings.as`).

Port trước đó: ẩn cả tên của chính người chơi/đồng đội ninja, không bao giờ ẩn thanh máu (`draw_health_bars` bỏ qua invisibility, lộ vị trí địch tàng hình), và thân actor dùng `team == team người chơi` nên ở deathmatch (port gán team `i % 2`) nửa số địch ninja vẫn hiện mờ 0.2. Nay `gameplay_ui::cloak_alpha` trả `(body, overhead)` theo đúng công thức trên, dùng chung cho nhãn tên (đổi màu theo độ mờ, không tạo lại entity), thanh máu, `gameplay_actor` và sprite actor cũ trong `main.rs`.

Kiểm thử: `ninja_stealth_fades_enemy_overhead_but_keeps_own_and_ally_tags` thay `cloaked_units_hide_their_name_tags`, dùng `HeroConfig::for_class(Ninja)` + `configure_hero` (Status.reset đặt sInvis = 1) và một tick thật để kiểm alpha giảm dần; 196 app + 133 core tests đạt. Chưa so trực tiếp với Flash; chữ nổi (headshot/critical/dodge…), killfeed, radar không đổi vì nguồn tạo chúng ngoài clip unit.

## Art armor gốc trên card Store/Inventory — 2026-11-01

Armor như Optic Camo (`detect1`) dùng chung id với skill hero ("Silent"), nhưng `ItemBox.as:391-395` khi `armorPerk` bật và perk có `armorname` thì chuyển clip perk sang frame `"_" + sprite` (art thiết bị), không dùng icon khiên của skill. `armorPerk` được bật ở store, inventory, ô armor của hero và GetItem (`Menu.as:944,1188,1271,1303`, `GetItem.as:128`). Port trước đó vẽ icon skill nên card store trông như bán skill.

`tools/prepare_perks.py` nay export thêm 15 frame `_<sprite>` của symbol2327 thành `images/armor_icon_<id>.png` và trường `armor_icon*` trong `perks.json` (tên không chứa `_arm` để không bị `asset_layout` xếp vào `sprites/`). Máy này thiếu `libcairo-2.dll` nên đã chạy qua `tools/resvg_exports/export_armor_perks.py` (resvg; chỉ thêm trường armor, icon skill cairo giữ nguyên). `original_ui` nạp art này theo key `_<id>` mà `inventory_ui::perk_image` đã tra; ô armor ở màn hero cũng dùng `perk_image`.

Kiểm thử: `every_store_armor_has_its_own_underscore_art_distinct_from_the_skill_icon`; 201 app + 133 core tests đạt; `validate_assets.py` pass, `asset_layout.py --check` 0 lỗi; ảnh `artifacts/armor-store-open.png` (profile thử `artifacts/test-profile-armor.json`). Bg frame 20 của ItemBox chưa áp dụng vì card port đang dùng khung vẽ lại. Chưa so trực tiếp với Flash.

## Màn title theo Logo_Splash, nhân vật chuyển động — 2026-11-01

Nguồn: `Logo_Splash.as` / symbol232. Timeline dừng ở frame 13 (`frame13(){stop()}`), bấm PLAY chạy tiếp 14–70 rồi `splashDone`. Frame 1–12 là morph shape 223 màu trắng mờ dần (chớp trắng mở màn). Bảy anh hùng là sprite con có timeline lặp riêng — symbol 186 (67 frame), 195 (77), 203 (75), 210 (65), 186, 195, 221 (71) — mỗi người gồm một bản viền sáng (color transform mult 0.76 + add) và một bản gần đen đè lên; chúng vẫn chạy khi timeline cha đã dừng. Bản gốc không có vệt sáng quét qua và không zoom/parallax.

Port trước đó vẽ frame 13 phẳng (nhân vật đứng im), thêm vệt sáng, zoom ping-pong, parallax chuột và fade từ đen. Nay:
- `tools/prepare_ui.py`: plate `title` bỏ các sprite anh hùng; `title_actor_art()` xuất mỗi lớp anh hùng thành một sprite sheet `images/ui_title_actor_<n>.png` (density 2, 8 cột, viewport chung để không rung; `frames`, `columns`, `cell_pixel_*`, `pivot`, `source_depths`). Mask symbol174 đúng bằng sân khấu 800×600 nên được bỏ qua khi raster (resvg không nhận `<g>` trong clipPath).
- Máy thiếu `libcairo-2.dll` nên chạy qua `tools/resvg_exports/export_title.py`.
- `title_ui.rs`: bỏ vệt sáng, zoom và parallax; vẽ 7 lớp theo thứ tự depth nguồn, mỗi lớp đổi ô sheet ở 30 fps bắt đầu từ frame con 13; mở màn bằng chớp trắng 12 frame. Giữ nút PLAY teal và dải tối chân màn hình như trước.

Kiểm thử: `title_heroes_loop_their_own_logo_splash_timelines_over_a_hero_free_plate`; 202 app + 133 core tests đạt; `validate_assets.py` pass; ảnh `artifacts/title-40.png` và `artifacts/title-75.png` cho thấy tư thế khác nhau. Outro 14–70 (tối dần ~1.9 s) chưa áp dụng, port vẫn dùng chuyển cảnh 0.4 s. Sprite sheet được blend trong không gian tuyến tính của Bevy nên mép anti-alias có thể lệch nhẹ so với Flash; chưa so trực tiếp với Flash.

## Đòn đâm cận chiến và luân phiên tay của vũ khí dual — 2026-11-02

Nguồn: `Guns.as` `shoot()` gọi `setFrame("fire")` rồi, nếu `curGun.isDual`, đảo `dualFire`; `setFrame` thêm hậu tố `"2"` khi `dualFire` đang bật, nên đòn chẵn phát clip `"<frame>_fire2"`. `dualFire` được xoá ở `setGuns`, `swapGuns`, `setTempGun`. Mọi vũ khí cận chiến (Knife, Club, Axe, Katana, Stun Baton) và súng dual (BM9, Judge, Sawed-Off, Uzi, FMG9) đều có `isDual` (`Stats_Guns.as`). Ở Arm1965/928, `knife_fire` (835–847) là nhát chém vòng, `knife_fire2` (849–861) là nhát đâm thẳng; `pistol2_fire2`/`magnum2_fire2` là phát của khẩu thứ hai.

Port trước đó chỉ xuất clip `fire`, nên luôn chém và không bao giờ đâm. Nay:
- `sfh_core`: `Unit.dual_fire` (Guns.dualFire) và `Unit.fire_alt` (clip hiện tại là `fire2`), đảo sau mỗi phát của vũ khí `isDual`, xoá khi đổi súng, nhận/trả vũ khí tạm, cầm/trả cờ CTF, gun game equip và `configure_hero`.
- `tools/prepare_catalog_weapons.py`: thêm clip `fire2` khi nhãn `<frame>_fire2` có trong Arm1965 (kết thúc ở callback `doneShoot`). `tools/resvg_exports/export_fire2.py` chạy converter cho 11 vũ khí qua resvg (thiếu Cairo), giữ thứ tự catalog, thêm display list `fire2` vào `gameplay_actors.json` và cập nhật mục `eng` của `class_weapons.json`.
- `gameplay_actor.rs` (và đường atlas cũ trong `main.rs`): khi `fire_alt` và clip `fire2` tồn tại thì dùng `fire2`.

Kiểm thử: `dual_and_melee_shots_alternate_fire_and_fire2_until_a_weapon_swap` (core), `alternate_dual_shots_play_the_source_fire2_clip_such_as_the_knife_stab` (app); `validate_assets.py` pass. Giới hạn: atlas tay cũ của 7 class ngoài Engineer chưa có ô `fire2` (đường atlas cũ khi đó dùng lại `fire`; đường vẽ vector chính không bị ảnh hưởng). Chưa chụp được khoảnh khắc đâm trong trận và chưa so trực tiếp với Flash.

## Nền ItemBox gốc cho ô Store/Inventory — 2026-11-02

Nguồn: `ItemBox.as` chọn `bg` (symbol2189 "WeaponBoxBG"): súng `bg.gotoAndStop(rarity + 1)` (frame 1–6: xám sọc, xanh lá ô vuông, xanh dương mây, vàng tia, nâu đỏ nứt, tím lưới), perk `perkInfo.type + 10` (frame 10–17, 19; mod vũ khí type 5 → frame 15 xanh nhạt), armor có `armorname` frame 20 (xám xanh). Port trước đó vẽ ô xám đen với một vạch màu rarity ở mép trên.

- `tools/prepare_weapon_variants.py`: thêm `type_backgrounds` (frame 10–20 không rỗng, cùng canvas với nền rarity) và trường `content` (vùng vẽ thật trong canvas) cho mọi nền. Máy thiếu Cairo nên chạy qua `tools/resvg_exports/export_item_backgrounds.py` (chỉ thêm `type_backgrounds` và `content`; nền rarity cairo, súng, sao giữ nguyên).
- `original_ui.rs` nạp `item_bg_f<frame>` cùng `item_bg_<rarity>` và giữ `content` của từng nền.
- `inventory_ui.rs`: `compact_gun`/`compact_mod` vẽ nền gốc phủ kín ô (cắt giữa theo tỉ lệ ô, không méo); hover/chọn là lớp sáng mỏng + viền như trước. Tên có viền đen 1px (bản đen lệch 4 hướng, giống GlowFilter đen) và nhãn LV có nền tối đặc để đọc được trên mọi màu, vì Bevy hòa alpha trong không gian tuyến tính.

Độ trong suốt theo ItemBox (symbol2380): `bg` alpha 0.2 ở frame idle, 0.45→0.87 khi mở, 0.9 khi đã mở, 0.31→0.23 khi đóng. Flash trộn alpha trong sRGB còn Bevy trong không gian tuyến tính, nên port dùng alpha tương đương đã khớp trên mọi màu nền: ô idle 0.07 (≈ 0.2 Flash, nền nhạt, thấy màn phía sau), thẻ mở khi hover/chọn (`gun_card_at`/`mod_card_at`) 0.84 (≈ 0.9) trên nền đặc. Phần chỉ số/mô tả của thẻ mở nằm trên một tấm tối (0.9 tuyến tính ≈ 70%) để giữ chữ trắng của port; bản gốc dùng tấm sáng với chữ tối. Chưa áp dụng hoạt ảnh tăng/giảm alpha khi mở/đóng.

Kiểm thử: `store_cells_use_the_source_itembox_bg_frame_for_every_offer`; `cargo test --workspace` đạt; ảnh `artifacts/store-bg.png`, `artifacts/store-hover.png`, `artifacts/store-hover-mod.png`, `artifacts/inventory-bg.png` (profile thử `artifacts/test-profile-armor.json`). Hoa văn nền là ảnh dọc cắt cho ô ngang nên chỉ thấy phần giữa. Chưa so trực tiếp với Flash.

## Thẻ ItemBox phóng to khi hover ở Heroes — 2026-11-02

Ở màn chọn súng của hero (`heroesInv`) và `workshopInv`, thẻ chi tiết đứng yên ở kích thước ô vì `progression_ui` chỉ chạy `inventory_ui::animate` (easing ItemBox.EnterFrame ×0.5 mỗi frame 30 Hz) cho `inventory`/`store`. Nay điều kiện dùng `inventory_ui::has_item_motion`, gồm cả bốn trang có lưới ItemBox. Kiểm thử: `hero_picker_cards_grow_to_the_opened_itembox_like_the_store`; ảnh `artifacts/heroes-hover.png`.

## Popup tuyển quân, dải roster Heroes, sảnh Deploy và âm click — 2026-11-02

- Tuyển quân: `GetItem.as` bt_hire gọi `InitItem(unitInfo)` ngay, không xếp vào `SD.mapItem`. Port trước đó xếp `Hired` vào cuối hàng đợi và chỉ hiện ở Missions, nên popup "X recruited!" xuất hiện muộn sau khi đã chơi. Nay `Hired` đứng đầu hàng đợi và hiện ngay ở trang đang đứng. Mô tả dùng `Stats_Classes.desc` (bỏ câu "...can now be randomly recruited..." của popup New Class). Test: `hired_popup_leads_queue_and_is_dismissed_once`.
- Dải roster (heroCont 2473): bỏ panel nền, thêm "Heroes ▼" (DefineText 2471, font 2053 Xoireqe 20 px #ffcc00, mũi tên shape 2472) chạy theo dải, glow đen quanh ô, khung chọn đỏ, ô "+" frame 5 màu xanh nhạt. Ô nằm ở `heroCont.y + 3.45`. `Xoireqe.ttf` được thêm vào `FONT_FILES` của `prepare_menu_actors.py`. Máy hiện thiếu Cairo nên chỉ chép file font đúng đường dẫn `asset_path`, chưa chạy lại toàn bộ converter.
- Heroes: READY/LV là chữ trơn, không nền, không viền.
- Deploy (Menu frame 36): nhân vật đặt theo `char0..4` (x/y/scale nguồn, không nhân class size) và xếp lớp char3 < char1 < char4 < char2 < char0. Plate 2777 (dải 0.5/0.3/0.5, track #333333, glow trắng) vẽ trên nhân vật nên che chân. Ô thiếu slot bị ẩn. Ô trống có "Select a HERO" hoặc "Select a CAPTAIN / A CAPTAIN IS REQUIRED". Icon súng `gun<type>` ẩn với Default. Tên súng và "Lv" dùng chữ thường theo ảnh tham chiếu, vì font 23 BlackMajuscles chỉ có chữ hoa. Chưa có easing 415↔395 khi chọn và chưa làm mờ các slot khác.
- Âm click: tab/nút chính, ô roster, ô "+" và Back của Deploy phát `S_Empty` (Menu.as:1761-1766, 2114, 2207, 2246). Click mở hộp mua/bán/build và No/Cancel phát `S_Click`. Test: `main_buttons_and_roster_tiles_use_source_empty_click`.

Ảnh: `artifacts/after-heroes.png`, `artifacts/after-heroes-tucked.png`, `artifacts/after-deploy.png` (trước: `before-*.png`). Chưa so trực tiếp với Flash.

### Sảnh Deploy và HUD — đợt 2

- Slot Deploy giữ chỗ trống như `SD.squad[i] = -1`: REMOVE xóa được cả captain (Menu.as:2218-2223), plate captain trống hiện "Select a CAPTAIN / A CAPTAIN IS REQUIRED", Start ẩn và Enter bị chặn khi thiếu captain (Menu.as:1638). Save chỉ ghi squad gọn khi đã có captain; rời Deploy khi chưa chọn captain thì save giữ squad cũ.
- Bấm lại plate đang chọn thì đóng picker (bt_change, Menu.as:2224-2235). Chọn tile thì điền slot, đóng picker và Start hiện lại. Roster picker trượt lên từ y 605 tới 515 (Menu.as:1667).
- `prepare_ui.py`: bg spot của `deploy_picker` là `deploy` (trước đó rơi về phòng locker của Heroes). Chữ CAPTAIN 2763 và mũi tên 2764 không còn bake vào plate; runtime vẽ chúng với viền đen thay cho GlowFilter, nằm giữa char2 và char0. Plate xuất lại bằng `tools/resvg_exports/export_deploy.py` vì máy thiếu Cairo.
- Hover plate dùng trạng thái button 2338 (trắng 30%, REMOVE đỏ 30%) thay cho viền xanh.
- HUD trong trận: LV, icon class và icon killstreak không còn nền và viền.

Test: `deploy_picker_captain_and_remove_change_the_persisted_squad` (đã cập nhật theo nguồn), `deploy_picker_roster_starts_below_the_screen_and_slides_up`. Ảnh: `artifacts/after2-deploy.png`, `after2-deploy-hover.png`, `after2-hud.png`. Chưa chụp trạng thái picker, chưa so trực tiếp với Flash.

### Thông báo, khung chọn hero, thẻ súng và hiệu ứng Elemental — đợt 3

- Banner `menu.notice` (ví dụ "Can't Equip: requires Lv 4", "Squad code copied") tự ẩn sau 3.5 giây (`expire_menu_notice`). Lỗi ghi save vẫn hiện cho tới khi có thông báo khác.
- Khung hero đang chọn trong roster theo clip `selected` 2069: viền 2.8 px (mask 2065) có tia vàng 2068 trên mép đỏ sẫm 40% (2066). Bản port là khung vàng tĩnh, chưa có chuyển động xoay của tia.
- Thẻ súng ở Heroes: "DEFAULT" và "LV n" là chữ trơn, không nền, không viền.
- Elemental: `sfh_core` đã áp fire/acid/ice/zap/frozen khi trúng đạn theo `Status.damage`. Phần thiếu là hiển thị: Status.as EnterFrame đẩy GlowFilter màu lên unit.MC (fire #ffb600, acid #accc00, ice #ccffff, zap #6666ff, nhấp nháy ở 10 tick cuối, filter sau đè filter trước). Port nhuộm màu tương ứng lên mọi phần của actor (`gameplay_actor::status_glow`). Sprite Bevy chỉ nhân màu, nên đây là tint chứ không phải glow viền mờ như Flash. Hạt lửa/bọt acid và mảng băng khi frozen vẫn giữ như trước. Test: `status_glow_follows_source_filter_order_and_final_blink`.

### Medals, Store, HUD và kết thúc trận — đợt 4

- Medals: mô tả được ngắt theo độ rộng thật của `txt_desc` (khoảng 0.6 em mỗi ký tự với QTypeSquare-Bold) và tự giảm cỡ chữ khi vượt 2 dòng (`fit_lines`), nên không còn tràn ra ngoài thẻ.
- Store/Inventory: "LV n" trên ô và thẻ súng là chữ có viền đen, không nền, không viền.
- Roster Heroes: bỏ mũi tên `mc.newskill` trên ô hero theo yêu cầu. Dấu upgrade chưa chọn vẫn hiện ở bảng trái.
- HUD: icon mode không còn nền. "RESPAWN IN n" không còn hộp, chỉ còn chữ với bóng tối.
- Kết thúc trận theo Hud nhãn "end" (frame 101-251): morph 3709 làm tối arena quanh khung giữa lên đen 69.4% trong 43 frame, morph 3713 phủ đen toàn màn hình lên 97.6% ở frame 224-247, shape 3714 giữ đen tới frame 251 (`Hud.EndGame`). Port chạy hai lớp này theo `end_ticks` (`original_ui::end_fade`). Alpha được quy đổi `1 - (1 - a)^2.2` vì Bevy trộn trong không gian tuyến tính. Bảng điểm và banner vẫn hiện ngay như frame 101 gốc. Test: `match_end_dims_then_fades_to_black_before_end_game`, `medal_descriptions_fit_two_lines_of_the_card`.

### Ulti buff cho cả team — đợt 5

Đối chiếu `Unit.useKillstreak` (heal/armor/rofboost/critboost) và `Status.EnterFrame`:
- Kích hoạt: mỗi đồng đội còn sống nhận effect `healthPickup` (y-40), `shieldHex` (y-40) hoặc `surgeGreen` (y-80). Âm S_Heal/S_Equip/S_Powerup. Thời gian 8 giây. Port đã có đủ phần này, kể cả việc FFA chỉ áp cho người dùng.
- Trong lúc hiệu lực: hạt critBoost/aimBoost/healthRegen cứ 3 frame, regen hồi 1% HP mỗi 3 frame. Port đã có.
- Phần thiếu: GlowFilter đỏ cho critBoost, vàng cho aimBoost, xanh lá cho regenBoost, và rage vàng viền đỏ, nhấp nháy ở 10 tick cuối (xem đợt 6 về cách vẽ).

### Viền glow trạng thái và bảng màu vàng đen — đợt 6

- GlowFilter của Status.as là quầng màu bám theo đường viền nhân vật, không phải lớp nhuộm cả người. Port bỏ cách nhân màu ở đợt 3/5. Thay vào đó, mỗi texture phần thân có một bản silhouette trắng (giữ alpha, `gameplay_actor::silhouette`, tạo một lần rồi cache). Bản này được nhuộm đúng màu nguồn và vẽ thành các vòng lệch 8 hướng phía sau phần thân sau cùng của nhân vật. Nguyên tố và rage dùng 3 vòng (1.2/2.4/3.6 px, xấp xỉ blur 5 px). Buff killstreak dùng 2 vòng nhạt hơn (alpha 0.8). Màu nguồn: rage #ff0000, fire #ffb600, acid #accc00, ice #ccffff, zap #6666ff, critBoost #ff0000, aimBoost #ffff00, regenBoost #00ff00. Đây là xấp xỉ bằng sprite, không phải blur thật của Flash; phần glow bên trong viền của filter gốc không được vẽ. Ảnh kiểm tra `artifacts/after5-glow.png` được chụp với trạng thái ép tạm (đã gỡ khỏi code).
- UI bản port đổi sang màu vàng đen của game: `ui_theme::palette` (ACCENT #ffcc00, nền/hàng/viền đen-xám trung tính), `flow_ui::SOLID/INK` và màu tab, `inventory_ui` COVER/CARD, viền hover, nền title, `ui_motion` SLATE, ClearColor. Chỉ đổi màu, không thêm nền hay viền mới. Màu team trên thanh máu trong trận giữ nguyên vì thuộc gameplay.

### Nền rarity, Can't Equip và bảng màu vàng trắng xám — đợt 7

- Thẻ Primary/Secondary ở Heroes vẽ ItemBox.bg theo rarity (`bg.gotoAndStop(rarity + 1)`, súng mặc định dùng frame 1) bằng `inventory_ui::item_background`, alpha 0.3 (tuyến tính). Popup GetItem "Acquired" của súng thưởng cũng đặt icon trên nền rarity (alpha thẻ mở 0.84).
- ItemBox.InitItem: khi `heroLevel < gunInfo.level`, level hiện màu #ff6600 ("Can't Equip"), ngược lại #ffcc00. Port tô "LV n" của ô và thẻ súng trong `heroesInv` theo level hero đang chọn (`OriginalUi::picker_level`, `inventory_ui::level_tint`). Ở các trang khác, level dùng #ffcc00 như nguồn. Test: `picker_marks_guns_above_the_hero_level_like_itembox`.
- Bảng màu UI chuyển sang vàng/trắng/xám: panel và hàng xám, chữ trắng, nhấn #ffcc00. Chỉ đổi màu, không thêm nền hay viền. Ảnh: `artifacts/after6-heroes.png`, `after6-heroesInv.png`, `after6-reward.png`.

### Chữ dễ đọc hơn — đợt 8

- Cỡ chữ theme của port: SMALL 9.5 → 10.5, BODY 11 → 12, LABEL 12.5 → 13.5. Chữ phụ MUTED 0.72 → 0.8, DISABLED 0.5 → 0.6 trên nền xám.
- Chữ theo cỡ nguồn (bảng Deploy, medals, plate Flash) không đổi.
- Những chỗ khung cố định giữ cỡ cũ để không tràn: 4 nút ở chân trang (9.5), chữ nhỏ trong HUD trận (`HUD_SMALL` 9.5), "+ Empty slot" và gợi ý ở Workshop (SMALL).
- Nút Workshop/Inventory (Primary/Secondary/disabled) đổi từ navy/teal sang vàng/xám. Ảnh: `artifacts/after7-*.png`.

### Âm lượng, PLAY, mũi tên ulti, súng trong ItemBox, Deploy — đợt 9

- Âm lượng (tính năng thêm của port, nguồn chỉ có bật/tắt): `Settings.music_volume`/`sound_volume` (0..10, mặc định 10, gain = bước²). Nút −/+ và phần trăm nằm trong hàng Music/Sound Effects; bấm phần còn lại của hàng vẫn bật/tắt. Nhạc áp gain mỗi frame trong `music::fade`; hiệu ứng nhân gain khi bắt đầu phát (`music::sound_gain`).
- PLAY theo `Logo_Splash`: phát `S_Shot`, frame 14 chớp shape 230 (#ffffcc 30%), frame 15-69 mờ dần sang đen (morph 231), frame 70 `done()` mới vào Missions (`Action::TitlePlay`, `original_ui::title_play_fade`). Trong lúc chuyển cảnh, input bị khóa.
- Mũi tên ulti dựng lại theo shape 3569 (thanh, khe, thân và đầu tam giác cân) và căn giữa trên icon killstreak.
- ItemBox: `setOpen` gọi `cont.gotoAndPlay("hover")`; symbol 2346 frame 2-111 cho súng nhún 0→3 px rồi về (≈3.7 giây). Súng trong thẻ mở nhún theo chu kỳ đó (`ItemVisual.bob`, `gun_bob`). Súng trong thẻ mở 112×56 → 130×65, trong ô lưới lớn hơn, ở thẻ Heroes 116×58 → 126×63.
- Deploy: plate info trượt mượt 415↔395 khi mở/đóng picker (`UiMotion.deploy_info`, hệ số 0.3/frame như Menu.as). Các plate không được chọn tối đi (≈ alpha 0.5 nguồn).
- Còn chưa làm so với nguồn: alpha nền ItemBox tăng/giảm khi mở/đóng, tint 0.8 cho box đã đóng, nhân vật Deploy nhấp nháy/tint khi đang chọn, glow cyan quanh nhân vật đang xem trước.

### Thẻ hover Store/Inventory và nhảy khi tuyển quân — đợt 10

- Store/Inventory: thẻ chi tiết khi hover trước đây đặt đè lên lưới, che hàng ô bên dưới. Nay `hover_panel_rect` đặt thẻ cạnh lưới, ngang hàng với ô đang hover: Store ở bên trái lưới (trên máy slot, rộng 238), Inventory trên cột danh mục (rộng 202). Không ô nào bị che. Heroes picker và Workshop giữ `panel_rect` cũ vì thẻ ở đó có nút thao tác. Test: `store_and_inventory_hover_cards_leave_the_other_cells_visible`. Ảnh: `artifacts/after9-store-hover.png`, `after9-inventory-hover.png`.
- Tuyển quân: GetItem bt_okay trên popup hire gọi `Menu.hiredHero()`, cho actor 2090 chạy nhãn `hire` (Gunslinger: `hire_akimbo`) một lần rồi về pose thường. `prepare_menu_actors.py` thêm `hire` (frame 63-102) và `hire_akimbo` (254-285, `loop: false`). Do máy thiếu Cairo, pose được ghi vào `menu_actors.json` bằng `tools/resvg_exports/export_hire_poses.py`; script không raster, chỉ thêm node record. Runtime chạy đoạn mở đầu này qua `MenuActorAnimation.intro/start`, kích hoạt khi bấm OKAY trên popup Hired (`OriginalUi.hire_pose`). Test: `hire_intro_plays_once_from_its_start_then_loops_the_idle_pose`. Chưa chụp được cảnh nhảy vì cần thao tác tuyển quân thật.

### Popup thưởng, node chiến dịch, sao nâng cấp, máy slot, vòng pickup, tuyển quân — đợt 11

- Popup GetItem: súng thưởng dùng thẻ ItemBox đầy đủ (DPS, 4 thanh, mô tả, sao, giá bán, `inventory_ui::reward_card`) thay vì chỉ ảnh. Gold/features/unique/blueprint dùng art ItemContainer 2345 (`mission_item_gold`, `_features`, `_class3_<cls>`, `_blueprint_<id>`) như `item2.gotoAndStop` trong GetItem. Lớp chặn click của modal (`CancelDismiss`) không còn bị vẽ viền hover vàng.
- Node đang chọn trên bản đồ: frame 2 của mission dot 2167 có sprite 2160 (52 frame, các vòng xanh lan ra). Nay vòng này được xuất riêng (`mission_ring_1..52`, `tools/resvg_exports/export_campaign.py`), dot frame 2 không còn vòng tĩnh, và runtime chạy vòng ở 30 fps (`mission_ui::MissionPulse`).
- ItemBox `star_pow/rps/acc/amm/lvl`: mỗi thông số được nâng cấp có một ngôi sao cạnh thanh, và level được nâng cấp có sao cạnh "LV".
- Máy slot: strip 2737 khi quay có BlurFilter dọc 10 px. `icon` chờ ở frame 5-17 có alpha 0 nhưng converter vẫn vẽ nét viền (apply_color không chạm stroke), gây chữ SFH đè lên cuộn. `UIScene.render` nay bỏ child có alpha nhân 0; `SlotScene.blur_wrapper` thêm feGaussianBlur (std ≈ blur/√12). Xuất lại bằng `tools/resvg_exports/export_slots.py`.
- Pickup: NodePickup 3066 có đế, cột sáng, biển lục giác và `rim` (vòng 3033 xoay 1 vòng/96 frame, ép 0.196×0.052, tô theo màu frame). Port trước đây chỉ vẽ biểu tượng bay. Nay `prepare_pickups.node_art` xuất `pickup_node_<green|yellow|white>` và `pickup_rim`; runtime vẽ đế (alpha 0.5 khi đã lấy), vòng xoay (dừng khi đã lấy). Node tên `$` (frame "none") không có đế/vòng (`Pickup.ground`).
- Ulti sẵn sàng: đợt20 đã sửa lại icon trắng, chỉ hud_bg glow cyan như Unit.as.
- Đối chiếu, không đổi: bot bắn theo `AI.as:572-580` (`0.06 + rps*0.006` × `getLinearRange(aggro,9,1,4)`, Elemental luôn 1) và `Guns.shootDelay` là `uint` (cắt nguyên) như port. Tuyển quân ngẫu nhiên dùng `UT.randEl(SD.bpClasses)` như port; test `random_hire_spreads_over_every_unlocked_class` cho 300 lần thuê với 3 class đều nằm trong 60–140 lần mỗi class.

Màn pause không còn phát cue `S_Click` khi bấm Resume/Quit/Confirm/Cancel, đổi option hay đổi bài: `Hud.as:418-500` không gọi `SH.playSound` cho các nút này, và cú click ngắn đó trước đây nghe như một phát bắn. Đóng pause bằng Esc/P và bấm Start ở Deploy cũng bật `Match.suppress_fire`, nên chuột còn giữ không kích hoạt súng cho tới khi được thả (`collect_input`; test `quitting_from_pause_is_silent_and_never_fires`, `resume_click_is_silent_and_held_button_never_fires`). Đây là test nội bộ, không phải phép so trực tiếp với Flash.

## Buff và viền nguyên tố — 2026-11-03

[Đợt22](22-team-buffs-and-elemental-outlines.md) thay các vòng viền từng part bằng filter của cả pose theo Status.as; buff inner, elemental inner/outer, giáp trắng, setting Glow, Inspire particles và snapshot trước giảm timer. Phần này thay mô tả viền/giáp ở các đợt cũ; giới hạn raster và Flash được ghi trong báo cáo22.

## Chân dung squad HUD — 2026-11-03

[Đợt23](23-hud-squad-source-colors.md) bỏ nhãn1–5/Ns tự thêm dưới portrait; dùng RGBA readiness nguồn và hòa màu encoded sRGB với cảnh thực. Giữ countdown hồi sinh chung, ngoại hình, mask, vị trí và thứ tự overlay theo source.

## Vào trận, ragdoll, cờ CTF và hiệu ứng buff

AI.as vẫn cập nhật hướng ngắm trong đoạn mở trận. Core giữ điểm chuột cho
người chơi và cập nhật mục tiêu bot thay vì dùng tọa độ (0, 0). Lệnh bắn vẫn
chờ hết đếm ngược. AI.spawn đặt điểm ngắm ban đầu (x+200, y-50).

PhysWorld.createCorpse nhận dữ liệu vũ khí kết liễu. Event Death nay giữ lực,
tỉ lệ rời khớp, headshot và tâm nổ tại thời điểm trúng đòn. Ragdoll văng theo
tâm nổ đối với đòn lan. Bộ giải khớp của bản port vẫn là xấp xỉ Box2D.

Guns.swapGuns đặt body.gun của người mang cờ sang flag1 hoặc flag2.
Converter xuất frame 300/301 của symbol 1362. Runtime gắn chúng vào
holster trên thân, ghép cùng animation và hướng quay của hero.

Buff dùng bitmap BH ở tọa độ pixel nguyên như BitScreen.copyPixels và chỉ
tạo burst trong vùng đệm 80 px quanh màn hình. Hạt Crit, RoF và Heal lấy
nhịp phát từ Status.fc của từng nhân vật và có vị trí ngẫu nhiên độc lập.
Aura Heal phát healthPickup tại đồng đội được hồi máu.

Thẻ ItemBox hover vẽ sprite súng trực tiếp để bỏ quầng sáng và phần bóng
nổi quanh báng/nòng. Bộ lọc trên icon perk và bóng chữ vẫn theo dữ liệu nguồn.

Bảng điểm giữ khung hàng, màu phân biệt đội, cột chữ và icon từ
`SFH3_datas/scripts/ScoreBar.as`. Bản port giảm độ sáng của các hàng và dùng
nền tối bên dưới để chữ dễ đọc. Khi Pause, nền phủ hết vùng sáng của panel gốc.

Icon ulti trong HUD giữ art symbol 2034 và bỏ bóng đen ở lớp `mc_streak`
của HUD symbol 3715 theo yêu cầu. Rapid Regen giữ hạt `healthRegen` và
viền trong xanh từ `Status.as`. Khi Rapid Regen chồng Critical Boost,
viền đỏ của Critical Boost được ưu tiên theo yêu cầu.

CTF giữ hình cờ ở bệ (3055) và ba lô trên người (1362), bỏ lớp radial
gradient của hai loại cờ. PostGame dùng một nền portrait chung, vẫn hiện
readiness bằng chữ riêng. Nhân vật trình diễn dùng pose nhảy `levelup` của
symbol 2090, frame 103–132, khi XP vượt cấp. Popup recruit quay lớp `shine`
theo timeline 417 frame của symbol 2068 trên GetItem 2408.

Ragdoll vẫn nhận lực vũ khí từ `PhysWorld.createCorpse`. Giới hạn dịch
chuyển và xoay áp dụng trước tích phân theo `Box2D/Dynamics/b2Island.as`
và `Box2D/Common/b2Settings.as`. Khi đẩy chi ra khỏi nền, solver tách bước
chỉnh vị trí khỏi vận tốc bật lại. Solver va chạm vẫn là xấp xỉ cục bộ.

## Bảng điểm và nét đạn — 2026-11-03

Pause TDM/DM dùng trực tiếp nền bán trong suốt của HUD frame 8 và màu gốc của các hàng symbol3731. `SFH3_datas/scripts/ScoreBar.as` chọn hàng theo đội và người chơi, còn `MatchSettings.as` chèn hàng tổng điểm đội vào bảng TDM. Chữ động, biểu tượng lớp và biểu tượng tử trận có viền đen xấp xỉ bộ lọc glow của SWF.

Theo `SFH3_datas/scripts/BitScreen.as`, bitmap rocket, grenade, Flame Thrower, Freeze Ray, Acid Hound, Pulse Rifle và DSR1 đặt trên lưới pixel với nearest sampling. Trail effect được cull lúc sinh theo vùng đệm 80 px của `Game.as`. Khói rocket dùng hai hướng từ `BH.as`, chọn bằng hash ổn định phía render. Các tia giữ màu và alpha từ `Stats_Guns.as`; nhánh thứ ba của Rail Gun dùng style nhánh hai ở frame đầu như constructor trong `Bullet_Line_Electric.as`, rồi chuyển sang màu xanh nhạt khi tia bắt đầu tàn. Chưa có phép so khung hình với Flash.

## Viền buff đồng đội và assets bản portable — 2026-11-03

`Unit.as` áp Critical Boost, Aim Boost (Rapid Fire), Rapid Regen và hồi giáp cho đồng đội còn sống. Màu viền trong của ba buff có thời hạn lấy từ `Status.as`: đỏ, vàng và xanh lá. Bản port thu blur từ 10 xuống 5 px và tăng strength từ 1 lên 1,35 để nét viền rõ ở kích thước chơi. Đây là tinh chỉnh hình ảnh theo yêu cầu. Ưu tiên viền đỏ khi Critical chồng Rapid Regen giữ theo yêu cầu trước. Giáp dùng filter trắng của nguồn.

Bản portable ưu tiên thư mục `assets` cạnh EXE, kể cả khi shortcut chạy từ thư mục có bản SFH3 khác. Khi thiếu catalog UI hoặc font gốc, chương trình báo đường dẫn cần sửa lúc khởi động. `--asset-root` vẫn chọn được bộ assets cụ thể.

## Backend đồ họa bản Windows — 2026-11-03

Bản portable tái hiện bảng Missions bị xoay và lệch lớp khi ép DX12 trên AMD Radeon 780M (driver 32.0.13032.11). Với cùng EXE, assets và fixture, Vulkan hiển thị đúng bố cục. EXE Windows mặc định chọn Vulkan và tôn trọng `WGPU_BACKEND` nếu người dùng đặt. Gói có `Play-vulkan.cmd` và `Play-dx12.cmd` để chọn backend trực tiếp và ghi thông tin GPU/driver vào `%TEMP%`.

## Bản một file EXE — 2026-11-03

Bộ đóng gói trong `tools/package_single_exe.py` gắn EXE game, assets, launcher chọn backend và Visual C++ runtime vào `artifacts/packages/SFH3-Portable.exe`. Bootstrap Rust trong `tools/portable_launcher.rs` dùng CRT static, tự giải nén theo phiên bản gói vào `%LOCALAPPDATA%/SFH3-Rust/packages`, sau đó mở game. Giải nén dùng thư mục tạm riêng từng process rồi rename để hai lần mở đồng thời không dùng output đang ghi dở. Các lần mở sau tái sử dụng cache. Máy nhận chỉ cần chép file EXE, cần dung lượng cho cả file tải về và khoảng 4 GB cache. Windows 64-bit và driver/backend đồ họa phù hợp vẫn là điều kiện chạy.

Đã kiểm tra lượt đầu tự giải nén và lượt sau dùng cache với ảnh Missions/Pause, profile thử nghiệm riêng. Các kiểm tra này chạy trên máy phát triển và chưa xác nhận mọi GPU hoặc phiên bản Windows.

## Bộ nhớ lúc khởi động — 2026-12-22

Bản trước sập khi mở trên máy Windows 11, 16 GB RAM, RTX 3060 với `memory allocation of 8388608 bytes failed`. `crates/sfh_app/src/asset_reader.rs` thay bộ đọc file mặc định của Bevy: mỗi file được đọc trọn trong một lần, không còn hàng nghìn bộ đệm 8 MiB cùng lúc. Ảnh giao diện và cắt cảnh nạp qua `display_texture`, bỏ bản sao trên RAM sau khi lên GPU. Ảnh bộ phận nhân vật vẫn giữ trên RAM vì `gameplay_status.rs` đọc điểm ảnh để vẽ viền.

Đã chạy 9 lần không sập, gồm menu và một trận trên Frigate. Đỉnh bộ nhớ cam kết còn 6,7–7,5 GB vì app vẫn nạp toàn bộ ảnh lúc mở; chưa thử trên máy 8 GB RAM hay GPU khác. Bản đóng gói ngày 2026-11-03 chưa có sửa đổi này.

`on_demand_art.rs` giữ bốn nhóm hoạt cảnh lớn (nhân vật ở title, kết trận và lên cấp, khung máy quay thưởng, nâng cấp ở Workshop) chỉ khi màn hình cần đến; ảnh cắt cảnh chỉ nạp khi cắt cảnh chạy. Đo 12 giây mỗi lần, cùng máy: title giảm từ 5,3 xuống 4,3 GB khi ổn định (đỉnh 6,4 xuống 5,1 GB), trong trận từ 5,4 xuống 4,3 GB (đỉnh 6,6 xuống 5,6 GB). Các ảnh còn lại vẫn nạp lúc mở.

## Thoát game và báo lỗi — 2026-12-22

- Esc ở Title hỏi "Quit game?", bắt đầu ở Cancel (`dialog_ui.rs`). App gốc không có phần này.
- File lưu hỏng, bị mất hoặc từ bản mới hơn: hộp thoại phải bấm OK, có đường dẫn thư mục.
- Thông báo trong menu có nền đục, tối đa hai dòng, nằm trên dòng gợi ý nhiệm vụ đầu.
- Thiếu tài nguyên: cửa sổ báo lỗi riêng (`startup_error.rs`); chạy với `--capture`, `--frames` hoặc `--smoke-test` thì chỉ in lỗi và thoát mã 1.

Đã thử bằng phím trên Windows. Chưa thử chuột thật, macOS, Linux. File tài nguyên có nhưng hỏng vẫn làm game dừng đột ngột.

## Sửa lỗi giao diện — 2026-12-22

- Danh sách lỗi, ảnh trước/sau và phần chưa sửa: `UI_ISSUES.md`.
- Chữ được dựng theo đúng cỡ cửa sổ; chữ dài tự thu hẹp trong ô (`ui_theme::FitWidth`). Cửa sổ tối thiểu 640×480 và tự thu cho vừa màn hình lúc mở.
- Esc ở trang con lùi một cấp; ở trang chính về Title.
- `prepare_ui.hover_art` giữ màu riêng của nút ở trạng thái rê chuột. Nhãn DISMISS đổi sang trắng, cố ý khác bản gốc để đọc được.
- Chưa thử trên màn hình thật ở tỷ lệ 150%, macOS, Linux.

## Cảnh động trên bản đồ, bàn tay hướng dẫn, vòng xoay — 2026-12-22

`Arena.Init` (`Arena.as:650-656`) chỉ vẽ `imageMC` vào ảnh tĩnh; các con khác của symbol 3454 vẫn là clip sống. Trước đây bản Rust bỏ hết các clip này.

- `tools/prepare_map_decor.py` xuất chúng cho cả 13 map vào `map_decor.json`; `crates/sfh_app/src/map_decor.rs` vẽ và chạy ở 30 fps, kể cả khi tạm dừng. Gồm: tia điện ở Factory và Junkyard, nước, thác, lửa, dung nham, đèn lắc, và đạo cụ đứng trước nhân vật.
- Bàn tay trong hướng dẫn menu (symbol 2553) chạy đủ 30 khung.
- Hộp thoại GetItem hiện vòng xoay (symbol 2390) trước khi có nút trả lời: mua 13 khung, chế tạo 14, tuyển 10, sa thải 21, mở khóa 13, bán 1/20/45/85 tùy món. Enter cũng phải chờ.
- Đã xem bằng mắt cạnh ảnh `DefineSprite_3454_Arena` do FFDec xuất ở 8 map: Street, Factory, Caves, Canyon, Forest, cavesb, cqc, Frigate. Năm map còn lại (Construction, Junkyard, Temple, Volcano, Gorge) không có ảnh gốc để so.

Giới hạn: clip dung nham lớn ở Volcano giữ một nửa số khung (15 hình/giây) để tiết kiệm bộ nhớ đồ họa. Lớp trong mờ phía trước được tính màu theo nền map, nên khi che nhân vật thì chỉ gần đúng. Trong lúc vòng xoay chạy, nút Cancel của bản Rust vẫn bấm được. Dòng `runtime_limitations` trong manifest của từng map vẫn ghi "first timeline pose" cho tới lần tái sinh map kế tiếp.

## Kiểm tra luật, bot và thuật toán — 2026-12-22

- `RULES.md` ghi luật lấy từ ActionScript; `TEST_REPORT.md` ghi test cho từng luật, số liệu mô phỏng và rủi ro còn lại.
- Đã sửa 19 chỗ lệch với bản gốc (X-01 đến X-19). Lớp của địch nay bốc độc lập nên có thể trùng, thay cho cách chia đều mô tả ở phần trên.
- Bot cướp cờ đi theo `AI.as`. Ô hành động của bot trên 13 map xuất lại đúng bề rộng (`tools/resvg_exports/export_map_actions.py`).
- `sfh_tools matches` và `sfh_tools replay` chạy trận toàn bot theo seed; app có `--match-seed`.

Giới hạn: trên map `street`, bot không lên được từ tầng dưới nên `ctf` luôn 0–0. Dữ liệu gốc cho kết quả này, nhưng chưa rõ Flash có như vậy không.

## Tự chuyển sang nhiệm vụ mới — 2026-12-22

Thắng nhiệm vụ mới nhất thì nhiệm vụ vừa mở được chọn (`PostGame.as:345-360`); mở lại game cũng chọn nhiệm vụ mới nhất (`SD.as:355`). Trước đây bản Rust giữ nhiệm vụ cũ, nên sau nhiệm vụ 1 trang Deploy chỉ có một ô và không có nút START. Nếu người chơi tự chọn lại nhiệm vụ 1 trước khi thắng nhiệm vụ 2 thì START vẫn ẩn, đúng như `Menu.as:1639`.

## Hiệu ứng khi bắn và vệt trên tóc — 2026-12-23

- Sửa 20 nhóm lệch hiệu ứng bắn so với ActionScript; bảng, số đo và giới hạn nằm trong `VFX_REPORT.md`. Vài mục đổi cả gameplay: đạn bay sát nòng trúng hai lần, Burst Module và Auto Trigger, tầm bắn cắt theo bội số 10 px.
- Ảnh nhân vật và súng được vẽ bằng `sfh_tools rasterize --seamless` nên không còn đường hở giữa hai mảng màu (vệt vàng trên tóc).

Giới hạn: kỳ vọng tính lại từ ActionScript, chưa so với Flash chạy thật.
