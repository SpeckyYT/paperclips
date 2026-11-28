use std::time::{Duration, Instant};

use eframe::{
    App, Frame, Storage, egui::{CentralPanel, Panel, ScrollArea, Ui}
};
use kittyaudio::Mixer;
use paperclips::{PaperClips, strategy::Move, util::number_cruncher};

pub const TEN_MS: Duration = Duration::from_millis(10);
pub const FRAME_60FPS: Duration = Duration::from_millis(16);

pub mod groups;
pub mod blink;
pub mod threnody;
pub mod secrets;

pub struct Gui {
    pub paperclips: PaperClips,
    pub save_slot: usize,
    pub save_status: Option<String>,
    pub(crate) save_slots: Vec<Option<crate::save::SaveFile>>,

    audio_mixer: Mixer,

    last_main_update: Instant,
    last_combat_update: Instant,

    strategy_grid_hovered: bool,
    strategy_round_seen: Option<(u8, u8)>,
    strategy_flash: Option<(Move, Move, Instant)>,
}

impl Default for Gui {
    fn default() -> Self {
        Self {
            paperclips: PaperClips::default(),

            audio_mixer: {
                let mixer = Mixer::new();
                mixer.init();
                mixer
            },

            last_main_update: Instant::now(),
            last_combat_update: Instant::now(),
            strategy_grid_hovered: false,
            strategy_round_seen: None,
            strategy_flash: None,
            save_slot: 1,
            save_status: None,
            save_slots: Vec::new(),
        }
    }
}

impl App for Gui {
    fn save(&mut self, storage: &mut dyn Storage) {
        self.persist(storage);
    }

    fn auto_save_interval(&self) -> Duration {
        crate::save::AUTOSAVE_INTERVAL
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        self.update_paperclips(ui);

        Panel::top("console").show(ui, |ui| {
            // #consoleDiv
            self.draw_top_console(ui);
            // #topDiv / #prestigeDiv
            self.draw_prestige(ui);
        });

        // #topDiv
        CentralPanel::default().show(ui, |ui| {
            let resp = ui.heading(format!("Paperclips: {}", self.paperclips.business.clips.round()))
                .on_hover_text(number_cruncher(self.paperclips.business.clips, Some(1)));

            self.paperclips_button_secret(resp);

            ScrollArea::vertical().show(ui, |ui| {
                ui.columns_const(|[left, middle, right]| {
                    // LEFT COLUMN
                    self.draw_make_paperclip(left);

                    match self.paperclips.human_flag {
                        false => {
                            self.draw_creation_group(left);
                            self.draw_wire_production_group(left);
                            if self.paperclips.space.space_flag {
                                self.draw_space_group(left);
                            }
                        },
                        true => {
                            self.draw_business_group(left);
                            self.draw_manufacturing_group(left);
                        }
                    }

                    #[cfg(debug_assertions)]
                    {
                        left.add_space(30.0);
                        self.draw_cheat_group(left);
                    }

                    // MIDDLE COLUMN
                    self.draw_computational_group(middle);
                    if self.paperclips.qchips.q_flag {
                        self.draw_quantum_computing_group(middle);
                    }
                    if self.paperclips.projects.flag {
                        self.draw_projects_group(middle);
                    }

                    // RIGHT COLUMN
                    if self.paperclips.investments.engine_flag {
                        self.draw_investments_group(right);
                    }
                    if self.paperclips.strategy.engine_flag {
                        self.draw_strategy_group(right);
                    }
                    self.draw_combat_group(right); // TODO
                });
            });
        });
    }
}

impl Gui {
    pub fn update_paperclips(&mut self, ui: &mut Ui) {
        macro_rules! update_time {
            ($($prop:ident($time:expr) $code:block)*) => {
                const TOTAL_LOOPS: usize = [$(stringify!($prop)),*].len();
                $(
                    let start = Instant::now();
                    while start.elapsed() < FRAME_60FPS / TOTAL_LOOPS as u32 {
                        if self.$prop.elapsed() >= $time {
                            self.$prop += $time;
                            $code;
                        } else {
                            break
                        }
                    }
                )*
            };
        }
        update_time!{
            last_main_update(TEN_MS) {
                self.paperclips.main_tick();
                self.check_threnody();
            }
            last_combat_update(FRAME_60FPS) {
                self.paperclips.update_combat();
            }
        }

        ui.request_repaint_after(TEN_MS.saturating_sub(self.last_main_update.elapsed()));
    }
    pub fn check_threnody(&mut self) {
        if self.paperclips.threnody.check() {
            self.play_threnody();
        }
    }
}
