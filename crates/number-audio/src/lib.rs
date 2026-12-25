pub mod backend;
pub mod dsp;
pub mod engine;
pub mod music;
pub mod sfx;
pub mod voice;

use bevy::prelude::*;
use number_engine::resources::{
    AudioCueMessage, AudioSettingsChangedMessage, GameConfigResource,
};
use number_engine::scene_plugin::ActiveScene;

use crate::backend::AudioOutputBackend;
use crate::engine::AudioCommand;
use crate::music::SceneMusicProfile;

#[derive(Resource)]
pub struct ProceduralAudioResource {
    pub backend: AudioOutputBackend,
    last_scene_id: String,
}

impl ProceduralAudioResource {
    pub fn from_backend(backend: AudioOutputBackend) -> Self {
        Self {
            backend,
            last_scene_id: String::new(),
        }
    }
}

#[derive(Resource, Default)]
struct PendingMusicProfiles(Vec<SceneMusicProfile>);

pub trait AppNumberAudioExt {
    fn register_music_profile(&mut self, profile: SceneMusicProfile) -> &mut Self;
}

impl AppNumberAudioExt for App {
    fn register_music_profile(&mut self, profile: SceneMusicProfile) -> &mut Self {
        if !self.world().contains_resource::<PendingMusicProfiles>() {
            self.insert_resource(PendingMusicProfiles::default());
        }
        self.world_mut()
            .resource_mut::<PendingMusicProfiles>()
            .0
            .push(profile);
        self
    }
}

#[derive(Default)]
pub struct NumberAudioPlugin {
    pub headless: bool,
}

impl Plugin for NumberAudioPlugin {
    fn build(&self, app: &mut App) {
        let headless = self.headless;
        app.init_resource::<PendingMusicProfiles>()
            .add_systems(
                Startup,
                move |commands: Commands,
                      config: Res<GameConfigResource>,
                      pending: ResMut<PendingMusicProfiles>| {
                    init_audio_backend(commands, config, pending, headless);
                },
            )
            .add_systems(
                PostUpdate,
                (
                    flush_pending_music_profiles,
                    sync_scene_music_and_volumes,
                    forward_audio_cues,
                    pump_audio_backend,
                )
                    .chain(),
            );
    }
}

fn init_audio_backend(
    mut commands: Commands,
    config: Res<GameConfigResource>,
    mut pending: ResMut<PendingMusicProfiles>,
    headless: bool,
) {
    let backend = if headless {
        AudioOutputBackend::headless_silent().0
    } else {
        AudioOutputBackend::start(config.0.audio)
    };
    for profile in pending.0.drain(..) {
        backend.send(AudioCommand::RegisterProfile(Box::new(profile)));
    }
    backend.send(AudioCommand::SetVolumes(config.0.audio));
    commands.insert_resource(ProceduralAudioResource::from_backend(backend));
}

fn flush_pending_music_profiles(
    mut pending: ResMut<PendingMusicProfiles>,
    audio: Option<Res<ProceduralAudioResource>>,
) {
    let Some(audio) = audio else {
        return;
    };
    for profile in pending.0.drain(..) {
        audio
            .backend
            .send(AudioCommand::RegisterProfile(Box::new(profile)));
    }
}

fn sync_scene_music_and_volumes(
    active_scene: Option<Res<ActiveScene>>,
    config: Res<GameConfigResource>,
    mut settings_reader: MessageReader<AudioSettingsChangedMessage>,
    mut audio: Option<ResMut<ProceduralAudioResource>>,
) {
    let Some(ref mut audio) = audio else {
        return;
    };
    if let Some(scene) = active_scene
        && audio.last_scene_id != scene.current.as_str()
    {
        audio.last_scene_id = scene.current.as_str().to_string();
        audio
            .backend
            .send(AudioCommand::SetSceneMusic(audio.last_scene_id.clone()));
    }
    if settings_reader.read().next().is_some() {
        audio.backend.send(AudioCommand::SetVolumes(config.0.audio));
    }
}

fn forward_audio_cues(
    mut cues: MessageReader<AudioCueMessage>,
    audio: Option<Res<ProceduralAudioResource>>,
) {
    let Some(audio) = audio else {
        return;
    };
    for msg in cues.read() {
        audio.backend.send(AudioCommand::TriggerCue(msg.0));
    }
}

fn pump_audio_backend(audio: Option<Res<ProceduralAudioResource>>) {
    if let Some(audio) = audio {
        audio.backend.pump();
    }
}
