use std::time::{Duration, Instant};

use eframe::egui::Ui;
use paperclips::Float;

use crate::gui::{FRAME_60FPS, Gui, TEN_MS};


pub struct UpdateTiming {
    last_run: Instant,
    interval: Duration,
}

impl UpdateTiming {
    #[inline]
    pub fn next_deadline(&self) -> Duration {
        self.interval.saturating_sub(self.last_run.elapsed())
    }
}

macro_rules! update_timings {
    { $($p:ident: $i:expr),+ $(,)? } => {
        pub struct UpdateTimings {
            $($p: UpdateTiming),+
        }
        impl UpdateTimings {
            fn time_until_next(&self) -> Duration {
                [ $(self.$p.next_deadline()),+ ]
                .into_iter()
                .min()
                .unwrap() // unreachable, since `[ $($p),+ ]` is guaranteed to contain at least one element
            }
        }
        impl Default for UpdateTimings {
            fn default() -> Self {
                let last_run = Instant::now();
                UpdateTimings {
                    $( $p: UpdateTiming { last_run, interval: $i } ),+
                }
            }
        }
    };
}
update_timings! {
    main: TEN_MS,
    combat: FRAME_60FPS,
}

impl Gui {
    pub fn update_paperclips(&mut self, ui: &mut Ui, time_budget: Duration, multiplier: Float) {
        macro_rules! update_time {
            ($budget:expr, $( $name:ident($update_timing:expr) $code:block )+ ) => {{
                let frame_start = Instant::now();
                while frame_start.elapsed() < $budget {
                    let now = Instant::now();
                    let mut next_deadline: Option<Instant> = None;
                    $(
                        let $name = $update_timing.last_run + $update_timing.interval.div_f64(multiplier);
                        if $name <= now && next_deadline.map_or(true, |scheduled| $name < scheduled) {
                            next_deadline = Some($name);
                        }
                    )+
                    let Some(deadline) = next_deadline else { break; };
                    $(
                        if deadline == $name {
                            $update_timing.last_run = $name;
                            $code;
                        } else
                    )+
                    {
                        unreachable!("selected update deadline has no matching event");
                    }
                }
            }};
        }

        update_time!(
            time_budget,

            main_update(self.update_timings.main) {
                self.paperclips.main_tick();
                self.check_threnody();
            }
            combat_update(self.update_timings.combat) {
                self.paperclips.update_combat();
            }
        );

        ui.request_repaint_after(self.update_timings.time_until_next());
    }
}
