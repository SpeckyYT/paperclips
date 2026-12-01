use serde::{Deserialize, Serialize};

use crate::Float;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Threnody {
    pub should_play: bool,
    #[serde(default = "default_threnody_cost")]
    pub cost: Float,
}

const fn default_threnody_cost() -> Float { 50_000.0 }

impl Threnody {
    #[inline]
    pub fn play(&mut self) {
        self.should_play = true;
    }
    /// Returns if it should play and will set the variable to false
    #[inline]
    pub fn check(&mut self) -> bool {
        std::mem::take(&mut self.should_play)
    }
}

impl Default for Threnody {
    fn default() -> Self {
        Self {
            should_play: false,
            cost: default_threnody_cost(),
        }
    }
}
