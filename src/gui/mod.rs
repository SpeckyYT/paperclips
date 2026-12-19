use std::time::Duration;

use eframe::{
    App, Frame, Storage, egui::{CentralPanel, Panel, Rect, ScrollArea, Ui}
};
use ethnum::AsU256;
use paperclips::{PaperClips, end::Dismantle, u256, util::number_cruncher};

use crate::{gui::{cheats::Cheats, groups::strategy::StrategyUiState, threnody::Threnody, update::UpdateTimings}, save::{AUTOSAVE_INTERVAL, SaveState}};

pub const TEN_MS: Duration = Duration::from_millis(10);
pub const FRAME_60FPS: Duration = Duration::from_millis(16);

pub mod update;
pub mod groups;
pub mod blink;
pub mod threnody;
pub mod secrets;
pub mod cheats;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawingState {
    #[default]
    Normal,
    Map,
}

pub struct Gui {
    pub paperclips: PaperClips,
    pub save: SaveState,

    drawing_state: DrawingState,
    map_rect: Rect,

    update_timings: UpdateTimings,

    threnody: Threnody,
    
    strategy_ui: StrategyUiState,
    pending_project_modal: Option<usize>,
    pub cheats: Cheats,
}

impl Default for Gui {
    fn default() -> Self {
        Self {
            paperclips: PaperClips::default(),
            save: SaveState::new(),
            
            drawing_state: DrawingState::default(),
            map_rect: Rect::ZERO,

            update_timings: UpdateTimings::default(),

            threnody: Threnody::default(),
            
            strategy_ui: StrategyUiState::default(),
            pending_project_modal: None,
            cheats: Cheats::default(),
        }
    }
}

impl App for Gui {
    fn save(&mut self, storage: &mut dyn Storage) {
        self.persist(storage);
    }

    fn auto_save_interval(&self) -> Duration { AUTOSAVE_INTERVAL }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        egui_extras::install_image_loaders(ui.ctx());

        let time_budget = ui.input(|i| i.viewport().monitor_refresh_rate)
            .map(|refresh_rate| Duration::from_secs_f32(1.0 / refresh_rate))
            .unwrap_or(FRAME_60FPS)
            .mul_f64(0.80); // spend max 80% of the time on processing game ticks

       self.update_paperclips(ui, time_budget, self.cheats.time_speed);

        Panel::top("console").show(ui, |ui| {
            // #consoleDiv
            self.draw_top_console(ui);
            // #topDiv / #prestigeDiv
            self.draw_prestige(ui);
        });

        // #topDiv
        CentralPanel::default().show(ui, |ui| {
            match self.drawing_state {
                DrawingState::Normal => {
                    ScrollArea::vertical().show(ui, |ui| {
                        let paperclips_count = match (self.paperclips.milestone_flag, self.paperclips.end.dismantle) {
                            (..15, _) => self.paperclips.business.clips,
                            (15.., Dismantle::None) => u256!(29999999999999900000000000000000000000000000000000000000),
                            (15.., Dismantle::Probes) => u256!(29999999999999999999999999999999999999000000000000000000),
                            (15.., Dismantle::Swarm) => u256!(29999999999999999999999999999999999999999999999000000000),
                            (15.., Dismantle::Factories) => u256!(29999999999999999999999999999999999999999999999999999900),
                            // should be (15.., Dismantle::Strategy..) but ranges don't work on enums. since `0..=3` are consumed, doing `_` is equal to `Strategy..`
                            (15.., _) => {
                                let mut clips = u256!(29999999999999999999999999999999999999999999999999999900);
                                clips += self.paperclips.end.final_clips.as_u256();
                                clips
                            },
                        };
                        let resp = ui.heading(format!("Paperclips: {paperclips_count}"))
                            .on_hover_ui(|ui| { ui.label(number_cruncher(paperclips_count, Some(1))); });

                        self.paperclips_button_secret(resp);

                        ui.columns_const(|[left, middle, right]| {
                            // #leftColumn
                            // LEFT COLUMN
                            self.draw_make_paperclip(left);
        
                            // human_flag == true
                            self.draw_business_group(left);
                            self.draw_manufacturing_group(left);
                            // human_flag == false
                            self.draw_creation_group(left);
                            self.draw_wire_production_group(left);
                            self.draw_space_group(left);
        
                            #[cfg(debug_assertions)]
                            {
                                left.add_space(30.0);
                                self.draw_cheats_group(left);
                            }
        
                            // #middleColumn
                            // MIDDLE COLUMN
                            self.draw_computational_group(middle);
                            self.draw_swarm_computing_group(middle);
                            self.draw_swarm_slider_group(middle);
                            self.draw_quantum_computing_group(middle);
                            self.draw_projects_group(middle);
        
                            // #rightColumn
                            // RIGHT COLUMN
                            self.draw_investments_group(right);
                            self.draw_strategy_group(right);
        
                            self.draw_combat_group(right);
                            self.draw_honor_group(right);
                            self.draw_probe_design_group(right);
        
                            self.draw_power_group(right);
                            
                            self.draw_artifacts_group(right);
                        });
                    });
                }
                DrawingState::Map => {
                    self.draw_map(ui);
                }
            }
        });
    }
}

impl Gui {
    pub fn check_threnody(&mut self) {
        if self.paperclips.threnody.check() {
            self.play_threnody();
        }
    }
}
