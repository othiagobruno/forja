# third_party

Copies of crates.io dependencies with a fix that is not in a release yet. The root `Cargo.toml` points to them
with `[patch.crates-io]`. Each one is the released crate as downloaded, plus the change listed here. Remove the
copy and the patch line once a release has the fix.

## bevy_ecs 0.20.1 (MIT or Apache-2.0)

- Change 1: where the memory of the entities goes, in lines marked "(Forja)". `src/archetype.rs`: the paths from a kind of
  entity to the next ones are a short list, not a place for each bundle that exists. `src/storage/sparse_set.rs`: the lists
  that find a component use 4 bytes per place, not 8, and the ones of a table or of a kind of entity, which never change after
  they are made, use one byte. A component kept apart (every resource is one) starts with one place, not 64.
  `src/storage/table/` and `src/world/mod.rs`: the new `World::trim_tables` gives back, a few tables at a time, what the
  tables reserve for rows that they do not have. The engine calls it in every frame (`spare_rows` in
  `crates/forja_runtime/src/thrift.rs`).
- Why: each component that an object gets moves it to another kind of entity, with its own table and lists, and the ones on
  the way stay. Numbers in `docs/BENCH.md`, "Memory of a big open map".
- Change 2: `src/schedule/executor/sharing.rs` is new: `SharingExecutor`, a way to run a group of systems. The release makes a
  task of every system and hands it to another thread. Here the thread of the group runs the systems one after the other and
  calls another thread only for a system that takes long, when there is something else to do meanwhile. What may run together
  and what comes first is the same. `multi_threaded.rs` only lends it three functions. The groups that draw use it
  (`drawing` in `crates/forja_runtime/src/thrift.rs`), except on the web, where there is no other thread to call.
- Why: drawing a frame is about 300 systems, and most take less than handing one over. Numbers in `docs/BENCH.md`, "Threads of
  the game".
- Change 3: `World::compact` in `src/world/mod.rs` is new, with its parts in `src/storage/table/`, `src/archetype.rs` and
  `src/component/`. It keeps only the kinds of entity and the tables that have entities, without room to spare. The engine
  calls it once for the world of each model file, when the file finished loading (`crates/forja_runtime/src/model_files.rs`).
  The kinds and the tables get new numbers, so the world gets a new id: a query made before stops with a message, and never
  reads the wrong place.
- Why: a model is a small world that nobody changes, and most of its memory was the kinds of entity on the way to the last
  one. Numbers in `docs/BENCH.md`, "The common memory, a second round".
- Test: its own, with the new ones `a_few_bundles_in_order`, `places_grow_with_use`, `an_immutable_set_finds_the_same`,
  `trim_gives_back_what_no_row_uses`, `compact_keeps_only_what_the_entities_use`, `a_query_from_before_compact_stops` and the ones
  of `sharing.rs` (500 groups put together at random, among others), which run only with this feature:
  `scripts/queue.sh cargo test --manifest-path third_party/bevy_ecs/Cargo.toml --features multi_threaded`.
  With Rust 1.100 one test of the release fails, `filtered_backtrace_test`: it compares names of the standard library letter
  by letter, and one of them changed. The copy also has to compile without threads, as on the web:
  `scripts/queue.sh cargo check --lib --manifest-path third_party/bevy_ecs/Cargo.toml`.
- Removed from the copy: `examples/`, `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`.
- Drop when: a release keeps only the paths that were used, gives back the memory of empty tables and kinds of entity, and does
  not hand over systems that take a few microseconds.

## bevy_pbr 0.20.1 (MIT or Apache-2.0)

- Change: `src/render/mesh.rs`, in lines marked "(Forja)". `prepare_mesh_bind_groups` makes the mesh bind groups of a
  phase again only when a buffer, a slab or a lightmap that goes into them changed (`made_from`). The instance buffers of
  each phase and the buffers of the bones and of the blend shapes swap in every frame, so the set of the frame before
  waits and is used again when it matches (`refresh_phase`). A buffer that grows is a new buffer: its sets are made
  again. Where each mesh keeps its morph targets in an image of its own (no storage buffers), they are made in every
  frame, as before. Also `src/transmission/mod.rs`: an example in a comment loses a word that `scripts/guard-generic.sh`
  does not allow.
- Why: the release made all of them again in every frame, for each phase (picture, shadows, depth...), and let go of the
  old ones. Numbers in `docs/BENCH.md`, "Mesh bind groups made again only when they change".
- Test: `animation_scene::a_pose_changed_every_frame_is_drawn_in_its_own_frame` (bones, blend shapes, a box and shadows
  that change in every frame give the same photos as the same poses held). A copy whose key leaves out the buffers fails
  it. The photos of the test scenes are the same.
- Change 2: `src/render/mesh.rs` and one line of `src/material.rs`, the way without the small programs of the card
  (`GpuPreprocessingMode::None`: most Android phones). `extract_meshes_for_cpu_building` only looks at the meshes that
  changed, with the same filters as `extract_meshes_for_gpu_building`, and `collect_meshes_for_cpu_building` (new) makes the
  `MeshUniform` of each one once and keeps it in `RenderMeshInstanceCpu`. `get_batch_data` and `get_binned_batch_data` only
  copy it. A mesh whose material or place in the buffers is not ready comes back in the next frame.
  `set_mesh_morph_descriptors_for_cpu_building` (new) writes the place of the blend shapes, which is known later.
- Why 2: the release read every visible mesh again in every frame, and made the uniform of each one again for the picture and
  for each shadow. Numbers in `docs/BENCH.md`, "Many objects on most Android phones".
- Test 2: `draws::an_old_phone_shows_what_changes` (objects that move, hide, come back, leave, arrive and change color give the
  same photo as on the card's way). The photos of the test scenes are the same.
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`.
- Drop when: a release keeps the mesh bind groups that did not change, and (change 2) keeps the instances without GPU
  preprocessing.

## bevy_shader 0.20.1 (MIT or Apache-2.0)

- Change: `src/shader_cache.rs`. The cache holds the code of a shader (read, checked, ready to become a version of the
  video card) only while a pipeline is being made with it, plus a list of the last ones used. The new `old_modules` takes
  the old ones out of that list. The engine calls it 5 s after the last pipeline that a scene asked for (`shader_code` in
  `crates/forja_runtime/src/thrift.rs`).
- Why: the release keeps all of it until the game closes, and a pipeline that is ready never looks at it again: 56 MB in a
  big open map. It is only useful while other pipelines are made from the same code.
- Test: its own, with the new one `modules_leave_and_come_back`:
  `scripts/queue.sh cargo test --manifest-path third_party/bevy_shader/Cargo.toml`.
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`.
- Drop when: a release lets go of the code of shaders that are ready.

## offset-allocator 0.2.0 (MIT)

- Change: `src/lib.rs`, the lists `nodes` and `free_nodes` grow with the allocations. The release fills both for
  131072 allocations when an allocator is created.
- Why: Bevy creates one allocator per block of mesh memory on the video card, plus one for the bones, and each one kept
  4 MB of common memory filled from the start, in every game, even with one model.
- Test: its own, with the new one `bookkeeping_grows_with_use`:
  `scripts/queue.sh cargo test --manifest-path third_party/offset-allocator/Cargo.toml`.
- Removed from the copy: `Cargo.toml.orig`, `.cargo_vcs_info.json`.
- Drop when: a release creates the lists empty.

## rhai 1.27.0 (MIT or Apache-2.0)

- Change 1: `src/func/script.rs`, a call into a module function gets its own function resolution cache. Upstream
  commit [325bce42](https://github.com/rhaiscript/rhai/commit/325bce42) (2026-11-06), after 1.27.0.
- Why: without it, when a script and a module it imports both have a function with the same name and parameters
  (`lerp(a, b, t)`), a bare call could run the other one's body: sometimes an error ("the function clamp01 does
  not exist" inside the module's code), sometimes a different result with no error.
- Test: `forja_runtime` `modules::tests::same_function_name_in_script_and_module_stays_apart`.
- Change 2, the speed of a step (ours, not sent upstream; the places are marked "Forja"). The same programs, with the same
  answers, in a third of the time:
  - A list or a map is copied when one of its holders changes it, not each time it is read (`src/types/cow.rs`). `const` is a
    mark on the list itself; its items get theirs only where a script can see the difference.
  - `this.pool[i].speed` walks to the value and copies only that (`src/eval/chaining.rs`). The release copies `this.pool`,
    with everything inside.
  - A map with up to 128 names is one block in their order, and each place of the code remembers where its name was the last
    time (`src/types/map.rs`). `rhai::Map` is this type, with the functions of a `BTreeMap`.
  - The functions that a call found stay for the next one (`Engine::call_fn_with_caches`, `src/eval/cache.rs`), also the ones
    of each module.
  - Numbers are added and compared on the spot, and a `return` uses the same box each time (`src/func/builtin.rs`,
    `src/eval/global_state.rs`).
  - The size limits (`forja_core` `validate::limit`) measure a list once and keep the answer until it changes
    (`src/eval/data_check.rs`). The release walked everything in `this` for each `this.speed = 3`.
- Why: scripts were the heaviest part of the processor's work in a large game. The numbers are in `docs/BENCH.md`.
- Change 3, `src/optimizer.rs`: `const A = #{x: 1}; A.x = 2` is an error of the script. The release stopped the whole program.
- Change 4, a text by position (`src/types/immutable_string.rs`, `src/packages/string_more.rs`): `sub_string`, `crop`, `index_of`,
  `set`, `split`, `truncate` and `text[a..b]` jump to the place in blocks of 32 letters and copy only the piece. The release made a
  list with all the letters of the text in each call: a table of 5,000 numbers written in one text took 40 ms to read.
- Change 5, two faults of the release in a text: `text[-1] = 'x'` wrote in another place, and `text[2..=2]` was empty.
- Change 6, the functions of a script in a shorter form (`src/machine/`, the feature `machine`). The release walks the tree of the
  script: each small step is a call of several functions, and each value is looked for again and copied. A function that is
  called for the second time, or that has a loop, becomes a list of short steps, with its variables and the values between
  them in numbered places of one list. A function in this form calls another one, or one of the engine, straight.
  - The rules do not change: what is common and simple happens in the step, everything else goes through the same functions
    that the tree uses. A function with something that the form does not know (one without a name that uses a variable from
    outside it) stays in the tree, whole.
  - It takes memory only for the functions that ran, about 3 KB each.
  - `Engine::set_compiled_functions(false)` runs everything in the tree, to compare.
  - One difference that was accepted: the limit of steps of a script that never ends counts fewer steps for the same work.
- Change 7, the modules and the constants of a script stay from one call to the next (`src/eval/ready.rs`, only for
  `Engine::call_fn_with_caches`). The release imports every module and makes every constant again before each call of a function.
  A script that does something else outside its functions, or with a module that changed (`ModuleResolver::version`, new), still
  goes the old way.
- Change 8, `src/serde/ser.rs` and `src/types/map.rs` (`Map::with_capacity`): a list or a map that comes from `to_dynamic` (a file of
  `data/`, a save) asks for the room that it needs. The release lets it grow, and the last growth leaves up to half of it empty.
- Change 9, long lists. A table of a large game has 300,000 items, so our limits went from 10,000 to 1,000,000 (`validate::limit`).
  With the rules of the release that would hang a phone: it counts the whole list again after each `push`, and going through a
  million items is one step of the script, so a loop without an end would take hours to stop.
  - An item that comes, goes or takes the place of another one changes the count, and the list is not counted again
    (`CopyOnWrite::count_along`, `src/types/cow.rs`; `src/packages/array_basic.rs`; `src/machine/run.rs`).
  - Each 32 items of a list with more than 10,000 that are copied, counted, moved or compared at once are one more step of the
    script (`walked`, `src/types/cow.rs`). Shorter lists are free, as in the release.
  - A function of the script that one of the engine calls (`map`, `filter`, `find`, `sort`) is one step of who called it, and one
    more for each 64 of its own (`begin_apart`, `src/eval/global_state.rs`). The release does not count them.
  - All the texts inside a list or a map have a limit of their own, `Engine::set_max_texts_size`. The release uses the one of a
    single text, 65,536 letters.
  - `extract` only reads the list. The release copies all of it first, and gives an error if the list is a constant.
- Change 10, `pad` with an empty text (`pad_with_string`, `src/packages/string_more.rs`). The release adds nothing for ever and the
  game hangs, with no limit that stops it. Now it is an error that says what to give.
- One thing is now allowed that was an error in some places: a copy of a constant that goes into a list can be changed there.
- Test: `forja_runtime` `script_rules` (programs with the answers that the release gives, in both forms),
  `script::tests::runaway_scripts_stop` and, for change 9, `long_tables_and_lists_work` and `runaway_scripts_with_long_lists_stop`
  next to it. It was also compared with the release on 215,000 programs made at random: what they
  print, give back and leave in `this`, with the words and the places of the errors. Change 4: on 60,000 random texts, with
  letters of 1 to 4 bytes. Changes 6 and 7: on 500,000 programs, some of several files, each one in both
  forms. Change 7 alone: `forja_runtime` `modules::tests::a_script_keeps_its_modules_until_one_changes`. Change 9: 40,000 programs
  that change lists and maps close to the limits, in both forms and with 3 sets of limits, against the copy without it (only
  `extract` and the number of steps differ), and 23,000 with each count compared with a new one.
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`.
- Drop when: never just for a new release. It has change 1 (its CHANGELOG: "A function called inside a module now always
  resolves within that module"); take the release only if a large game's scripts are as fast with it.

## wesl 0.6.0 (MIT or Apache-2.0)

- Change: `src/parts.rs` is new, with a few lines marked "(Forja)" in `src/frontend.rs`, `src/lib.rs` and
  `src/pass/condcomp.rs` that use it. A file of shader code with its options already chosen is kept as a list of
  declarations in text. A variant of a shader is then the declarations that it uses, joined, always in the same order.
  Anything out of the ordinary (an error, a clash of names) still goes through the release's own code, so the messages are
  the same.
- Why: a scene that opens asks for hundreds of variants of a few shaders, and for each one the release read, checked and
  renamed the same 10 to 30 files again. The 170 variants of Bevy's and the project's materials in a big open map:
  1,115 ms with the release, 68 ms with the copy (6 ms when the files were already read), for 1.4 MB of memory.
- Test: its own, `scripts/queue.sh cargo test --manifest-path third_party/wesl/Cargo.toml parts`. It was also compared with
  the release on those 170 variants and on 6,000 random ones: the same text, and the same words for each error.
- Removed from the copy: `tests/` and what only it needs, `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`. The
  released crate has no license file; `LICENSE-APACHE` is the standard text of the license that the game uses it under.
- Drop when: a release keeps what it read from one variant to the next.

## wgpu-core 30.0.2 (MIT or Apache-2.0)

- Change 1: `src/pipeline.rs` and `src/device/resource.rs`. A pipeline that is ready does not hold the shader modules that it
  was made from.
- Why: nothing reads them after that, and on Metal, DirectX 12 and some phones each one is the whole code of a shader, so
  the memory that `bevy_shader` lets go of would stay here.
- Change 2: `src/staging_pool.rs`, used by `src/resource.rs` and `src/device/resource.rs`. The buffer that carries a write to
  the card is used again by another write when the card is done with it. Up to 8 MB stay free, and what nobody needed in 256
  submissions is freed.
- Why: the release makes a new one for every write and frees it after, also for 100 bytes. A game makes from 50 to some hundreds
  of writes in every frame, and each one asked the system for memory twice.
- Change 3: `build.rs` says that it only reads itself, like the one of `wgpu-hal` below.
- Change 4: `src/device/resource.rs` and `src/init_tracker/texture.rs`. A compressed texture can have sides that are not
  multiples of its block, except on DirectX 12. A copy of all of its blocks counts as the whole level.
- Why: the release refuses it on every system because DirectX 12 does. Metal, Vulkan and OpenGL ES take any size, as in the
  smaller levels of every texture, and ASTC blocks of 6 x 6 fit almost no texture without it.
- Change 5: `src/instance.rs`, `src/present.rs`, `src/registry.rs` and `src/storage.rs`. A window that goes away gives back the image
  that was taken to draw on, and an image can be given back after its window is gone.
- Why: Android takes the window away at any moment, also between taking an image and showing it, and the release closes the game
  there ("Cannot get non-existent resource"). It goes with change 6 of `wgpu-hal`.
- Change 6: `src/device/resource.rs`. The message of a card that was lost has the place in the code and the answer of the driver
  (change 8 of `wgpu-hal`). Why: a crash report of a phone far away said only "Device is lost".
- Test: every test of the engine that draws goes through the first two, and
  `texture::a_compressed_image_of_any_size_is_drawn_like_the_png` through the last one. The pool alone:
  `rustc --edition 2021 --test` on a copy of `src/staging_pool.rs` with `extern crate alloc;` before the first `use`.
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`.
- Drop when: a release makes pipelines without `_shader_modules`, keeps its upload buffers, and takes compressed textures of
  any size where the system does.

## wgpu-hal 30.0.2 (MIT or Apache-2.0)

- Change 1, Metal (`src/metal/`): a recording is a list of commands (`tape.rs`), and a submit plays all its lists into
  one Metal command buffer. On the way it joins what can share an encoder: copies, compute passes, and a render pass
  that goes on in the same targets as the one before it. What is already bound is not bound again. A pipeline does not
  keep the compiled library of its stages, which nobody used.
- Why: wgpu makes at least two command buffers for each pass, and Metal charges for each one: memory that the driver keeps
  while the card works on it, and the time to make, send and finish it. A frame of a small scene had 95 of them, 48
  with nothing inside. A pass joined to the one before it also saves the card from writing the picture to memory and
  reading it back.
- Test: every test of the engine that draws on a Mac goes through it. The photos of the 111 test scenes are the same byte
  for byte, and Metal's own validation finds nothing in them. Numbers in `docs/BENCH.md`, "Memory of a big open map".
- Change 2, Vulkan on Android (`src/vulkan/saved.rs`): what the driver compiled stays in a file of the app (`code_cache`, which
  the system empties when the app or the system is updated) and comes back the next time that the game opens. The memory of
  it leaves some seconds after the last new pipeline. A file that is cut, damaged or of another driver is not used.
- Why: the Mac and the iPhone keep what they compiled, and Android does not do it for Vulkan: each time a game opened, every
  object waited for its shader to compile again.
- Test: its two unit tests, which need only this file, and a program that makes 400 pipelines with Vulkan on the Mac
  (MoltenVK, `WGPU_SAVED_PIPELINES=file`): 0.26 s with the file of the time before and 0.66 s without it, where Metal still
  keeps its own part (the very first time took 30 s). With the file damaged on purpose it starts again. Not tried on a
  phone yet.
- Change 3: `build.rs` says that it only reads itself (`rerun-if-changed`).
- Why: without it, a change in any file of the crate compiled Bevy again (17 minutes of CPU), also one that the Mac does not
  use, like the code for Vulkan on Android.
- Change 4, Metal (`src/metal/`): a texture that lives only inside the card (`TRANSIENT_ATTACHMENT`) gets common memory after a picture
  that did not fit there. The end of each command buffer looks at its error (`crowded`), and from then on a render pass draws on
  an equal texture with memory (`TextureView::attachment`).
- Why: the memory inside the card has room for a number of triangles. When a pass has more, Metal does not draw it (error 10,
  `Memoryless`), and wgpu tells nobody: the objects would be missing in every frame. `one_pass.rs` of the engine draws like that.
- Test: a model of 200,000 triangles, seen 600 times at 2560x1440 with MSAA, with the camera walking. The log has the warning, and
  10 photos in the first 14 frames are the same byte for byte as with two passes. Without the change every photo is black.
- Change 5, Vulkan (`src/vulkan/descriptor.rs`, the file of wgpu's trunk: its pull requests 10264 and 10124). When the driver says
  that a pool of descriptors is full or in pieces, the pool is emptied or left aside, and another one is made.
- Why: some Mali drivers say that where Vulkan forbids it, and the release closes the game ("entered unreachable code").
- Change 6, Vulkan (`src/vulkan/swapchain/native.rs`, wgpu's pull request 10230). A window that goes away leaves alone the signal of an
  image that is still in use.
- Why: the release closes the game there ("Trying to destroy a SwapchainAcquireSemaphore that is still in use"): when the window of
  Android goes while an image is taken, and after the card is lost.
- Change 7, Vulkan (`src/vulkan/semaphore_list.rs`, wgpu's pull request 10677). When a submit has signals with a value, all of them get one.
- Why: the driver of Imagination cards reads a value for each one, and reads past the end of the list.
- Test of 5 to 7 and of change 5 of `wgpu-core`: a program that opens a window with Vulkan on the Mac (MoltenVK) and takes it away
  in 6 ways, with an image taken, drawn or not, and with the card lost. Before, all 6 runs ended with the message above.
  Now none does, and it opens 40 windows more with no error. What the drivers of Mali and Imagination do wrong does not happen on a Mac:
  5 and 7 come as wgpu tested them.
- Change 8: `src/lib.rs` (`driver_answer`) and `src/vulkan/mod.rs` keep the last error that Vulkan answered, for the message above.
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`.
- Drop when: a wgpu release sends one command buffer per submit (its CHANGELOG, "Metal") and says when a pass did not fit in the
  memory inside the card, and Bevy or wgpu keeps the pipelines of Vulkan in a file by itself.
