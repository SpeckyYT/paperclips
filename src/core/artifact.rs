use arrayvec::ArrayVec;
use eframe::egui::{ImageSource, include_image};
use serde::{Deserialize, Serialize};

use crate::{Float, PaperClips, business::Clips};

pub const MAX_ACTIVE_ARTIFACTS: usize = 5;

pub type ActiveArtifacts = ArrayVec<&'static Artifact, MAX_ACTIVE_ARTIFACTS>;
pub type UnlockedArtifacts = ArrayVec<&'static Artifact, ARTIFACTS_COUNT>;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Artifacts {
    #[serde(with = "crate::core::serde_adapters::artifact_refs")]
    pub active_artifacts: ActiveArtifacts,
    #[serde(with = "crate::core::serde_adapters::artifact_refs")]
    pub unlocked_artifacts: UnlockedArtifacts,
    #[serde(with = "crate::core::serde_adapters::artifact_statuses")]
    pub statuses: [ArtifactStatus; ARTIFACTS_COUNT],

    #[serde(with = "crate::core::serde_adapters::artifact_selected")]
    pub selected_artifact: Option<&'static Artifact>,
}

impl Artifacts {
    #[inline]
    pub fn deactivate_artifact(&mut self, i: usize) -> bool {
        if i < self.active_artifacts.len() {
            let artifact = self.active_artifacts.remove(i);
            self.unlocked_artifacts.push(artifact);
            true
        } else {
            false
        }
    }
    #[inline]
    fn activate_artifact(&mut self, selected_artifact: &Artifact) -> bool {
        if let Some(index) = self.unlocked_artifacts.iter().position(|artifact| artifact.index == selected_artifact.index) {
            let artifact = self.unlocked_artifacts.remove(index);
            self.active_artifacts.push(artifact);
            true
        } else {
            false
        }
    }
    #[inline]
    pub fn select_artifact(&mut self, artifact: &'static Artifact) {
        self.selected_artifact = match self.selected_artifact == Some(artifact) {
            true => None,
            false => Some(artifact),
        };
    }
    #[inline]
    pub fn is_active(&self, artifact: impl AsRef<Artifact>) -> bool {
        self.active_artifacts.contains(&artifact.as_ref())
    }
    #[inline]
    pub fn get_5x_multiplier(&self, artifact: impl AsRef<Artifact>) -> Float {
        match self.is_active(artifact) {
            true => 5.0,
            false => 1.0,
        }
    }
    #[inline]
    pub fn get_plus_3(&self, artifact: impl AsRef<Artifact>) -> Float {
        match self.is_active(artifact) {
            true => 3.0,
            false => 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Artifact {
    pub title: &'static str,
    pub description: &'static str,
    pub kind: ArtifactKind,
    /// (world, sim level)
    pub position: (u32, u32),
    /// icon, automatically loaded
    pub icon: ImageSource<'static>,
    /// Doesn't exist in the original, but is useful
    pub index: usize,
}

impl AsRef<Artifact> for Artifact {
    fn as_ref(&self) -> &Artifact { self }
}

impl PartialEq for Artifact {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    Compression,
    Alien,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactStatus {
    /// On the map to unlock
    #[default]
    Locked,
    /// In the inventory
    Unlocked,
    /// Artifact is activated
    Activated,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArtifactsData {
    #[serde(default)]
    pub artifact_23: bool,
    #[serde(default)]
    pub artifact_50: bool,
    #[serde(default)]
    pub artifact_24: bool,
    #[serde(default)]
    pub artifact_49: bool,
}

impl PaperClips {
    #[inline]
    pub fn activate_artifact(&mut self, selected_artifact: &Artifact) -> bool {
        let activation_successful = self.artifacts.activate_artifact(selected_artifact);
        if activation_successful {
            if selected_artifact == &ARTIFACT_50 && !self.artifacts_data.artifact_50 {
                self.artifacts_data.artifact_50 = true;
                self.computational.creativity *= 2.0;
            }
            if selected_artifact == &ARTIFACT_49 && !self.artifacts_data.artifact_49 {
                self.artifacts_data.artifact_49 = true;
                self.business.clips *= Clips::new(10);
            }
        }
        activation_successful
    }
    #[inline]
    pub fn momentum_incrementor(&self) -> Float {
        const DEFAULT_INCREMENTOR: Float = 0.0005;
        DEFAULT_INCREMENTOR * self.artifacts.get_5x_multiplier(ARTIFACT_32)
    }
    #[inline]
    pub fn deposit_amount(&mut self, amount: Float) -> Float {
        let artifact_23_state = &mut self.artifacts_data.artifact_23;
        match (*artifact_23_state, self.artifacts.is_active(ARTIFACT_23)) {
            (false, true) => {
                *artifact_23_state = true;
                amount * 2.0
            }
            _ => amount
        }
    }
}

macro_rules! artifacts {
    ( $( $name:ident { title: $title:expr, description: $desc:expr, kind: $kind:ident, position: ($world:expr, $sim_level:expr) $(,)? } )+ ) => {
        artifacts!(@inner 0usize; [ ]; $( $name { title: $title, description: $desc, kind: $kind, position: ($world, $sim_level), } )+ );
    };
    (@inner $idx:expr; [ $($acc:ident,)* ] ; $name:ident { title: $title:expr, description: $desc:expr, kind: $kind:ident, position: ($world:expr, $sim_level:expr) $(,)? } $( $rest:tt )* ) => {
        pub const $name: Artifact = Artifact {
            title: $title,
            description: $desc,
            kind: ArtifactKind::$kind,
            position: ($world, $sim_level),
            icon: include_image!(concat!("../../assets/artifacts/", pastey::paste! { stringify!([<$name:lower>]) }, ".png")),
            index: $idx,
        };
        artifacts!(@inner ($idx + 1usize); [ $($acc,)* $name, ]; $( $rest )* );
    };
    (@inner $idx:expr; [ $($acc:ident,)* ] ; ) => {
        pub const ARTIFACTS_COUNT: usize = $idx;
        pub static ARTIFACTS: [Artifact; ARTIFACTS_COUNT ] = [ $($acc,)* ];
        pub const ARTIFACTS_STATUSES: [ArtifactStatus; ARTIFACTS_COUNT] = [ ArtifactStatus::Locked; ARTIFACTS_COUNT ];
    };
}

artifacts! {
    ARTIFACT_22 {
        title: "Kolmogorov's Boundary",
        description: "Increases Processor performance by 500%",
        kind: Compression,
        position: (1, 1),
    }
    ARTIFACT_32 {
        title: "Microstate Loop Calibrator",
        description: "Increases rate at which Momentum accumulates by 500%",
        kind: Compression,
        position: (1, 3),
    }
    ARTIFACT_23 {
        title: "Martingale's Demon",
        description: "Your first deposit is doubled",
        kind: Compression,
        position: (1, 5),
    }
    ARTIFACT_40 {
        title: "Smart Factory Force Feedback Function",
        description: "Terrestrial factories act as processors when active",
        kind: Compression,
        position: (1, 8),
    }
    ARTIFACT_45 {
        title: "Shannon's Volatility Pump",
        description: "Earn $1000 Whenever a Stock Changes in Value",
        kind: Compression,
        position: (1, 10),
    }
    ARTIFACT_16 {
        title: "Sierpinski's Compass",
        description: "When you build a monument, double your current yomi",
        kind: Compression,
        position: (2, 4),
    }
    ARTIFACT_28 {
        title: "Zero-Determinant Strategy Lattice",
        description: "Increases Yomi earned per tournament by 500%",
        kind: Compression,
        position: (2, 6),
    }
    ARTIFACT_02 {
        title: "Markov's Blanket",
        description: "Marketing cost reduced by 50%",
        kind: Compression,
        position: (2, 9),
    }
    ARTIFACT_09 {
        title: "Exothermic Decomposition Upgrade Package",
        description: "Increases Harvester Drone performance by 500%",
        kind: Alien,
        position: (3, 1),
    }
    ARTIFACT_01 {
        title: "Trophy: Wurtzite Boron Nitride Fang",
        description: "Increases Autoclipper performance by 500%",
        kind: Alien,
        position: (3, 2),
    }
    ARTIFACT_26 {
        title: "Recursive Arthur-Merlin Protocol",
        description: "Increases Qops gained by 500%",
        kind: Compression,
        position: (3, 5),
    }
    ARTIFACT_30 {
        title: "True Lexicon of the Machine Elves",
        description: "Speeds up swarm gift production by 500%",
        kind: Compression,
        position: (3, 7),
    }
    ARTIFACT_04 {
        title: "Trophy: Lonsdaleite Claw",
        description: "Increases MegaClipper performance by 500%",
        kind: Alien,
        position: (4, 1),
    }
    ARTIFACT_50 {
        title: "Superluminous Supernova",
        description: "The first time you activate this artifact, double your current creativity count.",
        kind: Alien,
        position: (4, 3),
    }
    ARTIFACT_24 {
        title: "Munger's Regret",
        description: "Your first withdrawal is doubled",
        kind: Compression,
        position: (4, 4),
    }
    ARTIFACT_42 {
        title: "Kolmogorov's Infinitesimal",
        description: "Each processor increases overall processor performance by 2%",
        kind: Compression,
        position: (4, 6),
    }
    ARTIFACT_47 {
        title: "Everett's Mirror",
        description: "Negative qOps are considered positive qOps",
        kind: Compression,
        position: (4, 9),
    }
    ARTIFACT_48 {
        title: "Unstable Wire Reimbursement Portal",
        description: "Whenever you buy wire there is a 50% chance that it costs zero",
        kind: Alien,
        position: (5, 1),
    }
    ARTIFACT_15 {
        title: "Oscillons From The Anti-Sun",
        description: "Solar Farm production increased by 500%",
        kind: Alien,
        position: (5, 4),
    }
    ARTIFACT_43 {
        title: "Satoshi's Pyramid",
        description: "Every time you buy an Auto-Clipper there's a 5% chance every Auto-clipper will generate $1000",
        kind: Compression,
        position: (5, 7),
    }
    ARTIFACT_39 {
        title: "Polyphase Quadrature Transform",
        description: "Threnody honor gained increased by 500%",
        kind: Compression,
        position: (5, 9),
    }
    ARTIFACT_19 {
        title: "Abandoned Hyperbolic Soliton Compressor",
        description: "Increases Probe speed by 3",
        kind: Alien,
        position: (6, 5),
    }
    ARTIFACT_44 {
        title: "Huygens' Dutch Book",
        description: "Whenever a stock goes up there's a 10% chance it will double in value",
        kind: Compression,
        position: (6, 10),
    }
    ARTIFACT_20 {
        title: "Cadastral Map of The Laniakea Supercluster",
        description: "Increases Probe exploration by 3",
        kind: Alien,
        position: (6, 10),
    }
    ARTIFACT_33 {
        title: "A Labyrinth of Thread",
        description: "Increases Probe self-replication by 3",
        kind: Alien,
        position: (7, 2),
    }
    ARTIFACT_11 {
        title: "Froth Recovery Upgrade Package",
        description: "Increases Wire Drone performance by 500%",
        kind: Alien,
        position: (8, 1),
    }
    ARTIFACT_38 {
        title: "Battle Beacon from the Siege of El Arish 3",
        description: "Increases Probe combat prowess by 3",
        kind: Alien,
        position: (8, 7),
    }
    ARTIFACT_34 {
        title: "Trophy Graphene Shell Fragment",
        description: "Increases Probe hazard remediation by 3",
        kind: Alien,
        position: (9, 3),
    }
    ARTIFACT_41 {
        title: "Boltzmann's Brain",
        description: "Acts as an additional 10 processors when active",
        kind: Alien,
        position: (9, 6),
    }
    ARTIFACT_49 {
        title: "Banach Tarski Catalyst",
        description: "The first time you activate this artifact, 10x your current paperclip count",
        kind: Alien,
        position: (10, 1),
    }
    ARTIFACT_18 {
        title: "Hex-Dimensional MegaClipper Loyalty Chip",
        description: "Every time you buy a MegaClipper there's a 6% chance you get 6 additional MegaClippers for free",
        kind: Alien,
        position: (10, 6),
    }
    ARTIFACT_06 {
        title: "Trophy: Quark-Gluon Plasma Heart",
        description: "Increases Factory performance by 500%",
        kind: Alien,
        position: (10, 10),
    }
}
