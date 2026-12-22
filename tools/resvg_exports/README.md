# resvg UI exports

The bundled cairosvg cannot load `libcairo-2.dll` on this machine, so these
scripts render the extra UI art through `prepare_assets.raster(..., resvg=True)`
(the `sfh_tools rasterize` helper). Build it first: `cargo build -p sfh_tools`.
Run each from the project root: `python tools/resvg_exports/<script>.py .`

| Script | Output (assets/derived/…) |
|---|---|
| export_tips.py + register_tips.py | frames/ui_tips.png and the `tips` screen in ui.json |
| export_bloody.py | images/ui_hud_bloodyscreen_{1,2}.png (Hud.bloodyscreen) |
| export_aimer.py | images/ui_aimer_{line1,circle}.png (Aimer symbol3722) |
| export_medals.py | frames/ui_medals.png without cards, images/ui_medal_card_{1,2}.png, ui_medal_icon_<id>.png |
| export_heroes.py | frames/ui_heroes.png, ui_early_heroes.png without newskill, images/ui_newskill.png |
| export_levelup.py | images/ui_levelup_{1..30}.png (PostGame.levelup symbol2102) |
| export_upgrade.py | images/ui_upgrade_{2..42,44..87}.png (Workshop upgradedisplay symbol2762) |
| export_mission_card.py | images/ui_mission_item_*.png, ui_mission_mode_*.png and their `ui.json` records (box_mission item/mc_mode, symbols 2345/2034) |
| export_armor_perks.py | images/armor_icon_<id>.png and the `armor_icon*` fields in perks.json (perk clip symbol2327 frames `_<sprite>`) |
| export_title.py | frames/ui_title.png without the heroes and images/ui_title_actor_<n>.png hero frame sheets with their `ui.json` records (Logo_Splash symbol232) |
| export_item_backgrounds.py | images/weapon_variants_background_f<frame>.png (ItemBox.bg symbol2189 perk frames 10..19 and armor frame 20) as `type_backgrounds`, plus `content` rects on every background in weapon_variants.json |
| export_hud_start.py | Hud "START" letters and sweep bar (`hud_start_text`, `hud_start_bar`) with frames 69-100 in hud_feedback.json |
| export_pickups.py | pickup glyphs plus NodePickup ground pads `pickup_node_<colour>` and the rim ring `pickup_rim` in pickups.json |
| export_slots.py | slot machine plates, icons, prize plates and `slot_reel_1..17` with the source vertical BlurFilter; rewrites slots.json |
| export_campaign.py | campaign pieces: mission dots without the pulse, `mission_ring_1..52` (symbol 2160) and the `campaign` record in ui.json |
| export_hire_poses.py | `hire` / `hire_akimbo` poses (Menu actor 2090 frames 63-102 / 254-285) in menu_actors.json, no rasterizing |
| export_deploy.py | frames/ui_deploy.png, ui_deploy_picker.png and the early_ variants: hangar bg spot for the picker, CAPTAIN marker left to the runtime |
| export_hover_buttons.py | images/ui_hover_*_{over,down}.png of the buttons whose placement has its own tint (Resume, Quit, Recruit, Dismiss...); images/ui_dismiss_modal.png with a white DISMISS label |
| export_map_decor.py | images/map_decor_*.png and map_decor.json: live Arena children (symbol 3454) of every map, or only `--map ID` |
| export_tutorial.py | frames/ui_menu_tutorial_{1..6}.png without the hand, images/ui_tutorial_hand.png with its slide, images/ui_getitem_spinner.png, and their `ui.json` records |
| export_fire2.py | `fire2` clips for isDual weapons (melee stab, second dual pistol) in weapons.json, their arm atlases, gameplay_actors.json and the Engineer entry of class_weapons.json |
| export_map_actions.py | the `actions` boxes (NodeAiAction, symbol 3020) of the 13 map manifests and their hashes in maps.json, no rasterizing |

Delete any `assets/derived/shapes/ui_*.svg` intermediates the rasterizer leaves.
