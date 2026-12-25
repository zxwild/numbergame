use number_core::AudioCue;

use crate::dsp::{AdsrSpec, midi_to_hz};
use crate::music::{MusicSequencer, ScheduledNote};
use crate::voice::{AudioBus, NoteTrigger, Timbre, VoicePool};

/// Major ascending notes for apples 1..=10 landing on Plate 3 (C5 up to E6).
const APPLE_LAND_SCALE_MIDI: [f32; 10] = [
    60.0, 62.0, 64.0, 65.0, 67.0, 69.0, 71.0, 72.0, 74.0, 76.0,
];

/// Triggers procedural sound effects and melodies for each [`AudioCue`].
pub fn trigger_audio_cue(
    cue: AudioCue,
    voices: &mut VoicePool,
    sequencer: &mut MusicSequencer,
) {
    match cue {
        AudioCue::ApplePickup => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::SoftPluck,
                freq_hz: midi_to_hz(67.0),
                pitch_end_hz: Some(midi_to_hz(72.0)),
                velocity: 0.36,
                duration_sec: 0.08,
                pan: 0.0,
                reverb_send: 0.18,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::AppleLand { count_in_target } => {
            // Warm musical marimba "pop" ascending along the major scale as apples fill Plate 3.
            let idx = (count_in_target.saturating_sub(1) as usize).min(APPLE_LAND_SCALE_MIDI.len() - 1);
            let midi = APPLE_LAND_SCALE_MIDI[idx];
            let pan = ((idx as f32 - 4.5) * 0.06).clamp(-0.32, 0.32);
            voices.trigger(NoteTrigger {
                timbre: Timbre::Marimba,
                freq_hz: midi_to_hz(midi),
                pitch_end_hz: Some(midi_to_hz(midi + 0.35)),
                velocity: 0.56,
                duration_sec: 0.16,
                pan,
                reverb_send: 0.28,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
            // Subtle bright bell overtone for joyful polish.
            voices.trigger(NoteTrigger {
                timbre: Timbre::CelestaBell,
                freq_hz: midi_to_hz(midi + 12.0),
                pitch_end_hz: None,
                velocity: 0.16,
                duration_sec: 0.18,
                pan: -pan * 0.5,
                reverb_send: 0.38,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::RollerStep => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::Marimba,
                freq_hz: midi_to_hz(79.0),
                pitch_end_hz: Some(midi_to_hz(81.0)),
                velocity: 0.34,
                duration_sec: 0.06,
                pan: 0.14,
                reverb_send: 0.14,
                bus: AudioBus::Sfx,
                custom_adsr: Some(AdsrSpec {
                    attack_sec: 0.002,
                    decay_sec: 0.045,
                    sustain_level: 0.0,
                    release_sec: 0.03,
                }),
            });
        }

        AudioCue::ButtonClick => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::Marimba,
                freq_hz: midi_to_hz(74.0),
                pitch_end_hz: Some(midi_to_hz(76.0)),
                velocity: 0.36,
                duration_sec: 0.08,
                pan: 0.0,
                reverb_send: 0.16,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::Victory => {
            // Duck background music cleanly while playing joyful celebratory victory jingle.
            sequencer.duck_music(0.18, 1.45);
            let fanfare: &[(f32, f32, f32, Timbre, f32)] = &[
                (0.00, 65.0, 0.18, Timbre::Marimba, -0.18),     // F4
                (0.11, 69.0, 0.18, Timbre::Marimba, -0.06),     // A4
                (0.22, 72.0, 0.22, Timbre::CelestaBell, 0.08),  // C5
                (0.35, 77.0, 0.58, Timbre::CelestaBell, 0.0),   // F5
                (0.35, 69.0, 0.52, Timbre::WarmPiano, -0.25),   // A4 harmony
                (0.35, 72.0, 0.52, Timbre::WarmPiano, 0.25),    // C5 harmony
                (0.55, 81.0, 0.65, Timbre::CelestaBell, 0.18),  // A5 sparkle
            ];
            for &(delay, midi, dur, timbre, pan) in fanfare {
                sequencer.schedule_one_shot(ScheduledNote {
                    delay_sec: delay,
                    trigger: NoteTrigger {
                        timbre,
                        freq_hz: midi_to_hz(midi),
                        pitch_end_hz: None,
                        velocity: 0.52,
                        duration_sec: dur,
                        pan,
                        reverb_send: 0.48,
                        bus: AudioBus::Sfx,
                        custom_adsr: None,
                    },
                });
            }
        }

        AudioCue::WrongAnswer => {
            // Gentle, encouraging descending sad motif (never harsh or alarming for young kids).
            sequencer.duck_music(0.22, 0.95);
            let sad_notes: &[(f32, f32, f32, f32)] = &[
                (0.00, 64.0, 0.24, -0.10), // E4
                (0.22, 62.0, 0.24, 0.05),  // D4
                (0.44, 60.0, 0.42, 0.0),   // C4 (gentle droop)
            ];
            for &(delay, midi, dur, pan) in sad_notes {
                sequencer.schedule_one_shot(ScheduledNote {
                    delay_sec: delay,
                    trigger: NoteTrigger {
                        timbre: Timbre::WarmPiano,
                        freq_hz: midi_to_hz(midi),
                        pitch_end_hz: Some(midi_to_hz(midi - 0.45)),
                        velocity: 0.42,
                        duration_sec: dur,
                        pan,
                        reverb_send: 0.36,
                        bus: AudioBus::Sfx,
                        custom_adsr: None,
                    },
                });
            }
        }

        AudioCue::CurtainClose => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::FabricNoise,
                freq_hz: 240.0,
                pitch_end_hz: Some(140.0),
                velocity: 0.26,
                duration_sec: 0.42,
                pan: 0.0,
                reverb_send: 0.25,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::CurtainOpen => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::FabricNoise,
                freq_hz: 160.0,
                pitch_end_hz: Some(320.0),
                velocity: 0.22,
                duration_sec: 0.46,
                pan: 0.0,
                reverb_send: 0.28,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::LevelUp => {
            let notes = [72.0_f32, 76.0, 79.0, 84.0];
            for (i, &midi) in notes.iter().enumerate() {
                sequencer.schedule_one_shot(ScheduledNote {
                    delay_sec: 0.55 + i as f32 * 0.09,
                    trigger: NoteTrigger {
                        timbre: Timbre::CelestaBell,
                        freq_hz: midi_to_hz(midi),
                        pitch_end_hz: None,
                        velocity: 0.38,
                        duration_sec: 0.34,
                        pan: (i as f32 - 1.5) * 0.18,
                        reverb_send: 0.52,
                        bus: AudioBus::Sfx,
                        custom_adsr: None,
                    },
                });
            }
        }

        AudioCue::LevelDown => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::SoftPluck,
                freq_hz: midi_to_hz(67.0),
                pitch_end_hz: Some(midi_to_hz(62.0)),
                velocity: 0.28,
                duration_sec: 0.30,
                pan: 0.0,
                reverb_send: 0.35,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }
    }
}
