// Plump, glossy small red apple with twin top lobes, warm golden blush,
// crisp specular highlight, curved brown stem, fresh green leaf, and contact shadow.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct KitchenAppleUniform {
    body_red: vec4<f32>,
    blush_gold: vec4<f32>,
    leaf_green: vec4<f32>,
    // x = variant [0..1], y = lift [0..1], z = celebration [0..1], w = unused
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> apple_u: KitchenAppleUniform;

fn sd_circle(p: vec2<f32>, c: vec2<f32>, r: f32) -> f32 {
    return length(p - c) - r;
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // UV [0..1] -> [-1..1], y = -1 top, y = +1 bottom.
    let p = (in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let lift = apple_u.params.y;
    let celeb = apple_u.params.z;

    // Soft elliptical drop shadow under the apple (drifts slightly lower when lifted).
    let sh_center = vec2<f32>(0.06 + lift * 0.08, 0.62 + lift * 0.14);
    let sh_p = (p - sh_center) * vec2<f32>(1.15, 2.35);
    let shadow_a = (1.0 - smoothstep(0.32, 0.72, length(sh_p))) * (0.34 - lift * 0.12);

    // Plump apple body built from two smoothly blended upper lobes + tapered lower cheek.
    let body_p = p - vec2<f32>(0.0, 0.14);
    let left_lobe = sd_circle(body_p, vec2<f32>(-0.22, -0.06), 0.45);
    let right_lobe = sd_circle(body_p, vec2<f32>(0.22, -0.06), 0.45);
    let bottom_lobe = sd_circle(body_p * vec2<f32>(1.08, 0.96), vec2<f32>(0.0, 0.14), 0.44);
    let d_top = smin(left_lobe, right_lobe, 0.18);
    let d_body = smin(d_top, bottom_lobe, 0.22);
    let body_mask = 1.0 - smoothstep(-0.025, 0.025, d_body);

    // Curved wooden stem emerging from the top dimple.
    let stem_x = p.x - 0.04 * (p.y + 0.46) * (p.y + 0.46) - 0.02;
    let stem_in_y = step(-0.82, p.y) * step(p.y, -0.34);
    let d_stem = abs(stem_x) - 0.045;
    let stem_mask = (1.0 - smoothstep(-0.015, 0.02, d_stem)) * stem_in_y * (1.0 - body_mask * 0.7);

    // Fresh angled leaf to the right of the stem.
    let lp = p - vec2<f32>(0.24, -0.58);
    let c_rot = 0.82;
    let s_rot = 0.57;
    let lr = vec2<f32>(lp.x * c_rot + lp.y * s_rot, -lp.x * s_rot + lp.y * c_rot);
    let leaf_r = length(lr * vec2<f32>(1.0, 2.05));
    let leaf_mask = 1.0 - smoothstep(0.24, 0.285, leaf_r);

    var col = vec3<f32>(0.16, 0.10, 0.06);
    var alpha = shadow_a;

    // Composite stem.
    if stem_mask > 0.01 {
        let stem_col = vec3<f32>(0.36, 0.21, 0.11);
        col = mix(col, stem_col, stem_mask);
        alpha = max(alpha, stem_mask);
    }

    // Composite leaf with bright center vein.
    if leaf_mask > 0.01 {
        let vein = 1.0 - smoothstep(0.0, 0.04, abs(lr.y));
        let leaf_col = mix(apple_u.leaf_green.rgb, apple_u.leaf_green.rgb * 1.28, vein * 0.45 + smoothstep(-0.2, 0.2, -lr.x) * 0.25);
        col = mix(col, leaf_col, leaf_mask);
        alpha = max(alpha, leaf_mask);
    }

    // Composite glossy apple body on top.
    if body_mask > 0.01 {
        // Fake spherical normal across the plump apple surface.
        let n_xy = clamp(body_p / 0.65, vec2<f32>(-1.0), vec2<f32>(1.0));
        let n_z = sqrt(max(1.0 - dot(n_xy, n_xy), 0.08));
        let normal = normalize(vec3<f32>(n_xy.x, n_xy.y, n_z));
        let light = normalize(vec3<f32>(-0.48, -0.52, 0.70));
        let diff = clamp(dot(normal, light), 0.0, 1.0);

        // Warm golden-yellow cheek blush blending into juicy crimson skin.
        let blush = smoothstep(0.15, 0.85, 1.0 - length(body_p - vec2<f32>(-0.18, -0.14)) * 1.15);
        var skin = mix(apple_u.body_red.rgb, apple_u.blush_gold.rgb, blush * 0.34);

        // Ambient shading + rich warm rim bounce from plate below.
        let ambient = 0.46 + 0.54 * diff;
        let bottom_bounce = smoothstep(0.15, 0.62, body_p.y) * 0.14;
        skin = skin * ambient + vec3<f32>(0.98, 0.86, 0.70) * bottom_bounce;

        // Crisp glossy specular teardrop highlight on upper-left cheek.
        let sp_p = (body_p - vec2<f32>(-0.23, -0.18)) * vec2<f32>(1.4, 0.95);
        let spec_spot = 1.0 - smoothstep(0.08, 0.18, length(sp_p));
        let spec_dot = 1.0 - smoothstep(0.03, 0.075, length(body_p - vec2<f32>(-0.10, -0.32)));
        skin = skin + vec3<f32>(1.0, 0.98, 0.94) * (spec_spot * 0.58 + spec_dot * 0.35);

        // Soft dark dimple shadow at top where stem meets apple.
        let dimple = 1.0 - smoothstep(0.05, 0.22, length(body_p - vec2<f32>(0.0, -0.42)));
        skin = skin * (1.0 - dimple * 0.32);

        // Subtle celebratory golden sparkle glint.
        skin = skin + vec3<f32>(1.0, 0.90, 0.45) * celeb * 0.12;

        // Crisp subtle outline for storybook clarity on light porcelain.
        let rim = smoothstep(-0.08, -0.01, d_body);
        skin = mix(skin, skin * 0.68, rim * 0.45);

        col = mix(col, skin, body_mask);
        alpha = max(alpha, body_mask);
    }

    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(alpha, 0.0, 1.0));
}
