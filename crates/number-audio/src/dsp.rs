use std::f32::consts::TAU;

/// Converts a MIDI note number (`69.0 = A4 = 440 Hz`) to frequency in Hz.
pub fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69.0) / 12.0)
}

#[derive(Debug, Clone, Copy)]
pub struct AdsrSpec {
    pub attack_sec: f32,
    pub decay_sec: f32,
    pub sustain_level: f32,
    pub release_sec: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnvStage {
    Attack,
    Decay,
    Sustain,
    Release,
    Done,
}

#[derive(Debug, Clone)]
pub struct AdsrEnvelope {
    spec: AdsrSpec,
    stage: EnvStage,
    level: f32,
    hold_remaining: f32,
}

impl AdsrEnvelope {
    pub fn new(spec: AdsrSpec, note_duration_sec: f32) -> Self {
        Self {
            spec,
            stage: EnvStage::Attack,
            level: 0.0,
            hold_remaining: note_duration_sec.max(0.01),
        }
    }

    pub fn is_done(&self) -> bool {
        self.stage == EnvStage::Done
    }

    pub fn current_level(&self) -> f32 {
        self.level
    }

    pub fn next_sample(&mut self, dt: f32) -> f32 {
        if self.stage == EnvStage::Done {
            return 0.0;
        }
        if self.stage != EnvStage::Release {
            self.hold_remaining -= dt;
            if self.hold_remaining <= 0.0 {
                self.stage = EnvStage::Release;
            }
        }

        match self.stage {
            EnvStage::Attack => {
                let atk = self.spec.attack_sec.max(0.001);
                self.level += dt / atk;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = EnvStage::Decay;
                }
            }
            EnvStage::Decay => {
                let dec = self.spec.decay_sec.max(0.005);
                let target = self.spec.sustain_level.clamp(0.0, 1.0);
                self.level -= (1.0 - target) * (dt / dec);
                if self.level <= target {
                    self.level = target;
                    self.stage = EnvStage::Sustain;
                }
            }
            EnvStage::Sustain => {
                self.level = self.spec.sustain_level.clamp(0.0, 1.0);
            }
            EnvStage::Release => {
                let rel = self.spec.release_sec.max(0.008);
                self.level -= self.level.max(0.05) * (dt / rel) + dt / (rel * 4.0);
                if self.level <= 0.0005 {
                    self.level = 0.0;
                    self.stage = EnvStage::Done;
                }
            }
            EnvStage::Done => {}
        }

        self.level
    }
}

/// Simple gentle one-pole lowpass filter for warming harsh overtones and shaping fabric noise.
#[derive(Debug, Clone)]
pub struct OnePoleLowpass {
    alpha: f32,
    state: f32,
}

impl OnePoleLowpass {
    pub fn new(cutoff_hz: f32, sample_rate: f32) -> Self {
        let rc = 1.0 / (TAU * cutoff_hz.max(40.0));
        let dt = 1.0 / sample_rate.max(8000.0);
        let alpha = (dt / (rc + dt)).clamp(0.001, 1.0);
        Self { alpha, state: 0.0 }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.state += self.alpha * (input - self.state);
        self.state
    }
}

/// Lightweight warm stereo Schroeder reverb (4 comb + 2 allpass filters per channel).
#[derive(Debug, Clone)]
struct Comb {
    buf: Vec<f32>,
    idx: usize,
    feedback: f32,
    damp: f32,
    filter_store: f32,
}

impl Comb {
    fn new(delay_samples: usize, feedback: f32, damp: f32) -> Self {
        Self {
            buf: vec![0.0; delay_samples.max(16)],
            idx: 0,
            feedback,
            damp,
            filter_store: 0.0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let output = self.buf[self.idx];
        self.filter_store = output * (1.0 - self.damp) + self.filter_store * self.damp;
        self.buf[self.idx] = input + self.filter_store * self.feedback;
        self.idx = (self.idx + 1) % self.buf.len();
        output
    }
}

#[derive(Debug, Clone)]
struct Allpass {
    buf: Vec<f32>,
    idx: usize,
    feedback: f32,
}

impl Allpass {
    fn new(delay_samples: usize, feedback: f32) -> Self {
        Self {
            buf: vec![0.0; delay_samples.max(8)],
            idx: 0,
            feedback,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let output = -input + buf_out;
        self.buf[self.idx] = input + buf_out * self.feedback;
        self.idx = (self.idx + 1) % self.buf.len();
        output
    }
}

#[derive(Debug, Clone)]
pub struct SchroederReverb {
    combs_l: [Comb; 4],
    combs_r: [Comb; 4],
    allpass_l: [Allpass; 2],
    allpass_r: [Allpass; 2],
}

impl SchroederReverb {
    pub fn new(sample_rate: f32) -> Self {
        let scale = (sample_rate / 44100.0).clamp(0.5, 4.0);
        let s = |n: usize| ((n as f32) * scale).round() as usize;
        Self {
            combs_l: [
                Comb::new(s(1116), 0.78, 0.32),
                Comb::new(s(1188), 0.78, 0.32),
                Comb::new(s(1277), 0.78, 0.32),
                Comb::new(s(1356), 0.78, 0.32),
            ],
            combs_r: [
                Comb::new(s(1139), 0.78, 0.32),
                Comb::new(s(1211), 0.78, 0.32),
                Comb::new(s(1300), 0.78, 0.32),
                Comb::new(s(1379), 0.78, 0.32),
            ],
            allpass_l: [Allpass::new(s(556), 0.5), Allpass::new(s(441), 0.5)],
            allpass_r: [Allpass::new(s(579), 0.5), Allpass::new(s(464), 0.5)],
        }
    }

    pub fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        let mono_l = in_l * 0.25;
        let mono_r = in_r * 0.25;
        let mut out_l = 0.0;
        let mut out_r = 0.0;
        for c in &mut self.combs_l {
            out_l += c.process(mono_l);
        }
        for c in &mut self.combs_r {
            out_r += c.process(mono_r);
        }
        for a in &mut self.allpass_l {
            out_l = a.process(out_l);
        }
        for a in &mut self.allpass_r {
            out_r = a.process(out_r);
        }
        (out_l * 0.45, out_r * 0.45)
    }
}

/// Soft `tanh` limiter preventing any clipping while preserving warm musical dynamics.
pub fn soft_limit(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    x.tanh()
}
