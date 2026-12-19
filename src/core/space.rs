use std::time::Instant;
use ethnum::AsU256;
use serde::{Deserialize, Serialize};

use crate::{Float, PaperClips, artifact::{ARTIFACT_19, ARTIFACT_20, ARTIFACT_33, ARTIFACT_34}, business::Clips, combat::Honor, factory::{FACTORY_COST, HARVESTER_COST, WIRE_DRONE_COST}, project::{PROJECT_129, PROJECT_148}, u256};

// powf(10.0, 54.0);
pub const TOTAL_MATTER: Clips = u256!(1_000_000_000_000_000_000_000_000_000_000_000_000_000_000_000_000_000_000);
// powf(10.0, 24.0) * 6000.0;
pub const STARTING_AVAILABLE_MATTER: Clips = Clips::new(10u128.pow(24) * 6000);

pub const PROBE_COST: Clips = Clips::new(10u128.pow(17));

/// # probeXBaseRate
pub const PROBE_X_BASE_RATE: Float = 1750000000000000000.0;

/// # probeHazBaseRate
pub const PROBE_HAZ_BASE_RATE: Float = 0.01;
/// # probeFacBaseRate
pub const PROBE_FAC_BASE_RATE: Float = 0.000001;
/// # probeHarvBaseRate
pub const PROBE_HARV_BASE_RATE: Float = 0.000002;
/// # probeWireBaseRate
pub const PROBE_WIRE_BASE_RATE: Float = 0.000002;
/// # probeDriftBaseRate
pub const PROBE_DRIFT_BASE_RATE: Float = 0.000001;
/// # probeRepBaseRate
pub const PROBE_REP_BASE_RATE: Float = 0.00005;
/// # maxTrustCost
pub const MAX_TRUST_COST: Honor = 91118; // 91117.99

pub const SPAWN_HARVESTER_COST: Float = 2.0 * HARVESTER_COST;
pub const SPAWN_WIRE_DRONE_COST: Float = 2.0 * WIRE_DRONE_COST;

pub type ProbeTrust = u32;

// Mirrors the affordability checks in paperclips/docs/main2.js: spawnFactories, spawnHarvesters, and spawnWireDrones.
fn affordable_spawn_amount(amount: Float, cost: Float, available_clips: Clips) -> Float {
    let available_clips = available_clips.as_f64();
    if amount * cost > available_clips {
        (available_clips / cost).floor()
    } else {
        amount
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ProbeDesign {
    Speed,
    Exploration,
    SelfReplication,
    HazardRemediation,
    FactoryProduction,
    HarvesterProduction,
    WireProduction,
    Combat,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Space {
    /// # spaceFlag
    pub space_flag: bool,

    #[serde(skip)]
    pub hypno_drone_event: Option<Instant>,

    /// # boredomLevel
    pub boredom_level: Float,

    /// # availableMatter
    pub available_matter: Clips,
    /// # foundMatter
    pub found_matter: Clips,
    /// # acquiredMatter
    pub acquired_matter: Float,
    /// # processedMatter
    pub processed_matter: Float,

    /// # probeCount
    pub probe_count: Float,
    pub probe_launch_level: Float,

    /// # probeTrust
    pub probe_trust: ProbeTrust,
    /// # probeTrustCost
    pub probe_trust_cost: Float,
    /// # probeUsedTrust
    pub probe_used_trust: ProbeTrust,
    /// # maxTrust
    pub max_trust: ProbeTrust,

    /// # probeSpeed
    pub probe_speed: ProbeTrust,
    /// # probeNav
    /// "Exploration"
    pub probe_nav: ProbeTrust,
    /// # probeRep
    pub probe_rep: ProbeTrust,
    /// # probeHaz
    pub probe_haz: ProbeTrust,
    /// # probeFac
    pub probe_fac: ProbeTrust,
    /// # probeHarv
    pub probe_harv: ProbeTrust,
    /// # probeWire
    pub probe_wire: ProbeTrust,
    /// # probeCombat
    pub probe_combat: ProbeTrust,

    /// # partialProbeHaz
    pub partial_probe_haz: Float,
    /// # partialProbeSpawn
    pub partial_probe_spawn: Float,

    /// # probesLostHaz
    pub probes_lost_haz: Float,
    /// # probesLostDrift
    pub probes_lost_drift: Float,
    /// # probesLostCombat
    pub probes_lost_combat: Float,
    /// # driftersKilled
    pub drifters_killed: Float,

    /// # drifterCount
    pub drifter_count: Float,
    /// # probeDescendents
    pub probe_descendents: Float,
}

impl Default for Space {
    fn default() -> Self {
        let mut space = Self {
            space_flag: false,

            hypno_drone_event: None,

            boredom_level: 0.0,

            available_matter: STARTING_AVAILABLE_MATTER,
            found_matter: STARTING_AVAILABLE_MATTER,
            acquired_matter: 0.0,
            processed_matter: 0.0,

            probe_count: 0.0,
            probe_launch_level: 0.0,

            probe_trust: 0,
            probe_trust_cost: 0.0,
            probe_used_trust: 0,
            max_trust: 20,

            probe_speed: 0,
            probe_nav: 0,
            probe_rep: 0,
            probe_haz: 0,
            probe_fac: 0,
            probe_harv: 0,
            probe_wire: 0,
            probe_combat: 0,

            partial_probe_haz: 0.0,
            partial_probe_spawn: 0.0,

            probes_lost_haz: 0.0,
            probes_lost_drift: 0.0,
            probes_lost_combat: 0.0,
            drifters_killed: 0.0,

            drifter_count: 0.0,
            probe_descendents: 0.0,
        };
        space.update_probe_trust_cost();
        space
    }
}

impl Space {
    pub fn probe_design_trust_used(&self) -> ProbeTrust {
        self.probe_speed
            + self.probe_nav
            + self.probe_rep
            + self.probe_haz
            + self.probe_fac
            + self.probe_harv
            + self.probe_wire
            + self.probe_combat
    }

    pub fn probe_design_level(&self, design: ProbeDesign) -> ProbeTrust {
        match design {
            ProbeDesign::Speed => self.probe_speed,
            ProbeDesign::Exploration => self.probe_nav,
            ProbeDesign::SelfReplication => self.probe_rep,
            ProbeDesign::HazardRemediation => self.probe_haz,
            ProbeDesign::FactoryProduction => self.probe_fac,
            ProbeDesign::HarvesterProduction => self.probe_harv,
            ProbeDesign::WireProduction => self.probe_wire,
            ProbeDesign::Combat => self.probe_combat,
        }
    }

    #[inline]
    pub fn update_probe_trust_cost(&mut self) {
        self.probe_trust_cost = ((self.probe_trust as Float + 1.0).powf(1.47) * 500.0).floor();
    }
}

impl PaperClips {
    pub fn adjust_probe_design(&mut self, design: ProbeDesign, increase: bool) {
        let current_level = self.space.probe_design_level(design);
        if increase {
            if self.space.probe_design_trust_used() >= self.space.probe_trust.into() {
                return;
            }
        } else if current_level < 1 {
            return;
        }

        let change = if increase { 1 } else { -1 };
        match design {
            ProbeDesign::Speed => self.space.probe_speed = self.space.probe_speed.saturating_add_signed(change),
            ProbeDesign::Exploration => self.space.probe_nav = self.space.probe_nav.saturating_add_signed(change),
            ProbeDesign::SelfReplication => self.space.probe_rep = self.space.probe_rep.saturating_add_signed(change),
            ProbeDesign::HazardRemediation => self.space.probe_haz = self.space.probe_haz.saturating_add_signed(change),
            ProbeDesign::FactoryProduction => self.space.probe_fac = self.space.probe_fac.saturating_add_signed(change),
            ProbeDesign::HarvesterProduction => self.space.probe_harv = self.space.probe_harv.saturating_add_signed(change),
            ProbeDesign::WireProduction => self.space.probe_wire = self.space.probe_wire.saturating_add_signed(change),
            ProbeDesign::Combat => self.space.probe_combat = self.space.probe_combat.saturating_add_signed(change),
        }
        self.space.probe_used_trust = self.space.probe_design_trust_used();
    }

    pub fn increase_probe_trust(&mut self) {
        if self.strategy.yomi < self.space.probe_trust_cost
            || self.space.probe_trust >= self.space.max_trust
        {
            return;
        }

        self.strategy.yomi -= self.space.probe_trust_cost;
        self.space.probe_trust += 1;
        self.space.update_probe_trust_cost();
        self.console.push("WARNING: Risk of value drift increased");
    }

    pub fn increase_max_trust(&mut self) {
        if self.combat.honor >= MAX_TRUST_COST {
            self.combat.honor -= MAX_TRUST_COST;
            self.space.max_trust += 10;
            self.console.push("Maximum trust increased, probe design space expanded");
        }
    }

    pub fn make_probe(&mut self) {
        if self.business.unused_clips <= PROBE_COST {
            return;
        }

        self.business.unused_clips -= PROBE_COST;
        self.space.probe_launch_level += 1.0;
        self.space.probe_count += 1.0;
    }

    pub fn encounter_hazards(&mut self) {
        let boost = (self.space.probe_haz as Float + self.artifacts.get_plus_3(ARTIFACT_34)).powf(1.6);
        let amount = self.space.probe_count * PROBE_HAZ_BASE_RATE / (3.0 * boost + 1.0);
        let amount = amount * if self.projects.is_active(PROJECT_129) { 0.5 } else { 1.0 };

        if amount < 1.0 {
            self.space.partial_probe_haz += amount;
            if self.space.partial_probe_haz >= 1.0 {
                let amount = 1.0 as Float;
                self.space.partial_probe_haz = 0.0;
                self.space.probe_count -= amount.min(self.space.probe_count);
                self.space.probes_lost_haz += amount
            }
        } else {
            let amount = amount.min(self.space.probe_count);
            self.space.probe_count -= amount.min(self.space.probe_count);
            self.space.probes_lost_haz += amount;
        }
    }
    pub fn spawn_factories(&mut self) {
        let desired = self.space.probe_count * PROBE_FAC_BASE_RATE * self.space.probe_fac as Float;
        let amount = affordable_spawn_amount(desired, FACTORY_COST, self.business.unused_clips);
        self.business.unused_clips -= (amount * FACTORY_COST).round().as_u256();
        self.factory.factory_level += amount;
        self.factory.update_max_levels();
    }
    pub fn spawn_harvesters(&mut self) {
        let desired = self.space.probe_count * PROBE_HARV_BASE_RATE * self.space.probe_harv as Float;
        let amount = affordable_spawn_amount(
            desired,
            SPAWN_HARVESTER_COST,
            self.business.unused_clips,
        );
        self.business.unused_clips -= (amount * SPAWN_HARVESTER_COST).round().as_u256();
        self.factory.harvester_level += amount;
        self.factory.update_max_levels();
    }
    pub fn spawn_wire_drones(&mut self) {
        let desired = self.space.probe_count * PROBE_WIRE_BASE_RATE * self.space.probe_wire as Float;
        let amount = affordable_spawn_amount(
            desired,
            SPAWN_WIRE_DRONE_COST,
            self.business.unused_clips,
        );
        self.business.unused_clips -= (amount * SPAWN_WIRE_DRONE_COST).round().as_u256();
        self.factory.wire_drone_level += amount;
        self.factory.update_max_levels();
    }
    pub fn drift(&mut self) {
        let amount = if self.projects.is_active(PROJECT_148) {
            0.0
        } else {
            (self.space.probe_count * PROBE_DRIFT_BASE_RATE * (self.space.probe_trust as Float).powf(1.2))
                .min(self.space.probe_count)
        };
        self.space.probe_count -= amount;
        self.space.drifter_count += amount;
        self.space.probes_lost_drift += amount;
    }
    pub fn spawn_probes(&mut self) {
        let mut next_gen = if self.space.probe_count >= 999999999999999999999999999999999999999999999999.0 {
            0.0
        } else {
            self.space.probe_count * PROBE_REP_BASE_RATE * (self.space.probe_rep as Float + self.artifacts.get_plus_3(ARTIFACT_33))
        };

        // Partial Spawn = early slow growth
        if next_gen > 0.0 && next_gen < 1.0 {
            self.space.partial_probe_spawn += next_gen;
            if self.space.partial_probe_spawn >= 1.0 {
                next_gen = 1.0;
                self.space.partial_probe_spawn = 0.0;
            }
        }

        // Probes Cost Clips
        let next_gen = next_gen.as_u256().min(self.business.unused_clips / PROBE_COST);

        self.business.unused_clips = self.business.unused_clips.saturating_sub(next_gen * PROBE_COST);

        self.space.probe_descendents += next_gen.as_f64();
        self.space.probe_count += next_gen.as_f64();
    }
    pub fn explore_universe(&mut self) {
        let x_rate = self.exploration_rate_per_tick();
        self.space.found_matter += x_rate;
        self.space.available_matter += x_rate;
    }
    pub fn exploration_rate_per_tick(&self) -> Clips {
        let probe_speed = self.space.probe_speed  as Float + self.artifacts.get_plus_3(ARTIFACT_19);
        let probe_nav = self.space.probe_nav as Float + self.artifacts.get_plus_3(ARTIFACT_20);
        let x_rate = self.space.probe_count.floor() * PROBE_X_BASE_RATE * probe_speed * probe_nav;
        x_rate.as_u256().min(TOTAL_MATTER - self.space.found_matter)
    }
}
