use std::f32::consts::TAU;

use crate::dsp::{AdsrEnvelope, AdsrSpec, OnePoleLowpass};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioBus {
    Music,
    Sfx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timbre {
    Marimba,
    CelestaBell,
    SoftPluck,
    WarmPiano,
    FabricNoise,
}

#[derive(Debug, Clone, Copy)]
pub struct NoteTrigger {
    pub timbre: Timbre,
    pub freq_hz: f32,
    pub pitch_end_hz: Option<f32>,
    pub velocity: f32,
    pub duration_sec: f32,
    pub pan: f32,
    pub reverb_send: f32,
    pub bus: AudioBus,
    pub custom_adsr: Option<AdsrSpec>,
}

struct SynthVoice {
    active: bool,
    timbre: Timbre,
    freq_start: f32,
    freq_end: f32,
    phase: f32,
    elapsed: f32,
    duration: f32,
    velocity: f32,
    pan_l: f32,
    pan_r: f32,
    reverb_send: f32,
    bus: AudioBus,
    env: AdsrEnvelope,
    lpf: OnePoleLowpass,
    noise_seed: u32,
}

impl SynthVoice {
    fn inactive(sample_rate: f32) -> Self {
        Self {
            active: false,
            timbre: Timbre::Marimba,
            freq_start: 440.0,
            freq_end: 440.0,
            phase: 0.0,
            elapsed: 0.0,
            duration: 0.1,
            velocity: 0.0,
            pan_l: 0.707,
            pan_r: 0.707,
            reverb_send: 0.2,
            bus: AudioBus::Sfx,
            env: AdsrEnvelope::new(default_adsr(Timbre::Marimba), 0.1),
            lpf: OnePoleLowpass::new(4000.0, sample_rate),
            noise_seed: 0x1234_5678,
        }
    }

    fn start(&mut self, t: NoteTrigger, sample_rate: f32, seed: u32) {
        self.active = true;
        self.timbre = t.timbre;
        self.freq_start = t.freq_hz.max(30.0);
        self.freq_end = t.pitch_end_hz.unwrap_or(t.freq_hz).max(30.0);
        self.phase = 0.0;
        self.elapsed = 0.0;
        self.duration = t.duration_sec.max(0.015);
        self.velocity = t.velocity.clamp(0.0, 1.5);
        let p = (t.pan.clamp(-1.0, 1.0) + 1.0) * 0.5;
        let angle = p * std::f32::consts::FRAC_PI_2;
        self.pan_l = angle.cos();
        self.pan_r = angle.sin();
        self.reverb_send = t.reverb_send.clamp(0.0, 1.0);
        self.bus = t.bus;
        let adsr = t.custom_adsr.unwrap_or_else(|| default_adsr(t.timbre));
        self.env = AdsrEnvelope::new(adsr, self.duration);
        let cutoff = match t.timbre {
            Timbre::Marimba => 2600.0,
            Timbre::CelestaBell => 6200.0,
            Timbre::SoftPluck => 2100.0,
            Timbre::WarmPiano => 3200.0,
            Timbre::FabricNoise => 1150.0,
        };
        self.lpf = OnePoleLowpass::new(cutoff, sample_rate);
        self.noise_seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    }

    fn next_noise(&mut self) -> f32 {
        self.noise_seed = self
            .noise_seed
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        let bits = (self.noise_seed >> 9) | 0x3f80_0000;
        f32::from_bits(bits) * 2.0 - 3.0
    }

    fn render_sample(&mut self, dt: f32) -> (f32, f32) {
        if !self.active {
            return (0.0, 0.0);
        }
        let env = self.env.next_sample(dt);
        if self.env.is_done() {
            self.active = false;
            return (0.0, 0.0);
        }

        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        let freq = self.freq_start + (self.freq_end - self.freq_start) * progress;
        self.phase = (self.phase + freq * dt).fract();
        self.elapsed += dt;
        let ph = self.phase * TAU;

        let raw = match self.timbre {
            Timbre::Marimba => {
                let overtone_decay = (-self.elapsed * 16.0).exp();
                ph.sin() * 0.82 + (ph * 4.0).sin() * 0.18 * overtone_decay
            }
            Timbre::CelestaBell => {
                let shimmer = (-self.elapsed * 5.0).exp();
                ph.sin() * 0.68
                    + (ph * 2.0).sin() * 0.22 * shimmer
                    + (ph * 3.0).sin() * 0.10 * shimmer
            }
            Timbre::SoftPluck => {
                let bright = (-self.elapsed * 7.5).exp();
                let tri = 1.0 - 4.0 * (self.phase - 0.5).abs();
                ph.sin() * 0.65 + tri * 0.35 * bright
            }
            Timbre::WarmPiano => {
                let harmonic = (-self.elapsed * 4.2).exp();
                ph.sin() * 0.72
                    + (ph * 2.0).sin() * 0.20 * harmonic
                    + (ph * 3.0).sin() * 0.08 * harmonic
            }
            Timbre::FabricNoise => {
                let n = self.next_noise();
                let swell = (progress * std::f32::consts::PI).sin();
                n * 0.65 * swell + ph.sin() * 0.12
            }
        };

        let filtered = self.lpf.process(raw) * env * self.velocity;
        (filtered * self.pan_l, filtered * self.pan_r)
    }
}

fn default_adsr(timbre: Timbre) -> AdsrSpec {
    match timbre {
        Timbre::Marimba => AdsrSpec {
            attack_sec: 0.004,
            decay_sec: 0.16,
            sustain_level: 0.08,
            release_sec: 0.14,
        },
        Timbre::CelestaBell => AdsrSpec {
            attack_sec: 0.005,
            decay_sec: 0.35,
            sustain_level: 0.12,
            release_sec: 0.38,
        },
        Timbre::SoftPluck => AdsrSpec {
            attack_sec: 0.008,
            decay_sec: 0.28,
            sustain_level: 0.10,
            release_sec: 0.26,
        },
        Timbre::WarmPiano => AdsrSpec {
            attack_sec: 0.012,
            decay_sec: 0.30,
            sustain_level: 0.24,
            release_sec: 0.32,
        },
        Timbre::FabricNoise => AdsrSpec {
            attack_sec: 0.08,
            decay_sec: 0.18,
            sustain_level: 0.45,
            release_sec: 0.22,
        },
    }
}

/// 64-voice polyphonic pool with quiet-voice stealing when full.
pub struct VoicePool {
    voices: Vec<SynthVoice>,
    sample_rate: f32,
    trigger_counter: u32,
}

impl VoicePool {
    pub fn new(capacity: usize, sample_rate: f32) -> Self {
        let mut voices = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            voices.push(SynthVoice::inactive(sample_rate));
        }
        Self {
            voices,
            sample_rate,
            trigger_counter: 1,
        }
    }

    pub fn trigger(&mut self, note: NoteTrigger) {
        self.trigger_counter = self.trigger_counter.wrapping_add(1);
        let idx = self
            .voices
            .iter()
            .position(|v| !v.active)
            .unwrap_or_else(|| {
                self.voices
                    .iter()
                    .enumerate()
                    .min_by(|a, b| {
                        a.1.env
                            .current_level()
                            .total_cmp(&b.1.env.current_level())
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            });
        self.voices[idx].start(note, self.sample_rate, self.trigger_counter);
    }

    /// Renders one stereo sample separated into `(music_l, music_r, sfx_l, sfx_r, rev_l, rev_r)`.
    pub fn render_frame(&mut self, dt: f32) -> (f32, f32, f32, f32, f32, f32) {
        let mut music_l = 0.0;
        let mut music_r = 0.0;
        let mut sfx_l = 0.0;
        let mut sfx_r = 0.0;
        let mut rev_l = 0.0;
        let mut rev_r = 0.0;

        for voice in &mut self.voices {
            if !voice.active {
                continue;
            }
            let (l, r) = voice.render_sample(dt);
            match voice.bus {
                AudioBus::Music => {
                    music_l += l;
                    music_r += r;
                }
                AudioBus::Sfx => {
                    sfx_l += l;
                    sfx_r += r;
                }
            }
            rev_l += l * voice.reverb_send;
            rev_r += r * voice.reverb_send;
        }
        (music_l, music_r, sfx_l, sfx_r, rev_l, rev_r)
    }
}
