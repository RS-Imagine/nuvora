use std::fmt::Write;

use material_colors::{color::Rgb, hct::Hct, palette::TonalPalette};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    Vivid,
    Tinted,
    #[default]
    Soft,
    Monochrome,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub seed: Rgb,
    pub style: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self::from_hex("#386a55", Style::Soft).unwrap_or(Self {
            seed: Rgb {
                red: 56,
                green: 106,
                blue: 85,
            },
            style: Style::Soft,
        })
    }
}

pub const PRESETS: [(&str, &str); 5] = [
    ("Juniper", "#386a55"),
    ("Fog", "#496e94"),
    ("Heather", "#7b5e91"),
    ("Clay", "#9a5f4d"),
    ("Dune", "#8c7048"),
];

impl Theme {
    pub fn from_hex(seed: &str, style: Style) -> Option<Self> {
        let seed = seed.strip_prefix('#')?;
        if seed.len() != 6 || !seed.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |start| u8::from_str_radix(&seed[start..start + 2], 16).ok();
        Some(Self {
            seed: Rgb {
                red: channel(0)?,
                green: channel(2)?,
                blue: channel(4)?,
            },
            style,
        })
    }

    pub fn palette(self, dark: bool) -> Palette {
        let input = Hct::new(self.seed);
        let hue = input.get_hue();
        let seed = input.get_chroma();
        let (primary, neutral) = match self.style {
            Style::Vivid => (seed.max(56.0), 8.0),
            Style::Tinted => (seed.max(32.0), 16.0),
            Style::Soft => (seed.clamp(16.0, 30.0), 6.0),
            Style::Monochrome => (0.0, 0.0),
        };
        let accent = TonalPalette::from_hue_and_chroma(hue, primary);
        let base = TonalPalette::from_hue_and_chroma(hue, neutral);
        let tone =
            |palette: &TonalPalette, light, night| palette.tone(if dark { night } else { light });
        let error = TonalPalette::from_hue_and_chroma(24.0, 56.0);
        let success = TonalPalette::from_hue_and_chroma(153.0, 30.0);
        let warning = TonalPalette::from_hue_and_chroma(78.0, 42.0);
        Palette {
            primary: tone(&accent, 33, 79),
            on_primary: tone(&accent, 100, 16),
            primary_container: tone(&accent, 91, 28),
            on_primary_container: tone(&accent, 19, 93),
            surface: tone(&base, 98, 9),
            surface_container: tone(&base, 95, 14),
            surface_raised: tone(&base, 100, 19),
            on_surface: tone(&base, 16, 93),
            muted: tone(&base, 39, 72),
            divider: tone(&base, 88, 27),
            outline: tone(&base, 54, 60),
            error: tone(&error, 34, 77),
            success: tone(&success, 33, 79),
            warning: tone(&warning, 34, 78),
        }
    }

    /// All colour roles used in the stylesheet are generated here.
    pub fn css(self) -> String {
        let light = self.palette(false).variables();
        let dark = self.palette(true).variables();
        format!(
            ":root,[data-theme=light]{{color-scheme:light;{light}}}\n\
             @media(prefers-color-scheme:dark){{:root:not([data-theme=light]){{color-scheme:dark;{dark}}}}}\n\
             [data-theme=dark]{{color-scheme:dark;{dark}}}\n"
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub primary: Rgb,
    pub on_primary: Rgb,
    pub primary_container: Rgb,
    pub on_primary_container: Rgb,
    pub surface: Rgb,
    pub surface_container: Rgb,
    pub surface_raised: Rgb,
    pub on_surface: Rgb,
    pub muted: Rgb,
    pub divider: Rgb,
    pub outline: Rgb,
    pub error: Rgb,
    pub success: Rgb,
    pub warning: Rgb,
}

impl Palette {
    fn variables(self) -> String {
        let mut css = String::new();
        for (name, rgb) in [
            ("primary", self.primary),
            ("on-primary", self.on_primary),
            ("primary-container", self.primary_container),
            ("on-primary-container", self.on_primary_container),
            ("surface", self.surface),
            ("surface-container", self.surface_container),
            ("surface-raised", self.surface_raised),
            ("on-surface", self.on_surface),
            ("muted", self.muted),
            ("divider", self.divider),
            ("outline", self.outline),
            ("error", self.error),
            ("success", self.success),
            ("warning", self.warning),
        ] {
            let _ = write!(
                css,
                "--nv-{name}:#{:02x}{:02x}{:02x};",
                rgb.red, rgb.green, rgb.blue
            );
        }
        css
    }

    pub fn text_contrasts(self) -> [f64; 6] {
        [
            contrast(self.primary, self.on_primary),
            contrast(self.primary_container, self.on_primary_container),
            contrast(self.surface, self.on_surface),
            contrast(self.surface, self.muted),
            contrast(self.surface_raised, self.on_surface),
            contrast(self.surface_container, self.muted),
        ]
    }
}

pub fn contrast(first: Rgb, second: Rgb) -> f64 {
    fn luminance(rgb: Rgb) -> f64 {
        fn linear(channel: u8) -> f64 {
            let channel = f64::from(channel) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(rgb.red) + 0.7152 * linear(rgb.green) + 0.0722 * linear(rgb.blue)
    }
    let first = luminance(first);
    let second = luminance(second);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_combinations_meet_wcag_aa() {
        for seed in PRESETS
            .iter()
            .map(|(_, seed)| *seed)
            .chain(["#000000", "#ffffff", "#ffff00", "#0000ff"])
        {
            for style in [Style::Vivid, Style::Tinted, Style::Soft, Style::Monochrome] {
                let theme = Theme::from_hex(seed, style).unwrap();
                for mode in [true, false] {
                    assert!(
                        theme
                            .palette(mode)
                            .text_contrasts()
                            .into_iter()
                            .all(|ratio| ratio >= 4.5)
                    );
                }
            }
        }
    }
}
