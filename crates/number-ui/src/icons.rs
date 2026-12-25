use std::collections::BTreeMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use number_core::DEFAULT_AVATARS;

/// Programmatically synthesized anti-aliased RGBA UI icons (sound, settings gear, fullscreen
/// arrows, and animal profile avatars). Avoids missing Unicode/emoji tofu glyphs on all platforms.
#[derive(Resource, Clone)]
pub struct UiIcons {
    pub sound_on: Handle<Image>,
    pub sound_off: Handle<Image>,
    pub gear: Handle<Image>,
    pub fullscreen_enter: Handle<Image>,
    pub fullscreen_exit: Handle<Image>,
    pub avatars: BTreeMap<String, Handle<Image>>,
}

impl UiIcons {
    pub fn avatar(&self, avatar_id: &str) -> Handle<Image> {
        self.avatars
            .get(avatar_id)
            .cloned()
            .unwrap_or_else(|| self.avatars.values().next().cloned().unwrap_or_default())
    }
}

pub fn init_ui_icons(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let icons = create_ui_icons(&mut images);
    commands.insert_resource(icons);
}

pub fn create_ui_icons(images: &mut Assets<Image>) -> UiIcons {
    let sound_on = images.add(build_sound_icon(64, false));
    let sound_off = images.add(build_sound_icon(64, true));
    let gear = images.add(build_gear_icon(64));
    let fullscreen_enter = images.add(build_fullscreen_enter_icon(64));
    let fullscreen_exit = images.add(build_fullscreen_exit_icon(64));
    let mut avatars = BTreeMap::new();
    for &avatar_id in DEFAULT_AVATARS {
        avatars.insert(
            avatar_id.to_string(),
            images.add(build_avatar_icon(avatar_id, 64)),
        );
    }
    UiIcons {
        sound_on,
        sound_off,
        gear,
        fullscreen_enter,
        fullscreen_exit,
        avatars,
    }
}

/// Renders a crisp speaker icon with curved sound waves (active) or a red X (muted).
pub fn build_sound_icon(size: u32, muted: bool) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let ink = [0.16, 0.21, 0.32];
        let red = [0.82, 0.24, 0.22];

        // Speaker box on the left: x in [-0.72, -0.34], y in [-0.26, 0.26]
        let box_dx = (nx - (-0.53)).abs() - 0.19;
        let box_dy = ny.abs() - 0.24;
        let d_box = box_dx.max(box_dy);

        // Flared speaker cone: x in [-0.36, 0.04], height expands from 0.24 to 0.54
        let t_cone = ((nx - (-0.36)) / 0.40).clamp(0.0, 1.0);
        let half_h = 0.24 + 0.30 * t_cone;
        let cone_x_dist = (-0.36 - nx).max(nx - 0.04);
        let cone_y_dist = ny.abs() - half_h;
        let d_cone = cone_x_dist.max(cone_y_dist);

        let d_speaker = d_box.min(d_cone);
        let speaker_a = smooth_edge(-d_speaker, 0.055);
        let mut col = [ink[0], ink[1], ink[2], speaker_a];

        if muted {
            let d1 = dist_segment(nx, ny, 0.24, 0.30, 0.72, -0.30);
            let d2 = dist_segment(nx, ny, 0.24, -0.30, 0.72, 0.30);
            let d_x = d1.min(d2);
            let x_a = smooth_edge(0.095 - d_x, 0.045);
            col = alpha_over(col, [red[0], red[1], red[2], x_a]);
        } else {
            // Two concentric curved sound wave arcs to the right of the speaker cone.
            let wx = nx - 0.06;
            let wy = ny;
            let wr = (wx * wx + wy * wy).sqrt();
            let in_wedge = smooth_edge(wx - wy.abs() * 0.68, 0.08);

            let arc1 = smooth_edge(0.065 - (wr - 0.34).abs(), 0.045) * in_wedge;
            let arc2 = smooth_edge(0.065 - (wr - 0.60).abs(), 0.045) * in_wedge;
            let wave_a = arc1.max(arc2);
            col = alpha_over(col, [ink[0], ink[1], ink[2], wave_a]);
        }

        col
    })
}

/// Renders a crisp 8-tooth mechanical gear icon for the Settings button.
pub fn build_gear_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let r = (nx * nx + ny * ny).sqrt();
        let angle = ny.atan2(nx);

        let tooth_wave = ((angle * 8.0).cos() * 2.4).clamp(-1.0, 1.0);
        let outer_r = 0.69 + 0.16 * (tooth_wave * 0.5 + 0.5);

        let outer_a = smooth_edge(outer_r - r, 0.055);
        let hole_a = smooth_edge(r - 0.28, 0.05);
        let body_a = outer_a * hole_a;

        let shade = ((ny * 0.45 - nx * 0.25) * 0.5 + 0.5).clamp(0.0, 1.0);
        let r_c = 0.18 + 0.12 * shade;
        let g_c = 0.23 + 0.13 * shade;
        let b_c = 0.34 + 0.14 * shade;

        let ring = smooth_edge(0.41 - r, 0.04) * smooth_edge(r - 0.30, 0.04) * 0.22;
        let base = [r_c, g_c, b_c, body_a];
        alpha_over(base, [1.0, 1.0, 1.0, ring * body_a])
    })
}

/// Renders four corner arrows pointing outward (action: enter fullscreen).
pub fn build_fullscreen_enter_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let ax = nx.abs();
        let ay = ny.abs();
        let d_h = dist_segment(ax, ay, 0.34, 0.74, 0.74, 0.74);
        let d_v = dist_segment(ax, ay, 0.74, 0.34, 0.74, 0.74);
        let d_diag = dist_segment(ax, ay, 0.24, 0.24, 0.68, 0.68);
        let d = d_h.min(d_v).min(d_diag);

        let stroke_a = smooth_edge(0.095 - d, 0.042);
        [0.16, 0.21, 0.32, stroke_a]
    })
}

/// Renders four corner arrows pointing inward toward the center (action: exit fullscreen).
pub fn build_fullscreen_exit_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let ax = nx.abs();
        let ay = ny.abs();
        let d_h = dist_segment(ax, ay, 0.26, 0.26, 0.64, 0.26);
        let d_v = dist_segment(ax, ay, 0.26, 0.26, 0.26, 0.64);
        let d_diag = dist_segment(ax, ay, 0.32, 0.32, 0.76, 0.76);
        let d = d_h.min(d_v).min(d_diag);

        let stroke_a = smooth_edge(0.095 - d, 0.042);
        [0.16, 0.21, 0.32, stroke_a]
    })
}

/// Renders a stylized circular animal avatar badge for child profiles (matching SkyClock).
pub fn build_avatar_icon(avatar_id: &str, size: u32) -> Image {
    let (bg, fur, inner, accent) = match avatar_id {
        "fox" => (
            [0.24, 0.56, 0.72],
            [0.92, 0.44, 0.16],
            [0.98, 0.94, 0.86],
            [0.20, 0.16, 0.16],
        ),
        "owl" => (
            [0.28, 0.34, 0.62],
            [0.56, 0.40, 0.28],
            [0.92, 0.84, 0.70],
            [0.96, 0.72, 0.18],
        ),
        "lion" => (
            [0.34, 0.64, 0.42],
            [0.94, 0.72, 0.26],
            [0.98, 0.88, 0.60],
            [0.64, 0.32, 0.12],
        ),
        "rabbit" => (
            [0.72, 0.46, 0.76],
            [0.95, 0.93, 0.96],
            [0.98, 0.72, 0.78],
            [0.24, 0.20, 0.26],
        ),
        "cat" => (
            [0.90, 0.60, 0.30],
            [0.44, 0.46, 0.54],
            [0.94, 0.80, 0.82],
            [0.18, 0.20, 0.24],
        ),
        "panda" => (
            [0.32, 0.66, 0.58],
            [0.96, 0.96, 0.97],
            [0.16, 0.17, 0.20],
            [0.14, 0.15, 0.18],
        ),
        _ => (
            [0.40, 0.56, 0.82],
            [0.92, 0.76, 0.42],
            [0.98, 0.94, 0.86],
            [0.20, 0.20, 0.24],
        ),
    };

    let is_lion = avatar_id == "lion";
    let is_rabbit = avatar_id == "rabbit";
    let is_panda = avatar_id == "panda";
    let is_owl = avatar_id == "owl";

    render_sdf_icon(size, |nx, ny| {
        let r = (nx * nx + ny * ny).sqrt();
        let badge_a = smooth_edge(0.94 - r, 0.04);
        if badge_a <= 0.001 {
            return [0.0, 0.0, 0.0, 0.0];
        }
        let mut col = [bg[0], bg[1], bg[2], badge_a];

        let rim = smooth_edge(0.94 - r, 0.03) * smooth_edge(r - 0.86, 0.03) * 0.28;
        col = alpha_over(col, [1.0, 1.0, 1.0, rim]);

        if is_lion {
            let a = ny.atan2(nx);
            let mane_r = 0.66 + 0.09 * (a * 12.0).cos();
            let ma = smooth_edge(mane_r - r, 0.045);
            col = alpha_over(col, [accent[0], accent[1], accent[2], ma]);
        }

        for sign in [-1.0_f32, 1.0_f32] {
            let (ex, ey, rx, ry) = if is_rabbit {
                (sign * 0.26, 0.52, 0.14, 0.34)
            } else {
                (sign * 0.38, 0.42, 0.20, 0.22)
            };
            let ed = (((nx - ex) / rx).powi(2) + ((ny - ey) / ry).powi(2)).sqrt();
            let ear_col = if is_panda { accent } else { fur };
            let ea = smooth_edge(1.0 - ed, 0.12);
            col = alpha_over(col, [ear_col[0], ear_col[1], ear_col[2], ea]);

            if !is_panda {
                let ia = smooth_edge(0.60 - ed, 0.12);
                col = alpha_over(col, [inner[0], inner[1], inner[2], ia]);
            }
        }

        let head_d = (nx * nx + (ny + 0.06).powi(2)).sqrt();
        let ha = smooth_edge(0.56 - head_d, 0.045);
        col = alpha_over(col, [fur[0], fur[1], fur[2], ha]);

        if is_panda {
            for sign in [-1.0_f32, 1.0_f32] {
                let pd = ((nx - sign * 0.21).powi(2) + (ny - 0.02).powi(2)).sqrt();
                let pa = smooth_edge(0.16 - pd, 0.04);
                col = alpha_over(col, [accent[0], accent[1], accent[2], pa]);
            }
        } else {
            let md = ((nx / 0.30).powi(2) + ((ny + 0.24) / 0.20).powi(2)).sqrt();
            let ma = smooth_edge(1.0 - md, 0.12);
            col = alpha_over(col, [inner[0], inner[1], inner[2], ma]);
        }

        for sign in [-1.0_f32, 1.0_f32] {
            let ex = sign * 0.20;
            let ey = 0.04;
            let ed = ((nx - ex).powi(2) + (ny - ey).powi(2)).sqrt();
            if is_owl {
                let ring_a = smooth_edge(0.15 - ed, 0.035);
                col = alpha_over(col, [1.0, 0.96, 0.86, ring_a]);
            }
            let pupil_a = smooth_edge(0.085 - ed, 0.03);
            let pupil_c = if is_panda {
                [1.0, 1.0, 1.0]
            } else {
                [0.12, 0.12, 0.16]
            };
            col = alpha_over(col, [pupil_c[0], pupil_c[1], pupil_c[2], pupil_a]);

            let glint_d = ((nx - (ex - 0.025)).powi(2) + (ny - (ey + 0.025)).powi(2)).sqrt();
            let ga = smooth_edge(0.03 - glint_d, 0.02);
            col = alpha_over(col, [1.0, 1.0, 1.0, ga]);
        }

        let nose_d = ((nx / 0.11).powi(2) + ((ny + 0.14) / 0.08).powi(2)).sqrt();
        let na = smooth_edge(1.0 - nose_d, 0.16);
        let nose_c = if is_owl { accent } else { [0.20, 0.16, 0.18] };
        col = alpha_over(col, [nose_c[0], nose_c[1], nose_c[2], na]);

        col
    })
}

fn render_sdf_icon(size: u32, shader: impl Fn(f32, f32) -> [f32; 4]) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let inv = 2.0 / (size as f32);
    for py in 0..size {
        let ny = 1.0 - (py as f32 + 0.5) * inv;
        for px in 0..size {
            let nx = (px as f32 + 0.5) * inv - 1.0;
            let [r, g, b, a] = shader(nx, ny);
            data.push((r.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.push((g.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.push((b.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.push((a.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn smooth_edge(signed_dist: f32, width: f32) -> f32 {
    let t = (signed_dist / width + 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn alpha_over(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let sa = src[3].clamp(0.0, 1.0);
    let da = dst[3].clamp(0.0, 1.0);
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 1e-5 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let r = (src[0] * sa + dst[0] * da * (1.0 - sa)) / out_a;
    let g = (src[1] * sa + dst[1] * da * (1.0 - sa)) / out_a;
    let b = (src[2] * sa + dst[2] * da * (1.0 - sa)) / out_a;
    [r, g, b, out_a]
}

fn dist_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 1e-6 {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = wx - vx * t;
    let dy = wy - vy * t;
    (dx * dx + dy * dy).sqrt()
}
