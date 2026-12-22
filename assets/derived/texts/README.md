# Converted asset layout

Category names follow SFH3_datas. The source export stays unchanged.

fonts: fonts; sounds: audio; shapes: generated SVG; images: static art;
sprites: timeline frames, actor parts and atlases; frames: screen plates;
scripts: runtime JSON catalogs and conversion metadata; symbolClass: path index.
morphshapes and movies have no separate converted payloads yet.

Use symbolClass/asset-layout.json to look up former flat names.
Regenerate with python tools/prepare_assets.py. Validate with
python tools/asset_layout.py --check. Details: docs/11-asset-layout.md.
