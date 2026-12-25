pub mod curtain;
pub mod game_loop;
pub mod items;
pub mod resources;
pub mod scene_plugin;
pub mod viewport;

use bevy::prelude::*;
use number_core::{ArithmeticProblem, SceneId};

use crate::curtain::CurtainPlugin;
use crate::game_loop::{
    GameLoopState, ProblemRng, handle_scene_and_restart_requests, handle_submit_answer,
    step_game_loop,
};
use crate::items::{
    GroupTransferState, PlayfieldLayout, animate_interactive_items, handle_item_pointer_input,
};
use crate::resources::{
    ActiveDifficulty, ActiveProblemState, AudioCueMessage, AudioSettingsChangedMessage,
    GameConfigResource, RestartRoundRequest, RoundPreparedMessage, SpawnSceneMessage,
    SubmitAnswerRequest, SwitchSceneRequest, UiModalBlocking,
};
use crate::scene_plugin::{ActiveScene, SceneRegistryResource};
use crate::viewport::{LayoutState, spawn_cameras, sync_viewport_and_ui_scale};

/// Core Bevy runtime plugin coordinating cameras, theatrical curtain, interactive items, and game loop.
pub struct NumberEnginePlugin {
    pub initial_scene: SceneId,
    pub initial_stage: usize,
    pub spawn_cameras: bool,
}

impl Default for NumberEnginePlugin {
    fn default() -> Self {
        Self {
            initial_scene: SceneId::new(SceneId::KITCHEN_TABLE),
            initial_stage: 0,
            spawn_cameras: true,
        }
    }
}

impl Plugin for NumberEnginePlugin {
    fn build(&self, app: &mut App) {
        let config = app
            .world()
            .get_resource::<GameConfigResource>()
            .map(|r| r.0.clone())
            .unwrap_or_default();

        let difficulty = ActiveDifficulty::from_config(&config, self.initial_stage);

        app.add_plugins(CurtainPlugin)
            .init_resource::<SceneRegistryResource>()
            .init_resource::<LayoutState>()
            .init_resource::<PlayfieldLayout>()
            .init_resource::<GroupTransferState>()
            .init_resource::<UiModalBlocking>()
            .init_resource::<ProblemRng>()
            .init_resource::<GameLoopState>()
            .insert_resource(ActiveScene::new(self.initial_scene.clone()))
            .insert_resource(difficulty)
            .insert_resource(ActiveProblemState::new(ArithmeticProblem::addition(1, 1)))
            .add_message::<SubmitAnswerRequest>()
            .add_message::<AudioCueMessage>()
            .add_message::<SwitchSceneRequest>()
            .add_message::<SpawnSceneMessage>()
            .add_message::<RoundPreparedMessage>()
            .add_message::<AudioSettingsChangedMessage>()
            .add_message::<RestartRoundRequest>()
            .add_systems(
                Update,
                (
                    sync_viewport_and_ui_scale,
                    handle_scene_and_restart_requests,
                    handle_item_pointer_input,
                    handle_submit_answer,
                    animate_interactive_items,
                    step_game_loop,
                )
                    .chain(),
            );

        if self.spawn_cameras {
            app.add_systems(Startup, spawn_cameras);
        }
    }
}
