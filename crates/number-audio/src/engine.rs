use number_core::{AudioConfig, AudioCue};

use crate::dsp::{SchroederReverb, soft_limit};
use crate::music::{MusicProfileRegistry, MusicSequencer, SceneMusicProfile};
use crate::sfx::trigger_audio_cue;
use crate::voice::VoicePool;

#[derive(Debug, Clone)]
pub enum AudioCommand {
    TriggerCue(AudioCue),
    SetSceneMusic(String),
    RegisterProfile(Box<SceneMusicProfile>),
    SetVolumes(AudioConfig),
}

pub struct AudioSynthEngine {
    sample_rate: f32,
    volumes: AudioConfig,
    voices: VoicePool,
    sequencer: MusicSequencer,
    registry: MusicProfileRegistry,
    reverb: SchroederReverb,
}

impl AudioSynthEngine {
    pub fn new(sample_rate: f32, volumes: AudioConfig) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            sample_rate: sr,
            volumes,
            voices: VoicePool::new(64, sr),
            sequencer: MusicSequencer::default(),
            registry: MusicProfileRegistry::default(),
            reverb: SchroederReverb::new(sr),
        }
    }

    pub fn apply_command(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::TriggerCue(cue) => {
                trigger_audio_cue(cue, &mut self.voices, &mut self.sequencer);
            }
            AudioCommand::SetSceneMusic(id) => {
                self.sequencer.set_profile(id);
            }
            AudioCommand::RegisterProfile(profile) => {
                self.registry.register(*profile);
            }
            AudioCommand::SetVolumes(cfg) => {
                self.volumes = cfg;
            }
        }
    }

    pub fn render_interleaved_f32(&mut self, out: &mut [f32], channels: usize) {
        let ch = channels.max(1);
        let dt = 1.0 / self.sample_rate;
        let master = if self.volumes.muted {
            0.0
        } else {
            self.volumes.master_volume.clamp(0.0, 1.0)
        };
        let music_vol = self.volumes.music_volume.clamp(0.0, 1.0);
        let sfx_vol = self.volumes.sfx_volume.clamp(0.0, 1.0);

        for frame in out.chunks_mut(ch) {
            self.sequencer
                .advance(dt, &mut self.voices, &self.registry);

            let (ml, mr, sl, sr, rl, rr) = self.voices.render_frame(dt);
            let duck = self.sequencer.music_gain();
            let (wet_l, wet_r) = self.reverb.process_stereo(rl * 0.55, rr * 0.55);

            let mix_l = soft_limit((ml * music_vol * duck + sl * sfx_vol + wet_l * 0.35) * master);
            let mix_r = soft_limit((mr * music_vol * duck + sr * sfx_vol + wet_r * 0.35) * master);

            if ch == 1 {
                frame[0] = (mix_l + mix_r) * 0.5;
            } else {
                frame[0] = mix_l;
                frame[1] = mix_r;
                for extra in frame.iter_mut().skip(2) {
                    *extra = 0.0;
                }
            }
        }
    }
}
