use std::collections::HashMap;

use crate::dsp::midi_to_hz;
use crate::voice::{AudioBus, NoteTrigger, Timbre, VoicePool};

/// One note inside a looping scene background music score (beat-based).
#[derive(Debug, Clone, Copy)]
pub struct ScoreNote {
    pub beat: f32,
    pub midi: f32,
    pub duration_beats: f32,
    pub velocity: f32,
    pub timbre: Timbre,
    pub pan: f32,
    pub reverb_send: f32,
}

/// Complete procedural music score for a themed scene.
#[derive(Debug, Clone)]
pub struct SceneMusicProfile {
    pub id: String,
    pub bpm: f32,
    pub loop_beats: f32,
    pub notes: Vec<ScoreNote>,
}

/// One-shot timed SFX/jingle note scheduled by victory, wrong-answer, or level-up cues.
#[derive(Debug, Clone, Copy)]
pub struct ScheduledNote {
    pub delay_sec: f32,
    pub trigger: NoteTrigger,
}

pub struct MusicProfileRegistry {
    profiles: HashMap<String, SceneMusicProfile>,
}

impl Default for MusicProfileRegistry {
    fn default() -> Self {
        let mut reg = Self {
            profiles: HashMap::new(),
        };
        reg.register(kitchen_table_music_profile());
        reg
    }
}

impl MusicProfileRegistry {
    pub fn register(&mut self, profile: SceneMusicProfile) {
        self.profiles.insert(profile.id.clone(), profile);
    }

    pub fn get(&self, id: &str) -> &SceneMusicProfile {
        self.profiles
            .get(id)
            .or_else(|| self.profiles.get("kitchen_table"))
            .expect("default kitchen_table music profile must exist")
    }
}

/// Calm, warm F-major cozy kitchen waltz (74 BPM, 24 beats = 8 bars of 3/4).
/// Soft acoustic harp/pluck accompaniment with gentle marimba & celesta lullaby melody.
pub fn kitchen_table_music_profile() -> SceneMusicProfile {
    let mut notes = Vec::new();

    // Gentle 3/4 bass + chord accompaniment across 8 bars: F - Dm - Bb - C7 - F - Gm - C - F
    let chords: [(f32, f32, f32); 8] = [
        (53.0, 60.0, 65.0), // F
        (50.0, 57.0, 62.0), // Dm
        (46.0, 53.0, 58.0), // Bb
        (48.0, 55.0, 60.0), // C
        (53.0, 60.0, 65.0), // F
        (55.0, 58.0, 62.0), // Gm
        (48.0, 55.0, 64.0), // C
        (53.0, 60.0, 65.0), // F
    ];

    for (bar, &(bass, mid, high)) in chords.iter().enumerate() {
        let b = (bar * 3) as f32;
        // Beat 1: warm bass pluck
        notes.push(ScoreNote {
            beat: b,
            midi: bass,
            duration_beats: 1.8,
            velocity: 0.16,
            timbre: Timbre::SoftPluck,
            pan: -0.22,
            reverb_send: 0.34,
        });
        // Beat 2: gentle chord middle
        notes.push(ScoreNote {
            beat: b + 1.0,
            midi: mid,
            duration_beats: 1.0,
            velocity: 0.11,
            timbre: Timbre::SoftPluck,
            pan: 0.12,
            reverb_send: 0.36,
        });
        // Beat 3: soft top chord note
        notes.push(ScoreNote {
            beat: b + 2.0,
            midi: high,
            duration_beats: 0.9,
            velocity: 0.09,
            timbre: Timbre::SoftPluck,
            pan: 0.24,
            reverb_send: 0.38,
        });
    }

    // Calm singing marimba/piano melody over 8 bars.
    let melody: &[(f32, f32, f32, Timbre)] = &[
        (0.0, 69.0, 1.4, Timbre::WarmPiano),   // A4
        (1.5, 72.0, 1.2, Timbre::WarmPiano),   // C5
        (3.0, 74.0, 1.5, Timbre::Marimba),     // D5
        (4.5, 72.0, 1.0, Timbre::Marimba),     // C5
        (6.0, 70.0, 1.5, Timbre::WarmPiano),   // Bb4
        (7.5, 69.0, 1.2, Timbre::WarmPiano),   // A4
        (9.0, 67.0, 2.2, Timbre::CelestaBell), // G4
        (12.0, 69.0, 1.4, Timbre::WarmPiano),  // A4
        (13.5, 72.0, 1.3, Timbre::Marimba),    // C5
        (15.0, 74.0, 1.5, Timbre::WarmPiano),  // D5
        (16.5, 77.0, 1.2, Timbre::CelestaBell),// F5
        (18.0, 76.0, 1.4, Timbre::WarmPiano),  // E5
        (19.5, 72.0, 1.2, Timbre::Marimba),    // C5
        (21.0, 77.0, 2.5, Timbre::CelestaBell),// F5 (peaceful home cadence)
    ];

    for &(beat, midi, dur, timbre) in melody {
        notes.push(ScoreNote {
            beat,
            midi,
            duration_beats: dur,
            velocity: 0.17,
            timbre,
            pan: ((beat * 0.35).sin()) * 0.22,
            reverb_send: 0.44,
        });
    }

    SceneMusicProfile {
        id: "kitchen_table".to_string(),
        bpm: 74.0,
        loop_beats: 24.0,
        notes,
    }
}

pub struct MusicSequencer {
    active_profile_id: String,
    current_beat: f32,
    pending_one_shots: Vec<ScheduledNote>,
    duck_target: f32,
    duck_level: f32,
    duck_hold_sec: f32,
}

impl Default for MusicSequencer {
    fn default() -> Self {
        Self {
            active_profile_id: "kitchen_table".to_string(),
            current_beat: 0.0,
            pending_one_shots: Vec::new(),
            duck_target: 1.0,
            duck_level: 1.0,
            duck_hold_sec: 0.0,
        }
    }
}

impl MusicSequencer {
    pub fn set_profile(&mut self, id: String) {
        if self.active_profile_id != id {
            self.active_profile_id = id;
            self.current_beat = 0.0;
        }
    }

    /// Temporarily lowers background music (e.g. to 18% during victory or sad jingles).
    pub fn duck_music(&mut self, level: f32, hold_sec: f32) {
        self.duck_target = level.clamp(0.08, 1.0);
        self.duck_hold_sec = self.duck_hold_sec.max(hold_sec);
    }

    pub fn schedule_one_shot(&mut self, note: ScheduledNote) {
        self.pending_one_shots.push(note);
    }

    pub fn music_gain(&self) -> f32 {
        self.duck_level
    }

    pub fn advance(&mut self, dt: f32, voices: &mut VoicePool, registry: &MusicProfileRegistry) {
        // Update smooth ducking envelope.
        if self.duck_hold_sec > 0.0 {
            self.duck_hold_sec = (self.duck_hold_sec - dt).max(0.0);
        } else {
            self.duck_target = 1.0;
        }
        let duck_rate = if self.duck_target < self.duck_level {
            14.0
        } else {
            2.4
        };
        self.duck_level += (self.duck_target - self.duck_level) * (1.0 - (-duck_rate * dt).exp());

        // Trigger due one-shot SFX notes.
        let mut i = 0;
        while i < self.pending_one_shots.len() {
            self.pending_one_shots[i].delay_sec -= dt;
            if self.pending_one_shots[i].delay_sec <= 0.0 {
                let item = self.pending_one_shots.swap_remove(i);
                voices.trigger(item.trigger);
            } else {
                i += 1;
            }
        }

        // Advance background scene loop.
        let profile = registry.get(&self.active_profile_id);
        let beats_per_sec = profile.bpm / 60.0;
        let prev_beat = self.current_beat;
        let next_beat = prev_beat + dt * beats_per_sec;
        let loop_len = profile.loop_beats.max(1.0);
        let wrapped = next_beat >= loop_len;
        let wrapped_next = next_beat % loop_len;

        for note in &profile.notes {
            let triggered = if !wrapped {
                note.beat >= prev_beat && note.beat < next_beat
            } else {
                note.beat >= prev_beat || note.beat < wrapped_next
            };
            if triggered {
                voices.trigger(NoteTrigger {
                    timbre: note.timbre,
                    freq_hz: midi_to_hz(note.midi),
                    pitch_end_hz: None,
                    velocity: note.velocity,
                    duration_sec: note.duration_beats / beats_per_sec,
                    pan: note.pan,
                    reverb_send: note.reverb_send,
                    bus: AudioBus::Music,
                    custom_adsr: None,
                });
            }
        }

        self.current_beat = wrapped_next;
    }
}
