use ethnum::AsU256;
use serde::{Deserialize, Serialize};

use crate::{artifact::ARTIFACT_48, business::Clips, core::{Float, PaperClips}, rng::PCRng};

// soft max is 250
pub type PriceTimer = u8;
// soft max is 15
pub type WirePurchase = u8;
// max is 173250
pub type WireSupply = u32;
// is expected to overflow in 907 years with u32, since it updates 1.5% of the times every 100ms (but not guaranteed)
pub type PriceCounter = u32;

const WIRE_BUYER_CLIP_RATE_MULTIPLIER: f64 = 0.015; // 1 second / 100 ticks + 5% (the 5% isn't really required) 

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Wire {
    /// # wirePriceTimer
    pub price_timer: PriceTimer,
    /// # wireBasePrice
    pub base_price: Float,
    /// # wirePriceCounter
    pub price_counter: PriceCounter,
    /// # wireCost
    pub cost: Float,
    /// # wire
    pub count: Clips,
    /// # wireSupply
    pub supply: WireSupply,
    /// # wirePurchase
    pub purchase: WirePurchase,
    /// # wireBuyerFlag
    /// If the wire buyer is usable
    pub buyer_flag: bool,
    /// # wireBuyerStatus
    /// If the wire buyers is active
    pub buyer_status: bool,
    /// # wireProductionFlag
    pub production_flag: bool,
}

impl Default for Wire {
    fn default() -> Self {
        Self {
            price_timer: 0,
            base_price: 20.0,
            price_counter: 0,
            cost: 20.0,
            count: Clips::new(1000),
            supply: 1000,
            purchase: 0,
            buyer_flag: false,
            buyer_status: true,
            production_flag: false,
        }
    }
}

impl Wire {
    pub fn adjust_wire_price(&mut self, rng: &mut PCRng) {
        self.price_timer = self.price_timer.saturating_add(1);

        if self.price_timer >= 250 && self.base_price > 15.0 {
            self.base_price *= 0.999; 
            self.price_timer = 0;
        }

        let wire_adjust = 6.0 * (self.price_counter as Float).sin();
        let new_cost = self.base_price + wire_adjust;

        let best_rng = rng.is_best() && new_cost < self.cost;
        let worst_rng = rng.is_worst() && new_cost > self.cost;
        
        if best_rng || worst_rng || rng.random_bool(0.015, false) {
            self.price_counter += 1;
            self.cost = new_cost;
        }
    }

    // toggle_wire_buyer()
}

impl PaperClips {
    pub fn buy_wire(&mut self) {
        if self.business.funds >= self.wire.cost {
            self.wire.price_timer = 0;
            self.wire.count += self.wire.supply.as_u256();
            self.business.funds -= match self.artifacts.is_active(ARTIFACT_48) {
                true if self.rng.random_bool(0.5, true) => 0.0,
                _ => self.wire.cost,
            };
            self.wire.purchase = self.wire.purchase.saturating_add(1);
            self.wire.base_price += 0.05;
            // update wire
            // update funds
        }
    }
    pub fn wire_buyer(&mut self) {
        loop {
            let wire_buyer_enabled = self.human_flag && self.wire.buyer_flag && self.wire.buyer_status;
            let running_out_of_clips = self.wire.count == Clips::new(0) || Float::from(self.wire.count) - Float::from(self.business.clip_rate) * WIRE_BUYER_CLIP_RATE_MULTIPLIER <= 0.0;
            if wire_buyer_enabled && running_out_of_clips {
                self.buy_wire();
            } else {
                break
            }
        }
    }
}
