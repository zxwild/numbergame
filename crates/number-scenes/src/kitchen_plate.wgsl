// Hand-glazed ceramic kitchen plate with painted accent rim, recessed center well,
// soft tabletop drop shadow, and interactive target highlight glow.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct KitchenPlateUniform {
    ceramic_color: vec4<f32>,
    rim_accent: vec4<f32>,
    // x = elapsed_secs, y = highlight [0..1], z = celebration [0..1], w = is_target (0 or 1)
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> plate_u: KitchenPlateUniform;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Map UV [0..1] -> [-1..1] with gentle 2.5D vertical perspective squish.
    let p = (in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let r = length(p);
    let t = plate_u.params.x;
    let highlight = plate_u.params.y;
    let celeb = plate_u.params.z;
    let is_target = plate_u.params.w;

    // Soft cast shadow shifted slightly down-right on the oak table.
    let shadow_r = length(p - vec2<f32>(0.055, 0.085));
    let shadow_alpha = (1.0 - smoothstep(0.76, 0.99, shadow_r)) * 0.30;

    // Outer glow when target plate is highlighted during apple drag or celebration.
    let glow_strength = max(highlight * (0.65 + 0.25 * sin(t * 6.0)), celeb * is_target * 0.85);
    let glow_ring = (1.0 - smoothstep(0.76, 0.99, r)) * smoothstep(0.68, 0.84, r) * glow_strength;

    let plate_radius = 0.86;
    let plate_mask = 1.0 - smoothstep(plate_radius - 0.022, plate_radius + 0.008, r);

    if plate_mask <= 0.001 {
        let shadow_col = vec3<f32>(0.18, 0.11, 0.06);
        let glow_col = vec3<f32>(1.0, 0.84, 0.32);
        let out_a = clamp(shadow_alpha + glow_ring * 0.75, 0.0, 1.0);
        let mix_w = glow_ring / max(shadow_alpha + glow_ring, 0.001);
        let out_rgb = mix(shadow_col, glow_col, clamp(mix_w, 0.0, 1.0));
        return vec4<f32>(out_rgb, out_a);
    }

    // Porcelain base with gentle upper-left lighting & recessed inner bowl shading.
    let light_dir = normalize(vec2<f32>(-0.55, -0.65));
    let bevel = smoothstep(0.56, 0.72, r) * (1.0 - smoothstep(0.72, 0.85, r));
    let well_shade = smoothstep(0.54, 0.64, r) - smoothstep(0.64, 0.72, r);

    var col = plate_u.ceramic_color.rgb;
    // Slight cool-warm gradient across the inner well.
    let well_grad = dot(p, light_dir) * 0.055;
    col = col + vec3<f32>(well_grad, well_grad * 0.95, well_grad * 0.85);

    // Subtle concave shadow ring inside the plate lip.
    col = col - vec3<f32>(0.075, 0.07, 0.06) * well_shade * (0.7 + 0.5 * dot(normalize(p + vec2<f32>(0.0001)), -light_dir));

    // Painted ceramic decorative ring near rim.
    let stripe1 = (1.0 - smoothstep(0.012, 0.024, abs(r - 0.76)));
    let stripe2 = (1.0 - smoothstep(0.006, 0.014, abs(r - 0.695)));
    let angle = atan2(p.y, p.x);
    let dots = smoothstep(0.72, 0.92, cos(angle * 16.0)) * (1.0 - smoothstep(0.014, 0.028, abs(r - 0.73)));
    col = mix(col, plate_u.rim_accent.rgb, clamp(stripe1 * 0.85 + stripe2 * 0.55 + dots * 0.65, 0.0, 1.0));

    // Rim highlight specular sheen.
    let spec = pow(max(dot(normalize(p + vec2<f32>(0.0001)), light_dir), 0.0), 4.0) * bevel * 0.24;
    col = col + vec3<f32>(1.0, 0.99, 0.95) * spec;

    // Subtle warm outer lip edge darkening for crisp separation from wood.
    let outer_edge = smoothstep(plate_radius - 0.05, plate_radius, r);
    col = mix(col, col * 0.78, outer_edge * 0.6);

    // Warm golden rim tint when highlighted or celebrating.
    col = mix(col, vec3<f32>(1.0, 0.92, 0.62), glow_strength * 0.16);

    let final_alpha = clamp(max(plate_mask, shadow_alpha + glow_ring * 0.75), 0.0, 1.0);
    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), final_alpha);
}
