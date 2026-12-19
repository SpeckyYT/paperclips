use eframe::egui::{Button, ComboBox, DragValue, Ui};
use paperclips::rng::RngKind;
use strum::IntoEnumIterator;

use crate::gui::Gui;

impl Gui {
    pub fn draw_rng_selector_group(&mut self, ui: &mut Ui) {
        ui.group(|ui| {
            let pc = &mut self.paperclips;

            let label: &str = pc.rng.rng_kind.into();
            ComboBox::from_id_salt("rng_selector")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for iter_rng_kind in RngKind::iter() {
                        ui.selectable_value(
                            &mut pc.rng.rng_kind,
                            iter_rng_kind,
                            {
                                let text: &'static str = iter_rng_kind.into();
                                text
                            },
                        );
                    }
                });
            match &mut pc.rng.rng_kind {
                RngKind::SM64Rng(seed) => {
                    ui.add(DragValue::new(seed).range(0..=u16::MAX));
                }
                _ => {}
            }
        });
    }

    pub fn draw_save_and_load_group(&mut self, ui: &mut Ui) {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                let new_slot = self.save.slots.len();
                ComboBox::from_id_salt("save_slot")
                    .selected_text(format!(
                        "Slot {}",
                        self.save.selected_slot.saturating_add(1)
                    ))
                    .show_ui(ui, |ui| {
                        for slot in 0..=new_slot {
                            let slot_number = slot.saturating_add(1);
                            let text = if slot == new_slot {
                                format!("Slot {slot_number} (new)")
                            } else {
                                format!("Slot {slot_number}")
                            };
                            ui.selectable_value(&mut self.save.selected_slot, slot, text);
                        }
                    });
                self.ensure_selected_save_slot();

                if ui.button("Save").clicked() {
                    self.save_selected_game();
                }
                if ui.button("Load").clicked() {
                    self.load_selected_game();
                }
                if ui
                    .add_enabled(
                        self.save.selected_slot < self.save.slots.len(),
                        Button::new("Delete"),
                    )
                    .clicked()
                {
                    self.delete_selected_save_game();
                }
            });
            if let Some(status) = &self.save.status {
                ui.label(status);
            }
        });
    }
}
