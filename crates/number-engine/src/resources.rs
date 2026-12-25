use bevy::prelude::*;
use number_core::{
    ArithmeticProblem, AudioCue, BoxedProfileStorage, DifficultyStage, DifficultyTransition,
    GameConfig, LocalizationManager, ProfileManager, ProfileStorage, SceneId,
};

/// Bevy resource wrapping the validated [`GameConfig`].
#[derive(Resource, Debug, Clone)]
pub struct GameConfigResource(pub GameConfig);

/// Bevy resource wrapping the Fluent [`LocalizationManager`].
#[derive(Resource)]
pub struct LocalizationResource(pub LocalizationManager);

/// Bevy resource wrapping the auto-saving [`ProfileManager`].
#[derive(Resource)]
pub struct ProfileManagerResource(pub ProfileManager<BoxedProfileStorage>);

impl ProfileManagerResource {
    pub fn new<S: ProfileStorage + Send + Sync + 'static>(manager: ProfileManager<S>) -> Self {
        Self(manager.into_boxed())
    }
}

/// Active adaptive difficulty stage driving task generation and HUD badge.
#[derive(Resource, Debug, Clone)]
pub struct ActiveDifficulty {
    pub stage_index: usize,
    pub stage: DifficultyStage,
}

impl ActiveDifficulty {
    pub fn from_config(config: &GameConfig, stage_index: usize) -> Self {
        let clamped = stage_index.min(config.adaptive.stages.len().saturating_sub(1));
        Self {
            stage_index: clamped,
            stage: config.adaptive.stage_clamped(clamped).clone(),
        }
    }
}

/// Live state for the currently displayed arithmetic round.
#[derive(Resource, Debug, Clone)]
pub struct ActiveProblemState {
    pub round_index: u32,
    pub problem: ArithmeticProblem,
    pub had_error_this_round: bool,
    pub wrong_feedback_timer: f32,
    pub last_wrong_guess: Option<u8>,
    pub solved_answer: Option<u8>,
    pub last_transition: Option<DifficultyTransition>,
    /// Smoothly animated `0.0..=1.0` celebration intensity for sparkles and warm glow.
    pub celebration_intensity: f32,
    /// Number of items currently settled in Plate 3 (`GroupId::GROUP_3`).
    pub items_in_target: u8,
}

impl ActiveProblemState {
    pub fn new(problem: ArithmeticProblem) -> Self {
        Self {
            round_index: 1,
            problem,
            had_error_this_round: false,
            wrong_feedback_timer: 0.0,
            last_wrong_guess: None,
            solved_answer: None,
            last_transition: None,
            celebration_intensity: 0.0,
            items_in_target: 0,
        }
    }
}

/// Flag maintained by `number-ui` indicating whether a modal dialog currently blocks scene clicks.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct UiModalBlocking {
    pub is_open: bool,
    /// True when the pointer is hovering over an interactive UI widget (HUD/roller/buttons).
    pub pointer_over_ui: bool,
}

/// Request emitted by the answer selector when the child presses "Check".
#[derive(Message, Debug, Clone, Copy)]
pub struct SubmitAnswerRequest(pub u8);

/// Decoupled procedural audio cue stream consumed by `number-audio`.
#[derive(Message, Debug, Clone, Copy)]
pub struct AudioCueMessage(pub AudioCue);

/// Request to transition to another registered scene behind the animated curtain.
#[derive(Message, Debug, Clone)]
pub struct SwitchSceneRequest(pub SceneId);

/// Broadcast while the curtain is fully closed and the incoming scene should spawn its background.
#[derive(Message, Debug, Clone)]
pub struct SpawnSceneMessage(pub SceneId);

/// Broadcast while the curtain is fully closed so the active scene spawns fresh items for the new round.
#[derive(Message, Debug, Clone)]
pub struct RoundPreparedMessage {
    pub round_index: u32,
    pub problem: ArithmeticProblem,
}

/// Emitted when mute or audio volume settings change in HUD or Settings modal.
#[derive(Message, Debug, Clone, Copy)]
pub struct AudioSettingsChangedMessage;

/// Emitted when the active profile or manually chosen difficulty stage changes,
/// triggering a clean curtain transition to a fresh question at the new level.
#[derive(Message, Debug, Clone, Copy)]
pub struct RestartRoundRequest;
