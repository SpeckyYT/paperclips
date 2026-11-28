#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use eframe::{run_native, NativeOptions};

use crate::{gui::Gui, setup::init_setup};

pub mod gui;
pub mod setup;
pub mod save;

fn main() {
    init_setup();

    run_native(
        "paperclips",
        NativeOptions {
            ..Default::default()
        },
        Box::new(|cc| {
            let gui = Gui::from_creation_context(cc);
            Ok(Box::new(gui))
        })
    ).unwrap();
}
