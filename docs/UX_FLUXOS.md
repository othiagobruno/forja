# Forja: editor flows and acceptance criteria

Version 2, 16/12/2026 (Brasa 2.0 and TEMPO_REAL: edit while playing, see it on the phone). Owner: Lara (Product). Based on: `DESIGN_SYSTEM.md` (Brasa) and `PLANO_UI.md`.
Texts quoted in backticks (`inicio.criar`) are keys from `TEXTOS.md`.

## 0. Who it is for and why

**Main person:** someone who makes phone games with help from an AI and **does not code**
(puzzle, match-3, 2D racing). The AI does the bulk of the work through MCP; the editor is there
to **see, adjust, play and build the app**, and to undo what the AI did.

**Secondary person:** someone who codes and wants to open a script, find an error and fix it fast.

**Golden rule of the product:** every screen answers three questions without needing a manual:
what am I looking at, what can I do here, and how do I go back.

### Product decisions that apply to every screen

| Topic | v1 decision |
|---|---|
| Save | The scene saves by itself on every change (as today). A script saves with ⌘S **and** by itself when switching tabs, when playing and when closing. Never lose work without asking. |
| Undo | ⌘Z undoes changes made by the person **and** by the AI in the scene. AI changes to scripts are undone through the timeline (`.forja/history.jsonl`, Caio). |
| Object name | The name is what scripts use. Renaming warns when a script mentions the old name. |
| Game running | **Everything stays editable** (TEMPO_REAL). What the person and the AI change is saved in the scene and shows up in the live game; what the game moves by itself (physics, scripts) is not saved. See §15. |
| Language | No jargon in the interface. Technical terms show up only where the person needs them (file name, code). Glossary in `TEXTOS.md` §1. |
| Accents | The whole interface uses correct accents. Engine messages (no accents, written for the AI) get a human version in the editor through the problem key (`TEXTOS.md` §14). |

## 1. Screen map

```mermaid
flowchart LR
  A[Start screen] -->|Create game / Open / Recent| B[Project window]
  B --> C[Scene tab]
  B --> D[Game tab]
  B --> E[Code tab]
  C <--> F[Hierarchy + Inspector]
  B --> G[AI panel ⌘L]
  B --> H[Bottom panel: Console, Problems, Build]
  B --> I[Preferences ⌘,]
  B --> J[Project settings]
  B --> K[Palette ⌘K]
  B --> L[Edit while playing §15]
  B --> M[See on phone §16]
  K -.->|any action| B
  B -->|Start screen| A
```

End-to-end flow (the final test of the plan):

```mermaid
flowchart LR
  N[Create game] --> O[Connect AI] --> P[AI builds the level] --> Q[Adjust in the inspector] --> R[Play ⌘P] --> S[Fix problems] --> T[Build APK] --> U[Open APK folder]
```

**End-to-end acceptance (v1):** a person who does not code, following only what the screen shows,
creates a game, connects the AI, plays, fixes a problem that was pointed out and builds the Android APK in up to
15 minutes (not counting the first compile), without opening the terminal **except** to paste the AI
connection command (see risk R1 at the end).

---

## 2. Start screen

**Owner:** Fernanda (F2). **Today:** logo, "New game" field, "Create…", "Open a project…", list of recents as text.

### Flows
1. **Create game:** clicks the New game card → a small dialog opens (`inicio.novo.titulo`) with the name (`inicio.novo.nome_placeholder`) and the folder preview (`inicio.novo.previa`) → picks a template (v1: only "Blank 3D"; phase 2: 2D, puzzle, racing) → `inicio.criar` → picks the folder → opens the project in the Scene tab with the "Chão" object selected and a toast `toast.projeto_criado`.
2. **Open project:** `inicio.abrir` → picks the folder → opens. A folder without `forja.json` shows `erro.pasta_sem_projeto`.
3. **Recent:** clicks a card → opens. A card for a project that is gone from the disk shows faded with `inicio.recente.sumiu` and the action `inicio.recente.remover`.

### States
- First time (no recents): `inicio.vazio.titulo` + `inicio.vazio.texto` and the two buttons highlighted.
- Creating or opening: button with `Spinner` and disabled, no double click.
- Error: `InlineError` below the card, with what happened and what to do.

### Acceptance criteria
- [ ] Create button disabled when the name is empty or has only symbols; hint `inicio.novo.nome_invalido` explains why.
- [ ] A name with accents and spaces ("Meu Jogo") becomes folder `meujogo` and id `com.estudio.meujogo`, shown as a quiet preview below the field (`inicio.novo.previa`).
- [ ] Chosen folder that already has a project: shows `erro.projeto_ja_existe` and offers `inicio.abrir_existente`.
- [ ] Recents as cards (name, shortened folder, date last opened), at most 8, most recent first.
- [ ] Enter in the name field = Create. ⌘O = Open. ⌘K works here too.
- [ ] Everything fits without scrolling at 1280×800.

- [ ] (Brasa 2) Three action cards side by side: New game, Open project, Connect AI (`inicio.cartao.*`), each with icon, title and one line. Only New game uses the accent.
- [ ] (Brasa 2) Recents as a simple list, without repeating the name: name, folder in `text.muted` and relative time (`tempo.*`: "2 hours ago").

**v1:** create blank, open, recents, remove recent, id preview, 3 cards.
**Phase 2:** templates (2D, puzzle, racing, based on the sample games), what's new in the version, open the "Meu Jogo" sample with one click.

---

## 3. Window shell (toolbar, activity bar, tabs, status bar, toasts)

**Owner:** Fernanda (F1).

### Flows
1. **Switch scene:** picker `barra.cena` → list of scenes → click → opens. Last item `barra.cena.nova` creates a scene with camera and light (asks for the name in a `Dialog`).
2. **Play:** `barra.jogar` (⌘P) → goes to the Game tab and runs. `barra.pausar` (⌘⇧P) and `barra.parar` (⌘P again) go back.
3. **Collapse panels:** ⌘B (side), ⌘J (bottom), ⌘L (AI). Sizes are remembered next time it opens.
4. **Toast:** result of an action that takes a while or that the person can't see (saved, AI changed something, APK ready). Goes away after 4 s; an error stays until closed.

### Acceptance criteria
- [ ] (Brasa 2) Play, Pause and Stop in a group of 3 icons fixed in the center of the toolbar, with no text, with hint and shortcut (`barra.*.dica`). While playing, Play turns green and Stop is active.
- [ ] (Brasa 2) "Build app" progress shows in the status bar (`status.gerando_progresso`), never in the toolbar.
- [ ] (Brasa 2) Project and scene as a breadcrumb ("Meu Jogo / main"), each part with a menu.
- [ ] Play with errors in the scene: does not run, opens Problems and shows `toast.corrija_antes_de_jogar` with the count.
- [ ] Play first saves the open unsaved scripts (today it doesn't: the game runs the old version). Owner: Caio.
- [ ] Status bar shows: mode (`status.editando` / `status.jogando` / `status.pausado`), scene and number of objects, warnings and errors (clickable → Problems), AI state, FPS while playing.
- [ ] Undo/redo in the toolbar with a hint that includes the shortcut and "also undoes what the AI changed".
- [ ] No icon made with an emoji or a loose symbol (`⮪ ⮫ ⟲ ✨ ▶ ■ ✖` go away).
- [ ] Layout remembered: closing and opening the app keeps widths, collapsed panels and the last tab.
- [ ] Minimum window 1024×640 with no overlapping controls.

**v1:** everything above. **Phase 2:** drag tabs to split the screen, multiple windows.

---

## 4. Scene tab (viewport)

**Owner:** André.

### Flows
1. **Navigate:** drag = orbit; right button or Alt + drag = pan; scroll = zoom; F or double click = focus on the selection.
2. **Select:** click an object. Objects with no shape (camera, light, particles) show as a clickable label.
3. **Transform:** W/E/R or floating bar → drag the axis handle. Shift snaps (0.5 m, 15°, uniform scale).
4. **Add:** `cena.adicionar` (also in the hierarchy and the palette) → the object appears in the center of the view, selected.

### States
- Empty scene: `EmptyState` with `cena.vazia.titulo` and actions `cena.adicionar` and `ia.pedir_para_ia`.
- Object just changed by the AI: blinks in `ai` for 2.5 s (already exists; swap the blue for the `ai` token).
- Game running: the Scene tab shows the live game with a free camera, and the handles work (§15).

### Acceptance criteria
- [ ] The navigation hint (`cena.dica_navegacao`) shows on the first 3 openings and after that only when hovering over the help icon.
- [ ] Handles with Brasa axis colors; the handle under the mouse is highlighted before the click.
- [ ] Letting go of the handle saves and creates **one** undo step.
- [ ] Orientation gizmo in the corner; clicking an axis changes the view.
- [ ] Clicking on empty space clears the selection. Esc too.
- [ ] Text, button, joystick and bar (interface) don't show 3D handles; they show the notice `cena.ui_editar_no_jogo` (phase 2: move them in the Game tab).

**v1:** navigation, selection, handles, grid, orientation gizmo, focus, floating bar (tool, snap).
**Phase 2:** box selection, local/global, move interface by dragging in the Game tab, saved views.

---

## 5. Game tab

**Owner:** André.

### Acceptance criteria
- [ ] Device frame with picker (`jogo.aparelho`) and rotate screen (`jogo.girar`); starting orientation = the project's.
- [ ] Stopped: button `jogo.jogar_aqui` in the center of the device screen.
- [ ] The mouse becomes a finger: click = tap, drag = swipe.
- [ ] Script logs and errors show in the Console in real time; a script error shows a toast with `toast.erro_no_script` and the link to the line.
- [ ] Optional overlay with FPS and object count (off by default).

**v1:** above. **Phase 2:** record a short video of the game, simulate the notch of other devices, multitouch.

---

## 6. Hierarchy and Inspector

**Owner:** Dev Senior | Unity Clone.

### Flows
1. **Find object:** search (`hier.buscar`, ⌘F with focus on the hierarchy) filters and highlights the match; Esc clears.
2. **Organize:** drag a row to reorder; drop it on another to make it a child; drop it at the top of the list to go back to the root.
3. **Rename:** F2, Enter or double click → edits in the row → Enter confirms, Esc cancels.
4. **Quick actions:** context menu: Duplicate (⌘D), Rename (F2), Delete (⌫), Turn into template, Hide, Copy name.
5. **Edit properties:** select → Inspector shows name, template, position/rotation/scale, tags and a collapsible card per component.
6. **Add component:** `insp.add_componente` → list with search → the new card opens already expanded.
7. **Open the object's script:** from the Script card in the Inspector. The SCRIPTS list below the tree goes away (UI_AUDITORIA 4); all scripts are in Files.

### States
- Nothing selected: Inspector shows the scene settings (`insp.cena.titulo`) with the hint `insp.cena.dica`.
- Game running: everything stays editable and shows live values (§15).
- Invalid field (wrong color, scale 0): `InlineError` on the field, the value is not applied.

### Acceptance criteria
- [ ] Each row has an icon by type (camera, light, shape, interface, script, empty), following the color of `inspector::dot` swapped for an icon.
- [ ] A template shows with the tag `hier.molde` and text in `text.muted`.
- [ ] Renaming to a name that already exists or to an empty one: not applied, shows `erro.nome_repetido`.
- [ ] Renaming an object mentioned in a script: applies, lists the affected scripts and offers `insp.renomear_nos_scripts` (changes the name in them, with one undo step). Owner: Dev Senior.
- [ ] Delete (⌫ or menu) asks no confirmation, even with children: deletes and shows `toast.excluido` with the Undo action (DS 1.1 §5). ⌘Z also brings it back.
- [ ] Dragging a dynamic body inside another object shows the warning `problema.nested_body` right away.
- [ ] Component card: title, icon, menu (Remove, Reset to default, Copy values, Paste values).
- [ ] Field labels in Portuguese (table `TEXTOS.md` §9) and a hover hint with the description.
- [ ] File picker lists only the right types and shows `insp.nenhum_arquivo` + action `insp.importar` when empty.
- [ ] Dragging a number (NumberField) creates **one** undo step, not one per frame.

**v1:** search, drag to reorder and change parent, inline rename, context menu, icons, cards with menu, file and object pickers, delete with toast and Undo.
**Phase 2:** multi-selection and editing several objects, hide/lock object in the editor, paste component on several objects.

---

## 7. Code

**Owner:** Caio.

### Flows
1. **Open:** click a script (Files, Inspector or error link) → opens in a tab; if already open, just focuses it.
2. **Edit and save:** type; the tab shows • when not saved; ⌘S saves; a syntax error shows underlined on the line and in a strip at the top with line and column.
3. **Find:** ⌘F searches, ⌥⌘F replaces, ⌃G goes to line.
4. **Create script:** in Files or in the Inspector (`codigo.novo_script`) → asks for the name → creates it with the `on_start` / `on_update` template commented in Portuguese.

### Acceptance criteria
- [ ] Syntax highlighting with the colors from §2.1.
- [ ] Closing an unsaved tab (⌘W) asks: `dialogo.salvar_antes.titulo` with Save, Don't save, Cancel.
- [ ] Script changed by the AI while the tab has no local changes: reloads by itself and shows `toast.ia_mudou_script`. With local changes: bar `codigo.conflito` with "Use the AI's version" and "Keep mine".
- [ ] Clicking a script error in the Console or in Problems opens the file at the right line.
- [ ] Autocomplete suggests the functions from `script.md` with the description in Portuguese.
- [ ] Shortcuts W/E/R/⌫ don't act on the scene while the focus is in the code.

**v1:** multiple tabs, highlighting, error on the line, find/replace, go to line, auto save when playing/switching, conflict with the AI, create script from template.
**Phase 2:** full autocomplete (v1 accepts only function names), parameter hints, format code.

---

## 8. AI panel (⌘L)

**Owner:** Caio. No built-in chat and no API key in v1 (plan decision). **Place:** tab in the right column, next to the Inspector, same width, covering nothing (⌘L toggles; UI_AUDITORIA 5).

### Flows
1. **Connect:** panel closed and AI never connected → status bar shows `status.ia_desconectada` → clicking opens the panel with the step by step: choose Claude Code or Codex → `ia.copiar_comando` → paste in the terminal → the panel switches to connected by itself when the first tool is called.
2. **Follow along:** timeline (`ia.linha_do_tempo`) with each change: time, summary ("created coin, changed player"), buttons `ia.ver` (selects and focuses) and `ia.desfazer`.
3. **Get ideas:** list of ready-made requests to copy (`ia.sugestoes.*`) for those who don't know where to start.

### Acceptance criteria
- [ ] Clear states: never connected, waiting for the first call, connected (last activity X min ago).
- [ ] "Undo" on an old change undoes only up to it, with confirmation if there are changes after it (`dialogo.desfazer_ate`).
- [ ] Everything that came from the AI uses the `ai` color (timeline, blink in the scene, console entries).
- [ ] Copied command shows toast `toast.copiado`.
- [ ] A path with a space or an apostrophe in the command works when pasted in the terminal (already handled today; keep the test).

**v1:** step-by-step connection, connected detection, timeline (read from `.forja/history.jsonl`) with see/undo for scene and scripts, request suggestions.
**Phase 2:** button that registers the MCP without the terminal, chat inside the editor (needs the user's approval because of the key and cost), "ask the AI to fix it" button on a problem.

---

## 9. Build (tab in the bottom panel) and Project settings

**Owner:** Mateus.

### Flows
1. **Build app:** `barra.gerar_app` ▾ → Android (APK) or iOS (simulator) → the Build panel opens with steps, progress and log → ends with `build.pronto` + `build.abrir_pasta` (and `build.instalar` when there is a device/emulator).
2. **Setup:** first time or setup failure → checklist (`build.ambiente.*`): Rust, Android/iOS target, SDK, NDK, Java, Xcode. Each item: ok, missing (with what to do) or checking.
3. **Set up the project:** project menu → `proj.titulo` → name, package id, version, orientation, icon → checked right away.

### Acceptance criteria
- [ ] During the build, the Build app button is disabled and the status bar shows progress; the editor stays usable.
- [ ] The first compile warns `build.primeira_vez` (a few minutes).
- [ ] An error shows the cause in Portuguese and the suggested fix at the top; the full log stays collapsed below.
- [ ] Scene errors block the build before compiling and take you to Problems.
- [ ] Button `build.cancelar` stops the process.
- [ ] Invalid package id: `erro.id_pacote_invalido` with an example.
- [ ] Changing the orientation in the project updates the Game tab.

**v1:** Android test APK and iOS simulator, steps + log + open folder, setup check, project settings (no icon).
**Phase 2:** app icon, signed AAB/IPA for the stores, install on the connected device, build history.

---

## 10. Console and Problems (bottom panel)

**Owner:** Fernanda (shell) + Caio (error links).

### Acceptance criteria
- [ ] Tabs Console, Problems (with count in a `Badge`) and Build app (`build.titulo`; the Portuguese screen never says "build").
- [ ] Problems show human text through the problem key (`TEXTOS.md` §14), the object and a button `problemas.mostrar` that selects and focuses.
- [ ] Filter by level in the Console (all, warnings, errors) and `console.limpar`.
- [ ] No problems: empty with `problemas.nenhum` and `problemas.vazio.texto`. Empty console: `console.vazio.titulo` and `console.vazio.texto`.

**v1:** above. **Phase 2:** filter by source (AI, game, editor), copy line.

---

## 11. Preferences (⌘,)

**Owner:** Fernanda (F2).

### v1 items
| Group | Item | Default |
|---|---|---|
| General | Open the last project on start | On |
| Appearance | Interface size (90%, 100%, 110%, 125%) | 100% |
| Appearance | Reduce motion | Off |
| Code editor | Code font size | 12.5 |
| Code editor | Save when switching tabs | On |
| Scene | Camera speed | Medium |
| Shortcuts | Read-only list (⌘⇧/) | — |

### Acceptance criteria
- [ ] A change applies right away, with no Save button, and is kept between openings.
- [ ] Search at the top filters the items.
- [ ] `prefs.restaurar` resets everything to default, with confirmation.

**Phase 2:** light theme, edit shortcuts, interface language (EN/ES).

---

## 12. Command palette (⌘K)

**Owner:** Fernanda (F2), central registry used by everyone.

### Flows
1. ⌘K → type → the list mixes commands, scene objects, files and scenes, with the group on the left and the shortcut on the right → Enter runs it.
2. Prefixes: `>` commands only, `@` objects only, `#` files only (shown in the hint `paleta.dica`).

### Acceptance criteria
- [ ] Opens in less than 100 ms and accepts typing right away.
- [ ] Search tolerates typos and accents ("camera" finds "Câmera").
- [ ] Recently used commands show first when the field is empty.
- [ ] A command not available right now (e.g. Duplicate with no selection) shows disabled with the reason, it does not disappear.
- [ ] Every button and menu item in the editor has a matching command (list in `TEXTOS.md` §12).
- [ ] ⌘⇧/ and ⌘? (ABNT2 keyboard) open the list of shortcuts.
- [ ] Esc closes it and gives the focus back to where it was.

**v1:** commands, objects, files, scenes, recents. **Phase 2:** commands with an argument ("Go to line 40"), AI actions.

---

## 15. Edit while playing (TEMPO_REAL)

**Owners:** Dev Senior (inspector and hierarchy in Play mode), André (runtime applies the patch), Caio
(hub and hot script). **Goal:** the change shows in the game on the next frame (< 16 ms) and the saved
script takes effect in < 100 ms, without losing the state.

### Rules (what the person needs to understand without a manual)
1. **What you and the AI change is saved. What the game moves by itself is not.** Physics, scripts and
   animations move only the live object; on stop, everything goes back to what is in the saved scene.
2. **The inspector while playing shows the live value** (what is happening now). When you edit a field, the
   new value goes to the saved scene **and** to the live object on the same frame.
3. **Object created by the game** (copy of a template, like `coin_3`) shows in the hierarchy in italics with
   the tag `ao_vivo.criado_pelo_jogo`. It is **read-only** (Rodrigo's decision): the inspector shows
   `ao_vivo.criado_aviso` and the button `ao_vivo.ver_molde`, which selects the template to edit all of them.
   Editing the live copy and "Apply to template" are left for phase 2. If the game switched scenes, the
   inspector warns `ao_vivo.outra_cena`: the change applies the next time the scene opens.
4. **Object destroyed by the game** leaves the live hierarchy; if it was selected, the selection moves to the parent
   or to nothing, with no error.
5. **Undo while playing** undoes only what the person and the AI changed (in the scene and in the live game), never what the
   game did.
6. **Hot script:** saving a script swaps the functions in the running game and keeps the `this.*`
   variables. `on_start` does not run again; anyone who wants that uses `ao_vivo.reiniciar_objeto`. A script with an
   error: the game keeps the previous version, and Code shows `ao_vivo.script_erro`.
7. **Keep what the game did** (v1): object menu → `ao_vivo.guardar_estado` copies the live position,
   rotation and scale into the scene. Useful to place something while playing.

### Acceptance criteria
- [ ] With the game running, changing the color of an object in the inspector changes it in the game on the next frame, and the new color stays after Stop.
- [ ] Moving an object with physics while playing: it goes to the new place, and Stop puts it back in that new place (the person changed it), not the old one.
- [ ] An object that fell because of physics goes back to the saved position on Stop.
- [ ] Changing `speed` in the player script and saving: the player changes speed in < 100 ms without going back to the start and without losing coins (`score` stays).
- [ ] Syntax error saved with the game running: the game does not stop, the Console shows the error with the line and the toast `ao_vivo.script_erro`.
- [ ] An AI change through MCP with the game running shows in the game in < 100 ms and blinks in the hierarchy.
- [ ] An object created by the game does not accept edits: shows the notice, and "See the template" selects the template; nothing is saved in the scene from the copy.
- [ ] ⌘Z with the game running undoes the person's last change and does not touch physics or the score.
- [ ] The first time someone edits while playing: one-time hint `ao_vivo.primeira_vez`, which does not come back.
- [ ] Status bar shows `status.ao_vivo` while playing.
- [ ] Stop goes back to editing in < 100 ms, with the saved scene + the changes made while playing.

**v1:** everything above, in the game inside the editor. **Phase 2:** step one frame with the game paused, record and go back in time, edit while playing on the phone through the phone inspector.

## 16. See on phone (TEMPO_REAL)

**Owners:** Mateus (dev player, connection, pairing), Fernanda (indicator in the status bar), Caio (hub).
**Goal:** a saved change shows on the phone in < 300 ms, without building the app and without losing the state.

> **User decision (17/12/2026): Test mode on the Android emulator.** "See on phone" becomes
> **Test mode** inside the Build app panel, apart from the 3 build options: the game opens in the Android
> emulator and scene, script, image, model and sound change live, without building the app again. Owner: Mateus.
> iPhone simulator and real devices stay on hold; what is said about them below is for later.
>
> History: on 16/12 the user stopped all phone work to finish the platform; before that, v1
> planned emulator and simulator, with USB cable, Wi-Fi and real iPhone in phase 2.

**Place:** Build app panel (`build.titulo`), block `celular.titulo` "Test mode" with `celular.ver.dica`,
the buttons `celular.ver`, `celular.reiniciar` and `celular.parar`, and the line `celular.nao_e_o_app`. In the
status bar, `status.celular_conectado` with the hint `status.celular_conectado.dica`.

### Flows
1. **First time on the device:** `celular.ver` (toolbar, palette) → panel `celular.titulo` →
   `celular.instalar_player` installs the Forja Player (development version) only once
   (Android emulator or iPhone simulator; USB cable in phase 2). Shows the progress and `celular.instalar.texto`.
2. **Connect to the emulator:** the panel lists the open Android emulators, found by itself
   (`celular.procurando`), with `celular.abrir_emulador` to open one (`celular.abrindo_emulador`; with no emulator installed, `celular.sem_emulador`). *(later)* `celular.abrir_simulador`. Clicking a device → the Player opens, downloads the project
   (`celular.enviando`) and runs the first scene.
3. *(phase 2)* **Connect over the Wi-Fi network (Android without a cable):** `celular.wifi` → the editor shows a 6-digit
   code (`celular.codigo`) → the person types it in the Player → connects. The code lasts 2 minutes and only works on the
   local network.
4. **Connected:** status bar shows `status.celular_conectado` (name and latency). Every saved change
   (person, AI, script, image, sound) reaches the phone and keeps the state. Logs and errors from the phone
   go to the Console with the tag `console.origem_celular`.
5. **Connection dropped:** status `status.celular_reconectando`; reconnects by itself when the device
   comes back, without losing anything in the editor.

### Acceptance criteria
- [ ] From zero to the game running on the Android emulator in less than 2 minutes, with clicks only (includes installing the Player). *(later)* The same on the iPhone simulator.
- [ ] Scene, script, image, model and sound change on the emulator without building the app again. A change that needs a restart (e.g. Project settings) warns with `celular.reiniciar_para_ver`.
- [ ] `celular.parar` ends test mode and leaves the emulator open; toast `celular.parado`.
- [ ] Errors from the phone show in the Console with the tag `console.origem_celular`.
- [ ] Nothing open: `celular.nenhum` with the button `celular.abrir_emulador`, never an empty list with no explanation.
- [ ] Changing a color in the inspector shows on the phone in < 300 ms; the game on the phone does not restart.
- [ ] Saving a script updates the phone with the same rules as the hot script (§15).
- [ ] The development Forja Player **never** goes to the store: "Build app" for publishing does not include the development server, and the check blocks it if it does.
- [ ] Closing the editor drops the connection. *(phase 2)* A wrong pairing code 5 times blocks for 1 minute.
- [ ] `celular.reiniciar` restarts the game on the phone without reinstalling anything.
- [ ] *(later)* Emulator and simulator connected at the same time get the same change (up to 3).

**Now:** Test mode on the Android emulator. **Later:** iPhone simulator. **Phase 2:** real Android through the cable and over the Wi-Fi network, real iPhone (Apple signing, `SERVICOS_MOBILE.md` Step 0), inspector pointing at the live object on the phone, QR code instead of the code.

## 13. Priorities in short

| Screen | v1 | Phase 2 |
|---|---|---|
| Start screen | create blank, open, recents as cards | game templates, sample with one click |
| Shell | toolbar, activity bar, tabs, status bar, toasts, remembered layout | split screen |
| Scene | handles, gizmo, grid, focus, floating bar | box selection, move interface |
| Game | device, rotate, mouse = finger, FPS | video, multitouch |
| Hierarchy/Inspector | drag, rename, menus, icons, pickers | multi-selection, rename in scripts |
| Code | tabs, highlighting, errors, search, conflict with AI | full autocomplete, format |
| AI | guided connection, timeline, see/undo | chat, fix with AI |
| Build | test APK, iOS simulator, setup check | stores, icon, install on device |
| Preferences | 6 items + shortcuts | light theme, edit shortcuts, languages |
| Palette | commands, objects, files, scenes | arguments, AI actions |

## 14. Decisions made (Rodrigo, 16/12/2026)

- **R1. Terminal:** approved. The v1 acceptance allows a single step in the terminal to connect the AI (and to install the build SDKs). The button that registers the MCP by itself is left for phase 2.
- **R2. Engine texts:** approved. The editor translates through the problem's `code` key in `ds/textos.rs` (Fernanda), with no new crate; the AI keeps getting the current text. Caio owns the schema descriptions and the problem codes.
- **R3. Save and undo:** Play saves open scripts, and AI undo covers scripts through `.forja/history.jsonl` (Caio). Rename warns and offers to update the scripts (Dev Senior).
- With the trash in `.forja/lixeira` (Caio), deleting a file in Files asks no confirmation; it shows the toast "Moved to the trash" with Undo.
