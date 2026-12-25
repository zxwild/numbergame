use number_engine::curtain::{ease_curtain_close, ease_curtain_open};
use number_engine::items::{PlayfieldLayout, source_plate_offsets, target_plate_slot_offset};

#[test]
fn curtain_easing_endpoints_are_exact() {
    assert!((ease_curtain_close(0.0) - 0.0).abs() < 1e-4);
    assert!((ease_curtain_close(1.0) - 1.0).abs() < 1e-4);
    assert!((ease_curtain_open(0.0) - 1.0).abs() < 1e-4);
    assert!((ease_curtain_open(1.0) - 0.0).abs() < 1e-4);
}

#[test]
fn triangular_plate_layout_has_no_overlap_and_fits_world() {
    let layout = PlayfieldLayout::default();
    let p1 = layout.groups[0];
    let p2 = layout.groups[1];
    let p3 = layout.groups[2];

    // Plates 1 and 2 are horizontally symmetric and above Plate 3.
    assert!((p1.center.x + p2.center.x).abs() < 1e-3);
    assert!((p1.center.y - p2.center.y).abs() < 1e-3);
    assert!(p3.center.y < p1.center.y);
    assert!(p3.radius > p1.radius);

    // Pairwise plate separation.
    assert!(p1.center.distance(p2.center) > p1.radius + p2.radius + 20.0);
    assert!(p1.center.distance(p3.center) > p1.radius + p3.radius + 20.0);
    assert!(p2.center.distance(p3.center) > p2.radius + p3.radius + 20.0);
}

#[test]
fn ten_target_slots_never_overlap() {
    let positions: Vec<_> = (0..10).map(target_plate_slot_offset).collect();
    for i in 0..positions.len() {
        assert!(positions[i].length() < 95.0);
        for j in (i + 1)..positions.len() {
            let dist = positions[i].distance(positions[j]);
            assert!(
                dist >= 44.0,
                "target slots {i} and {j} overlap: dist = {dist:.1}"
            );
        }
    }
}

#[test]
fn source_plate_offsets_never_overlap_up_to_ten() {
    for count in 1..=10 {
        let positions = source_plate_offsets(count);
        assert_eq!(positions.len(), count as usize);
        for i in 0..positions.len() {
            assert!(positions[i].length() <= 80.0);
            for j in (i + 1)..positions.len() {
                let dist = positions[i].distance(positions[j]);
                assert!(
                    dist >= 36.0,
                    "source count {count}: slots {i} and {j} too close ({dist:.1})"
                );
            }
        }
    }
}

#[test]
fn headless_game_loop_handles_wrong_retry_auto_collect_and_curtain_transition() {
    use std::time::Duration;

    use bevy::prelude::*;
    use bevy::time::TimeUpdateStrategy;
    use number_core::{
        AudioCue, GameConfig, GameLoopPhase, GroupId, GroupRole, InMemoryStorage,
        LocalizationManager, ProfileManager, SceneId,
    };
    use number_engine::NumberEnginePlugin;
    use number_engine::game_loop::GameLoopState;
    use number_engine::items::{
        ITEM_IDLE_Z, InteractiveItem, ItemMotionState, PlayfieldLayout, source_plate_offsets,
    };
    use number_engine::resources::{
        ActiveProblemState, AudioCueMessage, GameConfigResource, LocalizationResource,
        ProfileManagerResource, RoundPreparedMessage, SubmitAnswerRequest,
    };
    use number_engine::scene_plugin::RoundItemRoot;

    let mut app = App::new();
    app.add_plugins(MinimalPlugins);

    let config = GameConfig::default();
    let i18n = LocalizationManager::from_entries(&[("en", "language-name = English\n")], "en")
        .unwrap();
    let mgr =
        ProfileManager::load_or_init_with_default(InMemoryStorage::new(), "en", "Player").unwrap();

    app.insert_resource(GameConfigResource(config))
        .insert_resource(LocalizationResource(i18n))
        .insert_resource(ProfileManagerResource::new(mgr))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .add_plugins(NumberEnginePlugin {
            initial_scene: SceneId::new(SceneId::KITCHEN_TABLE),
            initial_stage: 0,
            spawn_cameras: false,
        });

    // Helper system that spawns headless InteractiveItems when RoundPreparedMessage arrives.
    app.add_systems(
        PostUpdate,
        |mut commands: Commands,
         mut reader: MessageReader<RoundPreparedMessage>,
         layout: Res<PlayfieldLayout>| {
            for msg in reader.read() {
                let mut id = 0u8;
                for spec in &msg.problem.groups {
                    let zone = layout.group(spec.id);
                    for offset in source_plate_offsets(spec.initial_count) {
                        let pos = zone.center + offset;
                        commands.spawn((
                            RoundItemRoot,
                            InteractiveItem {
                                item_id: id,
                                group: spec.id,
                                role: spec.role,
                                home_pos: pos,
                                base_scale: 1.0,
                                hit_radius: 34.0,
                                motion: ItemMotionState::Idle,
                                settle_bounce: 0.0,
                                phase_offset: 0.0,
                            },
                            Transform::from_xyz(pos.x, pos.y, ITEM_IDLE_Z),
                        ));
                        id += 1;
                    }
                }
            }
        },
    );

    // Track emitted audio cues across frames.
    #[derive(Resource, Default)]
    struct RecordedCues(Vec<AudioCue>);
    app.init_resource::<RecordedCues>().add_systems(
        PostUpdate,
        |mut reader: MessageReader<AudioCueMessage>, mut log: ResMut<RecordedCues>| {
            for m in reader.read() {
                log.0.push(m.0);
            }
        },
    );

    // 1. Advance through CurtainHold + CurtainOpening until AwaitingAnswer.
    for _ in 0..30 {
        app.update();
        if app.world().resource::<GameLoopState>().phase == GameLoopPhase::AwaitingAnswer {
            break;
        }
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );

    let answer = app.world().resource::<ActiveProblemState>().problem.answer;
    assert!((2..=3).contains(&answer)); // stage 0 is add_to_3

    // 2. Submit a wrong answer: must stay in AwaitingAnswer, keep items on source plates, emit WrongAnswer.
    let wrong = if answer == 2 { 3 } else { 2 };
    app.world_mut().write_message(SubmitAnswerRequest(wrong));
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
    assert!(app.world().resource::<ActiveProblemState>().had_error_this_round);
    assert!(
        app.world()
            .resource::<RecordedCues>()
            .0
            .contains(&AudioCue::WrongAnswer)
    );
    let source_items_remaining = app
        .world_mut()
        .query::<&InteractiveItem>()
        .iter(app.world())
        .filter(|i| i.role == GroupRole::Source)
        .count();
    assert_eq!(source_items_remaining, answer as usize);

    // 3. Submit the correct answer directly without moving apples: triggers AutoCollecting -> Celebrating.
    app.world_mut().write_message(SubmitAnswerRequest(answer));
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AutoCollecting
    );

    for _ in 0..40 {
        app.update();
        if app.world().resource::<GameLoopState>().phase == GameLoopPhase::Celebrating {
            break;
        }
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Celebrating
    );
    assert!(
        app.world()
            .resource::<RecordedCues>()
            .0
            .contains(&AudioCue::Victory)
    );
    let target_items = app
        .world_mut()
        .query::<&InteractiveItem>()
        .iter(app.world())
        .filter(|i| i.group == GroupId::GROUP_3 && i.role == GroupRole::Target)
        .count();
    assert_eq!(target_items, answer as usize);

    // 4. Advance past celebration and curtain transition into round 2.
    for _ in 0..80 {
        app.update();
        if app.world().resource::<ActiveProblemState>().round_index == 2
            && app.world().resource::<GameLoopState>().phase == GameLoopPhase::AwaitingAnswer
        {
            break;
        }
    }
    assert_eq!(app.world().resource::<ActiveProblemState>().round_index, 2);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
}

