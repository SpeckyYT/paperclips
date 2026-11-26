use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::gui::Gui;

pub const SAVE_FORMAT_VERSION: u32 = 1;
pub const SAVE_SLOT_COUNT: u8 = 5;

#[derive(Serialize, Deserialize)]
pub struct SaveFile {
    version: u32,
    game: paperclips::PaperClips,
}

impl Gui {
    pub fn save_selected_game(&mut self) {
        let result = (|| {
            let path = save_slot_path(self.save_slot)?;
            let file = SaveFile {
                version: SAVE_FORMAT_VERSION,
                game: self.paperclips.clone(),
            };
            let contents = serde_json::to_vec_pretty(&file)
                .map_err(|error| format!("Could not serialize save: {error}"))?;
            let save_dir = path
                .parent()
                .ok_or_else(|| "Save path has no parent directory.".to_string())?;
            fs::create_dir_all(save_dir)
                .map_err(|error| format!("Could not create save directory: {error}"))?;
            fs::write(&path, contents)
                .map_err(|error| format!("Could not write {}: {error}", path.display()))?;
            Ok::<_, String>(())
        })();

        self.save_status = Some(match result {
            Ok(()) => format!("Saved to slot {}.", self.save_slot),
            Err(error) => format!("Save failed: {error}"),
        });
    }

    pub fn load_selected_game(&mut self) {
        let result = (|| {
            let path = save_slot_path(self.save_slot)?;
            let contents = fs::read(&path)
                .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
            let mut file: SaveFile = serde_json::from_slice(&contents)
                .map_err(|error| format!("Could not parse save: {error}"))?;
            if file.version != SAVE_FORMAT_VERSION {
                return Err(format!(
                    "Unsupported save version {} (expected {}).",
                    file.version, SAVE_FORMAT_VERSION
                ));
            }
            file.game.projects.restore_buyable_projects();
            Ok::<_, String>(file.game)
        })();

        self.save_status = Some(match result {
            Ok(game) => {
                self.paperclips = game;
                format!("Loaded slot {}.", self.save_slot)
            }
            Err(error) => format!("Load failed: {error}"),
        });
    }
}

fn save_slot_path(slot: u8) -> Result<PathBuf, String> {
    if !(1..=SAVE_SLOT_COUNT).contains(&slot) {
        return Err(format!("Invalid save slot: {slot}"));
    }

    std::env::current_dir()
        .map(|path| path.join("saves").join(format!("slot-{slot}.json")))
        .map_err(|error| format!("Could not locate current directory: {error}"))
}
