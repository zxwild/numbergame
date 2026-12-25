use bevy::prelude::*;
use number_core::{SceneId, SceneMeta, SceneRegistry};

/// Marker component attached to root entities owned by the currently active scene background.
#[derive(Component, Debug)]
pub struct SceneRoot;

/// Marker component attached to per-round interactive item entities (e.g. apples on plates).
#[derive(Component, Debug)]
pub struct RoundItemRoot;

/// Tracks the currently mounted scene and any queued scene swap for the next curtain closure.
#[derive(Resource, Debug, Clone)]
pub struct ActiveScene {
    pub current: SceneId,
    pub mounted: Option<SceneId>,
    pub pending: Option<SceneId>,
}

impl ActiveScene {
    pub fn new(initial: SceneId) -> Self {
        Self {
            current: initial,
            mounted: None,
            pending: None,
        }
    }
}

/// Bevy resource wrapping the [`SceneRegistry`].
#[derive(Resource, Debug, Default, Clone)]
pub struct SceneRegistryResource(pub SceneRegistry);

/// Extension trait allowing independent scene plugins to register themselves with the engine.
pub trait AppNumberSceneExt {
    fn register_number_scene(&mut self, meta: SceneMeta) -> &mut Self;
}

impl AppNumberSceneExt for App {
    fn register_number_scene(&mut self, meta: SceneMeta) -> &mut Self {
        if !self.world().contains_resource::<SceneRegistryResource>() {
            self.insert_resource(SceneRegistryResource::default());
        }
        self.world_mut()
            .resource_mut::<SceneRegistryResource>()
            .0
            .register(meta);
        self
    }
}
