// Warm sunlit honey-oak kitchen table with soft cream backsplash strip,
// subtle wood-grain planks, linen runner, and celebratory sunlight glow.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct KitchenTableUniform {
    wood_light: vec4<f32>,
    wood_dark: vec4<f32>,
    wall_tint: vec4<f32>,
    runner_tint: vec4<f32>,
    // x = elapsed_secs, y = celebration [0..1], z = aspect_ratio, w = unused
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> table_u: KitchenTableUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q = q + dot(q, q.yx + 19.19);
    return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let t = table_u.params.x;
    let celeb = table_u.params.y;

    // Gentle sunlit kitchen wall strip along the very top edge.
    let table_edge = 0.095;
    if uv.y < table_edge {
        let wall_grad = smoothstep(0.0, table_edge, uv.y);
        var wall = mix(table_u.wall_tint.rgb * 1.04, table_u.wall_tint.rgb * 0.92, wall_grad);
        // Subtle ceramic tile grid on kitchen wall.
        let gx = abs(fract(uv.x * 28.0) - 0.5);
        let gy = abs(fract(uv.y * 22.0) - 0.5);
        let tile_line = smoothstep(0.46, 0.495, max(gx, gy));
        wall = mix(wall, wall * 0.90, tile_line * 0.45);
        // Warm wooden molding edge separating wall from tabletop.
        let trim = smoothstep(table_edge - 0.014, table_edge, uv.y);
        wall = mix(wall, table_u.wood_dark.rgb * 0.85, trim);
        return vec4<f32>(wall, 1.0);
    }

    // Honey-oak tabletop wood grain.
    let wood_uv = vec2<f32>(uv.x * 5.0, (uv.y - table_edge) * 18.0);
    let n1 = vnoise(wood_uv * vec2<f32>(1.0, 3.2));
    let n2 = vnoise(wood_uv * vec2<f32>(2.4, 9.0) + vec2<f32>(3.1, 1.7));
    let grain = sin(wood_uv.y * 5.2 + n1 * 4.5 + n2 * 1.4) * 0.5 + 0.5;
    let plank_idx = floor((uv.y - table_edge) * 7.5);
    let plank_shift = (hash21(vec2<f32>(plank_idx, 13.7)) - 0.5) * 0.07;

    var col = mix(table_u.wood_dark.rgb, table_u.wood_light.rgb, grain * 0.65 + n2 * 0.35);
    col = col + vec3<f32>(plank_shift, plank_shift * 0.8, plank_shift * 0.5);

    // Subtle horizontal plank seams.
    let plank_f = fract((uv.y - table_edge) * 7.5);
    let seam = 1.0 - smoothstep(0.0, 0.025, min(plank_f, 1.0 - plank_f));
    col = mix(col, table_u.wood_dark.rgb * 0.58, seam * 0.38);

    // Cozy woven linen table runner down the middle beneath the plates.
    let dx_center = abs(uv.x - 0.5);
    let runner_half_w = 0.285;
    let runner_mask = 1.0 - smoothstep(runner_half_w - 0.008, runner_half_w + 0.004, dx_center);
    if runner_mask > 0.001 {
        let weave_x = sin(uv.x * 420.0) * 0.5 + 0.5;
        let weave_y = sin(uv.y * 280.0) * 0.5 + 0.5;
        let weave = (weave_x + weave_y) * 0.028;
        var runner = table_u.runner_tint.rgb + vec3<f32>(weave);
        // Decorative warm terracotta stitch stripe near runner borders.
        let stripe_dist = abs(dx_center - (runner_half_w - 0.022));
        let stripe = 1.0 - smoothstep(0.003, 0.007, stripe_dist);
        runner = mix(runner, vec3<f32>(0.76, 0.36, 0.24), stripe * 0.55);
        // Soft drop shadow along runner edge.
        col = mix(col, runner, runner_mask * 0.92);
    }
    let runner_shadow = exp(-pow(max(dx_center - runner_half_w, 0.0) * 65.0, 2.0))
        * step(runner_half_w, dx_center);
    col = col * (1.0 - runner_shadow * 0.16);

    // Soft window sunlight pool from upper-left + gentle vignette at far corners.
    let light_pos = vec2<f32>(0.34, 0.32);
    let d_light = length((uv - light_pos) * vec2<f32>(1.2, 0.9));
    let sun_pool = exp(-d_light * d_light * 2.2) * (0.14 + 0.03 * sin(t * 0.7));
    col = col + vec3<f32>(1.0, 0.95, 0.82) * sun_pool;

    // Warm golden celebration shimmer on correct answer.
    let celeb_glow = celeb * (0.12 + 0.05 * sin(t * 5.0 + uv.x * 6.0));
    col = col + vec3<f32>(1.0, 0.88, 0.48) * celeb_glow;

    // Gentle edge vignette to focus attention on the three plates.
    let edge_d = length((uv - vec2<f32>(0.5, 0.52)) * vec2<f32>(1.15, 1.05));
    let vignette = smoothstep(0.45, 1.05, edge_d);
    col = col * (1.0 - vignette * 0.22);

    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
