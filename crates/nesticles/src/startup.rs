//! R4.3 workspace startup selection.
//!
//! Normal launches land on a dedicated UnMake / Make chooser. Session memory
//! (project, ROM, extract, dirty flag) is kept when returning via Choose Workspace.
//! Tour / project / style env hooks bypass the chooser so existing shot harnesses
//! and direct open paths keep working.

use crate::responsive::{LayoutMode, ResponsiveLayout};
use crate::studio::Workspace;

/// Which surface the decorated window is showing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ShellSurface {
    /// Dedicated startup chooser. Shown on every normal launch.
    #[default]
    StartupSelection,
    /// UnMaker Lab or Maker Engine is active.
    Workspace,
}

/// The two startup cards. Labels match the product copy (UnMake / Make).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StartupChoice {
    UnMake,
    Make,
}

impl StartupChoice {
    pub fn workspace(self) -> Workspace {
        match self {
            Self::UnMake => Workspace::Unmaker,
            Self::Make => Workspace::Maker,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::UnMake => "UnMake",
            Self::Make => "Make",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::UnMake => "Investigate a cartridge and reconstruct characters in UnMaker Lab.",
            Self::Make => "Build and play courses in Maker Engine.",
        }
    }
}

/// Env / harness reasons the startup chooser is skipped for this process.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectorBypass {
    /// `NESTICLES_R1_TOUR` (except the explicit `startup` value).
    Tour,
    /// `NESTICLES_PROJECT` opens a creation directly.
    ProjectEnv,
    /// `NESTICLES_STYLE_OPEN=1` opens the Maker style chooser.
    StyleOpen,
}

/// Whether a normal launch should show the chooser.
///
/// `tour_startup` is true when `NESTICLES_R1_TOUR=startup` (or empty tour that
/// still requests the chooser). Other tour values bypass.
pub fn bypass_for_launch(
    r1_tour: Option<&str>,
    project_env: bool,
    style_open: bool,
) -> Option<SelectorBypass> {
    if style_open {
        return Some(SelectorBypass::StyleOpen);
    }
    if project_env {
        return Some(SelectorBypass::ProjectEnv);
    }
    if let Some(tour) = r1_tour {
        let trimmed = tour.trim();
        if !trimmed.is_empty() && trimmed != "startup" {
            return Some(SelectorBypass::Tour);
        }
    }
    None
}

/// Initial shell surface for this process.
pub fn initial_shell_surface(bypass: Option<SelectorBypass>) -> ShellSurface {
    match bypass {
        Some(_) => ShellSurface::Workspace,
        None => ShellSurface::StartupSelection,
    }
}

/// Enter a workspace from the startup chooser. Does not load a ROM or sample.
pub fn enter_from_startup(choice: StartupChoice) -> (ShellSurface, Workspace) {
    (ShellSurface::Workspace, choice.workspace())
}

/// Return to the chooser without discarding session memory.
pub fn return_to_startup_selection() -> ShellSurface {
    ShellSurface::StartupSelection
}

/// True when startup cards should sit side-by-side.
///
/// Uses usable width in egui points. Narrow clients stack; short clients still
/// stack when the pair would clip.
pub fn startup_cards_side_by_side(layout: ResponsiveLayout) -> bool {
    // Need room for two cards + gap + margins. Compact / short densified layouts stack.
    if matches!(layout.density(), LayoutMode::Compact) {
        return false;
    }
    layout.width >= 980.0 && layout.height >= 560.0
}

/// Minimum card size so text and marks stay usable.
pub fn startup_card_min_size(layout: ResponsiveLayout) -> [f32; 2] {
    match layout.density() {
        // Short enough that two stacked cards + heading fit an 800×500 client
        // without clipping; ScrollArea still covers even shorter heights.
        LayoutMode::Compact => [260.0, 132.0],
        LayoutMode::Medium => [300.0, 180.0],
        LayoutMode::Standard | LayoutMode::Expanded => [340.0, 220.0],
    }
}

/// Preferred card size for the current viewport (never below the minimum).
pub fn startup_card_size(layout: ResponsiveLayout, side_by_side: bool) -> [f32; 2] {
    let min = startup_card_min_size(layout);
    if side_by_side {
        let gap = 24.0;
        let margin = 48.0;
        let width = ((layout.width - margin - gap) * 0.5).clamp(min[0], 420.0);
        let height = (layout.height * 0.42).clamp(min[1], 280.0);
        [width, height]
    } else {
        let width = (layout.width - 40.0).clamp(min[0], 520.0);
        // Fit both stacked cards in the usable height when possible.
        let heading = 90.0;
        let gap = 12.0;
        let usable = (layout.height - 100.0 - heading - gap).max(min[1] * 2.0 + gap);
        let height = ((usable - gap) * 0.5).clamp(min[1], min[1] + 40.0);
        [width, height]
    }
}

/// Whether the startup body should scroll (short client or stacked cards taller than view).
pub fn startup_needs_scroll(layout: ResponsiveLayout, side_by_side: bool) -> bool {
    let card = startup_card_size(layout, side_by_side);
    let chrome = 120.0;
    let body = if side_by_side {
        chrome + card[1] + 40.0
    } else {
        chrome + card[1] * 2.0 + 48.0
    };
    body > layout.height
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::responsive::ResponsiveLayout;

    #[test]
    fn normal_launch_shows_startup_selection() {
        assert_eq!(
            initial_shell_surface(bypass_for_launch(None, false, false)),
            ShellSurface::StartupSelection
        );
        assert_eq!(
            initial_shell_surface(bypass_for_launch(Some("startup"), false, false)),
            ShellSurface::StartupSelection
        );
    }

    #[test]
    fn tour_project_and_style_bypass_selector() {
        assert_eq!(
            bypass_for_launch(Some("home"), false, false),
            Some(SelectorBypass::Tour)
        );
        assert_eq!(
            bypass_for_launch(Some("maker"), false, false),
            Some(SelectorBypass::Tour)
        );
        assert_eq!(
            bypass_for_launch(None, true, false),
            Some(SelectorBypass::ProjectEnv)
        );
        assert_eq!(
            bypass_for_launch(None, false, true),
            Some(SelectorBypass::StyleOpen)
        );
        assert_eq!(
            initial_shell_surface(bypass_for_launch(Some("home"), false, false)),
            ShellSurface::Workspace
        );
    }

    #[test]
    fn unmake_and_make_enter_correct_workspaces() {
        assert_eq!(
            enter_from_startup(StartupChoice::UnMake),
            (ShellSurface::Workspace, Workspace::Unmaker)
        );
        assert_eq!(
            enter_from_startup(StartupChoice::Make),
            (ShellSurface::Workspace, Workspace::Maker)
        );
    }

    #[test]
    fn choose_workspace_returns_to_selector() {
        assert_eq!(
            return_to_startup_selection(),
            ShellSurface::StartupSelection
        );
    }

    #[test]
    fn session_return_does_not_require_discard() {
        // Returning to the chooser is a view change only. Dirty work stays.
        let surface = return_to_startup_selection();
        assert_eq!(surface, ShellSurface::StartupSelection);
        // Re-entering UnMake keeps the same Workspace target as before.
        let (_, workspace) = enter_from_startup(StartupChoice::UnMake);
        assert_eq!(workspace, Workspace::Unmaker);
    }

    #[test]
    fn wide_layouts_place_cards_side_by_side() {
        let wide = ResponsiveLayout::from_points(1366.0, 768.0, 1.0);
        assert!(startup_cards_side_by_side(wide));
        let desktop = ResponsiveLayout::from_points(1920.0, 1080.0, 1.0);
        assert!(startup_cards_side_by_side(desktop));
        let large = ResponsiveLayout::from_points(2560.0, 1440.0, 1.0);
        assert!(startup_cards_side_by_side(large));
    }

    #[test]
    fn narrow_or_short_layouts_stack_cards() {
        let compact = ResponsiveLayout::from_points(800.0, 500.0, 1.0);
        assert!(!startup_cards_side_by_side(compact));
        let restored = ResponsiveLayout::from_points(980.0, 600.0, 1.0);
        // 980 wide but short densifies Medium→Compact, so stack.
        assert!(!startup_cards_side_by_side(restored));
        // Height above SHORT_CLIENT_H keeps Medium density → side-by-side.
        let medium_tall = ResponsiveLayout::from_points(980.0, 760.0, 1.0);
        assert!(startup_cards_side_by_side(medium_tall));
    }

    #[test]
    fn card_sizes_never_fall_below_minimum() {
        for &(w, h) in &[
            (800.0, 500.0),
            (980.0, 600.0),
            (1366.0, 768.0),
            (1920.0, 1080.0),
            (2560.0, 1440.0),
        ] {
            let layout = ResponsiveLayout::from_points(w, h, 1.0);
            let side = startup_cards_side_by_side(layout);
            let size = startup_card_size(layout, side);
            let min = startup_card_min_size(layout);
            assert!(size[0] + 0.1 >= min[0], "{w}x{h} width");
            assert!(size[1] + 0.1 >= min[1], "{w}x{h} height");
        }
    }

    #[test]
    fn short_stacked_startup_requests_scroll() {
        // 800×500 is the compact floor — both stacked cards should fit without scroll.
        let compact_floor = ResponsiveLayout::from_points(800.0, 500.0, 1.0);
        assert!(!startup_cards_side_by_side(compact_floor));
        assert!(!startup_needs_scroll(compact_floor, false));
        // Below the floor (or with the session banner), scroll remains available.
        let very_short = ResponsiveLayout::from_points(800.0, 400.0, 1.0);
        assert!(startup_needs_scroll(very_short, false));
        let tall = ResponsiveLayout::from_points(1920.0, 1080.0, 1.0);
        assert!(!startup_needs_scroll(
            tall,
            startup_cards_side_by_side(tall)
        ));
    }

    #[test]
    fn shot_harness_is_not_a_production_deep_link() {
        // Documented bypass only — no new CLI flags invented for end users.
        assert!(bypass_for_launch(Some("compare"), false, false).is_some());
        assert!(bypass_for_launch(None, false, false).is_none());
    }
}
