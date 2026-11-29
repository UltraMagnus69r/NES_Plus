# R4.3 — Workspace Startup Selection

Presentation / shell milestone stacked on accepted R4 (including R4.1 / R4.2). Not roadmap R5.

**Canonical acceptance:** Every normal Nesticles launch shows a dedicated UnMake / Make chooser. Choose Workspace returns to that chooser without restarting the process or discarding in-memory session state.

## Status

| Item | State |
| --- | --- |
| Implementation | Implemented on `cursor/r43-workspace-startup` |
| Automated tests | Passing (core 195; nesticles 78 + 1 ignored) |
| GUI framebuffer evidence | `docs/handoffs/evidence/r43-workspace-startup/` |
| Owner acceptance | **PENDING** |
| R5 | See `R5_ANIMATION_CREATION_STUDIO.md` — separate milestone |

**R4:** OWNER ACCEPTED (2026-11-28 America/Chicago) — includes R4.1 / R4.2 after nine acceptance checks; live OpenAI, physical 4K, and exhaustive formats remain unverified  
**R4.3:** IMPLEMENTED — owner acceptance pending  
**R4.3:** OWNER ACCEPTED (2026-11-28 America/Chicago, 7/7 checks)  
**R5:** Authorized separately — see `R5_ANIMATION_CREATION_STUDIO.md`

## Product

Normal launch → **What would you like to do?** with two cards:

1. **UnMake** → UnMaker Lab Home (egg identity, yellow accents). No auto ROM or project load.
2. **Make** → Maker Engine empty editor (castle identity). No sample course.

Same decorated native window. Design Language 2.0 / R6.1 chrome. Reuses existing egg/castle art only.

Menu → **Choose Workspace** returns to the chooser. Session memory (project, ROM, extract, dirty flag) is preserved. Workspace chips still flip UnMaker ↔ Maker once inside a workspace (R4.2 behavior).

## Routing

`ShellSurface::{StartupSelection, Workspace}` in `crates/nesticles/src/startup.rs`.

Bypasses (documented; not production deep links):

| Env | Behavior |
| --- | --- |
| `NESTICLES_R1_TOUR` (except `startup`) | Enter Workspace; existing tour applies |
| `NESTICLES_PROJECT` | Open creation; enter Workspace |
| `NESTICLES_STYLE_OPEN=1` | Maker style chooser; enter Workspace |
| `NESTICLES_R1_TOUR=startup` | Show chooser (shot harness) |
| `NESTICLES_THEN_CHOOSE_WORKSPACE=1` | After tour/hooks, return to chooser in-process |

Shot harness variables are not end-user CLI.

## Responsive

Side-by-side when wide enough and not densified Compact; stack when narrow/short. ScrollArea when the stacked body exceeds height. Tested framebuffer sizes: 800×500, 980×600, 1366×768, 1920×1080, 2560×1440 (logical `NESTICLES_INNER`). Physical 4K unverified on this panel.

## Evidence

`docs/handoffs/evidence/r43-workspace-startup/` — selector sizes, UnMake Home, Maker empty editor, Choose Workspace round-trip (session banner).
