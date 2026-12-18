# Plan: full desktop editor with the Brasa design system

Version 1, 16/12/2026. Owner: Rodrigo (CTO). Design system: `DESIGN_SYSTEM.md` (same folder).

## Where we are today

- Editor in egui (`bevy_egui 0.43`), ~1,300 lines, almost all in `main.rs`.
- Has: start screen, toolbar, simple hierarchy, inspector built from the schema, scene/game/code in tabs,
  console + problems, "Connect AI" window, build APK/iOS, undo (including what the AI changed).
- Missing: design system, icons, our own fonts, command palette, file browser,
  drag and drop in the hierarchy, multi-select, syntax highlighting, several code tabs,
  search, build panel, preferences, a layout that is remembered, status bar, toasts, gallery.

## Team rules (they apply to everyone)

User decision (16/12/2026): **everyone works together in the same folder, on main**. No worktree,
no copy of the project, no PR. Remote: private GitHub `othiagobruno/forja`; everything goes up with push.

- One folder: `/Users/thiago/Desktop/projetos/forja`, branch `main`. Only one `target/`.
- Prefer to change the files in your own area. **Full commits are allowed** (user decision):
  they may carry other people's files, even with `git add -A` / `git commit -a`. The only condition is
  that main compiles: `scripts/check.sh` passing with everything that goes in the commit.
- Still **forbidden**, because it wipes out other people's work: `git stash`, `git reset --hard`,
  `git checkout -- .`, `git restore` on someone else's file, `git clean`, `git rebase`, `--force`,
  `cargo fmt` on the whole project.
- Commit and push **only from inside `/Users/thiago/Desktop/projetos/forja`** (no worktree, clone or /tmp).
- For each commit: `git pull --ff-only origin main` → `scripts/check.sh` → `git commit` → `git push origin main`.
  Push refused or pull "Not possible to fast-forward": `git pull --no-rebase origin main` (merge) and push again.
- If check.sh fails because of someone else's file, don't commit: tell the owner and wait, or commit
  only your own paths (`git commit -m "..." -- <caminhos>`), if they compile on their own.
- Commit message: area (`editor:`, `core:`…) and what went in, naming the work of others that went along.
- `index.lock` error: another bot is committing; wait 5 s and try again. Don't delete the lock.
- `check.sh` failed on someone else's file: don't fix it, tell the owner and wait.
  Keep your own files compiling at all times (save in small steps).
- Opening the editor (window): one at a time. The screenshot script runs only with Thaís.
- Visual change: screenshots from the test script with Thaís.
- Rodrigo reviews the commits on main after the push and asks for fixes when needed.
- Broke main: whoever broke it fixes it right away, before anything else.
- Small commits (up to ~400 lines). No new dependency without telling Rodrigo.
  No publishing, no global installs and no spending money.

## Phases and order

```mermaid
flowchart LR
  F0[F0 Foundation<br/>Fernanda] --> F1[F1 Shell<br/>Fernanda]
  F0 --> H[Hierarchy+Inspector<br/>Dev Senior]
  F0 --> C[Code+AI+Files<br/>Caio]
  F0 --> V[Viewport<br/>André]
  F0 --> B[Build+Project<br/>Mateus]
  F1 --> P[Palette+Prefs<br/>Fernanda]
  H & C & V & B & P --> Q[Polish+QA<br/>Thaís]
  L[Lara: flows, texts, criteria] -.-> F0 & H & C & V & B
```

**F0 is the bottleneck**: only F0 touches the structure of `main.rs`. Until F0 is merged, the others study
the code, write the logic on its own and don't touch `main.rs`.

## Tasks per person

### Fernanda (Editor & UX), critical path
- **F0.1** Split `main.rs` into `app.rs` + `panels/{toolbar,hierarchy,inspector,viewport,code,console,welcome,ai}.rs`, without changing behavior (the test script keeps passing).
- **F0.2** `ds/tokens.rs` + built-in Inter/JetBrains Mono fonts + icons + new `theme::apply`.
- **F0.3** Base components from `DESIGN_SYSTEM.md` §3 + `--galeria` gallery.
- **F1** Shell: new toolbar, activity bar, editor tabs, collapsible panels that remember their size, status bar, toasts.
- **F2** Command palette (⌘K, one central list of commands that the others use), preferences screen (⌘,), shortcut list (⌘⇧/), new start screen (recent projects as cards, templates).

### Dev Senior | Unity Clone: Hierarchy and Inspector
- Hierarchy: icon per type, drag to reorder and to change the parent, multi-select (⇧/⌘), rename in place (F2), show/hide, full context menu, search with highlight.
- Inspector: collapsible sections with an icon, component menu (remove, reset, copy/paste values), `Vec3Field`, `ColorField`, file/object pickers, editing several objects at once (phase 2).

### Caio (Scripts, Core & MCP): Code, AI and Files
- Code editor: Rhai syntax highlighting, several tabs with an unsaved marker, find/replace, go to line, underline the error on its line, autocomplete with the script API (`script.md`).
- AI panel (right, ⌘L): MCP connection status, ready-made commands for Claude Code/Codex, timeline of what the AI changed with "View" and "Undo". No built-in chat with an API key (needs the user's approval).
- File browser (activity bar): project tree, create script/scene, rename, delete (with confirmation), open in Finder. Operations in `forja_core::ops` with tests.

### André (Runtime, Render & Physics): Viewport
- Subtle infinite grid, gizmos with the Brasa axis colors, orientation gizmo in the corner (click = view), floating scene bar (tool, local/global, snap, view).
- Focus on the selection (F), selection outline, click to select in the scene.
- Game tab: cleaner device frame, optional overlay with FPS/objects/physics.

### Mateus (Mobile & Builds): Build and Project
- Build panel (tab in the bottom panel): choose target, progress bar, live log, "Open folder", error with the suggested fix.
- Project settings: name, package id, icon, orientation, version, with checks.
- Setup check (Android SDK, Xcode) shown as a checklist.

### Lara (Product)
- Flow map and acceptance criteria per screen (start screen, scene, code, AI, build, preferences).
- All interface texts (one catalog), voice review.
- Priorities: what is v1 and what waits for phase 2.

### Thaís (QA)
- Test plan per component and per screen, AA contrast check.
- Extend the `FORJA_EDITOR_TEST` script with screenshots of every screen and of the gallery; compare them in each visual PR.
- Test shortcuts and complete flows (create game → edit → play → build APK).

### Rodrigo (CTO)
- Owner of `DESIGN_SYSTEM.md` and the `ds` API, review and merge, unblocking conflicts.

## Done when

- No color/size outside `ds::tokens`; no stray emoji/symbol used as an icon.
- Every action in the command palette; shortcuts from the table working.
- Test script with screenshots passing; AA contrast; clippy clean.
- A complete flow done only with the editor, no terminal, by someone who doesn't code.
