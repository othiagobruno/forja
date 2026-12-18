---
name: forja-store
description: Prepares and sends a Forja game's store page (Google Play and App Store) from the project's store/ folder - texts per language, screenshots, forms, build upload, release and submit for review - always with the person's approval before anything reaches a store. Use when the person asks to publish, update the store page, send a version, change the rollout or submit for review.
---

# Publish to the stores

The store page is project data in `store/` (guide `store` shows every field). Rules and limits: docs/STORE_RULES.md.
Nothing reaches a store without the person's yes, every time.

## Never
- Never answer a store form for the person (age rating, encryption, ads, privacy, Data safety, review contact). Ask
  each question, write their answer, and set `answered_by: "user"` and `checked_on` only after they confirm.
- Never write a password, key or token in the project, the chat or a tool call. Credentials are saved by the person
  with `forja store login google|apple` (Keychain) and the project keeps only the **name** (`credential` in
  `store/store.json`; the review demo password is `demo_account_password_credential`).
- Never call `push`, `upload`, `release` or `submit` without showing the person the `plan` and getting a yes. Public
  steps (production, rollout, submit for review) need an explicit yes for those steps.

## Steps
1. `store` with `action: "init"`: creates `store/store.json` and empty forms (never answered).
2. Fill `store/store.json`: `stores`, `default_language`, `privacy_url` and `support_url` (with https://),
   `copyright` (App Store), `contact_email` (Google Play), the Play `google.icon` (512 x 512 PNG), `apple.ipad`.
3. Texts per store language in `store/listings/<lang>.json` (pt-BR, en-US): `title`, `subtitle` (App Store),
   `short` (Google Play), `full`, `keywords` (App Store, 100 UTF-8 bytes, commas, no spaces), `promo`, `whats_new`
   (not on the first App Store version; required from the second). Choose words with docs/guides/store-keywords.md.
4. Screenshots, in two steps (see "Store images" below):
   - Raw prints: the `store_capture` tool plays the game and saves them in
     `store/captures/<apple|google>/<device>/<lang>/01.png...` (and `store/captures/google/feature_graphic/`).
   - Final images: you make them from those prints in `store/screenshots/<apple|google>/<device>/<lang|all>/01.png...`
     (Google feature graphic: `store/screenshots/google/feature_graphic/<lang|all>.png`). This is the folder the
     `store` tool sends; capture never writes to it or deletes from it. `all` serves every language without its own
     folder. To send a raw print as it is, copy it there.
5. Forms in `store/forms/`, answered by the person: `age_rating.json` (Apple names, 13 frequency + 13 yes/no answers,
   `kids_age_band`, `age_rating_override`), `export_compliance.json`, `ads.json`, `review.json`, `privacy.json` and
   `data_safety.json` (export the CSV in Play Console, App content, Data safety, then `action: "data_safety_import"`
   with `csv`, and go through the rows with the person).
6. `action: "validate"` until there are no errors. Warnings are advice; the store decides.
7. `action: "categories"`: App Store category ids; write the chosen one in `category.apple`. Google Play's category is
   set on its site (`category.google` only keeps the name).
8. `action: "checklist"`: steps only the person can do on the sites (Play category, Contains ads, content rating,
   target audience; Apple App Privacy with the checklist made from privacy.json). Tell the person, with the links.
9. `action: "plan"` (with `build` for an AAB or IPA): the exact actions per store and a `confirm` code. Show the
   person each action in plain words, mark the public ones, and ask.
10. With their yes: `action: "push"` with that `confirm` (and `approved` ids if they said yes to only some). `upload`,
    `release` and `submit` send only that part of the same plan. If the answer says `store_changed`, plan again and
    ask again.

## Store images
Rules for each final image in `store/screenshots/` (docs/STORE_RULES.md §2, "Raw prints and the final store images"):
- The exact size of its slot, PNG or JPEG, **no alpha** (solid background), one set per language (or `all`).
  `validate` checks size, alpha and how many each slot takes.
- It shows the game being played: start from a raw print of the game, never only title art, a logo, a menu or a
  splash screen (Apple guideline 2.3.3).
- A caption, when there is one, says what the player does, in the listing language, readable on a phone (at least
  1/20 of the image height). No "#1", "Best", "Top", "App of the year" or other ranking words, no price or promotion,
  no call to action ("download now").
- No other game's or brand's name or art, and nothing the game does not have.
- Art comes from the project's own images (made with Codex, origin in `ASSETS.md`); no drawing made by code.

`validate` cannot see what an image shows: check the last four rules yourself and show the images to the person.

## After
- Report what was sent and what failed, with the fix the tool gives. A failed action can be sent again only after a
  new plan and a new yes.
