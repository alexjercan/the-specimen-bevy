# Shipped asset sources

## UI input prompts

The 97 PNGs in `assets/ui/input-prompts/` are unchanged copies of every
individual keyboard and mouse glyph in the Alt style of JulioCacko's FREE Input
Prompts Pack v1.4. They were copied on 2026-10-08 from the Nova Protocol
checkout (`assets/input-prompts/keyboard/Alt/`, checkout commit `b0152d27`;
Nova commit `0521b4af1` added the set). The pack's combined sprite sheet
(`T_Keyboard_Mouse_Key_Alt_Sprite.png` and `.svg`), its other styles, and its
gamepad sets were not copied. Copying the full keyboard and mouse Alt set was
an Automode scope decision, not a direct personal selection.

Original source: https://juliocacko.itch.io/free-input-prompts . Nova
Protocol's `credits/CREDITS.md` records the pack as CC0 1.0 Universal; the
license text is in `credits/licenses/FREE-Input-Prompts_CC0-1.0.md`. Source
and license are taken from Nova's records and were not independently verified
against the upstream page for this copy. `UiAssets::key_glyphs` in
`crates/assets/src/lib.rs` preloads the 76 keyboard glyphs that its
`KEY_GLYPHS` table maps. The mouse glyphs and spare alternates ship unused.

The UI font source and its required license notice are recorded in
`credits/CREDITS.md`. Recorded footstep and door source credits are there too;
see `art/sounds/README.md` for source hashes and edits.

## Human Deer monster

`assets/monster/human_deer_animated.glb` is a byte-identical copy of the
project-animated output at `art/visuals/generated/monster/human_deer_animated.glb`.
Its original rig and artwork came from ceeleste's Sketchfab "The Human Deer"
(https://sketchfab.com/3d-models/the-human-deer-7644694337404bb18eb68e6b637740a1).
The original glTF and bundled license are retained at
`art/visuals/sources/sketchfab/the_human_deer/`; the bundled credit notice is
also copied to `credits/licenses/The-Human-Deer-source-license.txt`. The bundled
files state CC-BY-4.0; these rights/provenance claims are not independently
verified. Changes add the project-authored WALK, CHASE and ATTACK animations
alongside the retained source animation. The exact required credit is in
`credits/CREDITS.md`; generation and checksums are documented at
`art/visuals/generated/monster/README.md`.

## Facility modular kit

The 51 GLBs and manifest under `assets/facility/modules/` are copies of the
project-authored generator output under `art/visuals/generated/modules/`.
`scripts/promote-facility-modules.sh` checks and copies these files. The manifest
records each GLB hash. Regenerate source files with
`scripts/generate-facility.sh` before promoting a revised kit.

Five GLBs (`floor_tile`, `floor_tile_marked`, `wall`, `wall_conduit`,
`wall_doorway`) embed the following third-party textures:

- Item: Poly Haven `concrete_floor_worn_001` (1K JPEG diffuse, OpenGL normal,
  and ARM maps).
- Authors: Dimitrios Savva (photography), Rico Cilliers (processing).
- Source: https://polyhaven.com/a/concrete_floor_worn_001
- License: CC0 1.0 Universal, https://polyhaven.com/license ; text at
  `credits/licenses/CC0-1.0.txt`. Attribution is not required.
- Changes: no changes to the JPEG bytes; embedded in project-authored GLBs.
- Per-file source URLs and SHA-256: `art/visuals/sources/polyhaven/concrete_floor_worn_001/SOURCE.md`.

The Quaternius Modular Sci-Fi MegaKit was a visual reference only. No
Quaternius geometry, textures or UVs were shipped. See
`art/visuals/PROVENANCE.md` for the reference history.

## Halloween decoration kit

The 3 GLBs and manifest under `assets/halloween/` are copies of the
project-authored generator output under `art/visuals/generated/halloween/`.
`scripts/promote-halloween-modules.sh` checks and copies these files. The
manifest records each GLB hash. Regenerate source files with
`scripts/generate-halloween.sh` before promoting a revised kit. All materials
are plain colored Principled BSDF shaders with no embedded textures.

## Christmas decoration kit

The 24 GLBs and manifest under `assets/christmas/` are copies of the
project-authored generator output under `art/visuals/generated/christmas/`.
`scripts/generate-christmas.sh` runs `scripts/generate_christmas.py` in
Blender. `scripts/promote-christmas-modules.sh` checks and copies the files.
The manifest records each GLB hash. All materials are plain colored
Principled BSDF shaders with no embedded textures. Only the `christmas`
feature loads them. The gingerbread body is a single boolean-unioned mesh,
and the opened-present lid uses a non-overlapping ribbon cross separated
from both lid faces to prevent z-fighting.

## Broken glass crunch

`assets/sounds/glass/glass-hit-martinimeniscus.ogg` is an unchanged copy of
the Freesound low-quality preview of "Glass hit" by martinimeniscus,
https://freesound.org/people/martinimeniscus/sounds/164462/ . The item page
displays CC0 1.0; authorship and recording rights are not independently
verified. SHA-256
`282db0a7368e76ceb5ec1213eb5c2598d0a10285d0a3ba10deb1498faebdade2`, the same
as the source in `art/sounds/sources/freesound/christmas/ornament/`.
`scripts/promote-glass-sound.sh` checks the hash and copies it. The download
record is in `art/sounds/sources/freesound/christmas/README.md`. The
`gameplay::glass` feature plays it when the player steps on broken glass, in
every build.

## Christmas sounds

The two files under `assets/sounds/christmas/` come from
`scripts/promote-christmas-sounds.sh`. Only the `christmas` feature loads
them.

- `bell-ding.ogg`: project-authored synthesis.
  `scripts/generate_christmas_sounds.py` renders
  `art/sounds/generated/candidates/christmas/hand-bell/small-bell-ding.wav`;
  the promote script encodes it to Vorbis with `ffmpeg` (SHA-256
  `a1a2dbb5b1bacef5526eb039868b0e1123f00472961580caad0d50041f7a0a5f`).
- `silent-night.ogg`: project-authored synthesis of the melody of "Silent
  Night" (Franz Xaver Gruber, 1818, public domain) as a detuned music box,
  rendered from
  `art/sounds/generated/candidates/christmas/music-box/silent-night-detuned.wav`
  and encoded the same way (SHA-256
  `2258d96104d6d72c58919cc59336bb811ab801c2b11f05fccb17ccbf23018b0f`).

## Main menu ambient music

`assets/audio/menu/ambient-loop.ogg` is a project-authored synthesis.
`scripts/generate-menu-music.py` renders a 16 s dark drone loop (harmonic
sine partials over a filtered noise bed) to
`art/audio/generated/menu/ambient-loop.wav`, encodes it to
`art/audio/generated/menu/ambient-loop.ogg` with `ffmpeg`, and promotes a
byte-identical copy to `assets/audio/menu/ambient-loop.ogg`
(SHA-256 `aeba54849510a7dd8fc0490a9d3de13183d54bb1d78a531aed3660be3548dbd4`).
Rerun the script to regenerate and repromote after an edit.

- Source: none; original project-authored synthesis, not derived from an
  external recording or library.
- Author: project-authored (generated by `scripts/generate-menu-music.py`).
- License: project-owned; no third-party license applies.
- Changes: synthesized to WAV, encoded to OGG Vorbis with `ffmpeg`.
- Required credit: none.
