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

#[cfg(test)]
mod tests {
    use paperclips::*;
    use paperclips::{project::{PROJECT_2, ProjectStatus}, strategy::strategies::{A100, Strat}};

    #[test]
    fn game_state_round_trips_and_restores_buyable_projects() {
        const TICKS: u128 = 1234;
        const CLIPS: Float = 5678.0;
        const STRATEGY: Strat = A100;

        let mut game = PaperClips::default();
        game.ticks = TICKS;
        game.business.clips = CLIPS;
        game.strategy.pick = &STRATEGY;
        game.projects.statuses[PROJECT_2.index] = ProjectStatus::Buyable;

        let serialized = serde_json::to_string(&game).expect("game state should serialize");
        let mut restored: PaperClips = serde_json::from_str(&serialized).expect("game state should deserialize");
        restored.projects.restore_buyable_projects();

        assert_eq!(restored.ticks, TICKS);
        assert_eq!(restored.business.clips, CLIPS);
        assert_eq!(restored.strategy.pick.index, STRATEGY.index);
        assert_eq!(restored.projects.buyable_projects.len(), 1);
        assert_eq!(
            restored.projects.buyable_projects[0].1.index,
            PROJECT_2.index
        );
    }
}
