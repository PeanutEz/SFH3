# Báo cáo kiểm tra luật, bot và thuật toán

Ngày: 2026-12-22. Nhánh `feature/phase-3-p0`. Luật và mã luật nằm trong [RULES.md](RULES.md).

**Đọc trước:** chuẩn đối chiếu là mã ActionScript gốc. Chưa có bản Flash chạy được để so. "Đúng" nghĩa là khớp mã gốc và có test hoặc số liệu, không phải "giống hệt Flash".

## Tóm tắt

- Đã sửa 19 chỗ lệch với bản gốc (X-01 đến X-19).
- 12.740 trận bot đấu bot: 12.522 trận xong, 218 trận hết giờ (đều là `ctf`), 0 hòa, 0 trận rơi vào trạng thái sai.
- Bot cấp cao thắng bot cấp thấp rõ rệt.
- Trên map `street`, bot không ghi được điểm `ctf`. Giữ như dữ liệu gốc theo quyết định ngày 2026-12-22.

## Lệnh

Mở PowerShell ở thư mục gốc của repo. Chạy dòng đầu một lần cho mỗi cửa sổ.

```powershell
. ./tools/enter-msvc.ps1
```

Toàn bộ test:

```powershell
cargo test --workspace --locked
```

Mô phỏng 12.740 trận, khoảng 2 phút với 6 luồng:

```powershell
cargo run --release --locked -p sfh_tools -- matches assets --games 12740 --seed 100000 --threads 6
```

Phát lại một trận theo seed:

```powershell
cargo run --release --locked -p sfh_tools -- replay assets --map gorge --mode ctf --seed 100350
```

Tùy chọn của `matches`: `--mode`, `--map`, `--size`, `--levels A,B` (hai bên đổi phe sau mỗi trận), `--ticks` (giới hạn, mặc định 30.000), `--report FILE`. Trận chưa xong được in kèm tham số để chép sang `replay`. `replay` chạy trận hai lần và báo lỗi nếu kết quả khác nhau. Trận có đổi phe thì thêm `--swap` và cùng `--levels`.

Để chơi với seed cố định trong app: `--match-seed N`. Seed của app và của `replay` không cho cùng một trận, vì app có người chơi và đội hình riêng.

## Luật, test, kết quả

Test lõi nằm trong `crates/sfh_core/src`, test của app trong `crates/sfh_app/src`.

| Luật | Test | Kết quả |
|---|---|---|
| T-01 Tạm dừng | `escape_opens_pause_…` kiểm tra mở và đóng; chưa có test riêng cho việc trận đứng yên | Chưa kiểm chứng đủ |
| T-02, T-03 Thứ tự trong tick | `a_capture_counts_before_a_projectile_of_the_same_tick` | Đúng (đã sửa X-13) |
| T-04 Tia trúng ngay | `the_first_unit_wins_a_mutual_ray_duel` | Đúng |
| T-05 Lính chết, đóng băng | `frozen_units_cannot_take_pickups_flags_or_points`, `dead_units_cannot_collect_pickups_…` | Đúng (đã sửa X-01) |
| T-06 Đếm ngược | `countdown_uses_actual_player_aim_and_does_not_fire` | Đúng |
| M-01, M-02 Cách tính điểm | `only_kill_modes_score_kills_suicides_and_betrayals` | Đúng |
| M-03 Thắng cá nhân | `ffa_treats_every_other_unit_as_enemy_and_selects_individual_winner` | Đúng |
| M-04, M-05 Hai phe cùng đạt, kết quả cố định | `a_tie_at_the_limit_goes_to_team_one_and_the_result_is_final`, `end_timeline_continues_combat_…` | Đúng |
| M-06 Không giới hạn giờ | `a_normal_match_has_no_time_limit` | Đúng |
| M-07 Đa mạng | Không có: bản gốc đếm nhưng không dùng giá trị này ở đâu | Không áp dụng |
| M-07, M-08 Điểm streak | `streak_charge_uses_source_perks_…`, `streak_charge_earned_while_dead_survives_the_respawn` | Đúng (đã sửa X-03) |
| C-01 đến C-03 Cướp cờ | `capture_the_flag_scores_only_…`, `a_capture_counts_while_the_own_flag_is_away`, `flag_carrier_death_returns_flag_…` | Đúng |
| C-04, J-01 Bốc thăm đầu trận | `flag_sides_and_the_first_juggernaut_are_drawn_evenly` (6.000 và 3.000 lần) | Đúng |
| P-01, P-02 Chiếm điểm | `capture_speed_grows_with_the_number_of_units`, `domination_uses_ordered_source_capture_…` | Đúng |
| J-02 Jug | `juggernaut_takes_less_damage_and_grows`, `a_dead_unit_that_becomes_the_juggernaut_is_not_healed` | Đúng (đã sửa X-04, X-18) |
| J-03 Jug tự sát | `a_juggernaut_suicide_passes_the_role_to_a_ready_unit` | Đúng, trừ E-03: bản gốc treo, port bỏ qua |
| G-01, G-02 Gun Game | `source_gun_game_tables_…`, `team_gun_game_updates_all_teammates_…`, `gun_game_weapons_roll_upgrades` | Đúng (đã sửa X-08) |
| R-01 Giờ hồi sinh | `respawn_happens_on_tick_151`, `spawn_perks_change_the_respawn_time` | Đúng (đã sửa X-05) |
| R-02 Chỗ hồi sinh | `ctf_respawns_are_uniform_over_the_team_nodes` | Đúng (đã sửa X-02) |
| R-03, R-04 Bảo vệ và làm mới | `armor_absorbs_then_health_and_spawn_protection_…`, `captain_initializes_and_respawns_at_full_…` | Đúng |
| R-05 Perk `love` | `aura_and_love_work_in_one_man_army` | Đúng, giữ lỗi của bản gốc |
| K-01, K-02 Vật phẩm | `pickup_sizes_and_perks_change_what_a_unit_gets`, `source_pickups_heal_repair_…` | Đúng |
| D-01 Miễn sát thương | `spawn_protected_enemies_intercept_rays_without_damage_or_status` | Đúng |
| D-02 Tránh đòn 5% và 7% | `luck_and_dodge_avoid_five_and_seven_percent` (20.000 lần mỗi perk) | Đúng |
| D-03 Cấp 0 | `source_level_zero_extrapolates_and_halves_outgoing_damage` | Đúng |
| D-04 đến D-08 Ai bắn ai | `damage_factors_depend_on_shooter_and_victim`, `campaign_one_man_army_uses_the_team_one_damage_rule` | Đúng (đã sửa X-06) |
| D-09 Bắn đầu, bạo kích | `headshot_uses_source_multiplier_…`, `head_perks_apply_to_no_head_weapons_…` | Đúng (đã sửa X-11) |
| D-10 Nổ lan | `splash_rays_damage_nearby_units_…` | Đúng |
| D-11 Giáp, `adren` | `source_adrenaline_requires_healthy_start_…` | Đúng |
| D-12, D-13 Cháy, độc, lạnh, điện | `elemental_damage_ticks_and_proof_expiry_…`, `source_freeze_expiry_clears_ice_…` | Đúng |
| D-14 Hồi máu | `health_returns_after_90_ticks_by_one_percent_every_nine` | Đúng |
| S-01, S-02 Cấp của địch | `source_level_jitter_then_raises_…`, `daily_and_custom_use_distinct_source_class_pools_and_level_rules` | Đúng |
| S-03 Lớp của địch | `generated_enemy_classes_are_independent_uniform_draws` | Đúng (đã sửa X-07) |
| S-04 Số địch tối đa | `custom_match_overrides_score_enemy_limit_and_ffa_…`, `ffa_source_missions_allow_seven_enemies_…` | Đúng |
| A-01 đến A-04 Chọn mục tiêu | `target_search_repeats_after_thirteen_ticks_…`, `visible_farther_enemy_…`, `tag_extends_detection_…`, `bot_view_range_is_fixed_by_the_starting_weapon`, `no_unit_target_uses_last_visible_enemy_turret_…` | Đúng (đã sửa X-09, X-10) |
| A-05 Tần suất bắn | `bots_fire_at_the_source_rate` (20.000 tick, cấp 1 và 30) | Đúng |
| A-06, A-07 Cận chiến, streak | `family_nine_beam_…_melee_swaps_only_in_range`, `a_bot_uses_a_ready_killstreak` | Đúng |
| A-08 Đi theo waypoint | `navigation_tests.rs` | Đúng (đã sửa X-14, X-19) |
| A-09 Đường cướp cờ | `thirty_percent_of_waypoints_start_a_run_…`, `a_carrier_always_routes_home_…` | Đúng theo mã gốc; `street` xem bên dưới |
| A-10 Dừng trong điểm | `bots_stop_in_points_they_do_not_own` | Đúng |
| L-01 Hơn 2 cấp | Mô phỏng | Đạt |
| L-02 Hơn 10 cấp | Mô phỏng | Đạt khi tính chung và ở `tdm`; riêng `dom` cấp 20 đấu 10 chưa đạt |
| L-03 Cùng cấp | Mô phỏng | Đạt khi tính chung và ở `tdm`; `tgg` lệch 3,3 điểm |

### Tình huống có đáp án đúng cho bot

- Cờ địch không ai giữ: bot phải lấy và mang về (`an_undefended_flag_is_taken_and_brought_home`).
- Địch gần bị tường che, địch xa thấy được: phải chọn địch xa.
- Đang mang cờ: luôn chọn đường về nhà.
- Kẹt 120 tick: phải đổi waypoint.

### Property test (proptest)

| Kiểm tra | Số ca mỗi lần chạy |
|---|---|
| Phím ngẫu nhiên ở cả 7 chế độ: không panic, máu và giáp trong giới hạn, không ra khỏi bản đồ, người giữ cờ còn sống | 64 trận |
| Cùng seed và cùng phím cho cùng trận | 64 |
| Lính chết luôn hồi sinh trong 151 tick | 64 |
| 6 đường ngắn nhất bằng bản vét cạn viết theo `AI.searchNode` | 400 đồ thị |

## Số liệu mô phỏng

Bot 5 đấu 5, hai bên cùng đội hình, mỗi trận một seed. Trong ngoặc là khoảng tin cậy 95% (Wilson).

### Cùng cấp 10, 12.740 trận trên 13 map

| Chế độ | Trận | Xong | Phe 1 thắng | Số tick trung bình |
|---|---|---|---|---|
| `dm` | 1.820 | 1.820 | 49,5% (47,2–51,7) | 1.888 |
| `tdm` | 1.820 | 1.820 | 47,8% (45,5–50,1) | 3.088 |
| `gg` | 1.820 | 1.820 | 49,7% (47,4–52,0) | 4.336 |
| `tgg` | 1.820 | 1.820 | 46,1% (43,8–48,4) | 3.111 |
| `one` | 1.820 | 1.820 | 50,4% (48,1–52,7) | 4.049 |
| `ctf` | 1.820 | 1.602 | 49,0% (46,6–51,4) | 10.741 |
| `dom` | 1.820 | 1.820 | 48,0% (45,7–50,3) | 2.823 |
| Tổng | 12.740 | 12.522 | 48,6% (47,8–49,5) | 4.291 |

Hòa: 0. Trạng thái sai: 0. Ở `dm`, `gg`, `one`, "phe 1" là năm lính có số thứ tự nhỏ hơn.

**Trận chưa xong** (giới hạn 30.000 tick, tức 16,7 phút): `street` 140/140, `factory` 28, `gorge` 27, `frigate` 10, `forest` 8, `canyon` 3, `caves` 2. Nâng giới hạn lên 200.000 tick thì `factory`, `gorge`, `frigate` xong 420/420 trận, nên đó là trận dài chứ không phải kẹt.

**Lợi thế thứ tự:** phe được xử lý sau trong tick có lợi nhẹ. Đo lại 5.460 trận mỗi chế độ với seed khác: `tgg` 46,7% (45,4–48,0), `tdm` 48,4% (47,1–49,8). Khi đảo thứ tự xử lý trong một bản sao, `tgg` thành 53,1% và `tdm` thành 51,2%, nên thứ tự chính là nguyên nhân. Bản gốc cũng xử lý lính lần lượt theo danh sách, nên giữ nguyên.

### Cấp cao đấu cấp thấp, đổi phe sau mỗi trận, 1.820 trận mỗi cặp

| Cặp cấp | Tổng | `tdm` | `dom` (thấp nhất) |
|---|---|---|---|
| 4 đấu 2 | 68,7% (66,5–70,8) | 79,2% (73,9–83,7) | 57,0% (55,3–58,6), 3.640 trận |
| 10 đấu 8 | 79,8% (77,8–81,6) | 94,2% (90,7–96,5) | 67,3% (61,4–72,7) |
| 22 đấu 20 | 65,3% (63,1–67,5) | 78,8% (73,5–83,4) | 56,6% (54,9–58,2), 3.640 trận |
| 12 đấu 2 | 96,5% (95,5–97,3) | 100% (98,5–100) | 84,6% (79,7–88,5) |
| 20 đấu 10 | 94,5% (93,3–95,4) | 100% (98,5–100) | 79,2% (73,9–83,7) |
| 30 đấu 20 | 97,9% (97,2–98,5) | 100% (98,5–100) | 90,0% (85,8–93,1) |

Độ khó FUN, NORMAL, HARD, INSANE chỉ khác nhau ở cấp địch, nên bảng này cũng đo mức khó.

### Tốc độ

Một tick có 33,3 ms. Với một luồng, 910 trận: trung bình 0,011 ms, chậm nhất 4,9 ms. Với 6 luồng, tick chậm nhất đo được lên tới 49 ms do các luồng tranh CPU; app chỉ mô phỏng một trận mỗi lúc.

### Đường đi cướp cờ: cũ và mới

65 trận, cùng seed, cùng dữ liệu bản đồ.

| | Xong | Trung bình mỗi tick | Tick chậm nhất |
|---|---|---|---|
| Bản cũ của port | 33/65 | 0,233 ms | 71 ms |
| Bản mới theo `AI.as` | 58/65 | 0,015 ms | 1,3 ms |

Tổng số trận xong tăng nên đã thay bản cũ, đúng điều kiện ở Q4. Hai map kém đi: `street` từ 1/5 xuống 0/5, `factory` từ 5/5 xuống 4/5.

## Lỗi đã sửa

X-01 đến X-18, trừ X-14, có test fail trước khi sửa. X-14 là viết lại cả phần đường đi nên test được viết cùng bản mới. X-19 sửa ở bộ trích dữ liệu, bằng chứng là kích thước đọc từ SWF. Chi tiết ở RULES.md mục 8.1.

| Mã | Lỗi |
|---|---|
| X-01 | Lính đóng băng vẫn nhặt đồ, cướp cờ, chiếm điểm |
| X-02 | Chỗ hồi sinh `ctf` không đều |
| X-03 | Mất điểm streak kiếm được lúc đang chết |
| X-04 | Jug mất kích thước sau khi hồi sinh |
| X-05 | Hồi sinh sớm một tick |
| X-06 | Hệ số sát thương sai trong One Man Army của campaign |
| X-07 | Lớp của địch bị ép không trùng nhau |
| X-08 | Súng Gun Game không quay nâng cấp |
| X-09, X-10 | Tầm nhìn của bot, và cách ngắm theo xác |
| X-11 | Perk bắn đầu bị bỏ qua với súng `noHead` |
| X-12 | Nhặt cờ làm mất súng streak |
| X-13 | Thứ tự các pha trong tick |
| X-14 | Đường đi của bot là bản tự viết |
| X-15 | `aura`, `love` không chạy trong One Man Army |
| X-16, X-17 | Bộ đếm streak của bot; súng cầm sau khi hết đạn streak |
| X-18 | Xác chết thành Jug bị hồi đầy máu. Mô phỏng phát hiện, gặp ở 47/546 trận |
| X-19 | Ô nhảy và ô cúi của bot rộng gần gấp đôi trên cả 13 map, do bộ trích dữ liệu |

### Test cũ đã đổi

Các test này mô tả hành vi cũ của port, trái với mã gốc:

- `generated_enemy_roles_are_balanced_…` được thay bằng test bốc thăm độc lập (X-07).
- `death_respawns_at_150_ticks_…` đổi sang tick 151 (X-05); `saved_squad_cosmetics_survive_…` đổi phần chuẩn bị tương ứng.
- Bỏ 8 test của cách đi cũ: `ctf_bot_keeps_running_objective_…`, `bot_below_final_objective_…`, `objective_approach_ignores_closer_waypoint_…`, `bot_finishes_local_objective_approach_…`, `final_upward_approach_…`, `native_carrier_route_…`, `carrier_local_ledge_jump_…`, `source_closest_waypoint_prefers_actor_floor_…`. Thay bằng `navigation_tests.rs`.
- Sửa kỳ vọng ở 4 test: `bot_graph_route_and_occluded_line_of_sight_are_used` (còn phần tầm nhìn), `blocked_final_graph_node_…`, `source_waypoint_arrival_…`, `bot_roams_connections_…`.

## Rủi ro còn lại

1. **`street` + `ctf` toàn bot luôn 0–0, giữ như gốc theo quyết định ngày 2026-12-22.** Ô nhảy ở tầng dưới nằm cao hơn chân bot khoảng 0,5–3 px theo dữ liệu gốc, nên bot không lên được tầng trên. Campaign không dùng `street` cho `ctf`, nhưng Custom chọn được. Chưa rõ Flash có như vậy không. Người chơi không bị giới hạn này vì tự bấm nhảy; bot bản cũ, vốn nhảy tự do, từng xong 1/5 trận ở đây.
2. **Chưa so với Flash chạy thật.** Mọi kết luận dựa trên mã và dữ liệu gốc.
3. **`bot_difficulty` không có tác dụng.** Giữ lại theo quyết định ngày 2026-12-22.
4. **`dom` ít phụ thuộc cấp** hơn các chế độ khác; `tgg` có lợi thế thứ tự khoảng 3 điểm. Cả hai theo cách bản gốc hoạt động, chưa chỉnh cân bằng.
5. **19 module test Python không chạy** trên máy này vì thiếu thư viện Cairo. Không liên quan đến thay đổi lần này.
6. **`asset-cache.json` chưa cập nhật** mã băm của các manifest vừa xuất lại; lệnh cập nhật cũng cần Cairo.

## Lần chạy cuối

- `cargo fmt --check` và `cargo clippy -D warnings`: sạch.
- Test: 191 lõi, 281 app, 2 công cụ, đều đạt.
- App bản release chạy thật ba trận bằng hồ sơ thử: `caves`/`ctf`, `street`/`tdm`, `factory`/`one`. Cả ba chạy đủ 900 khung hình, không có lỗi trong log.
