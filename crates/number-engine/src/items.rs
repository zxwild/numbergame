use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use number_core::{AudioCue, GameLoopPhase, GroupId, GroupRole};

use crate::game_loop::GameLoopState;
use crate::resources::{
    ActiveProblemState, AudioCueMessage, GameConfigResource, UiModalBlocking,
};
use crate::viewport::Scene2dCamera;

/// World-space geometry for the 3 plates arranged in a balanced triangle on the kitchen table.
#[derive(Resource, Debug, Clone)]
pub struct PlayfieldLayout {
    pub groups: [GroupZoneSpec; 3],
}

#[derive(Debug, Clone, Copy)]
pub struct GroupZoneSpec {
    pub id: GroupId,
    pub center: Vec2,
    pub radius: f32,
}

impl Default for PlayfieldLayout {
    fn default() -> Self {
        Self {
            groups: [
                // Plate 1: upper-left source plate
                GroupZoneSpec {
                    id: GroupId::GROUP_1,
                    center: Vec2::new(-235.0, 118.0),
                    radius: 108.0,
                },
                // Plate 2: upper-right source plate
                GroupZoneSpec {
                    id: GroupId::GROUP_2,
                    center: Vec2::new(235.0, 118.0),
                    radius: 108.0,
                },
                // Plate 3: larger lower-center target plate (above the floating answer drum)
                GroupZoneSpec {
                    id: GroupId::GROUP_3,
                    center: Vec2::new(0.0, -70.0),
                    radius: 136.0,
                },
            ],
        }
    }
}

impl PlayfieldLayout {
    pub fn group(&self, id: GroupId) -> GroupZoneSpec {
        self.groups[(id.0 as usize).min(2)]
    }
}

/// Computes clean, non-overlapping local offsets for `count` items on a source plate (`radius ~ 108`).
pub fn source_plate_offsets(count: u8) -> Vec<Vec2> {
    let n = count.min(10) as usize;
    match n {
        0 => Vec::new(),
        1 => vec![Vec2::ZERO],
        2 => vec![Vec2::new(-30.0, 6.0), Vec2::new(30.0, -6.0)],
        3 => vec![
            Vec2::new(0.0, 30.0),
            Vec2::new(-32.0, -20.0),
            Vec2::new(32.0, -20.0),
        ],
        4 => vec![
            Vec2::new(-30.0, 26.0),
            Vec2::new(30.0, 26.0),
            Vec2::new(-30.0, -26.0),
            Vec2::new(30.0, -26.0),
        ],
        5 => vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(-40.0, 30.0),
            Vec2::new(40.0, 30.0),
            Vec2::new(-40.0, -30.0),
            Vec2::new(40.0, -30.0),
        ],
        6 => vec![
            Vec2::new(-44.0, 24.0),
            Vec2::new(0.0, 28.0),
            Vec2::new(44.0, 24.0),
            Vec2::new(-44.0, -24.0),
            Vec2::new(0.0, -28.0),
            Vec2::new(44.0, -24.0),
        ],
        7 => {
            let mut out = vec![Vec2::ZERO];
            for i in 0..6 {
                let a = FRAC_PI_2 + i as f32 * (TAU / 6.0);
                out.push(Vec2::new(a.cos() * 54.0, a.sin() * 50.0));
            }
            out
        }
        8 => {
            let mut out = vec![Vec2::new(-22.0, 0.0), Vec2::new(22.0, 0.0)];
            for i in 0..6 {
                let a = FRAC_PI_2 + i as f32 * (TAU / 6.0);
                out.push(Vec2::new(a.cos() * 64.0, a.sin() * 56.0));
            }
            out
        }
        9 => {
            let mut out = vec![Vec2::ZERO];
            for i in 0..8 {
                let a = FRAC_PI_2 + i as f32 * (TAU / 8.0);
                out.push(Vec2::new(a.cos() * 64.0, a.sin() * 58.0));
            }
            out
        }
        _ => {
            let mut out = Vec::with_capacity(10);
            for i in 0..3 {
                let a = FRAC_PI_2 + i as f32 * (TAU / 3.0);
                out.push(Vec2::new(a.cos() * 27.0, a.sin() * 25.0));
            }
            for i in 0..7 {
                let a = FRAC_PI_2 + 0.25 + i as f32 * (TAU / 7.0);
                out.push(Vec2::new(a.cos() * 68.0, a.sin() * 62.0));
            }
            out
        }
    }
}

/// Computes deterministic non-overlapping slot offset `slot_index` (`0..10`) inside Plate 3 (`radius ~ 136`).
pub fn target_plate_slot_offset(slot_index: usize) -> Vec2 {
    let idx = slot_index % 10;
    if idx < 3 {
        let a = FRAC_PI_2 + idx as f32 * (TAU / 3.0);
        Vec2::new(a.cos() * 34.0, a.sin() * 30.0)
    } else {
        let outer = idx - 3;
        let a = FRAC_PI_2 + 0.22 + outer as f32 * (TAU / 7.0);
        Vec2::new(a.cos() * 82.0, a.sin() * 72.0)
    }
}

/// Live motion state for one interactive apple / countable item.
#[derive(Debug, Clone)]
pub enum ItemMotionState {
    Idle,
    Dragging,
    Flying {
        start: Vec2,
        end: Vec2,
        arc_height: f32,
        elapsed: f32,
        duration: f32,
        delay: f32,
        target_group: GroupId,
        target_role: GroupRole,
        target_slot: usize,
        play_land_sound: bool,
    },
}

/// Component attached to every countable item entity spawned by a scene.
#[derive(Component, Debug, Clone)]
pub struct InteractiveItem {
    pub item_id: u8,
    pub group: GroupId,
    pub role: GroupRole,
    pub home_pos: Vec2,
    pub base_scale: f32,
    pub hit_radius: f32,
    pub motion: ItemMotionState,
    /// Brief landing bounce timer (`> 0` immediately after touching down on a plate).
    pub settle_bounce: f32,
    /// Gentle idle bob phase so apples feel subtly alive.
    pub phase_offset: f32,
}

impl InteractiveItem {
    pub fn is_in_source(&self) -> bool {
        self.role == GroupRole::Source
    }

    pub fn is_flying(&self) -> bool {
        matches!(self.motion, ItemMotionState::Flying { .. })
    }
}

/// Tracks target slot reservations & visual highlight of Plate 3 during drag.
#[derive(Resource, Debug, Default)]
pub struct GroupTransferState {
    pub next_target_slot: usize,
    pub target_highlighted: bool,
    pub active_drag: Option<ActiveDrag>,
}

#[derive(Debug, Clone)]
pub struct ActiveDrag {
    pub entity: Entity,
    pub grab_offset: Vec2,
    pub press_world_pos: Vec2,
    pub max_travel: f32,
    pub touch_id: Option<u64>,
}

impl GroupTransferState {
    pub fn reset(&mut self) {
        self.next_target_slot = 0;
        self.target_highlighted = false;
        self.active_drag = None;
    }

    pub fn reserve_target_slot(&mut self, layout: &PlayfieldLayout) -> (usize, Vec2) {
        let slot = self.next_target_slot;
        self.next_target_slot = self.next_target_slot.saturating_add(1);
        let target_plate = layout.group(GroupId::GROUP_3);
        let pos = target_plate.center + target_plate_slot_offset(slot);
        (slot, pos)
    }
}

/// Base Z-layers for items on plates vs dragged/flying items.
pub const ITEM_IDLE_Z: f32 = 20.0;
pub const ITEM_FLYING_Z: f32 = 45.0;
pub const ITEM_DRAGGING_Z: f32 = 60.0;

/// Handles mouse & touch drag-and-drop AND tap/click-to-fly for items in `GroupRole::Source`.
#[allow(clippy::too_many_arguments)]
pub fn handle_item_pointer_input(
    game_loop: Res<GameLoopState>,
    blocking: Res<UiModalBlocking>,
    layout: Res<PlayfieldLayout>,
    config: Res<GameConfigResource>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Scene2dCamera>>,
    mut transfer: ResMut<GroupTransferState>,
    mut items_q: Query<(Entity, &mut InteractiveItem, &mut Transform)>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    if game_loop.phase != GameLoopPhase::AwaitingAnswer || blocking.is_open {
        transfer.target_highlighted = false;
        if let Some(drag) = transfer.active_drag.take()
            && let Ok((_, mut item, _)) = items_q.get_mut(drag.entity)
        {
            item.motion = ItemMotionState::Idle;
        }
        return;
    }

    let (Some(mouse), Some(touches)) = (mouse, touches) else {
        return;
    };
    let Ok((camera, cam_transform)) = camera_q.single() else {
        return;
    };

    let screen_to_world = |screen_pos: Vec2| -> Option<Vec2> {
        camera.viewport_to_world_2d(cam_transform, screen_pos).ok()
    };

    // Determine unified pointer events (mouse or primary touch).
    let mut just_pressed: Option<(Vec2, Option<u64>)> = None;
    let mut current_pos: Option<Vec2> = None;
    let mut just_released = false;

    if let Some(drag) = &transfer.active_drag {
        if let Some(tid) = drag.touch_id {
            if let Some(t) = touches.get_pressed(tid) {
                current_pos = screen_to_world(t.position());
            } else {
                if let Some(t) = touches.get_released(tid) {
                    current_pos = screen_to_world(t.position());
                }
                just_released = true;
            }
        } else {
            if let Ok(window) = window_q.single()
                && let Some(cursor) = window.cursor_position()
            {
                current_pos = screen_to_world(cursor);
            }
            if mouse.just_released(MouseButton::Left) || !mouse.pressed(MouseButton::Left) {
                just_released = true;
            }
        }
    } else if !blocking.pointer_over_ui {
        if mouse.just_pressed(MouseButton::Left) {
            if let Ok(window) = window_q.single()
                && let Some(cursor) = window.cursor_position()
                && let Some(world) = screen_to_world(cursor)
            {
                just_pressed = Some((world, None));
            }
        } else if let Some(touch) = touches.iter_just_pressed().next()
            && let Some(world) = screen_to_world(touch.position())
        {
            just_pressed = Some((world, Some(touch.id())));
        }
    }

    // 1. Start drag/tap on closest idle source item within hit radius.
    if let Some((world_pos, touch_id)) = just_pressed {
        let mut best: Option<(Entity, f32, Vec2)> = None;
        for (entity, item, transform) in items_q.iter() {
            if !item.is_in_source() || !matches!(item.motion, ItemMotionState::Idle) {
                continue;
            }
            let pos = transform.translation.truncate();
            let dist = pos.distance(world_pos);
            if dist <= item.hit_radius
                && best.is_none_or(|(_, best_dist, _)| dist < best_dist)
            {
                best = Some((entity, dist, pos));
            }
        }

        if let Some((entity, _, item_pos)) = best
            && let Ok((_, mut item, mut transform)) = items_q.get_mut(entity)
        {
            item.motion = ItemMotionState::Dragging;
            transform.translation.z = ITEM_DRAGGING_Z;
            transfer.active_drag = Some(ActiveDrag {
                entity,
                grab_offset: item_pos - world_pos,
                press_world_pos: world_pos,
                max_travel: 0.0,
                touch_id,
            });
            transfer.target_highlighted = true;
            audio_writer.write(AudioCueMessage(AudioCue::ApplePickup));
        }
        return;
    }

    // 2. Continue active drag or finish on release.
    if let Some(mut drag) = transfer.active_drag.take() {
        let target_zone = layout.group(GroupId::GROUP_3);

        if let Some(world_pos) = current_pos {
            let travel = world_pos.distance(drag.press_world_pos);
            drag.max_travel = drag.max_travel.max(travel);

            if let Ok((_, _, mut transform)) = items_q.get_mut(drag.entity) {
                let desired = world_pos + drag.grab_offset;
                transform.translation.x = desired.x;
                transform.translation.y = desired.y;
                transform.translation.z = ITEM_DRAGGING_Z;
            }
        }

        if just_released {
            transfer.target_highlighted = false;
            if let Ok((_, mut item, transform)) = items_q.get_mut(drag.entity) {
                let cur_pos = transform.translation.truncate();
                let is_tap = drag.max_travel < 16.0;
                let near_target =
                    cur_pos.distance(target_zone.center) <= target_zone.radius + 55.0;

                if is_tap || near_target {
                    let (slot, dest) = transfer.reserve_target_slot(&layout);
                    let dist = cur_pos.distance(dest);
                    let duration = (config.0.game_loop.auto_transfer_flight_secs
                        * (dist / 260.0).clamp(0.45, 1.15))
                    .max(0.18);
                    item.motion = ItemMotionState::Flying {
                        start: cur_pos,
                        end: dest,
                        arc_height: (dist * 0.28).clamp(32.0, 110.0),
                        elapsed: 0.0,
                        duration,
                        delay: 0.0,
                        target_group: GroupId::GROUP_3,
                        target_role: GroupRole::Target,
                        target_slot: slot,
                        play_land_sound: true,
                    };
                } else {
                    // Gently return to home position on source plate.
                    let dist = cur_pos.distance(item.home_pos);
                    item.motion = ItemMotionState::Flying {
                        start: cur_pos,
                        end: item.home_pos,
                        arc_height: (dist * 0.16).clamp(18.0, 60.0),
                        elapsed: 0.0,
                        duration: 0.24,
                        delay: 0.0,
                        target_group: item.group,
                        target_role: GroupRole::Source,
                        target_slot: 0,
                        play_land_sound: false,
                    };
                }
            }
        } else {
            transfer.target_highlighted = true;
            transfer.active_drag = Some(drag);
        }
    }
}

/// Schedules staggered automatic flight animations for all remaining items on Source plates
/// when the child selects the right answer directly on the roller.
pub fn launch_auto_collect_remaining_items(
    layout: &PlayfieldLayout,
    stagger_secs: f32,
    flight_secs: f32,
    transfer: &mut GroupTransferState,
    items_q: &mut Query<(Entity, &mut InteractiveItem, &mut Transform)>,
) -> usize {
    // Collect remaining source items ordered left-to-right (Plate 1 then Plate 2) for natural visual flow.
    let mut pending: Vec<(Entity, f32, f32)> = items_q
        .iter()
        .filter(|(_, item, _)| item.is_in_source() && !item.is_flying())
        .map(|(e, _, tf)| (e, tf.translation.x, -tf.translation.y))
        .collect();
    pending.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.2.total_cmp(&b.2)));

    let count = pending.len();
    for (order, (entity, _, _)) in pending.into_iter().enumerate() {
        if let Ok((_, mut item, transform)) = items_q.get_mut(entity) {
            let start = transform.translation.truncate();
            let (slot, dest) = transfer.reserve_target_slot(layout);
            item.motion = ItemMotionState::Flying {
                start,
                end: dest,
                arc_height: 85.0 + (order as f32 % 3.0) * 14.0,
                elapsed: 0.0,
                duration: flight_secs.max(0.22),
                delay: order as f32 * stagger_secs,
                target_group: GroupId::GROUP_3,
                target_role: GroupRole::Target,
                target_slot: slot,
                play_land_sound: true,
            };
        }
    }
    count
}

/// Animates flying arcs, drag lift scale, landing squash-and-stretch, and gentle idle life.
pub fn animate_interactive_items(
    time: Res<Time>,
    mut problem_state: ResMut<ActiveProblemState>,
    mut items_q: Query<(&mut InteractiveItem, &mut Transform)>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    let dt = time.delta_secs().min(0.05);
    let elapsed_now = time.elapsed_secs();

    for (mut item, mut transform) in items_q.iter_mut() {
        let base_s = item.base_scale;

        match &mut item.motion {
            ItemMotionState::Dragging => {
                let target_s = base_s * 1.16;
                let cur_s = transform.scale.x;
                let next_s = cur_s + (target_s - cur_s) * (1.0 - (-18.0 * dt).exp());
                transform.scale = Vec3::new(next_s, next_s, 1.0);
                transform.rotation = Quat::from_rotation_z((elapsed_now * 6.0).sin() * 0.06);
                transform.translation.z = ITEM_DRAGGING_Z;
            }
            ItemMotionState::Flying {
                start,
                end,
                arc_height,
                elapsed,
                duration,
                delay,
                target_group,
                target_role,
                play_land_sound,
                ..
            } => {
                if *delay > 0.0 {
                    *delay = (*delay - dt).max(0.0);
                    continue;
                }
                *elapsed += dt;
                let t = (*elapsed / *duration).clamp(0.0, 1.0);
                // Smooth cubic ease-in-out along ground + parabolic lift.
                let smooth = t * t * (3.0 - 2.0 * t);
                let ground = start.lerp(*end, smooth);
                let lift = (t * std::f32::consts::PI).sin() * *arc_height;
                transform.translation.x = ground.x;
                transform.translation.y = ground.y + lift;
                transform.translation.z = ITEM_FLYING_Z + lift * 0.05;

                // Slight stretch at apex.
                let lift_scale = 1.0 + 0.14 * (t * std::f32::consts::PI).sin();
                transform.scale = Vec3::new(base_s * lift_scale, base_s * lift_scale, 1.0);
                transform.rotation =
                    Quat::from_rotation_z((t * std::f32::consts::PI * 2.0).sin() * 0.12);

                if t >= 1.0 {
                    let landed_group = *target_group;
                    let landed_role = *target_role;
                    let landed_pos = *end;
                    let should_sound = *play_land_sound;

                    item.group = landed_group;
                    item.role = landed_role;
                    item.home_pos = landed_pos;
                    item.motion = ItemMotionState::Idle;
                    item.settle_bounce = 1.0;

                    transform.translation.x = landed_pos.x;
                    transform.translation.y = landed_pos.y;
                    transform.translation.z = ITEM_IDLE_Z + item.item_id as f32 * 0.05;
                    transform.rotation = Quat::IDENTITY;

                    if should_sound && landed_role == GroupRole::Target {
                        problem_state.items_in_target =
                            problem_state.items_in_target.saturating_add(1);
                        audio_writer.write(AudioCueMessage(AudioCue::AppleLand {
                            count_in_target: problem_state.items_in_target,
                        }));
                    }
                }
            }
            ItemMotionState::Idle => {
                if item.settle_bounce > 0.0 {
                    item.settle_bounce = (item.settle_bounce - dt * 3.8).max(0.0);
                    let b = item.settle_bounce;
                    let wobble = (b * std::f32::consts::PI * 2.5).sin() * 0.14 * b;
                    transform.scale =
                        Vec3::new(base_s * (1.0 + wobble), base_s * (1.0 - wobble), 1.0);
                } else {
                    let bob = (elapsed_now * 2.1 + item.phase_offset).sin() * 0.018;
                    transform.scale = Vec3::new(base_s * (1.0 + bob), base_s * (1.0 - bob * 0.5), 1.0);
                }
                transform.translation.z = ITEM_IDLE_Z + item.item_id as f32 * 0.05;
                transform.rotation = Quat::IDENTITY;
            }
        }
    }
}
