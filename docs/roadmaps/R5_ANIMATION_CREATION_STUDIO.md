# R5 — Complete Animation and Creation Studio

Roadmap milestone R5 from [UNMAKER_FIRST_ROADMAP.md](UNMAKER_FIRST_ROADMAP.md).

**Canonical acceptance:** The user can edit frames, clips, forms, timing, origins, and anchors, and see the preview update.

## Status

| Item | State |
| --- | --- |
| Implementation | Implemented on `cursor/r5-animation-creation-studio` |
| Automated tests | Passing (core + desktop) |
| GUI framebuffer evidence | `docs/handoffs/evidence/r5-animation/` |
| Repository safety `--self-test` / `--worktree` | PASS |
| Repository safety `--history` | **FAIL** (expected under D-010: historical `maker-tools.png` finding stays visible; do not allowlist) |
| Owner acceptance | **PENDING** |
| R6 | NOT STARTED |

**R4.3:** OWNER ACCEPTED (2026-11-28 America/Chicago) — 7/7 owner manual checks  
**R5:** Implemented; owner acceptance pending  
**R5.1:** Review→Create publishing correction implemented (owner-discovered blocker). Owner acceptance still pending for R5 overall.  
**R6:** NOT STARTED

## R5.1 — Review-to-Create publishing correction

Owner acceptance testing found Approve & Save Goomba failing with:

> The project did not pass the save check. Goomba was removed and the cartridge was not stored.

**Root cause:** `publish_goomba` validated the whole project JSON with a 200_000-byte cap and a blunt `contains("sk-")` scan, then called `retire_previous` before that check. Projects with R4 embedded references exceeded 200 KB; the check rolled back the draft and could erase a previously approved Goomba. Create → Animate then had nothing to list.

**Repair (D-018):**

- Build on a draft; commit only after `publish_safety_check` passes (failed checks leave the live project unchanged).
- Size limit aligned with package scale (8_000_000 bytes).
- Credential scan requires `sk-` plus 16+ token characters (base64 `sk-` substrings are not secrets).
- Reject decoded iNES ROM blobs in assets / embedded references.
- Always create a Default `SpriteForm` via `ensure_default_forms`.
- On success, select the sprite and open Create → Animate.
- Approve button uses Design Language 2.0 capsule tones (Blue Ready / Yellow Processing / Green Saved / Red Failed) instead of flat Nesticles red.

Evidence: `docs/handoffs/evidence/r51-review-to-create/` (framebuffer / env harness; not mouse clicks).

## Existing architecture audit (KEEP / REPAIR / EXTEND / REPLACE)

| Area | Decision | Notes |
| --- | --- | --- |
| `SpriteDef` / `SpriteFrame` / `Part` | KEEP + EXTEND | Canonical frame assembly. No second sprite model. |
| `AnimSet` / `Clip` / `Playback` | KEEP + EXTEND | Clip create/rename/duplicate/delete and timing APIs completed. |
| Origins / `Anchor` on `SpriteDef` | KEEP + EXTEND | Typed setters, multi-anchor editor, visual markers. |
| Forms | EXTEND (new) | `SpriteForm` points at existing sprite + anim set. Not a second engine. |
| `AnimHistory` | EXTEND | Snapshots now include `forms`. |
| Live preview (`present` / `PoseClock`) | KEEP | Editor preview uses the same sampler as Play. |
| Assemble / Animate UnMaker UI | EXTEND | Studio layout: form, clip, timeline, preview, inspector. |
| Pixel artwork | EXTEND | Bounded pencil/eraser with copy-on-write asset stamp. |
| R4 reference workspace | KEEP | Open reference from Animate without discarding edits. |
| R4.2 ROM restore | KEEP | Offline playback; Locate ROM → Verify → Restore intact. |
| R4.3 startup chooser | KEEP | Normal launch still shows UnMake / Make. |
| Competing animation engine | REPLACE refused | One `anim.rs` graph only. |

## Data model

### `SpriteForm` (new, serde-default on `Project.forms`)

- `id`, `name`, `character_key`
- `sprite_id`, `anim_set_id` — pointers into existing collections
- `authorship`: `user_authored` | `verified_extracted` | `unresolved`
- Old projects without `forms` still open. `ensure_default_forms` synthesizes a Default form per anim set when missing.

### New / completed APIs in `anim.rs`

- Clips: `duplicate_clip`, `delete_clip`, `clip_total_ticks`, existing create/rename/ticks/reorder
- Forms: `create_form`, `rename_form`, `duplicate_form`, `delete_form`, `ensure_default_forms`
- Origins/anchors: `set_origin`, `add_anchor`, `set_anchor`, `rename_anchor`, `delete_anchor`
- Alignment: `center_frame_on_origin`
- Artwork: `stamp_frame_pixel` (copy-on-write when shared)
- Frame default ticks: `set_frame_ticks`

## Authoring workflow

1. UnMake → open a saved creation (or assemble a sprite)
2. Create → Animate
3. Select form / clip
4. Edit frames on the timeline (add / duplicate / delete / reorder / ticks)
5. Edit origin and anchors (inspector + Shift-drag / drag on preview)
6. Optional: form duplicate creates independent sprite+set copies labeled user-authored
7. Play / pause / step — preview updates immediately
8. Undo / Redo via existing `AnimHistory`
9. Save project JSON; reopen without ROM for baked frames
10. R4.2 Locate ROM path remains available when a cartridge session is needed

## Playback

- Timebase remains 60 Hz ticks. Preview speed is display-only.
- Goomba Walk must remain `Loop`; Defeat must remain `Once` unless the owner edits them.
- Synthetic fixture under `docs/handoffs/evidence/r5-animation/synth-critter.json` exercises walk loop + defeat one-shot without commercial ROM art.

## Performance

- Frame textures warm once via `anim_textures`; preview reuses `present`.
- Undo history capped at `HISTORY_LIMIT` (32).
- No full-project serialize per preview frame.
- No invented FPS numbers in this document.

## GUI testing

Framebuffer harness (`NESTICLES_PROJECT` + `NESTICLES_R1_TOUR=animate` + `NESTICLES_SHOT` + `NESTICLES_INNER`):

- 800×500, 980×600, 1100×720, 1366×768, 1920×1080, 2560×1440
- Startup chooser regression at 1366×768

Framebuffer / env harness is **not** a mouse pass. Physical 4K remains unverified on the 1920×1080 Fedora panel.

## Owner acceptance checklist

See the R5 owner handoff. Implementation complete for owner review; do not mark OWNER ACCEPTED from automated tests alone.

## Out of scope (R6+)

- Gameplay behavior graphs, physics, AI, collision engines
- New packaging / Maker distribution (R7)
- Historical Phases 10–20
- Inventing undocumented commercial animations or palettes

## Known limitations

- Onion-skin is a single previous-tick ghost, not a full multi-frame onion stack
- Pencil/eraser stamps at an explicit point from the inspector (bounded tool, not a full raster editor)
- Shot harness is not mouse-driven frame editing
- Live OpenAI not required for R5 and was not tested in this milestone
