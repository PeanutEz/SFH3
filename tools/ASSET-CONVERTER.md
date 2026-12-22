# Original asset converter

Run from the repository root:

```powershell
python -m pip install --target .tools/python -r tools/requirements-assets.txt
cargo build -p sfh_tools
python tools/prepare_assets.py
python -m unittest discover -s tools/tests -v
python tools/validate_assets.py --report artifacts/asset-validation.json
```

Python 3.14 was used. Pillow and CairoSVG are workspace-local dependencies. CairoSVG also needs a discoverable native Cairo library; import/rasterization succeeded on this machine. If another machine lacks Cairo, install it or route SVG rasterization through the included Rust `sfh_tools rasterize input.svg output.png` command; the current Python converter calls CairoSVG directly.

`SFH3_datas` is read-only input. The converter writes only `assets/derived`. Generated files now use the original export folder categories; runtime JSON catalogs are in `assets/derived/scripts`, fonts in `fonts`, audio in `sounds`, and generated vectors in `shapes`. PNG grouping and migration details are documented in [the asset layout guide](../docs/11-asset-layout.md). Paths below written as bare filenames identify the artifact, not its directory. Resolve generated paths in Python through `asset_layout.asset_path(name)` and catalog references through `asset_layout.asset_ref(name)`; do not write new flat `derived/<filename>` paths. It decodes SWF placement state, matrices, names, labels and color transforms, then renders original exported shape geometry for a fixed Engineer skin81/color1/face1/skin1/hair1 loadout. It applies the explicit source setup selections required to remove holder previews and attach the six supported source weapons. It does not interpret arbitrary ActionScript or claim full-game/runtime parity.

`prepare_assets.py` runs the full pipeline. Individual repeatable steps are `prepare_maps.py`, `prepare_missions.py`, `prepare_weapons.py` and `prepare_pickups.py`. Map preparation accepts `--map factory` (repeatable) and `--no-backgrounds` for focused inspection; a complete production regeneration uses no options. `maps.json` preserves all 13 `Stats_Maps.mapOrder` entries and points to the per-map manifests. Each manifest retains dimensions, exact source node coordinates, original RGBA collision, CTF flags, domination points, physics node metadata and background labels. Missing far/sky layers on Furnace/Frigate match source settings. The wall placement is deliberately ignored during collision draw, matching `Arena.Init`'s identity `BitmapData.draw(wallMC)`; the bounding box dimensions are used without subtracting its placement. This matters for Ice Caverns.

Original exported image PNGs are reused only when their dimensions verify their timeline-bound registration (tight or two-pixel padding). Junkyard cannot be verified that way and is rebuilt from original vectors. SVG clipping applies exact SWF depth ranges and ERASE blend13 removes preceding alpha through luminance masks. Other encountered effects are reported per map; Junkyard's blur remains unsupported. Animation scenery uses its first timeline pose. Dynamic source physics props, particles and lighting are recorded/identified but not synthesized into static masks.

`missions.json` contains the 60 original `Stats_Missions.addItem` records (48 ordinary missions and 12 challenges). It applies source map/mode/score/team defaults and retains enemy presets, traits, descriptions and extras; scripted dependencies are tagged per record. Ordinary missions use the source menu's ordinal names. Four unused map presets are recorded separately and are not invented missions. Source reward declarations are retained without pre-rolling random/level-dependent rewards.

`weapons.json` contains original TAC45, P99, Honey Badger, XM8A1, AK12 and FAL OSW art, exact family reload/fire source ranges, separate front/back arm atlases and original shot audio. The correct original gun geometry is embedded in each arm pose. `pickups.json` contains six original BH floating pickup glyphs and source registration; icon lookup strips a node's optional `$` prefix. Their placement is centered at node y-30 with a four-pixel source bob. Ground rings are not included.

`sfh_tools audit assets 9000 artifacts/map-mode-audit.json` runs a deterministic bots-only audit over all 13 maps and seven configured modes; append `ctf` to inspect that mode alone. Reports distinguish objective activity from timeout completion and retain stationary-unit diagnostics. This is integration evidence, not Flash parity. `sfh_tools matches` plays seeded batches of bot matches and `sfh_tools replay` repeats one of them; see `TEST_REPORT.md`.

`factory.json` records world dimensions, source-derived nodes, visual/mask paths and background layers. Sprite PNG registration uses all-timeline SWF bounds and the two-pixel export padding inferred from and checked against the exact supplied PNG dimensions. The collision PNG retains source RGB and alpha in lossless PNG; edge coverage is CairoSVG rasterization and has not been compared to Flash `BitmapData.draw`.

`character.json` describes the body atlas, animated head/shoulder anchors, separate head/front/back arms, primary/secondary arm atlases and source-frame event mapping. All pivots and anchors use original pixel coordinates, Y down. Body textures omit arms/head/holders; the renderer must attach separate parts. Primary gun is already embedded in the front-arm image, so do not draw a second weapon on top. `weapon.png`/`weapon.json` are provided for inspection/fallback rendering.

`conversion-report.json` lists unsupported placement features reached by conversion. A nonempty list means those features need review; the generic renderer does not silently certify them. The Factory visual reuses the original exported PNG so its internal filters are retained in that raster. Backgrounds use the Rust resvg helper to apply full SWF ColorMatrix filters (all20 coefficients, offsets converted to normalized channels, sRGB), nested ColorTransform and cacheAsBitmap metadata. No blur/drop-shadow filter was encountered in the selected Factory backgrounds. Arbitrary other filters, blend modes or clip actions are not emulated. The Factory mask clipping is implemented explicitly from its original wall display list.

Known omissions: full costume/loadout combinations, secondary weapon holstered on the legs, spawn rope and full original UI/HUD/ragdoll runtime. Runtime behavior and every art frame have not been checked against an executable reference game. Generated PNG previews are inspection aids, not ground-truth gameplay fixtures.

## Expanded source catalogs

The full pipeline now additionally runs `prepare_catalog_weapons.py`,
`prepare_characters.py`, `prepare_ui.py`, and `prepare_effects.py`. These replace
the earlier six-gun/Engineer-only scope described above:

- `weapons.json` and `guns.json`: all55 source guns plus Betsy/Shuriken, original
  static gun art, shot audio, independent front/back source family animation
  ranges and clip visibility callbacks. Some launchers carry the gun in the
  **back** arm, so render both arm layers and avoid drawing a second gun.
- `characters.json`: eight original classes with manifests compatible with
  `character.json`, full325-frame body atlases, separate original heads and
  alpha-cropped portraits. First costume frames follow `Stats_Classes`.
- `ui.json`: original800x600 title, menu, HUD, pause and results plates, nested
  source named-instance hit/text metadata, plus class/mode/weapon/streak icons.
  Dynamic text is deliberately blank, source button art and static text remain.
  Menu background/panel settled transforms come from `Menu.as`; source UI
  default ItemBox guns, inactive tooltips and sample hero portraits are hidden.
- `effects.json`: original BH effect timelines with canvas transforms, atlas
  registration and fps; original turret/sentry bases and separate rotating heads.

The UI text renderer uses supplied source TTFs and exported strings; it does not
decode exact per-glyph Flash kerning. Blur/glow/blend parity and arbitrary frame
scripts remain unverified. The fallback weapon catalog uses Engineer costume81;
class_weapons.json provides class sleeves, including Wesley costume83/skin2.
Class body/head textures use their exact source class costumes. `--weapon NAME`
can refresh a single gun without replacing the rest of the weapon catalog.

`class_weapons.json` now supplies all57 source arm timelines for all eight source
class costumes (456 base appearances plus57 Wesley color3 variants); runtime should use this catalog to
avoid Engineer sleeves on other classes. `music.json` holds original menu,
six match tracks and three scripted/silence tracks with perfile SHA256 hashes.
`objectives.json` separates original flag/holdpoint bases, flag textures and
96-frame rims. `map_runtime.json` records exact invisible static Box2D boxes;
the supplied13 maps have no active water or named killbox source placements.
`ragdolls.json` records the14 original PhysActor parts,13 constraints, draw order
and all eight class corpse-part textures. These descriptors do not execute the
Box2D solver. `perks.json` includes all109 original names, descriptions, values,
costs, clashes and original perk icon frames. The source export can be checked
with `python tools/source_integrity.py`, which verifies18595 source files.

`prepare_assets.py` verifies a content-addressed cache of all source files,
converter scripts and generated output hashes before rasterizing. Use `--force`
to regenerate; `--verify-only` runs manifest validation. `--record-cache` stamps
an already generated tree after independent converter updates. The pipeline also
generates alternate class body costumes (`--alternate`), all276 original head
timeline frames in `heads.json`,53 original map emitters in `map_particles.json`,
and source postgame UI. Individualized face/skin/hair combinations and alternate
costume sleeves are not yet represented by the current static texture catalogs.


UI tham chiếu: pipeline còn xuất weapon_variants.json (57×6 rarity, icon/native/holster) và menu_actors.json (Menu2090, 6.144 body records, 412 pose frames). ui.json chứa campaign60nodes/48pathcontrols, custom frame2/custom_code frame3, deploy_picker và item/swatch assets. Native renderer giữ transform/registration nguồn; spline ngoài và Flash filter/blend chưa được chứng nhận tương đương. run.ps1 và package.ps1 yêu cầu hai catalog mới này.

prepare_radar.py xuất radar.json/wall frame50/BH glyph cho13map; prepare_reference_poses.py giữ idle_post unarmed. Fullscreen UI plates có density2/pixel_width/pixel_height riêng, source hitbox800×600. Class-large vector PNG384×384 dùng trong reward/unlock, giữ registrationpadding từng class.

## Cập nhật filter và overlay — 2026-11-02

`source_filters.py` chuyển outer blur/glow/drop-shadow SWF sang filter SVG,
giữ màu/alpha/strength, offset và số pass. `prepare_assets.svg_to_png` tự dùng
resvg khi có Gaussian blur, vì CairoSVG không thực hiện primitive đó. Gaussian
dùng variance của các box pass; inner filter/bevel và pixel kernel Flash còn
chưa tương đương. Các trường hợp chưa hỗ trợ tiếp tục được ghi vào audit.

`prepare_ui.py --overlays-only` có thể tái sinh riêng Pause/PostGame, các row,
Back, Hire và Dismiss nguồn trong catalog đã có, kèm over/down của nút.
Sau khi dùng các converter độc lập, chạy `python tools/prepare_assets.py
--record-cache` để cập nhật index và hash của cây output đã sinh đầy đủ.
Không sửa tay JSON/PNG trong `assets/derived`.

Catalog `map_particles.json` còn giữ `probability_group` theo phạm vi if nguồn.
Hai block if cùng biểu thức không bị gộp thành một gate. Runtime đọc
`source_conditions` để tái đánh giá UT.irand ở điều kiện while mỗi lần lặp.
