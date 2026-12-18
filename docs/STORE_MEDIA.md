# Store screenshots and preview video (S4, Renan)

`store_capture` (MCP) / `forja capture` (CLI) plays the game with the bot plan of `store/capture.json` on each device
size and language, on the Mac renderer (no phone, no simulator), and writes the raw game screens to `store/captures/`
and the App Store preview to `store/preview/`.
Guide: `guide('store_capture')` (crates/forja_cli/src/store_capture.md). Code: `forja_core/src/capture.rs` (data,
device table, checks), `forja_cli/src/capture.rs` (runs, App Store encoding).

## Sizes and rules (official docs, read on 18/12/2026)
The pages have no "last updated" date (only "© 2026"). Re-check them before a release: stores change these tables.

**Apple, screenshots** — App Store Connect Help, "Screenshot specifications",
https://developer.apple.com/help/app-store-connect/reference/screenshot-specifications
- .jpeg, .jpg or .png, no alpha or transparency; 1 to 10 per device size.
- Required: iPhone with Dynamic Island (medium display), and iPad 13-inch if the app runs on iPad; the other sizes
  fall back to these (App Store Connect scales them).
- Used here (portrait; landscape turned): `iphone_6_9` 1320 x 2868 (Dynamic Island, large), `iphone_6_5` 1284 x 2778
  (Face ID, large), `iphone_6_3` 1206 x 2622 (Dynamic Island, medium), `ipad_13` 2064 x 2752.

**Apple, app preview** — App Store Connect Help, "App preview specifications",
https://developer.apple.com/help/app-store-connect/reference/app-preview-specifications
- 15 to 30 s; up to 500 MB; up to 3 per device size and language; poster frame at 5 s by default.
- H.264 (.mov/.m4v/.mp4), progressive, up to High Profile Level 4.0, 10-12 Mbps, up to 30 fps; audio stereo, AAC 256 kbps,
  44.1 or 48 kHz, all tracks on.
- Resolutions: iPhone (Dynamic Island / Face ID) 886 x 1920; iPad 13", 12.9", 11" 1200 x 1600 (landscape turned).
  "Use the accepted resolution, not the device resolution."

**Google Play** — Play Console Help, "Add preview assets to showcase your app",
https://support.google.com/googleplay/android-developer/answer/9866151?hl=en
- Screenshots: JPEG or 24-bit PNG (no alpha), up to 8 per device type, at least 2 to publish; max side 2.3 x min side.
- Phone: each side 320 to 3,840 px, up to 8 MB. Tablets (7" and 10") and Chromebook: each side 1,080 to 7,680 px,
  16:9 or 9:16, at least 4.
- To be eligible for recommendations, games: at least 3 screenshots, all 9:16 (min 1080 x 1920) or all 16:9
  (min 1920 x 1080), showing the real game, no device frame, no call-to-action text.
- Feature graphic: JPEG or 24-bit PNG (no alpha), 1024 x 500. Icon 512 x 512 (not made here).
- Preview video: a YouTube URL (public or unlisted, no ads, embeddable). The upload to YouTube is the user's.
- Used here: `phone` 1080 x 1920, `tablet_7` 1440 x 2560, `tablet_10` 2160 x 3840 (all 9:16), feature graphic 1024 x 500.

Note: the reading of the Apple pages came through a page summary, not word for word; the numbers above are as the
pages state them, and the size table lives in one place (`forja_core::capture::DEVICES`) to fix fast.

## Final store images: made by the user's AI
Forja only takes the prints: the game screen as it is, at the exact size of each store. The image that goes to the
store (background, caption, device art) is made by the AI of whoever makes the game, from those prints, at the same
size, PNG or JPEG with no alpha, in `store/screenshots/<apple|google>/<device>/<language|all>/` (what the `store`
tool uploads). Capturing again only rewrites `store/captures/`, so it never erases those images. The tool result says
so in `next`. Google Play asks for no call-to-action text in screenshots used for recommendations: captions
describe, they do not say "download now". (Decided by the user, 18/12: before this, Forja drew a caption frame with
`ab_glyph`; the frame, the captions and that crate are gone.)

## Cost (LEVE)
Nothing runs in the game or the editor: it is a CLI/MCP step that runs the game once per device and language (one
game at a time, inside `scripts/queue.sh` for the team). The result has `seconds` and `bytes`.

`test_scenes/store_media` (18/12, debug, M5 Max with other builds running), PT-BR + EN-US, 5 shots each:

| What | Time | Disk |
|---|---|---|
| Default set (phone, iPhone 6.3", iPhone 6.9") + 2 feature graphics + 2 previews of 20 s | 87.5 s | 86 MB (previews 52 MB, PNGs 34 MB; Thaís measured it again) |
| Only phone + iPhone preview, EN-US | 26.3 s | 31 MB (preview 27 MB at 11 Mbps) |

Preview check (ffprobe): 886 x 1920, h264 High level 4.0, 30 fps, 20.0 s, 10.9 Mbps; AAC LC stereo 48 kHz. PNGs: exact
sizes, no alpha (`sips -g hasAlpha`). QA run (Thaís, debug, load ~20): 52 s, peak RSS 975 MB, footprint 102 MB
(`docs/BENCH.md`). With the game music on, the preview has sound: -22.1 dB mean, -9.0 dB peak.
