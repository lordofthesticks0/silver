use std::sync::LazyLock;

use rune::{El, ElementShader, Live, ShaderSpec, ShaderUniforms};

use crate::motion;
use crate::theme::{radii, BezelAccent, SilverPalette, ThemeMode};

/// Machined Liquid Silver Bezel (Dark Mode) & Brushed Gunmetal (Light Mode) WGSL SDF shader.
///
/// Reserved strictly for **Hero-tier** containers (1 per screen + active bottom sheet) so the
/// directional specular sheen reads as intentional machined metal rather than outline noise.
/// Light mode uses a balanced brushed-metal gradient with a subtle specular highlight so edges
/// remain crisp all the way around (never disappearing into white).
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
    let thickness = clamp(rune_param(1u), 0.9, 2.4);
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
    let spec_primary = pow(max(ndotl, 0.0), 3.0);
    let spec_secondary = pow(max(-ndotl, 0.0), 2.6);
    // Anisotropic corner sheen catches light crisply around the rounded corner arcs.
    let corner_glint = pow(abs(n.x * n.y) * 2.0, 1.5) * (0.38 + 0.62 * max(ndotl, 0.0));

    var rim_rgb = accent.rgb;
    var rim_alpha = accent.a;

    if (light_mode < 0.5) {
        // Dark Mode: brushed platinum / semantic metal inlaid into dark obsidian dial.
        let platinum = vec3<f32>(0.97, 0.98, 1.0);
        let glint = clamp((spec_primary * 0.92 + corner_glint * 0.60 + spec_secondary * 0.16) * intensity, 0.0, 1.0);
        rim_rgb = mix(accent.rgb * 0.52, mix(accent.rgb, platinum, 0.64), clamp(glint + pulse * 0.45, 0.0, 1.0));
        rim_alpha = clamp((0.26 + 0.68 * glint + 0.34 * pulse) * accent.a, 0.0, 1.0);
    } else {
        // Light Mode: continuous brushed gunmetal/brass rim with warm directional sheen (no vanishing edge).
        let base_tone = accent.rgb * 0.78;
        let highlight_tone = mix(accent.rgb, vec3<f32>(0.92, 0.91, 0.88), 0.32);
        let sheen = clamp((spec_primary * 0.75 + corner_glint * 0.35) * intensity, 0.0, 1.0);
        rim_rgb = mix(base_tone, highlight_tone, clamp(sheen + pulse * 0.35, 0.0, 1.0));
        rim_alpha = clamp((0.28 + 0.44 * sheen + 0.24 * pulse) * max(accent.a, 0.62), 0.20, 0.84);
    }

    let a = rim * rim_alpha;
    let out_rgb = base.rgb * (1.0 - a) + rim_rgb * a;
    let out_a = max(base.a, a);
    return vec4<f32>(out_rgb, out_a);
}
"#;

static BEZEL_SHADER_SPEC: LazyLock<ShaderSpec> = LazyLock::new(|| ShaderSpec::new(SILVER_ETCH_WGSL));

/// **Tier 1 (Hero):** Full WGSL SDF bezel with live directional specular highlight and live pulse.
/// Use strictly once per screen (e.g. Spend Hero, Friends Total, active bottom sheet).
pub fn hero_bezel(
    element: El,
    palette: SilverPalette,
    accent: BezelAccent,
    radius: f32,
    light_dir: &Live<[f32; 2]>,
    pulse: &Live<f32>,
) -> El {
    let (hi, lo, accent_color) = palette.bezel_stops(accent);
    let thickness = 1.5;
    let intensity = match accent {
        BezelAccent::SilverBright | BezelAccent::Gold | BezelAccent::Verdigris => 1.4,
        BezelAccent::Amber | BezelAccent::Danger => 1.25,
        BezelAccent::Silver => 1.15,
        BezelAccent::Subtle => 0.75,
    };

    let dir_now = light_dir.get();
    let angle = dir_now[1].atan2(dir_now[0]) + std::f32::consts::FRAC_PI_2;
    let stops = [
        (0.0, hi),
        (0.45, lo),
        (0.85, lo),
        (1.0, hi.alpha((hi.a * 0.72).clamp(0.18, 0.92))),
    ];

    let uniforms = ShaderUniforms::new()
        .f32(radius)
        .f32(thickness)
        .f32(if palette.mode == ThemeMode::Light { 1.0 } else { 0.0 })
        .f32(intensity)
        .color(accent_color)
        .live_vec2(light_dir.smooth(motion::LIGHT))
        .live_f32(pulse.smooth(motion::SLIDE));

    let shader = ElementShader::new(&*BEZEL_SHADER_SPEC).uniforms(uniforms);

    let mut out = element
        .radius(radius)
        .border_linear_gradient(thickness, angle, stops)
        .shader(shader);
    if let Some(shadow) = palette.card_shadow() {
        out = out.box_shadow(shadow);
    }
    out
}

/// **Tier 2 (Edge):** Lightweight metallic hairline gradient for primary CTA rim, active nav
/// indicator, or selected accents. No offscreen shader pass.
pub fn edge_bezel(
    element: El,
    palette: SilverPalette,
    accent: BezelAccent,
    radius: f32,
    thickness: f32,
    light_angle: f32,
) -> El {
    let (hi, lo, _) = palette.bezel_stops(accent);
    let stops = [(0.0, hi), (0.52, lo), (1.0, hi.alpha((hi.a * 0.72).clamp(0.16, 0.90)))];
    element
        .radius(radius)
        .border_linear_gradient(thickness, light_angle, stops)
}

/// **Tier 3 (Flat):** Layered elevation surface (`surface_1`) with minimal 1px hairline and
/// subtle shadow in Light Mode. Replaces outline-everywhere cards across lists and settings.
pub fn flat_surface(element: El, palette: SilverPalette) -> El {
    let mut out = element
        .fill(palette.surface_1)
        .radius(radii::CARD)
        .border(1.0, palette.border_subtle);
    if let Some(shadow) = palette.card_shadow() {
        out = out.box_shadow(shadow);
    }
    out
}
