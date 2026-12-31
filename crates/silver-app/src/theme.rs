use rune::{Color, Shadow, TextStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "light" => Self::Light,
            _ => Self::Dark,
        }
    }
}

/// Strict semantic accents:
/// - `Silver` / `SilverBright`: neutral chrome, primary emphasis, tutorial
/// - `Gold`: money owed *to you* & splits ONLY
/// - `Verdigris`: income, settled debts, matched rules
/// - `Amber`: system warnings (listener paused, sideload, unparsed inbox alerts)
/// - `Danger`: errors and destructive actions ONLY
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BezelAccent {
    Silver,
    SilverBright,
    Gold,
    Verdigris,
    Amber,
    Danger,
    Subtle,
}

/// Consistent radius scale (4-tier geometry).
pub mod radii {
    pub const CARD: f32 = 20.0;
    pub const SHEET_TOP: f32 = 24.0;
    pub const INNER: f32 = 14.0;
    pub const CONTROL: f32 = 10.0;
    pub const PILL: f32 = 999.0;
}

/// Consistent 4-pt spacing scale.
pub mod space {
    pub const SCREEN_X: f32 = 20.0;
    pub const CARD_PAD: f32 = 18.0;
    pub const SECTION_GAP: f32 = 22.0;
    pub const GROUP_GAP: f32 = 12.0;
    pub const ITEM_GAP: f32 = 8.0;
}

/// Layered instrument palette for Silver (Dark OLED + Light Warm Alabaster).
#[derive(Debug, Clone, Copy)]
pub struct SilverPalette {
    pub mode: ThemeMode,

    // Elevation surface stack
    pub canvas: Color,
    pub surface_1: Color,        // Grouped cards, flat lists
    pub surface_2: Color,        // Bottom sheets, floating nav, raised controls
    pub surface_3: Color,        // Tonal buttons, active pills, pressed states
    pub surface_pressed: Color,  // Active press feedback fill
    pub divider: Color,          // 1px hairline divider inside flat groups
    pub border_subtle: Color,    // Subtle structural hairline

    // Primary solid CTA
    pub cta_bg: Color,
    pub cta_bg_pressed: Color,
    pub cta_fg: Color,

    // Typography ink hierarchy
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,

    // Metallic rim stops (used sparingly on Hero & Edge tiers)
    pub silver_rim_hi: Color,
    pub silver_rim_lo: Color,
    pub subtle_rim: Color,

    // Strict semantic colors
    pub gold: Color,
    pub gold_rim_hi: Color,
    pub gold_rim_lo: Color,
    pub gold_tint: Color,

    pub verdigris: Color,
    pub verdigris_rim_hi: Color,
    pub verdigris_rim_lo: Color,
    pub verdigris_tint: Color,

    pub amber: Color,
    pub amber_rim_hi: Color,
    pub amber_rim_lo: Color,
    pub amber_tint: Color,

    pub danger: Color,
    pub danger_rim: Color,
    pub danger_tint: Color,

    // Neutral tonal tint for anchor chips & active segments
    pub silver_tint: Color,

    // Translucent chrome & overlays
    pub modal_scrim: Color,
    pub nav_bg: Color,
    pub header_bg: Color,

    // Category neutral metallic shades for stacked bar
    pub cat_tones: [Color; 5],
}

impl SilverPalette {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                mode,
                canvas: hex(0x000000, 1.0),
                surface_1: hex(0x0B0C0E, 1.0),
                surface_2: hex(0x131518, 1.0),
                surface_3: hex(0x1B1E22, 1.0),
                surface_pressed: hex(0x23272D, 1.0),
                divider: hex(0xFFFFFF, 0.065),
                border_subtle: hex(0xFFFFFF, 0.07),

                cta_bg: hex(0xE8ECF2, 1.0),
                cta_bg_pressed: hex(0xFFFFFF, 1.0),
                cta_fg: hex(0x090A0C, 1.0),

                text_primary: hex(0xF5F6F8, 1.0),
                text_secondary: hex(0x9CA3AF, 1.0),
                text_muted: hex(0x636A75, 1.0),

                silver_rim_hi: hex(0xEEF2F7, 0.78),
                silver_rim_lo: hex(0x4A525E, 0.34),
                subtle_rim: hex(0xFFFFFF, 0.09),

                // Gold = owed to you / splits ONLY
                gold: hex(0xD8B46C, 1.0),
                gold_rim_hi: hex(0xECD093, 0.86),
                gold_rim_lo: hex(0x886A32, 0.34),
                gold_tint: hex(0xD8B46C, 0.16),

                // Verdigris = income / settled / matched
                verdigris: hex(0x6BC9A6, 1.0),
                verdigris_rim_hi: hex(0x8CE3C2, 0.86),
                verdigris_rim_lo: hex(0x316E58, 0.34),
                verdigris_tint: hex(0x6BC9A6, 0.15),

                // Amber = system warnings (listener paused, sideload, pending inbox)
                amber: hex(0xE0A458, 1.0),
                amber_rim_hi: hex(0xF0BE78, 0.82),
                amber_rim_lo: hex(0x8A5D24, 0.32),
                amber_tint: hex(0xE0A458, 0.15),

                // Danger = errors / destructive ONLY
                danger: hex(0xE27676, 1.0),
                danger_rim: hex(0xD96565, 0.65),
                danger_tint: hex(0xE27676, 0.15),

                silver_tint: hex(0xE8ECF2, 0.13),

                modal_scrim: hex(0x000000, 0.64),
                nav_bg: hex(0x111316, 0.84),
                header_bg: hex(0x07080A, 0.82),

                cat_tones: [
                    hex(0xE8ECF2, 1.0),
                    hex(0xA4ACB8, 1.0),
                    hex(0x707885, 1.0),
                    hex(0x4B525E, 1.0),
                    hex(0x323740, 1.0),
                ],
            },
            ThemeMode::Light => Self {
                mode,
                canvas: hex(0xF3F2EE, 1.0),
                surface_1: hex(0xFBFAF7, 1.0),
                surface_2: hex(0xFFFFFF, 1.0),
                surface_3: hex(0xEAE8E2, 1.0),
                surface_pressed: hex(0xDFDDD6, 1.0),
                divider: hex(0x0B0C0E, 0.065),
                border_subtle: hex(0x0B0C0E, 0.075),

                cta_bg: hex(0x15171B, 1.0),
                cta_bg_pressed: hex(0x282C33, 1.0),
                cta_fg: hex(0xF9F9F7, 1.0),

                text_primary: hex(0x0E1013, 1.0),
                text_secondary: hex(0x525864, 1.0),
                text_muted: hex(0x7E8490, 1.0),

                // Single clean gunmetal gradient — no vanishing white far-side edge
                silver_rim_hi: hex(0x2A2F38, 0.42),
                silver_rim_lo: hex(0x7C8492, 0.22),
                subtle_rim: hex(0x0E1013, 0.09),

                gold: hex(0x966E1F, 1.0),
                gold_rim_hi: hex(0xA37927, 0.62),
                gold_rim_lo: hex(0x966E1F, 0.22),
                gold_tint: hex(0x966E1F, 0.13),

                verdigris: hex(0x1C7858, 1.0),
                verdigris_rim_hi: hex(0x238A67, 0.62),
                verdigris_rim_lo: hex(0x1C7858, 0.22),
                verdigris_tint: hex(0x1C7858, 0.12),

                amber: hex(0xA66614, 1.0),
                amber_rim_hi: hex(0xB87620, 0.60),
                amber_rim_lo: hex(0xA66614, 0.22),
                amber_tint: hex(0xD98B26, 0.14),

                danger: hex(0xB83838, 1.0),
                danger_rim: hex(0xB83838, 0.52),
                danger_tint: hex(0xB83838, 0.11),

                silver_tint: hex(0x15171B, 0.08),

                modal_scrim: hex(0x0B0C0E, 0.42),
                nav_bg: hex(0xFBFAF7, 0.88),
                header_bg: hex(0xF3F2EE, 0.86),

                cat_tones: [
                    hex(0x1D2026, 1.0),
                    hex(0x525864, 1.0),
                    hex(0x7E8591, 1.0),
                    hex(0xA6ACB6, 1.0),
                    hex(0xC9CDD4, 1.0),
                ],
            },
        }
    }

    pub fn bezel_stops(self, accent: BezelAccent) -> (Color, Color, Color) {
        match accent {
            BezelAccent::Silver => (self.silver_rim_hi, self.silver_rim_lo, self.silver_rim_hi),
            BezelAccent::SilverBright => match self.mode {
                ThemeMode::Dark => (hex(0xFFFFFF, 0.88), hex(0x6E7785, 0.40), hex(0xDCE2EC, 0.84)),
                ThemeMode::Light => (hex(0x232730, 0.52), hex(0x6C7380, 0.26), hex(0x232730, 0.48)),
            },
            BezelAccent::Gold => (self.gold_rim_hi, self.gold_rim_lo, self.gold),
            BezelAccent::Verdigris => (self.verdigris_rim_hi, self.verdigris_rim_lo, self.verdigris),
            BezelAccent::Amber => (self.amber_rim_hi, self.amber_rim_lo, self.amber),
            BezelAccent::Danger => (self.danger_rim, self.subtle_rim, self.danger),
            BezelAccent::Subtle => (self.subtle_rim, self.border_subtle, self.subtle_rim),
        }
    }

    pub fn accent_color(self, accent: BezelAccent) -> Color {
        match accent {
            BezelAccent::Gold => self.gold,
            BezelAccent::Verdigris => self.verdigris,
            BezelAccent::Amber => self.amber,
            BezelAccent::Danger => self.danger,
            BezelAccent::Silver | BezelAccent::SilverBright | BezelAccent::Subtle => {
                self.text_primary
            }
        }
    }

    pub fn accent_tint(self, accent: BezelAccent) -> Color {
        match accent {
            BezelAccent::Gold => self.gold_tint,
            BezelAccent::Verdigris => self.verdigris_tint,
            BezelAccent::Amber => self.amber_tint,
            BezelAccent::Danger => self.danger_tint,
            BezelAccent::Silver | BezelAccent::SilverBright | BezelAccent::Subtle => {
                self.silver_tint
            }
        }
    }

    /// Subtle elevation shadows for Light mode flat cards (dark mode relies on tonal luminance).
    pub fn card_shadow(self) -> Option<Shadow> {
        match self.mode {
            ThemeMode::Dark => None,
            ThemeMode::Light => Some(Shadow {
                x: 0.0,
                y: 2.0,
                blur: 8.0,
                spread: 0.0,
                color: hex(0x0B0C0E, 0.055),
                inset: false,
            }),
        }
    }

    /// Elevation shadow for sheets and floating overlays.
    pub fn sheet_shadow(self) -> Shadow {
        match self.mode {
            ThemeMode::Dark => Shadow {
                x: 0.0,
                y: -8.0,
                blur: 28.0,
                spread: 0.0,
                color: hex(0x000000, 0.65),
                inset: false,
            },
            ThemeMode::Light => Shadow {
                x: 0.0,
                y: -6.0,
                blur: 24.0,
                spread: 0.0,
                color: hex(0x0B0C0E, 0.10),
                inset: false,
            },
        }
    }

    /// Header shadow when content scrolls beneath it.
    pub fn header_stuck_shadow(self) -> Shadow {
        Shadow {
            x: 0.0,
            y: 4.0,
            blur: 14.0,
            spread: 0.0,
            color: match self.mode {
                ThemeMode::Dark => hex(0x000000, 0.55),
                ThemeMode::Light => hex(0x0B0C0E, 0.07),
            },
            inset: false,
        }
    }
}

/// Convert sRGB hex color to Rune linear `Color`.
pub fn hex(rgb: u32, alpha: f32) -> Color {
    Color::srgb(rgb).alpha(alpha)
}

/// Instrument typography hierarchy:
/// - Clean grotesque sans with tabular figures (`tnum`) for hero and monetary amounts.
/// - Monospace strictly reserved for token chips, compiled regex, and raw notification logs.
pub mod fonts {
    use super::TextStyle;

    pub const LARGE_TITLE: TextStyle = TextStyle::new(28.0, 700.0).tracking(-0.6);
    pub const COMPACT_TITLE: TextStyle = TextStyle::new(17.0, 650.0).tracking(-0.2);
    pub const SHEET_TITLE: TextStyle = TextStyle::new(20.0, 660.0).tracking(-0.3);
    pub const SECTION_LABEL: TextStyle = TextStyle::new(11.0, 620.0).tracking(1.1);
    pub const CARD_TITLE: TextStyle = TextStyle::new(15.0, 580.0).tracking(-0.1);
    pub const BODY: TextStyle = TextStyle::new(13.5, 440.0).lh(19.0);
    pub const CAPTION: TextStyle = TextStyle::new(12.0, 450.0).lh(16.5);
    pub const MICRO: TextStyle = TextStyle::new(10.5, 560.0).tracking(0.3);
    pub const BUTTON: TextStyle = TextStyle::new(13.0, 610.0);
    pub const TAB: TextStyle = TextStyle::new(10.5, 580.0).tracking(0.2);

    // Sans display + tabular numerals for amounts (no terminal mono on money!)
    pub const HERO_AMOUNT: TextStyle = TextStyle::new(42.0, 700.0)
        .features("'tnum' 1")
        .tracking(-1.4);
    pub const HERO_CURRENCY: TextStyle = TextStyle::new(20.0, 520.0).tracking(-0.2);
    pub const AMOUNT_LG: TextStyle = TextStyle::new(20.0, 640.0)
        .features("'tnum' 1")
        .tracking(-0.5);
    pub const AMOUNT_MD: TextStyle = TextStyle::new(15.0, 610.0)
        .features("'tnum' 1")
        .tracking(-0.2);
    pub const AMOUNT_SM: TextStyle = TextStyle::new(13.0, 580.0)
        .features("'tnum' 1");

    // Monospace strictly for rule tokens, regex, and raw notification payload text
    pub const TOKEN_CHIP: TextStyle = TextStyle::new(13.0, 560.0)
        .mono()
        .features("'tnum' 1");
    pub const CODE: TextStyle = TextStyle::new(11.5, 470.0)
        .mono()
        .lh(16.5);
}
