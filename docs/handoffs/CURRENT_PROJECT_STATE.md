# Current project state

Updated **2026-11-28** (America/Chicago) on the Fedora laptop (hostname `g`, user `g`) after **R4.3** Workspace Startup Selection. **R4 (including R4.1 / R4.2) is OWNER ACCEPTED** as of 2026-11-28. Product work for R4.3 is on `cursor/r43-workspace-startup`, stacked on `cursor/r4-reference-intelligence`.

## Branch and commit

- Repository: https://github.com/UltraMagnus69r/NES_Plus
- Sole Fedora checkout: `/home/g/Desktop/NES_Plus`
- Working branch: `cursor/r43-workspace-startup` (confirm live tip with `git rev-parse` / session-start after push)
- Base tip: `cursor/r4-reference-intelligence` @ `6a0cdb0e1255ad6cd07e339c79f08d7009e9c69a` — PR [#28](https://github.com/UltraMagnus69r/NES_Plus/pull/28)
- Parent R3.1.1 tip: `cursor/r31-responsive-ui-9ff8` @ `f98ee87e5dcfdee0d6dd7839fa541caac47a2458` — PR [#27](https://github.com/UltraMagnus69r/NES_Plus/pull/27)
- Parent R3 Slice 3: `cursor/r3-slice3-issue-suggestions-9ff8` @ `c64f118ea5f1c14ed9faad5f6f289b1c52405684` — PR [#26](https://github.com/UltraMagnus69r/NES_Plus/pull/26)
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
| R4.3 | **Implemented** — UnMake / Make startup chooser + Choose Workspace. Owner acceptance pending. |
| R5+ | Not authorized. Not started. |

## R4.3 (this session)

- `ShellSurface::{StartupSelection, Workspace}` with UnMake / Make cards on normal launch
- Menu → **Choose Workspace** returns without discarding session memory
- Tour / `NESTICLES_PROJECT` / style-open bypass documented; shot harness is not a production deep link
- Evidence: `docs/handoffs/evidence/r43-workspace-startup/`
- Roadmap: `docs/roadmaps/R4_3_WORKSPACE_STARTUP.md`
- Decision: D-016

Preserved: Design Language 2.0 / R6.1, R2–R4.2 behavior, no R5, no ROM/secrets commits.

## Environment

- Fedora Linux 44 KDE Plasma, user `g`, path `/home/g/Desktop/NES_Plus`, Wayland
- Panel: 1920×1080 @ scale 1
- Godot `4.7.2` on PATH via managed install

## Next priority

Owner conducts **R4.3 acceptance**. Do not start R5. Do not merge unfinished stacked PRs to `main`.

## Acceptance

- R3: owner-accepted (2026-11-24).
- R3.1.1: owner-approved for progression.
- R4 / R4.1 / R4.2: **owner-accepted 2026-11-28**.
- R4.3: **PENDING**.
