// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! COSMIC configuration reader (`cosmic-config` RON files and generated `gtk.css` palette).

use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}

impl Rgba {
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.trim().trim_matches('"').trim_start_matches('#');
        if hex.len() != 6 && hex.len() != 8 {
            return None;
        }
        if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
        Some(Self {
            red: channel(0)?,
            green: channel(2)?,
            blue: channel(4)?,
            alpha: channel(6).unwrap_or(u8::MAX),
        })
    }

    pub fn opacity(self) -> f64 {
        f64::from(self.alpha) / 255.0
    }

    pub fn with_alpha(self, alpha: f64) -> Self {
        Self {
            alpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..self
        }
    }

    /// Porter-Duff source-over composite of `self` on top of `backdrop`,
    /// matching `libcosmic`'s hover/pressed state overlays on filled controls.
    pub fn over(self, backdrop: Self) -> Self {
        let sa = self.opacity();
        let da = backdrop.opacity();
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.0 {
            return Self::new(0, 0, 0, 0);
        }
        let blend = |s: u8, d: u8| -> u8 {
            ((f64::from(s) * sa + f64::from(d) * da * (1.0 - sa)) / out_a)
                .clamp(0.0, 255.0)
                .round() as u8
        };
        Self::new(
            blend(self.red, backdrop.red),
            blend(self.green, backdrop.green),
            blend(self.blue, backdrop.blue),
            (out_a.clamp(0.0, 1.0) * 255.0).round() as u8,
        )
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "rgba({}, {}, {}, {:.3})",
            self.red,
            self.green,
            self.blue,
            self.opacity()
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glass {
    pub window_opacity: f64,
    pub sidebar_opacity: f64,
    pub secondary_opacity: f64,
    pub opaque_when_maximized: bool,
}

impl Glass {
    pub fn from_window_opacity(
        window_opacity: f64,
        is_dark: bool,
        opaque_when_maximized: bool,
    ) -> Self {
        let (primary_offset, secondary_offset) = if is_dark { (0.30, 0.60) } else { (0.25, 0.50) };
        Self {
            window_opacity,
            sidebar_opacity: (window_opacity + primary_offset).min(1.0),
            secondary_opacity: (window_opacity + secondary_offset).min(1.0),
            opaque_when_maximized,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Padding {
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub left: u16,
}

/// COSMIC's spacing scale (`cosmic-theme/src/model/spacing.rs`), the steps
/// libcosmic pads and spaces every widget with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spacing {
    pub xxxs: u16,
    pub xxs: u16,
    pub xs: u16,
    pub s: u16,
    pub m: u16,
    pub l: u16,
}

impl Spacing {
    /// `Density::Standard`, `Spacing::default()`.
    pub const STANDARD: Self = Self { xxxs: 4, xxs: 8, xs: 12, s: 16, m: 24, l: 32 };
    /// `Density::Compact`.
    pub const COMPACT: Self = Self { xxxs: 4, xxs: 4, xs: 8, s: 8, m: 16, l: 24 };
    /// `Density::Spacious`.
    pub const SPACIOUS: Self = Self { xxxs: 8, xxs: 12, xs: 16, s: 24, m: 32, l: 48 };

    /// The theme's own `spacing` when it is written, step by step, over the
    /// scale of the toolkit's `interface_density`.
    fn read(doc: Option<&str>, density: Option<&str>) -> Self {
        let base = match density.map(str::trim) {
            Some("Compact") => Self::COMPACT,
            Some("Spacious") => Self::SPACIOUS,
            _ => Self::STANDARD,
        };
        let step = |key: &str, fallback: u16| {
            doc.and_then(|values| field(values, key))
                .and_then(|value| value.trim().parse().ok())
                .unwrap_or(fallback)
        };
        Self {
            xxxs: step("space_xxxs", base.xxxs),
            xxs: step("space_xxs", base.xxs),
            xs: step("space_xs", base.xs),
            s: step("space_s", base.s),
            m: step("space_m", base.m),
            l: step("space_l", base.l),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii {
    pub xs: f32,
    pub s: f32,
    pub m: f32,
    pub l: f32,
    pub xl: f32,
}

impl Radii {
    pub const ROUND: Self = Self {
        xs: 4.0,
        s: 8.0,
        m: 16.0,
        l: 32.0,
        xl: 160.0,
    };

    pub fn window(self) -> f32 {
        if self.s < 4.0 {
            self.s
        } else {
            self.s + 4.0
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decorations {
    pub is_dark: bool,
    pub is_high_contrast: bool,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_pressed: Rgba,
    pub active_icon: Rgba,
    pub accent_on: Rgba,
    pub destructive: Rgba,
    pub destructive_hover: Rgba,
    pub destructive_pressed: Rgba,
    pub destructive_on: Rgba,
    /// `warning.base` and `warning.on`: libcosmic's warning banner
    /// (`widget/warning.rs`, `warning_container`).
    pub warning: Rgba,
    pub warning_on: Rgba,
    pub hover: Rgba,
    pub pressed: Rgba,
    pub button_base: Rgba,
    pub button_hover: Rgba,
    pub button_pressed: Rgba,
    pub button_disabled: Rgba,
    pub button_border: Rgba,
    pub button_on: Rgba,
    pub button_on_disabled: Rgba,
    pub button_selected: Rgba,
    pub accent_on_disabled: Rgba,
    pub destructive_on_disabled: Rgba,
    pub icon_selected: Rgba,
    pub bg_base: Rgba,
    pub bg_on: Rgba,
    pub bg_divider: Rgba,
    pub bg_component_base: Rgba,
    pub bg_component_hover: Rgba,
    pub bg_component_divider: Rgba,
    pub bg_component_border: Rgba,
    pub bg_component_on: Rgba,
    pub primary_divider: Rgba,
    pub primary_component_hover: Rgba,
    pub small_widget: Rgba,
    pub neutral_2: Rgba,
    pub neutral_3: Rgba,
    pub neutral_4: Rgba,
    pub neutral_5: Rgba,
    pub neutral_6: Rgba,
    pub neutral_8: Rgba,
    pub neutral_0: Rgba,
    pub accent_state_hover: Rgba,
    pub accent_state_on: Rgba,
    pub neutral_10: Rgba,
    pub shade: Rgba,
    pub radii: Radii,
    pub spacing: Spacing,
    pub header: Padding,
    pub header_maximized: Padding,
}

impl Decorations {
    pub fn default_dark() -> Self {
        Self {
            is_dark: true,
            is_high_contrast: false,
            accent: Rgba::new(0x63, 0xD0, 0xDF, 0xFF),
            accent_hover: Rgba::new(0x63, 0xBA, 0xC6, 0xFF),
            accent_pressed: Rgba::new(0x3C, 0x73, 0x7A, 0xFF),
            active_icon: Rgba::new(0x63, 0xD0, 0xDF, 0xFF),
            accent_on: Rgba::new(0x03, 0x03, 0x03, 0xFF),
            destructive: Rgba::new(0xFF, 0xA0, 0x9A, 0xFF),
            destructive_hover: Rgba::new(0xE0, 0x94, 0x8F, 0xFF),
            destructive_pressed: Rgba::new(0x8A, 0x5B, 0x58, 0xFF),
            destructive_on: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            warning: Rgba::new(0xFF, 0xA3, 0x7D, 0xFF),
            warning_on: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            hover: Rgba::new(0x63, 0x63, 0x63, 0x33),
            pressed: Rgba::new(0x16, 0x16, 0x16, 0x80),
            button_base: Rgba::new(0x9E, 0x9E, 0x9E, 0x40),
            button_hover: Rgba::new(0x63, 0x63, 0x63, 0x66),
            button_pressed: Rgba::new(0x2B, 0x2B, 0x2B, 0x9F),
            button_disabled: Rgba::new(0x9E, 0x9E, 0x9E, 0x20),
            button_border: Rgba::new(0xBE, 0xBE, 0xBE, 0xFF),
            button_on: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            button_on_disabled: Rgba::new(0xFF, 0xFF, 0xFF, 0xA6),
            button_selected: Rgba::new(0x63, 0x63, 0x63, 0x66),
            accent_on_disabled: Rgba::new(0x03, 0x03, 0x03, 0x80),
            destructive_on_disabled: Rgba::new(0x00, 0x00, 0x00, 0x80),
            icon_selected: Rgba::new(0x63, 0x63, 0x63, 0x33),
            bg_base: Rgba::new(0x1B, 0x1B, 0x1B, 0xFF),
            bg_on: Rgba::new(0xF5, 0xF5, 0xF5, 0xFF),
            bg_divider: Rgba::new(0x47, 0x47, 0x47, 0xFF),
            bg_component_base: Rgba::new(0x2E, 0x2E, 0x2E, 0xFF),
            bg_component_hover: Rgba::new(0x43, 0x43, 0x43, 0xFF),
            bg_component_divider: Rgba::new(0xFF, 0xFF, 0xFF, 0x33),
            bg_component_border: Rgba::new(0xBE, 0xBE, 0xBE, 0xFF),
            bg_component_on: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            primary_divider: Rgba::new(0x52, 0x52, 0x52, 0xFF),
            primary_component_hover: Rgba::new(0x4A, 0x4A, 0x4A, 0xFF),
            small_widget: Rgba::new(0x27, 0x27, 0x27, 0x40),
            neutral_2: Rgba::new(0x16, 0x16, 0x16, 0xFF),
            neutral_3: Rgba::new(0x2E, 0x2E, 0x2E, 0xFF),
            neutral_4: Rgba::new(0x48, 0x48, 0x48, 0xFF),
            neutral_5: Rgba::new(0x63, 0x63, 0x63, 0xFF),
            neutral_6: Rgba::new(0x80, 0x80, 0x80, 0xFF),
            neutral_8: Rgba::new(0xBE, 0xBE, 0xBE, 0xFF),
            neutral_0: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            accent_state_hover: Rgba::new(0x63, 0xBA, 0xC6, 0xFF),
            accent_state_on: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            neutral_10: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            shade: Rgba::new(0x00, 0x00, 0x00, 0x52),
            radii: Radii::ROUND,
            spacing: Spacing::STANDARD,
            header: STANDARD,
            header_maximized: STANDARD_MAXIMIZED,
        }
    }

    pub fn default_light() -> Self {
        Self {
            is_dark: false,
            is_high_contrast: false,
            accent: Rgba::new(0x00, 0x52, 0x5A, 0xFF),
            accent_hover: Rgba::new(0x14, 0x55, 0x5C, 0xFF),
            accent_pressed: Rgba::new(0x5F, 0x88, 0x8C, 0xFF),
            active_icon: Rgba::new(0x00, 0x52, 0x5A, 0xFF),
            accent_on: Rgba::new(0xE1, 0xE1, 0xE1, 0xFF),
            destructive: Rgba::new(0x89, 0x04, 0x18, 0xFF),
            destructive_hover: Rgba::new(0x81, 0x17, 0x27, 0xFF),
            destructive_pressed: Rgba::new(0xA3, 0x61, 0x6B, 0xFF),
            destructive_on: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            warning: Rgba::new(0x79, 0x2C, 0x00, 0xFF),
            warning_on: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            hover: Rgba::new(0x63, 0x63, 0x63, 0x33),
            pressed: Rgba::new(0xBE, 0xBE, 0xBE, 0x80),
            button_base: Rgba::new(0x2E, 0x2E, 0x2E, 0x40),
            button_hover: Rgba::new(0x2B, 0x2B, 0x2B, 0x66),
            button_pressed: Rgba::new(0x68, 0x68, 0x68, 0x9F),
            button_disabled: Rgba::new(0x2E, 0x2E, 0x2E, 0x20),
            button_border: Rgba::new(0x16, 0x16, 0x16, 0xFF),
            button_on: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            button_on_disabled: Rgba::new(0x00, 0x00, 0x00, 0xA6),
            button_selected: Rgba::new(0x2B, 0x2B, 0x2B, 0x66),
            accent_on_disabled: Rgba::new(0xE1, 0xE1, 0xE1, 0x80),
            destructive_on_disabled: Rgba::new(0xFF, 0xFF, 0xFF, 0x80),
            icon_selected: Rgba::new(0x63, 0x63, 0x63, 0x33),
            bg_base: Rgba::new(0xD7, 0xD7, 0xD7, 0xFF),
            bg_on: Rgba::new(0x09, 0x09, 0x09, 0xFF),
            bg_divider: Rgba::new(0xAE, 0xAE, 0xAE, 0xFF),
            bg_component_base: Rgba::new(0xF5, 0xF5, 0xF5, 0xFF),
            bg_component_hover: Rgba::new(0xF6, 0xF6, 0xF6, 0xFF),
            bg_component_divider: Rgba::new(0x00, 0x00, 0x00, 0x33),
            bg_component_border: Rgba::new(0x16, 0x16, 0x16, 0xFF),
            bg_component_on: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            primary_divider: Rgba::new(0xBC, 0xBC, 0xBC, 0xFF),
            primary_component_hover: Rgba::new(0xDE, 0xDE, 0xDE, 0xFF),
            small_widget: Rgba::new(0xCA, 0xCA, 0xCA, 0x40),
            neutral_2: Rgba::new(0xBE, 0xBE, 0xBE, 0xFF),
            neutral_3: Rgba::new(0x9E, 0x9E, 0x9E, 0xFF),
            neutral_4: Rgba::new(0x80, 0x80, 0x80, 0xFF),
            neutral_5: Rgba::new(0x63, 0x63, 0x63, 0xFF),
            neutral_6: Rgba::new(0x48, 0x48, 0x48, 0xFF),
            neutral_8: Rgba::new(0x16, 0x16, 0x16, 0xFF),
            neutral_0: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            accent_state_hover: Rgba::new(0x14, 0x55, 0x5C, 0xFF),
            accent_state_on: Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
            neutral_10: Rgba::new(0x00, 0x00, 0x00, 0xFF),
            shade: Rgba::new(0x00, 0x00, 0x00, 0x14),
            radii: Radii::ROUND,
            spacing: Spacing::STANDARD,
            header: STANDARD,
            header_maximized: STANDARD_MAXIMIZED,
        }
    }
}

pub struct Appearance {
    pub glass: Option<Glass>,
    pub decorations: Decorations,
}

impl Appearance {
    pub fn from_config() -> Option<Self> {
        let roots = cosmic_roots();
        let mode = read_key(&roots, THEME_MODE_ID, 1, "is_dark")?;
        let is_dark = mode.trim() != "false";
        let theme_id = if is_dark {
            DARK_THEME_ID
        } else {
            LIGHT_THEME_ID
        };
        let read = |key: &str| read_key(&roots, theme_id, 2, key);
        let fallback = if is_dark {
            Decorations::default_dark()
        } else {
            Decorations::default_light()
        };

        let icon_button = read("icon_button");
        let button = read("button");
        let accent_doc = read("accent");
        let accent_button = read("accent_button");
        let destructive_doc = read("destructive");
        let destructive_button = read("destructive_button");
        let warning_doc = read("warning");
        let background = read("background");
        let primary = read("primary");
        let palette = read("palette");
        let corner_radii = read("corner_radii");
        let spacing = read("spacing");

        let bg_component = background
            .as_deref()
            .and_then(|doc| nested_block(doc, "component"));
        let primary_component = primary
            .as_deref()
            .and_then(|doc| nested_block(doc, "component"));

        let accent = color_in_any(
            &[accent_button.as_deref(), accent_doc.as_deref()],
            ron_keys::BASE,
            fallback.accent,
        );
        let active_icon = read(ron_keys::ACCENT_TEXT)
            .as_deref()
            .and_then(optional_colour)
            .unwrap_or(accent);
        let button_base =
            color_in(button.as_deref(), ron_keys::BASE).unwrap_or(fallback.button_base);

        let radii = Radii {
            xs: radius_in(corner_radii.as_deref(), "radius_xs").unwrap_or(fallback.radii.xs),
            s: radius_in(corner_radii.as_deref(), "radius_s").unwrap_or(fallback.radii.s),
            m: radius_in(corner_radii.as_deref(), "radius_m").unwrap_or(fallback.radii.m),
            l: radius_in(corner_radii.as_deref(), "radius_l").unwrap_or(fallback.radii.l),
            xl: radius_in(corner_radii.as_deref(), "radius_xl").unwrap_or(fallback.radii.xl),
        };

        let compact = compact_header(&roots);
        let accent_docs = [accent_button.as_deref(), accent_doc.as_deref()];
        let destructive_docs = [destructive_button.as_deref(), destructive_doc.as_deref()];
        let decorations = Decorations {
            is_dark,
            is_high_contrast: read("is_high_contrast")
                .is_some_and(|flag| flag.trim() == "true"),
            accent,
            accent_hover: color_in_any(&accent_docs, ron_keys::HOVER, fallback.accent_hover),
            accent_pressed: color_in_any(&accent_docs, ron_keys::PRESSED, fallback.accent_pressed),
            active_icon,
            accent_on: color_in_any(&accent_docs, ron_keys::ON, fallback.accent_on),
            destructive: color_in_any(&destructive_docs, ron_keys::BASE, fallback.destructive),
            destructive_hover: color_in_any(
                &destructive_docs,
                ron_keys::HOVER,
                fallback.destructive_hover,
            ),
            destructive_pressed: color_in_any(
                &destructive_docs,
                ron_keys::PRESSED,
                fallback.destructive_pressed,
            ),
            destructive_on: color_in_any(&destructive_docs, ron_keys::ON, fallback.destructive_on),
            hover: color_or(icon_button.as_deref(), ron_keys::HOVER, fallback.hover),
            pressed: color_or(icon_button.as_deref(), ron_keys::PRESSED, fallback.pressed),
            button_base,
            button_hover: color_or(button.as_deref(), ron_keys::HOVER, fallback.button_hover),
            button_pressed: color_or(button.as_deref(), ron_keys::PRESSED, fallback.button_pressed),
            button_disabled: color_in(button.as_deref(), ron_keys::DISABLED)
                .unwrap_or_else(|| button_base.with_alpha(button_base.opacity() * 0.5)),
            button_border: color_or(button.as_deref(), ron_keys::BORDER, fallback.button_border),
            button_on: color_or(button.as_deref(), ron_keys::ON, fallback.button_on),
            button_on_disabled: color_or(
                button.as_deref(),
                ron_keys::ON_DISABLED,
                fallback.button_on_disabled,
            ),
            button_selected: color_or(
                button.as_deref(),
                ron_keys::SELECTED,
                fallback.button_selected,
            ),
            accent_on_disabled: color_or(
                accent_button.as_deref(),
                ron_keys::ON_DISABLED,
                fallback.accent_on_disabled,
            ),
            destructive_on_disabled: color_or(
                destructive_button.as_deref(),
                ron_keys::ON_DISABLED,
                fallback.destructive_on_disabled,
            ),
            warning: color_or(warning_doc.as_deref(), ron_keys::BASE, fallback.warning),
            warning_on: color_or(warning_doc.as_deref(), ron_keys::ON, fallback.warning_on),
            icon_selected: color_or(
                icon_button.as_deref(),
                ron_keys::SELECTED,
                fallback.icon_selected,
            ),
            bg_base: color_or(background.as_deref(), ron_keys::BASE, fallback.bg_base),
            bg_on: color_or(background.as_deref(), ron_keys::ON, fallback.bg_on),
            bg_divider: color_or(background.as_deref(), ron_keys::DIVIDER, fallback.bg_divider),
            bg_component_base: color_or(bg_component, ron_keys::BASE, fallback.bg_component_base),
            bg_component_hover: color_or(
                bg_component,
                ron_keys::HOVER,
                fallback.bg_component_hover,
            ),
            bg_component_divider: color_or(
                bg_component,
                ron_keys::DIVIDER,
                fallback.bg_component_divider,
            ),
            bg_component_border: color_or(
                bg_component,
                ron_keys::BORDER,
                fallback.bg_component_border,
            ),
            bg_component_on: color_or(bg_component, ron_keys::ON, fallback.bg_component_on),
            primary_divider: color_or(
                primary.as_deref(),
                ron_keys::DIVIDER,
                fallback.primary_divider,
            ),
            primary_component_hover: color_or(
                primary_component,
                ron_keys::HOVER,
                fallback.primary_component_hover,
            ),
            small_widget: color_or(
                background.as_deref(),
                "small_widget",
                fallback.small_widget,
            ),
            neutral_2: color_or(palette.as_deref(), "neutral_2", fallback.neutral_2),
            neutral_3: color_or(palette.as_deref(), "neutral_3", fallback.neutral_3),
            neutral_4: color_or(palette.as_deref(), "neutral_4", fallback.neutral_4),
            neutral_5: color_or(palette.as_deref(), "neutral_5", fallback.neutral_5),
            neutral_6: color_or(palette.as_deref(), "neutral_6", fallback.neutral_6),
            neutral_8: color_or(palette.as_deref(), "neutral_8", fallback.neutral_8),
            neutral_0: color_or(palette.as_deref(), "neutral_0", fallback.neutral_0),
            accent_state_hover: color_or(
                accent_doc.as_deref(),
                ron_keys::HOVER,
                fallback.accent_state_hover,
            ),
            accent_state_on: color_or(
                accent_doc.as_deref(),
                ron_keys::ON,
                fallback.accent_state_on,
            ),
            neutral_10: color_or(palette.as_deref(), "neutral_10", fallback.neutral_10),
            shade: read("shade")
                .as_deref()
                .and_then(optional_colour)
                .unwrap_or(fallback.shade),
            radii,
            spacing: Spacing::read(
                spacing.as_deref(),
                read_key(&roots, TOOLKIT_ID, 1, "interface_density").as_deref(),
            ),
            header: if compact { COMPACT } else { STANDARD },
            header_maximized: if compact {
                COMPACT_MAXIMIZED
            } else {
                STANDARD_MAXIMIZED
            },
        };

        let glass = read("frosted_windows")
            .filter(|flag| flag.trim() == "true")
            .map(|_| {
                let opaque = opaque_when_maximized(read("frosted_maximized_apps"));
                let window_opacity = read("transparent_background")
                    .as_deref()
                    .and_then(|doc| color_in(Some(doc), "base"))
                    .map_or(DEFAULT_FROSTED_OPACITY, Rgba::opacity);
                let derived = Glass::from_window_opacity(window_opacity, is_dark, opaque);
                Glass {
                    window_opacity,
                    sidebar_opacity: read("transparent_primary")
                        .as_deref()
                        .and_then(|doc| color_in(Some(doc), "base"))
                        .map_or(derived.sidebar_opacity, Rgba::opacity),
                    secondary_opacity: read("transparent_secondary")
                        .as_deref()
                        .and_then(|doc| color_in(Some(doc), "base"))
                        .map_or(derived.secondary_opacity, Rgba::opacity),
                    opaque_when_maximized: opaque,
                }
            });

        Some(Self { glass, decorations })
    }
}

fn color_in(doc: Option<&str>, key: &str) -> Option<Rgba> {
    optional_colour(field(doc?, key)?)
}

fn color_or(doc: Option<&str>, key: &str, fallback: Rgba) -> Rgba {
    color_in(doc, key).unwrap_or(fallback)
}

fn color_in_any(docs: &[Option<&str>], key: &str, fallback: Rgba) -> Rgba {
    docs.iter()
        .find_map(|&doc| color_in(doc, key))
        .unwrap_or(fallback)
}

fn radius_in(doc: Option<&str>, key: &str) -> Option<f32> {
    first_number(field(doc?, key)?)
}

fn generated_stylesheet(config_dir: &str) -> Option<(PathBuf, String)> {
    config_homes()
        .map(|home| home.join(config_dir).join("gtk.css"))
        .find_map(|path| {
            std::fs::read_to_string(&path)
                .ok()
                .map(|stylesheet| (path, stylesheet))
        })
}

pub fn palette(config_dir: &str) -> Option<String> {
    let (_, stylesheet) = generated_stylesheet(config_dir)?;
    colour_definitions(&stylesheet)
}

const THEME_MODE_ID: &str = "com.system76.CosmicTheme.Mode";
const DARK_THEME_ID: &str = "com.system76.CosmicTheme.Dark";
const LIGHT_THEME_ID: &str = "com.system76.CosmicTheme.Light";
const TOOLKIT_ID: &str = "com.system76.CosmicTk";
const GENERATED_MARKER: &str = "GENERATED BY COSMIC";
const ENV_HOST_XDG_CONFIG_HOME: &str = "HOST_XDG_CONFIG_HOME";
const ENV_XDG_CONFIG_HOME: &str = "XDG_CONFIG_HOME";
const ENV_HOME: &str = "HOME";
const ENV_XDG_DATA_DIRS: &str = "XDG_DATA_DIRS";

mod ron_keys {
    pub(super) const ACCENT_TEXT: &str = "accent_text";
    pub(super) const BASE: &str = "base";
    pub(super) const BORDER: &str = "border";
    pub(super) const DISABLED: &str = "disabled";
    pub(super) const DIVIDER: &str = "divider";
    pub(super) const HOVER: &str = "hover";
    pub(super) const ON: &str = "on";
    pub(super) const ON_DISABLED: &str = "on_disabled";
    pub(super) const PRESSED: &str = "pressed";
    pub(super) const SELECTED: &str = "selected";
}
const DEFAULT_FROSTED_OPACITY: f64 = 0.76154;
const COMPACT: Padding = Padding {
    top: 3,
    right: 7,
    bottom: 4,
    left: 7,
};
const COMPACT_MAXIMIZED: Padding = Padding {
    top: 4,
    right: 8,
    bottom: 4,
    left: 8,
};
const STANDARD: Padding = Padding {
    top: 7,
    right: 7,
    bottom: 8,
    left: 7,
};
const STANDARD_MAXIMIZED: Padding = Padding {
    top: 8,
    right: 8,
    bottom: 8,
    left: 8,
};

const THEME_CONFIGS: [(&str, u32); 6] = [
    (THEME_MODE_ID, 1),
    (DARK_THEME_ID, 2),
    (DARK_THEME_ID, 1),
    (LIGHT_THEME_ID, 2),
    (LIGHT_THEME_ID, 1),
    (TOOLKIT_ID, 1),
];

fn compact_header(roots: &Roots) -> bool {
    read_key(roots, TOOLKIT_ID, 1, "header_size").is_some_and(|size| size.trim() == "Compact")
}

fn opaque_when_maximized(flag: Option<String>) -> bool {
    flag.is_none_or(|flag| flag.trim() != "true")
}

fn optional_colour(text: &str) -> Option<Rgba> {
    let trimmed = text.trim();
    let inner = trimmed
        .strip_prefix("Some(")
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or(trimmed);
    Rgba::parse(inner).or_else(|| component_colour(inner))
}

fn component_colour(text: &str) -> Option<Rgba> {
    let listed = text.replace([',', '(', ')'], "\n");
    let channel = |name: &str| -> Option<u8> {
        let value: f32 = field(&listed, name)?.parse().ok()?;
        Some((value.clamp(0.0, 1.0) * 255.0).round() as u8)
    };
    Some(Rgba {
        red: channel("red")?,
        green: channel("green")?,
        blue: channel("blue")?,
        alpha: channel("alpha").unwrap_or(u8::MAX),
    })
}

pub fn watched_directories(config_dir: &str) -> Vec<PathBuf> {
    let mut directories = Vec::new();
    for root in user_cosmic_roots() {
        remember(&mut directories, root.clone());
        for (id, version) in THEME_CONFIGS {
            remember(&mut directories, root.join(id).join(format!("v{version}")));
        }
    }
    if let Some((stylesheet, _)) = generated_stylesheet(config_dir) {
        if let Some(beside) = stylesheet.parent() {
            remember(&mut directories, beside.to_path_buf());
        }
        if let Some(resolved) = std::fs::canonicalize(&stylesheet)
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf))
        {
            remember(&mut directories, resolved);
        }
    }
    for home in config_homes() {
        let directory = home.join(config_dir);
        if directory.is_dir() {
            remember(&mut directories, directory);
        } else {
            remember(&mut directories, home);
        }
    }
    directories
}

fn remember(directories: &mut Vec<PathBuf>, path: PathBuf) {
    if path.is_dir() && !directories.contains(&path) {
        directories.push(path);
    }
}

fn colour_definitions(stylesheet: &str) -> Option<String> {
    if !stylesheet.contains(GENERATED_MARKER) {
        return None;
    }
    let mut definitions = String::new();
    for line in stylesheet.lines().map(str::trim) {
        if line.starts_with("@define-color") {
            definitions.push_str(line);
            definitions.push('\n');
        }
    }
    (!definitions.is_empty()).then_some(definitions)
}

fn config_homes() -> impl Iterator<Item = PathBuf> {
    let mut homes = Vec::new();
    for path in [
        std::env::var_os(ENV_HOST_XDG_CONFIG_HOME).map(PathBuf::from),
        std::env::var_os(ENV_XDG_CONFIG_HOME).map(PathBuf::from),
        std::env::var_os(ENV_HOME).map(|home| PathBuf::from(home).join(".config")),
    ]
    .into_iter()
    .flatten()
    {
        if !path.as_os_str().is_empty() && !homes.contains(&path) {
            homes.push(path);
        }
    }
    homes.into_iter()
}

fn system_data_dirs() -> Vec<PathBuf> {
    let raw = std::env::var_os(ENV_XDG_DATA_DIRS).filter(|value| !value.is_empty());
    match raw {
        Some(value) => std::env::split_paths(&value)
            .filter(|path| !path.as_os_str().is_empty())
            .collect(),
        None => vec![
            PathBuf::from("/usr/local/share"),
            PathBuf::from("/usr/share"),
        ],
    }
}

fn user_cosmic_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for home in config_homes() {
        let candidate = home.join("cosmic");
        if candidate.is_dir() && !roots.contains(&candidate) {
            roots.push(candidate);
        }
    }
    roots
}

/// Where COSMIC keeps its settings: the user's own, then the defaults the
/// system ships under `$XDG_DATA_DIRS/cosmic`.
struct Roots {
    user: Vec<PathBuf>,
    system: Vec<PathBuf>,
}

fn cosmic_roots() -> Roots {
    let mut system = Vec::new();
    for share in system_data_dirs() {
        let candidate = share.join("cosmic");
        if candidate.is_dir() && !system.contains(&candidate) {
            system.push(candidate);
        }
    }
    Roots {
        user: user_cosmic_roots(),
        system,
    }
}

/// One key, read the way `cosmic-config` (`Config::get`) reads it: the user's
/// `v<N>`, then the user's `v<N-1>`, then the system default of `v<N>` alone,
/// from the first data directory that holds that version.
fn read_key(roots: &Roots, app_id: &str, version: u32, key: &str) -> Option<String> {
    let versions: &[u32] = if version > 1 {
        &[version, version - 1]
    } else {
        &[version]
    };
    for ver in versions {
        for root in &roots.user {
            let path = root.join(app_id).join(format!("v{ver}")).join(key);
            if let Ok(contents) = std::fs::read_to_string(path) {
                return Some(contents);
            }
        }
    }
    let defaults = roots
        .system
        .iter()
        .map(|root| root.join(app_id).join(format!("v{version}")))
        .find(|directory| directory.is_dir())?;
    std::fs::read_to_string(defaults.join(key)).ok()
}

fn strip_key<'a>(trimmed: &'a str, key: &str) -> Option<&'a str> {
    trimmed.strip_prefix(key)?.strip_prefix(':')
}

/// The value of `key` at the top level of a RON struct. A value that opens a
/// parenthesis, such as a colour written as `(red: …, green: …)` over several
/// lines, runs until the line that closes it.
fn field<'a>(content: &'a str, key: &str) -> Option<&'a str> {
    let target_depth = usize::from(content.trim_start().starts_with('('));
    let mut depth = 0usize;
    let mut offset = 0usize;
    let mut lines = content.split_inclusive('\n');
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if depth == target_depth {
            if let Some(value) = strip_key(trimmed, key) {
                let value = value.trim();
                let mut open = advance_depth(0, value);
                if open == 0 {
                    return Some(value.trim_end_matches(','));
                }
                let start = offset + line.find(value).unwrap_or(0);
                let mut end = offset + line.len();
                for next in lines.by_ref() {
                    open = advance_depth(open, next.trim());
                    end += next.len();
                    if open == 0 {
                        break;
                    }
                }
                return content
                    .get(start..end)
                    .map(|text| text.trim().trim_end_matches(','));
            }
        }
        depth = advance_depth(depth, trimmed);
        offset += line.len();
    }
    None
}

fn nested_block<'a>(content: &'a str, key: &str) -> Option<&'a str> {
    let target_depth = usize::from(content.trim_start().starts_with('('));
    let mut depth = 0usize;
    let mut offset = 0usize;
    let mut block_start = None;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim();
        if block_start.is_none() && depth == target_depth {
            if let Some(rest) = strip_key(trimmed, key) {
                if let Some(open) = rest.find('(') {
                    let prefix_in_line = line.find(trimmed).unwrap_or(0) + key.len() + 1 + open;
                    block_start = Some(offset + prefix_in_line);
                }
            }
        }
        let next_depth = advance_depth(depth, trimmed);
        if let Some(start) = block_start {
            if next_depth <= target_depth {
                let end = offset + line.rfind(')').map_or(line.len(), |pos| pos + 1);
                return content.get(start..end);
            }
        }
        depth = next_depth;
        offset += line.len();
    }
    None
}

fn advance_depth(mut depth: usize, line: &str) -> usize {
    let mut in_string = false;
    let mut escaped = false;
    for ch in line.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    depth
}

fn first_number(text: &str) -> Option<f32> {
    text.trim_matches(|c| c == '(' || c == ')')
        .split(',')
        .next()?
        .trim()
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::{
        colour_definitions, field, first_number, nested_block, opaque_when_maximized,
        optional_colour, read_key, Glass, Radii, Rgba, Roots, Spacing,
    };

    const ICON_BUTTON: &str = r##"(
    base: "#00000000",
    hover: "#63636333",
    pressed: "#16161680",
    on: "#BEBEBEFF",
    on_disabled: "#BEBEBEA6",
)"##;

    const BACKGROUND: &str = r##"(
    base: "#1B1B1BFF",
    component: (
        base: "#2E2E2EFF",
        hover: "#434343FF",
        divider: "#FFFFFF33",
        border: "#BEBEBEFF",
        on_disabled: "#FFFFFFA6",
        on: "#FFFFFFFF",
    ),
    divider: "#474747FF",
    on: "#F5F5F5FF",
    small_widget: "#27272740",
)"##;

    const CORNER_RADII: &str = r"(
    radius_0: (0.0, 0.0, 0.0, 0.0),
    radius_s: (2.0, 2.0, 2.0, 2.0),
)";

    #[test]
    fn converts_hex_with_alpha_to_css() {
        let hover = Rgba::parse(field(ICON_BUTTON, "hover").unwrap()).unwrap();
        assert_eq!(hover.to_string(), "rgba(99, 99, 99, 0.200)");
    }

    #[test]
    fn opaque_colour_keeps_full_alpha() {
        let icon = Rgba::parse(field(ICON_BUTTON, "on").unwrap()).unwrap();
        assert_eq!(icon.to_string(), "rgba(190, 190, 190, 1.000)");
    }

    #[test]
    fn longer_key_does_not_shadow_shorter_one() {
        assert_eq!(field(ICON_BUTTON, "on"), Some("\"#BEBEBEFF\""));
    }

    #[test]
    fn missing_key_is_none() {
        assert_eq!(field(ICON_BUTTON, "accent"), None);
    }

    #[test]
    fn nested_component_divider_does_not_shadow_container_divider() {
        assert_eq!(field(BACKGROUND, "divider"), Some("\"#474747FF\""));
        let component = nested_block(BACKGROUND, "component").unwrap();
        assert_eq!(field(component, "divider"), Some("\"#FFFFFF33\""));
        assert_eq!(field(component, "border"), Some("\"#BEBEBEFF\""));
        assert_eq!(field(component, "hover"), Some("\"#434343FF\""));
        assert_eq!(field(component, "on"), Some("\"#FFFFFFFF\""));
        assert_eq!(field(BACKGROUND, "on"), Some("\"#F5F5F5FF\""));
        assert_eq!(field(BACKGROUND, "base"), Some("\"#1B1B1BFF\""));
    }

    #[test]
    fn radius_takes_the_first_corner() {
        let radius = first_number(field(CORNER_RADII, "radius_s").unwrap());
        assert_eq!(radius, Some(2.0));
    }

    #[test]
    fn window_corner_radius_matches_libcosmic_formula() {
        assert_eq!(Radii::ROUND.window(), 12.0);
        let square = Radii {
            xs: 2.0,
            s: 2.0,
            m: 2.0,
            l: 2.0,
            xl: 2.0,
        };
        assert_eq!(square.window(), 2.0);
    }

    #[test]
    fn derived_glass_layers_keep_cosmic_alpha_offsets() {
        let dark = Glass::from_window_opacity(0.65, true, true);
        assert!((dark.sidebar_opacity - 0.95).abs() < 1e-6);
        assert_eq!(dark.secondary_opacity, 1.0);

        let light = Glass::from_window_opacity(0.65, false, false);
        assert!((light.sidebar_opacity - 0.90).abs() < 1e-6);
        assert_eq!(light.secondary_opacity, 1.0);
    }

    #[test]
    fn spacing_follows_the_density_and_the_theme_overrides_it() {
        assert_eq!(Spacing::read(None, None), Spacing::STANDARD);
        assert_eq!(Spacing::read(None, Some("Compact")), Spacing::COMPACT);
        assert_eq!(Spacing::read(None, Some("Spacious\n")), Spacing::SPACIOUS);
        let doc = "(\n    space_none: 0,\n    space_xxs: 6,\n    space_l: 30,\n)";
        let read = Spacing::read(Some(doc), Some("Compact"));
        assert_eq!((read.xxs, read.l, read.s), (6, 30, Spacing::COMPACT.s));
    }

    #[test]
    fn read_key_falls_back_from_user_v2_to_v1_and_system_roots() {
        let base = std::env::temp_dir().join(format!(
            "cosmic-ui-gtk-test-{}",
            std::process::id()
        ));
        let user = base.join("user");
        let system = base.join("system");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(user.join("App/v2")).unwrap();
        std::fs::create_dir_all(user.join("App/v1")).unwrap();
        std::fs::create_dir_all(system.join("App/v2")).unwrap();
        std::fs::create_dir_all(system.join("App/v1")).unwrap();
        let later = base.join("later");
        std::fs::create_dir_all(later.join("App/v2")).unwrap();
        std::fs::write(user.join("App/v2/a"), "user-v2").unwrap();
        std::fs::write(user.join("App/v1/b"), "user-v1").unwrap();
        std::fs::write(system.join("App/v2/b"), "sys-v2").unwrap();
        std::fs::write(system.join("App/v2/c"), "sys-v2").unwrap();
        std::fs::write(system.join("App/v1/d"), "sys-v1").unwrap();
        std::fs::write(later.join("App/v2/e"), "later-v2").unwrap();

        let roots = Roots {
            user: vec![user],
            system: vec![system, later],
        };
        assert_eq!(read_key(&roots, "App", 2, "a").as_deref(), Some("user-v2"));
        assert_eq!(read_key(&roots, "App", 2, "b").as_deref(), Some("user-v1"));
        assert_eq!(read_key(&roots, "App", 2, "c").as_deref(), Some("sys-v2"));
        // cosmic-config never reads an older system default, nor a second
        // data directory once the first holds the version.
        assert_eq!(read_key(&roots, "App", 2, "d"), None);
        assert_eq!(read_key(&roots, "App", 2, "e"), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn lifts_the_generated_palette() {
        let generated = "/* GENERATED BY COSMIC */\n\
             @define-color window_bg_color rgba(25, 28, 33, 1.00);\n\n\
             @define-color accent_color rgba(35, 148, 227, 1.00);\n";
        assert_eq!(
            colour_definitions(generated).unwrap(),
            "@define-color window_bg_color rgba(25, 28, 33, 1.00);\n\
             @define-color accent_color rgba(35, 148, 227, 1.00);\n"
        );
    }

    #[test]
    fn leaves_a_stylesheet_of_our_own_making_alone() {
        let handwritten = "@define-color window_bg_color rgba(0, 0, 0, 1.00);\n\
                           headerbar { background: none; }\n";
        assert!(colour_definitions(handwritten).is_none());
    }

    #[test]
    fn generated_but_colourless_palette_is_none() {
        assert!(colour_definitions("/* GENERATED BY COSMIC */\n").is_none());
    }

    #[test]
    fn rejects_malformed_colour() {
        assert!(Rgba::parse("\"#FFF\"").is_none());
    }

    #[test]
    fn a_window_without_the_frosted_maximized_setting_turns_solid() {
        assert!(opaque_when_maximized(None));
        assert!(opaque_when_maximized(Some("false\n".into())));
        assert!(!opaque_when_maximized(Some("true\n".into())));
    }

    #[test]
    fn an_optional_colour_is_read_through_its_wrapper() {
        assert!(optional_colour("None").is_none());
        assert_eq!(
            optional_colour("Some(\"#63D0DFFF\")").unwrap().to_string(),
            optional_colour("#63D0DFFF").unwrap().to_string()
        );
    }

    #[test]
    fn a_colour_written_as_components_reaches_the_same_channels() {
        let stored = "Some((
    red: 0.5522019,
    green: 0.19897074,
    blue: 0.00000004813075,
    alpha: 1.0,
))";
        assert_eq!(
            optional_colour(stored).unwrap().to_string(),
            "rgba(141, 51, 0, 1.000)"
        );
    }

    #[test]
    fn a_nested_colour_written_over_several_lines_is_read_whole() {
        let doc = "(\n    base: (\n        red: 1.0,\n        green: 0.0,\n        blue: 0.0,\n        alpha: 1.0,\n    ),\n    component: (\n        base: (\n            red: 0.0,\n            green: 0.0,\n            blue: 1.0,\n            alpha: 0.5,\n        ),\n        on: \"#FFFFFFFF\",\n    ),\n    on: \"#00FF00FF\",\n)";
        assert_eq!(
            optional_colour(field(doc, "base").unwrap()),
            Some(Rgba::new(255, 0, 0, 255))
        );
        assert_eq!(optional_colour(field(doc, "on").unwrap()), Some(Rgba::new(0, 255, 0, 255)));
        let component = nested_block(doc, "component").unwrap();
        assert_eq!(
            optional_colour(field(component, "base").unwrap()),
            Some(Rgba::new(0, 0, 255, 128))
        );
        assert_eq!(
            optional_colour(field(component, "on").unwrap()),
            Some(Rgba::new(255, 255, 255, 255))
        );
    }

    #[test]
    fn the_v1_themes_cosmic_ships_are_read_whole() {
        for mode in ["Dark", "Light"] {
            let path = format!("/usr/share/cosmic/com.system76.CosmicTheme.{mode}/v1/background");
            let Ok(doc) = std::fs::read_to_string(path) else {
                continue;
            };
            let component = nested_block(&doc, "component").unwrap();
            for (block, key) in [(doc.as_str(), "base"), (doc.as_str(), "on"), (component, "base")] {
                assert!(
                    optional_colour(field(block, key).unwrap()).is_some(),
                    "{mode} v1 {key}"
                );
            }
        }
    }

    #[test]
    fn components_outside_the_range_stay_inside_a_channel() {
        let stored = "(red: -0.5, green: 2.0, blue: 0.5)";
        assert_eq!(
            optional_colour(stored).unwrap().to_string(),
            "rgba(0, 255, 128, 1.000)"
        );
    }

    #[test]
    fn rgba_over_composites_translucent_overlays() {
        let overlay = Rgba::new(255, 255, 255, 255).with_alpha(0.10);
        let base = Rgba::new(0, 0, 0, 255);
        assert_eq!(overlay.over(base), Rgba::new(26, 26, 26, 255));
        assert_eq!(Rgba::new(0, 0, 0, 0).over(base), base);
    }
}
