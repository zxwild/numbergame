use bevy::prelude::*;
use number_core::{
    AudioCue, DifficultyTransition, GameLoopPhase, generate_problem,
};
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::curtain::{CurtainState, ease_curtain_close, ease_curtain_open};
use crate::items::{
    GroupTransferState, InteractiveItem, PlayfieldLayout, launch_auto_collect_remaining_items,
};
use crate::resources::{
    ActiveDifficulty, ActiveProblemState, AudioCueMessage, GameConfigResource,
    ProfileManagerResource, RestartRoundRequest, RoundPreparedMessage, SpawnSceneMessage,
    SubmitAnswerRequest, SwitchSceneRequest,
};
use crate::scene_plugin::{ActiveScene, RoundItemRoot, SceneRoot};

/// Deterministic RNG resource used for arithmetic problem generation.
#[derive(Resource)]
pub struct ProblemRng(pub StdRng);

impl Default for ProblemRng {
    fn default() -> Self {
        let seed: u64 = rand::random();
        Self(StdRng::seed_from_u64(seed))
    }
}

/// Live state machine driving curtain transitions, answer checks, auto-collect, and celebration.
#[derive(Resource, Debug, Clone)]
pub struct GameLoopState {
    pub phase: GameLoopPhase,
    pub phase_elapsed: f32,
    pub initial_boot: bool,
    pub round_prepared_for_hold: bool,
}

impl Default for GameLoopState {
    fn default() -> Self {
        Self {
            phase: GameLoopPhase::CurtainHold,
            phase_elapsed: 0.0,
            initial_boot: true,
            round_prepared_for_hold: false,
        }
    }
}

/// Handles scene switch and restart-round requests by lowering the curtain.
pub fn handle_scene_and_restart_requests(
    mut switch_reader: MessageReader<SwitchSceneRequest>,
    mut restart_reader: MessageReader<RestartRoundRequest>,
    mut active_scene: ResMut<ActiveScene>,
    mut game_loop: ResMut<GameLoopState>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    let mut trigger_close = false;
    for req in switch_reader.read() {
        active_scene.pending = Some(req.0.clone());
        trigger_close = true;
    }
    if restart_reader.read().next().is_some() {
        trigger_close = true;
    }

    if trigger_close
        && !matches!(
            game_loop.phase,
            GameLoopPhase::CurtainClosing | GameLoopPhase::CurtainHold
        )
    {
        game_loop.phase = GameLoopPhase::CurtainClosing;
        game_loop.phase_elapsed = 0.0;
        audio_writer.write(AudioCueMessage(AudioCue::CurtainClose));
    }
}

/// Processes answer submissions from the cylindrical roller UI.
#[allow(clippy::too_many_arguments)]
pub fn handle_submit_answer(
    mut submit_reader: MessageReader<SubmitAnswerRequest>,
    config: Res<GameConfigResource>,
    layout: Res<PlayfieldLayout>,
    mut game_loop: ResMut<GameLoopState>,
    mut problem_state: ResMut<ActiveProblemState>,
    mut difficulty: ResMut<ActiveDifficulty>,
    mut profiles: Option<ResMut<ProfileManagerResource>>,
    mut transfer: ResMut<GroupTransferState>,
    mut items_q: Query<(Entity, &mut InteractiveItem, &mut Transform)>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    let Some(req) = submit_reader.read().last().copied() else {
        return;
    };
    if game_loop.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }

    let guess = req.0;
    if problem_state.problem.is_correct(guess) {
        problem_state.solved_answer = Some(guess);
        problem_state.wrong_feedback_timer = 0.0;
        problem_state.last_wrong_guess = None;

        // Record mastery on clean first-try solve; if the child already had a mistake on this round,
        // the mistake was already recorded, so we just update stats without triggering promotion.
        let mut transition = None;
        if let Some(ref mut mgr) = profiles {
            if !problem_state.had_error_this_round {
                if let Ok(tr) = mgr.0.record_attempt(true, &config.0.adaptive) {
                    transition = Some(tr);
                }
            } else {
                // Still reward solving the question by recording a correct count without promoting.
                if let Ok(tr) = mgr.0.record_attempt(true, &config.0.adaptive) {
                    transition = Some(tr);
                }
            }
            let next_stage = mgr.0.active_stage();
            *difficulty = ActiveDifficulty::from_config(&config.0, next_stage);
        }
        problem_state.last_transition = transition;

        // Check if any source items still need to fly automatically to Plate 3.
        let launched = launch_auto_collect_remaining_items(
            &layout,
            config.0.game_loop.auto_transfer_stagger_secs,
            config.0.game_loop.auto_transfer_flight_secs,
            &mut transfer,
            &mut items_q,
        );
        let any_flying = launched > 0 || items_q.iter().any(|(_, item, _)| item.is_flying());

        if any_flying {
            game_loop.phase = GameLoopPhase::AutoCollecting;
            game_loop.phase_elapsed = 0.0;
        } else {
            enter_celebration(&mut game_loop, &problem_state, &mut audio_writer);
        }
    } else {
        // Wrong answer: keep apples where they are so the child can move & recount them.
        problem_state.had_error_this_round = true;
        problem_state.wrong_feedback_timer = config.0.game_loop.wrong_feedback_secs;
        problem_state.last_wrong_guess = Some(guess);

        if let Some(ref mut mgr) = profiles
            && let Ok(tr) = mgr.0.record_attempt(false, &config.0.adaptive)
        {
            problem_state.last_transition = Some(tr);
            let next_stage = mgr.0.active_stage();
            *difficulty = ActiveDifficulty::from_config(&config.0, next_stage);
            if matches!(tr, DifficultyTransition::Demoted { .. }) {
                audio_writer.write(AudioCueMessage(AudioCue::LevelDown));
            }
        }
        audio_writer.write(AudioCueMessage(AudioCue::WrongAnswer));
    }
}

fn enter_celebration(
    game_loop: &mut GameLoopState,
    problem_state: &ActiveProblemState,
    audio_writer: &mut MessageWriter<AudioCueMessage>,
) {
    game_loop.phase = GameLoopPhase::Celebrating;
    game_loop.phase_elapsed = 0.0;
    audio_writer.write(AudioCueMessage(AudioCue::Victory));
    if matches!(
        problem_state.last_transition,
        Some(DifficultyTransition::Promoted { .. })
    ) {
        audio_writer.write(AudioCueMessage(AudioCue::LevelUp));
    }
}

/// Main per-frame advancement of the round & theatrical curtain state machine.
#[allow(clippy::too_many_arguments)]
pub fn step_game_loop(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<GameConfigResource>,
    mut rng: ResMut<ProblemRng>,
    difficulty: Res<ActiveDifficulty>,
    mut active_scene: ResMut<ActiveScene>,
    mut game_loop: ResMut<GameLoopState>,
    mut curtain: ResMut<CurtainState>,
    mut problem_state: ResMut<ActiveProblemState>,
    mut transfer: ResMut<GroupTransferState>,
    scene_roots: Query<Entity, With<SceneRoot>>,
    round_items: Query<Entity, With<RoundItemRoot>>,
    items_q: Query<&InteractiveItem>,
    mut spawn_scene_writer: MessageWriter<SpawnSceneMessage>,
    mut round_prepared_writer: MessageWriter<RoundPreparedMessage>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    let dt = time.delta_secs().min(0.05);
    game_loop.phase_elapsed += dt;

    // Decay wrong-answer feedback timer smoothly.
    if problem_state.wrong_feedback_timer > 0.0 {
        problem_state.wrong_feedback_timer = (problem_state.wrong_feedback_timer - dt).max(0.0);
    }

    // Smoothly animate celebration sparkle intensity.
    let target_celeb = if game_loop.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    problem_state.celebration_intensity +=
        (target_celeb - problem_state.celebration_intensity) * (1.0 - (-8.0 * dt).exp());

    let timings = config.0.game_loop;

    match game_loop.phase {
        GameLoopPhase::CurtainClosing => {
            let t = (game_loop.phase_elapsed / timings.curtain_close_secs).clamp(0.0, 1.0);
            curtain.coverage = ease_curtain_close(t);
            if t >= 1.0 {
                curtain.coverage = 1.0;
                game_loop.phase = GameLoopPhase::CurtainHold;
                game_loop.phase_elapsed = 0.0;
                game_loop.round_prepared_for_hold = false;
            }
        }

        GameLoopPhase::CurtainHold => {
            curtain.coverage = 1.0;

            // Prepare scene and new arithmetic problem exactly once per CurtainHold.
            if !game_loop.round_prepared_for_hold {
                game_loop.round_prepared_for_hold = true;
                if let Some(next_id) = active_scene.pending.take() {
                    active_scene.current = next_id;
                }

                if active_scene.mounted.as_ref() != Some(&active_scene.current) {
                    for entity in scene_roots.iter() {
                        commands.entity(entity).despawn();
                    }
                    active_scene.mounted = Some(active_scene.current.clone());
                    spawn_scene_writer.write(SpawnSceneMessage(active_scene.current.clone()));
                }

                // Clear previous round items & prepare fresh problem behind the closed curtain.
                for entity in round_items.iter() {
                    commands.entity(entity).despawn();
                }
                transfer.reset();

                let prev = if game_loop.initial_boot {
                    None
                } else {
                    Some(&problem_state.problem)
                };
                let next_problem = generate_problem(&difficulty.stage, prev, &mut rng.0);
                let next_round = if game_loop.initial_boot {
                    1
                } else {
                    problem_state.round_index.saturating_add(1)
                };
                game_loop.initial_boot = false;

                *problem_state = ActiveProblemState {
                    round_index: next_round,
                    problem: next_problem.clone(),
                    had_error_this_round: false,
                    wrong_feedback_timer: 0.0,
                    last_wrong_guess: None,
                    solved_answer: None,
                    last_transition: None,
                    celebration_intensity: 0.0,
                    items_in_target: 0,
                };

                round_prepared_writer.write(RoundPreparedMessage {
                    round_index: next_round,
                    problem: next_problem,
                });
            }

            if game_loop.phase_elapsed >= timings.curtain_hold_secs {
                game_loop.phase = GameLoopPhase::CurtainOpening;
                game_loop.phase_elapsed = 0.0;
                audio_writer.write(AudioCueMessage(AudioCue::CurtainOpen));
            }
        }

        GameLoopPhase::CurtainOpening => {
            let t = (game_loop.phase_elapsed / timings.curtain_open_secs).clamp(0.0, 1.0);
            curtain.coverage = ease_curtain_open(t);
            if t >= 1.0 {
                curtain.coverage = 0.0;
                game_loop.phase = GameLoopPhase::AwaitingAnswer;
                game_loop.phase_elapsed = 0.0;
            }
        }

        GameLoopPhase::AwaitingAnswer => {
            curtain.coverage = 0.0;
        }

        GameLoopPhase::AutoCollecting => {
            curtain.coverage = 0.0;
            let still_flying = items_q.iter().any(|item| item.is_flying());
            if !still_flying && game_loop.phase_elapsed >= 0.08 {
                enter_celebration(&mut game_loop, &problem_state, &mut audio_writer);
            }
        }

        GameLoopPhase::Celebrating => {
            curtain.coverage = 0.0;
            if game_loop.phase_elapsed >= timings.celebration_secs {
                game_loop.phase = GameLoopPhase::CurtainClosing;
                game_loop.phase_elapsed = 0.0;
                audio_writer.write(AudioCueMessage(AudioCue::CurtainClose));
            }
        }
    }
}
