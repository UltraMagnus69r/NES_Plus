# Current project state

Updated **2026-11-28** (America/Chicago) on the Fedora laptop (hostname `g`, user `g`) after **R4.2** reference import performance + cartridge session restoration. Product work is on `cursor/r4-reference-intelligence`, stacked on `cursor/r31-responsive-ui-9ff8`.

## Branch and commit

- Repository: https://github.com/UltraMagnus69r/NES_Plus
- Sole Fedora checkout: `/home/g/Desktop/NES_Plus`
- Working branch: `cursor/r4-reference-intelligence` (confirm live tip with `git rev-parse` / session-start after push)
- PR: https://github.com/UltraMagnus69r/NES_Plus/pull/28
- Parent R3.1.1 tip: `cursor/r31-responsive-ui-9ff8` @ `f98ee87e5dcfdee0d6dd7839fa541caac47a2458` — PR [#27](https://github.com/UltraMagnus69r/NES_Plus/pull/27)
- Parent R3 Slice 3: `cursor/r3-slice3-issue-suggestions-9ff8` @ `c64f118ea5f1c14ed9faad5f6f289b1c52405684` — PR [#26](https://github.com/UltraMagnus69r/NES_Plus/pull/26)
- Continuity / policy PR: [#25](https://github.com/UltraMagnus69r/NES_Plus/pull/25) @ `4a2bb3c` remains open
- New Fedora laptop load steps: [NEW_FEDORA_LAPTOP.md](NEW_FEDORA_LAPTOP.md)
- `main` is not the working branch

## Milestones

| Milestone | Status |
| --- | --- |
| R2 / R2.3 | Owner-accepted (2026-11-18) |
| R3 | **Owner-accepted 2026-11-24** — intelligent issue resolution / Slice 3 suggestions. |
| R3.1 | Implemented; **visual acceptance failed** (clipping / overflow / weak reflow). |
| R3.1.1 | **Correction implemented.** **Owner-approved for progression** into R4 (2026-11-28). Does not invent mouse/4K evidence. |
| R4 | **Implemented.** **Owner acceptance failed** on reference zoom + Save→Open restore; R4.1 corrected those. |
| R4.1 | **Correction implemented** — independent zoom + durable Open a Saved Creation restore. |
| R4.2 | **Correction implemented** — reference import performance + Open JSON → Locate ROM → Verify → Restore. Owner re-acceptance pending. |
| R5+ | Not authorized. |

## R4.2 correction (this session)

Root causes (measured):

1. After embedding a large reference, `project_stamp` re-serialized full base64 into JSON about every 400 ms (dirty poll). A ~156 KB 1536×1024 sheet made each stamp ~50 ms in a comparable Python probe; the UI felt frozen.
2. `load_reference_rgba` base64-decoded and re-decoded the image every frame (and again for intelligence notes). A 1536×1024 decode measured ~83 ms once in Rust — fatal at frame rate.

Fixes:

- `content_sha256` on associations; decode-once RGBA + texture caches; background local import with busy state
- `project_content_stamp` swaps heavy base64 for digests/lengths via `String::take` (O(1)) before serialize — ~0.07 ms/stamp for the same 1536 sheet
- Full-fidelity decode (no forced 1024 thumbnail); GPU zoom for magnification
- `Project.cartridge_source` + Locate Original Cartridge dialog; verify by payload/file SHA-256; offline **ROM not loaded** path; restore investigation without overwriting saved assets

Evidence: `docs/handoffs/evidence/r42-perf-rom/`. Owner `creations/goomba.json` was **not** mutated (SHA unchanged).

Preserved: Design Language 2.0 / R6.1 chrome, R3 decisions, Maker behavior, no R5, no ROM commit.

## Environment

- Fedora Linux 44 KDE Plasma, user `g`, path `/home/g/Desktop/NES_Plus`, Wayland
- Panel: 1920×1080 @ scale 1
- Godot `4.7.2` on PATH via managed install
- Owner SMB1 dump used only when needed for live tour (not committed)

## Next priority

Owner conducts **R4 / R4.1 / R4.2 acceptance**. Do not start R5. Do not merge unfinished stacked PRs to `main`.

## Acceptance

- R3: owner-accepted (2026-11-24).
- R3.1.1: owner-approved for progression (not a claim of mouse/4K re-verification).
- R4: **owner acceptance failed**; R4.1 + R4.2 corrections ready for re-acceptance.
