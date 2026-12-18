use std::{borrow::Cow, time::{Duration, Instant}};

use eframe::egui::{Color32, ComboBox, CornerRadius, CursorIcon, Frame, Image, Pos2, Rect, RichText, Sense, Sides, Slider, Ui, Vec2};
use egui_extras::{Column, TableBuilder};
use ethnum::AsU256;
use paperclips::{Float, artifact::{ARTIFACT_02, ARTIFACTS, ArtifactKind, MAX_ACTIVE_ARTIFACTS, UnlockedArtifacts}, business::Clips, console::{Console, MAX_MESSAGES_SIZE}, end::Dismantle, factory::{SYNCH_COST, SwarmStatus}, investments::{MAX_STOCKS, Riskiness}, project::{PROJECT_121, PROJECT_127, PROJECT_131, PROJECT_148, ProjectStatus}, qchips::QOPS_FADE_TIME, space::{MAX_TRUST_COST, PROBE_COST, ProbeDesign, TOTAL_MATTER}, strategy::TourneyDisplay, util::{blink, number_and_plural, number_cruncher, time_cruncher}};
use strum::IntoEnumIterator;

use crate::gui::Gui;

// 25 seems to be the right amount of digits.
// When starting space exploration: "0.0000000000000000000000006% of universe explored"
const UNIVERSE_PERCENTAGE_DECIMAL_PLACES: u32 = 25;

pub const INCH_ES: (&str, &str) = ("inch", "inches");

pub mod strategy;
pub mod combat;
pub mod cheat;

impl Gui {
    // #leftColumn
    pub fn draw_make_paperclip(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;
        ui.add_enabled_ui(pc.wire.count >= Clips::new(1), |ui| {
            if ui.button("Make Paperclip").clicked() {
                pc.clip_click(1.as_u256());
            }
        });
    }

    // #businessDiv
    pub fn draw_business_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;
        
        if !pc.human_flag { return }

        ui.group(|ui| {
            ui.heading("Business");
            ui.separator();
            
            ui.label(format!(
                "Available Funds: ${:.2}",
                pc.business.funds
            ));
    
            // #revPerSecDiv
            if pc.business.rev_per_sec_flag {
                ui.label(format!("Avg. Rev. per sec: ${:.2}", pc.business.avg_rev));
                ui.label(format!("Avg. Clips Sold per sec: {:.0}", pc.business.avg_sales));
            }
    
            ui.label(format!(
                "Unsold Inventory: {:.0}",
                pc.business.unsold_clips
            ));
            ui.horizontal(|ui| {
                ui.add_enabled_ui(pc.business.margin > 0.01, |ui| {
                    if ui.button("lower").clicked() {
                        pc.business.lower_price();
                    }
                });
                if ui.button("raise").clicked() {
                    pc.business.raise_price();
                }
                ui.label(format!(
                    "Price per Clip: ${:.2}",
                    pc.business.margin
                ));
            });
            ui.label(format!(
                "Public Demand: {:.0}%",
                pc.business.demand * 10.0
            )); // `* 10.0` is intentional
    
            ui.add_space(10.0);
    
            let new_ad_cost = match pc.artifacts.is_active(ARTIFACT_02) {
                false => pc.business.ad_cost,
                true => pc.business.ad_cost * 0.5,
            };

            ui.horizontal(|ui| {
                ui.add_enabled_ui(
                    pc.business.funds >= new_ad_cost,
                    |ui| {
                        if ui.button("Marketing").clicked() {
                            pc.business.buy_ads();
                        }
                    },
                );
                ui.label(format!("Level: {}", pc.business.marketing_lvl));
            });
            ui.label(format!("Cost: ${}", new_ad_cost));
        });
    }
    
    // #manufacturingDiv
    pub fn draw_manufacturing_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.human_flag { return }

        ui.group(|ui| {
            ui.heading("Manufacturing");
            ui.separator();
    
            ui.label(format!(
                "Clips per Second: {:.0}",
                pc.business.clip_rate
            ));
    
            ui.add_space(10.0);
    
            // #wireBuyerDiv
            if pc.wire.buyer_flag {
                ui.horizontal(|ui| {
                    if ui.button("WireBuyer").clicked() {
                        pc.wire.buyer_status ^= true;
                    }
                    ui.label(match pc.wire.buyer_status {
                        true => "ON",
                        false => "OFF",
                    });
                });
            }
            ui.horizontal(|ui| {
                ui.add_enabled_ui(pc.business.funds >= pc.wire.cost, |ui| {
                    if ui.button("Wire").clicked() {
                        pc.buy_wire();
                    }
                });
                ui.label(number_and_plural(pc.wire.count, INCH_ES));
            });
            ui.label(format!("Cost: ${:.0}", pc.wire.cost));
    
            // #autoClipperDiv
            if pc.business.clipper_flag {
                ui.add_space(10.0);
    
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(pc.business.funds >= pc.business.clipper_cost, |ui| {
                        if ui.button("AutoClippers").clicked() {
                            pc.make_clipper();
                        }
                    });
                    ui.label(format!("{:.0}", pc.business.clipper_level));
                });
                ui.label(format!("Cost: ${:.2}", pc.business.clipper_cost));
            }
    
            // #megaClipperDiv
            if pc.business.mega_clipper_flag {
                ui.add_space(10.0);
    
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(pc.business.funds >= pc.business.mega_clipper_cost, |ui| {
                        if ui.button("MegaClippers").clicked() {
                            pc.make_mega_clipper();
                        }
                    });
                    ui.label(format!("{:.0}", pc.business.mega_clipper_level));
                });
                ui.label(format!("Cost: ${:.2}", pc.business.mega_clipper_cost));
            }
        });
    }
    
    // #compDiv
    pub fn draw_computational_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.computational.comp_flag || pc.end.is_dismantled(Dismantle::Memory) { return }

        ui.group(|ui| {
            let c = &pc.computational;

            ui.heading("Computational Resources");
            ui.separator();

            // #trustDiv
            if pc.human_flag {
                ui.label(format!("Trust: {}", c.trust));
                ui.label(format!("+1 Trust at: {} clips", c.next_trust));
                ui.add_space(10.0);
            }

            // #swarmGiftDiv
            if pc.factory.swarm_flag && !(pc.end.is_dismantled(Dismantle::Swarm) && pc.end.timer2 >= 50) {
                ui.label(format!("Swarm Gifts: {:.0}", pc.factory.swarm_gifts));
            }

            let enable_compute_trust_buttons =
                c.trust > c.processors as i32 + c.memory as i32 || pc.factory.swarm_gifts > 0.0;

            // #processorDisplay
            if pc.end.not_dismantled(Dismantle::Processors) {
                // #memoryDisplay
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(enable_compute_trust_buttons, |ui| {
                        if ui.button("Processors").clicked() {
                            pc.add_processors();
                        }
                    });
                    ui.label(pc.computational.processors.to_string());
                });
            }
            if pc.end.not_dismantled(Dismantle::Memory) {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(enable_compute_trust_buttons, |ui| {
                        if ui.button("Memory").clicked() {
                            pc.add_memory();
                        }
                    });
                    ui.label(pc.computational.memory.to_string());
                });
            }
            let c = &pc.computational;

            ui.add_space(10.0);

            ui.label(format!("Operations: {:.0}/{}", c.operations, c.max_operations()));
            // #creativityDiv
            ui.label(format!("Creativity: {:.0}", c.creativity));
        });
    }

    // #swarmEngine / #swarmSliderDiv
    pub fn draw_swarm_computing_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.factory.swarm_flag || (pc.end.is_dismantled(Dismantle::Swarm) && pc.end.timer2 >= 100) { return }

        ui.group(|ui| {
            ui.heading("Swarm Computing");
            ui.label(format!(
                "Drones: {:.0}",
                (pc.factory.harvester_level + pc.factory.wire_drone_level).floor()
            ));

            // #swarmStatusDiv
            if pc.factory.swarm_status != SwarmStatus::None {
                let status = match pc.factory.swarm_status {
                    SwarmStatus::Active => "Active",
                    SwarmStatus::Hungry => "Hungry",
                    SwarmStatus::Confused => "Confused",
                    SwarmStatus::Bored => "Bored",
                    SwarmStatus::Cold => "Cold",
                    SwarmStatus::Disorganized => "Disorganized",
                    SwarmStatus::Sleeping => "Sleeping",
                    SwarmStatus::None => unreachable!(),
                    SwarmStatus::Lonely => "Lonely",
                    SwarmStatus::NoResponse => "NO RESPONSE...",
                };
                ui.label(format!("Status: {status}"));
            }

            if pc.factory.swarm_status == SwarmStatus::Active {
                // #giftTimer
                let countdown = pc.factory.gift_countdown;
                let remaining = match countdown {
                    Some(countdown) if countdown.is_finite() => {
                        time_cruncher(Duration::from_secs_f64(countdown.max(0.0) / 100.0))
                    }
                    _ => "Paused".to_owned(),
                };
                ui.label(format!("Next gift in {remaining}"));
            }

            let entertain_cost = pc.factory.entertain_cost;
            match pc.factory.swarm_status {
                SwarmStatus::Bored => {
                    // #entertainButtonDiv
                    ui.add_enabled_ui(pc.computational.creativity >= entertain_cost, |ui| {
                        if ui.button("Entertain the Swarm").clicked() {
                            pc.entertain_swarm();
                        }
                    });
                    ui.label(format!("Cost: {entertain_cost:.0} creat"));
                }
                SwarmStatus::Disorganized => {
                    // #synchButtonDiv
                    ui.add_enabled_ui(pc.strategy.yomi >= SYNCH_COST, |ui| {
                        if ui.button("Synchronize the Swarm").clicked() {
                            pc.synch_swarm();
                        }
                    });
                    ui.label(format!("Cost: {SYNCH_COST:.0} yomi"));
                }
                _ => {}
            }

        });
    }

    // #swarmSliderDiv
    pub fn draw_swarm_slider_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.factory.swarm_flag || (pc.end.is_dismantled(Dismantle::Swarm) && pc.end.timer2 >= 150) { return }

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Work");
                ui.add(
                    Slider::new(&mut self.paperclips.factory.swarm_slider, 0.0..=200.0)
                        .show_value(false),
                );
                ui.label("Think");
            });
        });
    }
    
    // #qComputing
    pub fn draw_quantum_computing_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.qchips.q_flag { return }

        ui.group(|ui| {
            const SIZE: f32 = 20.0;
            const SPACING: f32 = 2.0;
    
            ui.heading("Quantum Computing");
            let activated = pc.qchips.activated();
            let size = Vec2::new((SIZE + SPACING) * activated as f32, SIZE);
            let (resp, painter) = ui.allocate_painter(size, Sense::HOVER);
            let base = resp.rect.min;
            // #qChip0 / #qChip1 / #qChip2 / #qChip3 / #qChip4
            // #qChip5 / #qChip6 / #qChip7 / #qChip8 / #qChip9
            for i in 0..activated {
                let x_off = (SIZE + SPACING) * i as f32;
                let pos = base + Vec2::new(x_off, 0.0);
                let rect = Rect::from_min_size(pos, Vec2::splat(SIZE));
                let chip = pc.qchips.chips[i as usize];
                let color = Color32::WHITE.gamma_multiply(chip.clamp(0.0, 1.0) as f32);
                painter.rect_filled(rect, CornerRadius::ZERO, color);
            }
            ui.horizontal(|ui| {
                if pc.end.not_dismantled(Dismantle::Quantum) {
                    if ui.button("Compute").clicked() {
                        pc.quantum_compute();
                    }
                }
                let text = match pc.qchips.qops {
                    Some(qops) => format!("qOps: {qops:.0}"),
                    None => "Need Photonic Chips".to_string(),
                };
                let text_color = ui.style().visuals.text_color();
                let transparency = QOPS_FADE_TIME
                    .saturating_sub(pc.qchips.fade.elapsed())
                    .as_secs_f32()
                    / QOPS_FADE_TIME.as_secs_f32();
                let color = text_color.gamma_multiply(transparency);
                ui.label(RichText::new(text).color(color));
            });
        });
    }
    
    // #projectsDiv
    pub fn draw_projects_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.projects.flag || pc.end.is_dismantled(Dismantle::Memory) { return }
        
        let mut requested_modal = None;

        ui.group(|ui| {
            ui.heading("Projects");
            ui.separator();
    
            let buyable_projects = pc.projects.buyable_projects.clone().into_iter().enumerate();
            // #projectListTop
            for (bpi, (instant, project)) in buyable_projects {
                let affordable = (project.cost.1)(pc);
    
                ui.add_enabled_ui(affordable, |ui| {
                    let mut frame = Frame::group(ui.style()).begin(ui);
    
                    {
                        let ui = &mut frame.content_ui;
                        ui.horizontal(|ui| {
                            ui.label(project.title.to_string(pc));
                            ui.label(project.cost.0.to_string(pc));
                        });
                        ui.label(project.description.to_string(pc));
                    }
    
                    let pj = frame.allocate_space(ui);
                    if pj.hovered() && affordable && pj.enabled() {
                        frame.frame.stroke.color = Color32::GRAY;
                    }
                    if !blink(instant) {
                        frame.frame.stroke.color = Color32::WHITE;
                    }
                    frame.paint(ui);
    
                    if affordable {
                        let pj = pj.interact(Sense::CLICK).on_hover_cursor(CursorIcon::PointingHand);
                        if pj.clicked() {
                            if project.modal.is_some() {
                                requested_modal = Some(project.index);
                            } else {
                                pc.buy_project(bpi);
                            }
                        }
                    }
                });
            }
        });

        if requested_modal.is_some() {
            self.pending_project_modal = requested_modal;
        }

        if let Some(project_id) = self.pending_project_modal {
            let pending_modal = self
                .paperclips
                .projects
                .buyable_projects
                .iter()
                .find(|(_, project)| project.index == project_id)
                .map(|(_, project)| (project.cost.1, project.modal));

            if let Some((can_buy, Some(modal))) = pending_modal && can_buy(&self.paperclips) {
                match modal(&mut self.paperclips, ui) {
                    Some(true) => {
                        self.pending_project_modal = None;
                        if let Some(project_index) = self
                            .paperclips
                            .projects
                            .buyable_projects
                            .iter()
                            .position(|(_, project)| project.index == project_id)
                        {
                            self.paperclips.buy_project(project_index);
                        }
                    }
                    Some(false) => self.pending_project_modal = None,
                    None => {}
                }
            } else {
                self.pending_project_modal = None;
            }
        }
    }
    
    // #investmentEngine
    pub fn draw_investments_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.investments.engine_flag { return }

        ui.group(|ui| {
            ui.heading("Investments");
            ui.separator();
    
            let riskiness = &mut pc.investments.riskiness;
        
            ComboBox::from_label("Riskiness")
                .selected_text(riskiness.name())
                .show_ui(ui, |ui| {
                    for risk in Riskiness::iter() {
                        ui.selectable_value(riskiness, risk, risk.name());
                    }
                });
    
            // #investmentDiv1 / #investmentDiv2
            ui.columns_const(|[left, right]| {
                if left.button("Deposit").clicked() {
                    pc.invest_deposit();
                }
                if left.button("Withdraw").clicked() {
                    pc.invest_withdraw();
                }
                
                right.label(format!("Cash: ${:.2}", pc.investments.bankroll));
                right.label(format!("Stocks: ${:.2}", pc.investments.sec_total()));
                right.label(format!("Total: ${:.2}", pc.investments.port_total()));
            });
    
            const TABLE_HEADINGS: &[&str] = &["Stock", "Amt.", "Price", "Total", "P/L"];
    
            ui.group(|ui| {
                TableBuilder::new(ui)
                    .columns(Column::remainder(), TABLE_HEADINGS.len())
                    .striped(true)
                    .header(15.0, |mut row| {
                        for col in TABLE_HEADINGS {
                            row.col(|ui| { ui.label(*col); });
                        }
                    })
                    .body(|mut body| {
                        let to_fill = MAX_STOCKS - pc.investments.stocks.len();
                        for stock in &pc.investments.stocks {
                            body.row(15.0, |mut row| {
                                row.col(|ui| { ui.label(&*stock.symbol); });
                                row.col(|ui| { ui.label(format!("{}", stock.amount)); });
                                row.col(|ui| { ui.label(format!("{:.0}", stock.price)); });
                                row.col(|ui| { ui.label(format!("{:.0}", stock.total())); });
                                row.col(|ui| { ui.label(format!("{:.0}", stock.profit)); });
                            });
                        }
                        body.rows(15.0, to_fill, |mut row| {
                            for _ in 0..MAX_STOCKS {
                                row.col(|_| {});
                            }
                        });
                    });
            });
            ui.horizontal(|ui| {
                ui.add_enabled_ui(pc.strategy.yomi >= pc.investments.invest_upgrade_cost as Float, |ui| {
                    if ui.button("Upgrade Investment Engine").clicked() {
                        pc.invest_upgrade();
                    }
                });
                ui.label(format!("Level: {}", pc.investments.invest_level));
            });
            // #investmentEngineUpgrade
            ui.label(format!("Cost: {:.0} Yomi", pc.investments.invest_upgrade_cost));
        });
    }
    
    // #strategyEngine
    pub fn draw_strategy_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;
        
        if !pc.strategy.engine_flag || pc.end.is_dismantled(Dismantle::Strategy) { return }

        ui.group(|ui| {
            ui.heading("Strategic Modeling");
            ui.separator();

            let pc = &mut self.paperclips;

            ui.add_enabled_ui(pc.strategy.tourney_in_prog && !pc.strategy.disable_run_button, |ui| {
                ComboBox::from_label("Pick a Strat")
                .selected_text(pc.strategy.pick.name)
                .show_ui(ui, |ui| {
                    for (strat, _) in &pc.strategy.strats {
                        ui.selectable_value(&mut pc.strategy.pick, strat, strat.name);
                    }
                });
                if ui.button("Run").clicked() {
                    pc.run_tourney();
                }
            });

            // #tournamentLabel
            let display_text: Cow<'static, str> = match pc.strategy.tourney_report_display {
                TourneyDisplay::RunTournament => "Pick strategy, run tournament, gain yomi".into(),
                TourneyDisplay::Round => format!("Round: {}", pc.strategy.current_round + 1).into(),
                TourneyDisplay::Results(false) => "TOURNAMENT RESULTS (roll over for grid)".into(),
                TourneyDisplay::Results(true) => "TOURNAMENT RESULTS (roll over for payoff grid)".into(),
            };
            ui.label(display_text);

            // #tournamentStuff / #tournamentTable
            ui.group(|ui| {
                let mut frame = Frame::NONE.begin(ui);
                let f_ui = &mut frame.content_ui;

                // #tournamentResultsTable
                match (self.paperclips.strategy.results_flag, self.strategy_ui.grid_hovered) {
                    (true, true)|(false, true|false) => {
                        self.paperclips.strategy.results_timer = 0;
                        self.draw_payoff_grid(f_ui);
                    }
                    (true, false) => {
                        self.draw_strats_results(f_ui);
                    }
                }
                let resp = frame.end(ui);
                self.strategy_ui.grid_hovered = resp.hovered();
            });

            let pc = &mut self.paperclips;

            ui.label(format!("Yomi: {:.0}", pc.strategy.yomi));

            // #tournamentManagement / #tourneyButton
            ui.add_enabled_ui(!pc.strategy.tourney_in_prog && pc.computational.operations >= pc.strategy.tourney_cost as Float, |ui| {
                if ui.button("New Tournament").clicked() {
                    pc.new_tourney();
                }
            });
            // #autoTourneyControl / #autoTourneyStatusDiv
            if pc.strategy.auto_tourney_flag {
                ui.horizontal(|ui| {
                    if ui.button("AutoTourney").clicked() {
                        pc.strategy.auto_tourney_status ^= true;
                    }
                    ui.label(match pc.strategy.auto_tourney_status {
                        true => "ON",
                        false => "OFF",
                    });
                });
            }
            ui.label(format!("Cost: {:.0} ops", pc.strategy.tourney_cost));
        });
    }

    // #creationDiv
    pub fn draw_creation_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if pc.human_flag || pc.end.timer6 >= 250 { return }

        ui.group(|ui| {
            ui.heading("Manufacturing");
            ui.separator();
    
            // #factoryUpgradeDisplay
            if let Some(next_upgrade) = pc.factory.next_factory_upgrade() {
                ui.small(format!("Next Upgrade at: {} Factories", next_upgrade));
            }
            if pc.end.not_dismantled(Dismantle::Factories) {
                // #clipsPerSecDiv
                ui.label(format!(
                    "Clips per Second: {}",
                    number_cruncher(pc.business.clip_rate, None)
                ));
                // #tothDiv
                if pc.projects.toth_flag() {
                    ui.label(format!("Unused Clips: {}", pc.business.unused_clips));
                }
            }
    
            ui.add_space(10.0);
    
            // #factoryDiv
            if pc.factory.factory_flag && !pc.space.space_flag {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(
                        pc.business.unused_clips >= pc.factory.factory_cost.as_u256(),
                        |ui| {
                            if ui.button("Clip Factory").clicked() {
                                pc.make_factory();
                            }
                        },
                    );
                    ui.label(format!("{:.0}", pc.factory.factory_level));
                });
                {
                    let resp = ui.button("Disassemble All");
                    if resp.clicked() {
                        pc.factory_reboot();
                    }
                    resp.on_hover_text(format!(
                        "+{} clips",
                        number_cruncher(pc.factory.factory_bill.as_u256(), None)
                    ));
                }
                ui.add_space(10.0);
                ui.label(format!(
                    "Cost: {} clips",
                    number_cruncher(pc.factory.factory_cost.as_u256(), Some(1))
                ));
                ui.add_space(10.0);
            }
            // #wireTransDiv
            if !pc.wire.production_flag || pc.end.is_dismantled(Dismantle::Swarm) {
                ui.label(format!("Wire: {}", number_and_plural(pc.wire.count, INCH_ES)));
            }
            // #factoryDivSpace
            if pc.space.space_flag && pc.end.not_dismantled(Dismantle::Factories) {
                ui.label(format!("Factories: {:.0}", pc.factory.factory_level));
            }
        });
    }

    // #wireProductionDiv
    pub fn draw_wire_production_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if pc.human_flag || !pc.wire.production_flag || pc.end.is_dismantled(Dismantle::Swarm) { return }

        ui.group(|ui| {
            ui.heading("Wire Production");
            ui.separator();

            // #droneUpgradeDisplay
            if let Some(next_upgrade) = self.paperclips.factory.next_drone_upgrade() {
                ui.small(format!("Next Upgrade at: {} Drones", next_upgrade));
            }

            ui.label(format!("Available Matter: {} g", self.paperclips.space.available_matter));
            // #mdpsDiv
            ui.label(format!(
                "({} g per sec)",
                number_cruncher(
                    (self.paperclips.exploration_rate_per_tick().as_f64() * 100.0).as_u256(),
                    Some(1)
                )
            ));
            ui.label(format!("Acquired Matter: {} g", self.paperclips.space.acquired_matter));
            ui.label(format!(
                "({} g per sec)",
                number_cruncher(
                    (self.paperclips.factory.acquired_matter_per_tick * 100.0).as_u256(),
                    Some(1)
                )
            ));
            ui.label(format!("Wire: {}", number_and_plural(self.paperclips.wire.count, INCH_ES)));
            ui.label(format!(
                "({} inches per sec)",
                number_cruncher(
                    (self.paperclips.factory.created_wire_per_tick * 100.0).as_u256(),
                    Some(1)
                )
            ));

            match self.paperclips.space.space_flag {
                false => {
                    if self.paperclips.factory.harvester_flag {
                        self.draw_harvester_div(ui);
                        ui.add_space(10.0);
                    }
                    if self.paperclips.factory.wire_drone_flag {
                        self.draw_wire_drone_div(ui);
                        ui.add_space(10.0);
                    }
                }
                true => {
                    // #droneDivSpace
                    ui.label(format!("Harvester Drones: {:.0}", self.paperclips.factory.harvester_level));
                    ui.label(format!("Wire Drones: {:.0}", self.paperclips.factory.wire_drone_level));
                }
            }
        });
    }

    // #harvesterDiv
    pub fn draw_harvester_div(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        // #harvesterMultiButtons
        ui.horizontal(|ui| {
            ui.add_enabled_ui(
                pc.factory.harvester_flag
                    && pc.business.unused_clips >= pc.factory.harvester_cost.as_u256(),
                |ui| {
                    if ui.button("Harvester Drone").clicked() {
                        pc.make_harvester(1);
                    }
                },
            );
        });

        ui.horizontal(|ui| {
            for (title, amount) in [("+10", 10), ("+100", 100), ("+1k", 1000)] {
                ui.add_enabled_ui(
                    pc.factory.harvester_flag
                        && pc.business.unused_clips >= (pc.factory.harvester_cost * amount as Float).as_u256(),
                    |ui| {
                        if ui.button(title).clicked() {
                            pc.make_harvester(amount);
                        }
                    },
                );
            }
        });

        {
            let resp = ui.button("Disassemble All");
            if resp.clicked() {
                pc.harvester_reboot();
            }
            resp.on_hover_text(format!(
                "+{} clips",
                number_cruncher(pc.factory.harvester_bill.as_u256(), None)
            ));
        }

        ui.add_space(10.0);

        ui.label(format!(
            "Cost: {} clips",
            number_cruncher(pc.factory.harvester_cost.as_u256(), Some(1))
        ));
    }

    // #wireDroneDiv
    pub fn draw_wire_drone_div(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        // #wireDroneMultiButtons
        ui.horizontal(|ui| {
            ui.add_enabled_ui(
                pc.factory.wire_drone_flag
                    && pc.business.unused_clips >= pc.factory.wire_drone_cost.as_u256(),
                |ui| {
                    if ui.button("Wire Drone").clicked() {
                        pc.make_wire_drone(1);
                    }
                },
            );
        });

        ui.horizontal(|ui| {
            for (title, amount) in [("+10", 10), ("+100", 100), ("+1k", 1000)] {
                ui.add_enabled_ui(
                    pc.factory.wire_drone_flag
                        && pc.business.unused_clips >= (pc.factory.wire_drone_cost * amount as Float).as_u256(),
                    |ui| {
                        if ui.button(title).clicked() {
                            pc.make_wire_drone(amount);
                        }
                    },
                );
            }
        });

        {
            let resp = ui.button("Disassemble All");
            if resp.clicked() {
                pc.wire_drone_reboot();
            }
            resp.on_hover_text(format!(
                "+{} clips",
                number_cruncher(pc.factory.wire_drone_bill.as_u256(), None)
            ));
        }

        ui.add_space(10.0);

        ui.label(format!(
            "Cost: {} clips",
            number_cruncher(pc.factory.wire_drone_cost.as_u256(), Some(1))
        ));
    }

    // #probeDesignDiv
    pub fn draw_probe_design_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.space.space_flag
            || pc.end.is_dismantled(Dismantle::Probes)
            && pc.end.timer1 >= 150 { return }

        ui.group(|ui| {
            ui.heading("Von Neumann Probe Design");
            ui.separator();

            let trust_used = pc.space.probe_design_trust_used();
            ui.label(format!(
                "Trust: {:.0} / {:.0} ({:.0} Max)",
                trust_used, pc.space.probe_trust, pc.space.max_trust
            ));

            let designs = [
                ("Speed", ProbeDesign::Speed, "Modifies rate of exploration"),
                ("Exploration", ProbeDesign::Exploration, "Rate at which probes gain access to new matter"),
                ("Self-Replication", ProbeDesign::SelfReplication, "Rate at which probes generate more probes (each new probe costs 100 quadrillion clips)"),
                ("Hazard Remediation", ProbeDesign::HazardRemediation, "Reduces damage from dust, junk, radiation, and general entropic decay"),
                ("Factory Production", ProbeDesign::FactoryProduction, "Rate at which probes build factories (each new factory costs 100 million clips)"),
                ("Harvester Drone Production", ProbeDesign::HarvesterProduction, "Rate at which probes spawn Harvester Drones (each new drone costs 2 million clips)"),
                ("Wire Drone Production", ProbeDesign::WireProduction, "Rate at which probes spawn Wire Drones (each new drone costs 2 million clips)"),
            ];

            for (label, design, description) in designs {
                Self::draw_probe_design_row(ui, pc, label, design, description);
            }

            if pc.projects.is_active(PROJECT_131) {
                Self::draw_probe_design_row(
                    ui,
                    pc,
                    "Combat",
                    ProbeDesign::Combat,
                    "Determines offensive and defensive effectiveness in battle",
                );
            }
        });

        let probes_dismantled = pc.end.is_dismantled(Dismantle::Probes);
        let probe_trust_visible = !(probes_dismantled && pc.end.timer1 >= 50);
        let max_trust_visible = pc.projects.is_active(PROJECT_121) && !(probes_dismantled && pc.end.timer1 >= 100);

        ui.horizontal(|ui| {
            if probe_trust_visible {
                ui.vertical(|ui| {
                    ui.add_enabled_ui(
                        pc.strategy.yomi >= pc.space.probe_trust_cost
                            && pc.space.probe_trust < pc.space.max_trust,
                        |ui| {
                            if ui.button("Increase Probe Trust").clicked() {
                                pc.increase_probe_trust();
                            }
                        },
                    );
                    ui.label(format!("Cost: {:.0} yomi", pc.space.probe_trust_cost));
                });
            }
            if max_trust_visible {
                ui.vertical(|ui| {
                    ui.add_enabled_ui(
                        pc.combat.honor >= MAX_TRUST_COST,
                        |ui| {
                            if ui.button("Increase Max Trust").clicked() {
                                pc.increase_max_trust();
                            }
                        },
                    );
                    ui.label(format!("Cost: {} honor", MAX_TRUST_COST));
                });
            }
        });
    }

    fn draw_probe_design_row(
        ui: &mut Ui,
        pc: &mut paperclips::PaperClips,
        label: &str,
        design: ProbeDesign,
        description: &str,
    ) {
        let level = pc.space.probe_design_level(design);
        let can_raise = pc.space.probe_design_trust_used() < pc.space.probe_trust;
        ui.horizontal(|ui| {
            ui.add_enabled_ui(level > 0.0, |ui| {
                if ui.button("<").clicked() {
                    pc.adjust_probe_design(design, false);
                }
            });
            ui.add_enabled_ui(can_raise, |ui| {
                if ui.button(">").clicked() {
                    pc.adjust_probe_design(design, true);
                }
            });
            ui.label(format!("{label}: {level:.0}"))
                .on_hover_text(description);
        });
    }

    // #powerDiv
    pub fn draw_power_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if pc.space.space_flag || !pc.projects.is_active(PROJECT_127) { return }

        ui.group(|ui| {
            ui.heading("Power");
            ui.separator();

            let supply = pc.power_supply();
            let factory = &pc.factory;
            let factory_demand = factory.power_factory_demand();
            let drone_demand = factory.power_drone_demand();
            let demand = factory_demand + drone_demand;
            let performance = if factory.factory_level == 0.0
                && factory.harvester_level == 0.0
                && factory.wire_drone_level == 0.0
            {
                0.0
            } else {
                (factory.pow_mod * 100.0).round()
            };

            ui.label(format!("Factory/Drone Performance: {performance:.0}%"));
            ui.add_space(10.0);
            ui.label(format!("Consumption: {:.0} MWs", (demand * 100.0).round()));
            ui.label(format!("Factories: {:.0} MWs", (factory_demand * 100.0).round()));
            ui.label(format!("Drones: {:.0} MWs", (drone_demand * 100.0).round()));
            ui.add_space(10.0);
            ui.label(format!("Production: {:.0} MWs", (supply * 100.0).round()));

            ui.horizontal(|ui| {
                ui.add_enabled_ui(pc.business.unused_clips >= pc.factory.farm_cost.as_u256(), |ui| {
                    if ui.button("Solar Farm").clicked() {
                        pc.make_farm(1);
                    }
                });
                ui.label(pc.factory.farm_level.to_string());
            });

            // #farmMultiButtons
            ui.horizontal(|ui| {
                for (title, amount) in [("+10", 10), ("+100", 100)] {
                    let cost = pc.factory.farm_batch_cost(amount);
                    ui.add_enabled_ui(pc.business.unused_clips >= cost.as_u256(), |ui| {
                        if ui.button(title).clicked() {
                            pc.make_farm(amount);
                        }
                    });
                }
            });

            {
                let resp = ui.button("Disassemble All Farms");
                if resp.clicked() {
                    pc.farm_reboot();
                }
                resp.on_hover_text(format!(
                    "+{} clips",
                    number_cruncher(pc.factory.farm_bill.as_u256(), None)
                ));
            }

            ui.label(format!(
                "Cost: {} clips",
                number_cruncher(pc.factory.farm_cost.as_u256(), Some(1))
            ));
            ui.add_space(10.0);
            ui.label(format!(
                "Storage: {:.0} / {:.0} MW-seconds",
                pc.factory.stored_power.round(),
                pc.factory.battery_cap()
            ));

            ui.horizontal(|ui| {
                ui.add_enabled_ui(pc.business.unused_clips >= pc.factory.battery_cost.as_u256(), |ui| {
                    if ui.button("Battery Tower").clicked() {
                        pc.make_battery(1);
                    }
                });
                ui.label(pc.factory.battery_level.to_string());
            });

            // #batteryMultiButtons
            ui.horizontal(|ui| {
                for (title, amount) in [("+10", 10), ("+100", 100)] {
                    let cost = pc.factory.battery_batch_cost(amount);
                    ui.add_enabled_ui(pc.business.unused_clips >= cost.as_u256(), |ui| {
                        if ui.button(title).clicked() {
                            pc.make_battery(amount);
                        }
                    });
                }
            });

            {
                let resp = ui.button("Disassemble All Batteries");
                if resp.clicked() {
                    pc.battery_reboot();
                }
                resp.on_hover_text(format!(
                    "+{} clips",
                    number_cruncher(pc.factory.battery_bill.as_u256(), None)
                ));
            }

            ui.label(format!(
                "Cost: {} clips",
                number_cruncher(pc.factory.battery_cost.as_u256(), Some(1))
            ));
        });
    }

    // #spaceDiv
    pub fn draw_space_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if !pc.space.space_flag
            || pc.end.is_dismantled(Dismantle::Probes)
            && pc.end.timer1 >= 150 { return }

        ui.group(|ui| {
            ui.heading("Space Exploration");
            ui.separator();
    
            let percentage_scale = Clips::new(10u128.pow(UNIVERSE_PERCENTAGE_DECIMAL_PLACES));
            let explored = pc.space.found_matter.min(TOTAL_MATTER);
            // TOTAL_MATTER is exactly divisible by this scale; divide first to avoid U256 overflow.
            let matter_per_percentage_unit = TOTAL_MATTER / (Clips::new(100) * percentage_scale);
            let colonized_scaled = explored / matter_per_percentage_unit;
            let colonized_whole = colonized_scaled / percentage_scale;
            let colonized_fraction = colonized_scaled % percentage_scale;
            ui.label(format!(
                "{colonized_whole}.{colonized_fraction:0width$}% of universe explored",
                width = UNIVERSE_PERCENTAGE_DECIMAL_PLACES as usize
            ));
    
            // #probeDiv
            ui.add_enabled_ui(pc.business.unused_clips > PROBE_COST, |ui| {
                if ui.button("Launch Probe").clicked() {
                    pc.make_probe();
                }
            });
            ui.label(format!(
                "Cost: {} clips",
                number_cruncher(PROBE_COST, Some(1))
            ));
            
            ui.add_space(10.0);
    
            ui.label(format!("Launched: {:.0}", pc.space.probe_launch_level));
            ui.label(format!("Descendents: {:.0}", pc.space.probe_descendents));
    
            ui.add_space(10.0);
    
            // #hazardBodyCount
            ui.label(format!(
                "Lost to hazards: ({})",
                number_cruncher(pc.space.probes_lost_haz.floor().as_u256(), Some(1))
            ));
            // #driftBodyCount
            ui.label(format!(
                "Lost to value drift: ({})",
                number_cruncher(pc.space.probes_lost_drift.floor().as_u256(), Some(1))
            ));
            // #combatBodyCount
            ui.label(format!(
                "Lost in combat: ({})",
                number_cruncher(pc.space.probes_lost_combat.floor().as_u256(), Some(1))
            ));
            ui.separator();
            ui.label(format!(
                "Total: {}",
                number_cruncher(pc.space.probe_count.floor().as_u256(), Some(1))
            ));
    
            ui.add_space(10.0);
    
            if pc.combat.battle_flag {
                // #drifterDiv
                ui.label(format!(
                    "Drifters Killed: {}",
                    number_cruncher(pc.space.drifters_killed.floor().as_u256(), Some(1))
                ));
                ui.label(format!(
                    "Drifters: {}",
                    number_cruncher(pc.space.drifter_count.floor().as_u256(), Some(1))
                ));
            }
        });
    }

    // #consoleDiv
    pub fn draw_top_console(&mut self, ui: &mut Ui) {
        if let Some(start) = self.paperclips.space.hypno_drone_event && self.long_blink(ui, start) {
            self.paperclips.space.hypno_drone_event = None;
        }

        let pc = &mut self.paperclips;

        let Console { messages } = &pc.console;
        let to_fill = MAX_MESSAGES_SIZE - messages.len();

        Frame::new()
        .fill(Color32::BLACK)
        .inner_margin(4)
        .outer_margin(0)
        .show(ui, |ui| {
            ui.take_available_width();
            for _ in 0..to_fill {
                ui.add_enabled_ui(false, |ui| {
                    ui.label(RichText::new(".").monospace().color(Color32::GRAY))
                });
            }
            for (i, string) in messages.iter().enumerate() {
                let is_last = i >= messages.len() - 1;
                ui.add_enabled_ui(is_last, |ui| {
                    let (head, color) = match is_last {
                        false => ('.', Color32::GRAY),
                        true => ('>', Color32::WHITE),
                    };
                    let tail = match is_last && (pc.ticks / 25).is_multiple_of(2) {
                        true => '|',
                        false => ' ',
                    };
                    ui.label(RichText::new(format!("{head} {string}{tail}")).color(color).monospace());
                });
            }
        });
    }

    // #prestigeDiv
    pub fn draw_prestige(&mut self, ui: &mut Ui) {
        let pc = &self.paperclips;
        let prestige_u = pc.business.prestige_u + 1;
        let prestige_s = pc.computational.prestige_s + 1;
        if prestige_u > 1 || prestige_s > 1 {
            ui.label(format!("Universe: {prestige_u} / Sim level: {prestige_s}"));
        }
    }

    pub fn draw_cheats_group(&mut self, ui: &mut Ui) {
        ui.group(|ui| {
            ui.heading("Cheats");
            ui.separator();

            self.draw_save_and_load_group(ui);
            self.draw_rng_selector_group(ui);

            ui.add(
                Slider::new(&mut self.cheats.time_speed, 0.1..=10000.0)
                    .text("Time Speed")
                    .step_by(0.1),
            );

            let pc = &mut self.paperclips;

            if ui.button("Free Clips").clicked() {
                pc.cheat_clips();
            }
            if ui.button("Free Money").clicked() {
                pc.cheat_money();
            }
            if ui.button("Free Trust").clicked() {
                pc.cheat_trust();
            }
            if ui.button("Free Ops").clicked() {
                pc.cheat_ops();
            }
            if ui.button("Free Creativity").clicked() {
                pc.cheat_creat();
            }
            if ui.button("Free Yomi").clicked() {
                pc.cheat_yomi();
            }
            if ui.button("Reset Prestige").clicked() {
                pc.reset_prestige();
            }
            if ui.button("Unlock All Artifacts").clicked() {
                pc.reset_artifacts();
                pc.artifacts.unlocked_artifacts.extend(&ARTIFACTS);
            }
            if ui.button("Reset Artifacts").clicked() {
                pc.reset_artifacts();
            }

            if ui.button("Destroy all Humans").clicked() {
                pc.space.hypno_drone_event = Some(Instant::now());
            }
            if ui.button("Free Prestige U").clicked() {
                pc.cheat_prestige_u();
            }
            if ui.button("Free Prestige S").clicked() {
                pc.cheat_prestige_s();
            }
            if ui.button("Set Avail Matter to 0").clicked() {
                pc.zero_matter();
            }
            if ui.button("Start Dismantle Sequence").clicked() {
                pc.end.dismantle = Dismantle::Probes;
                pc.space.space_flag = true;
                pc.end.timer1 = 0;
                pc.end.timer2 = 0;
                pc.end.timer3 = 0;
                pc.end.timer4 = 0;
                pc.end.timer5 = 0;
                pc.projects.statuses[PROJECT_148.index] = ProjectStatus::Bought;
            }

            // cheats that aren't in the original code
            if ui.button("Play Threnody").clicked() {
                self.play_threnody();
            }
            if ui.button("Reset").clicked() {
                self.paperclips.reset();
            }
        });
    }

    pub fn draw_artifacts_group(&mut self, ui: &mut Ui) {
        let pc = &mut self.paperclips;

        if pc.artifacts.unlocked_artifacts.is_empty() && pc.artifacts.active_artifacts.is_empty() { return }

        let spacing_width = ui.style().spacing.item_spacing.x;
        let available_width = ui.available_width() - spacing_width;
        let inner_group_margin = 6.0;
        let total_spacings = spacing_width * (MAX_ACTIVE_ARTIFACTS + 1) as f32 + (inner_group_margin * 2.0 * MAX_ACTIVE_ARTIFACTS as f32);
        let image_size = (available_width - total_spacings) / MAX_ACTIVE_ARTIFACTS as f32;

        ui.group(|ui| {
            Sides::new().show(ui,
                |ui| {
                    ui.heading("Artifacts");
                },
                |ui| {
                    if ui.button("Map").clicked() {
                        // TODO: open map
                    }
                }
            );

            ui.label("Active Artifacts");
            ui.horizontal(|ui| {
                let active_top_left = ui.next_widget_position();
                for i in 0..MAX_ACTIVE_ARTIFACTS {
                    let current_active_artifact = pc.artifacts.active_artifacts.get(i).copied();
                    ui.group(|ui| {
                        match current_active_artifact {
                            Some(artifact) => {
                                let resp = ui.add(
                                    Image::new(artifact.icon.clone())
                                    .fit_to_exact_size(Vec2::splat(image_size))
                                    .sense(Sense::click())
                                );
                                if resp.clicked() {
                                    pc.artifacts.selected_artifact = Some(artifact);
                                }
                            }
                            None => {
                                // TODO: check why this is a few pixels below the image one
                                let top_left = Pos2::new(ui.next_widget_position().x, active_top_left.y);
                                let bottom_right = top_left + Vec2::splat(image_size);
                                ui.allocate_rect(Rect { min: top_left, max: bottom_right }, Sense::empty());
                            }
                        }
                    });
                }
            });

            let mut compression_artifacts = UnlockedArtifacts::new();
            let mut alien_artifacts = UnlockedArtifacts::new();
            for artifact in &pc.artifacts.unlocked_artifacts {
                match artifact.kind {
                    ArtifactKind::Compression => compression_artifacts.push(*artifact),
                    ArtifactKind::Alien => alien_artifacts.push(*artifact),
                }
            }

            for (label, artifact_group) in [
                ("Compression Artifacts", &compression_artifacts),
                ("Alien Artifacts", &alien_artifacts),
            ] {
                ui.separator();
                ui.label(label);
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        for &artifact in artifact_group {
                            if ui.image(artifact.icon.clone()).interact(Sense::click()).clicked() {
                                pc.artifacts.selected_artifact = Some(artifact);
                            }
                        }
                    });
                });
            }

            if let Some(selected_artifact) = pc.artifacts.selected_artifact {
                ui.separator();

                ui.heading(selected_artifact.title);
                ui.label(selected_artifact.description);

                let is_full = pc.artifacts.active_artifacts.is_full();
                let active_index = pc.artifacts
                    .active_artifacts
                    .iter()
                    .position(|artifact| artifact.index == selected_artifact.index);
                let button_text = match (active_index, is_full) {
                    (None, true) => None,
                    (None, false) => Some("Activate"),
                    (Some(_), _) => Some("Deactivate"),
                };

                if let Some(button_text) = button_text {
                    if ui.button(button_text).clicked() {
                        match active_index {
                            Some(i) => {
                                pc.artifacts.deactivate_artifact(i);
                            }
                            None => {
                                pc.activate_artifact(selected_artifact);
                            }
                        }
                        pc.artifacts.selected_artifact = None;
                    }
                }
            }
        });
    }
}
