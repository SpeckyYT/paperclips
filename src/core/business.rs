use std::collections::VecDeque;

use ethnum::{AsU256, U256};
use serde::{Deserialize, Serialize};

use crate::{Float, PaperClips, Prestige, artifact::{ARTIFACT_18, ARTIFACT_43}, end::Dismantle, util::{floor_to, round_to}};

pub type Clips = U256;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Business {
    /// # funds
    pub funds: Float,
    /// # clips
    /// Total amount of clips produced
    pub clips: Clips,
    /// # unsoldClips
    pub unsold_clips: Clips,
    /// # margin
    /// Price per Clip
    pub margin: Float,
    /// # demand
    pub demand: Float,
    /// # adCost
    pub ad_cost: Float,
    /// # marketingLvl
    pub marketing_lvl: u8,
    /// # marketingEffectiveness
    pub marketing_effectiveness: Float,
    /// # demandBoost
    pub demand_boost: Float,
    /// # prestigeU
    pub prestige_u: Prestige,
    
    /// # revPerSecFlag
    pub rev_per_sec_flag: bool,
    /// # avgSales
    pub avg_sales: Float,
    /// # avgRev
    pub avg_rev: Float,
    /// # income
    pub income: Float,
    /// # incomeTracker
    pub income_tracker: VecDeque<Float>,
    /// # incomeThen
    pub income_then: Float,
    /// # incomeNow
    pub income_now: Float,

    // # clipRateTracker
    // Used as a "run this code once every 100 cycles"
    // Removed for the reason above
    // pub clip_rate_tracker: u8,
    
    // Autoclippers
    /// # autoClipperFlag
    pub clipper_flag: bool,
    /// # clipmakerLevel
    pub clipper_level: Float,
    /// # clipperBoost
    pub clipper_boost: Float,
    /// # clipperCost
    pub clipper_cost: Float,
    /// Not present in the original game, but it's needed due to "Clips" not being a Float 
    pub clipper_fractional_output: Float,
    /// # megaClipperFlag
    pub mega_clipper_flag: bool,
    /// # megaClipperLevel
    pub mega_clipper_level: Float,
    /// # megaClipperBoost
    pub mega_clipper_boost: Float,
    /// # megaClipperCost
    pub mega_clipper_cost: Float,
    /// Not present in the original game, but it's needed due to "Clips" not being a Float 
    pub mega_clipper_fractional_output: Float,

    /// # prevClips
    pub prev_clips: Clips,
    /// # clipRateTemp
    pub clip_rate_temp: Clips,
    /// # clipRate
    pub clip_rate: Clips,

    /// # unusedClips
    pub unused_clips: Clips,
}

impl Default for Business {
    fn default() -> Self {
        Self {
            funds: 0.0,
            clips: Clips::ZERO,
            unsold_clips: Clips::ZERO,
            margin: 0.25,
            demand: 5.0,
            ad_cost: 100.0,
            marketing_lvl: 1,
            marketing_effectiveness: 1.0,
            demand_boost: 1.0,
            prestige_u: 0,

            rev_per_sec_flag: false,
            avg_sales: 0.0,
            avg_rev: 0.0,
            income: 0.0,
            income_tracker: VecDeque::with_capacity(10),
            income_then: 0.0,
            income_now: 0.0,

            clipper_flag: false,
            clipper_level: 0.0,
            clipper_boost: 1.0,
            clipper_fractional_output: 0.0,
            clipper_cost: 5.0,
            mega_clipper_flag: false,
            mega_clipper_level: 0.0,
            mega_clipper_boost: 1.0,
            mega_clipper_fractional_output: 0.0,
            mega_clipper_cost: 500.0,

            prev_clips: Clips::ZERO,
            clip_rate_temp: Clips::ZERO,
            clip_rate: Clips::ZERO,

            unused_clips: Clips::ZERO,
        }
    }
}

impl PaperClips {
    pub fn sell_clips(&mut self, amount: Clips) {
        let amount = self.business.unsold_clips.min(amount);

        let transaction = floor_to(amount.as_f64() * self.business.margin, -3);
        self.business.funds = floor_to(self.business.funds + transaction, -2);
        self.business.income += transaction;
        // clipsSold += amount; // UNUSED
        self.business.unsold_clips -= amount;
    }
    /// Adds clips to `business.clips` and `business.unsold_clips`. Does not subtract wire.
    pub fn create_clips(&mut self, amount: Clips) {
        self.business.clips += amount;
        self.business.unsold_clips += amount;
        self.business.unused_clips += amount;
    }
    pub fn clip_click(&mut self, amount: Clips) {
        if self.end.dismantle >= Dismantle::Strategy {
            self.end.final_clips += 1;
        }

        if self.wire.count > Clips::ZERO {
            let amount = amount.min(self.wire.count);

            self.create_clips(amount.as_u256());
            self.wire.count -= amount;
        }
    }
    pub fn make_clipper(&mut self) {
        if self.business.funds >= self.business.clipper_cost {
            self.business.funds -= self.business.clipper_cost;
            self.business.clipper_level += 1.0;
        }
        if self.artifacts.is_active(ARTIFACT_43) && self.rng.random_bool(0.05, true) {
            self.business.funds += self.business.clipper_level * 1000.0;
        }
        self.business.clipper_cost = (1.1 as Float).powf(self.business.clipper_level) + 5.0;
    }
    pub fn make_mega_clipper(&mut self) {
        if self.business.funds >= self.business.mega_clipper_cost {
            self.business.funds -= self.business.mega_clipper_cost;
            self.business.mega_clipper_level += 1.0;
        }
        if self.artifacts.is_active(ARTIFACT_18) && self.rng.random_bool(0.06, true) {
            self.business.mega_clipper_level += 6.0;
        }
        self.business.mega_clipper_cost = (1.07 as Float).powf(self.business.mega_clipper_level) * 1000.0;
    }
}

impl Business {
    #[inline]
    pub fn collect_clipper_output(&mut self, multiplier: Float) -> Clips {
        Self::collect_fractional_output(
            self.clipper_boost * (self.clipper_level / 100.0) * multiplier,
            &mut self.clipper_fractional_output,
        )
    }

    #[inline]
    pub fn collect_mega_clipper_output(&mut self, multiplier: Float) -> Clips {
        Self::collect_fractional_output(
            self.mega_clipper_boost * (self.mega_clipper_level * 5.0) * multiplier,
            &mut self.mega_clipper_fractional_output,
        )
    }

    #[inline]
    fn collect_fractional_output(rate: Float, remainder: &mut Float) -> Clips {
        let total = *remainder + rate;
        let whole_clips = total.floor();
        *remainder = total - whole_clips;
        whole_clips.as_u256()
    }

    #[inline]
    pub fn buy_ads(&mut self) {
        if self.funds >= self.ad_cost {
            self.marketing_lvl += 1;
            self.funds -= self.ad_cost;
            self.ad_cost *= 2.0;
        }
    }

    #[inline]
    pub fn raise_price(&mut self) {
        self.margin += 0.01;
        self.standardize_margin();

    }
    #[inline]
    pub fn lower_price(&mut self) {
        self.margin -= 0.01;
        self.standardize_margin();
    }
    #[inline]
    pub fn standardize_margin(&mut self) {
        self.margin = round_to(self.margin.max(0.01), -2);
    }

    pub fn update_demand(&mut self) {
        let marketing = (1.1 as Float).powf((self.marketing_lvl - 1) as Float);
        self.demand = 0.8 / self.margin * marketing * self.marketing_effectiveness * self.demand_boost;
        self.demand += self.demand / 10.0 * self.prestige_u as Float;
    }
    #[inline]
    pub fn scaled_demand(&self) -> Float {
        0.7 * self.demand.powf(1.15)
    }
    pub fn calculate_rev(&mut self) {
        self.income_then = self.income_now;
        self.income_now = self.income;

        let income_last_second = round_to(self.income_now - self.income_then, -2);

        self.income_tracker.push_back(income_last_second);
        if self.income_tracker.len() > 10 {
            self.income_tracker.pop_front();
        }

        let sum = round_to(self.income_tracker.iter().sum(), -2);

        
        let chance_of_purchase = if self.unsold_clips == Clips::ZERO { 0.0 } else { (self.demand / 100.0).min(1.0) };
        
        let scaled_demand = self.scaled_demand();
        
        if self.demand > self.unsold_clips.into() {
            let true_avg_rev = sum / self.income_tracker.len() as Float;
            self.avg_rev = true_avg_rev;
            self.avg_sales = self.avg_rev / self.margin;
        } else {
            self.avg_sales = chance_of_purchase * scaled_demand * 10.0;
            self.avg_rev = chance_of_purchase * scaled_demand * self.margin * 10.0;
        }
    }
}
