# Store screenshots and preview video, made by playing

`store_capture` (MCP) or `forja capture` (CLI) plays the game with the bot plan of `store/capture.json` on each device
size and language, on the Mac renderer (no phone, no simulator), and saves the raw game screens:

- `store/captures/apple/<device>/<language>/01.png ...` (up to 10) and `store/captures/google/<device>/<language>/01.png ...` (up to 8);
- `store/captures/google/feature_graphic/<language>.png` (1024 x 500), when `feature_graphic` has a frame;
- `store/preview/apple/<iphone|ipad>/<language>.mp4`, when `preview` is set: 15 to 30 s, 30 fps, H.264 High 4.0,
  ~11 Mbps, AAC 256 kbps stereo (silent track when the game has no sound), at 886 x 1920 (iPhone) or 1200 x 1600 (iPad).

PNG without transparency (both stores refuse alpha). Landscape games (`orientation` in forja.json) get the sizes turned.

Forja draws no frame, caption or art on them: **you make the final store images** from these screens (background,
caption, device art, as you like), at the same size, PNG or JPEG with no alpha, and save them in
`store/screenshots/<apple|google>/<device>/<language|all>/01.png ...`. That folder is what the `store` tool uploads.
To send a raw screen as it is, copy it there. Capturing again only rewrites `store/captures/`, never your images.
Rules for each final image (game in use, captions that describe, no price or call to action, no other game or brand,
project art only): `docs/STORE_RULES.md` §2, "Raw prints and the final store images".

## Steps
1. Make the bot play the best moments: `run` with `bot` (and `shots` for camera cuts, timeline cameras, slow motion).
   Look at the `run` pictures and pick frames that show the real game, with UI, in the first three.
2. Write `store/capture.json` (or pass `capture` to the tool):
   ```json
   {"plan": {"scene": "main", "frames": 900, "bot": "fn on_update(dt) { bot_axis(\"move\", 1.0, 0.0); }"},
    "shots": [{"frame": 120}, {"frame": 400}, {"frame": 700}],
    "feature_graphic": 400,
    "preview": {"from": 60, "seconds": 20}}
   ```
   Without `devices`, the required ones are made.
3. Call `store_capture`; check the pictures it returns. Re-run one device or language with `devices`/`languages`.
4. Make the final images in `store/screenshots/` (captions in each listing language, no call-to-action text for
   Google Play: describe, do not say "download now").

## Devices (official docs, checked 18/12/2026; set of docs/STORE_RULES.md §2)
Default set: `phone`, `iphone_6_3`, `iphone_6_9` and, with `"ipad": true` (the game runs on iPad), `ipad_13`.
- Apple (1 to 10 per device size): `iphone_6_3` 1206 x 2622 (required), `iphone_6_9` 1320 x 2868, `iphone_6_5`
  1284 x 2778, `ipad_13` 2064 x 2752 (required when the game runs on iPad). Smaller sizes are scaled by App Store Connect.
- Google Play (2 to 8 per device type; games: at least 3, all 9:16 or all 16:9, minimum 1080 px, to show in
  recommendations; no call-to-action text): `phone` 1080 x 1920; `tablet_7` 1440 x 2560 and `tablet_10` 2160 x 3840 on request.
- `feature_graphic` (1024 x 500) is optional: the listing usually uses a project image made for it.
- The Google Play preview video is a YouTube link: upload the `.mp4` there (that step is the user's).
- Languages: store codes (`pt-BR`, `en-US`); the game plays in `languages/pt-BR.json` or `languages/pt.json`.
  `"all"` makes one set for every language without its own folder.
