# Forja rules for everyone who touches the code (people and AIs)

## English for everything people and AIs read outside the editor
User decision (18/12/2026): skills, MCP, CLI, README and documentation are **always in English**.

- **Skills** (`skills/*/SKILL.md`): English only.
- **MCP**: tool and parameter descriptions, the manual (`guide` and its topics), component and script docs and
  every message the tools return, including `validate` problems.
- **CLI** (`forja`): help, output and error messages.
- **README and documentation** (`README.md`, `AGENTS.md`, `docs/`, `ORIGEM.md` files): English only.
- **File and folder names** (user, 18/12): English only, in the whole repository and in the game project
  format. Renames follow the approved map in `docs/RENAME_MAP.md`; a renamed project folder keeps reading
  the old name in existing projects.
- The **editor UI** keeps its own language catalogs (`docs/TEXTS.md` for Portuguese, `docs/TEXTS_EN.md` for
  English). A message shared by the engine and the editor is English in the engine; the editor shows the
  Portuguese text from its catalog.
- Write simple English: short sentences, no programmer jargon, error = what happened + how to fix it
  (voice and glossary in `docs/TEXTS_EN.md`).

## Forja is a generic engine
User decision (17/12/2026): "I don't want our engine niche; it must be configurable for any game".

- The engine (`crates/`) only gets **generic pieces**: components, parameters and script functions that work for
  any genre (racing, platformer, puzzle, shooter, simulation). Like Unity: WheelCollider, Material, Camera,
  AudioSource, UI, networking, never a mechanic, effect, screen or item that only one game uses.
- **Nothing with the name or rule of a game** in `crates/`: no functions, components, styles, presets or texts that
  describe a mechanic, an effect, a screen, a mode or an item of a specific game (the list of banned words lives
  in the guard, `scripts/guard-generic.sh`).
  That is **game configuration** and lives in the game's project: scripts (`scripts/*.rhai`), data
  (`data/*.json`), presets (`particles/`, `materials/`, `styles/`), scenes and assets.
- Quick test before adding something to the engine: "would a puzzle game, a platformer and a racing game use this
  the same way?" If only one would, it belongs to the game. If all would, with different parameters, it belongs
  to the engine, with a generic name and open parameters.
- Ready-made libraries (materials, particles, UI styles) are **data**, not code: the engine reads the format, and
  the editor copies the preset into the project when the person picks it. Each game edits its own copy.
- **No specific game anywhere in the repository** (user, 17/12): not in `crates/`, not in `projects/`, not in
  tests. The proof of a generic piece is a neutral test scene with generic names ("vehicle", "materials",
  "screens"). Real games live in their own repositories and use Forja.

## Other rules
- LEVE comes first (`docs/LIGHTWEIGHT.md`): the commit states before/after numbers.
- Sounds from ElevenLabs and images from Codex (`docs/ASSETS.md`); nothing synthesized or drawn by code.
- Git: everyone on `main` in the single folder; commit only your own paths, `git pull --no-rebase`,
  `scripts/check.sh` passing, `git push`. Forbidden: stash, reset --hard, rebase, --force, clean.
- One build at a time on the Mac, with 2 cores, never use the whole machine: every build
  (`cargo build/check/test/clippy/run`, `cargo ndk`, gradle, `forja build`), from any folder, copy or worktree, goes through
  `scripts/queue.sh` (e.g. `scripts/queue.sh cargo test -p forja_core`; `scripts/queue.sh --ver` shows the slots).
  `check.sh`, `dev.sh` and the measuring scripts already use it. The other slot is only for games and measurements.
  Tests use 2 threads (`.cargo/config.toml`; user, 18/12: "RAM and CPU are maxed out, let's be more careful").
  Through the queue, a debug command with `-p` reuses the pieces of the whole project; the same command typed without
  it compiles Bevy once more. The `cargo` that a script calls while it holds a slot follows the same rules by itself.
  A script that holds the build slot and only waits (for a fix, a file, the clock) while a build waits in line gives it
  the slot after a minute, and its next `cargo` or `queue.sh` takes the slot back first. Run the games and programs of
  such a script through `queue.sh`: one started directly does not wait for the slot to come back.
- **Running a game also takes a slot**: `forja run`, `forja_player`, benches, measuring scripts and the emulator go
  through `scripts/queue.sh` too (e.g. `scripts/queue.sh forja -p test_scenes/basic run proof.json`). Never run two
  games or two measurements of your own at the same time. A test that follows the clock (a server, another copy of the
  game) takes `"real_time": true` in its plan, never a loop that waits inside a script. The queue gives games without a
  window 2 threads (`FORJA_THREADS`); anything that measures frame time and has no "bench" in its command sets
  `FORJA_THREADS=0`.
- **New engine test file** (`crates/forja_runtime/tests/`): add its `mod` line to `tests/all.rs`, or `check.sh` fails. Never
  a program of its own (each one is linked again after every engine change). Run only the file you need:
  `scripts/queue.sh cargo test -p forja_runtime --test all camera::`.
- **The emulator and Unity take a slot the whole time they are open** (user, 19/12: "o pc ta travando"): `queue.sh`
  counts them by itself, so with the emulator open only 1 build runs. One emulator on the Mac at a time, opened only for
  the test and closed right after (it holds ~6 GB). Before opening it, check `scripts/queue.sh --ver` and `pgrep qemu`.
- Run the full `check.sh` only when code changed, and once per delivery. Docs, texts and images only:
  `sh scripts/guard-generic.sh` is enough. While working, test only your crate (`scripts/queue.sh cargo test -p ...`).
- **Check your commit with `scripts/warm.sh`**: it runs `check.sh` on your last commit, without the edits that others have
  in the folder, in a folder that stays compiled. `scripts/warm.sh cargo test -p ...` runs only that on it. Never clone
  the project just to check: a new clone compiles all our crates again.
- Close what you open (games, emulator, watchers, servers) and delete your clean copies and their `target/` when done.
- **A folder of your own to work in**: `scripts/warm.sh --copy <new folder>` gives the newest `main` already compiled, in
  seconds and sharing the disk. Not `git clone`, and not a `cp -c` by hand: the tests would still read the old folder.
  Keep it for your next task (`git pull --no-rebase`) instead of making another one. Bevy and the libraries are compiled once
  for the whole Mac: through `queue.sh`, a clone, a worktree or a folder that pulled a change in `third_party/` takes them from
  a folder that has them. Only there: `cargo` typed alone compiles everything from zero, 17 minutes of CPU.
- Each worktree or copy uses its own `target/` (its own `CARGO_TARGET_DIR`). Sharing one `target/` between folders
  mixes the project's crates and breaks the build.
- Licenses (user, 19/12; map in `LICENSING.md`): what goes inside the game (`forja_core`, `forja_runtime`,
  `forja_player`, `templates/`) is MIT OR Apache-2.0, the library copied into projects is CC0, the tools are GPL-3.
  Never move or copy code from the GPL tools into the game parts without the OK of its authors.
- New crate only with the CTO's OK (Rodrigo). Inside the game: a license that allows closed games, never GPL or LGPL.
  Only in the tools: a GPL-3 compatible license. After changing `Cargo.lock`, run `python3 scripts/notices.py`.
- Platform or store SDK (Google Play, ads, purchases, Firebase, StoreKit...): allowed by the license of
  the game parts (`LICENSING.md`), always with the CTO's OK. It goes only into a game's generated Android/iOS
  project and only when its `forja.json` uses the feature; never into the repository or the engine binary.
  Accounts, keys and sign-ups still wait for the user.
- Nothing on a device, simulator, store or publishing unless the user asks.
