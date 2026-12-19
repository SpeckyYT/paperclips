use eframe::egui::{Color32, Frame, Image, Pos2, Rect, Sense, Sides, Theme, Ui, Vec2};
use itertools::Itertools;
use paperclips::artifact::{Artifact, ArtifactKind, MAX_ACTIVE_ARTIFACTS, UnlockedArtifacts};

use crate::gui::Gui;

const UNLOCKED_ARTIFACTS_PER_LINE: usize = MAX_ACTIVE_ARTIFACTS * 3 / 2;

#[inline]
fn calculate_image_size<const IMAGES_PER_LINE: usize>(ui: &mut Ui, grouped: bool) -> f32 {
    let spacing_width = ui.style().spacing.item_spacing.x;
    let available_width = ui.available_width() - spacing_width;
    let inner_group_margin = 6.0;
    let images_per_line = IMAGES_PER_LINE as f32;
    let group_spacings = match grouped {
        true => inner_group_margin * (2.0 * images_per_line + 1.0),
        false => inner_group_margin,
    };
    let total_spacings = spacing_width * (images_per_line + 1.0) + group_spacings;
    (available_width - total_spacings) / images_per_line
}

/// # `(background, foreground)`
#[inline]
const fn artifact_colors(selected: bool, theme: Theme) -> (Color32, Color32) {
    // probably this is possible to just `ui.style().something`, but idk what the right properties are
    match (selected, theme) {
        (false, Theme::Dark) => (Color32::TRANSPARENT, Color32::WHITE),
        (true, Theme::Dark) => (Color32::WHITE, Color32::BLACK),
        (false, Theme::Light) => (Color32::TRANSPARENT, Color32::BLACK),
        (true, Theme::Light) => (Color32::BLACK, Color32::WHITE),
    }
}

#[inline]
fn artifact_image(artifact: &Artifact, image_size: f32, selected: bool, theme: Theme) -> Image<'static> {
    let (bg, fg) = artifact_colors(selected, theme);

    Image::new(artifact.icon.clone())
        .bg_fill(bg)
        .tint(fg)
        .fit_to_exact_size(Vec2::splat(image_size))
        .sense(Sense::click())
}

impl Gui {
    pub fn draw_artifacts_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if pc.artifacts.unlocked_artifacts.is_empty() && pc.artifacts.active_artifacts.is_empty() { return }

        let active_artifacts_image_size = calculate_image_size::<MAX_ACTIVE_ARTIFACTS>(ui, true);
        let unlocked_artifacts_image_size = calculate_image_size::<UNLOCKED_ARTIFACTS_PER_LINE>(ui, false);

        ui.group(|ui| {
            Sides::new().show(ui,
                |ui| {
                    ui.heading("Artifacts");
                },
                |ui| {
                    if ui.button("Map").clicked() {
                        // TODO: open map
                    }
                }
            );

            ui.label("Active Artifacts");
            ui.horizontal(|ui| {
                let active_top_left = ui.next_widget_position();
                for i in 0..MAX_ACTIVE_ARTIFACTS {
                    let current_active_artifact = pc.artifacts.active_artifacts.get(i).copied();

                    let is_selected = current_active_artifact.is_some_and(|artifact| pc.artifacts.selected_artifact == Some(artifact));

                    Frame::group(ui.style())
                    .fill(artifact_colors(is_selected, ui.theme()).0)
                    .show(ui, |ui| {
                        match current_active_artifact {
                            Some(artifact) => {
                                if ui.add(artifact_image(artifact, active_artifacts_image_size, is_selected, ui.theme())).clicked() {
                                    pc.artifacts.select_artifact(artifact);
                                }
                            }
                            None => {
                                // TODO: check why this is a few pixels below the image one
                                let top_left = Pos2::new(ui.next_widget_position().x, active_top_left.y);
                                let bottom_right = top_left + Vec2::splat(active_artifacts_image_size);
                                ui.allocate_rect(Rect { min: top_left, max: bottom_right }, Sense::empty());
                            }
                        }
                    });
                }
            });

            let mut compression_artifacts = UnlockedArtifacts::new();
            let mut alien_artifacts = UnlockedArtifacts::new();
            for &artifact in &pc.artifacts.unlocked_artifacts {
                match artifact.kind {
                    ArtifactKind::Compression => compression_artifacts.push(artifact),
                    ArtifactKind::Alien => alien_artifacts.push(artifact),
                }
            }

            for (label, artifact_group) in [
                ("Compression Artifacts", &compression_artifacts),
                ("Alien Artifacts", &alien_artifacts),
            ] {
                ui.separator();
                ui.label(label);
                ui.group(|ui| {
                    for artifacts_line in &artifact_group.iter().chunks(UNLOCKED_ARTIFACTS_PER_LINE) {
                        ui.horizontal(|ui| {
                            for &artifact in artifacts_line {
                                let is_selected = pc.artifacts.selected_artifact == Some(artifact);
                                if ui.add(artifact_image(artifact, unlocked_artifacts_image_size, is_selected, ui.theme())).clicked() {
                                    pc.artifacts.select_artifact(artifact);
                                }
                            }
                        });
                    }
                });
            }

            if let Some(selected_artifact) = pc.artifacts.selected_artifact {
                ui.separator();

                ui.heading(selected_artifact.title);
                ui.label(selected_artifact.description);

                let is_full = pc.artifacts.active_artifacts.is_full();
                let active_index = pc.artifacts
                    .active_artifacts
                    .iter()
                    .position(|artifact| artifact.index == selected_artifact.index);
                let button_text = match (active_index, is_full) {
                    (None, true) => None,
                    (None, false) => Some("Activate"),
                    (Some(_), _) => Some("Deactivate"),
                };

                if let Some(button_text) = button_text {
                    if ui.button(button_text).clicked() {
                        match active_index {
                            Some(i) => {
                                pc.artifacts.deactivate_artifact(i);
                            }
                            None => {
                                pc.activate_artifact(selected_artifact);
                            }
                        }
                        pc.artifacts.selected_artifact = None;
                    }
                }
            }
        });
    }
}
