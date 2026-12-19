use eframe::egui::{Image, ImageSource, Pos2, Rect, Scene, TextureOptions, Ui, Vec2, include_image};
use paperclips::Prestige;

use crate::gui::{DrawingState, Gui};

const MAP_IMAGE: ImageSource<'static> = include_image!("../../../assets/artifacts/big map.png");
const MAP_SIZE: Vec2 = Vec2::new(5108.0, 5108.0);
const CROSSHATCH: ImageSource<'static> = include_image!("../../../assets/artifacts/crosshatch.png");
const CROSSHATCH_SIZE: Vec2 = Vec2::new(500.0, 500.0);

const TOP_LEFT_FIRST_UNIVERSE: Vec2 = Vec2::new(54.0, 54.0);

// TODO: correctly display the completed universes
// TODO: display current universe
// TODO: display wandering artifacts
// TODO: display "WORLD 1" "SIM LEVEL 1"

impl Gui {
    pub fn draw_map(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button("Back").clicked() {
                self.drawing_state = DrawingState::Normal;
            }
            ui.label("Tap a visited square to return to it.");
        });

        let available_size = ui.available_size();
        let range_start = available_size.min_elem() / MAP_SIZE.min_elem() * 0.9;

        Scene::new()
        .scroll_zooms(true)
        .zoom_range(range_start..=5.0)
        .show(ui, &mut self.map_rect, |ui| {            
            let zoom = ui
                .layer_transform_to_global(ui.layer_id())
                .map_or(1.0, |transform| transform.scaling);

            Image::new(MAP_IMAGE)
            .texture_options(texture_options(zoom))
            .paint_at(
                ui,
                Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::from(MAP_IMAGE.texture_size().unwrap_or(MAP_SIZE))
                ),
            );
            for x in 0..10 {
                for y in 0..10 {
                    if (x + y) % 2 == 0 {
                        Image::new(CROSSHATCH)
                        .texture_options(texture_options(zoom))
                        .paint_at(ui, crosshatch_rect(x,y))
                    }
                }
            }
        });
    }
}

const fn texture_options(zoom_factor: f32) -> TextureOptions {
    match zoom_factor {
        ..1.0 => TextureOptions::LINEAR,
        1.0.. => TextureOptions::NEAREST,
        _ => TextureOptions::LINEAR, // unreachable in theory
    }
}

fn crosshatch_rect(x_universe: Prestige, y_universe: Prestige) -> Rect {
    let min = Pos2 {
        x: CROSSHATCH_SIZE.x * x_universe as f32 + TOP_LEFT_FIRST_UNIVERSE.x,
        y: CROSSHATCH_SIZE.y * y_universe as f32 + TOP_LEFT_FIRST_UNIVERSE.y,
    };
    Rect::from_min_size(min, CROSSHATCH_SIZE)
}
