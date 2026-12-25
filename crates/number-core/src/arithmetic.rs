use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::difficulty::DifficultyStage;

/// Arithmetic learning mode. MVP implements `Addition`; `Subtraction` is built into
/// the shared problem & group architecture for the next phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MathMode {
    #[default]
    Addition,
    Subtraction,
}

impl MathMode {
    pub fn operator_symbol(self) -> &'static str {
        match self {
            Self::Addition => "+",
            Self::Subtraction => "−",
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Addition => "mode-addition",
            Self::Subtraction => "mode-subtraction",
        }
    }
}

/// Logical role of an interactive item group (e.g. a plate on the kitchen table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupRole {
    /// Holds starting items that can be moved out (e.g. Plate 1 & Plate 2 in addition, or Plate 1 in subtraction).
    Source,
    /// Receives moved items representing the result (e.g. Plate 3 in addition).
    Target,
    /// Receives removed/taken-away items (used for future subtraction visualization).
    Discard,
}

/// Identifier for one of the 3 visual groups in a scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GroupId(pub u8);

impl GroupId {
    pub const GROUP_1: Self = Self(0);
    pub const GROUP_2: Self = Self(1);
    pub const GROUP_3: Self = Self(2);
}

/// Specification of one group's starting state for a round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemGroupSpec {
    pub id: GroupId,
    pub role: GroupRole,
    pub initial_count: u8,
    pub capacity: u8,
}

/// A single generated arithmetic problem with both numeric metadata and visual group setup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArithmeticProblem {
    pub mode: MathMode,
    pub left: u8,
    pub right: u8,
    pub answer: u8,
    pub groups: [ItemGroupSpec; 3],
}

impl ArithmeticProblem {
    /// Builds an addition problem `left + right = answer` where `left + right <= 10`.
    pub fn addition(left: u8, right: u8) -> Self {
        let answer = left.saturating_add(right);
        Self {
            mode: MathMode::Addition,
            left,
            right,
            answer,
            groups: [
                ItemGroupSpec {
                    id: GroupId::GROUP_1,
                    role: GroupRole::Source,
                    initial_count: left,
                    capacity: 10,
                },
                ItemGroupSpec {
                    id: GroupId::GROUP_2,
                    role: GroupRole::Source,
                    initial_count: right,
                    capacity: 10,
                },
                ItemGroupSpec {
                    id: GroupId::GROUP_3,
                    role: GroupRole::Target,
                    initial_count: 0,
                    capacity: 10,
                },
            ],
        }
    }

    /// Builds a subtraction problem `left - right = answer` (`right <= left <= 10`) using the
    /// same 3-group model (Plate 1 starts with `left`, Plate 2 acts as Discard for `right`, Plate 3 Target).
    pub fn subtraction(left: u8, right: u8) -> Self {
        let clamped_right = right.min(left);
        let answer = left - clamped_right;
        Self {
            mode: MathMode::Subtraction,
            left,
            right: clamped_right,
            answer,
            groups: [
                ItemGroupSpec {
                    id: GroupId::GROUP_1,
                    role: GroupRole::Source,
                    initial_count: left,
                    capacity: 10,
                },
                ItemGroupSpec {
                    id: GroupId::GROUP_2,
                    role: GroupRole::Discard,
                    initial_count: 0,
                    capacity: 10,
                },
                ItemGroupSpec {
                    id: GroupId::GROUP_3,
                    role: GroupRole::Target,
                    initial_count: 0,
                    capacity: 10,
                },
            ],
        }
    }

    /// Total number of visual items initially spawned across all groups.
    pub fn total_initial_items(&self) -> u8 {
        self.groups.iter().map(|g| g.initial_count).sum()
    }

    /// Formats the equation for the top banner, e.g. `"3 + 2 = ?"` or `"3 + 2 = 5"`.
    pub fn format_equation(&self, displayed_answer: Option<u8>) -> String {
        let rhs = match displayed_answer {
            Some(v) => v.to_string(),
            None => "?".to_string(),
        };
        format!(
            "{} {} {} = {}",
            self.left,
            self.mode.operator_symbol(),
            self.right,
            rhs
        )
    }

    /// Checks whether a candidate answer is correct.
    pub fn is_correct(&self, candidate: u8) -> bool {
        candidate == self.answer
    }
}

/// Generates all valid `(left, right)` pairs allowed by `stage`.
pub fn valid_pairs_for_stage(stage: &DifficultyStage) -> Vec<(u8, u8)> {
    let mut pairs = Vec::new();
    match stage.mode {
        MathMode::Addition => {
            let max_sum = stage.max_sum.min(10);
            let min_sum = stage.min_sum.min(max_sum);
            for sum in min_sum..=max_sum {
                for left in 0..=sum {
                    let right = sum - left;
                    if !stage.allow_zero && (left == 0 || right == 0) {
                        continue;
                    }
                    if !stage.allow_both_zero && left == 0 && right == 0 {
                        continue;
                    }
                    pairs.push((left, right));
                }
            }
        }
        MathMode::Subtraction => {
            let max_n = stage.max_sum.min(10);
            let min_n = stage.min_sum.min(max_n);
            for left in min_n..=max_n {
                for right in 0..=left {
                    if !stage.allow_zero && (right == 0 || left == right) {
                        continue;
                    }
                    if !stage.allow_both_zero && left == 0 && right == 0 {
                        continue;
                    }
                    pairs.push((left, right));
                }
            }
        }
    }
    pairs
}

/// Generates a random [`ArithmeticProblem`] matching `stage`, avoiding repeating `previous` when
/// at least two candidates exist.
pub fn generate_problem<R: Rng + ?Sized>(
    stage: &DifficultyStage,
    previous: Option<&ArithmeticProblem>,
    rng: &mut R,
) -> ArithmeticProblem {
    let candidates = valid_pairs_for_stage(stage);
    if candidates.is_empty() {
        return ArithmeticProblem::addition(1, 1);
    }

    let filtered: Vec<(u8, u8)> = if let Some(prev) = previous {
        let f: Vec<(u8, u8)> = candidates
            .iter()
            .copied()
            .filter(|&(l, r)| !(l == prev.left && r == prev.right && stage.mode == prev.mode))
            .collect();
        if f.is_empty() { candidates } else { f }
    } else {
        candidates
    };

    let idx = rng.random_range(0..filtered.len());
    let (left, right) = filtered[idx];
    match stage.mode {
        MathMode::Addition => ArithmeticProblem::addition(left, right),
        MathMode::Subtraction => ArithmeticProblem::subtraction(left, right),
    }
}
