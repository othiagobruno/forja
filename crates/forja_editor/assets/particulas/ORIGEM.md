# Particle gallery thumbnails
One per effect in the library (`crates/forja_core/library/particles/<name>.particles.json`, same name), 224x224
(112 pt at 2x, the card in the "See all" window; the inspector uses the same image, smaller), opaque RGB, background exactly
#121316, like the editor.
Source: made by **Codex** (built-in image generation), user decision of 17/12/2026 (docs/MATERIAIS.md,
Part A); 224 px from Yasmin's design (docs/DESENHO_FASE2.md, section 26). They are not drawn by code; Python
only scaled them down and fixed the background.
Prompt: `scripts/assets/codex/particulas224/prompt.txt` (remakes all 22 from the current ones). To make them again: copy
these PNGs to `scripts/assets/codex/particulas224/ref/`, run `CODEX=<codex binary> PY=<python with Pillow>
scripts/assets/codex/run.sh particulas224`, review `out/preview.png`, and copy the 22 PNGs here.
New effect in the library: the image with the same name goes here and in the `THUMBS` list in `panels/efeitos.rs` (the test
`toda_a_biblioteca_tem_miniatura` checks it).
Each image must look like what the engine really draws for that effect (Sabrina checks); if it promises more, change the prompt.
Built into the editor binary (`include_bytes!`): the gallery does not read them from disk. A project effect with its own
image uses the `thumbnail` field of the effect file, read from disk when the card shows.
