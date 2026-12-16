# Licences of the fonts in the viewer

The viewer draws its text with the fonts inside the crate `epaint_default_fonts` 0.38.0, which
comes with `egui`. The texts here are the ones in that crate's folder `fonts/`, unchanged
(read on 2026-12-16). A binary of the viewer that is given to others must carry them.

| Font in the binary | Licence | Text |
|---|---|---|
| Ubuntu Light | Ubuntu Font Licence 1.0 | `UFL.txt` |
| Hack Regular | MIT, and the **Bitstream Vera licence** for the part that comes from Bitstream Vera | `Hack-Regular.txt` |
| `egui-icons`, five icons from `emoji-icon-font` | MIT | `emoji-icon-font-mit-license.txt` |

- The crate also holds Noto Emoji (SIL Open Font License 1.1) and the whole of
  `emoji-icon-font`. Both are compiled in only with its feature `monochrome_emoji_fonts`. The
  viewer does not turn it on, so there is no font under the OFL in the binary.
- What all of them ask, in short (the texts decide): the licence goes with the font; a changed
  font must not keep the old name (Ubuntu, Bitstream Vera); a font is not sold by itself
  (Bitstream Vera).
- **The fonts are accepted for the viewer only** (`docs/DECISIONS.md` D-043, point 5). No
  engine crate and no binding may depend on `epaint_default_fonts`.
