use serde::{Deserialize, Serialize};

/// Canonical string identifier for a playable scene (e.g. `"kitchen_table"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SceneId(pub String);

impl SceneId {
    pub const KITCHEN_TABLE: &'static str = "kitchen_table";

    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn i18n_key(&self) -> String {
        format!("scene-{}", self.0)
    }
}

/// Descriptive metadata registered by each scene plugin so UI & core can list/select scenes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneMeta {
    pub id: SceneId,
    pub item_kind: String,
    pub music_profile: String,
}

/// Registry of all available scenes (starts with `"kitchen_table"`, extensible for future scenes).
#[derive(Debug, Clone, Default)]
pub struct SceneRegistry {
    scenes: Vec<SceneMeta>,
}

impl SceneRegistry {
    pub fn register(&mut self, meta: SceneMeta) {
        if !self.scenes.iter().any(|s| s.id == meta.id) {
            self.scenes.push(meta);
        }
    }

    pub fn all(&self) -> &[SceneMeta] {
        &self.scenes
    }

    pub fn contains(&self, id: &str) -> bool {
        self.scenes.iter().any(|s| s.id.as_str() == id)
    }

    pub fn default_scene_id(&self) -> Option<&SceneId> {
        self.scenes.first().map(|s| &s.id)
    }
}

/// High-level state machine for one arithmetic round separated by theatrical curtain transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameLoopPhase {
    /// Theatrical curtain lowering to cover the outgoing question.
    #[default]
    CurtainClosing,
    /// Brief pause with curtain closed while scene/items reset for the new question.
    CurtainHold,
    /// Theatrical curtain raising to reveal the fresh question.
    CurtainOpening,
    /// Player interacts freely: moves apples manually and/or selects an answer on the drum.
    AwaitingAnswer,
    /// Correct answer submitted while some apples remained unmoved — they fly into Plate 3.
    AutoCollecting,
    /// Victory celebration (victory fanfare + sparkles + equation highlight) before curtain closes.
    Celebrating,
}

/// Procedural sound cues emitted by gameplay and UI systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioCue {
    /// Gentle pick-up tick when grabbing an apple.
    ApplePickup,
    /// Warm musical pop with pitch ascending along a major pentatonic/diatonic scale per apple (1..=10).
    AppleLand { count_in_target: u8 },
    /// Crisp wooden marimba notch click when stepping/scrolling/dragging the answer roller.
    RollerStep,
    /// Soft tactile click for HUD and modal buttons.
    ButtonClick,
    /// Cheerful celebratory jingle on correct answer (ducks background music).
    Victory,
    /// Gentle descending sad motif on wrong answer (ducks background music).
    WrongAnswer,
    /// Soft theatrical fabric swish as the curtain lowers.
    CurtainClose,
    /// Soft upward swish as the curtain rises.
    CurtainOpen,
    /// Bright ascending chime when advancing to a higher difficulty stage.
    LevelUp,
    /// Gentle warm chime when easing down a difficulty stage.
    LevelDown,
}
