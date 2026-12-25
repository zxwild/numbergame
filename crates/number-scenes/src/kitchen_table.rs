use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};
use number_core::{GroupId, GroupRole, SceneId, SceneMeta};
use number_engine::items::{
    GroupTransferState, ITEM_IDLE_Z, InteractiveItem, ItemMotionState, PlayfieldLayout,
    source_plate_offsets,
};
use number_engine::resources::{ActiveProblemState, RoundPreparedMessage, SpawnSceneMessage};
use number_engine::scene_plugin::{AppNumberSceneExt, RoundItemRoot, SceneRoot};
use number_engine::viewport::SCENE_2D_LAYER;

#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct KitchenTableUniform {
    pub wood_light: LinearRgba,
    pub wood_dark: LinearRgba,
    pub wall_tint: LinearRgba,
    pub runner_tint: LinearRgba,
    pub params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct KitchenTableMaterial {
    #[uniform(0)]
    pub data: KitchenTableUniform,
}

impl Material2d for KitchenTableMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("kitchen_table.wgsl")).with_source("embedded"),
        )
    }
}

#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct KitchenPlateUniform {
    pub ceramic_color: LinearRgba,
    pub rim_accent: LinearRgba,
    pub params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct KitchenPlateMaterial {
    #[uniform(0)]
    pub data: KitchenPlateUniform,
}

impl Material2d for KitchenPlateMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("kitchen_plate.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct KitchenAppleUniform {
    pub body_red: LinearRgba,
    pub blush_gold: LinearRgba,
    pub leaf_green: LinearRgba,
    pub params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct KitchenAppleMaterial {
    #[uniform(0)]
    pub data: KitchenAppleUniform,
}

impl Material2d for KitchenAppleMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("kitchen_apple.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(Component)]
struct KitchenTableBackdrop;

#[derive(Component)]
struct KitchenPlateVisual {
    is_target: bool,
}

#[derive(Component)]
struct KitchenAppleVisual;

#[derive(Component)]
struct CelebrationSparkle {
    angle: f32,
    orbit_radius: f32,
    speed: f32,
    phase: f32,
}

/// First scene plugin: **"Kitchen Table"** — honey-oak table, three ceramic plates in a triangle,
/// and small glossy apples moved from Plates 1 & 2 into Plate 3.
pub struct KitchenTableScenePlugin;

impl Plugin for KitchenTableScenePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "kitchen_table.wgsl");
        embedded_asset!(app, "kitchen_plate.wgsl");
        embedded_asset!(app, "kitchen_apple.wgsl");

        app.add_plugins((
            Material2dPlugin::<KitchenTableMaterial>::default(),
            Material2dPlugin::<KitchenPlateMaterial>::default(),
            Material2dPlugin::<KitchenAppleMaterial>::default(),
        ))
        .register_number_scene(SceneMeta {
            id: SceneId::new(SceneId::KITCHEN_TABLE),
            item_kind: "apple".to_string(),
            music_profile: "kitchen_table".to_string(),
        })
        .add_systems(
            Update,
            (
                spawn_kitchen_scene,
                spawn_round_apples,
                animate_kitchen_materials_and_sparkles,
            ),
        );
    }
}

fn spawn_kitchen_scene(
    mut commands: Commands,
    mut spawn_reader: MessageReader<SpawnSceneMessage>,
    layout: Res<PlayfieldLayout>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut table_mats: ResMut<Assets<KitchenTableMaterial>>,
    mut plate_mats: ResMut<Assets<KitchenPlateMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
) {
    let should_spawn = spawn_reader
        .read()
        .any(|m| m.0.as_str() == SceneId::KITCHEN_TABLE);
    if !should_spawn {
        return;
    }

    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. Full-bleed wooden kitchen table backdrop (oversized width for ultrawide displays).
    let bg_mesh = meshes.add(Rectangle::new(2600.0, 760.0));
    let bg_mat = table_mats.add(KitchenTableMaterial {
        data: KitchenTableUniform {
            wood_light: Color::srgb(0.84, 0.64, 0.41).to_linear(),
            wood_dark: Color::srgb(0.64, 0.44, 0.25).to_linear(),
            wall_tint: Color::srgb(0.98, 0.94, 0.85).to_linear(),
            runner_tint: Color::srgb(0.97, 0.94, 0.88).to_linear(),
            params: Vec4::new(0.0, 0.0, 16.0 / 9.0, 0.0),
        },
    });
    commands.spawn((
        Name::new("KitchenTableBackdrop"),
        SceneRoot,
        KitchenTableBackdrop,
        Mesh2d(bg_mesh),
        MeshMaterial2d(bg_mat),
        Transform::from_xyz(0.0, 0.0, 0.0),
        layer.clone(),
    ));

    // 2. Three ceramic plates arranged in a balanced triangle.
    let plate_accents = [
        Color::srgb(0.29, 0.56, 0.78), // Plate 1: sky-blue ceramic rim
        Color::srgb(0.84, 0.46, 0.28), // Plate 2: warm terracotta ceramic rim
        Color::srgb(0.32, 0.66, 0.40), // Plate 3: fresh sage-meadow serving rim
    ];
    for (idx, group) in layout.groups.iter().enumerate() {
        let is_target = group.id == GroupId::GROUP_3;
        let quad_size = group.radius * 2.34;
        let plate_mesh = meshes.add(Rectangle::new(quad_size, quad_size * 0.94));
        let plate_mat = plate_mats.add(KitchenPlateMaterial {
            data: KitchenPlateUniform {
                ceramic_color: Color::srgb(0.99, 0.98, 0.94).to_linear(),
                rim_accent: plate_accents[idx].to_linear(),
                params: Vec4::new(0.0, 0.0, 0.0, if is_target { 1.0 } else { 0.0 }),
            },
        });
        commands.spawn((
            Name::new(format!("KitchenPlate_{}", idx + 1)),
            SceneRoot,
            KitchenPlateVisual { is_target },
            Mesh2d(plate_mesh),
            MeshMaterial2d(plate_mat),
            Transform::from_xyz(group.center.x, group.center.y, 4.0 + idx as f32 * 0.2),
            layer.clone(),
        ));
    }

    // 3. Subtle decorative '+' emblem nestled on the table runner between Plate 1 and Plate 2.
    let plus_y = layout.groups[0].center.y;
    let plus_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(0.55, 0.37, 0.21, 0.42)));
    let h_bar = meshes.add(Rectangle::new(42.0, 10.0));
    let v_bar = meshes.add(Rectangle::new(10.0, 42.0));
    commands.spawn((
        Name::new("KitchenPlusHorizontal"),
        SceneRoot,
        Mesh2d(h_bar),
        MeshMaterial2d(plus_mat.clone()),
        Transform::from_xyz(0.0, plus_y, 3.0),
        layer.clone(),
    ));
    commands.spawn((
        Name::new("KitchenPlusVertical"),
        SceneRoot,
        Mesh2d(v_bar),
        MeshMaterial2d(plus_mat),
        Transform::from_xyz(0.0, plus_y, 3.0),
        layer.clone(),
    ));

    // 4. Celebration sparkles orbiting Plate 3 (hidden when celebration_intensity == 0).
    let sparkle_mesh = meshes.add(Circle::new(7.0));
    let sparkle_colors = [
        Color::srgb(1.0, 0.85, 0.25),
        Color::srgb(1.0, 0.62, 0.28),
        Color::srgb(0.45, 0.88, 0.52),
        Color::srgb(1.0, 0.94, 0.64),
    ];
    for i in 0..14 {
        let mat = color_mats.add(ColorMaterial::from_color(
            sparkle_colors[i % sparkle_colors.len()],
        ));
        let angle = (i as f32 / 14.0) * std::f32::consts::TAU;
        commands.spawn((
            Name::new(format!("CelebrationSparkle_{i}")),
            SceneRoot,
            CelebrationSparkle {
                angle,
                orbit_radius: 118.0 + (i % 3) as f32 * 24.0,
                speed: 1.4 + (i % 4) as f32 * 0.28,
                phase: i as f32 * 0.7,
            },
            Mesh2d(sparkle_mesh.clone()),
            MeshMaterial2d(mat),
            Transform::from_xyz(0.0, -70.0, 50.0).with_scale(Vec3::ZERO),
            layer.clone(),
        ));
    }
}

fn spawn_round_apples(
    mut commands: Commands,
    mut round_reader: MessageReader<RoundPreparedMessage>,
    layout: Res<PlayfieldLayout>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut apple_mats: ResMut<Assets<KitchenAppleMaterial>>,
) {
    let Some(msg) = round_reader.read().last().cloned() else {
        return;
    };

    let layer = RenderLayers::layer(SCENE_2D_LAYER);
    let apple_mesh = meshes.add(Rectangle::new(56.0, 56.0));
    let mut item_counter: u8 = 0;

    for group_spec in &msg.problem.groups {
        if group_spec.initial_count == 0 {
            continue;
        }
        let zone = layout.group(group_spec.id);
        let offsets = source_plate_offsets(group_spec.initial_count);

        for offset in offsets {
            let pos = zone.center + offset;
            // Subtle natural red-hue variation across individual apples.
            let tint_shift = ((item_counter as f32 * 0.37).sin()) * 0.06;
            let body_red = Color::srgb(
                (0.88 + tint_shift).clamp(0.76, 0.96),
                (0.18 + tint_shift * 0.5).clamp(0.12, 0.28),
                0.15,
            );
            let mat = apple_mats.add(KitchenAppleMaterial {
                data: KitchenAppleUniform {
                    body_red: body_red.to_linear(),
                    blush_gold: Color::srgb(0.98, 0.76, 0.28).to_linear(),
                    leaf_green: Color::srgb(0.24, 0.68, 0.30).to_linear(),
                    params: Vec4::new((item_counter as f32) * 0.1, 0.0, 0.0, 0.0),
                },
            });

            commands.spawn((
                Name::new(format!("KitchenApple_{item_counter}")),
                RoundItemRoot,
                KitchenAppleVisual,
                InteractiveItem {
                    item_id: item_counter,
                    group: group_spec.id,
                    role: group_spec.role,
                    home_pos: pos,
                    base_scale: 1.0,
                    hit_radius: 34.0,
                    motion: ItemMotionState::Idle,
                    settle_bounce: 0.35,
                    phase_offset: item_counter as f32 * 0.85,
                },
                Mesh2d(apple_mesh.clone()),
                MeshMaterial2d(mat),
                Transform::from_xyz(pos.x, pos.y, ITEM_IDLE_Z + item_counter as f32 * 0.05),
                layer.clone(),
            ));
            item_counter = item_counter.saturating_add(1);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn animate_kitchen_materials_and_sparkles(
    time: Res<Time>,
    layout: Res<PlayfieldLayout>,
    problem_state: Res<ActiveProblemState>,
    transfer: Res<GroupTransferState>,
    table_q: Query<&MeshMaterial2d<KitchenTableMaterial>, With<KitchenTableBackdrop>>,
    plate_q: Query<(&KitchenPlateVisual, &MeshMaterial2d<KitchenPlateMaterial>)>,
    apple_q: Query<(&InteractiveItem, &MeshMaterial2d<KitchenAppleMaterial>), With<KitchenAppleVisual>>,
    mut sparkle_q: Query<(&CelebrationSparkle, &mut Transform)>,
    mut table_mats: ResMut<Assets<KitchenTableMaterial>>,
    mut plate_mats: ResMut<Assets<KitchenPlateMaterial>>,
    mut apple_mats: ResMut<Assets<KitchenAppleMaterial>>,
) {
    let t = time.elapsed_secs();
    let celeb = problem_state.celebration_intensity;
    let target_hl = if transfer.target_highlighted { 1.0 } else { 0.0 };

    for handle in table_q.iter() {
        if let Some(mut mat) = table_mats.get_mut(&handle.0) {
            mat.data.params.x = t;
            mat.data.params.y = celeb;
        }
    }

    for (plate, handle) in plate_q.iter() {
        if let Some(mut mat) = plate_mats.get_mut(&handle.0) {
            mat.data.params.x = t;
            mat.data.params.y = if plate.is_target { target_hl } else { 0.0 };
            mat.data.params.z = celeb;
        }
    }

    for (item, handle) in apple_q.iter() {
        if let Some(mut mat) = apple_mats.get_mut(&handle.0) {
            let lift = match item.motion {
                ItemMotionState::Dragging => 1.0,
                ItemMotionState::Flying { .. } => 0.75,
                ItemMotionState::Idle => 0.0,
            };
            mat.data.params.y = lift;
            mat.data.params.z = if item.role == GroupRole::Target {
                celeb
            } else {
                0.0
            };
        }
    }

    let p3_center = layout.group(GroupId::GROUP_3).center;
    for (sparkle, mut tf) in sparkle_q.iter_mut() {
        if celeb <= 0.02 {
            tf.scale = Vec3::ZERO;
            continue;
        }
        let a = sparkle.angle + t * sparkle.speed;
        let pulse = 0.7 + 0.45 * (t * 6.5 + sparkle.phase).sin();
        let r = sparkle.orbit_radius + (t * 3.0 + sparkle.phase).cos() * 14.0;
        tf.translation.x = p3_center.x + a.cos() * r;
        tf.translation.y = p3_center.y + a.sin() * r * 0.85;
        let s = celeb * pulse;
        tf.scale = Vec3::new(s, s, 1.0);
    }
}
