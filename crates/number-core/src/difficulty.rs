use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::arithmetic::MathMode;
use crate::error::{CoreError, CoreResult};

/// One rung on the adaptive arithmetic difficulty ladder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DifficultyStage {
    pub id: String,
    #[serde(default)]
    pub mode: MathMode,
    pub min_sum: u8,
    pub max_sum: u8,
    #[serde(default)]
    pub allow_zero: bool,
    #[serde(default)]
    pub allow_both_zero: bool,
}

impl DifficultyStage {
    pub fn i18n_key(&self) -> String {
        format!("stage-{}", self.id)
    }

    pub fn validate(&self) -> CoreResult<()> {
        if self.id.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "difficulty stage id must not be empty".to_string(),
            ));
        }
        if self.max_sum > 10 {
            return Err(CoreError::InvalidConfig(format!(
                "stage '{}' max_sum {} exceeds supported limit 10",
                self.id, self.max_sum
            )));
        }
        if self.min_sum > self.max_sum {
            return Err(CoreError::InvalidConfig(format!(
                "stage '{}' min_sum {} > max_sum {}",
                self.id, self.min_sum, self.max_sum
            )));
        }
        if crate::arithmetic::valid_pairs_for_stage(self).is_empty() {
            return Err(CoreError::InvalidConfig(format!(
                "stage '{}' produces zero valid problems",
                self.id
            )));
        }
        Ok(())
    }
}

/// Thresholds controlling automatic promotion and gentle demotion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveThresholds {
    pub promote_streak: u32,
    pub demote_streak: u32,
    pub window_size: usize,
    pub promote_accuracy: f32,
    pub demote_accuracy: f32,
}

impl Default for AdaptiveThresholds {
    fn default() -> Self {
        Self {
            promote_streak: 3,
            demote_streak: 2,
            window_size: 6,
            promote_accuracy: 0.80,
            demote_accuracy: 0.40,
        }
    }
}

/// Full adaptive difficulty configuration loaded from `default_config.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveConfig {
    #[serde(default)]
    pub thresholds: AdaptiveThresholds,
    pub stages: Vec<DifficultyStage>,
}

impl Default for AdaptiveConfig {
    fn default() -> Self {
        Self {
            thresholds: AdaptiveThresholds::default(),
            stages: vec![
                DifficultyStage {
                    id: "add_to_3".to_string(),
                    mode: MathMode::Addition,
                    min_sum: 2,
                    max_sum: 3,
                    allow_zero: false,
                    allow_both_zero: false,
                },
                DifficultyStage {
                    id: "add_to_5".to_string(),
                    mode: MathMode::Addition,
                    min_sum: 2,
                    max_sum: 5,
                    allow_zero: false,
                    allow_both_zero: false,
                },
                DifficultyStage {
                    id: "add_to_7".to_string(),
                    mode: MathMode::Addition,
                    min_sum: 2,
                    max_sum: 7,
                    allow_zero: false,
                    allow_both_zero: false,
                },
                DifficultyStage {
                    id: "add_to_10".to_string(),
                    mode: MathMode::Addition,
                    min_sum: 2,
                    max_sum: 10,
                    allow_zero: false,
                    allow_both_zero: false,
                },
                DifficultyStage {
                    id: "add_with_zero".to_string(),
                    mode: MathMode::Addition,
                    min_sum: 1,
                    max_sum: 10,
                    allow_zero: true,
                    allow_both_zero: false,
                },
                DifficultyStage {
                    id: "add_full_0_to_10".to_string(),
                    mode: MathMode::Addition,
                    min_sum: 0,
                    max_sum: 10,
                    allow_zero: true,
                    allow_both_zero: true,
                },
            ],
        }
    }
}

impl AdaptiveConfig {
    pub fn validate(&self) -> CoreResult<()> {
        if self.stages.is_empty() {
            return Err(CoreError::InvalidConfig(
                "adaptive.stages must contain at least one stage".to_string(),
            ));
        }
        if self.thresholds.window_size == 0 {
            return Err(CoreError::InvalidConfig(
                "adaptive.thresholds.window_size must be >= 1".to_string(),
            ));
        }
        for stage in &self.stages {
            stage.validate()?;
        }
        Ok(())
    }

    pub fn stage_clamped(&self, index: usize) -> &DifficultyStage {
        let last = self.stages.len().saturating_sub(1);
        &self.stages[index.min(last)]
    }
}

/// Outcome of recording a round into a player's adaptive difficulty state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifficultyTransition {
    Stayed(usize),
    Promoted { from: usize, to: usize },
    Demoted { from: usize, to: usize },
}

/// Per-profile adaptive difficulty progress persisted in `profiles.json` / `localStorage`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DifficultyProgress {
    pub current_stage: usize,
    pub consecutive_correct: u32,
    pub consecutive_wrong: u32,
    pub recent_outcomes: VecDeque<bool>,
}

impl DifficultyProgress {
    /// Sets the player's stage manually (from Settings) and resets rolling streaks.
    pub fn set_stage(&mut self, stage_index: usize, stage_count: usize) {
        let max_idx = stage_count.saturating_sub(1);
        self.current_stage = stage_index.min(max_idx);
        self.consecutive_correct = 0;
        self.consecutive_wrong = 0;
        self.recent_outcomes.clear();
    }

    /// Records whether a question was solved cleanly (`true`) or had an error (`false`).
    pub fn record_outcome(
        &mut self,
        is_correct: bool,
        config: &AdaptiveConfig,
    ) -> DifficultyTransition {
        let max_idx = config.stages.len().saturating_sub(1);
        self.current_stage = self.current_stage.min(max_idx);

        if is_correct {
            self.consecutive_correct = self.consecutive_correct.saturating_add(1);
            self.consecutive_wrong = 0;
        } else {
            self.consecutive_wrong = self.consecutive_wrong.saturating_add(1);
            self.consecutive_correct = 0;
        }

        let window = config.thresholds.window_size.max(1);
        self.recent_outcomes.push_back(is_correct);
        while self.recent_outcomes.len() > window {
            self.recent_outcomes.pop_front();
        }

        let window_full = self.recent_outcomes.len() >= window;
        let window_accuracy = if self.recent_outcomes.is_empty() {
            0.0
        } else {
            let ok = self.recent_outcomes.iter().filter(|&&v| v).count();
            ok as f32 / self.recent_outcomes.len() as f32
        };

        let should_promote = is_correct
            && self.current_stage < max_idx
            && (self.consecutive_correct >= config.thresholds.promote_streak
                || (window_full && window_accuracy >= config.thresholds.promote_accuracy));

        if should_promote {
            let from = self.current_stage;
            let to = from + 1;
            self.set_stage(to, config.stages.len());
            return DifficultyTransition::Promoted { from, to };
        }

        let should_demote = !is_correct
            && self.current_stage > 0
            && (self.consecutive_wrong >= config.thresholds.demote_streak
                || (window_full && window_accuracy <= config.thresholds.demote_accuracy));

        if should_demote {
            let from = self.current_stage;
            let to = from - 1;
            self.set_stage(to, config.stages.len());
            return DifficultyTransition::Demoted { from, to };
        }

        DifficultyTransition::Stayed(self.current_stage)
    }
}
