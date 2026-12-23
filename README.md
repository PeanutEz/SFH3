# Strike Force Heroes 3 — Rust

An offline Rust port for Windows that uses the original game data from `SFH3_datas/`: 13 maps, 7 game modes, 60 mission presets, 55 original guns, 8 classes, squads of up to 5 heroes, a shop, an inventory, a workshop, recruiting and saved progress. It includes traits, perks, killstreaks, rarities, upgrades, 32 attachment and armor mods, daily missions and achievements. The [implementation report](docs/07-implementation-status.md) covers the current state of the source and what does not yet match the Flash game.

Most of the linked documents are written in Vietnamese.

## Run the game

Packaged builds go to `artifacts/packages/`: open the newest folder and run `SFH3-Rust.exe`. Keep the `assets` folder next to the executable. The Windows build uses Vulkan by default. If graphics fail to start, `Play-compatible.cmd` tries DX12 and then CPU rendering. Packages made by `package.ps1` also have a launcher for each backend, which logs GPU details to `%TEMP%`. Playing a packaged build needs no Rust, Python, Flash or network connection.

To run from source, install Rust and the Visual Studio C++ Build Tools, then:

```powershell
./run.ps1
```

To regenerate the assets from the source data:

```powershell
./run.ps1 -PrepareAssets
```

The [asset guide](tools/ASSET-CONVERTER.md) lists the dependencies and conversion steps. For packages on all three operating systems, see [25 — Packaging](docs/25-packaging.md). On Windows, `./package.ps1` makes a package; add `-NoBuild` to use the executable you just compiled, or `-Release` for a release build.

The single-file build is `artifacts/packages/SFH3-Portable.exe`. The first time it opens, the launcher unpacks itself into `%LOCALAPPDATA%/SFH3-Rust/packages` and then starts the game. Later runs reuse the unpacked assets. The computer needs 64-bit Windows, a supported graphics backend and about 4 GB of free space on top of the download.

To make the single-file build from a fresh package, run this in the project root:

```powershell
. ./tools/enter-msvc.ps1
rustc --edition 2024 -O -C target-feature=+crt-static tools/portable_launcher.rs -o target/sfh3-portable-launcher.exe
python tools/package_single_exe.py target/sfh3-portable-launcher.exe <package-folder> artifacts/packages/SFH3-Portable.exe --runtime C:/Windows/System32/vcruntime140.dll
```

## Controls

| In a match | Input |
|---|---|
| Move, jump, crouch | A/D or Left/Right; W/Space/Up; S/Down |
| Aim, shoot, reload | Mouse; left mouse button; R |
| Switch primary/secondary | Q, Shift or mouse wheel |
| Use a charged killstreak | E |
| Switch the hero you control | 1–5, or click a squad portrait on the HUD |
| Right mouse button | Reload / Killstreak / Swap Gun, as set in Options |
| Pause, scoreboard, mute | Esc/P; hold Tab; M |
| Change the battle music | [ / ] |
| Back to the menu from pause or results | H |

The menus use the mouse:

- **Missions, Custom, Daily:** choose a match.
- **Heroes:** manage the squad, perks and appearance.
- **Inventory, Store:** buy, equip or sell items.
- **Workshop:** build blueprints and upgrade guns.

Class blueprints and special heroes come from the campaign. Perks unlock at levels 5, 10 and 15. As in the source, a gun upgrade succeeds by chance and can lose stars.

Menu keys: H opens Heroes, I Inventory, S Store, W Workshop and C Custom. Left/Right choose the map or mission, Up/Down choose the mode, and F changes the difficulty. Enter selects, or deploys through the squad confirmation screen.

## Features

**Custom games** let you choose the map, mode, enemy count, score limit, modifiers and one of the source's 6 difficulty levels. Pack Mule keeps spare ammo when reloading, and Wizardry uses no ammo when shooting. Modifiers reduce kill XP and money by the source factors. Tin Man, Wizardry and Fiesta unlock through secret achievements. Sky9 and Tin Man affect ragdolls through the source forces and joints, but the local solver has not been shown to match Box2D. Fiesta keeps its source description and factors, but the export contains no code that gives a random weapon on spawn. The implementation report lists the detailed limits.

**Pause and results** use the original plates. Pause shows the scoreboard and options: click Resume or press Enter to continue, or click Quit or press H for the menu. The results screen shows each hero's level and readiness and the money saved: click Continue or press Enter, Escape or H for the menu. Rewards are saved when the match ends, before you press Continue.

**Presentation** includes body, head, arm and gun rigs that follow the source frames, previews of the equipped gear, the source minimap, an opening tutorial, ambient emitters and camera shake, with switches in Options. Corpses use 14 parts, 13 joints and the PhysActor display lists, and keep the hero's appearance, the gun's force and the source physics boxes. The implementation report covers the remaining limits of the local solver, cutscenes, voice playback, lighting and gore.

**Characters in a match** are assembled from the source parts in `gameplay_actors.json`, using the saved hero's body, head, color, face, skin and hair, including sleeves and hands. Menus keep sprite animation and HUD text between frames, and buttons react to hover and press. Pickups, killstreaks, fire, acid and buffs use source clips. The HUD shows START and a sweeping bar when a match begins. Electric, fire, ice and poison outlines cover the character and gun together, with inner and outer glow. Team buffs use a red, yellow or green inner glow, armor glows white according to how much is left, and overlapping filters are kept. The implementation report describes the differences from Flash filters.

**Your save** is `%LOCALAPPDATA%/SFH3-Rust/profile.json`, with the previous version in `.bak`. It stores each hero's XP, level, readiness, perks, gear and appearance, plus the squad, money, items, shop, blueprints, campaign, daily missions, achievements and options.

- Match receipts prevent a reward from being paid twice. The daily win reward is paid once per day, by the Asia/Saigon date.
- Saves use atomic renames, backup recovery, migration of older versions and an OS lock.
- If another window has updated the same profile, a write based on old data is refused. Reopen the game to load the new progress.
- `--profile PATH` uses a separate save.

## Checks

```powershell
. ./tools/enter-msvc.ps1
cargo test --workspace --locked
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/asset-validation.json
cargo run -p sfh_tools -- audit assets 9000 artifacts/map-mode-audit.json
```

`SFH3_datas/` (the original game) exists only on the development machine and is not in git. Building and running the game does not need it. Without it, the Rust tests skip their comparisons with the original scripts, and the converter, Python tests and rasterizer do not work. The stat tables are in `crates/sfh_app/src/source_tables/`; regenerate them with `python tools/prepare_source_tables.py`.

To simulate bot matches and replay one by its seed (rules in [RULES.md](RULES.md), results in [TEST_REPORT.md](TEST_REPORT.md)):

```powershell
cargo run --release --locked -p sfh_tools -- matches assets --games 1820 --threads 6
cargo run --release --locked -p sfh_tools -- replay assets --map gorge --mode ctf --seed 100350
```

To test the game window with the real assets, take a screenshot and exit:

```powershell
./run.ps1 --smoke-test --map frigate --mode dom --frames 540 --capture artifacts/game.png --profile artifacts/test-profile.json
```

Options: `--map ID`, `--mode ID`, `--score N`, `--seconds N`, `--start` (go straight into a match), `--demo` (a bot controls the player, with no rewards), `--asset-root PATH`, `--frames N`, `--capture PATH`. The tests and screenshots show how this port behaves. They do not prove that it matches the original game at run time.

## Documents

The original specs and roadmap are kept as the design baseline. For the current state, read [07 — Implementation status](docs/07-implementation-status.md).

Design and source:

- [00 — Project spec](docs/00-project-spec.md)
- [01 — Source audit](docs/01-source-audit.md)
- [02 — Gameplay spec](docs/02-gameplay-spec.md)
- [03 — Rust architecture](docs/03-rust-architecture.md)
- [04 — Asset pipeline](docs/04-asset-pipeline.md)
- [05 — Roadmap](docs/05-roadmap.md)
- [06 — Validation and parity](docs/06-validation-and-parity.md)
- [08 — How assets, source code and runtime connect](docs/08-asset-source-mapping.md)
- [09 — Full source scan and remaining gaps](docs/09-source-parity-audit.md)
- [11 — Asset layout based on the original](docs/11-asset-layout.md)
- [ADR 0001 — Runtime and port strategy](docs/adr/0001-runtime-and-port-strategy.md)

Changes checked against the source:

- [10 — Slot machine, squad codes, cinematics and bitmap rendering](docs/10-source-parity-delivery.md) (2026-10-31): a slot machine that saves pending prizes, copy and paste for custom squad codes, the source intro, ending and credits, and a bitmap ColorTransform fix. Full Flash parity is not certified.
- [12 — Bots, bullet paths and ropes](docs/12-bot-projectile-rappel-parity.md): bot targeting and stances, the muzzle and tracer of each gun, and the original rope and arms on spawn, compared with `AI.as`, `Guns.as`, `Bullet*.as` and the `UnitMC` timeline.
- [13 — Hover and combat effects](docs/13-hover-combat-feedback.md): original button states, muzzle flashes, smoke, blood and the impact effects of each gun.
- [14 — HUD and Headshot](docs/14-scoreboard-identity-headshot.md): the Pause and Tab scoreboards, score bar masks, overhead names and levels, and the Headshot text.
- [15 — Heroes, recruiting and fire rate](docs/15-heroes-hire-fire-source-check.md): hire prices, the motion of Heroes and the Hire box, and the sound timing of Elemental guns.
- [16 — Source recheck, UI and the Windows build](docs/16-source-recheck-and-package.md) (2026-11-02): original art for the title, Missions, Custom, Pause, scoreboard and Battle Results, plus fixes to ammo, freezing, effects and inventory limits.
- [17 — Tab, portraits and Heroes](docs/17-tab-portraits-heroes-source.md): removes the old scoreboard drawn over the ScoreBar, keeps the source zoom and head masks, dims overly bright portrait backgrounds, and uses source art and text fields in Heroes.
- [18 — Item management and the status bar](docs/18-commerce-and-readable-footer.md): source shapes, cards and masks in Inventory, Store and Workshop, and sharper DAY/FUNDS text with thousands separators.
- [19 — ItemBox and source menus](docs/19-itembox-and-menu-source-parity.md): gun and perk cards and hover from the source display lists, masks, timelines and typography. This replaces the earlier popup beside the grid.
- [20 — Killstreaks, gun effects and match end](docs/20-match-streak-and-end-source-recheck.md): icons, glow, charge bar, beam and turret effects, and all 151 match-end frames.
- [21 — Recruiting and the ending](docs/21-recruit-buttons-end-and-offline-ui.md): the Dismiss and Back labels, Recruit hidden after the day's hire, saved RNG for recruiting, effects, tracers and ragdolls kept through the match end, and ads and social links removed.
- [22 — Buffs and elemental outlines](docs/22-team-buffs-and-elemental-outlines.md): team buffs and elemental outlines compared with Status, Unit and reference images.
- [23 — Squad HUD colors](docs/23-hud-squad-source-colors.md): removes the added numbers and timers under the squad tiles and fixes how portraits blend with the scene.
- [Shooting effects report](VFX_REPORT.md) (2026-12-23): 20 groups of shooting effects fixed to follow the source, and character art redrawn without seams.

The Options menu has Back and a delete confirmation. A random hero can be hired once per day. After a win, the Victory scoreboard leads to Battle Results and then Missions. Click HEROES to open the roster; more tabs appear after the tutorial.

The source identifies itself as SFH3 v20.8s, with an 800×600 stage and a 30 Hz simulation. The original assets are never changed. Converted files go to `assets/derived/`, grouped like the folders in `SFH3_datas`, and the runtime catalogs are in `assets/derived/scripts/`. See [11 — Asset layout](docs/11-asset-layout.md) for paths and sorting rules.
