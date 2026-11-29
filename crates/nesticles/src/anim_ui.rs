//! UnMaker Lab sprite assembly and animation, plus the Play-tab picture lookup.
//! The decisions live in `nesticles_core::anim`. This file only draws them.

use super::{serif, NestApp, PlayState};
use super::unmaker::Stage;
use crate::studio::{self, UnmakerView};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Sense, TextureOptions, Vec2};
use nesticles_core::anim::{Playback, PoseClock};
use nesticles_core::codec::indices_to_rgba;
use nesticles_core::project::nid;
use nesticles_core::{
    add_anchor, add_clip, add_part, append_frame_to_clip, apply_standard_fallbacks, bind_blueprint,
    bind_player, center_frame_on_origin, clip_total_ticks, composite, create_form, create_set,
    create_sprite, delete_anchor, delete_clip, delete_clip_frame, delete_form, duplicate_clip,
    duplicate_form, duplicate_frame, duplicate_part, ensure_default_forms, move_part, present,
    rename_anchor, rename_clip, rename_form, reorder_clip, select_frame, set_anchor, set_clip_ticks,
    set_origin, set_part_layer, slice_grid, stamp_frame_pixel, AnimSet, FormAuthorship, SpriteDef,
    SpriteForm, TILE,
};
use super::PixelTool;

pub fn advance_anim(play: &mut PlayState) {
    let snap = {
        let Some(sim) = play.sim.as_ref() else {
            return;
        };
        (
            sim.events.hurt,
            sim.player.on_ground,
            sim.player.vx,
            sim.player.vy,
            sim.enemies
                .iter()
                .map(|enemy| enemy.alive)
                .collect::<Vec<_>>(),
        )
    };
    if snap.0 {
        play.hurt_latch = 12;
    } else if play.hurt_latch > 0 {
        play.hurt_latch -= 1;
    }
    let pose = nesticles_core::player_pose(snap.1, snap.2, snap.3, play.hurt_latch > 0);
    play.player_clock.step(pose);
    if play.enemy_clocks.len() != snap.4.len() {
        play.enemy_clocks.resize(snap.4.len(), PoseClock::default());
    }
    for (clock, alive) in play.enemy_clocks.iter_mut().zip(snap.4) {
        clock.step(nesticles_core::enemy_pose(alive));
    }
}

impl NestApp {
    pub(super) fn warm_anim_textures(&mut self, ctx: &egui::Context) {
        let mut jobs = Vec::new();
        for sprite in &self.project.sprites {
            for frame in &sprite.frames {
                if self.anim_textures.contains_key(&frame.id) {
                    continue;
                }
                if let Ok(image) = composite(sprite, frame, &self.project) {
                    jobs.push((frame.id.clone(), image.w, image.h, image.rgba));
                }
            }
        }
        for (id, w, h, rgba) in jobs {
            if w == 0 || h == 0 || rgba.len() < (w * h * 4) as usize {
                continue;
            }
            let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let tex = ctx.load_texture(format!("anim-{id}"), image, TextureOptions::NEAREST);
            self.anim_textures.insert(id, tex);
        }
    }

    pub(super) fn blit_anim_frame(
        &self,
        painter: &egui::Painter,
        origin: Pos2,
        cam_x: f32,
        cam_y: f32,
        scale: f32,
        set_id: &str,
        pose: &str,
        facing: i32,
        elapsed: u32,
        x: f32,
        y: f32,
    ) -> bool {
        let Ok(pick) = select_frame(&self.project, set_id, pose, facing, elapsed) else {
            return false;
        };
        let Some(tex) = self.anim_textures.get(&pick.frame_id) else {
            return false;
        };
        let tex_px = tex.size_vec2();
        let size = tex_px * scale;
        let p = origin
            + Vec2::new((x - cam_x) * scale, (y - cam_y) * scale)
            + Vec2::new(
                (TILE - tex_px.x) * scale * 0.5,
                (TILE - tex_px.y) * scale * 0.5,
            );
        let rect = Rect::from_min_size(p, size);
        let uv = if pick.mirror {
            Rect::from_min_max(Pos2::new(1.0, 0.0), Pos2::new(0.0, 1.0))
        } else {
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
        };
        painter.image(tex.id(), rect, uv, Color32::WHITE);
        let _ = TILE;
        true
    }

    fn touch_anim(&mut self) {
        self.anim_textures.clear();
        self.dirty = true;
    }

    fn remember_anim(&mut self) {
        self.anim_history.capture(&self.project);
    }

    pub(super) fn undo_anim(&mut self) {
        if self.anim_history.undo(&mut self.project) {
            self.touch_anim();
            self.status = "Undid the sprite edit.".into();
        }
    }

    pub(super) fn redo_anim(&mut self) {
        if self.anim_history.redo(&mut self.project) {
            self.touch_anim();
            self.status = "Redid the sprite edit.".into();
        }
    }

    fn ensure_sprite(&mut self) -> Option<String> {
        if let Some(id) = self.sprite_id.clone() {
            if self.project.sprites.iter().any(|sprite| sprite.id == id) {
                return Some(id);
            }
        }
        let id = create_sprite(&mut self.project, "Sprite", 16, 16).ok()?;
        self.sprite_id = Some(id.clone());
        self.frame_id = self
            .project
            .sprites
            .last()
            .map(|sprite| sprite.frames[0].id.clone());
        self.touch_anim();
        Some(id)
    }

    pub(super) fn assemble_selected_tiles(&mut self, page_origin: usize) {
        let Some(selected) = self.selected else {
            self.status = "Select a tile first. Nothing was assembled.".into();
            return;
        };
        let stamp = self.stamp.max(1);
        let mut ids = Vec::new();
        for ty in 0..stamp {
            for tx in 0..stamp {
                let index = selected + ty * self.columns.max(1) + tx;
                let Some(indices) = self.tile_indices(page_origin, index) else {
                    self.status = "That tile is past the end of the cartridge.".into();
                    return;
                };
                let (w, h, rgba) =
                    indices_to_rgba(&indices, 1, 1, &self.palette, self.transparent_zero);
                let png = nesticles_core::pngutil::rgba_to_png(&rgba, w, h).unwrap_or_default();
                let name = format!("Tile {tx},{ty}");
                self.add_rgba_asset(&name, self.tag, w, h, rgba, png);
                if let Some(id) = self.paint_asset.clone() {
                    ids.push(id);
                }
            }
        }
        let side = stamp as u32 * 8;
        let Ok(sprite) = create_sprite(&mut self.project, "Assembled sprite", side, side) else {
            self.status = "The sprite could not be created.".into();
            return;
        };
        let frame = self
            .project
            .sprites
            .iter()
            .find(|item| item.id == sprite)
            .map(|item| item.frames[0].id.clone())
            .unwrap_or_default();
        for (index, id) in ids.iter().enumerate() {
            let x = (index % stamp) as i32 * 8;
            let y = (index / stamp) as i32 * 8;
            if add_part(&mut self.project, &sprite, &frame, id, x, y).is_err() {
                self.status = "A tile could not be placed. The sprite was kept.".into();
                return;
            }
        }
        self.sprite_id = Some(sprite);
        self.frame_id = Some(frame);
        self.unmaker = UnmakerView::Assemble;
        self.touch_anim();
        self.status = format!(
            "Assembled {stamp}×{stamp} tiles into a {side}×{side} sprite. The cartridge file is not in the project."
        );
    }

    pub(crate) fn assemble_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            if crate::design::soft_button(ui, "New sprite").clicked() {
                self.remember_anim();
                if let Ok(id) = create_sprite(&mut self.project, "Sprite", 16, 16) {
                    self.sprite_id = Some(id);
                    self.frame_id = self
                        .project
                        .sprites
                        .last()
                        .map(|sprite| sprite.frames[0].id.clone());
                    self.touch_anim();
                    self.status = "New 16×16 sprite. Add pictures from the asset list.".into();
                }
            }
            if ui
                .button("Add selected picture")
                .on_hover_text(
                    "Place the selected asset on this frame. It does not copy the pixels.",
                )
                .clicked()
            {
                self.place_selected_asset();
            }
            if crate::design::soft_button(ui, "Zoom in").clicked() {
                self.anim_zoom = (self.anim_zoom + 1.0).min(12.0);
            }
            if crate::design::soft_button(ui, "Zoom out").clicked() {
                self.anim_zoom = (self.anim_zoom - 1.0).max(2.0);
            }
            if crate::design::soft_button(ui, "Undo").clicked() {
                self.undo_anim();
            }
            if crate::design::soft_button(ui, "Redo").clicked() {
                self.redo_anim();
            }
        });
        self.sprite_canvas(ui, ctx);
    }

    fn place_selected_asset(&mut self) {
        let Some(asset) = self.lib_sel.clone().or_else(|| self.paint_asset.clone()) else {
            self.status = "Select a picture in the asset list first.".into();
            return;
        };
        let Some(sprite) = self.ensure_sprite() else {
            return;
        };
        let frame = self.current_frame(&sprite);
        self.remember_anim();
        match add_part(&mut self.project, &sprite, &frame, &asset, 0, 0) {
            Ok(part) => {
                self.part_id = Some(part);
                self.frame_id = Some(frame);
                self.touch_anim();
                self.status = "Placed the picture on this frame.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn current_frame(&mut self, sprite_id: &str) -> String {
        if let Some(id) = self.frame_id.clone() {
            if self.project.sprites.iter().any(|sprite| {
                sprite.id == sprite_id && sprite.frames.iter().any(|frame| frame.id == id)
            }) {
                return id;
            }
        }
        let id = self
            .project
            .sprites
            .iter()
            .find(|sprite| sprite.id == sprite_id)
            .and_then(|sprite| sprite.frames.first().map(|frame| frame.id.clone()))
            .unwrap_or_default();
        self.frame_id = Some(id.clone());
        id
    }

    fn sprite_canvas(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(sprite_id) = self.sprite_id.clone() else {
            ui.label("Create a sprite, or assemble tiles, to open the canvas.");
            return;
        };
        let Some(sprite) = self
            .project
            .sprites
            .iter()
            .find(|sprite| sprite.id == sprite_id)
            .cloned()
        else {
            ui.label("That sprite is no longer in the project.");
            return;
        };
        let frame_id = self.current_frame(&sprite_id);
        let frame = sprite
            .frames
            .iter()
            .find(|frame| frame.id == frame_id)
            .cloned();
        let Some(frame) = frame else {
            ui.label("This sprite has no frames.");
            return;
        };
        if let Ok(image) = composite(&sprite, &frame, &self.project) {
            let color = egui::ColorImage::from_rgba_unmultiplied(
                [image.w as usize, image.h as usize],
                &image.rgba,
            );
            let tex = ctx.load_texture("sprite-canvas", color, TextureOptions::NEAREST);
            let zoom = self.anim_zoom;
            let size = Vec2::new(sprite.w as f32 * zoom, sprite.h as f32 * zoom);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
            checker(ui.painter(), rect, zoom);
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            if zoom >= 4.0 {
                let grid = Color32::from_rgba_unmultiplied(27, 58, 92, 70);
                for col in 0..=sprite.w {
                    let x = rect.min.x + col as f32 * zoom;
                    ui.painter().line_segment(
                        [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
                        egui::Stroke::new(1.0_f32, grid),
                    );
                }
                for row in 0..=sprite.h {
                    let y = rect.min.y + row as f32 * zoom;
                    ui.painter().line_segment(
                        [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
                        egui::Stroke::new(1.0_f32, grid),
                    );
                }
            }
            if let Some(part_id) = self.part_id.as_ref() {
                if let Some(part) = frame.parts.iter().find(|part| &part.id == part_id) {
                    let w = if part.src_w == 0 { 16 } else { part.src_w } as f32 * zoom;
                    let h = if part.src_h == 0 { 16 } else { part.src_h } as f32 * zoom;
                    let piece = Rect::from_min_size(
                        rect.min + Vec2::new(part.x as f32 * zoom, part.y as f32 * zoom),
                        Vec2::new(w, h),
                    );
                    ui.painter().rect_stroke(
                        piece,
                        0.0,
                        egui::Stroke::new(2.0_f32, studio::amber()),
                        egui::StrokeKind::Outside,
                    );
                }
            }
            let origin =
                rect.min + Vec2::new(sprite.origin_x as f32 * zoom, sprite.origin_y as f32 * zoom);
            ui.painter()
                .circle_stroke(origin, 4.0, egui::Stroke::new(2.0_f32, studio::clay()));
            if response.clicked() || response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let local = (pos - rect.min) / zoom;
                    self.part_id = hit_part(&frame, local.x, local.y);
                }
            }
            if response.drag_started() {
                self.remember_anim();
                self.anim_dragging = true;
            }
            if response.dragged() {
                if let Some(part_id) = self.part_id.clone() {
                    let delta = response.drag_delta() / zoom;
                    let current = self
                        .project
                        .sprites
                        .iter()
                        .find(|item| item.id == sprite_id)
                        .and_then(|item| item.frames.iter().find(|item| item.id == frame_id))
                        .and_then(|item| item.parts.iter().find(|item| item.id == part_id))
                        .map(|item| (item.x, item.y));
                    if let Some((x, y)) = current {
                        let _ = move_part(
                            &mut self.project,
                            &sprite_id,
                            &frame_id,
                            &part_id,
                            x + delta.x.round() as i32,
                            y + delta.y.round() as i32,
                        );
                        self.touch_anim();
                    }
                }
            }
            if response.drag_stopped() {
                self.anim_dragging = false;
            }
        } else {
            ui.label("This frame has a missing picture. The other pieces were kept.");
        }
        ui.label(format!(
            "{}   {}×{}   zoom {}×",
            sprite.name, sprite.w, sprite.h, self.anim_zoom as i32
        ));
    }

    pub(crate) fn animate_view(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ensure_default_forms(&mut self.project);
        self.sync_form_selection();
        self.advance_preview(ctx);
        ui.label(
            RichText::new("Animation & Creation Studio")
                .font(serif(22.0))
                .color(studio::ink()),
        );
        ui.label(
            "Edit frames, clips, forms, timing, origins, and anchors. The preview uses the same sampler as Play.",
        );
        self.form_selector_row(ui);
        self.clip_selector_row(ui);
        ui.horizontal_wrapped(|ui| {
            if crate::design::soft_button(ui, "New animation").clicked() {
                self.new_animation();
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.clip_name)
                    .hint_text("State name")
                    .desired_width(140.0),
            );
            if ui
                .button("New clip")
                .on_hover_text("Add a named clip such as idle, walk, or jump.")
                .clicked()
            {
                self.new_clip();
            }
            if crate::design::soft_button(ui, "Duplicate clip").clicked() {
                self.duplicate_selected_clip();
            }
            if crate::design::soft_button(ui, "Delete clip").clicked() {
                self.delete_selected_clip();
            }
            if crate::design::soft_button(ui, "Play").clicked() {
                self.anim_playing = true;
            }
            if crate::design::soft_button(ui, "Pause").clicked() {
                self.anim_playing = false;
            }
            if crate::design::soft_button(ui, "Stop").clicked() {
                self.anim_playing = false;
                self.preview_clock.elapsed = 0;
                self.preview_accum = 0.0;
            }
            if crate::design::soft_button(ui, "Restart").clicked() {
                self.preview_clock.elapsed = 0;
                self.preview_accum = 0.0;
            }
            if crate::design::soft_button(ui, "Step back").clicked() {
                self.anim_playing = false;
                self.preview_clock.elapsed = self.preview_clock.elapsed.saturating_sub(1);
            }
            if crate::design::soft_button(ui, "Step forward").clicked() {
                self.anim_playing = false;
                self.preview_clock.elapsed = self.preview_clock.elapsed.saturating_add(1);
            }
            if crate::design::soft_button(ui, "Half speed").clicked() {
                self.anim_speed = 0.5;
            }
            if crate::design::soft_button(ui, "Normal speed").clicked() {
                self.anim_speed = 1.0;
            }
            if crate::design::soft_button(ui, "Double speed").clicked() {
                self.anim_speed = 2.0;
            }
            ui.checkbox(&mut self.show_anim_markers, "Show markers");
            ui.checkbox(&mut self.onion_skin, "Onion skin");
            if ui
                .button("Open reference")
                .on_hover_text("R4 reference compare. Returns here without discarding edits.")
                .clicked()
            {
                self.open_reference_from_anim();
            }
            if ui
                .button("Open in Maker Engine")
                .on_hover_text("The animation stays in this project. Assign it to a Blueprint there.")
                .clicked()
            {
                self.workspace = crate::studio::Workspace::Maker;
                self.tab = super::Tab::Courses;
                self.status = "The animation is already in this project. Choose it on the Player Blueprint, or select a placed part.".into();
            }
        });
        ui.label("Preview speed does not change the stored tick durations (60 Hz ticks).");
        self.preview_canvas(ui, ctx);
    }

    fn form_selector_row(&mut self, ui: &mut egui::Ui) {
        ensure_default_forms(&mut self.project);
        let forms: Vec<(String, String, String)> = self
            .project
            .forms
            .iter()
            .map(|form| {
                (
                    form.id.clone(),
                    form.name.clone(),
                    form.authorship.label().to_string(),
                )
            })
            .collect();
        ui.horizontal_wrapped(|ui| {
            ui.label("Form");
            let mut choice = self.form_id.clone().unwrap_or_default();
            egui::ComboBox::from_id_salt("form-pick")
                .selected_text(
                    forms
                        .iter()
                        .find(|(id, _, _)| id == &choice)
                        .map(|(_, name, auth)| format!("{name} · {auth}"))
                        .unwrap_or_else(|| "Choose a form".into()),
                )
                .show_ui(ui, |ui| {
                    for (id, name, auth) in &forms {
                        ui.selectable_value(&mut choice, id.clone(), format!("{name} · {auth}"));
                    }
                });
            if Some(choice.clone()) != self.form_id && !choice.is_empty() {
                self.select_form(&choice);
            }
            if crate::design::soft_button(ui, "New form").clicked() {
                self.new_user_form();
            }
            if crate::design::soft_button(ui, "Duplicate form").clicked() {
                self.duplicate_selected_form();
            }
            if crate::design::soft_button(ui, "Delete form").clicked() {
                self.delete_selected_form();
            }
        });
    }

    fn clip_selector_row(&mut self, ui: &mut egui::Ui) {
        let Some(set_id) = self.set_id.clone() else {
            return;
        };
        let clips: Vec<(String, String, Playback, u32)> = self
            .project
            .anim_sets
            .iter()
            .find(|set| set.id == set_id)
            .map(|set| {
                set.clips
                    .iter()
                    .map(|clip| {
                        (
                            clip.id.clone(),
                            clip.name.clone(),
                            clip.playback,
                            clip_total_ticks(clip),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.label("Clip");
            let mut choice = self.clip_id.clone().unwrap_or_default();
            egui::ComboBox::from_id_salt("clip-pick-row")
                .selected_text(
                    clips
                        .iter()
                        .find(|(id, _, _, _)| id == &choice)
                        .map(|(_, name, playback, ticks)| {
                            format!("{name} · {} · {ticks} ticks", playback.label())
                        })
                        .unwrap_or_else(|| "Choose a clip".into()),
                )
                .show_ui(ui, |ui| {
                    for (id, name, playback, ticks) in &clips {
                        ui.selectable_value(
                            &mut choice,
                            id.clone(),
                            format!("{name} · {} · {ticks} ticks", playback.label()),
                        );
                    }
                });
            if Some(choice.clone()) != self.clip_id && !choice.is_empty() {
                self.clip_id = Some(choice);
                self.preview_clock = PoseClock::default();
            }
            if let Some(clip_id) = self.clip_id.clone() {
                if let Some(clip) = self
                    .project
                    .anim_sets
                    .iter_mut()
                    .find(|set| set.id == set_id)
                    .and_then(|set| set.clips.iter_mut().find(|clip| clip.id == clip_id))
                {
                    let before = clip.name.clone();
                    ui.add(
                        egui::TextEdit::singleline(&mut clip.name)
                            .desired_width(120.0)
                            .hint_text("Rename clip"),
                    );
                    if clip.name != before {
                        if clip.name.trim().is_empty() {
                            clip.name = before;
                        } else {
                            self.dirty = true;
                        }
                    }
                }
            }
        });
    }

    fn advance_preview(&mut self, ctx: &egui::Context) {
        if !self.anim_playing {
            return;
        }
        let dt = ctx.input(|input| input.stable_dt);
        self.preview_accum += dt * self.anim_speed;
        let step = 1.0 / 60.0;
        let mut ticks = 0;
        while self.preview_accum >= step && ticks < 8 {
            self.preview_accum -= step;
            self.preview_clock.elapsed = self.preview_clock.elapsed.saturating_add(1);
            ticks += 1;
        }
        ctx.request_repaint();
    }

    fn preview_canvas(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(set_id) = self.set_id.clone() else {
            ui.label("Create an animation to preview it.");
            return;
        };
        let clip_meta = self
            .project
            .anim_sets
            .iter()
            .find(|set| set.id == set_id)
            .and_then(|set| {
                set.clips
                    .iter()
                    .find(|clip| Some(&clip.id) == self.clip_id.as_ref())
            })
            .map(|clip| (clip.name.clone(), clip.playback, clip_total_ticks(clip)));
        let clip_name = clip_meta
            .as_ref()
            .map(|(name, _, _)| name.clone())
            .unwrap_or_else(|| self.clip_name.clone());
        if self.onion_skin && self.preview_clock.elapsed > 0 {
            let ghost = present(
                &self.project,
                &set_id,
                &clip_name,
                1,
                self.preview_clock.elapsed.saturating_sub(1),
            );
            if !ghost.rgba.is_empty() {
                let color = egui::ColorImage::from_rgba_unmultiplied(
                    [ghost.w as usize, ghost.h as usize],
                    &ghost.rgba,
                );
                let tex = ctx.load_texture("anim-onion", color, TextureOptions::NEAREST);
                let zoom = self.anim_zoom;
                let size = Vec2::new(ghost.w as f32 * zoom, ghost.h as f32 * zoom);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                checker(ui.painter(), rect, zoom);
                ui.painter().image(
                    tex.id(),
                    rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 90),
                );
            }
        }
        let shown = present(
            &self.project,
            &set_id,
            &clip_name,
            1,
            self.preview_clock.elapsed,
        );
        if shown.rgba.is_empty() {
            ui.label(if shown.note.is_empty() {
                "This state has no frames yet.".to_string()
            } else {
                shown.note.clone()
            });
            return;
        }
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [shown.w as usize, shown.h as usize],
            &shown.rgba,
        );
        let tex = ctx.load_texture("anim-preview", color, TextureOptions::NEAREST);
        let zoom = self.anim_zoom;
        let size = Vec2::new(shown.w as f32 * zoom, shown.h as f32 * zoom);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        checker(ui.painter(), rect, zoom);
        ui.painter().image(
            tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        if let Some(sprite_id) = self.sprite_id.clone() {
            if let Some(sprite) = self
                .project
                .sprites
                .iter()
                .find(|sprite| sprite.id == sprite_id)
            {
                if self.show_anim_markers {
                    let origin = rect.min
                        + Vec2::new(sprite.origin_x as f32 * zoom, sprite.origin_y as f32 * zoom);
                    ui.painter().circle_stroke(
                        origin,
                        5.0,
                        egui::Stroke::new(2.0_f32, studio::clay()),
                    );
                    ui.painter().line_segment(
                        [origin - Vec2::new(6.0, 0.0), origin + Vec2::new(6.0, 0.0)],
                        egui::Stroke::new(1.5_f32, studio::clay()),
                    );
                    ui.painter().line_segment(
                        [origin - Vec2::new(0.0, 6.0), origin + Vec2::new(0.0, 6.0)],
                        egui::Stroke::new(1.5_f32, studio::clay()),
                    );
                    for anchor in &sprite.anchors {
                        let point =
                            rect.min + Vec2::new(anchor.x as f32 * zoom, anchor.y as f32 * zoom);
                        let selected = anchor.name.eq_ignore_ascii_case(&self.anchor_name);
                        let color = if selected {
                            studio::amber()
                        } else {
                            studio::ink()
                        };
                        ui.painter().circle_filled(point, 3.5, color);
                        ui.painter().text(
                            point + Vec2::new(5.0, -8.0),
                            egui::Align2::LEFT_BOTTOM,
                            &anchor.name,
                            FontId::proportional(11.0),
                            color,
                        );
                    }
                }
                if response.dragged() && self.show_anim_markers {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let local = ((pos - rect.min) / zoom).round();
                        let x = local.x as i32;
                        let y = local.y as i32;
                        if ui.input(|input| input.modifiers.shift) {
                            if self.anim_dragging
                                || response.drag_started()
                            {
                                if !self.anim_dragging {
                                    self.remember_anim();
                                    self.anim_dragging = true;
                                }
                            }
                            let _ = set_origin(&mut self.project, &sprite_id, x, y);
                            self.dirty = true;
                        } else if !self.anchor_name.is_empty() {
                            if response.drag_started() {
                                self.remember_anim();
                                self.anim_dragging = true;
                            }
                            let _ = set_anchor(
                                &mut self.project,
                                &sprite_id,
                                &self.anchor_name,
                                x,
                                y,
                            );
                            self.dirty = true;
                        }
                    }
                }
                if response.drag_stopped() {
                    self.anim_dragging = false;
                }
            }
        }
        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut self.anim_zoom, 1.0..=24.0).text("zoom"));
        });
        let loop_note = clip_meta
            .as_ref()
            .map(|(_, playback, ticks)| format!("{} · {ticks} ticks total", playback.label()))
            .unwrap_or_default();
        ui.label(format!(
            "{}   frame {}   tick {}   {}× speed   {loop_note}",
            shown.clip_name,
            shown.frame_index + 1,
            self.preview_clock.elapsed,
            self.anim_speed
        ));
        ui.label("Drag an anchor to move it. Shift-drag sets the origin. Markers can be hidden.");
    }

    fn new_animation(&mut self) {
        let Some(sprite) = self.sprite_id.clone().or_else(|| self.ensure_sprite()) else {
            return;
        };
        self.remember_anim();
        match create_set(&mut self.project, "Animation", &sprite) {
            Ok(id) => {
                self.set_id = Some(id.clone());
                ensure_default_forms(&mut self.project);
                if let Some(form) = self
                    .project
                    .forms
                    .iter()
                    .find(|form| form.anim_set_id == id)
                {
                    self.form_id = Some(form.id.clone());
                }
                self.unmaker = UnmakerView::Animate;
                self.touch_anim();
                self.status = "New animation. Add a clip, then add frames.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn new_clip(&mut self) {
        let Some(set_id) = self.set_id.clone() else {
            self.status = "Create an animation first.".into();
            return;
        };
        self.remember_anim();
        match add_clip(&mut self.project, &set_id, &self.clip_name) {
            Ok(id) => {
                self.clip_id = Some(id);
                self.preview_clock.elapsed = 0;
                self.touch_anim();
                self.status = format!("Added the {} clip.", self.clip_name.trim());
            }
            Err(err) => self.status = err,
        }
    }

    fn duplicate_selected_clip(&mut self) {
        let (Some(set_id), Some(clip_id)) = (self.set_id.clone(), self.clip_id.clone()) else {
            self.status = "Select a clip to duplicate.".into();
            return;
        };
        self.remember_anim();
        match duplicate_clip(&mut self.project, &set_id, &clip_id) {
            Ok(id) => {
                self.clip_id = Some(id);
                self.touch_anim();
                self.status = "Duplicated the clip. Frame references are shared until you edit artwork.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn delete_selected_clip(&mut self) {
        let (Some(set_id), Some(clip_id)) = (self.set_id.clone(), self.clip_id.clone()) else {
            return;
        };
        self.remember_anim();
        match delete_clip(&mut self.project, &set_id, &clip_id) {
            Ok(()) => {
                self.clip_id = None;
                self.touch_anim();
                self.status = "Deleted the clip.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn sync_form_selection(&mut self) {
        ensure_default_forms(&mut self.project);
        if let Some(form_id) = self.form_id.clone() {
            if let Some(form) = self.project.forms.iter().find(|form| form.id == form_id) {
                self.sprite_id = Some(form.sprite_id.clone());
                self.set_id = Some(form.anim_set_id.clone());
                return;
            }
        }
        if let Some(set_id) = self.set_id.clone() {
            if let Some(form) = self
                .project
                .forms
                .iter()
                .find(|form| form.anim_set_id == set_id)
            {
                self.form_id = Some(form.id.clone());
                self.sprite_id = Some(form.sprite_id.clone());
                return;
            }
        }
        if let Some(form) = self.project.forms.first() {
            self.select_form(&form.id.clone());
        }
    }

    fn select_form(&mut self, form_id: &str) {
        let Some(form) = self.project.forms.iter().find(|form| form.id == form_id) else {
            return;
        };
        self.form_id = Some(form.id.clone());
        self.sprite_id = Some(form.sprite_id.clone());
        self.set_id = Some(form.anim_set_id.clone());
        self.clip_id = self
            .project
            .anim_sets
            .iter()
            .find(|set| set.id == form.anim_set_id)
            .and_then(|set| set.clips.first().map(|clip| clip.id.clone()));
        self.preview_clock = PoseClock::default();
        self.frame_id = None;
    }

    fn new_user_form(&mut self) {
        let Some(sprite) = self.sprite_id.clone().or_else(|| self.ensure_sprite()) else {
            return;
        };
        let set_id = match self.set_id.clone() {
            Some(id) => id,
            None => match create_set(&mut self.project, "Animation", &sprite) {
                Ok(id) => {
                    self.set_id = Some(id.clone());
                    id
                }
                Err(err) => {
                    self.status = err;
                    return;
                }
            },
        };
        self.remember_anim();
        let key = self
            .project
            .sprites
            .iter()
            .find(|item| item.id == sprite)
            .map(|item| item.name.to_ascii_lowercase())
            .unwrap_or_default();
        match create_form(&mut self.project, "Alternate", &key, &sprite, &set_id) {
            Ok(id) => {
                self.form_id = Some(id);
                self.touch_anim();
                self.status =
                    "Created a user-authored form. It is not labeled as extracted content.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn duplicate_selected_form(&mut self) {
        let Some(form_id) = self.form_id.clone() else {
            self.status = "Select a form to duplicate.".into();
            return;
        };
        self.remember_anim();
        match duplicate_form(&mut self.project, &form_id) {
            Ok(id) => {
                self.select_form(&id);
                self.touch_anim();
                self.status =
                    "Duplicated the form with independent sprite frames. Labeled user-authored."
                        .into();
            }
            Err(err) => self.status = err,
        }
    }

    fn delete_selected_form(&mut self) {
        let Some(form_id) = self.form_id.clone() else {
            return;
        };
        self.remember_anim();
        match delete_form(&mut self.project, &form_id) {
            Ok(()) => {
                self.form_id = None;
                self.sync_form_selection();
                self.touch_anim();
                self.status = "Removed the form record. Sprite and animation data were kept.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn open_reference_from_anim(&mut self) {
        self.studio.state.stage = Stage::Create;
        self.studio.state.create_animate = true;
        self.open_reference_workspace();
        self.studio.state.notice =
            "Opened R4 reference compare. Close the tool or return to Create → Animate to continue editing."
                .into();
        self.status = self.studio.state.notice.clone();
    }

    pub(crate) fn anim_timeline(&mut self, ui: &mut egui::Ui) {
        let Some(set_id) = self.set_id.clone() else {
            ui.label("The timeline appears while an animation is open.");
            return;
        };
        let Some(clip_id) = self.clip_id.clone() else {
            ui.label("Add a named state to edit its frames.");
            return;
        };
        let frames: Vec<(usize, String, u32)> = self
            .project
            .anim_sets
            .iter()
            .find(|set| set.id == set_id)
            .and_then(|set| set.clips.iter().find(|clip| clip.id == clip_id))
            .map(|clip| {
                clip.frame_ids
                    .iter()
                    .enumerate()
                    .map(|(index, id)| {
                        let ticks = clip.ticks.get(index).copied().unwrap_or(6);
                        (index, id.clone(), ticks)
                    })
                    .collect()
            })
            .unwrap_or_default();
        ui.horizontal(|ui| {
            if crate::design::soft_button(ui, "Add frame").clicked() {
                self.timeline_add();
            }
            if crate::design::soft_button(ui, "Duplicate frame").clicked() {
                self.timeline_duplicate();
            }
            if crate::design::soft_button(ui, "Delete frame").clicked() {
                self.timeline_delete();
            }
            if crate::design::soft_button(ui, "Move earlier").clicked() {
                self.timeline_move(-1);
            }
            if crate::design::soft_button(ui, "Move later").clicked() {
                self.timeline_move(1);
            }
        });
        let mut cursor = 0u32;
        let playing = frames.iter().position(|(_, _, ticks)| {
            let start = cursor;
            cursor += *ticks;
            self.preview_clock.elapsed >= start && self.preview_clock.elapsed < start + *ticks
        });
        ui.horizontal(|ui| {
            for (index, _id, ticks) in &frames {
                let selected = self.frame_id.as_ref().is_some_and(|id| {
                    self.project
                        .anim_sets
                        .iter()
                        .find(|set| set.id == set_id)
                        .and_then(|set| set.clips.iter().find(|clip| clip.id == clip_id))
                        .and_then(|clip| clip.frame_ids.get(*index))
                        == Some(id)
                });
                let mark = if playing == Some(*index) { "▶ " } else { "" };
                let label = format!("{mark}Frame {} · {ticks} ticks", index + 1);
                let mut button = egui::Button::new(label);
                if selected {
                    button = button.fill(studio::amber());
                }
                if ui.add(button).clicked() {
                    if let Some(id) = frames.get(*index).map(|item| item.1.clone()) {
                        self.frame_id = Some(id);
                        self.preview_clock.elapsed =
                            frames.iter().take(*index).map(|item| item.2).sum();
                    }
                }
            }
        });
    }

    fn timeline_add(&mut self) {
        let (Some(set_id), Some(sprite_id)) = (self.set_id.clone(), self.sprite_id.clone()) else {
            self.status = "Open a sprite and an animation first.".into();
            return;
        };
        let Some(clip_id) = self.clip_id.clone() else {
            self.status = "Add a named state first.".into();
            return;
        };
        let frame = self.current_frame(&sprite_id);
        self.remember_anim();
        if let Err(err) = append_frame_to_clip(&mut self.project, &set_id, &clip_id, &frame, 8) {
            self.status = err;
            return;
        }
        self.touch_anim();
        self.status = "Added this frame to the state. Duration is 8 ticks.".into();
    }

    fn timeline_duplicate(&mut self) {
        let Some(sprite_id) = self.sprite_id.clone() else {
            return;
        };
        let frame = self.current_frame(&sprite_id);
        self.remember_anim();
        match duplicate_frame(&mut self.project, &sprite_id, &frame) {
            Ok(copy) => {
                self.frame_id = Some(copy.clone());
                if let (Some(set_id), Some(clip_id)) = (self.set_id.clone(), self.clip_id.clone()) {
                    let _ = append_frame_to_clip(&mut self.project, &set_id, &clip_id, &copy, 8);
                }
                self.touch_anim();
                self.status = "Duplicated the frame. The new placement is independent.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn timeline_delete(&mut self) {
        let (Some(set_id), Some(clip_id)) = (self.set_id.clone(), self.clip_id.clone()) else {
            return;
        };
        let index = self.clip_index(&set_id, &clip_id);
        self.remember_anim();
        if let Err(err) = delete_clip_frame(&mut self.project, &set_id, &clip_id, index) {
            self.status = err;
            return;
        }
        self.touch_anim();
        self.status =
            "Removed that frame from the state. The sprite frame is still available.".into();
    }

    fn timeline_move(&mut self, delta: i32) {
        let (Some(set_id), Some(clip_id)) = (self.set_id.clone(), self.clip_id.clone()) else {
            return;
        };
        let index = self.clip_index(&set_id, &clip_id);
        let target = index as i32 + delta;
        if target < 0 {
            return;
        }
        self.remember_anim();
        if let Err(err) = reorder_clip(&mut self.project, &set_id, &clip_id, index, target as usize)
        {
            self.status = err;
            return;
        }
        self.touch_anim();
        self.status = "Reordered the frames.".into();
    }

    fn clip_index(&self, set_id: &str, clip_id: &str) -> usize {
        let Some(frame_id) = self.frame_id.as_ref() else {
            return 0;
        };
        self.project
            .anim_sets
            .iter()
            .find(|set| set.id == set_id)
            .and_then(|set| set.clips.iter().find(|clip| clip.id == clip_id))
            .and_then(|clip| clip.frame_ids.iter().position(|id| id == frame_id))
            .unwrap_or(0)
    }

    pub(crate) fn anim_inspector(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Sprite").font(serif(22.0)));
        let sprite_ids: Vec<(String, String)> = self
            .project
            .sprites
            .iter()
            .map(|sprite| (sprite.id.clone(), sprite.name.clone()))
            .collect();
        let mut sprite_choice = self.sprite_id.clone().unwrap_or_default();
        egui::ComboBox::from_id_salt("sprite-pick")
            .selected_text(sprite_label(&self.project.sprites, &sprite_choice))
            .show_ui(ui, |ui| {
                for (id, name) in &sprite_ids {
                    ui.selectable_value(&mut sprite_choice, id.clone(), name);
                }
            });
        if Some(sprite_choice.clone()) != self.sprite_id && !sprite_choice.is_empty() {
            self.sprite_id = Some(sprite_choice);
            self.frame_id = None;
        }
        if let Some(sprite_id) = self.sprite_id.clone() {
            if let Some(sprite) = self
                .project
                .sprites
                .iter_mut()
                .find(|sprite| sprite.id == sprite_id)
            {
                ui.label("Name");
                let before = sprite.name.clone();
                ui.text_edit_singleline(&mut sprite.name);
                if sprite.name != before {
                    self.dirty = true;
                }
                ui.label(format!("Canvas {}×{}", sprite.w, sprite.h));
            }
            let (origin_x0, origin_y0, feet0) = self
                .project
                .sprites
                .iter()
                .find(|sprite| sprite.id == sprite_id)
                .map(|sprite| {
                    let feet = sprite
                        .anchors
                        .iter()
                        .find(|anchor| anchor.name == "feet")
                        .map(|anchor| (anchor.x, anchor.y));
                    (sprite.origin_x, sprite.origin_y, feet)
                })
                .unwrap_or((0, 0, None));
            let mut origin_x = origin_x0;
            let mut origin_y = origin_y0;
            let mut origin_gesture = false;
            ui.horizontal(|ui| {
                let x = ui.add(egui::DragValue::new(&mut origin_x).prefix("Origin x "));
                let y = ui.add(egui::DragValue::new(&mut origin_y).prefix("Origin y "));
                origin_gesture =
                    x.drag_started() || y.drag_started() || (!x.dragged() && !y.dragged());
            });
            if origin_x != origin_x0 || origin_y != origin_y0 {
                if origin_gesture {
                    self.remember_anim();
                }
                let _ = set_origin(&mut self.project, &sprite_id, origin_x, origin_y);
                self.dirty = true;
            }
            if let Some((feet_x0, feet_y0)) = feet0 {
                ui.label("Feet");
                let mut feet_x = feet_x0;
                let mut feet_y = feet_y0;
                let mut feet_gesture = false;
                ui.horizontal(|ui| {
                    let x = ui.add(egui::DragValue::new(&mut feet_x).prefix("x "));
                    let y = ui.add(egui::DragValue::new(&mut feet_y).prefix("y "));
                    feet_gesture =
                        x.drag_started() || y.drag_started() || (!x.dragged() && !y.dragged());
                });
                if feet_x != feet_x0 || feet_y != feet_y0 {
                    if feet_gesture {
                        self.remember_anim();
                    }
                    let _ = set_anchor(&mut self.project, &sprite_id, "feet", feet_x, feet_y);
                    self.dirty = true;
                }
            }
            self.anchor_editor(ui, &sprite_id);
            ui.horizontal_wrapped(|ui| {
                if crate::design::soft_button(ui, "Center on origin").clicked() {
                    let frame = self.current_frame(&sprite_id);
                    self.remember_anim();
                    match center_frame_on_origin(&mut self.project, &sprite_id, &frame) {
                        Ok(()) => {
                            self.touch_anim();
                            self.status = "Centered frame artwork on the origin.".into();
                        }
                        Err(err) => self.status = err,
                    }
                }
            });
            ui.label("Sheet slice");
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::DragValue::new(&mut self.sheet_w)
                        .range(1..=256)
                        .prefix("Frame w "),
                );
                ui.add(
                    egui::DragValue::new(&mut self.sheet_h)
                        .range(1..=256)
                        .prefix("h "),
                );
                ui.add(
                    egui::DragValue::new(&mut self.sheet_margin)
                        .range(0..=64)
                        .prefix("Margin "),
                );
                ui.add(
                    egui::DragValue::new(&mut self.sheet_spacing)
                        .range(0..=64)
                        .prefix("Gap "),
                );
            });
            ui.label("Palette indices are not reconstructed from baked colors.");
        }
        ui.separator();
        self.form_inspector(ui);
        ui.separator();
        ui.label(RichText::new("Pixel tool").font(serif(18.0)));
        ui.horizontal(|ui| {
            if ui
                .selectable_label(self.pixel_tool == PixelTool::Pencil, "Pencil")
                .clicked()
            {
                self.pixel_tool = PixelTool::Pencil;
            }
            if ui
                .selectable_label(self.pixel_tool == PixelTool::Eraser, "Eraser")
                .clicked()
            {
                self.pixel_tool = PixelTool::Eraser;
            }
        });
        ui.horizontal(|ui| {
            ui.color_edit_button_srgba_unmultiplied(&mut self.pixel_rgba);
            if crate::design::soft_button(ui, "Stamp at 0,0").clicked() {
                self.stamp_selected_pixel(0, 0);
            }
        });
        ui.label("Stamps the selected piece. Shared artwork is copy-on-write.");
        ui.separator();
        ui.label(RichText::new("Piece").font(serif(18.0)));
        ui.horizontal_wrapped(|ui| {
            if crate::design::soft_button(ui, "Nudge left").clicked() {
                self.nudge(-1, 0);
            }
            if crate::design::soft_button(ui, "Nudge right").clicked() {
                self.nudge(1, 0);
            }
            if crate::design::soft_button(ui, "Nudge up").clicked() {
                self.nudge(0, -1);
            }
            if crate::design::soft_button(ui, "Nudge down").clicked() {
                self.nudge(0, 1);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if crate::design::soft_button(ui, "Mirror").clicked() {
                self.flip_piece();
            }
            if crate::design::soft_button(ui, "Duplicate piece").clicked() {
                self.copy_piece();
            }
            if crate::design::soft_button(ui, "Remove piece").clicked() {
                self.remove_piece();
            }
            if crate::design::soft_button(ui, "Layer forward").clicked() {
                self.shift_layer(1);
            }
            if crate::design::soft_button(ui, "Layer back").clicked() {
                self.shift_layer(-1);
            }
        });
        ui.separator();
        ui.label(RichText::new("Animation").font(serif(18.0)));
        let sets: Vec<(String, String)> = self
            .project
            .anim_sets
            .iter()
            .map(|set| (set.id.clone(), set.name.clone()))
            .collect();
        let mut set_choice = self.set_id.clone().unwrap_or_default();
        egui::ComboBox::from_id_salt("set-pick")
            .selected_text(set_label(&self.project.anim_sets, &set_choice))
            .show_ui(ui, |ui| {
                for (id, name) in &sets {
                    ui.selectable_value(&mut set_choice, id.clone(), name);
                }
            });
        if Some(set_choice.clone()) != self.set_id && !set_choice.is_empty() {
            self.set_id = Some(set_choice);
            self.clip_id = None;
        }
        if let Some(set_id) = self.set_id.clone() {
            let clips: Vec<(String, String, Playback, i32)> = self
                .project
                .anim_sets
                .iter()
                .find(|set| set.id == set_id)
                .map(|set| {
                    set.clips
                        .iter()
                        .map(|clip| {
                            (
                                clip.id.clone(),
                                clip.name.clone(),
                                clip.playback,
                                clip.facing,
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut clip_choice = self.clip_id.clone().unwrap_or_default();
            egui::ComboBox::from_id_salt("clip-pick")
                .selected_text(
                    clips
                        .iter()
                        .find(|(id, _, _, _)| id == &clip_choice)
                        .map(|(_, name, _, _)| name.clone())
                        .unwrap_or_else(|| "Choose a state".into()),
                )
                .show_ui(ui, |ui| {
                    for (id, name, _, _) in &clips {
                        ui.selectable_value(&mut clip_choice, id.clone(), name);
                    }
                });
            if Some(clip_choice.clone()) != self.clip_id && !clip_choice.is_empty() {
                self.clip_id = Some(clip_choice);
                self.preview_clock = PoseClock::default();
            }
            if let Some(clip_id) = self.clip_id.clone() {
                if let Some(clip) = self
                    .project
                    .anim_sets
                    .iter_mut()
                    .find(|set| set.id == set_id)
                    .and_then(|set| set.clips.iter_mut().find(|clip| clip.id == clip_id))
                {
                    let mut playback = clip.playback;
                    egui::ComboBox::from_id_salt("playback")
                        .selected_text(playback.label())
                        .show_ui(ui, |ui| {
                            for mode in Playback::ALL {
                                ui.selectable_value(&mut playback, mode, mode.label());
                            }
                        });
                    if playback != clip.playback {
                        clip.playback = playback;
                        self.dirty = true;
                    }
                    let mut facing = clip.facing;
                    ui.horizontal(|ui| {
                        if ui.selectable_label(facing == 0, "Either facing").clicked() {
                            facing = 0;
                        }
                        if ui.selectable_label(facing < 0, "Drawn left").clicked() {
                            facing = -1;
                        }
                        if ui.selectable_label(facing > 0, "Drawn right").clicked() {
                            facing = 1;
                        }
                    });
                    if facing != clip.facing {
                        clip.facing = facing;
                        self.dirty = true;
                    }
                }
                let index = self.clip_index(&set_id, &clip_id);
                let ticks = self
                    .project
                    .anim_sets
                    .iter()
                    .find(|set| set.id == set_id)
                    .and_then(|set| set.clips.iter().find(|clip| clip.id == clip_id))
                    .and_then(|clip| clip.ticks.get(index).copied())
                    .unwrap_or(8);
                let mut edited = ticks;
                let response = ui.add(egui::Slider::new(&mut edited, 1..=60).text("ticks"));
                if edited != ticks {
                    if response.drag_started() || !response.dragged() {
                        self.remember_anim();
                    }
                    if let Err(err) =
                        set_clip_ticks(&mut self.project, &set_id, &clip_id, index, edited)
                    {
                        self.status = err;
                    } else {
                        self.dirty = true;
                    }
                }
                let missing = self
                    .project
                    .anim_sets
                    .iter()
                    .find(|set| set.id == set_id)
                    .map(|set| {
                        nesticles_core::missing_states(
                            set,
                            &["idle", "walk", "jump", "fall", "hurt", "defeat"],
                        )
                    })
                    .unwrap_or_default();
                if missing.is_empty() {
                    ui.label("Idle, walk, jump, fall, hurt, and defeat all resolve.");
                } else {
                    ui.label(format!(
                        "Missing states: {}. The still picture is used for those. Nothing else is substituted.",
                        missing.join(", ")
                    ));
                }
                if ui
                    .button("Use standard fallbacks")
                    .on_hover_text(
                        "Run uses walk, walk uses idle, and so on. Attack is not filled in.",
                    )
                    .clicked()
                {
                    self.remember_anim();
                    if let Err(err) = apply_standard_fallbacks(&mut self.project, &set_id) {
                        self.status = err;
                    } else {
                        self.touch_anim();
                        self.status = "Standard fallbacks are saved on this animation.".into();
                    }
                }
            }
            if ui
                .button("Assign to course player")
                .on_hover_text("The Player Blueprint keeps its physics. Only the picture changes.")
                .clicked()
            {
                self.assign_player_anim();
            }
            if crate::design::soft_button(ui, "Assign to selected blueprint").clicked() {
                self.assign_cell_anim();
            }
            if crate::design::soft_button(ui, "Slice selected sheet").on_hover_text("Cut the selected picture into frames. You can still move the pieces afterward.").clicked() {
                self.slice_selected();
            }
        }
    }

    fn form_inspector(&mut self, ui: &mut egui::Ui) {
        ensure_default_forms(&mut self.project);
        ui.label(RichText::new("Form").font(serif(18.0)));
        let Some(form_id) = self.form_id.clone() else {
            ui.label("No form selected. Open an animation to synthesize Default.");
            return;
        };
        if let Some(form) = self
            .project
            .forms
            .iter_mut()
            .find(|form| form.id == form_id)
        {
            let before = form.name.clone();
            ui.label("Name");
            ui.text_edit_singleline(&mut form.name);
            if form.name != before {
                if form.name.trim().is_empty() {
                    form.name = before;
                } else {
                    self.dirty = true;
                }
            }
            ui.label(format!("Authorship: {}", form.authorship.label()));
            if !form.character_key.is_empty() {
                ui.label(format!("Character key: {}", form.character_key));
            }
        }
    }

    fn anchor_editor(&mut self, ui: &mut egui::Ui, sprite_id: &str) {
        ui.label(RichText::new("Anchors").font(serif(16.0)));
        let anchors: Vec<(String, i32, i32)> = self
            .project
            .sprites
            .iter()
            .find(|sprite| sprite.id == sprite_id)
            .map(|sprite| {
                sprite
                    .anchors
                    .iter()
                    .map(|anchor| (anchor.name.clone(), anchor.x, anchor.y))
                    .collect()
            })
            .unwrap_or_default();
        for (name, x0, y0) in &anchors {
            ui.horizontal(|ui| {
                let selected = self.anchor_name.eq_ignore_ascii_case(name);
                if ui.selectable_label(selected, name).clicked() {
                    self.anchor_name = name.clone();
                }
                let mut x = *x0;
                let mut y = *y0;
                let rx = ui.add(egui::DragValue::new(&mut x).prefix("x "));
                let ry = ui.add(egui::DragValue::new(&mut y).prefix("y "));
                if x != *x0 || y != *y0 {
                    if rx.drag_started() || ry.drag_started() {
                        self.remember_anim();
                    }
                    let _ = set_anchor(&mut self.project, sprite_id, name, x, y);
                    self.dirty = true;
                }
                if ui.small_button("✕").on_hover_text("Delete anchor").clicked() {
                    self.remember_anim();
                    match delete_anchor(&mut self.project, sprite_id, name) {
                        Ok(()) => {
                            if self.anchor_name.eq_ignore_ascii_case(name) {
                                self.anchor_name.clear();
                            }
                            self.dirty = true;
                        }
                        Err(err) => self.status = err,
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.anchor_name)
                    .desired_width(100.0)
                    .hint_text("Anchor name"),
            );
            if crate::design::soft_button(ui, "Add anchor").clicked() {
                let name = self.anchor_name.clone();
                self.remember_anim();
                match add_anchor(&mut self.project, sprite_id, &name, 0, 0) {
                    Ok(()) => {
                        self.dirty = true;
                        self.status = format!("Added anchor {name}.");
                    }
                    Err(err) => self.status = err,
                }
            }
        });
    }

    fn stamp_selected_pixel(&mut self, local_x: i32, local_y: i32) {
        let (Some(sprite), Some(part)) = (self.sprite_id.clone(), self.part_id.clone()) else {
            self.status = "Select a piece on the canvas first.".into();
            return;
        };
        let frame = self.current_frame(&sprite);
        let rgba = match self.pixel_tool {
            PixelTool::Pencil => self.pixel_rgba,
            PixelTool::Eraser => [0, 0, 0, 0],
        };
        self.remember_anim();
        match stamp_frame_pixel(
            &mut self.project,
            &sprite,
            &frame,
            &part,
            local_x,
            local_y,
            rgba,
        ) {
            Ok(()) => {
                self.touch_anim();
                self.status = "Stamped a pixel. Shared artwork was copied when needed.".into();
            }
            Err(err) => self.status = err,
        }
    }

    pub(super) fn cell_animation_picker(&mut self, ui: &mut egui::Ui) {
        let Some((x, y)) = self.placement_pick else {
            return;
        };
        let Some(blueprint_id) = self.project.levels.get(self.level_sel).and_then(|level| {
            level
                .cells
                .iter()
                .find(|cell| cell.x == x && cell.y == y)
                .and_then(|cell| cell.blueprint_id.clone())
        }) else {
            ui.label("This part has no Blueprint. The picture is not given gameplay.");
            return;
        };
        let sets: Vec<(String, String)> = self
            .project
            .anim_sets
            .iter()
            .map(|set| (set.id.clone(), set.name.clone()))
            .collect();
        if sets.is_empty() {
            ui.label("No animation is in this project yet.");
            return;
        }
        let current = self
            .project
            .blueprints
            .iter()
            .find(|blueprint| blueprint.id == blueprint_id)
            .map(|blueprint| blueprint.anim_set_id.clone())
            .unwrap_or_default();
        let mut choice = current.clone();
        ui.label("Animation");
        egui::ComboBox::from_id_salt("cell-anim")
            .selected_text(set_label(&self.project.anim_sets, &choice))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut choice, String::new(), "Still picture");
                for (id, name) in &sets {
                    ui.selectable_value(&mut choice, id.clone(), name);
                }
            });
        if choice != current {
            match bind_blueprint(&mut self.project, &blueprint_id, &choice) {
                Ok(()) => {
                    self.dirty = true;
                    self.status =
                        "The Blueprint animation changed. Its behavior was not changed.".into();
                }
                Err(err) => self.status = err,
            }
        }
    }

    pub(crate) fn sprite_browser(&mut self, ui: &mut egui::Ui) {
        if self.project.sprites.is_empty() && self.project.anim_sets.is_empty() {
            return;
        }
        ui.separator();
        ui.label(RichText::new("Sprites").font(serif(18.0)));
        let sprites: Vec<(String, String)> = self
            .project
            .sprites
            .iter()
            .map(|sprite| (sprite.id.clone(), sprite.name.clone()))
            .collect();
        for (id, name) in sprites {
            let on = self.sprite_id.as_deref() == Some(id.as_str());
            if ui.selectable_label(on, name).clicked() {
                self.sprite_id = Some(id);
                self.frame_id = None;
                self.unmaker = UnmakerView::Assemble;
            }
        }
        ui.label(RichText::new("Animations").font(serif(18.0)));
        let sets: Vec<(String, String, String)> = self
            .project
            .anim_sets
            .iter()
            .map(|set| (set.id.clone(), set.name.clone(), set.sprite_id.clone()))
            .collect();
        for (id, name, sprite_id) in sets {
            let on = self.set_id.as_deref() == Some(id.as_str());
            if ui.selectable_label(on, name).clicked() {
                self.set_id = Some(id);
                self.sprite_id = Some(sprite_id);
                self.clip_id = None;
                self.unmaker = UnmakerView::Animate;
            }
        }
    }

    fn nudge(&mut self, dx: i32, dy: i32) {
        let (Some(sprite), Some(part)) = (self.sprite_id.clone(), self.part_id.clone()) else {
            self.status = "Select a piece on the canvas first.".into();
            return;
        };
        let frame = self.current_frame(&sprite);
        let Some((x, y)) = self
            .project
            .sprites
            .iter()
            .find(|item| item.id == sprite)
            .and_then(|item| item.frames.iter().find(|frame_item| frame_item.id == frame))
            .and_then(|frame_item| frame_item.parts.iter().find(|item| item.id == part))
            .map(|item| (item.x, item.y))
        else {
            self.status = "That piece is not on this frame.".into();
            return;
        };
        self.remember_anim();
        if let Err(err) = move_part(&mut self.project, &sprite, &frame, &part, x + dx, y + dy) {
            self.status = err;
        } else {
            self.touch_anim();
        }
    }

    fn flip_piece(&mut self) {
        let (Some(sprite), Some(part_id)) = (self.sprite_id.clone(), self.part_id.clone()) else {
            return;
        };
        let frame = self.current_frame(&sprite);
        self.remember_anim();
        if let Some(part) = self
            .project
            .sprites
            .iter_mut()
            .find(|sprite_item| sprite_item.id == sprite)
            .and_then(|sprite_item| {
                sprite_item
                    .frames
                    .iter_mut()
                    .find(|frame_item| frame_item.id == frame)
            })
            .and_then(|frame_item| frame_item.parts.iter_mut().find(|part| part.id == part_id))
        {
            part.flip_x = !part.flip_x;
            self.touch_anim();
        }
    }

    fn copy_piece(&mut self) {
        let (Some(sprite), Some(part)) = (self.sprite_id.clone(), self.part_id.clone()) else {
            return;
        };
        let frame = self.current_frame(&sprite);
        self.remember_anim();
        match duplicate_part(&mut self.project, &sprite, &frame, &part) {
            Ok(id) => {
                self.part_id = Some(id);
                self.touch_anim();
            }
            Err(err) => self.status = err,
        }
    }

    fn remove_piece(&mut self) {
        let (Some(sprite), Some(part_id)) = (self.sprite_id.clone(), self.part_id.clone()) else {
            return;
        };
        let frame = self.current_frame(&sprite);
        self.remember_anim();
        let removed = self
            .project
            .sprites
            .iter_mut()
            .find(|sprite_item| sprite_item.id == sprite)
            .and_then(|sprite_item| {
                sprite_item
                    .frames
                    .iter_mut()
                    .find(|frame_item| frame_item.id == frame)
            })
            .map(|frame_item| {
                let before = frame_item.parts.len();
                frame_item.parts.retain(|part| part.id != part_id);
                before != frame_item.parts.len()
            })
            .unwrap_or(false);
        if removed {
            self.part_id = None;
            self.touch_anim();
            self.status = "Removed the piece from this frame.".into();
        }
    }

    fn shift_layer(&mut self, delta: i32) {
        let (Some(sprite), Some(part)) = (self.sprite_id.clone(), self.part_id.clone()) else {
            return;
        };
        let frame = self.current_frame(&sprite);
        let Some(z) = self
            .project
            .sprites
            .iter()
            .find(|item| item.id == sprite)
            .and_then(|item| item.frames.iter().find(|frame_item| frame_item.id == frame))
            .and_then(|frame_item| frame_item.parts.iter().find(|item| item.id == part))
            .map(|item| item.z)
        else {
            return;
        };
        self.remember_anim();
        if let Err(err) = set_part_layer(&mut self.project, &sprite, &frame, &part, z + delta) {
            self.status = err;
        } else {
            self.touch_anim();
        }
    }

    fn assign_player_anim(&mut self) {
        let Some(set_id) = self.set_id.clone() else {
            return;
        };
        let Some(player_id) = self
            .project
            .levels
            .get(self.level_sel)
            .and_then(|level| level.player_blueprint_id.clone())
        else {
            self.status = "This course has no Player Blueprint. Create one in More. The picture was not turned into a player.".into();
            return;
        };
        self.remember_anim();
        match bind_player(&mut self.project, &player_id, &set_id) {
            Ok(()) => {
                self.touch_anim();
                self.status =
                    "The Player Blueprint now uses this animation. Its physics were not changed."
                        .into();
            }
            Err(err) => self.status = err,
        }
    }

    fn assign_cell_anim(&mut self) {
        let Some(set_id) = self.set_id.clone() else {
            return;
        };
        let Some((x, y)) = self.placement_pick else {
            self.status = "Select a placed part in Maker Engine first.".into();
            return;
        };
        let Some(blueprint_id) = self.project.levels.get(self.level_sel).and_then(|level| {
            level
                .cells
                .iter()
                .find(|cell| cell.x == x && cell.y == y)
                .and_then(|cell| cell.blueprint_id.clone())
        }) else {
            self.status = "That cell has no Blueprint. The picture was not given gameplay.".into();
            return;
        };
        self.remember_anim();
        match bind_blueprint(&mut self.project, &blueprint_id, &set_id) {
            Ok(()) => {
                self.touch_anim();
                self.status =
                    "The Blueprint uses this animation. Its behavior was not changed.".into();
            }
            Err(err) => self.status = err,
        }
    }

    fn slice_selected(&mut self) {
        let Some(asset_id) = self.lib_sel.clone().or_else(|| self.paint_asset.clone()) else {
            self.status = "Select a picture first.".into();
            return;
        };
        let Some(asset) = self.project.asset(&asset_id).cloned() else {
            return;
        };
        let slices = match slice_grid(
            asset.w,
            asset.h,
            self.sheet_w,
            self.sheet_h,
            self.sheet_margin,
            self.sheet_spacing,
        ) {
            Ok(slices) => slices,
            Err(err) => {
                self.status = err;
                return;
            }
        };
        self.remember_anim();
        let Ok(sprite) = create_sprite(
            &mut self.project,
            &format!("{} frames", asset.name),
            self.sheet_w,
            self.sheet_h,
        ) else {
            return;
        };
        let first = self
            .project
            .sprites
            .iter()
            .find(|item| item.id == sprite)
            .map(|item| item.frames[0].id.clone())
            .unwrap_or_default();
        if let Some(part) = self
            .project
            .sprites
            .iter_mut()
            .find(|item| item.id == sprite)
            .and_then(|item| item.frames.first_mut())
            .and_then(|frame| {
                frame.parts.push(nesticles_core::anim::Part {
                    id: nid("part-"),
                    asset_id: asset_id.clone(),
                    x: 0,
                    y: 0,
                    z: 0,
                    visible: true,
                    flip_x: false,
                    flip_y: false,
                    src_x: slices[0].x,
                    src_y: slices[0].y,
                    src_w: slices[0].w,
                    src_h: slices[0].h,
                });
                Some(())
            })
        {
            let _ = part;
        }
        let mut frame_ids = vec![first];
        for slice in slices.iter().skip(1) {
            let Some(copy) =
                duplicate_frame(&mut self.project, &sprite, frame_ids.last().unwrap()).ok()
            else {
                break;
            };
            if let Some(part) = self
                .project
                .sprites
                .iter_mut()
                .find(|item| item.id == sprite)
                .and_then(|item| item.frames.iter_mut().find(|frame| frame.id == copy))
                .and_then(|frame| frame.parts.first_mut())
            {
                part.src_x = slice.x;
                part.src_y = slice.y;
                part.src_w = slice.w;
                part.src_h = slice.h;
                part.asset_id = asset_id.clone();
            }
            frame_ids.push(copy);
        }
        self.sprite_id = Some(sprite.clone());
        self.frame_id = frame_ids.first().cloned();
        if let Ok(set) = create_set(&mut self.project, &asset.name, &sprite) {
            if let Ok(clip) = add_clip(&mut self.project, &set, "idle") {
                for id in &frame_ids {
                    let _ = append_frame_to_clip(&mut self.project, &set, &clip, id, 8);
                }
                self.set_id = Some(set);
                self.clip_id = Some(clip);
            }
        }
        self.unmaker = UnmakerView::Animate;
        self.touch_anim();
        self.status = format!(
            "Sliced {} into {} frames. A one-frame picture stays a still if you delete the extra frames.",
            asset.name,
            frame_ids.len()
        );
    }

    pub(super) fn player_animation_picker(&mut self, ui: &mut egui::Ui) {
        let Some(player_id) = self
            .project
            .levels
            .get(self.level_sel)
            .and_then(|level| level.player_blueprint_id.clone())
        else {
            return;
        };
        let sets: Vec<(String, String)> = self
            .project
            .anim_sets
            .iter()
            .map(|set| (set.id.clone(), set.name.clone()))
            .collect();
        if sets.is_empty() {
            return;
        }
        let current = self
            .project
            .player_blueprints
            .iter()
            .find(|blueprint| blueprint.id == player_id)
            .map(|blueprint| blueprint.anim_set_id.clone())
            .unwrap_or_default();
        let mut choice = current.clone();
        ui.label("Animation");
        egui::ComboBox::from_id_salt("player-anim")
            .selected_text(set_label(&self.project.anim_sets, &choice))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut choice, String::new(), "Still picture");
                for (id, name) in &sets {
                    ui.selectable_value(&mut choice, id.clone(), name);
                }
            });
        if choice != current {
            match bind_player(&mut self.project, &player_id, &choice) {
                Ok(()) => {
                    self.dirty = true;
                    self.status =
                        "The player animation changed. The physics preset did not.".into();
                }
                Err(err) => self.status = err,
            }
        }
    }
}

fn checker(painter: &egui::Painter, rect: Rect, zoom: f32) {
    let step = (8.0 * zoom).max(8.0);
    let mut y = rect.min.y;
    let mut row = 0;
    while y < rect.max.y {
        let mut x = rect.min.x;
        let mut col = 0;
        while x < rect.max.x {
            let fill = if (row + col) % 2 == 0 {
                Color32::from_rgb(210, 196, 176)
            } else {
                Color32::from_rgb(236, 226, 210)
            };
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(x, y),
                    Vec2::new(step.min(rect.max.x - x), step.min(rect.max.y - y)),
                ),
                0.0,
                fill,
            );
            x += step;
            col += 1;
        }
        y += step;
        row += 1;
    }
}

fn hit_part(frame: &nesticles_core::anim::SpriteFrame, x: f32, y: f32) -> Option<String> {
    let mut parts = frame.parts.clone();
    parts.sort_by(|a, b| b.z.cmp(&a.z));
    for part in parts {
        if !part.visible {
            continue;
        }
        let w = if part.src_w == 0 {
            16
        } else {
            part.src_w as i32
        };
        let h = if part.src_h == 0 {
            16
        } else {
            part.src_h as i32
        };
        if x >= part.x as f32
            && y >= part.y as f32
            && x < (part.x + w) as f32
            && y < (part.y + h) as f32
        {
            return Some(part.id);
        }
    }
    None
}

fn sprite_label(sprites: &[SpriteDef], id: &str) -> String {
    sprites
        .iter()
        .find(|sprite| sprite.id == id)
        .map(|sprite| sprite.name.clone())
        .unwrap_or_else(|| "Choose a sprite".into())
}

fn set_label(sets: &[AnimSet], id: &str) -> String {
    if id.is_empty() {
        return "Still picture".into();
    }
    sets.iter()
        .find(|set| set.id == id)
        .map(|set| set.name.clone())
        .unwrap_or_else(|| "Choose an animation".into())
}
