use eframe::egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2,
};
use ethnum::AsU256;
use paperclips::{
    combat::{
        BATTLE_HEIGHT, BATTLE_WIDTH,
        battle_name::BattleName,
        ship::{Status, Team},
    }, end::Dismantle, project::PROJECT_121, util::number_cruncher,
};

use crate::gui::Gui;

impl Gui {
    // #battleCanvasDiv
    pub fn draw_combat_group(&mut self, ui: &mut Ui) {
        let pc = &self.paperclips;

        if !self.paperclips.combat.battle_flag
            || self.paperclips.end.is_dismantled(Dismantle::Probes)
            && self.paperclips.end.timer1 >= 175 { return }

        ui.group(|ui| {
            ui.heading("Combat");
            let battle_name = match &pc.combat.battle_name {
                BattleName::Id(id) => format!("Drifter Attack {id}"),
                BattleName::Name(name) => name.to_string(),
            };
            ui.label(RichText::new(battle_name).strong());
            ui.label(format!("Scale = {:.0}:1", pc.combat.unit_size));
            ui.label(format!(
                "Probe ships: {}    Drifter ships: {}",
                pc.combat.ship_count.0, pc.combat.ship_count.1
            ));

            if pc.projects.is_active(PROJECT_121) && pc.combat.honor_count {
                let (result, sign, color) = if pc.combat.ship_count.0 == 0 {
                    ("DEFEAT", "-", Color32::LIGHT_RED)
                } else {
                    ("VICTORY", "+", Color32::LIGHT_GREEN)
                };
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(result).strong().color(color));
                    ui.label(format!(
                        "{sign}{} honor",
                        number_cruncher(pc.combat.honor_reward.as_u256(), Some(1))
                    ));
                });
            }

            ui.add_space(6.0);
            let width = ui.available_width().min(620.0).max(1.0);
            let height = width * BATTLE_HEIGHT as f32 / BATTLE_WIDTH as f32;
            let (response, painter) =
                ui.allocate_painter(Vec2::new(width, height), Sense::HOVER);
            let rect = response.rect;
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(18, 18, 18));

            for ship in &pc.combat.ships {
                let x = rect.left() + ship.x as f32 / BATTLE_WIDTH as f32 * rect.width();
                let y = rect.top() + ship.y as f32 / BATTLE_HEIGHT as f32 * rect.height();
                let ship_size = (rect.width() / BATTLE_WIDTH as f32 * 2.0).max(2.0);
                let ship_rect =
                    Rect::from_center_size(Pos2::new(x, y), Vec2::splat(ship_size));
                let color = match (ship.team, ship.status) {
                    (Team::Left, Status::Alive) => Color32::WHITE,
                    (Team::Right, Status::Alive) => Color32::from_rgb(235, 80, 65),
                    (_, Status::Dead(_)) => Color32::YELLOW,
                };
                painter.rect(
                    ship_rect,
                    CornerRadius::same(1),
                    color,
                    Stroke::NONE,
                    StrokeKind::Middle,
                );
            }

            painter.text(
                Pos2::new(rect.left() + 5.0, rect.top() + 5.0),
                Align2::LEFT_TOP,
                "PROBES",
                FontId::monospace(9.0),
                Color32::WHITE,
            );
            painter.text(
                Pos2::new(rect.right() - 5.0, rect.top() + 5.0),
                Align2::RIGHT_TOP,
                "DRIFTERS",
                FontId::monospace(9.0),
                Color32::LIGHT_RED,
            );
        });
    }

    // #honorDiv
    pub fn draw_honor_group(&mut self, ui: &mut Ui) {
        if !self.paperclips.projects.is_active(PROJECT_121)
            || self.paperclips.end.is_dismantled(Dismantle::Probes)
            && self.paperclips.end.timer1 >= 190 { return }

        ui.group(|ui| {
            ui.label(format!(
                "Honor: {}",
                number_cruncher(self.paperclips.combat.honor.as_u256(), Some(1))
            ));
        });
    }
}
