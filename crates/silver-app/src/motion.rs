//! Restraint-first motion primitives for Silver.
//!
//! Springs are critically damped (`damping = 1.0`, zero bounce/overshoot) and reserved
//! strictly for physical sliders (switches, segmented thumbs, nav indicator), bottom sheets,
//! and the GPU metallic light vector. Everything else uses short ease-out tweens or lands
//! instantaneously.

use rune::{Anim, Curve, Cycle, Easing, Spring, SpringPair, Transition};

/// Critically damped spring (`bounce = 0.0`, zero overshoot) for physical sliders (switches, segmented thumbs, nav indicator).
pub const SLIDE: Spring = Spring::new(0.20, 0.0);

/// Critically damped spring (`bounce = 0.0`) for bottom sheets (drag release & slide-in).
pub const SHEET: Spring = Spring::new(0.28, 0.0);

/// Smooth critically damped spring (`bounce = 0.0`) strictly for the GPU bezel specular light vector.
pub const LIGHT: Spring = Spring::new(0.35, 0.0);

/// Fast tactile press tween (90 ms ease-out, zero bounce).
pub fn press() -> Anim {
    Curve::tween(0.09, Easing::EASE_OUT).into()
}

/// Fast opacity / tint micro-tween (130 ms ease-out).
pub fn micro() -> Anim {
    Curve::tween(0.13, Easing::EASE_OUT).into()
}

/// Clean disclosure height / chevron / proportion-bar tween (200 ms ease-out, no spring wobble).
pub fn disclose() -> Anim {
    Curve::tween(0.20, Easing::EASE_OUT).into()
}

/// Smooth color cross-fade for theme switching (180 ms ease-out).
pub fn color_fade() -> Anim {
    Curve::tween(0.18, Easing::EASE_OUT).into()
}

/// Bottom sheet slide-up entrance and faster slide-down exit (critically damped, zero bounce).
pub fn sheet_transition() -> Transition {
    Transition::offset(0.0, 260.0)
        .combined(Transition::opacity())
        .springs(SpringPair::with_exit_ratio(SHEET, 0.72))
}

/// Modal backdrop scrim fade.
pub fn scrim_transition() -> Transition {
    Transition::opacity().springs(SpringPair::with_exit_ratio(SLIDE, 0.75))
}

/// Top-anchored toast crisp drop-in and quick exit.
pub fn toast_transition() -> Transition {
    Transition::offset(0.0, -12.0)
        .combined(Transition::opacity())
        .springs(SpringPair::with_exit_ratio(SLIDE, 0.70))
}

/// Subtle tutorial target highlight pulse (1.6 s period; steady under Reduce Motion).
pub const TUTORIAL_PULSE_CYCLE: Cycle = Cycle {
    period: 1.6,
    phase: 0.0,
    stops: &[(0.0, 1.0), (0.5, 0.70), (1.0, 1.0)],
    still: 1.0,
    fps: Cycle::DISPLAY_RATE,
};
