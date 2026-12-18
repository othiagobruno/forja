# Where the frames come from

Made by Codex (built-in image generation) with `scripts/assets/codex/styles/prompt.txt`:
`CODEX=<codex> PY=<python with Pillow> scripts/assets/codex/run.sh styles`, then copied from
`scripts/assets/codex/styles/out/` and compressed losslessly with `oxipng -o 4 --strip safe`.

- `panel_frame.png` (128×128, 32 px corners), `button_frame.png` (128×64, 24 px corners), `field_frame.png` (96×48, 16 px corners).
- White and gray only (no hue): the style tints them with `image_color`, which comes from the theme.
- Embedded in `forja_core` (`style::library_image`): a library style works before it is copied; when it is
  copied, the image goes to the project's `styles/images/`.
