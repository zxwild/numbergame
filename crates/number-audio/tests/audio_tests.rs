use number_audio::engine::{AudioCommand, AudioSynthEngine};
use number_core::{AudioConfig, AudioCue};

#[test]
fn synth_renders_calm_music_and_all_cues_without_nan_or_clipping() {
    let mut engine = AudioSynthEngine::new(48_000.0, AudioConfig::default());
    let mut buf = vec![0.0_f32; 48_000 * 2]; // 1 second stereo

    // Render 1 second of calm kitchen background music.
    engine.render_interleaved_f32(&mut buf, 2);
    let max_music = buf.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
    assert!(max_music > 0.01, "background music should be audible");
    assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));

    // Trigger rising-scale apple pops, victory, and sad answer cues.
    for count in 1..=10 {
        engine.apply_command(AudioCommand::TriggerCue(AudioCue::AppleLand {
            count_in_target: count,
        }));
    }
    engine.apply_command(AudioCommand::TriggerCue(AudioCue::Victory));
    engine.render_interleaved_f32(&mut buf, 2);
    assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    let max_victory = buf.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
    assert!(max_victory > 0.05);

    engine.apply_command(AudioCommand::TriggerCue(AudioCue::WrongAnswer));
    engine.render_interleaved_f32(&mut buf, 2);
    assert!(buf.iter().all(|s| s.is_finite() && s.abs() <= 1.0));

    // Muting silences output completely.
    engine.apply_command(AudioCommand::SetVolumes(AudioConfig {
        muted: true,
        ..AudioConfig::default()
    }));
    engine.render_interleaved_f32(&mut buf, 2);
    assert!(buf.iter().all(|&s| s == 0.0));
}
