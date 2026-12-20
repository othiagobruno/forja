# third_party

Copies of crates.io dependencies with a fix that is not in a release yet. The root `Cargo.toml` points to them
with `[patch.crates-io]`. Each one is the released crate as downloaded, plus the change listed here. Remove the
copy and the patch line once a release has the fix.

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

- Change: `src/func/script.rs`, a call into a module function gets its own function resolution cache. Upstream
  commit [325bce42](https://github.com/rhaiscript/rhai/commit/325bce42) (2026-11-06), after 1.27.0.
- Why: without it, when a script and a module it imports both have a function with the same name and parameters
  (`lerp(a, b, t)`), a bare call could run the other one's body: sometimes an error ("the function clamp01 does
  not exist" inside the module's code), sometimes a different result with no error.
- Test: `forja_runtime` `modules::tests::same_function_name_in_script_and_module_stays_apart`.
- Change of ours, not sent upstream: `src/eval/chaining.rs` and `src/eval/data_check.rs` (marked "Forja"). With the
  size limits on (`forja_core` `validate::limit`), Rhai measures everything inside a map each time one of its
  properties changes: `this.speed = 3` walked all the lists in `this`, 9 to 16% of the script time of a large game.
  Now a number or a flag only checks the map's own length. A list, map or text measures everything, as before.
- Test: `forja_runtime` `script::tests::runaway_scripts_stop`.
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`.
- Drop when: rhai > 1.27.0 is out with the change (its CHANGELOG: "A function called inside a module now always
  resolves within that module"). Ask first if the second change still pays: it goes away with the copy.

## wgpu-hal 30.0.2 (MIT or Apache-2.0)

- Change: only Metal (`src/metal/`). A recording is a list of commands (`tape.rs`), and a submit plays all its lists into
  one Metal command buffer. On the way it joins what can share an encoder: copies, compute passes, and a render pass
  that goes on in the same targets as the one before it. What is already bound is not bound again.
- Why: wgpu makes at least two command buffers for each pass, and Metal charges for each one: memory that the driver keeps
  while the card works on it, and the time to make, send and finish it. A frame of a small scene had 95 of them, 48
  with nothing inside. A pass joined to the one before it also saves the card from writing the picture to memory and
  reading it back.
- Test: every test of the engine that draws on a Mac goes through it. The photos of the 111 test scenes are the same byte
  for byte, and Metal's own validation finds nothing in them. Numbers in `docs/BENCH.md`, "Memory of a big open map".
- Removed from the copy: `Cargo.toml.orig`, `Cargo.lock`.
- Drop when: a wgpu release sends one command buffer per submit (its CHANGELOG, "Metal").
