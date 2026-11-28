# Current project state

Updated **2026-11-28** (America/Chicago) on the Fedora laptop (hostname `g`, user `g`) after **R5** Complete Animation & Creation Studio. **R4.3 is OWNER ACCEPTED** (2026-11-28, 7/7 checks). Product work for R5 is on `cursor/r5-animation-creation-studio`, stacked on `cursor/r43-workspace-startup`.

## Branch and commit

- Repository: https://github.com/UltraMagnus69r/NES_Plus
- Sole Fedora checkout: `/home/g/Desktop/NES_Plus`
- Working branch: `cursor/r5-animation-creation-studio` (confirm tip after push; D-010 restored — no maker-tools allowlist)
- Base tip: `cursor/r43-workspace-startup` @ `7fb794ce8de03314daa4a061438165198a5cc4d9` — PR [#29](https://github.com/UltraMagnus69r/NES_Plus/pull/29)
- Parent R4 tip: `cursor/r4-reference-intelligence` @ `6a0cdb0e1255ad6cd07e339c79f08d7009e9c69a` — PR [#28](https://github.com/UltraMagnus69r/NES_Plus/pull/28)
- Parent R3.1.1 tip: `cursor/r31-responsive-ui-9ff8` @ `f98ee87e5dcfdee0d6dd7839fa541caac47a2458` — PR [#27](https://github.com/UltraMagnus69r/NES_Plus/pull/27)
- Continuity / policy PR: [#25](https://github.com/UltraMagnus69r/NES_Plus/pull/25) @ `4a2bb3c` remains open
- New Fedora laptop load steps: [NEW_FEDORA_LAPTOP.md](NEW_FEDORA_LAPTOP.md)
- `main` is not the working branch

## Milestones

| Milestone | Status |
| --- | --- |
| R2 / R2.3 | Owner-accepted (2026-11-18) |
| R3 | **Owner-accepted 2026-11-24** |
| R3.1.1 | Owner-approved for progression into R4 (2026-11-28) |
| R4 / R4.1 / R4.2 | **OWNER ACCEPTED 2026-11-28** (America/Chicago). Live OpenAI, physical 4K, exhaustive formats unverified. |
| R4.3 | **OWNER ACCEPTED 2026-11-28** (America/Chicago) — 7/7 owner manual checks. |
| R5 | **Implemented** — frames/clips/forms/timing/origins/anchors + live preview. Owner acceptance pending. |
| R6+ | Not authorized. Not started. |

## R5 (this session)

- Extended `SpriteDef` / `AnimSet` with `SpriteForm`, clip duplicate/delete, origin/anchor APIs, alignment, COW pixel stamp
- UnMaker Create → Animate studio: form selector, clip selector, timeline, preview markers, inspector, undo
- Preserved Walk loop / Defeat one-shot semantics; offline playback; R4.2 Locate ROM flow; R4.3 startup
- Evidence: `docs/handoffs/evidence/r5-animation/`
- Roadmap: `docs/roadmaps/R5_ANIMATION_CREATION_STUDIO.md`
- Decision: D-017
- Owner `creations/goomba.json` not mutated
- **D-010 honored:** temporary `KNOWN_LARGE` exception for historical `maker-tools.png` was reverted. Functional R5 tests PASS; `repository_safety.py --history` still FAIL (visible finding preferred over conceal)

Preserved: Design Language 2.0 / R6.1, R2–R4.3 behavior, no R6, no ROM/secrets commits.

## Environment

- Fedora Linux 44 KDE Plasma, user `g`, path `/home/g/Desktop/NES_Plus`, Wayland
- Panel: 1920×1080 @ scale 1
- Godot `4.7.2` on PATH via managed install
- Rust 1.99.1

## Next priority

Owner conducts **R5 acceptance**. Do not start R6. Do not merge unfinished stacked PRs to `main`.

## Acceptance

- R3: owner-accepted (2026-11-24).
- R3.1.1: owner-approved for progression.
- R4 / R4.1 / R4.2: **owner-accepted 2026-11-28**.
- R4.3: **owner-accepted 2026-11-28** (7/7).
- R5: **PENDING**.
