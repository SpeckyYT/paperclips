use crate::{PaperClips, business::Clips, project::{PROJECT_148, PROJECT_211, PROJECT_212, PROJECT_213, PROJECT_215, PROJECT_216}};
use serde::{Deserialize, Serialize};

// max is 100
pub type FinalClips = u8;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct End {
    pub dismantle: Dismantle,
    pub timer1: u16,
    pub timer2: u16,
    pub timer3: u8,
    pub timer4: u16,
    pub timer5: u8,
    pub timer6: u16,
    #[serde(default)]
    pub final_clips: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Dismantle {
    #[default]
    None = 0,
    Probes = 1,
    Swarm = 2,
    Factories = 3,
    Strategy = 4,
    Quantum = 5,
    Processors = 6,
    Memory = 7,
}

impl End {
    #[inline]
    pub fn not_dismantled(&self, stage: Dismantle) -> bool {
        self.dismantle < stage
    }

    #[inline]
    pub fn is_dismantled(&self, stage: Dismantle) -> bool {
        self.dismantle >= stage
    }
}

const QCHIPS_DISMANTLING: [u16; 10] = [10, 60, 100, 130, 150, 160, 165, 169, 172, 174];

impl PaperClips {
    pub fn ending(&mut self) {
        if self.end.is_dismantled(Dismantle::Quantum) {
            self.qchips.chips.iter_mut().for_each(|c| *c = 0.5);
            let dismantled_chips = QCHIPS_DISMANTLING.partition_point(|&threshold| self.end.timer4 >= threshold);
            self.qchips.activated = (QCHIPS_DISMANTLING.len() - dismantled_chips) as _;
            if QCHIPS_DISMANTLING.contains(&self.end.timer4) {
                self.wire.count += Clips::new(1);
            }
            if self.end.timer4 >= 250 {
                self.qchips.q_flag = false;
            }
        }

        if self.projects.is_active(PROJECT_148) {
            self.end.timer1 = self.end.timer1.saturating_add(1);
        }
        if self.projects.is_active(PROJECT_211) {
            self.end.timer2 = self.end.timer2.saturating_add(1);
        }
        if self.projects.is_active(PROJECT_212) {
            self.end.timer3 = self.end.timer3.saturating_add(1);
        }

        if self.projects.is_active(PROJECT_213) {
            self.end.timer4 = self.end.timer4.saturating_add(1);
        }

        if self.projects.is_active(PROJECT_215) {
            self.end.timer5 = self.end.timer5.saturating_add(1);
        }
        if self.projects.is_active(PROJECT_216) && self.wire.count == Clips::new(0) {
            self.end.timer6 = self.end.timer6.saturating_add(1);
        }

        if self.end.timer6 >= 500 && self.milestone_flag == 15 {
            self.threnody.play();
            self.console.push("Universal Paperclips");
            self.milestone_flag += 1;
        }
        if self.end.timer6 >= 600 && self.milestone_flag == 16 {
            self.console.push("a game by Frank Lantz");
            self.milestone_flag += 1;
        }
        if self.end.timer6 >= 700 && self.milestone_flag == 17 {
            self.console.push("combat programming by Bennett Foddy");
            self.milestone_flag += 1;
        }
        if self.end.timer6 >= 800 && self.milestone_flag == 18 {
            self.console.push("'Riversong' by Tonto's Expanding Headband used by kind permission of Malcolm Cecil");
            self.milestone_flag += 1;
        }
        if self.end.timer6 >= 900 && self.milestone_flag == 19 {
            self.console.push("© 2017 Everybody House Games");
            self.milestone_flag += 1;
        }
    }
}