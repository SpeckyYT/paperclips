use std::time::Duration;

use eframe::{CreationContext, Storage};
use serde::{Deserialize, Serialize};

use crate::gui::Gui;

const CURRENT_GAME_KEY: &str = "paperclips.current_game";
const SAVE_SLOTS_KEY: &str = "paperclips.save_slots";
// 250 * 100ms
pub const AUTOSAVE_INTERVAL: Duration = Duration::from_secs(25);

#[derive(Clone, Serialize, Deserialize)]
pub struct SaveFile {
    version: u32,
    game: paperclips::PaperClips,
}

#[derive(Default)]
pub struct SaveState {
    pub selected_slot: usize,
    pub status: Option<String>,
    pub(crate) slots: Vec<SaveFile>,
}

impl SaveState {
    pub fn new() -> Self {
        Self {
            selected_slot: 0,
            ..Self::default()
        }
    }
}

impl SaveFile {
    fn new(game: paperclips::PaperClips) -> Self {
        Self { version: 1, game }
    }

    fn into_game(mut self) -> Result<paperclips::PaperClips, String> {
        if self.version != 1 {
            return Err(format!(
                "Unsupported save version {} (expected 1).",
                self.version
            ));
        }
        self.game.projects.restore_buyable_projects();
        Ok(self.game)
    }
}

impl Gui {
    pub fn from_creation_context(cc: &CreationContext<'_>) -> Self {
        let mut gui = Self::default();
        if let Some(storage) = cc.storage {
            gui.restore_persistence(storage);
        }
        gui
    }

    fn restore_persistence(&mut self, storage: &dyn Storage) {
        if let Some(contents) = storage.get_string(CURRENT_GAME_KEY) {
            match serde_json::from_str::<SaveFile>(&contents) {
                Ok(save) => match save.into_game() {
                    Ok(game) => self.paperclips = game,
                    Err(error) => eprintln!("Could not restore autosaved game: {error}"),
                },
                Err(error) => eprintln!("Could not parse autosaved game: {error}"),
            }
        }

        if let Some(contents) = storage.get_string(SAVE_SLOTS_KEY) {
            match deserialize_save_slots(&contents) {
                Ok(slots) => self.save.slots = slots,
                Err(error) => eprintln!("Could not restore save slots: {error}"),
            }
        }
    }

    pub(crate) fn persist(&self, storage: &mut dyn Storage) {
        match serde_json::to_string(&SaveFile::new(self.paperclips.clone())) {
            Ok(contents) => storage.set_string(CURRENT_GAME_KEY, contents),
            Err(error) => eprintln!("Could not serialize autosaved game: {error}"),
        }
        match serde_json::to_string(&self.save.slots) {
            Ok(contents) => storage.set_string(SAVE_SLOTS_KEY, contents),
            Err(error) => eprintln!("Could not serialize save slots: {error}"),
        }
    }

    pub fn save_selected_game(&mut self) {
        if let Err(error) = ensure_save_slot_exists(&self.save.slots, self.save.selected_slot) {
            self.save.status = Some(format!("Save failed: {error}"));
            return;
        }
        let save = SaveFile::new(self.paperclips.clone());
        if self.save.selected_slot == self.save.slots.len() {
            self.save.slots.push(save);
        } else {
            self.save.slots[self.save.selected_slot] = save;
        }
        self.save.status = Some(format!(
            "Saved to slot {}.",
            self.save.selected_slot.saturating_add(1)
        ));
    }

    pub fn ensure_selected_save_slot(&mut self) {
        if let Err(error) = ensure_save_slot_exists(&self.save.slots, self.save.selected_slot) {
            self.save.status = Some(error);
            self.save.selected_slot = self.save.slots.len();
        }
    }

    pub fn load_selected_game(&mut self) {
        let result = self
            .save
            .slots
            .get(self.save.selected_slot)
            .ok_or_else(|| {
                format!(
                    "Invalid save slot: {}",
                    self.save.selected_slot.saturating_add(1)
                )
            })
            .and_then(|slot| slot.clone().into_game());

        self.save.status = Some(match result {
            Ok(game) => {
                self.paperclips = game;
                format!(
                    "Loaded slot {}.",
                    self.save.selected_slot.saturating_add(1)
                )
            }
            Err(error) => format!("Load failed: {error}"),
        });
    }

    pub fn delete_selected_save_game(&mut self) {
        if self.save.selected_slot >= self.save.slots.len() {
            self.save.status = Some(format!(
                "Delete failed: Slot {} is empty.",
                self.save.selected_slot.saturating_add(1)
            ));
            return;
        }

        self.save.slots.remove(self.save.selected_slot);
        self.save.selected_slot = self.save.selected_slot.min(self.save.slots.len());
        self.save.status = Some(format!(
            "Deleted slot {}.",
            self.save.selected_slot.saturating_add(1)
        ));
    }
}

fn ensure_save_slot_exists(
    slots: &[SaveFile],
    selected_slot: usize,
) -> Result<(), String> {
    if selected_slot > slots.len() {
        return Err(format!(
            "Invalid save slot: {}",
            selected_slot.saturating_add(1)
        ));
    }
    Ok(())
}

fn deserialize_save_slots(contents: &str) -> Result<Vec<SaveFile>, String> {
    match serde_json::from_str::<Vec<SaveFile>>(contents) {
        Ok(slots) => Ok(slots),
        Err(current_format_error) => {
            serde_json::from_str::<Vec<Option<SaveFile>>>(contents)
                .map(|slots| slots.into_iter().flatten().collect())
                .map_err(|legacy_format_error| {
                    format!(
                        "{current_format_error}; legacy format: {legacy_format_error}"
                    )
                })
        }
    }
}

#[cfg(test)]
mod tests {
    use paperclips::{
        PaperClips, Ticks, artifact::{ARTIFACT_22, ARTIFACT_32, ArtifactStatus}, business::Clips, project::{PROJECT_2, ProjectStatus}, strategy::strategies::{A100, Strat},
    };

use crate::save::SaveFile;

    #[test]
    fn game_state_round_trips_and_restores_buyable_projects() {
        const TICKS: Ticks = 1234;
        const CLIPS: Clips = Clips::new(5678);
        const STRATEGY: Strat = A100;

        let mut game = PaperClips::default();
        game.ticks = TICKS;
        game.business.clips = CLIPS;
        game.strategy.pick = &STRATEGY;
        game.projects.statuses[PROJECT_2.index] = ProjectStatus::Buyable;
        game.artifacts.active_artifacts.push(&ARTIFACT_22);
        game.artifacts.unlocked_artifacts.push(&ARTIFACT_32);
        game.artifacts.statuses[ARTIFACT_22.index] = ArtifactStatus::Activated;
        game.artifacts.statuses[ARTIFACT_32.index] = ArtifactStatus::Unlocked;
        game.artifacts.selected_artifact = Some(&ARTIFACT_32);

        let serialized = serde_json::to_string(&SaveFile::new(game)).expect("game state should serialize");
        let restored = serde_json::from_str::<SaveFile>(&serialized)
            .expect("game state should deserialize")
            .into_game()
            .expect("save version should be supported");

        assert_eq!(restored.ticks, TICKS);
        assert_eq!(restored.business.clips, CLIPS);
        assert_eq!(restored.strategy.pick.index, STRATEGY.index);
        assert_eq!(restored.projects.buyable_projects.len(), 1);
        assert_eq!(
            restored.projects.buyable_projects[0].1.index,
            PROJECT_2.index
        );
        assert_eq!(
            restored.artifacts.active_artifacts[0].index,
            ARTIFACT_22.index
        );
        assert_eq!(
            restored.artifacts.unlocked_artifacts[0].index,
            ARTIFACT_32.index
        );
        assert_eq!(
            restored.artifacts.statuses[ARTIFACT_22.index],
            ArtifactStatus::Activated
        );
        assert_eq!(
            restored.artifacts.statuses[ARTIFACT_32.index],
            ArtifactStatus::Unlocked
        );
        assert_eq!(
            restored
                .artifacts
                .selected_artifact
                .expect("selected artifact should restore")
                .index,
            ARTIFACT_32.index
        );
    }
}
