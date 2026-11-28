//! Startup selection surface drawing and NestApp routing helpers for R4.3.

use super::NestApp;
use crate::design;
use crate::responsive::ResponsiveLayout;
use crate::startup::{
    bypass_for_launch, enter_from_startup, initial_shell_surface, return_to_startup_selection,
    startup_card_size, startup_cards_side_by_side, startup_needs_scroll, StartupChoice,
};
use crate::studio::{self, UnmakerView};
use super::unmaker::Stage;
use eframe::egui::{self, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, Vec2};

impl NestApp {
    /// Apply launch bypasses and optional harness return-to-chooser.
    pub(crate) fn apply_startup_routing(&mut self) {
        let tour = std::env::var("NESTICLES_R1_TOUR").ok();
        let project_env = std::env::var("NESTICLES_PROJECT").is_ok();
        let style_open = std::env::var("NESTICLES_STYLE_OPEN").ok().as_deref() == Some("1");
        let bypass = bypass_for_launch(tour.as_deref(), project_env, style_open);
        self.shell_surface = initial_shell_surface(bypass);

        // Shot / demo harness: after a tour (or default workspace), return to the
        // chooser in-process to prove Choose Workspace without discarding memory.
        if std::env::var("NESTICLES_THEN_CHOOSE_WORKSPACE")
            .ok()
            .as_deref()
            == Some("1")
        {
            self.choose_workspace();
        }
    }

    /// Open UnMaker Lab Home from the startup chooser. No auto ROM or project load.
    pub(crate) fn choose_unmake(&mut self) {
        let (surface, workspace) = enter_from_startup(StartupChoice::UnMake);
        self.shell_surface = surface;
        self.workspace = workspace;
        self.startup_return_notice = false;
        self.unmaker = UnmakerView::Home;
        self.studio.state.stage = Stage::Home;
        self.studio.state.show_manual = false;
        self.studio.state.tool = None;
        self.drawer_open = false;
        self.app_menu = false;
        self.status = "UnMaker Lab. Choose how to begin — nothing was loaded automatically.".into();
    }

    /// Open Maker Engine empty editor from the startup chooser. No sample course.
    pub(crate) fn choose_make(&mut self) {
        let (surface, workspace) = enter_from_startup(StartupChoice::Make);
        self.shell_surface = surface;
        self.workspace = workspace;
        self.startup_return_notice = false;
        if self.tab == super::Tab::Play {
            self.stop_music();
            self.tab = super::Tab::Courses;
        } else if !matches!(
            self.tab,
            super::Tab::Courses | super::Tab::Library | super::Tab::Overworld
        ) {
            self.tab = super::Tab::Courses;
        }
        self.drawer_open = false;
        self.app_menu = false;
        self.status =
            "Maker Engine. The course is empty until you place parts — no sample was loaded.".into();
    }

    /// Return to the startup chooser without restarting or discarding session memory.
    pub(crate) fn choose_workspace(&mut self) {
        if self.tab == super::Tab::Play {
            self.stop_music();
            self.tab = super::Tab::Courses;
        }
        self.shell_surface = return_to_startup_selection();
        self.startup_return_notice = true;
        self.drawer_open = false;
        self.app_menu = false;
        self.style_chooser_open = false;
        self.status =
            "Choose UnMake or Make. Your session stays in memory until you Exit or start something new."
                .into();
    }

    pub(crate) fn has_session_memory(&self) -> bool {
        self.startup_return_notice
            || self.dirty
            || self.rom.is_some()
            || self.extract.session.is_some()
            || self.extract.job.is_some()
            || !self.project.sprites.is_empty()
            || !self.project.assets.is_empty()
            || !self.project.levels.is_empty()
            || self.project_path.is_some()
            || self.rom_offline
    }

    pub(crate) fn startup_shell(&mut self, ctx: &egui::Context) {
        ctx.set_visuals(studio::unmaker_visuals());
        self.startup_top_bar(ctx);
        let layout = ResponsiveLayout::from_context(ctx);
        let side_by_side = startup_cards_side_by_side(layout);
        let needs_scroll = startup_needs_scroll(layout, side_by_side);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(studio::unmaker_mist())
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| {
                if needs_scroll {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.startup_body(ui, layout, side_by_side);
                        });
                } else {
                    self.startup_body(ui, layout, side_by_side);
                }
            });
    }

    fn startup_top_bar(&mut self, ctx: &egui::Context) {
        let layout = ResponsiveLayout::from_context(ctx);
        let bar_h = match layout.density() {
            crate::responsive::LayoutMode::Compact => 68.0,
            crate::responsive::LayoutMode::Medium => 76.0,
            _ => studio::BAR_H,
        };
        let action_w = layout.shell_action_button_width();
        let action_h = match layout.density() {
            crate::responsive::LayoutMode::Compact => 40.0,
            _ => 46.0,
        };
        egui::TopBottomPanel::top("startup-shell")
            .exact_height(bar_h)
            .frame(
                egui::Frame::NONE
                    .fill(Color32::from_rgb(224, 236, 255))
                    .inner_margin(egui::Margin::symmetric(
                        if matches!(layout.density(), crate::responsive::LayoutMode::Compact) {
                            8
                        } else {
                            12
                        },
                        6,
                    ))
                    .stroke(Stroke::new(1.0_f32, studio::unmaker_line())),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    self.brand_mark(ui, layout);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Workspace")
                            .size(if matches!(
                                layout.density(),
                                crate::responsive::LayoutMode::Compact
                            ) {
                                14.0
                            } else {
                                16.0
                            })
                            .color(studio::caption()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if design::capsule_button(
                            ui,
                            "Exit",
                            None,
                            action_w,
                            action_h,
                            design::CapsuleTone::Red,
                        )
                        .clicked()
                        {
                            self.request_exit(ctx);
                        }
                        if design::capsule_button(
                            ui,
                            "Menu",
                            None,
                            action_w,
                            action_h,
                            design::CapsuleTone::White,
                        )
                        .clicked()
                        {
                            self.app_menu = !self.app_menu;
                        }
                    });
                });
            });
    }

    fn startup_body(&mut self, ui: &mut egui::Ui, layout: ResponsiveLayout, side_by_side: bool) {
        ui.vertical_centered(|ui| {
            ui.add_space(if matches!(
                layout.density(),
                crate::responsive::LayoutMode::Compact
            ) {
                8.0
            } else {
                18.0
            });
            ui.label(
                RichText::new("What would you like to do?")
                    .size(if matches!(
                        layout.density(),
                        crate::responsive::LayoutMode::Compact
                    ) {
                        24.0
                    } else {
                        30.0
                    })
                    .strong()
                    .color(studio::unmaker_ink()),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("UnMake investigates. Make builds. Same Nesticles window.")
                    .size(14.0)
                    .color(studio::caption()),
            );
            if self.has_session_memory() {
                ui.add_space(8.0);
                egui::Frame::NONE
                    .fill(Color32::from_rgb(255, 249, 220))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .stroke(Stroke::new(1.0_f32, studio::accent_yellow()))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(
                                "Session kept in memory — choosing a workspace returns to your work.",
                            )
                            .size(13.0)
                            .color(Color32::from_rgb(110, 80, 20)),
                        );
                    });
            }
            ui.add_space(16.0);

            let card = startup_card_size(layout, side_by_side);
            if side_by_side {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.0;
                    if self
                        .startup_choice_card(ui, StartupChoice::UnMake, card)
                        .clicked()
                    {
                        self.choose_unmake();
                    }
                    if self
                        .startup_choice_card(ui, StartupChoice::Make, card)
                        .clicked()
                    {
                        self.choose_make();
                    }
                });
            } else {
                if self
                    .startup_choice_card(ui, StartupChoice::UnMake, card)
                    .clicked()
                {
                    self.choose_unmake();
                }
                ui.add_space(12.0);
                if self
                    .startup_choice_card(ui, StartupChoice::Make, card)
                    .clicked()
                {
                    self.choose_make();
                }
            }
        });
    }

    fn startup_choice_card(
        &self,
        ui: &mut egui::Ui,
        choice: StartupChoice,
        size: [f32; 2],
    ) -> egui::Response {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(size[0], size[1]), Sense::click());
        let unmake = matches!(choice, StartupChoice::UnMake);
        let fill = if response.hovered() {
            if unmake {
                Color32::from_rgb(255, 248, 210)
            } else {
                Color32::from_rgb(255, 240, 224)
            }
        } else {
            studio::unmaker_paper()
        };
        let accent = if unmake {
            studio::accent_yellow()
        } else {
            Color32::from_rgb(222, 130, 47)
        };
        design::glossy_surface(ui.painter(), rect, fill, response.hovered());
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(18),
            Stroke::new(2.0_f32, accent),
            egui::StrokeKind::Inside,
        );

        let compact = rect.height() < 160.0;
        let mark_y = if compact { 36.0 } else { 56.0 };
        let mark_size = if compact { 44.0 } else { 64.0 };
        let title_y = if compact { 72.0 } else { 108.0 };
        let title_size = if compact { 22.0 } else { 26.0 };
        let subtitle_y = if compact { 92.0 } else { 128.0 };
        let mark = Rect::from_center_size(
            rect.min + Vec2::new(rect.width() * 0.5, mark_y),
            Vec2::splat(mark_size),
        );
        if unmake {
            if !self.ui_assets.paint(ui.painter(), "icons/egg-logo", mark) {
                design::paint_egg(ui.painter(), mark);
            }
        } else {
            design::paint_castle(ui.painter(), mark);
        }

        ui.painter().text(
            rect.min + Vec2::new(rect.width() * 0.5, title_y),
            egui::Align2::CENTER_CENTER,
            choice.title(),
            FontId::proportional(title_size),
            studio::unmaker_ink(),
        );
        let subtitle_rect = Rect::from_min_size(
            rect.min + Vec2::new(20.0, subtitle_y),
            Vec2::new(rect.width() - 40.0, (rect.height() - subtitle_y - 8.0).max(24.0)),
        );
        ui.painter().text(
            subtitle_rect.min + Vec2::new(subtitle_rect.width() * 0.5, 0.0),
            egui::Align2::CENTER_TOP,
            choice.subtitle(),
            FontId::proportional(if compact { 12.5 } else { 14.0 }),
            studio::caption(),
        );
        response.on_hover_text(if unmake {
            "Open UnMaker Lab Home"
        } else {
            "Open Maker Engine"
        })
    }
}
