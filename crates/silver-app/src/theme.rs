use rune::{Color, TextStyle};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BezelAccent {
    Silver,
    SilverBright,
    Gold,
    Verdigris,
    Danger,
    Subtle,
}

/// Complete Silver Etch (Dark) & Engraved Gunmetal (Light) color + typography palette.
///
/// Dark Mode is flagship pitch-black `#000000` with razor-thin liquid silver bezel etches.
/// Light Mode uses low-glare warm alabaster `#F3F2EE` with brushed gunmetal `#2A2E35` bezels
/// and `#FFFFFF` opposite-edge catch-lights.
#[derive(Debug, Clone, Copy)]
pub struct SilverPalette {
    pub mode: ThemeMode,
    pub canvas: Color,
    pub surface: Color,
    pub surface_pressed: Color,
    pub surface_elevated: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub silver_rim_hi: Color,
    pub silver_rim_lo: Color,
    pub subtle_rim: Color,
    pub gold: Color,
    pub gold_rim_hi: Color,
    pub gold_rim_lo: Color,
    pub verdigris: Color,
    pub verdigris_rim_hi: Color,
    pub verdigris_rim_lo: Color,
    pub danger: Color,
    pub danger_rim: Color,
    pub chip_ignore_bg: Color,
    pub chip_anchor_bg: Color,
    pub chip_amount_bg: Color,
    pub chip_currency_bg: Color,
    pub modal_scrim: Color,
    pub nav_bg: Color,
}

impl SilverPalette {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                mode,
                // Pure OLED pitch black canvas & card interiors
                canvas: hex(0x000000, 1.0),
                surface: hex(0x000000, 1.0),
                surface_pressed: hex(0x0D0F13, 1.0),
                surface_elevated: hex(0x060709, 1.0),
                // Crisp platinum ink & pewter hierarchy
                text_primary: hex(0xF5F6F8, 1.0),
                text_secondary: hex(0x9FA6B2, 1.0),
                text_muted: hex(0x636A75, 1.0),
                // Liquid silver bezel gradient stops
                silver_rim_hi: hex(0xE8ECF2, 0.72),
                silver_rim_lo: hex(0x474E59, 0.36),
                subtle_rim: hex(0x3B414B, 0.38),
                // Semantic accents: Champagne brass/gold (#D6B26E) & Verdigris (#6EC9A8)
                gold: hex(0xD6B26E, 1.0),
                gold_rim_hi: hex(0xE8CA8C, 0.85),
                gold_rim_lo: hex(0x8C6D35, 0.38),
                verdigris: hex(0x6EC9A8, 1.0),
                verdigris_rim_hi: hex(0x8BE0C1, 0.88),
                verdigris_rim_lo: hex(0x36745D, 0.40),
                danger: hex(0xE07A7A, 1.0),
                danger_rim: hex(0xD46868, 0.65),
                // Token chips keep pitch-black interiors with minimal sheen on active roles
                chip_ignore_bg: hex(0x000000, 1.0),
                chip_anchor_bg: hex(0x0B0E12, 1.0),
                chip_amount_bg: hex(0x120F07, 1.0),
                chip_currency_bg: hex(0x081310, 1.0),
                modal_scrim: hex(0x000000, 0.80),
                nav_bg: hex(0x000000, 0.96),
            },
            ThemeMode::Light => Self {
                mode,
                // Low-glare warm alabaster / stone (#F3F2EE) + deep charcoal ink (#0B0C0E)
                canvas: hex(0xF3F2EE, 1.0),
                surface: hex(0xF3F2EE, 1.0),
                surface_pressed: hex(0xE7E5DF, 1.0),
                surface_elevated: hex(0xF7F6F2, 1.0),
                text_primary: hex(0x0B0C0E, 1.0),
                text_secondary: hex(0x4F5560, 1.0),
                text_muted: hex(0x7B818C, 1.0),
                // Engraved gunmetal (#2A2E35) paired with crisp #FFFFFF opposite catch-light
                silver_rim_hi: hex(0x2A2E35, 0.35),
                silver_rim_lo: hex(0xFFFFFF, 0.92),
                subtle_rim: hex(0x2A2E35, 0.17),
                // High-contrast engraved brass & verdigris on alabaster
                gold: hex(0x946D24, 1.0),
                gold_rim_hi: hex(0x9E762A, 0.62),
                gold_rim_lo: hex(0xFFFFFF, 0.88),
                verdigris: hex(0x1F7A5B, 1.0),
                verdigris_rim_hi: hex(0x2A8C6B, 0.65),
                verdigris_rim_lo: hex(0xFFFFFF, 0.88),
                danger: hex(0xB33B3B, 1.0),
                danger_rim: hex(0xB33B3B, 0.55),
                chip_ignore_bg: hex(0xF3F2EE, 1.0),
                chip_anchor_bg: hex(0xEAE8E2, 1.0),
                chip_amount_bg: hex(0xF2EAD9, 1.0),
                chip_currency_bg: hex(0xE0EFE9, 1.0),
                modal_scrim: hex(0x0B0C0E, 0.45),
                nav_bg: hex(0xF3F2EE, 0.97),
            },
        }
    }

    pub fn bezel_stops(self, accent: BezelAccent) -> (Color, Color, Color) {
        match accent {
            BezelAccent::Silver => (self.silver_rim_hi, self.silver_rim_lo, self.silver_rim_hi),
            BezelAccent::SilverBright => match self.mode {
                ThemeMode::Dark => (hex(0xFFFFFF, 0.92), hex(0x7A8392, 0.48), hex(0xD8DEE8, 0.80)),
                ThemeMode::Light => (hex(0x2A2E35, 0.50), hex(0xFFFFFF, 0.95), hex(0x2A2E35, 0.42)),
            },
            BezelAccent::Gold => (self.gold_rim_hi, self.gold_rim_lo, self.gold),
            BezelAccent::Verdigris => (self.verdigris_rim_hi, self.verdigris_rim_lo, self.verdigris),
            BezelAccent::Danger => (self.danger_rim, self.subtle_rim, self.danger),
            BezelAccent::Subtle => (self.subtle_rim, self.silver_rim_lo, self.subtle_rim),
        }
    }
}

/// Convert sRGB hex color to Rune linear `Color`.
pub fn hex(rgb: u32, alpha: f32) -> Color {
    Color::srgb(rgb).alpha(alpha)
}

/// Typography pairing: clean grotesque sans for navigation/labels + tabular monospace for figures & tokens.
pub mod fonts {
    use super::TextStyle;

    pub const BRAND: TextStyle = TextStyle::new(13.0, 650.0).tracking(2.8);
    pub const SCREEN_TITLE: TextStyle = TextStyle::new(22.0, 620.0).tracking(-0.3);
    pub const SECTION_LABEL: TextStyle = TextStyle::new(11.0, 620.0).tracking(1.1);
    pub const CARD_TITLE: TextStyle = TextStyle::new(14.5, 580.0);
    pub const BODY: TextStyle = TextStyle::new(13.0, 430.0).lh(18.5);
    pub const CAPTION: TextStyle = TextStyle::new(11.5, 450.0).lh(16.0);
    pub const BUTTON: TextStyle = TextStyle::new(12.5, 600.0);
    pub const TAB: TextStyle = TextStyle::new(11.0, 580.0).tracking(0.3);

    pub const HERO_AMOUNT: TextStyle = TextStyle::new(30.0, 620.0)
        .mono()
        .features("'tnum' 1")
        .tracking(-0.8);
    pub const AMOUNT_LG: TextStyle = TextStyle::new(18.0, 600.0)
        .mono()
        .features("'tnum' 1")
        .tracking(-0.4);
    pub const AMOUNT_MD: TextStyle = TextStyle::new(14.5, 600.0)
        .mono()
        .features("'tnum' 1");
    pub const AMOUNT_SM: TextStyle = TextStyle::new(12.0, 550.0)
        .mono()
        .features("'tnum' 1");
    pub const TOKEN_CHIP: TextStyle = TextStyle::new(13.0, 560.0)
        .mono()
        .features("'tnum' 1");
    pub const CODE: TextStyle = TextStyle::new(11.5, 480.0)
        .mono()
        .lh(16.5);
}
