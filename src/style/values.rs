// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! Every value the stylesheets in `css/` ask for with `${name}`, computed from
//! the COSMIC theme. The CSS holds the rules; this file holds only what
//! changes with the theme, the glass and the toolkit.

use crate::cosmic::{Decorations, Glass, Padding, Rgba};

/// COSMIC frames fields with a 2px border where Adwaita draws 1px.
pub(super) const FIELD_BORDER: u16 = 2;
const ADWAITA_BORDER: u16 = 1;
const ADWAITA_FIELD_MIN: u16 = 32;
/// Outer height of an Adwaita field or button in GTK3, border included:
/// LibreOffice sizes its toolbars for it and clips anything taller.
pub(super) const ADWAITA_CONTROL_OUTER: u16 = ADWAITA_FIELD_MIN + 2 * ADWAITA_BORDER;
/// Every button carries a 1px border, transparent unless high contrast.
pub(super) const HAIRLINE: u16 = 1;
/// libcosmic `border_padding` plus the window border: content sits 8px from a
/// window's outer edge, floating or maximized (`app/mod.rs`).
const WINDOW_PADDING: u16 = 8;
/// Height of a headerbar's content, before COSMIC's header padding.
const HEADER_CONTENT: u16 = 32;
/// Height of every tab: `segmented_button`'s own `button_height` (32,
/// `segmented_button/widget.rs`), which the COSMIC apps' tab bars keep (the
/// COSMIC terminal's tabs measure 32 with the 4px line). `tab_bar.rs` asks 44,
/// but a tab in a header bar can be no taller than the header's 32px content,
/// and every place draws tabs the same size.
const TAB_HEIGHT: u16 = 32;
/// libcosmic `segmented_button/widget.rs` (`close_bounds`): 8px from the
/// tab's edge to its close icon.
const TAB_CLOSE_INSET: i32 = 8;
/// libcosmic `tab_bar` (`widget/tab_bar.rs`): at least 76px wide.
const TAB_MIN_WIDTH: u16 = 76;
/// GTK 3 cell renderers pad their content 2px on every side (`xpad`, `ypad`).
const CELL_RENDERER_PAD: u16 = 2;
/// Spacing AdwHeaderBar gives its start and end boxes in code
/// (`adw-header-bar.c`), added to any CSS `border-spacing`.
const ADW_HEADER_BOX_SPACING: u16 = 6;
const BACKDROP_ICON: &str = "mix(@card_fg_color, @headerbar_bg_color, 0.5)";
const HEADERBAR_FG: &str = "@headerbar_fg_color";
const SIDEBAR_BG: &str = "@sidebar_bg_color";
const SECONDARY_SIDEBAR_BG: &str = "@secondary_sidebar_bg_color";
const TRANSPARENT: &str = "transparent";
const NONE: &str = "none";
const HOVER_OVERLAY_ALPHA: f64 = 0.10;
const PRESSED_OVERLAY_ALPHA: f64 = 0.20;
const DISABLED_ALPHA: f64 = 0.50;
const TEXT_BUTTON_DISABLED_ALPHA: f64 = 0.65;
const SCROLLBAR_ALPHA: f64 = 0.70;
const PLACEHOLDER_ALPHA: f64 = 0.70;

fn hairline_border(colour: impl std::fmt::Display) -> String {
    format!("{HAIRLINE}px solid {colour}")
}

/// Keys shared across multiple value builders or stylesheets (`mod.rs`).
pub(super) mod keys {
    pub(in crate::style) const ACTIVE_ICON: &str = "active_icon";
    pub(in crate::style) const BG_DIVIDER: &str = "bg_divider";
    pub(in crate::style) const HOVER: &str = "hover";
    pub(in crate::style) const PRESSED: &str = "pressed";
    pub(in crate::style) const SIDEBAR_PANEL: &str = "sidebar_panel";
    pub(in crate::style) const SECONDARY_PANEL: &str = "secondary_panel";
}

/// Named values for one stylesheet, looked up by `render` in `mod.rs`.
#[derive(Default)]
pub(super) struct Values(Vec<(&'static str, String)>);

impl Values {
    pub(super) fn set(&mut self, name: &'static str, value: impl ToString) {
        let value = value.to_string();
        match self.0.iter_mut().find(|(known, _)| *known == name) {
            Some(entry) => entry.1 = value,
            None => self.0.push((name, value)),
        }
    }

    pub(super) fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| value.as_str())
    }

    #[cfg(test)]
    pub(super) fn entries(&self) -> &[(&'static str, String)] {
        &self.0
    }
}

fn half(colour: Rgba) -> Rgba {
    colour.with_alpha(colour.opacity() * DISABLED_ALPHA)
}

/// Height every control takes, border included: libcosmic's text button is
/// `space_l` tall (`widget/button/text.rs`) and fields, combos and dropdowns
/// line up with it. GTK3 never grows past Adwaita's height (see
/// `ADWAITA_CONTROL_OUTER`), which only a spacious density reaches.
pub(super) fn control_height(theme: &Decorations, gtk4: bool) -> u16 {
    if gtk4 {
        theme.spacing.l
    } else {
        theme.spacing.l.min(ADWAITA_CONTROL_OUTER)
    }
}

/// Content height of a field, the control height less its 2px border.
pub(super) fn field_content(theme: &Decorations, gtk4: bool) -> u16 {
    control_height(theme, gtk4).saturating_sub(2 * FIELD_BORDER)
}

fn header(padding: &Padding) -> (u16, String) {
    let Padding {
        top,
        right,
        bottom,
        left,
    } = *padding;
    (
        HEADER_CONTENT + top + bottom,
        format!("{top}px {right}px {bottom}px {left}px"),
    )
}

/// The headerbar values every stylesheet needs, with or without a COSMIC
/// theme: without one they fall back to the toolkit's own colours.
pub(super) fn chrome(values: &mut Values, theme: Option<&Decorations>) {
    values.set("backdrop_icon", BACKDROP_ICON);
    match theme {
        Some(theme) => {
            values.set(keys::ACTIVE_ICON, theme.active_icon);
            values.set("disabled_icon", theme.bg_on.with_alpha(DISABLED_ALPHA));
            values.set(keys::HOVER, theme.hover);
            values.set(keys::PRESSED, theme.pressed);
            values.set("radius", format!("{}px", theme.radii.xl));
            values.set("nav_toggle_radius", format!("{}px", theme.radii.s));
        }
        None => {
            values.set(keys::ACTIVE_ICON, HEADERBAR_FG);
            values.set("disabled_icon", format!("alpha({HEADERBAR_FG}, 0.5)"));
            values.set(keys::HOVER, format!("alpha({HEADERBAR_FG}, 0.15)"));
            values.set(keys::PRESSED, format!("alpha({HEADERBAR_FG}, 0.28)"));
            values.set("radius", "4px");
            values.set("nav_toggle_radius", "4px");
        }
    }
}

/// The translucency COSMIC asks for, and whether GTK itself blurs behind it.
/// Runs after `theme`, whose solid sidebar panel colours it turns translucent.
pub(super) fn glass(values: &mut Values, glass: &Glass, gtk_owns_blur: bool) {
    values.set(
        keys::SIDEBAR_PANEL,
        format!("alpha({SIDEBAR_BG}, {})", glass.sidebar_opacity),
    );
    values.set(
        keys::SECONDARY_PANEL,
        format!("alpha({SECONDARY_SIDEBAR_BG}, {})", glass.secondary_opacity),
    );
    values.set("window", glass.window_opacity);
    values.set("sidebar", glass.sidebar_opacity);
    values.set("secondary", glass.secondary_opacity);
    values.set(
        "backdrop",
        if gtk_owns_blur {
            "\n  backdrop-filter: blur(32px);"
        } else {
            ""
        },
    );
    values.set(
        "no_backdrop",
        if gtk_owns_blur {
            "\n  backdrop-filter: none;"
        } else {
            ""
        },
    );
}

/// Every colour, radius and size the widget stylesheets use.
pub(super) fn theme(values: &mut Values, theme: &Decorations, gtk4: bool) {
    let t = theme;
    for (name, colour) in [
        ("accent", t.accent),
        ("accent_hover", t.accent_hover),
        ("accent_pressed", t.accent_pressed),
        (keys::ACTIVE_ICON, t.active_icon),
        ("accent_on", t.accent_on),
        ("destructive", t.destructive),
        ("destructive_hover", t.destructive_hover),
        ("destructive_pressed", t.destructive_pressed),
        ("destructive_on", t.destructive_on),
        ("warning", t.warning),
        ("warning_on", t.warning_on),
        (keys::HOVER, t.hover),
        (keys::PRESSED, t.pressed),
        ("button_base", t.button_base),
        ("button_hover", t.button_hover),
        ("button_pressed", t.button_pressed),
        ("button_disabled", t.button_disabled),
        ("button_on", t.button_on),
        ("button_on_disabled", t.button_on_disabled),
        ("button_selected", t.button_selected),
        ("accent_on_disabled", t.accent_on_disabled),
        ("destructive_on_disabled", t.destructive_on_disabled),
        ("icon_selected", t.icon_selected),
        ("bg_base", t.bg_base),
        ("bg_on", t.bg_on),
        (keys::BG_DIVIDER, t.bg_divider),
        ("bg_component_base", t.bg_component_base),
        ("bg_component_hover", t.bg_component_hover),
        ("bg_component_divider", t.bg_component_divider),
        ("bg_component_on", t.bg_component_on),
        ("primary_divider", t.primary_divider),
        ("primary_component_hover", t.primary_component_hover),
        ("small_widget", t.small_widget),
        ("neutral_2", t.neutral_2),
        ("neutral_8", t.neutral_8),
        ("accent_state_hover", t.accent_state_hover),
        ("accent_state_on", t.accent_state_on),
        ("shade", t.shade),
    ] {
        values.set(name, colour);
    }

    // Derived the way libcosmic derives them.
    let switch_off = if t.is_dark { t.neutral_6 } else { t.neutral_5 };
    let slider_trough = match (t.is_high_contrast, t.is_dark) {
        (true, true) => t.neutral_5,
        (true, false) => t.neutral_3,
        (false, _) => t.neutral_6,
    };
    let slider_fill = if t.is_high_contrast { t.active_icon } else { t.accent };
    // libcosmic `progress_bar`: the trough is the divider colour, and a palette
    // step of its own in high contrast.
    let progress_trough = match (t.is_high_contrast, t.is_dark) {
        (true, true) => t.neutral_6,
        (true, false) => t.neutral_4,
        (false, _) => t.bg_divider,
    };
    let lift = |under: Rgba| t.neutral_0.with_alpha(HOVER_OVERLAY_ALPHA).over(under);
    for (name, colour) in [
        ("switch_off", switch_off),
        ("switch_off_disabled", half(switch_off)),
        (
            "switch_off_hover",
            t.neutral_10.with_alpha(HOVER_OVERLAY_ALPHA).over(switch_off),
        ),
        (
            "switch_on_hover",
            t.neutral_10.with_alpha(HOVER_OVERLAY_ALPHA).over(t.accent),
        ),
        ("slider_trough", slider_trough),
        ("slider_fill", slider_fill),
        ("slider_fill_disabled", half(slider_fill)),
        ("progress_trough", progress_trough),
        ("slider_hover", t.neutral_10.with_alpha(HOVER_OVERLAY_ALPHA)),
        ("slider_active", t.neutral_10.with_alpha(PRESSED_OVERLAY_ALPHA)),
        ("nav_active", t.neutral_5.with_alpha(PRESSED_OVERLAY_ALPHA)),
        ("segment_active", t.neutral_5.with_alpha(HOVER_OVERLAY_ALPHA)),
        ("segment_hover", t.neutral_5.with_alpha(PRESSED_OVERLAY_ALPHA)),
        ("segment_pressed", t.neutral_5.with_alpha(0.15)),
        ("nav_hover", t.neutral_5.with_alpha(0.30)),
        ("nav_pressed", t.neutral_5.with_alpha(0.25)),
        ("scrollbar_thumb", switch_off.with_alpha(SCROLLBAR_ALPHA)),
        ("scrollbar_trough", t.small_widget.with_alpha(SCROLLBAR_ALPHA)),
        ("accent_disabled", half(t.accent)),
        ("destructive_disabled", half(t.destructive)),
        ("active_icon_disabled", half(t.active_icon)),
        (
            "text_button_on_disabled",
            t.active_icon
                .with_alpha(t.active_icon.opacity() * TEXT_BUTTON_DISABLED_ALPHA),
        ),
        ("osd_bg", t.neutral_2),
        ("osd_hover", t.hover.over(t.neutral_2)),
        ("osd_pressed", t.pressed.over(t.neutral_2)),
        ("neutral_2_disabled", half(t.neutral_2)),
        ("bg_on_disabled", t.bg_on.with_alpha(DISABLED_ALPHA)),
        // libcosmic `text_input.rs`: `on.blend_alpha(background, 0.7)`, an
        // opaque mix with the field's colour whose alpha `blend_alpha` drops.
        (
            "placeholder",
            t.bg_on
                .with_alpha(PLACEHOLDER_ALPHA)
                .over(t.small_widget.with_alpha(1.0)),
        ),
        ("bg_component_on_disabled", half(t.bg_component_on)),
        // libcosmic `text_input/input.rs`: a disabled field blends its text and
        // icons with `component.base` at 0.5, an opaque colour.
        (
            "field_disabled_text",
            t.bg_on
                .with_alpha(DISABLED_ALPHA)
                .over(t.bg_component_base.with_alpha(1.0)),
        ),
        ("menu_accel", t.bg_component_on.with_alpha(t.bg_component_on.opacity() * 0.75)),
        ("small_widget_hover", lift(t.small_widget)),
        ("small_widget_disabled", half(t.small_widget)),
        ("neutral_8_disabled", half(t.neutral_8)),
        ("accent_lifted", lift(t.accent)),
    ] {
        values.set(name, colour);
    }
    // In high contrast every control gets a hairline outline.
    let hc = t.is_high_contrast;
    values.set(
        "hc_button_border",
        if hc {
            hairline_border(t.button_border)
        } else {
            hairline_border(TRANSPARENT)
        },
    );
    // Slider and progress bar tracks are outlined in high contrast only on a
    // light theme (libcosmic `slider`, `progress_bar`).
    values.set(
        "hc_track_border",
        if hc && !t.is_dark {
            hairline_border(t.bg_component_border)
        } else {
            NONE.into()
        },
    );
    values.set(
        "hc_outline",
        if hc {
            format!("inset 0 0 0 {HAIRLINE}px {}", t.bg_component_border)
        } else {
            NONE.into()
        },
    );
    // libcosmic `Container::ContextDrawer` draws a 1px `primary.divider` border
    // only in high contrast; normal sidebars and drawers stay borderless.
    values.set(
        "hc_sidebar_border",
        if hc {
            t.primary_divider.to_string()
        } else {
            TRANSPARENT.into()
        },
    );

    let r = t.radii;
    values.set("r_xs", r.xs);
    values.set("r_s", r.s);
    values.set("r_m", r.m);
    values.set("r_l", r.l);
    values.set("r_xl", r.xl);
    values.set("win_r", r.window());
    values.set("switch_knob_r", (r.xl - 2.0).max(0.0));

    let space = t.spacing;
    values.set("space_xxxs", space.xxxs);
    values.set("space_xxs", space.xxs);
    values.set("space_xs", space.xs);
    let control = control_height(t, gtk4);
    values.set("field_content", field_content(t, gtk4));
    // libcosmic pads a field `space_xxs` from its outer edge and draws the 2px
    // border inside that padding; GTK starts the padding after the border.
    values.set("field_side", space.xxs.saturating_sub(FIELD_BORDER));
    // libcosmic `table` (`table/widget/standard.rs`): `space_xxs` around each
    // item, less what GTK 3's cell renderer already pads.
    values.set("tree_cell_padding", space.xxs.saturating_sub(CELL_RENDERER_PAD));
    // A text input wraps each icon in 8px: a container (`padding(8)`) or an
    // icon button (`padding(8)`).
    values.set("field_icon_side", space.xxs.saturating_sub(FIELD_BORDER) + 8);
    values.set("button_min_height", control.saturating_sub(2 * HAIRLINE));
    values.set("button_side", space.s.saturating_sub(HAIRLINE));
    values.set("icon_button_padding", space.xxs.saturating_sub(HAIRLINE));
    // libcosmic `segmented_button` (`close_bounds`): the close icon sits 8px
    // from the tab's edge, inside the tab's `space_s` padding.
    values.set("tab_close_margin", TAB_CLOSE_INSET - i32::from(space.s));
    values.set("tab_height", TAB_HEIGHT);
    values.set(
        "adw_header_end_spacing",
        space.xxs.saturating_sub(ADW_HEADER_BOX_SPACING),
    );
    values.set("tab_min_width", TAB_MIN_WIDTH.saturating_sub(2 * space.s));
    values.set("space_s", space.s);
    values.set("space_m", space.m);
    values.set("space_l", space.l);
    values.set("toast_text_gap", space.s.saturating_sub(space.xxs));

    // libcosmic insets its nav bar `border_padding` from the window's edge:
    // 7px inside the 1px border of a floating window, 8px when maximized
    // (`app/mod.rs`, §8.1). Solid here; `glass` makes them translucent.
    values.set("panel_inset", WINDOW_PADDING - HAIRLINE);
    values.set("panel_inset_maximized", WINDOW_PADDING);
    values.set(keys::SIDEBAR_PANEL, SIDEBAR_BG);
    values.set(keys::SECONDARY_PANEL, SECONDARY_SIDEBAR_BG);

    let (height, padding) = header(&t.header);
    let (maximized_height, maximized_padding) = header(&t.header_maximized);
    values.set("header_height", height);
    values.set("header_padding", padding);
    values.set("header_maximized_height", maximized_height);
    values.set("header_maximized_padding", maximized_padding);
}
