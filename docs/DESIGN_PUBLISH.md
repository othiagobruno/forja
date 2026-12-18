# Publish screen design (S6)

18/12/2026. Design owner: Yasmin. Code: Fernanda, **after** Caio's `store` API (S5) exists and after U1 to U4.
Plan: [ROADMAP.md](ROADMAP.md), "Store publishing". Theme: [EDITOR_THEME.md](EDITOR_THEME.md) and
[DESIGN_SYSTEM.md](DESIGN_SYSTEM.md); token names as in `ds/tokens.rs`. Accent **blue** (`ACCENT` #2F6FEB), warnings
orange-yellow (`WARNING` #E5A84B). Final PT/EN texts: Lara. The key table (§10) is a proposal: whoever builds the
screen adds the keys to `TEXTS.md` and `TEXTS_EN.md` in the same commit.

Who feeds the screen:

| Part | Data from | Owner |
|---|---|---|
| Connection and store status | `store status` (read-only call) | Mateus (S1 to S3), Caio (S5) |
| Texts, screenshots, forms on disk | `store/` folder | Caio (S5) |
| Problems before sending | `store validate` (offline) | Caio, limits by Lara (S7) |
| Difference project vs store | `store plan` (read-only call) | Caio |
| Sending | `store push` (only after the confirmation in §7) | Caio, Mateus |
| Screenshots and video by playing | `forja run` with a bot plan | Renan (S4) |

---

## 0. Rules (they do not change)

1. **No credential ever appears.** No key, password, key file path, key id, issuer id or token on screen, in the
   Console, in a tooltip, in a log line or in a photo. The screen only says *connected / not connected* and the app
   it found. Fields where the person types a secret are write-only: after saving they show "Saved in the Keychain"
   and a "Replace…" button, never the value. This includes the reviewer demo account password (§6.2).
2. **Nothing reaches a store without the confirmation in §7**, every time. Editing texts, adding screenshots,
   choosing a track or a rollout percent only changes files in `store/`; they become store actions only inside a
   confirmed send. There is no "send this field now" button anywhere.
3. **Read-only calls are free to run** (status, plan), but only when the person opens the screen or asks. No polling.
4. **The test server is obvious.** When the backend is Caio's local fake server, the header shows the chip
   "Test server" (`Tone::Info`, `FLASK`) and the send button says "Send to test server". Photos and Thaís's tests
   always run like this.
5. **LIGHTWEIGHT** ([LIGHTWEIGHT.md](LIGHTWEIGHT.md)): a closed tab costs zero; an open tab redraws only on input,
   file change or an event from a running call. The only animation is the spinner of a call that is running.
6. **Generic.** Examples use "My Game" and `com.example.mygame`. No game names in texts, icons or photos.

---

## 1. Where it lives and how to open it

Publishing does not need the Scene in view, and the screen needs width (texts, screenshot strips). So, unlike the
Unity parity tools, **Publish is a center tab**, next to Scene, Game and code files:

- Icon `STOREFRONT`, name "Publish", close button ×. **One** Publish tab per project.
- Opens from: the toolbar menu `barra.gerar_app` ▾ → new last item after a separator, "Publish to the stores…";
  the palette (⌘K) "Publish"; the Build tab after a store build ends ("Publish…" link next to `build.abrir_pasta`).
- While a send runs and the tab is closed or hidden, the status bar shows the same item style as a build:
  `CLOUD_ARROW_UP` + "Sending to the stores · 2 of 5" + thin progress bar; click opens the tab.

```
┌──────────────────────────────────────────────────────────────────────────────────────────────┐
│ Scene │ Game │ player.rhai │ ⌂ Publish ×                                                     │
├──────────────────────────────────────────────────────────────────────────────────────────────┤
│ ⌂ Publish   My Game  1.2.0 (14)               [Test server]  ↻ Check stores · 3 min ago      │
│                                                                       [ ➤ Review and send… ] │
├─────────────────────┬────────────────────────────────────────────────────────────────────────┤
│ OVERVIEW            │                                                                        │
│  ▣ Overview         │                  page (scrolls)                                        │
│ STORE PAGE          │                                                                        │
│  Aa Texts        ●2 │                                                                        │
│  ▢ Screenshots   ●1 │                                                                        │
│  ☰ Forms         ●  │                                                                        │
│ RELEASE             │                                                                        │
│  ⚑ Version & track  │                                                                        │
│  ± Changes        7 │                                                                        │
│ HISTORY             │                                                                        │
│  ◷ Last sends       │                                                                        │
└─────────────────────┴────────────────────────────────────────────────────────────────────────┘
```

### 1.1 Header (`size::TOOLBAR` 44, `BG_PANEL`, border-bottom 1 `BORDER_SUBTLE`)
- Left: `STOREFRONT` 18 `ICON` + "Publish" 15 semibold `TEXT_PRIMARY`; app name 13 `TEXT_SECONDARY`; version chip
  mono 11 "1.2.0 (14)" (`Tone::Neutral`) from `forja.json`. Click on the chip opens Project settings on the version
  page.
- Right: "Test server" chip when fake (rule 4); ghost button `ARROWS_CLOCKWISE` "Check stores" + muted 11
  "Checked 3 min ago" (or spinner + "Checking…" while it runs); primary button `PAPER_PLANE_TILT`
  **"Review and send…"** (§7).
- When the primary button cannot work, it is disabled **and** a muted line on its left says why, in words, with a
  link: "Connect a store first" → Overview; "Fix 2 problems first" → first page with a problem; "Nothing to send".
  Never only a tooltip.

### 1.2 Navigation (200 wide, `BG_SIDEBAR`, border-right 1 `BORDER_SUBTLE`)
Same pattern and code as the Project settings dialog (`nav_item` + `mark`, group titles in `section`): selected
item `BG_ACTIVE` + 2 px `ACCENT` bar on the left. Marks on the right: `DANGER` dot with count = problems that block
a send; `WARNING` dot = warnings only; "Changes" shows the plan count as a neutral `badge`. Keyboard: ↑ ↓ move,
Enter opens. The page remembers its scroll per item while the tab is open.

---

## 2. Overview

Two store cards side by side (each `ds::card`, min 320, they stack below 720 of page width), then the
"Ready to send?" checklist, then the last send.

```
┌ ▶ Google Play ───────────────────── ⋯ ┐  ┌  App Store ──────────────────────── ⋯ ┐
│ ● Connected · com.example.mygame       │  │ ○ Not connected                       │
│                                        │  │                                       │
│ Live       1.1.0 (12) · Production     │  │ Forja needs an App Store Connect key  │
│ Rollout    ████████░░░░  20%            │  │ to read and send for this app.        │
│ Testing    1.2.0 (13) · Internal       │  │                                       │
│ In review  —                           │  │ [ Connect… ]                          │
└────────────────────────────────────────┘  └───────────────────────────────────────┘

READY TO SEND?
 ✓ Texts                 3 languages, nothing missing
 ✕ Screenshots           iPad 13": 2 have the wrong size              Fix →
 ! Forms                 Data safety changed since the last send       Review →
 ✓ Version               1.2.0 (14) is new in both stores
 ✕ App Store             Not connected                                 Connect →

LAST SEND   17/12 15:40 · Google Play · 6 changes · ✓ Sent by you            See all →
```

### 2.1 Store card states
Card title: store logo (`GOOGLE_PLAY_LOGO` / `APP_STORE_LOGO`) 16 `ICON` + store name 13 semibold. Menu `DOTS_THREE`:
"Open in the store site" (`ARROW_SQUARE_OUT`, opens Play Console / App Store Connect in the browser),
"Disconnect…" (confirmation, removes the key from the Keychain).

| State | Look | Action |
|---|---|---|
| Not connected | `status_dot` neutral ring + "Not connected"; one sentence on what is needed | primary "Connect…" (§2.2) |
| Checking | spinner 12 + "Checking…" (animates only while the call runs) | none |
| Connected, app not found | `WARNING` dot + "The app com.example.mygame does not exist in Google Play yet." + "Only you can create it, on the store site. Then check again." | "Open Play Console" (`ARROW_SQUARE_OUT`), "Check again" |
| Connected, app found | `SUCCESS` dot + "Connected" + package id mono 11; rows: Live, Rollout (Play), Testing, In review | — |
| Rejected in review | row "In review" becomes `DANGER` "Rejected" + "See why on the store site" | link |
| Key refused | `DANGER` dot + "Google refused the saved key. It may have been removed. Connect again." | "Connect again…" |
| No internet | muted line "No internet. Showing what Forja saw at 14:02." Last data stays, at 100% opacity, with that note | "Check again" |

Rows are label 12 `TEXT_MUTED` (fixed 88 wide) + value 12 `TEXT_PRIMARY`. Rollout uses `thin_bar` (the Build tab
one, 120 wide, `ACCENT`) + percent mono. Empty value: "—" `TEXT_DISABLED`. Versions are always "1.2.0 (14)".

### 2.2 Connect dialog (`ds::dialog`, width 520, glyph `PLUGS_CONNECTED`)
Steps numbered 1 to 3 in plain words (text by Mateus and Lara: where to create the key on the store site), a link
"Open the store site" and:
- Google Play: "Choose the key file…" (file picker, `.json`).
- App Store: "Choose the key file…" (`.p8`) + two write-only fields "Key ID" and "Issuer ID" (masked while typing
  is not needed, but they are cleared from memory and never shown again after saving).

After the choice, Forja saves the key in the Keychain and makes one read-only call. The dialog shows a spinner
line "Checking the key with Google…", then either `SUCCESS` "Connected. Forja saved the key in the Mac Keychain.
You can delete the downloaded file." or `DANGER` with what happened and how to fix it ("Google says this key has no
access to the app. In Play Console, give the key's account access to My Game."). The file path is never shown,
not even as the picked name.

### 2.3 Checklist ("Ready to send?")
One row per area, 28 tall: icon 14 (`CHECK_CIRCLE` `SUCCESS` / `WARNING_CIRCLE` `WARNING` / `X_CIRCLE` `DANGER`),
area name 13 (fixed 140), one-line summary 12 `TEXT_SECONDARY`, link button on the right that opens the page and
selects the first problem. Comes from `store validate` (offline, cheap): runs when the tab opens and 250 ms after a
file in `store/` changes. No network.

---

## 3. Texts

Fields per language. Top of the page (sticky, 40, `BG_PANEL`):

```
 [pt-BR ●] [en-US ✓] [es-ES ●2] [+ Language]                Show fields for: (Both | Google Play | App Store)
```

- **Language tabs:** `ds::tab` small, language code + a mark (✓ complete, `DANGER` count, `WARNING` dot). The
  default language (first in `store/`) has a 6 px `ACCENT_TEXT` dot before the code and the tooltip "Default
  language: used where a translation is missing". "+ Language" opens a list of store languages; the project's
  game languages (`languages/*.json`) come first with the note "Your game has this language".
- **Show fields for:** `Segmented`; hides fields that the chosen store does not use. Default: Both.

Each field:

```
 App name                                     Google Play  App Store        24 / 30
 ┌──────────────────────────────────────────────────────────────────────────────────┐
 │ My Game                                                                          │
 └──────────────────────────────────────────────────────────────────────────────────┘
```

- Label 12 semibold `TEXT_SECONDARY`; after it, small chips with the stores that use the field (`Tone::Neutral`,
  10). Counter mono 11 on the right.
- Counter colors: `TEXT_MUTED`; from 90% of the limit `WARNING`; over the limit `DANGER`, field border `DANGER`
  and an error line under it: "Too long for the App Store: 34 of 30 characters. Cut 4." When the two stores have
  different limits for the same field, the counter shows the **smaller** limit and the tooltip lists both.
- **Limits are never written in the screen code**: they come from `store validate` (table owned by Lara, S7), which
  also says whether the store counts characters or bytes. The numbers in these mockups are examples.
- Multiline fields (Description, What's new): `TextEdit` 8 rows, grows to 16, then scrolls. Keywords: one line,
  comma separated, with a hint "Separate with commas. No spaces needed after them."
- Empty required field in a non-default language: placeholder in `TEXT_DISABLED` shows the default language text,
  and the line "Missing. The store will show the pt-BR text." (`WARNING`). Button "Copy from pt-BR" next to it.
  No automatic translation.
- Links (support, marketing, privacy policy): URL field + "Open" icon button `ARROW_SQUARE_OUT`; invalid URL shows
  the error under it.
- **Saving:** the text goes to its file in `store/` 500 ms after typing stops (like other editor files, ⌘Z works in
  the field). The tab never has an unsaved state, so "what is on disk" is always "what will be compared and sent".

Fields (example list; Lara's S7 table is the source):

| Field | Google Play | App Store |
|---|---|---|
| App name | ✓ | ✓ |
| Subtitle | — | ✓ |
| Short description | ✓ | — |
| Description | ✓ | ✓ |
| Keywords | — | ✓ |
| Promotional text | — | ✓ |
| What's new | ✓ | ✓ |
| Privacy policy link | ✓ | ✓ |
| Support / website link | ✓ | ✓ |

---

## 4. Screenshots

Same language tabs as Texts, plus a switch on the right: "Same screenshots for every language" (when on, the
language tabs hide and one set is used).

```
 GOOGLE PLAY
 ▯ Phone                       1080 × 1920 or larger       3 of 8          [ ◎ Capture by playing… ]
   ┌────┐ ┌────┐ ┌────┐ ┌ ─ ─┐
   │    │ │    │ │ NEW│ │ +  │
   └────┘ └────┘ └────┘ └ ─ ─┘
 ▭ Tablet 10"                  …                            0 of 8   Optional
 ▭ Store graphic               1024 × 500                   ✓

 APP STORE
 ▯ iPhone 6.9"                 1320 × 2868                  4 of 10
 ▭ iPad 13"                    2064 × 2752                  2 of 10  ✕ 2 have the wrong size
 ▶ Preview video               up to 30 s                   0 of 3   Optional
```

(sizes and counts are examples: they come from `store validate`.)

- **Row header** (28): device icon (`DEVICE_MOBILE` / `DEVICE_TABLET` / `IMAGE_SQUARE` / `FILM_STRIP`), name 13,
  required size mono 11 `TEXT_MUTED`, count "3 of 8" (`DANGER` when below the minimum, with "Needs at least 2"),
  "Optional" chip when the row is optional.
- **Strip:** thumbnails 120 tall, width by the image's own aspect, radius `sm` 6, border 1 `BORDER_DEFAULT`, gap 8,
  horizontal scroll. Order = store order: drag to reorder (drop line 2 px `ACCENT`). Hover: border
  `BORDER_STRONG` + × button (`icon_button`, top-right) "Remove from the store page" (only removes from `store/`;
  it is a plan change like any other). Double-click opens the image in the Image tab.
- **Wrong size:** thumbnail border `DANGER` + `WARNING_CIRCLE` 14 on the corner; tooltip and row line: "1170 × 2532.
  The iPad 13" slot needs 2064 × 2752." No automatic resizing in v1.
- **New since the last send:** chip "New" (`Tone::Accent`) on the thumbnail corner.
- **Add:** dashed tile (`BORDER_STRONG`, `PLUS` 16) = "Add images…" picker; dropping image files from Finder on the
  strip also works (they are copied into `store/`).
- **Capture by playing…** (S4, Renan): dialog (width 480, glyph `CAMERA`) with languages (checkboxes, default all),
  devices (checkboxes, default the rows with missing images), the bot plan (`Select` of the project's plans) and
  "Add a caption frame" switch. "Capture" runs `forja run` in the background: no window opens; progress in the status
  bar ("Capturing screenshots · 6 of 12"); new images arrive with the "New" chip. Cancel in the status bar item.
- **Preview video** (App Store): same strip, thumbnail = first frame with `PLAY` 16 in a dark circle and the length
  "0:24" mono 11; over the limit → `DANGER` like a wrong size. Google Play's promo video is a link field on the
  Texts page.
- **LIGHTWEIGHT:** thumbnails are decoded once to 240 px tall (2× for Retina), cached with the file's change time,
  and only rows on screen load them (same path as `ds::thumbnails`).

---

## 5. Forms (S7, questions by Lara)

The store questionnaires, saved as answers in `store/`:

| Form | Google Play | App Store |
|---|---|---|
| Age rating | ✓ | ✓ |
| Data safety / App privacy | ✓ | ✓ |
| Ads in the app | ✓ | — |
| Target audience | ✓ | — |
| Export compliance (encryption) | — | ✓ |
| Review notes for Apple | — | ✓ |

- One card per form (`ds::card`, 56 header): icon `CLIPBOARD_TEXT`, name, store chips, status on the right:
  "Answered 12/12" (`SUCCESS` dot), "Not answered" (`DANGER`), "Changed since the last send" (`WARNING`).
  Button "Answer…" / "Review…".
- The form opens in a dialog (width 640): one question per block, title 13 semibold, help 12 `TEXT_SECONDARY`,
  answers as radio rows or checkboxes, a "Why the store asks" link. Footer: Cancel / Save.
- **Suggested from the project:** when `forja.json` already tells the answer (ads service on → "Contains ads: Yes";
  analytics on → data collected), the answer comes pre-selected with the chip "From your project"
  (`Tone::Info`) and the reason in the tooltip. The person still saves it; nothing is answered silently.

---

## 6. Version and track

### 6.1 Google Play
- **Build to send:** row with `PACKAGE` + "1.2.0 (14) · AAB · built today 10:42 · 48.2 MB" and "Change…" (list of
  store builds found in `build/`). No store build: empty line "No store build of 1.2.0 (14) yet." + button "Build for
  the store" (starts the existing Build tab flow, target `android_release`).
- **Track:** `Segmented` Internal testing | Closed testing | Open testing | Production. Under it, one muted line on
  who gets it ("Only the testers in your internal list.", "Everyone in the countries you chose, after Google's
  review.").
- **Production only, rollout:** "Release to" `Select` 1% 5% 10% 20% 50% 100% (default 10%) + line "You can raise it
  later or stop it. Players who already got it keep this version." When a rollout is already running: "Now at 20%."
  with "Raise to [50% ▾]" and "Stop rollout": both only **add a change to the plan**; they act in the next confirmed
  send.
- **What's new:** status line from the Texts page ("Written in 3 of 3 languages ✓" / "Missing in es-ES" + link).

### 6.2 App Store
- **Build to send:** same as Play, `.ipa`, target `ios_release` (Mateus).
- **Where:** `Segmented` TestFlight only | Submit for App Store review.
- **TestFlight groups:** checkboxes with the group names read from the store (store data, not secrets). No group →
  "No TestFlight group yet. Create one on App Store Connect."
- **After Apple approves:** radio "I release it by hand" (default) / "Release it right away".
- **Reviewer access:** "Does the game need a login?" switch. When on: "Demo user" field and "Demo password" field,
  **write-only** (rule 1): saved in the Keychain, never shown again ("Saved in the Keychain · Replace…").

### 6.3 Build number check
Under each store: "Last build number sent: 13." When the project build number was already used in that store,
`DANGER` line: "Build 14 was already sent to Google Play. Every send needs a new number." + button "Raise to 15"
(changes `forja.json` through Project settings, with Undo toast).

---

## 7. Changes and the send confirmation

### 7.1 Changes page (`store plan`)
Read-only comparison of the project with each store. Runs when the page opens (if the last one is older than
10 min or files changed since) and with "Compare again" (`ARROWS_CLOCKWISE`). Top line: "Compared 2 min ago".

```
 GOOGLE PLAY                                                     ☑ include      6 changes
   ⬆ Build        Upload 1.2.0 (14), 48.2 MB · Internal testing
   ✎ Texts · en-US · Description                                                  Show ▾
        − Collect gems and dodge the obstacles.
        + Collect gems, dodge the obstacles and beat your friends.
   + Screenshots · en-US · Phone        2 added   [thumb][thumb]
   − Screenshots · en-US · Phone        1 removed [thumb]
 APP STORE                                                       ☑ include      3 changes
   ⚑ Review       Submit 1.2.0 (14) for App Store review                        ⚠ public
```

- Grouped by store, then by area (Build, Release, Texts, Screenshots, Forms). Each store group has an
  "include" checkbox: the person can send to one store only. v1 has no per-row choice (keeps the plan whole).
- Row 28: kind icon 14 (`PLUS_CIRCLE` `SUCCESS` added, `PENCIL_SIMPLE` `ACCENT_TEXT` changed, `MINUS_CIRCLE`
  `DANGER` removed, `UPLOAD_SIMPLE` build, `FLAG` release step), place in plain words ("Texts · en-US ·
  Description"), short summary.
- **Text diff** (expanded with "Show"): two lines, "−" before text `TEXT_SECONDARY` with strikethrough on `DANGER` 12%
  (5.95:1), "+" after text `TEXT_PRIMARY` on `SUCCESS` 12% (11.3:1). The +/− signs and the words carry the meaning,
  not the color alone. Long texts: 3 lines, then "Show all".
- **Public steps** (Production rollout, raise rollout, submit for review, release after approval) get the chip
  "public" with `WARNING` + `WARNING` icon: real players or the store's reviewers see them.
- **Empty:** `empty_state` `CHECK_CIRCLE` `SUCCESS` "Nothing to send" / "The stores already match your project."
- **Problems block the plan:** when `validate` has errors, the page shows them on top (same rows as §2.3) and
  the list is muted to 55%: the plan is shown for reading but cannot be sent.

### 7.2 Confirmation (the only way to send)
"Review and send…" (header) **always makes a fresh `plan` first** (spinner in the button, "Comparing…"), then opens
this dialog with exactly that plan. The dialog is the approval for that list, once.

```
┌ ➤ Send to the stores? ────────────────────────────────────────────── × ┐
│ My Game · com.example.mygame                                            │
│                                                                         │
│ GOOGLE PLAY                                                             │
│  ⬆ Upload version 1.2.0 (14) to Internal testing                         │
│     Only your internal testers get it.                                  │
│  ✎ Change texts in 2 languages (5 fields)                                │
│  ▢ Add 2 and remove 1 phone screenshots in en-US                         │
│                                                                         │
│ APP STORE                                                               │
│  ⚑ Submit version 1.2.0 (14) for App Store review            ⚠ public   │
│     Apple's reviewers will see it. You release it by hand after.        │
│                                                                         │
│ ┌ ⚠ This cannot be taken back ───────────────────────────────────────┐ │
│ │ A build number can only be sent once. Players who download a       │ │
│ │ version keep it.                                                   │ │
│ └────────────────────────────────────────────────────────────────────┘ │
│ ☐ I checked the changes. Real people will see the public steps.        │
│ ─────────────────────────────────────────────────────────────────────── │
│ See all changes                          [ Cancel ]  [ Send 9 changes ] │
└─────────────────────────────────────────────────────────────────────────┘
```

- `ds::dialog` width 560, glyph `PAPER_PLANE_TILT`, mood Accent (red is only for deleting). Title "Send to the
  stores?" (one store: "Send to Google Play?").
- One line per **action** in plain words, grouped by store, with the consequence under it (12 `TEXT_SECONDARY`).
  The list says what happens in the store, not file names. At most 12 lines; more → "and 7 more" + "See all
  changes" (opens the Changes page, keeps the dialog's plan).
- **"This cannot be taken back" box** (`WARNING` 8% fill, 1 px `WARNING` 40% border, radius 8): appears when the plan
  has a build upload or a public step; it lists only the facts that apply to this plan.
- **Checkbox** "I checked the changes. Real people will see the public steps." only when there is a public step; the
  send button stays disabled until it is ticked. Test tracks only: no checkbox.
- **Send button** says the count and the target: "Send 9 changes"; test server: "Send to test server".
- **Against accidents:** initial keyboard focus on Cancel; **Enter does not send**; Esc and × cancel; the send
  button ignores clicks for the first 600 ms after the dialog opens (one `request_repaint_after`, no animation).
- **Files changed while the dialog is open** (a text saved, a screenshot added, the build number changed): the list
  dims, a `WARNING` line says "Your files changed after this comparison. Compare again to send." with the button
  "Compare again", and Send is disabled. The dialog never sends something different from what it shows.

### 7.3 Sending and the result
After "Send", the same dialog becomes the progress list (no new window):

- Each action row gets a state icon on the left: waiting `CIRCLE` `TEXT_DISABLED`, running spinner (the only
  animation), done `CHECK_CIRCLE` `SUCCESS`, failed `X_CIRCLE` `DANGER`. The build upload row has `thin_bar` + "21 of
  48 MB".
- Footer: "Stop after this step" (ghost) while it runs; the dialog can be closed and the send keeps going (status
  bar item, §1).
- **End:** title changes to "Sent" (`SUCCESS`), "Sent 4 of 5" (`WARNING`) or "Nothing was sent" (`DANGER`). Each
  failed row says what happened and how to fix it ("Apple refused the iPad screenshots: 2064 × 2752 is needed.").
  When some actions ran and one failed, one line explains it: "The other changes were sent. Nothing else changed in
  the store."
- Buttons at the end: "Close" and, when something failed, "Send the failed ones again…", which opens a **new**
  confirmation (§7.2) with only those actions.
- After closing, the tab runs `store status` once and the Overview cards update.

### 7.4 When the AI asks to send (MCP `store push`)
The MCP never sends on its own (ROADMAP safety rules). When the editor is open and the AI asks for a push:

- Nothing pops up over the person's work. The status bar shows an item in the `AI` color: `ROBOT` + "The AI wants
  to send 9 changes to the stores · Review"; the Publish nav "Changes" gets an `AI` dot.
- "Review" opens the **same** dialog (§7.2) with the chip "Asked by the AI" (`Tone::Ai`) under the title and the AI's
  one-line reason, if it sent one. Same checkbox, same rules. "Cancel" here is labelled "Don't send" and the AI
  gets "the user said no".
- History marks who started each send ("You" / "AI").
- Protocol (what the MCP returns while it waits, timeout) is Caio's call; the screen only needs a pending request
  with its plan and reason.

---

## 8. Last sends

Rows (32) newest first: date and time, store logo, summary ("6 changes · Internal testing"), result icon and word,
who ("You" / `ROBOT` "AI"). Click expands the action list as it was sent, with each result. Source: the send
history Caio keeps (suggestion: `store/history.jsonl`). No secrets in it, by rule 1. Empty: `empty_state`
`CLOCK_COUNTER_CLOCKWISE` "No sends yet".

---

## 9. States, keyboard and access

- Every piece has normal, hover, focus, disabled and error states, and a window-free photo (`FORJA_FOTOS`).
- Status is never color only: every dot or tint comes with an icon and a word.
- Contrast (WCAG, on `BG_PANEL` #1A1B1F): `WARNING` 8.2, `DANGER` 5.2, `SUCCESS` 6.9, `AI` 6.3, `INFO` 8.0,
  `TEXT_MUTED` 4.7; diff rows above.
- Tab order: header → navigation → page; in the dialog: Cancel first, then the checkbox, then Send.
- Shortcuts in the tab: ⌘1 to ⌘6 jump to the nav items; ⌘R "Check stores". No shortcut sends.

---

## 10. New texts (proposal for Lara)

Key prefix `publicar.*`. Store and field names follow Lara's S7 table when it lands.

| Key | PT | EN |
|---|---|---|
| `barra.gerar_app.publicar` | Publicar nas lojas… | Publish to the stores… |
| `publicar.titulo` | Publicar | Publish |
| `publicar.servidor_teste` | Servidor de teste | Test server |
| `publicar.conferir` | Conferir lojas | Check stores |
| `publicar.conferido_ha` | Conferido há {tempo} | Checked {tempo} ago |
| `publicar.revisar_enviar` | Revisar e enviar… | Review and send… |
| `publicar.motivo.conectar` | Conecte uma loja primeiro | Connect a store first |
| `publicar.motivo.problemas` | Corrija {n} problemas primeiro | Fix {n} problems first |
| `publicar.motivo.nada` | Nada para enviar | Nothing to send |
| `publicar.nav.visao` | Visão geral | Overview |
| `publicar.nav.textos` | Textos | Texts |
| `publicar.nav.capturas` | Capturas | Screenshots |
| `publicar.nav.formularios` | Formulários | Forms |
| `publicar.nav.versao` | Versão e trilha | Version & track |
| `publicar.nav.mudancas` | Mudanças | Changes |
| `publicar.nav.envios` | Últimos envios | Last sends |
| `publicar.loja.nao_conectada` | Não conectada | Not connected |
| `publicar.loja.conectada` | Conectada | Connected |
| `publicar.loja.conectar` | Conectar… | Connect… |
| `publicar.loja.app_nao_existe` | O app {pacote} ainda não existe na {loja}. | The app {pacote} does not exist in {loja} yet. |
| `publicar.loja.criar_no_site` | Só você pode criá-lo, no site da loja. Depois confira de novo. | Only you can create it, on the store site. Then check again. |
| `publicar.loja.chave_recusada` | A {loja} recusou a chave salva. Ela pode ter sido apagada. Conecte de novo. | {loja} refused the saved key. It may have been removed. Connect again. |
| `publicar.loja.sem_internet` | Sem internet. Mostrando o que o Forja viu às {hora}. | No internet. Showing what Forja saw at {hora}. |
| `publicar.conectar.escolher_chave` | Escolher arquivo da chave… | Choose the key file… |
| `publicar.conectar.ok` | Conectado. O Forja guardou a chave nas Chaves do Mac. Pode apagar o arquivo baixado. | Connected. Forja saved the key in the Mac Keychain. You can delete the downloaded file. |
| `publicar.salvo_chaves` | Guardado nas Chaves do Mac | Saved in the Keychain |
| `publicar.trocar` | Trocar… | Replace… |
| `publicar.pronto.titulo` | Pronto para enviar? | Ready to send? |
| `publicar.campo.longo` | Longo demais para a {loja}: {n} de {max} caracteres. Corte {resto}. | Too long for {loja}: {n} of {max} characters. Cut {resto}. |
| `publicar.campo.falta` | Falta. A loja vai mostrar o texto em {idioma}. | Missing. The store will show the {idioma} text. |
| `publicar.copiar_de` | Copiar de {idioma} | Copy from {idioma} |
| `publicar.mesmas_capturas` | Mesmas capturas em todos os idiomas | Same screenshots for every language |
| `publicar.captura.tamanho_errado` | {atual}. Este espaço precisa de {certo}. | {atual}. This slot needs {certo}. |
| `publicar.captura.jogando` | Capturar jogando… | Capture by playing… |
| `publicar.captura.nova` | Nova | New |
| `publicar.form.do_projeto` | Do seu projeto | From your project |
| `publicar.trilha.producao_alcance` | Liberar para | Release to |
| `publicar.trilha.alcance_dica` | Você pode aumentar depois ou parar. Quem já recebeu fica com esta versão. | You can raise it later or stop it. Players who already got it keep this version. |
| `publicar.build.ja_usado` | O build {n} já foi enviado à {loja}. Cada envio precisa de um número novo. | Build {n} was already sent to {loja}. Every send needs a new number. |
| `publicar.build.subir_para` | Subir para {n} | Raise to {n} |
| `publicar.mudancas.comparado_ha` | Comparado há {tempo} | Compared {tempo} ago |
| `publicar.mudancas.comparar` | Comparar de novo | Compare again |
| `publicar.mudancas.vazio` | As lojas já estão iguais ao seu projeto. | The stores already match your project. |
| `publicar.publico` | público | public |
| `publicar.confirmar.titulo` | Enviar para as lojas? | Send to the stores? |
| `publicar.confirmar.sem_volta` | Isto não tem volta | This cannot be taken back |
| `publicar.confirmar.marcar` | Conferi as mudanças. Pessoas reais vão ver os passos públicos. | I checked the changes. Real people will see the public steps. |
| `publicar.confirmar.enviar` | Enviar {n} mudanças | Send {n} changes |
| `publicar.confirmar.enviar_teste` | Enviar ao servidor de teste | Send to test server |
| `publicar.confirmar.mudou` | Seus arquivos mudaram depois desta comparação. Compare de novo para enviar. | Your files changed after this comparison. Compare again to send. |
| `publicar.enviando` | Enviando para as lojas · {i} de {n} | Sending to the stores · {i} of {n} |
| `publicar.parar_depois` | Parar depois deste passo | Stop after this step |
| `publicar.fim.ok` | Enviado | Sent |
| `publicar.fim.parcial` | Enviadas {i} de {n} | Sent {i} of {n} |
| `publicar.fim.nada` | Nada foi enviado | Nothing was sent |
| `publicar.fim.resto_ok` | As outras mudanças foram enviadas. Nada mais mudou na loja. | The other changes were sent. Nothing else changed in the store. |
| `publicar.reenviar` | Enviar as que falharam de novo… | Send the failed ones again… |
| `publicar.ia.pede` | A IA quer enviar {n} mudanças para as lojas | The AI wants to send {n} changes to the stores |
| `publicar.ia.pedido` | Pedido pela IA | Asked by the AI |
| `publicar.ia.nao_enviar` | Não enviar | Don't send |
| `publicar.envios.vazio` | Nenhum envio ainda | No sends yet |

---

## 11. Open points for the owners

- **Mateus:** the Project settings "Signing" page already shows Apple key fields. If the same App Store Connect key
  signs and publishes, the Publish screen links there instead of a second connect dialog, and that page must also
  follow rule 1 (no key id or issuer id shown after saving).
- **Caio:** names in `store/` (folders per language, screenshot slots, forms, history), the event stream of
  `store push` for §7.3, and the MCP wait for approval in §7.4.
- **Lara:** field list, limits and whether a store counts characters or bytes (S7); form questions; final texts.
- **Renan:** the bot plan list for "Capture by playing" and the progress events.
- **Thaís:** every photo and test against the fake server (rule 4).

## 12. How to check (photos for my review)

- [ ] Overview: both cards in each state of §2.1 (not connected, checking, app not found, connected with rollout,
      rejected, key refused, no internet).
- [ ] Connect dialog: before, checking, success and error. No path, key id or issuer id anywhere.
- [ ] Texts: counter at normal, 90%, over the limit; missing translation with placeholder; "Show fields for" each value.
- [ ] Screenshots: full row, wrong size, below minimum, "New" chip, drag drop line, empty optional row.
- [ ] Forms: card states and one open form with a "From your project" answer.
- [ ] Version & track: no store build, Production with rollout, App Store review with write-only demo password.
- [ ] Changes: text diff, screenshots added and removed, public chip, empty, blocked by problems.
- [ ] Confirmation: test track only (no checkbox), with public step (checkbox off and on), test server label,
      files changed while open, sending, sent, partial, nothing sent.
- [ ] AI request: status bar item and dialog with "Asked by the AI".
- [ ] LIGHTWEIGHT: idle CPU with the tab open and closed, before and after.
