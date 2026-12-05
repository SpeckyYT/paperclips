use std::time::{Duration, Instant};

use eframe::egui::{Color32, Frame, RichText, Ui};
use egui_extras::{Column, TableBuilder};
use paperclips::strategy::{Move, StrategyGrid};

use crate::gui::Gui;

const MOVE_FLASH_DURATION: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct StrategyUiState {
    pub grid_hovered: bool,
    pub round_seen: Option<(u8, u8)>,
    pub flash: Option<(Move, Move, Instant)>,
}

impl Gui {
    // #tournamentTable
    pub fn draw_payoff_grid(&mut self, ui: &mut Ui) {
        let strategy = &self.paperclips.strategy;
        let round = (strategy.current_round, strategy.round_counter);
        let grid = strategy.grid;
        if strategy.tourney_in_prog && strategy.round_counter > 0 {
            if self.strategy_ui.round_seen != Some(round) {
                self.strategy_ui.flash = Some((grid.h_move, grid.v_move, Instant::now()));
                self.strategy_ui.round_seen = Some(round);
            }
        } else {
            self.strategy_ui.round_seen = None;
        }

        let flash_moves = self.strategy_ui.flash.and_then(|(h_move, v_move, started)| {
            (started.elapsed() < MOVE_FLASH_DURATION).then_some((h_move, v_move))
        });
        if flash_moves.is_none() {
            self.strategy_ui.flash = None;
        }

        // this is a shit way to detect it
        let has_labels = self.paperclips.strategy.disable_run_button && !self.paperclips.strategy.results_flag;

        let (strat_h, strat_v) = self.paperclips.strategy.fight;
        let StrategyGrid { aa, ab, ba, bb, choice_names: (choice_a, choice_b), .. } = self.paperclips.strategy.grid;

        if has_labels {
            ui.label(strat_h.name);
            ui.label(strat_v.name);
        }

        // #vertPad / #vertStrat / #horizStrat
        TableBuilder::new(ui)
        .id_salt("strat_grid")
        .column(Column::remainder().at_least(75.0).at_most(125.0))
        .columns(Column::auto().at_least(75.0).at_most(125.0), 3)
        .body(|mut body| {
            body.row(20.0, |mut row| {
                row.col(|ui| {
                    ui.label("");
                    ui.label(choice_a);
                    ui.label(choice_b);
                });
                row.col(|ui| {
                    ui.label(choice_a);
                    Self::payoff_label(ui, format!("{aa},{aa}"), flash_moves == Some((Move::A, Move::A)));
                    Self::payoff_label(ui, format!("{ba},{ab}"), flash_moves == Some((Move::B, Move::A)));
                });
                row.col(|ui| {
                    ui.label(choice_b);
                    Self::payoff_label(ui, format!("{ab},{ba}"), flash_moves == Some((Move::A, Move::B)));
                    Self::payoff_label(ui, format!("{bb},{bb}"), flash_moves == Some((Move::B, Move::B)));
                });
            });
        });
    }

    // #tournamentResultsTable
    pub fn draw_strats_results(&mut self, ui: &mut Ui) {
        for (i, &(strat, points)) in self.paperclips.strategy.strats.iter().enumerate() {
            let mut line = RichText::new(format!("{}. {}: {points}", i + 1, strat.name));
            if strat == self.paperclips.strategy.pick {
                line = line.strong();
            }
            ui.label(line);
        }
    }

    fn payoff_label(ui: &mut Ui, text: String, flash: bool) {
        if flash {
            Frame::new()
                .fill(Color32::GRAY)
                .inner_margin(0.0)
                .show(ui, |ui| {
                    ui.label(RichText::new(text).color(Color32::BLACK));
                });
        } else {
            ui.label(text);
        }
    }
}
