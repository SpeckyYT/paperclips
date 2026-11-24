use eframe::egui::{CursorIcon, Response, Sense};

use crate::gui::Gui;

impl Gui {
    pub fn paperclips_button_secret(&mut self, resp: Response) {
        let hover_and_pressed = || {
            if resp.hovered() {
                resp.interact(Sense::click()).ctx.set_cursor_icon(CursorIcon::PointingHand);
            }
            resp.clicked()
        };
        match self.paperclips.business.clips.floor() {
            105.0 if hover_and_pressed() => self.play_video_serio(),
            151.0 if hover_and_pressed() => self.play_la_zucca(),
            _ => {}
        }
    }
}
