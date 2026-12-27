use std::sync::LazyLock;

use rune::{El, ElementShader, Live, ShaderSpec, ShaderUniforms, Spring};

use crate::theme::{BezelAccent, SilverPalette, ThemeMode};

/// Liquid Silver Bezel (Dark Mode) & Engraved Gunmetal (Light Mode) WGSL SDF shader.
///
/// Keeps card interiors pitch-black `#000000` (or warm alabaster `#F3F2EE`) so text stays
/// razor-sharp, while rendering a 1–1.5 px SDF rounded-rectangle bezel with a directional
/// specular highlight that sweeps around the rounded corners in response to live scroll
/// velocity and touch/pointer motion.
const SILVER_ETCH_WGSL: &str = r#"
fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

fn sd_normal(p: vec2<f32>, b: vec2<f32>, r: f32) -> vec2<f32> {
    let eps = 0.75;
    let dx = sd_rounded_box(p + vec2<f32>(eps, 0.0), b, r) - sd_rounded_box(p - vec2<f32>(eps, 0.0), b, r);
    let dy = sd_rounded_box(p + vec2<f32>(0.0, eps), b, r) - sd_rounded_box(p - vec2<f32>(0.0, eps), b, r);
    let g = vec2<f32>(dx, dy);
    let l = max(length(g), 0.0001);
    return g / l;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base = rune_sample(in.uv);
    let size = max(u_rune.size, vec2<f32>(2.0, 2.0));
    let p = (in.uv - vec2<f32>(0.5, 0.5)) * size;
    let half = size * 0.5;

    let raw_radius = rune_param(0u);
    let r = clamp(raw_radius, 1.0, min(half.x, half.y));
    let thickness = clamp(rune_param(1u), 0.9, 2.2);
    let light_mode = rune_param(2u);
    let intensity = rune_param(3u);

    let accent = vec4<f32>(
        rune_param(4u),
        rune_param(5u),
        rune_param(6u),
        rune_param(7u),
    );
    let light_raw = vec2<f32>(rune_param(8u), rune_param(9u));
    let light_len = max(length(light_raw), 0.0001);
    let light_dir = light_raw / light_len;
    let pulse = clamp(rune_param(10u), 0.0, 1.0);

    let d = sd_rounded_box(p, half, r);
    let aa = max(0.75 / max(u_rune.scale, 1.0), 0.45);
    let inner_edge = smoothstep(-thickness - aa, -thickness + aa, d);
    let outer_edge = 1.0 - smoothstep(-aa, aa, d);
    let rim = clamp(inner_edge * outer_edge, 0.0, 1.0);

    if (rim <= 0.001) {
        return base;
    }

    let n = sd_normal(p, half, r);
    let ndotl = dot(n, light_dir);
    let spec_primary = pow(max(ndotl, 0.0), 3.2);
    let spec_secondary = pow(max(-ndotl, 0.0), 2.8);
    // Anisotropic corner sheen catches highlights sharply as they curve around rounded corners.
    let corner_glint = pow(abs(n.x * n.y) * 2.0, 1.6) * (0.35 + 0.65 * max(ndotl, 0.0));

    var rim_rgb = accent.rgb;
    var rim_alpha = accent.a;

    if (light_mode < 0.5) {
        // Dark Mode: silver wire inlaid into pure pitch-black lacquer.
        let platinum = vec3<f32>(0.96, 0.97, 0.99);
        let glint = clamp((spec_primary * 0.95 + corner_glint * 0.55 + spec_secondary * 0.18) * intensity, 0.0, 1.0);
        rim_rgb = mix(accent.rgb * 0.62, mix(accent.rgb, platinum, 0.62), glint);
        rim_alpha = clamp((0.30 + 0.66 * glint + 0.28 * pulse) * accent.a, 0.0, 1.0);
    } else {
        // Light Mode: debossed brushed gunmetal (#2A2E35) paired with crisp #FFFFFF opposite catch-light.
        let catch_light = vec3<f32>(1.0, 1.0, 1.0);
        let shadow_side = clamp(0.40 + 0.60 * max(-ndotl, 0.0), 0.0, 1.0);
        let bright_side = clamp(spec_primary * 0.85 + corner_glint * 0.35, 0.0, 1.0);
        rim_rgb = mix(accent.rgb, catch_light, bright_side * 0.85);
        rim_alpha = clamp((0.26 * shadow_side + 0.58 * bright_side + 0.25 * pulse) * max(accent.a, 0.55), 0.0, 0.92);
    }

    let a = rim * rim_alpha;
    // Composite premultiplied silver bezel strictly over the border pixels; interior stays razor-sharp.
    let out_rgb = base.rgb * (1.0 - a) + rim_rgb * a;
    let out_a = max(base.a, a);
    return vec4<f32>(out_rgb, out_a);
}
"#;

static BEZEL_SHADER_SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(SILVER_ETCH_WGSL));

/// Applies the Silver Etch (dark) or Engraved Gunmetal (light) bezel to any card, pill, or chip.
///
/// Combines:
/// 1. A custom WGSL SDF fragment shader (`El::shader`) driven by the live specular light vector
///    (responding smoothly to scroll velocity and pointer/touch position at 120 Hz with zero rebuilds).
/// 2. A matching `El::border_linear_gradient` hairline so CPU/fallback renders stay crisp too.
pub fn etched_bezel(
    element: El,
    palette: SilverPalette,
    accent: BezelAccent,
    radius: f32,
    thickness: f32,
    light_dir: &Live<[f32; 2]>,
    pulse: f32,
) -> El {
    let (hi, lo, accent_color) = palette.bezel_stops(accent);
    let intensity = match accent {
        BezelAccent::SilverBright | BezelAccent::Gold | BezelAccent::Verdigris => 1.25,
        BezelAccent::Silver => 1.0,
        BezelAccent::Danger => 1.15,
        BezelAccent::Subtle => 0.68,
    };

    let dir_now = light_dir.get();
    let angle = dir_now[1].atan2(dir_now[0]) + std::f32::consts::FRAC_PI_2;
    let stops = [
        (0.0, hi),
        (0.45, lo),
        (0.85, lo),
        (1.0, hi.alpha((hi.a * 0.7).clamp(0.15, 0.95))),
    ];

    let uniforms = ShaderUniforms::new()
        .f32(radius)
        .f32(thickness)
        .f32(if palette.mode == ThemeMode::Light { 1.0 } else { 0.0 })
        .f32(intensity)
        .color(accent_color)
        .live_vec2(light_dir.smooth(Spring::new(0.28, 0.85)))
        .f32(pulse);

    let shader = ElementShader::new(&*BEZEL_SHADER_SPEC).uniforms(uniforms);

    element
        .radius(radius)
        .border_linear_gradient(thickness, angle, stops)
        .shader(shader)
}

/// Lightweight metallic pill / chip hairline (uses Rune's native linear-gradient SDF border
/// without allocating an offscreen shader isolation texture for every tiny token chip).
pub fn etched_chip(
    element: El,
    palette: SilverPalette,
    accent: BezelAccent,
    radius: f32,
    thickness: f32,
    light_angle: f32,
) -> El {
    let (hi, lo, _) = palette.bezel_stops(accent);
    let stops = [(0.0, hi), (0.52, lo), (1.0, hi.alpha(hi.a * 0.72))];
    element
        .radius(radius)
        .border_linear_gradient(thickness, light_angle, stops)
}
