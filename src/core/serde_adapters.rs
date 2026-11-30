pub(crate) mod combat_battle_numbers {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::{
        combat::{BattleID, battle_name::BattleNumbers},
        combat::battle_name::BATTLE_NAMES,
    };

    pub fn serialize<S>(value: &BattleNumbers, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.as_slice().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BattleNumbers, D::Error>
    where
        D: Deserializer<'de>,
    {
        let numbers = Vec::<BattleID>::deserialize(deserializer)?;
        numbers.try_into().map_err(|numbers: Vec<BattleID>| {
            serde::de::Error::custom(format!(
                "expected {} battle name counters, found {}",
                BATTLE_NAMES.len(),
                numbers.len()
            ))
        })
    }
}

pub(crate) mod strategy_choice_names {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::strategy::CHOICE_NAMES;

    pub fn serialize<S>(
        value: &(&'static str, &'static str),
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        CHOICE_NAMES
            .iter()
            .position(|names| names == value)
            .ok_or_else(|| serde::ser::Error::custom("unknown strategy choice names"))?
            .serialize(serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<(&'static str, &'static str), D::Error>
    where
        D: Deserializer<'de>,
    {
        let index = usize::deserialize(deserializer)?;
        CHOICE_NAMES
            .get(index)
            .copied()
            .ok_or_else(|| serde::de::Error::custom("invalid strategy choice names index"))
    }
}

pub(crate) mod strategy_strats {
    use arrayvec::ArrayVec;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::strategy::strategies::{ALL_STRATS, STRAT_COUNT, Strat};

    pub fn serialize<S>(
        value: &ArrayVec<(&'static Strat, u16), STRAT_COUNT>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value
            .iter()
            .map(|(strat, score)| (strat.index, *score))
            .collect::<Vec<_>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<ArrayVec<(&'static Strat, u16), STRAT_COUNT>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let saved = Vec::<(usize, u16)>::deserialize(deserializer)?;
        let mut strats = ArrayVec::new();
        for (index, score) in saved {
            let strat = ALL_STRATS
                .get(index)
                .ok_or_else(|| serde::de::Error::custom("invalid strategy index"))?;
            strats
                .try_push((strat, score))
                .map_err(|_| serde::de::Error::custom("too many saved strategies"))?;
        }
        Ok(strats)
    }
}

pub(crate) mod strategy_fight {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::strategy::strategies::{ALL_STRATS, Strat};

    pub fn serialize<S>(
        value: &(&'static Strat, &'static Strat),
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        (value.0.index, value.1.index).serialize(serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<(&'static Strat, &'static Strat), D::Error>
    where
        D: Deserializer<'de>,
    {
        let (left, right) = <(usize, usize)>::deserialize(deserializer)?;
        let left = ALL_STRATS
            .get(left)
            .ok_or_else(|| serde::de::Error::custom("invalid left strategy index"))?;
        let right = ALL_STRATS
            .get(right)
            .ok_or_else(|| serde::de::Error::custom("invalid right strategy index"))?;
        Ok((left, right))
    }
}

pub(crate) mod strategy_pick {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::strategy::strategies::{ALL_STRATS, Strat};

    pub fn serialize<S>(value: &&'static Strat, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.index.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<&'static Strat, D::Error>
    where
        D: Deserializer<'de>,
    {
        let index = usize::deserialize(deserializer)?;
        ALL_STRATS
            .get(index)
            .ok_or_else(|| serde::de::Error::custom("invalid picked strategy index"))
    }
}

pub(crate) mod project_statuses {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::project::{PROJECTS_COUNT, ProjectStatus};

    pub fn serialize<S>(
        value: &[ProjectStatus; PROJECTS_COUNT],
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.as_slice().serialize(serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<[ProjectStatus; PROJECTS_COUNT], D::Error>
    where
        D: Deserializer<'de>,
    {
        let statuses = Vec::<ProjectStatus>::deserialize(deserializer)?;
        statuses.try_into().map_err(|statuses: Vec<ProjectStatus>| {
            serde::de::Error::custom(format!(
                "expected {PROJECTS_COUNT} project statuses, found {}",
                statuses.len()
            ))
        })
    }
}

pub(crate) mod artifact_refs {
    use arrayvec::ArrayVec;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::artifact::{ARTIFACTS, Artifact};

    pub fn serialize<S, const N: usize>(
        value: &ArrayVec<&'static Artifact, N>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value
            .iter()
            .map(|artifact| artifact.index)
            .collect::<Vec<_>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D, const N: usize>(
        deserializer: D,
    ) -> Result<ArrayVec<&'static Artifact, N>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let indices = Vec::<usize>::deserialize(deserializer)?;
        let mut artifacts = ArrayVec::new();
        for index in indices {
            let artifact = ARTIFACTS
                .get(index)
                .ok_or_else(|| serde::de::Error::custom("invalid artifact index"))?;
            artifacts
                .try_push(artifact)
                .map_err(|_| serde::de::Error::custom("too many saved artifacts"))?;
        }
        Ok(artifacts)
    }
}

pub(crate) mod artifact_selected {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::artifact::{ARTIFACTS, Artifact};

    pub fn serialize<S>(
        value: &Option<&'static Artifact>,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.map(|artifact| artifact.index).serialize(serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<Option<&'static Artifact>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<usize>::deserialize(deserializer)?
            .map(|index| {
                ARTIFACTS
                    .get(index)
                    .ok_or_else(|| serde::de::Error::custom("invalid selected artifact index"))
            })
            .transpose()
    }
}

pub(crate) mod artifact_statuses {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::core::artifact::{ARTIFACTS_COUNT, ArtifactStatus};

    pub fn serialize<S>(
        value: &[ArtifactStatus; ARTIFACTS_COUNT],
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.as_slice().serialize(serializer)
    }

    pub fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<[ArtifactStatus; ARTIFACTS_COUNT], D::Error>
    where
        D: Deserializer<'de>,
    {
        let statuses = Vec::<ArtifactStatus>::deserialize(deserializer)?;
        statuses.try_into().map_err(|statuses: Vec<ArtifactStatus>| {
            serde::de::Error::custom(format!(
                "expected {ARTIFACTS_COUNT} artifact statuses, found {}",
                statuses.len()
            ))
        })
    }
}
