//! Centralized motion tokens and choreography primitives for Silver.
//!
//! All transitions honour Rune's built-in Reduce Motion handling (fading in place
//! with short opacity curves when reduced motion is active).

use rune::{Anim, Curve, Cycle, Easing, Spring, SpringPair, Stagger, Transition};

/// Snappy physical spring for taps, switches, and checkboxes.
pub const SNAP: Spring = Spring::new(0.18, 0.90);

/// Standard UI spring for segmented thumbs, nav indicator, chevrons, and bar widths.
pub const UI: Spring = Spring::new(0.28, 0.86);

/// Sheet and page-level transition spring.
pub const SHEET: Spring = Spring::new(0.38, 0.88);

/// Soft spring for ambient light, hero updates, and gentle settles.
pub const SOFT: Spring = Spring::new(0.55, 0.92);

/// Quick colour cross-fade (250 ms ease-out) for theme switches and state tints.
pub fn color_fade() -> Anim {
    Curve::tween(0.25, Easing::EASE_OUT).into()
}

/// Fast press color highlight (120 ms).
pub fn press_fade() -> Anim {
    Curve::tween(0.12, Easing::EASE_OUT).into()
}

/// Stagger calculator for card entrances (30 ms per item, clamped to first 6).
pub fn card_stagger_delay(index: usize) -> f32 {
    let clamped = index.min(6);
    Stagger::new(0.03).delay(clamped, 7)
}

/// Card entrance transition: subtle 8 pt rise + opacity fade, faster exit.
pub fn card_enter() -> Transition {
    Transition::offset(0.0, 8.0)
        .combined(Transition::opacity())
        .springs(SpringPair::with_exit_ratio(UI, 0.78))
}

/// Directional tab switch transition (±12 pt horizontal slide + opacity fade).
/// `direction`: `+1.0` when moving right (higher tab index), `-1.0` when moving left.
pub fn tab_transition(direction: f32) -> Transition {
    let dx = if direction >= 0.0 { 12.0 } else { -12.0 };
    Transition::asymmetric(
        Transition::offset(dx, 0.0).combined(Transition::opacity()),
        Transition::offset(-dx * 0.75, 0.0).combined(Transition::opacity()),
    )
    .springs(SpringPair::with_exit_ratio(UI, 0.76))
}

/// Bottom sheet slide-up entrance and faster slide-down exit.
pub fn sheet_transition() -> Transition {
    Transition::offset(0.0, 320.0)
        .combined(Transition::opacity())
        .springs(SpringPair::with_exit_ratio(SHEET, 0.78))
}

/// Modal backdrop scrim fade.
pub fn scrim_transition() -> Transition {
    Transition::opacity().springs(SpringPair::with_exit_ratio(UI, 0.75))
}

/// Top-anchored toast drop-in transition.
pub fn toast_transition() -> Transition {
    Transition::offset(0.0, -16.0)
        .combined(Transition::opacity())
        .springs(SpringPair::with_exit_ratio(UI, 0.72))
}

/// Inline contextual bar (e.g. token role inspector) reveal.
pub fn popover_transition() -> Transition {
    Transition::offset(0.0, -6.0)
        .combined(Transition::opacity())
        .combined(Transition::scale(0.97))
        .springs(SpringPair::with_exit_ratio(SNAP, 0.80))
}

/// Subtle success burst when a tutorial step completes.
pub fn check_burst_transition() -> Transition {
    Transition::scale(0.65)
        .combined(Transition::opacity())
        .springs(SpringPair::with_exit_ratio(UI, 0.75))
}

/// Tutorial target token gentle pulse cycle (1.6 s period; holds steady under Reduce Motion).
pub const TUTORIAL_PULSE_CYCLE: Cycle = Cycle {
    period: 1.6,
    phase: 0.0,
    stops: &[(0.0, 1.0), (0.5, 0.58), (1.0, 1.0)],
    still: 1.0,
    fps: Cycle::DISPLAY_RATE,
};
