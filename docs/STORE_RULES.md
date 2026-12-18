# Store rules: text limits, images and forms (S7)

Version 1, 2026-12-18. Owner: Lara. Plan and owners: `ROADMAP.md`, "Store publishing" (Rodrigo, 365830e). Every number
below was checked on **2026-12-18** in the official pages listed in each row. Stores change these rules: check again
before each release and update the date here.

Who uses this file:
- `validate` and the `store` MCP tool (Caio, S5): the limits and the warnings of §1 and §2.
- Screenshots and preview video made by playing (Renan, S4): the sizes of §2.
- Publish screen (Fernanda and Yasmin, S6): the forms of §3 and the project files of §4.

Sources (short names used in the tables):
- **P-listing**: https://support.google.com/googleplay/android-developer/answer/9859152
- **P-assets**: https://support.google.com/googleplay/android-developer/answer/9866151
- **P-notes**: https://support.google.com/googleplay/android-developer/answer/9859348
- **P-meta**: https://support.google.com/googleplay/android-developer/answer/9898842 (metadata policy)
- **P-content**: https://support.google.com/googleplay/android-developer/answer/9859455 (App content)
- **P-rating**: https://support.google.com/googleplay/android-developer/answer/9859655 (content rating)
- **P-api**: https://developers.google.com/android-publisher/api-ref/rest/v3 (`edits.listings`, `edits.images`,
  `AppImageType`, `applications.dataSafety`)
- **A-version**: https://developer.apple.com/help/app-store-connect/reference/app-information/platform-version-information
- **A-info**: https://developer.apple.com/help/app-store-connect/reference/app-information/app-information
- **A-shots**: https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications
- **A-preview**: https://developer.apple.com/help/app-store-connect/reference/app-information/app-preview-specifications
- **A-search**: https://developer.apple.com/app-store/search/ and https://developer.apple.com/app-store/product-page/
- **A-guide**: https://developer.apple.com/app-store/review/guidelines/ (2.3.7, 2.3.8; page dated 2026-10-16)
- **A-privacy**: https://developer.apple.com/app-store/app-privacy-details/
- **A-age**: https://developer.apple.com/help/app-store-connect/reference/app-information/age-ratings-values-and-definitions
- **A-export**: https://developer.apple.com/help/app-store-connect/manage-app-information/overview-of-export-compliance
- **A-api**: https://developer.apple.com/documentation/appstoreconnectapi (resources `appInfoLocalizations`,
  `appStoreVersionLocalizations`, `ageRatingDeclarations`, `appEncryptionDeclarations`, `appStoreReviewDetails`,
  `builds`)

## 1. Text limits

| Field | Google Play | App Store | Source |
|---|---|---|---|
| App name | 30 characters (full-width and half-width count the same) | 2 to 30 characters | P-listing, A-info |
| Subtitle | — | 30 characters | A-info |
| Short description | 80 characters | — | P-listing |
| Full description | 4,000 characters | 4,000 characters, plain text | P-listing, A-version |
| Keywords | — | 100, comma-separated with no spaces (see the note) | A-version, A-search |
| Promotional text | — | 170 characters; changes at any time with no new version; does not count for search | A-version, A-search |
| What's new | 500 Unicode characters per language | 4,000 characters; not on the first version, required on the next ones | P-notes, A-version |
| Notes for App Review | — | 4,000 bytes | A-version |
| Support URL | — | required, with `https://` | A-version |
| Marketing URL | — | optional, with `https://` | A-version |
| Privacy policy URL | declaration in App content | required for all apps | P-content, A-privacy |

**Keyword count (Apple):** A-version says "up to 100 bytes", A-search says "100 characters". `validate` counts
**UTF-8 bytes**, which is the stricter rule: "ação" is 4 characters but 6 bytes.

**Warnings `validate` gives (never blocks; the store decides):**
- Play, title, icon and developer name: no emojis, emoticons or repeated special characters; no ALL CAPS unless it
  is the brand (P-meta).
- Play, any text: no ranking or store-performance words ("#1", "Best", "Top", "Popular", "App of the year", "Best
  of Play"), no price or promotion ("10% off", "free for limited time only"), no repeated or unrelated keywords
  (P-meta, P-assets). Short description: also no "New", "Discount", "Sale", "Million downloads" and no call to
  action such as "download now" (P-assets).
- Apple, keywords: do not repeat words already in the name, subtitle or category; no plurals of words already
  used; no "app" or "game"; no `#` or `@`; no trademarks, celebrity names or other apps' names (A-search, A-guide
  2.3.7). Text and icon fit a 4+ audience (A-guide 2.3.8).
- Both: the same keyword more than 3 times in a description is flagged as stuffing (Forja rule, from P-meta and
  A-guide 2.3.7).

## 2. Images and video

### Google Play
| Asset | Rule | Source |
|---|---|---|
| App icon | 512 × 512, 32-bit PNG with alpha, up to 1,024 KB | P-assets |
| Feature graphic | 1024 × 500, JPEG or 24-bit PNG (no alpha) | P-assets |
| Phone screenshots | 2 to 8, PNG or JPEG, up to 8 MB each; each side from 320 to 3,840 px; the long side at most 2.3 × the short side; 9:16 or 16:9 recommended | P-assets |
| Tablet (7-inch and 10-inch) screenshots | optional; when given, at least 4, each side from 1,080 to 7,680 px, 16:9 or 9:16 | P-assets |
| Preview video | one YouTube URL (not a playlist or channel, no time code), public or unlisted, embeddable, not age-restricted, ads off | P-assets |

Image types in the API (`AppImageType`): `phoneScreenshots`, `sevenInchScreenshots`, `tenInchScreenshots`,
`tvScreenshots`, `wearScreenshots`, `icon`, `featureGraphic`, `tvBanner` (P-api). TV, Wear, foldable, XR and car
screenshots are out of this round. Forja does not upload to YouTube (that needs the user's account): the video
field only keeps a URL the user gives.

### App Store
| Asset | Rule | Source |
|---|---|---|
| Screenshots | 1 to 10 per device size, JPEG or PNG, **no alpha** | A-shots |
| iPhone, required | "iPhone with Dynamic Island (medium display)": 1206 × 2622 or 1179 × 2556 (portrait; swap for landscape) | A-shots |
| iPhone, larger (optional, sharper on big phones) | "Dynamic Island (large display)": 1320 × 2868, 1290 × 2796 or 1260 × 2736 | A-shots |
| iPad 13-inch, required when the game runs on iPad | 2064 × 2752 or 2048 × 2732 | A-shots |
| Preview video | up to 3 per device size and language; 15 to 30 s; up to 500 MB; `.mov`, `.m4v` or `.mp4` H.264 (10 to 12 Mbps, up to 30 fps, AAC 256 kbps at 44.1 or 48 kHz); poster frame at 5 s by default | A-preview |
| Preview sizes | iPhone with Dynamic Island or Face ID: 886 × 1920; iPad 13-inch: 1200 × 1600 (portrait; swap for landscape) | A-preview |

When the screens look the same on every size, App Store Connect scales the biggest required set down (A-shots).
Coming: A-shots says a new "iPhone Duo" size (1398 × 2034 outer, 2007 × 2853 inner) becomes required in April 2027 for
apps built with the iOS 27.1 SDK or later. That is out of this round; we check again before then.

### The capture set Forja makes (for Renan, S4)
Per language, in the game's orientation (portrait below; landscape swaps width and height):

| Store | Size | How many | Notes |
|---|---|---|---|
| Play, phone | 1080 × 1920 | 2 to 8 (default 5) | PNG, no alpha |
| App Store, iPhone | 1206 × 2622 | 1 to 10 (default 5) | required set |
| App Store, iPhone large | 1320 × 2868 | same shots | optional, on by default |
| App Store, iPad 13-inch | 2064 × 2752 | same shots | only when the game supports iPad |
| App Store, preview | 886 × 1920, 30 fps, 15 to 30 s | 0 or 1 | optional |

The icon and the feature graphic are project images (made by Codex, origin in `ASSETS.md`), not captures.

## 3. Forms the stores require

| Form | Store | What it asks | Through the API? | Source |
|---|---|---|---|---|
| Create the app record | both | name, package or bundle id, language, free or paid | **No** (no API method found): the user does it on the site, once | P-api, A-api |
| Data safety | Play | data collected and shared, purposes, security practices | **Yes**: `applications.dataSafety`, the answers as CSV (the same CSV Play Console exports) | P-api |
| App Privacy | Apple | data types; linked to the user or not; tracking; purposes (third-party ads, developer ads, analytics, personalization, app functionality, other) | **No** endpoint found: on the site; changes at any time with no new version | A-privacy, A-api |
| Privacy policy URL | both | a public page | Play: App content, on the site. Apple: **yes**, `appInfoLocalizations.privacyPolicyUrl` | P-content, A-api |
| Content rating (IARC) | Play | rating questionnaire, an email for IARC | **No** API found: in Play Console; answer again when the content changes | P-rating |
| Age rating | Apple | the questionnaire below | **Yes**: `ageRatingDeclarations` | A-age, A-api |
| Export compliance (encryption) | Apple | does the app use encryption, is it exempt | **Yes**: build field `usesNonExemptEncryption`, and `appEncryptionDeclarations` when documents are needed | A-export, A-api |
| Contains ads | Play | yes or no, including ads from SDKs; shows the "Contains ads" label | **No** API found: App content, on the site | P-content |
| Ads | Apple | no separate form: ads go in App Privacy (third-party advertising, tracking) and the age rating field `advertising` | age rating: yes; App Privacy: no | A-privacy, A-api |
| Sign-in for review | Play | "Sign-in details" in App content | **No** API found: on the site | P-content |
| Review information | Apple | contact first and last name, email, phone (with `+` and country code), demo account needed, demo user and password, notes | **Yes**: `appStoreReviewDetails` | A-version, A-api |
| Target audience and content | Play | age groups, appeal to children | **No** API found: on the site | P-content |
| Permissions declaration | Play | sensitive permissions in use | **No** API found: on the site | P-content |

**Apple age rating questionnaire** (`ageRatingDeclarations` fields, A-api): `advertising`,
`alcoholTobaccoOrDrugUseOrReferences`, `contests`, `gambling`, `gamblingSimulated`, `gunsOrOtherWeapons`,
`healthOrWellnessTopics`, `lootBox`, `medicalOrTreatmentInformation`, `messagingAndChat`, `parentalControls`,
`ageAssurance`, `profanityOrCrudeHumor`, `sexualContentOrNudity`, `sexualContentGraphicAndNudity`, `socialMedia`,
`socialMediaAgeRestricted`, `sharedLocation`, `datingAndRelationships`, `horrorOrFearThemes`,
`matureOrSuggestiveThemes`, `unrestrictedWebAccess`, `userGeneratedContent`, `violenceCartoonOrFantasy`,
`violenceRealistic`, `violenceRealisticProlongedGraphicOrSadistic`, `kidsAgeBand`, `ageRatingOverrideV2`,
`developerAgeRatingInfoUrl` (plus Korea-only fields). Results: 4+, 9+, 13+, 16+, 18+; an unrated app cannot be
published (A-age).

**Apple encryption declaration** (`appEncryptionDeclarations`, create): `appDescription`,
`containsProprietaryCryptography`, `containsThirdPartyCryptography`, `availableOnFrenchStore` (A-api). The help page
says that when no documents are needed, a value in the app's Info.plist avoids the question on every upload
(A-export); the Info.plist key name (`ITSAppUsesNonExemptEncryption`) is from Apple's Xcode docs and Mateus confirms
it in S3. A Forja game that only uses the system's HTTPS usually needs no documents, but **only the user answers**.

To check later (not confirmed today): Apple's API has a new "accessibility declarations" resource; whether it becomes
required. Play's Data safety CSV columns (help answer 10787469, not read today; Caio reads it in S5).

## 4. Answers as project data (proposal for Caio's `store/` folder, S5)
The answers are project files the AI and the Publish screen edit, like any other data. Forja **never invents an
answer**: a missing answer is a `validate` error ("Answer X in Publish"), never a default guess.

| File | What it keeps |
|---|---|
| `store/forms/privacy.json` | one list of what the game collects: data type, purpose, linked to the user, tracking, optional, which SDK. Forja pre-fills it from the services the game turns on (ads, analytics, crash, sign-in, purchases, `MOBILE_SERVICES.md`) and the user confirms. From it, Forja **makes the Play Data safety CSV** and shows the **Apple App Privacy checklist** to click on the site. |
| `store/forms/age_rating.json` | the answers with Apple's field names (none, infrequent or frequent; yes or no). For Play, the same answers shown next to the IARC questions to copy. |
| `store/forms/export_compliance.json` | uses encryption (yes or no), exempt (yes or no) and why. |
| `store/forms/ads.json` | contains ads (pre-filled "yes" when the ads service is on), tracking (yes or no). |
| `store/forms/review.json` | contact name, email and phone; notes; demo account needed; demo user; the demo password as a **credential name** in the Keychain (S1), never the password itself. |
| each file | `checked_on` (date) and `answered_by: "user"`. A site-only form also keeps `done_on_site` (date), set by the user. |

`plan` lists the site-only forms as "do on the site", with the link and the answers to copy. `push` never sends a form
the user did not answer, and asks for approval like any other store change.
