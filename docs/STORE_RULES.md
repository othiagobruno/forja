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

The icon is a project image (made by Codex, origin in `ASSETS.md`), not a capture. The feature graphic is a project
image when the game has one; without it, Forja makes it from a capture at 1024 × 500 (Renan, S4).

### Raw prints and the final store images (user decision, 2026-12-18)
Forja's capture only takes **raw prints** of the game at each store size, in `store/captures/<apple|google>/<device>/<language>/`
(and the raw feature graphic in `store/captures/google/feature_graphic/`). The **final images** that go to the stores
(background, caption, art) are made by **the game maker's AI** in `store/screenshots/`, and the store tool sends that
folder. Capture never writes to or deletes from `store/screenshots/`.

Rules the AI follows for each final image (checked by `validate` where it can):
- The exact size of its slot (§2), PNG or JPEG, **no alpha**, one set per language.
- It shows the game being played, not only title art, a logo, a menu or a splash screen (A-shots links Apple guideline
  2.3.3, "Show your app in use with screenshots"). Each image starts from a raw print of the game.
- A caption, when there is one, describes what the player does, in the listing language, readable on a phone (Forja
  suggests at least 1/20 of the image height). No ranking or store-performance words ("#1", "Best", "Top", "App of
  the year"), no price or promotion, no call to action ("download now") (P-meta, P-assets, A-guide 2.3.7).
- No other game's or brand's name or art, and nothing the game does not have.
- Art in the image comes from the project (Codex images, origin in `ASSETS.md`); no drawing made by code.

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

## 5. For `validate` (Caio, S5): exact rules per field
Same sources as above, read again on 2026-12-18 for Caio's questions. "chars" = Unicode characters; "bytes" = UTF-8.

| Field | Play: min, max, unit, required | App Store: min, max, unit, required |
|---|---|---|
| App name | max 30 chars; required | min 2, max 30 chars; required (A-info) |
| Subtitle | — | max 30 chars; optional |
| Short description | max 80 chars; required (listing) | — |
| Full description | max 4,000 chars; required (listing) | max 4,000 chars, plain text; **required** (A-version) |
| Keywords | — | max 100 **bytes for the whole field, commas included**; each keyword more than 2 chars; **required** (A-version: "This property is required") |
| Promotional text | — | max 170 chars; optional |
| What's new | max 500 chars per language; optional | max 4,000 chars; **required from the second version**, not allowed on the first (A-version) |
| Support URL | — | **required**, full URL with protocol (A-version) |
| Marketing URL | — | optional, full URL with protocol |
| Privacy policy URL | asked in App content | **required** for iOS apps (A-info) |
| Contact email | **required** (P-listing: "A contact email address is required"); API `edits.details.contactEmail` | review contact: name, email, phone with `+` country code (A-version, App Review Information) |
| Copyright | — | **required**, like "2026 Name" (A-version) |
| Age rating | IARC questionnaire, on the site | **required** (A-info) |
| Category | **not in the API** (`edits.details` only has language, website, email and phone): a site step | API: `appInfos` relationships `primaryCategory`, `secondaryCategory` and subcategories; the list comes from `GET /v1/appCategories` |

`store_bad_url`: a URL without `https://` or `http://` (Apple asks for "the entire URL, including the protocol").

Screenshots and video for `store_shot_size` and `store_shot_count`: the tables in §2 are the rule. Summary:
- Play phone: 2 to 8; PNG or JPEG (the page says nothing about alpha; Forja sends them without alpha); each side 320 to 3,840 px; long side at
  most 2.3 × the short side; up to 8 MB. At least 2 screenshots across device types to publish. Icon 512 × 512 PNG
  (alpha allowed), up to 1,024 KB. Feature graphic 1024 × 500, JPEG or 24-bit PNG, no alpha.
- App Store: 1 to 10 per device size; JPEG or PNG, **no alpha**; accepted sizes per device in §2; iPhone "Dynamic Island
  (medium)" required; iPad 13-inch required only when the app runs on iPad. Preview: 0 to 3 per device size and
  language, 15 to 30 s, up to 500 MB, sizes in §2.

**Categories: do not hard-code the list.** Apple: read `GET /v1/appCategories` (with subcategories) in `plan` and cache
it with a date; the project keeps the id. Play: category is set on the site; the project keeps the chosen name only to
show the step. Neither list was copied here because both change.

### Form questions and answer types (for `store/forms/`)
| Form | Questions | Answer type | Source |
|---|---|---|---|
| Apple age rating, frequency questions | `alcoholTobaccoOrDrugUseOrReferences`, `contests`, `gamblingSimulated`, `gunsOrOtherWeapons`, `medicalOrTreatmentInformation`, `profanityOrCrudeHumor`, `sexualContentOrNudity`, `sexualContentGraphicAndNudity`, `horrorOrFearThemes`, `matureOrSuggestiveThemes`, `violenceCartoonOrFantasy`, `violenceRealistic`, `violenceRealisticProlongedGraphicOrSadistic` | one of `NONE`, `INFREQUENT_OR_MILD`, `FREQUENT_OR_INTENSE` (the API also lists `INFREQUENT` and `FREQUENT`) | A-api `AgeRatingDeclaration` |
| Apple age rating, yes/no questions | `advertising`, `gambling`, `healthOrWellnessTopics`, `lootBox`, `messagingAndChat`, `parentalControls`, `ageAssurance`, `socialMedia`, `socialMediaAgeRestricted`, `sharedLocation`, `datingAndRelationships`, `unrestrictedWebAccess`, `userGeneratedContent` | boolean | same |
| Apple age rating, other | `kidsAgeBand` (Made for Kids band), `ageRatingOverrideV2` (`NONE`, `NINE_PLUS`, `THIRTEEN_PLUS`, `SIXTEEN_PLUS`, `EIGHTEEN_PLUS`, `UNRATED`), `developerAgeRatingInfoUrl` (URL) | enum, URL | same |
| Apple encryption | build `usesNonExemptEncryption`; when documents are needed: `appDescription` (text), `containsProprietaryCryptography`, `containsThirdPartyCryptography`, `availableOnFrenchStore` (booleans) | boolean, text | A-api |
| Apple review | `contactFirstName`, `contactLastName`, `contactEmail`, `contactPhone`, `notes` (text, up to 4,000 bytes), `demoAccountRequired` (boolean), `demoAccountName` (text), `demoAccountPassword` (**credential name in the project**, read from the Keychain at push) | text, boolean | A-api, A-version |
| Play Data safety | the CSV Play Console gives: one row per possible answer, with question id (like `PSL_DATA_TYPES_PERSONAL`), response id (like `PSL_NAME`), response value `TRUE`, `FALSE` or blank, and the requirement (`REQUIRED`, `OPTIONAL`, `MULTIPLE_CHOICE`, `SINGLE_CHOICE`, `MAYBE_REQUIRED`). Keep the rows as data and send them as the CSV. Start from the sample CSV of the help page. | CSV rows | https://support.google.com/googleplay/android-developer/answer/10787469, P-api |
| Play contains ads | contains ads | boolean, site step | P-content |
| Play target audience | age groups and appeal to children | site step; the exact options were not read today | P-content |
| Play content rating | IARC questionnaire | site step | P-rating |
| Apple App Privacy | data types, linked, tracking, purposes | site step; checklist made from `privacy.json` | A-privacy |
