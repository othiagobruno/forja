# Which license covers what

Copyright (C) 2026 Thiago Bruno Miranda and the Forja contributors.

**Your game is yours.** You can sell it and keep its code closed. The parts of Forja that go inside a game use
licenses that allow it. The tools you make the game with stay under the GPL.

| Part | License |
|---|---|
| **Goes inside the game:** `crates/forja_core`, `crates/forja_runtime`, `crates/forja_player`, `templates/`, and the default game icon (`assets/icon-mobile.png`, `assets/icon.png`) | `MIT OR Apache-2.0`, you choose ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)) |
| **Library copied into a project:** `crates/forja_core/library/` (materials, particles, styles, shaders, animations) and the images in `crates/forja_editor/assets/` folders `2d/`, `materials/`, `particles/` and `terrain/` | `CC0-1.0`: free use, no credit needed ([LICENSE-CC0](LICENSE-CC0)) |
| **Tools:** `crates/forja_editor`, `crates/forja_cli`, `crates/forja_import`, and everything else in this repository not listed here | `GPL-3.0-or-later` ([LICENSE](LICENSE)) |
| Fonts | SIL Open Font License 1.1 (text next to each font) |
| `third_party/` | the license of each copy, inside its folder |

## What the tools write

As an additional permission under section 7 of the GPL version 3: what the Forja tools write into your project or
your app (scenes, scripts, data, shaders, Gradle and Xcode files, manifests, pipelines) is not covered by the GPL,
even when it contains pieces of the tools' own text. You can use it under any terms you want.

The same is true for a 3D model made from text (`model_sculpt`, the Modeling panel): the `.glb` is yours. Sculta, the
library that builds it, is `GPL-3.0-or-later` and lives only in `crates/forja_import`, a tool. It never goes into a game.

## Platform SDKs

The parts that go inside a game may be joined with platform and store SDKs (Google Play, ads, purchases, Firebase,
StoreKit) with no extra permission from Forja. [LICENSE-EXCEPTION](LICENSE-EXCEPTION) still applies to the GPL parts.
The terms of each SDK still apply.

## Notices of other projects

A game also carries libraries made by other people (Bevy, avian3d, Rhai and others). Their licenses allow closed
games and ask for their notices. Every build puts them in the app, in `assets/THIRD_PARTY_NOTICES.txt`. Keep that file.

- Made from `Cargo.lock` by `python3 scripts/notices.py`. `scripts/check.sh` fails when it is out of date, or when a
  library that does not allow closed games enters the player.
- It covers the engine. Notices for your own images, sounds, fonts, models and platform SDKs are up to you.

## Versions already published

Versions 0.1.0 and 0.2.0 went out under `GPL-3.0-or-later` with the platform SDK exception. Whoever received them
keeps those rights. The table above applies from the commit that added this file.
