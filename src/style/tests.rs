// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

use super::values::{
    control_height, field_content, ADWAITA_CONTROL_OUTER, FIELD_BORDER, HAIRLINE,
};
use super::*;
use crate::cosmic::{Rgba, Spacing};

// The widths and selectors the stylesheets in `css/` are written with: the
// tests check the files against them.
const ACTIVE_HINT: u16 = 4;
const FOCUS_RING: u16 = 1;
const FOCUS_GAP: u16 = 2;
const TOGGLE_MARK: u16 = 12;
const TOGGLE_PADDING: u16 = 1;
const PLAIN_ICON: &str = concat!(
    "button.image-button:not(.titlebutton):not(.minimize):not(.maximize):not(.close)",
    ":not(.suggested-action):not(.destructive-action):not(.opaque):not(.raised)"
);
const SIDEBAR_TITLEBAR: &str = "cosmic-sidebar-titlebar";
const NESTED_PANE: &str = concat!(
    ":not(.isolated) > .content-pane :not(.isolated) > .sidebar-pane,\n",
    ":not(.isolated) > .sidebar-pane :not(.isolated) > .content-pane"
);
/// One kind of tab: the node that draws it and the state its toolkit marks
/// the open one with.
struct Tab {
    item: &'static str,
    open: &'static str,
    /// A button, which the generic `button.flat` rules would otherwise outrank.
    button: bool,
}

const fn tab(item: &'static str, open: &'static str, button: bool) -> Tab {
    Tab { item, open, button }
}

/// GTK 4 and libadwaita: notebook, stack switcher, view switcher, inline view
/// switcher, flat toggle group and tab bar.
const GTK4_TABS: &[Tab] = &[
    tab("notebook > header > tabs > tab", ":checked", false),
    tab("stackswitcher > button", ":checked", true),
    tab("stackswitcher.linked > button", ":checked", true),
    tab("headerbar stackswitcher > button", ":checked", true),
    tab("viewswitcher button", ":checked", true),
    tab("headerbar viewswitcher button", ":checked", true),
    tab("inline-view-switcher > toggle-group > toggle", ":checked", false),
    tab("toggle-group.flat > toggle", ":checked", false),
    tab("tabbar tab", ":selected", false),
];

/// GTK 3 and libhandy: notebook (LibreOffice's included), stack switcher,
/// view switcher and tab bar.
const GTK3_TABS: &[Tab] = &[
    tab("notebook > header > tabs > tab", ":checked", false),
    tab("notebook > header tab.reorderable-page", ":checked", false),
    tab(
        "window.background:not(.solid-csd):not(.csd) > notebook > header tab",
        ":checked",
        false,
    ),
    tab("stackswitcher > button", ":checked", true),
    tab("stackswitcher.linked > button", ":checked", true),
    tab("headerbar stackswitcher > button", ":checked", true),
    tab("viewswitcher button", ":checked", true),
    tab("headerbar viewswitcher button", ":checked", true),
    tab("tabbar tab", ":checked", false),
];

/// The buttons a tab carries: close, pin and attention indicator, in
/// notebooks, libhandy and libadwaita.
/// Buttons in a tab other than its close button, which libcosmic draws bare.
const TAB_BUTTONS: &[&str] = &[
    "tabbar tab .tab-indicator",
    "tabbar tab button.image-button",
    "dnd tab button.image-button",
];


fn decorations() -> Decorations {
    Decorations::default_dark()
}

fn glass() -> Glass {
    Glass {
        window_opacity: 0.76,
        sidebar_opacity: 1.0,
        secondary_opacity: 1.0,
        opaque_when_maximized: true,
    }
}

#[test]
fn without_glass_no_surface_is_made_translucent() {
    for sheet in [gtk3(None, None), gtk4(None, None, false)] {
        assert!(!sheet.contains("alpha(@window_bg_color"));
        assert!(!sheet.contains("background-color: transparent;\n}"));
    }
}

#[test]
fn with_glass_the_window_background_is_tinted() {
    assert!(gtk3(Some(&glass()), None).contains("alpha(@window_bg_color, 0.76)"));
    assert!(gtk4(Some(&glass()), None, false).contains("alpha(@window_bg_color, 0.76)"));
}

#[test]
fn gtk3_tints_csd_decoration_and_ssd_window_separately() {
    let sheet = gtk3(Some(&glass()), None);
    assert!(sheet.contains("window.csd:not(.popup) decoration"));
    assert!(sheet.contains("dialog.csd:not(.popup) decoration"));
    assert!(sheet.contains("window.background.csd:not(.popup)"));
    assert!(sheet.contains("window.background:not(.csd):not(.popup)"));
    assert!(!sheet.contains("window.background:not(.popup),"));
}

#[test]
fn disabled_buttons_use_halved_background_alpha() {
    let theme = decorations();
    let disabled = theme
        .button_base
        .with_alpha(theme.button_base.opacity() * 0.5)
        .to_string();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains(&format!("background-color: {disabled};")));
    }
}

#[test]
fn popups_are_excluded_from_the_glass() {
    let sheet = gtk3(Some(&glass()), None);
    for rule in sheet.split('}') {
        if rule.contains("alpha(@window_bg_color") {
            assert!(rule.contains(":not(.popup)"));
        }
    }
}

#[test]
fn gtk3_fields_never_outgrow_adwaitas_height() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let sheet = gtk3(None, Some(&theme));
        let content = field_content(&theme, false);
        assert!(content + 2 * FIELD_BORDER <= ADWAITA_CONTROL_OUTER);
        assert_eq!(content + 2 * FIELD_BORDER, spacing.l.min(ADWAITA_CONTROL_OUTER));
        assert!(sheet.contains(&format!(
            "entry, spinbutton:not(.vertical) {{\n  min-height: {content}px;"
        )));
    }
}

#[test]
fn libreoffice_keeps_its_compact_toolbar_controls() {
    let sheet = gtk3(None, Some(&decorations()));
    let compact = sheet
        .split('}')
        .find(|rule| rule.contains("box#combobox.small-button *.combo"))
        .expect("LibreOffice's small-button rule restated above our borders");
    assert!(compact.contains("border-width: 0;"));
    assert!(compact.contains("min-height: 0;"));
    assert!(sheet.contains("box#combobox.novertpad *.combo"));
}

#[test]
fn gtk3_popovers_leave_their_tail_unpainted() {
    let sheet = gtk3(None, Some(&decorations()));
    let frame = sheet
        .split('}')
        .find(|rule| rule.contains("popover.background, .csd popover.background {"))
        .expect("a rule for the popover itself");
    assert!(frame.contains("background-color: transparent;"));
    assert!(frame.contains("border: none;"));
    assert!(sheet.contains("popover.background > * {"));
    assert!(
        !sheet.contains("popover.background:not(.osd)"),
        "an OSD popover would keep its tail"
    );
    let osd = sheet
        .split('}')
        .find(|rule| rule.contains("popover.background.osd > * {"))
        .expect("an OSD popover carries its colour on the content");
    assert!(osd.contains("background-color: rgba("));
}

#[test]
fn menus_have_no_padding_around_their_items() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(!sheet.contains("popover > arrow"));
        let menu = sheet
            .split('}')
            .find(|rule| {
                rule.contains("popover.menu > contents, popover.menu.background > contents")
                    || rule.contains("menu, .menu, .context-menu {")
            })
            .expect("a rule for the menu frame");
        // GTK 3 keeps 1px of padding for the border line its items would cover.
        assert!(menu.contains("padding: 0;") || menu.contains("padding: 1px;"), "{menu}");
    }
}

#[test]
fn gtk3_menus_keep_their_border_clear_of_items_and_run_items_edge_to_edge() {
    let theme = decorations();
    let sheet = gtk3(None, Some(&theme));
    let menu = sheet
        .split('}')
        .find(|rule| rule.contains("menu, .menu, .context-menu {"))
        .expect("the menu frame");
    assert!(menu.contains("padding: 1px;"), "{menu}");
    assert!(menu.contains("border: none;"), "{menu}");
    assert!(menu.contains(&format!("box-shadow: inset 0 0 0 1px {};", theme.bg_component_divider)), "{menu}");
    assert!(sheet.contains("popover.background.menu > stack > box {\n  margin: -10px;"));
    let mark = sheet
        .split('}')
        .find(|rule| rule.contains("popover modelbutton check, popover modelbutton radio {"))
        .expect("the menu mark");
    assert!(mark.contains("background-image: none;"), "the theme's filled check is cleared: {mark}");
}

#[test]
fn checked_headerbar_toggles_use_hover_not_pressed() {
    let theme = decorations();
    let hover = theme.hover.to_string();
    let pressed = theme.pressed.to_string();
    let sheet = gtk4(None, Some(&theme), false);
    let checked_rule = rule_with(&sheet, &format!("headerbar {PLAIN_ICON}:checked"), "")
        .expect("checked rule for headerbar icon buttons");
    assert!(checked_rule.contains(&hover));
    assert!(!checked_rule.contains(&pressed));
    let toggle_rule = rule_with(&sheet, &format!("headerbar {PLAIN_ICON}.toggle"), "")
        .expect("toggle radius rule for headerbar nav toggle");
    assert!(
        !toggle_rule.contains("background-color") && !toggle_rule.contains("color:"),
        "toggle rule must not reset colours and shadow :checked/:hover/:active/:backdrop"
    );
}

#[test]
fn headerbar_plain_icon_excludes_window_control_buttons() {
    assert!(PLAIN_ICON.contains(":not(.minimize)"));
    assert!(PLAIN_ICON.contains(":not(.maximize)"));
    assert!(PLAIN_ICON.contains(":not(.close)"));
}

#[test]
fn tabs_use_straight_linear_gradient_bars_instead_of_curved_inset_shadows() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains("background-size: 100% 4px;"));
        assert!(!sheet.contains("box-shadow: inset 0 -4px 0 0"));
    }
}

#[test]
fn gtk4_exports_libadwaita_root_custom_properties() {
    let theme = decorations();
    let sheet = gtk4(None, Some(&theme), false);
    assert!(sheet.contains(&format!("--accent-color: {};", theme.active_icon)));
    assert!(sheet.contains(&format!("--shade-color: {};", theme.shade)));
    assert!(sheet.contains("--active-toggle-bg-color:"));
}

#[test]
fn gtk3_paned_handles_render_as_1px_hairlines() {
    let sheet = gtk3(None, Some(&decorations()));
    assert!(sheet.contains("paned.horizontal > separator.wide"));
    assert!(sheet.contains("background-size: 1px 100%;"));
    assert!(sheet.contains("background-size: 100% 1px;"));
}

#[test]
fn every_corner_radius_is_inherited_from_cosmic() {
    let mut theme = decorations();
    theme.radii = crate::cosmic::Radii {
        xs: 3.0,
        s: 5.0,
        m: 7.0,
        l: 11.0,
        xl: 13.0,
    };
    let window = theme.radii.window();
    // libcosmic derives two values: the window corner (radius_s + 4) and the
    // toggler knob (radius_xl - its 2px margin). A radio is always a circle.
    let inherited = [0.0, 3.0, 5.0, 7.0, 11.0, 13.0, window, 13.0 - 2.0, 9999.0];
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        for declaration in sheet.split(';') {
            let Some((property, value)) = declaration.rsplit_once(':') else {
                continue;
            };
            if !property.trim_end().ends_with("radius") {
                continue;
            }
            for length in value.split_whitespace() {
                let px: f32 = length
                    .trim_end_matches("px")
                    .parse()
                    .unwrap_or_else(|_| panic!("unexpected radius {length}"));
                assert!(
                    inherited.contains(&px),
                    "{px}px in `{}` is not a COSMIC radius",
                    declaration.trim()
                );
            }
        }
    }
}

#[test]
fn square_cosmic_radii_propagate_to_buttons_osd_dialogs_switches_and_spinbuttons() {
    let mut square = decorations();
    square.radii = crate::cosmic::Radii {
        xs: 2.0,
        s: 2.0,
        m: 2.0,
        l: 2.0,
        xl: 2.0,
    };
    for sheet in [gtk3(None, Some(&square)), gtk4(None, Some(&square), false)] {
        assert!(sheet.contains("button.osd"));
        assert!(sheet.contains("button.circular"));
        assert!(sheet.contains("border-radius: 2px;"));
        assert!(sheet.contains("border-radius: 0px;"));
        assert!(!sheet.contains("border-radius: 160px;"));
        assert!(!sheet.contains("border-radius: 16px;"));
        assert!(!sheet.contains("border-radius: 32px;"));
        assert!(!sheet.contains("border-radius: 12px;"));
    }
    let gtk4_sheet = gtk4(None, Some(&square), false);
    assert!(gtk4_sheet.contains("row.spin spinbutton > button.up"));
    assert!(gtk4_sheet.contains("window.messagedialog.csd:not(.solid-csd)"));
    assert!(gtk4_sheet.contains("scrollbar > range > trough > slider"));
}

#[test]
fn libreoffice_gnome_disks_and_filechooser_are_covered_in_gtk3() {
    let sheet = gtk3(None, Some(&decorations()));
    assert!(sheet.contains("box#combobox"));
    assert!(sheet.contains("box#combobox > entry:focus + button.combo"));
    assert!(sheet.contains("window#gtk-combobox-popup-window"));
    assert!(sheet.contains("toolbutton > box > button"));
    assert!(sheet.contains(".gnome-disk-utility-grid"));
    assert!(sheet.contains("filechooser .path-bar button"));
}

#[test]
fn maximized_override_reaches_the_title_bar() {
    for sheet in [
        gtk3(Some(&glass()), None),
        gtk4(Some(&glass()), None, false),
    ] {
        assert!(sheet.contains(".maximized headerbar"));
        assert!(sheet.contains(".maximized .titlebar"));
    }
}

#[test]
fn pictures_stay_solid_so_the_desktop_does_not_show_through_them() {
    assert!(gtk4(Some(&glass()), None, false).contains("picture"));
    assert!(!gtk4(None, None, false).contains("picture"));
}

#[test]
fn text_views_stay_solid() {
    for sheet in [
        gtk3(Some(&glass()), None),
        gtk4(Some(&glass()), None, false),
    ] {
        assert!(sheet.contains("background-color: @view_bg_color;"));
    }
}

#[test]
fn a_gtk_that_speaks_the_protocol_is_asked_through_css() {
    let native = gtk4(Some(&glass()), None, true);
    assert!(native.contains("backdrop-filter: blur("));
    assert!(native.contains("backdrop-filter: none;"));
    assert!(!gtk4(Some(&glass()), None, false).contains("backdrop-filter"));
}

#[test]
fn no_glass_means_no_backdrop_filter() {
    assert!(!gtk4(None, None, true).contains("backdrop-filter"));
}

#[test]
fn headerbar_accent_icon_rules_never_target_filled_buttons() {
    let theme = decorations();
    let accent = theme.active_icon.to_string();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        for rule in sheet
            .split('}')
            .filter(|rule| rule.contains(&accent) && rule.contains("image-button"))
        {
            for filled in [
                ".suggested-action",
                ".destructive-action",
                ".opaque",
                ".raised",
            ] {
                assert!(rule.contains(&format!(":not({filled})")));
            }
        }
    }
}

#[test]
fn an_icon_button_in_the_title_bar_takes_the_accent() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains(&format!("headerbar {PLAIN_ICON},")));
    }
    assert!(gtk4(None, Some(&theme), false).contains(&format!("headerbar {PLAIN_ICON}.toggle,")));
}

#[test]
fn backdrop_window_controls_dim_only_their_icon_like_libcosmic() {
    for sheet in [gtk3(None, None), gtk4(None, None, false)] {
        assert!(sheet.contains("color: alpha(mix(@card_fg_color, @headerbar_bg_color, 0.5), 0.75);"));
        assert!(sheet.contains("color: alpha(mix(@card_fg_color, @headerbar_bg_color, 0.5), 0.80);"));
        assert!(!sheet.contains("opacity: 0.75;"), "opacity would fade the hover fill too");
    }
}

#[test]
fn a_window_control_is_an_icon_inside_the_cosmic_radius() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains("border-radius: 160px;"));
        assert!(sheet.contains("padding: 8px;"));
        assert!(sheet.contains("min-width: 16px;"));
    }
}

#[test]
fn the_title_bar_takes_its_height_from_the_density() {
    let sheet = gtk4(None, Some(&decorations()), false);
    assert!(sheet.contains("min-height: 47px;"));
    assert!(sheet.contains("padding: 7px 7px 8px 7px;"));
    assert!(sheet.contains("min-height: 48px;"));
    assert!(sheet.contains("padding: 8px 8px 8px 8px;"));
    assert!(sheet.contains("border-spacing: 8px;"));
}

#[test]
fn cosmic_widgets_emit_window_border_focus_ring_and_controls() {
    let theme = decorations();
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    assert!(gtk4_sheet.contains("border-radius: 12px;"));
    assert!(
        rule_with(&gtk4_sheet, "button:focus-visible", "outline-offset: -1px;").is_some(),
        "a GTK 4 outline grows its radius with its offset: the ring sits on the edge"
    );
    let switch = rule_with(&gtk4_sheet, "switch", "padding: 2px;").expect("the switch");
    assert!(switch.contains("min-width: 44px;") && switch.contains("min-height: 20px;"),
        "48x24 outside once the 2px padding is added");
    assert!(gtk4_sheet.contains("background-size: 100% 4px;"));
    assert!(gtk4_sheet.contains("border-radius: 32px;"));

    let gtk3_sheet = gtk3(None, Some(&theme));
    assert!(!gtk3_sheet.contains(":focus-visible"));
    assert!(!gtk3_sheet.contains(":focus-within"));
    assert!(gtk3_sheet.contains("outline-offset: 2px;"));
    assert!(gtk3_sheet.contains("border-radius: 12px;"));
}

#[test]
fn high_contrast_adds_borders_and_uses_accent_text_on_sliders() {
    let mut hc = decorations();
    hc.is_high_contrast = true;
    hc.active_icon = Rgba::new(0xFF, 0xFF, 0xFF, 0xFF);
    let sheet = gtk4(None, Some(&hc), false);
    assert!(sheet.contains(&format!("border: 1px solid {};", hc.button_border)));
    assert!(sheet.contains(&format!("border: 1px solid {};", hc.bg_component_border)));
    assert!(sheet.contains(&format!("background-color: {};", hc.active_icon)));
}

#[test]
fn palette_overrides_fix_accent_color_and_headerbar_border() {
    let theme = decorations();
    let overrides = palette_overrides(&theme);
    assert!(overrides.contains(&format!("@define-color accent_color {};", theme.active_icon)));
    assert!(overrides.contains(&format!(
        "@define-color headerbar_border_color {};",
        theme.bg_divider
    )));
}

fn tokens(sheet: &str) -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    for rest in sheet.split('@').skip(1) {
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() && name != "define" {
            found.insert(name);
        }
    }
    found
}

fn defined(palette: &str) -> std::collections::BTreeSet<String> {
    palette
        .lines()
        .filter_map(|line| line.strip_prefix("@define-color "))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

#[test]
fn the_marker_in_the_stylesheet_is_the_class_the_walk_adds() {
    assert_eq!(SIDEBAR_TITLEBAR, SIDEBAR_TITLEBAR_CLASS.to_str().unwrap());
}

#[test]
fn a_separator_that_only_marks_a_sidebar_is_left_alone() {
    let sheet = gtk3(Some(&glass()), Some(&decorations()));
    assert!(sheet.contains(".sidebar:not(separator)"));
    for rule in sheet.split('}') {
        if rule.contains("@sidebar_bg_color") {
            let selectors = rule.split_once('{').map_or("", |(s, _)| s);
            for selector in selectors.split(',') {
                if selector.contains(".sidebar") {
                    assert!(
                        selector.contains(":not(separator)"),
                        "{selector} paints a sidebar separator"
                    );
                }
            }
        }
    }
}

#[test]
fn the_title_bar_above_a_sidebar_follows_it_only_under_glass() {
    let marked = gtk3(Some(&glass()), Some(&decorations()));
    assert!(marked.contains(&format!("headerbar.{SIDEBAR_TITLEBAR}")));
    assert!(!gtk3(None, Some(&decorations())).contains(SIDEBAR_TITLEBAR));
}

#[test]
fn gtk4_leaves_the_title_bar_to_the_pane_it_sits_in() {
    let sheet = gtk4(Some(&glass()), Some(&decorations()), false);
    assert!(!sheet.contains(SIDEBAR_TITLEBAR));
    assert!(sheet.contains(".sidebar-pane list:not(.boxed-list):not(.content), .sidebar-pane listview.view"));
}

#[test]
fn a_nested_pane_keeps_the_secondary_container_colour() {
    let sheet = gtk4(Some(&glass()), None, false);
    let nested = sheet
        .split('}')
        .find(|rule| rule.contains(NESTED_PANE))
        .expect("the nested pane is given its own colour");
    assert!(nested.contains("alpha(@secondary_sidebar_bg_color"));
    assert!(!gtk4(None, None, false).contains("secondary_sidebar_bg_color"));
}

#[test]
fn nothing_inside_a_pane_paints_over_it() {
    let sheet = gtk4(Some(&glass()), None, false);
    for inner in [
        ".sidebar-pane .sidebar-pane",
        ".sidebar-pane .navigation-sidebar",
        "window.maximized .sidebar-pane .sidebar-pane",
        "window.maximized .sidebar-pane .navigation-sidebar",
        "window.maximized .sidebar-pane .sidebar",
        "window.fullscreen .sidebar-pane .sidebar-pane",
        "window.fullscreen .sidebar-pane .navigation-sidebar",
        "window.fullscreen .sidebar-pane .sidebar",
    ] {
        let rule = rule_with(&sheet, inner, "background-color: transparent;")
            .unwrap_or_else(|| panic!("{inner} must stay transparent"));
        assert!(rule.contains("background-color: transparent;"));
    }
}

#[test]
fn the_marked_title_bar_takes_exactly_what_the_sidebar_takes() {
    let tinted = format!("alpha(@sidebar_bg_color, {})", glass().sidebar_opacity);
    let sheet = gtk3(Some(&glass()), None);
    let marked = sheet
        .split('}')
        .find(|rule| rule.contains(SIDEBAR_TITLEBAR))
        .expect("the marked rule is emitted");
    assert!(marked.contains(&tinted));
}

#[test]
fn the_gtk3_reserve_defines_every_token_the_sheet_asks_for() {
    let mut asked = std::collections::BTreeSet::new();
    for glass_setting in [None, Some(glass())] {
        for theme in [None, Some(decorations())] {
            asked.extend(tokens(&gtk3(glass_setting.as_ref(), theme.as_ref())));
        }
    }
    assert_eq!(defined(GTK3_FALLBACK_PALETTE), asked);
}

#[test]
fn the_reserve_only_leans_on_colours_gtk3_defines_itself() {
    let leaned_on: std::collections::BTreeSet<String> = tokens(GTK3_FALLBACK_PALETTE)
        .difference(&defined(GTK3_FALLBACK_PALETTE))
        .cloned()
        .collect();
    assert_eq!(
        leaned_on,
        ["theme_base_color", "theme_bg_color", "theme_fg_color"]
            .into_iter()
            .map(str::to_string)
            .collect()
    );
}

#[test]
fn without_a_cosmic_theme_the_metrics_are_left_alone() {
    let sheet = gtk4(None, None, false);
    assert!(!sheet.contains("border-spacing"));
    assert!(!sheet.contains("headerbar > windowhandle > box"));
}

#[test]
fn base_button_uses_low_specificity_so_specialized_buttons_win() {
    let theme = decorations();
    let gtk3_sheet = gtk3(None, Some(&theme));
    let gtk4_sheet = gtk4(None, Some(&theme), false);

    for sheet in [&gtk3_sheet, &gtk4_sheet] {
        assert!(!sheet.contains("button:not(.flat):not(.titlebutton)"));
        for rule in sheet.split('}') {
            if rule.contains("stackswitcher.linked > button:first-child") {
                assert!(!rule.contains("background-color"));
                assert!(!rule.contains("background-image"));
            }
        }
        let base = sheet
            .find(&format!("background-color: {};", theme.button_base))
            .expect("base button rule");
        for specialized in [
            "button.flat,\n",
            "button.link {",
            "button.osd",
            "button.suggested-action:hover",
            "button.destructive-action:hover",
            "spinbutton > button",
            "stackswitcher.linked > button:checked",
        ] {
            let pos = sheet.rfind(specialized).expect(specialized);
            assert!(pos > base, "{specialized} must follow base button");
        }
    }
    // Column headers keep no fill in any state, like libcosmic's table header.
    for (sheet, hover) in [
        (&gtk3_sheet, "treeview.view header button:hover,"),
        (&gtk4_sheet, "columnview > header > button:hover,"),
    ] {
        let at = sheet.find(hover).expect(hover);
        let rule = &sheet[at..at + sheet[at..].find('}').unwrap()];
        assert!(rule.contains("background-color: transparent;"), "{rule}");
    }
}

#[test]
fn linked_horizontal_and_vertical_rules_collapse_seams_by_orientation() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains(".linked:not(.vertical) > button:first-child:not(:last-child)"));
        assert!(sheet.contains(".linked.vertical > button:first-child:not(:last-child)"));
        assert!(sheet.contains(".linked:not(.vertical) > entry:not(:first-child)"));
        assert!(sheet.contains(".linked.vertical > entry:not(:first-child)"));
        assert!(sheet.contains("border-left-width: 0px;"));
        assert!(sheet.contains("border-top-width: 0px;"));
        assert!(sheet.contains("border-right-width: 0px;"));
    }
}

#[test]
fn color_scale_uses_compact_slider_and_gtk3_views_use_solid_focus_ring() {
    let theme = decorations();
    let gtk3_sheet = gtk3(None, Some(&theme));
    let gtk4_sheet = gtk4(None, Some(&theme), false);

    assert!(gtk3_sheet.contains("scale.color slider {\n  min-width: 12px;"));
    assert!(gtk4_sheet.contains("scale.color > trough > slider {\n  min-width: 12px;"));
    assert!(gtk3_sheet.contains("treeview.view, iconview.view, list > row, flowbox > flowboxchild"));
    assert!(gtk3_sheet.contains("-gtk-outline-radius:"));
    assert!(!gtk4_sheet.contains("-gtk-outline-radius"));
}

#[test]
fn every_line_is_one_of_the_widths_libcosmic_draws() {
    let theme = decorations();
    let allowed = [HAIRLINE, FIELD_BORDER, ACTIVE_HINT, FOCUS_RING, FOCUS_GAP];
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        for declaration in sheet.split(';') {
            let declaration = declaration.rsplit('{').next().unwrap_or_default().trim();
            let Some((property, value)) = declaration.split_once(':') else {
                continue;
            };
            let is_line = (property.starts_with("border") && !property.contains("radius")
                && property != "border-spacing")
                || property.starts_with("outline-")
                || (property == "box-shadow" && value.contains("inset"));
            if !is_line || value.contains("transparent") {
                continue;
            }
            let drawn = value
                .split(',')
                .filter(|layer| property != "box-shadow" || layer.contains("inset"));
            for word in drawn.flat_map(str::split_whitespace) {
                let Some(number) = word.trim_start_matches('-').strip_suffix("px") else {
                    continue;
                };
                let width: u16 = number.parse().expect("a whole pixel width");
                assert!(
                    width == 0 || allowed.contains(&width),
                    "{width}px is not a COSMIC line width: {declaration}"
                );
            }
        }
    }
}

#[test]
fn only_the_open_tab_carries_a_hint() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        let tab = "notebook > header > tabs > tab";
        let closed = rule_with(&sheet, tab, "background-image: none;");
        assert!(closed.is_some(), "a closed tab draws no line");
        let hover = rule_with(&sheet, &format!("{tab}:hover:not(:checked)"), "")
            .expect("a hover rule for tabs");
        assert!(!hover.contains("background-image"));
        let open = rule_with(&sheet, &format!("{tab}:checked"), "linear-gradient")
            .expect("the open tab draws its hint");
        assert!(open.contains(&theme.active_icon.to_string()));
        assert!(open.contains(&format!("background-size: 100% {ACTIVE_HINT}px;")));
    }
}

#[test]
fn lines_the_base_theme_draws_take_the_cosmic_dividers() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        let region = sheet
            .split('}')
            .find(|rule| rule.contains("list > row, listview > row"))
            .expect("a rule recolouring list and table dividers");
        assert!(region.contains(&format!("border-color: {};", theme.bg_divider)));
        let popup = sheet
            .split('}')
            .find(|rule| rule.contains(".emoji-searchbar"))
            .expect("a rule for lines inside popups");
        assert!(popup.contains(&format!("border-color: {};", theme.bg_component_divider)));
    }
}

#[test]
fn popover_separators_follow_their_orientation_in_both_toolkits() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains(&format!(
            "popover separator.horizontal {{\n  margin: 0 8px;\n  min-height: {HAIRLINE}px;"
        )));
        assert!(sheet.contains("popover separator.vertical {\n  margin: 8px 0;"));
    }
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    assert!(gtk4_sheet.contains("paned.horizontal > separator.wide {"));
}

fn rule_with<'a>(sheet: &'a str, selector: &str, declaration: &str) -> Option<&'a str> {
    sheet.split('}').find(|rule| {
        let Some((selectors, body)) = rule.split_once('{') else {
            return false;
        };
        selectors.split(',').any(|found| found.trim() == selector) && body.contains(declaration)
    })
}

#[test]
fn every_kind_of_tab_is_drawn_the_same_way_in_both_toolkits() {
    let theme = decorations();
    for (sheet, kinds) in [
        (gtk4(None, Some(&theme), false), GTK4_TABS),
        (gtk3(None, Some(&theme)), GTK3_TABS),
    ] {
        for kind in kinds {
            let item = kind.item;
            let open = kind.open;
            let rest = "background-image: none;".to_string();
            let text = format!("color: {};", theme.bg_component_on);
            let hover = format!("background-color: {};", theme.neutral_5.with_alpha(0.30));
            let pressed = format!("background-color: {};", theme.neutral_5.with_alpha(0.25));
            let opened = format!("background-size: 100% {ACTIVE_HINT}px;");
            for (selector, declaration) in [
                (item.to_string(), rest.as_str()),
                (item.to_string(), text.as_str()),
                (format!("{item}:hover:not({open})"), hover.as_str()),
                (format!("{item}:active"), pressed.as_str()),
                (format!("{item}{open}"), opened.as_str()),
                (format!("{item}{open}"), "font-weight: 600;"),
                (format!("{item}{open}:hover"), hover.as_str()),
                (format!("{item}{open}:active"), pressed.as_str()),
            ] {
                assert!(
                    rule_with(&sheet, &selector, declaration).is_some(),
                    "{selector} lacks {declaration}"
                );
            }
            if kind.button {
                assert!(rule_with(&sheet, &format!("{item}.flat{open}"), &opened).is_some());
            }
        }
        for button in TAB_BUTTONS {
            let pressed = format!("background-color: {};", theme.pressed);
            assert!(rule_with(&sheet, &format!("{button}:active"), &pressed).is_some());
        }
    }
}

#[test]
fn a_tab_on_its_side_takes_the_vertical_tab_bar_radius() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        let radius = format!("border-radius: {}px;", theme.radii.m);
        assert!(rule_with(&sheet, "notebook > header.left > tabs > tab", &radius).is_some());
        assert!(rule_with(&sheet, "stackswitcher.vertical > button", &radius).is_some());
        assert!(rule_with(
            &sheet,
            "stackswitcher.vertical > button:checked",
            &format!("background-size: {ACTIVE_HINT}px 100%;")
        )
        .is_some());
    }
}

#[test]
fn linked_stack_switcher_tabs_keep_both_top_corners() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(rule_with(
            &sheet,
            "stackswitcher.linked:not(.vertical) > button:first-child:not(:last-child)",
            &format!("border-radius: {0}px {0}px 0px 0px;", theme.radii.s)
        )
        .is_some());
    }
}

#[test]
fn high_contrast_outlines_the_closed_tabs_only() {
    let mut theme = decorations();
    theme.is_high_contrast = true;
    let outline = format!(
        "box-shadow: inset 0 0 0 {HAIRLINE}px {};",
        theme.bg_component_border
    );
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(rule_with(&sheet, "notebook > header > tabs > tab", &outline).is_some());
        let open = "notebook > header > tabs > tab:checked";
        assert!(rule_with(&sheet, open, "box-shadow: none;").is_some());
    }
    let plain = gtk4(None, Some(&decorations()), false);
    assert!(!plain.contains(&outline));
}

#[test]
fn spin_buttons_look_the_same_in_every_orientation_and_toolkit() {
    let theme = decorations();
    let radius = format!("border-radius: {}px;", theme.radii.xl);
    let hover = format!("background-color: {};", theme.hover);
    let pressed = format!("background-color: {};", theme.pressed);
    // `AdwSpinRow` exists only in libadwaita (GTK 4); libhandy has no spin row.
    for (sheet, rows) in [(gtk3(None, Some(&theme)), false), (gtk4(None, Some(&theme), false), true)] {
        assert_eq!(sheet.contains("row.spin spinbutton"), rows);
        for button in [
            "spinbutton > button.up",
            "spinbutton > button.down",
            "spinbutton.vertical > button.up",
            "spinbutton.vertical > button.down",
            ".osd spinbutton > button.up",
            "row.spin spinbutton > button.down",
        ]
        .into_iter()
        .filter(|button| rows || !button.starts_with("row.spin"))
        {
            assert!(rule_with(&sheet, button, &radius).is_some(), "{button}");
            assert!(rule_with(&sheet, button, "background-color: transparent;").is_some());
            assert!(rule_with(&sheet, &format!("{button}:hover"), &hover).is_some());
            assert!(rule_with(&sheet, &format!("{button}:active"), &pressed).is_some());
        }
        for leftover in [
            "spinbutton.vertical button.up {",
            "spinbutton:not(.vertical) button,",
            "spinbutton:not(.vertical) > button.image-button",
            "spinbutton.vertical > button.image-button",
        ] {
            assert!(!sheet.contains(leftover), "{leftover} still shapes one orientation");
        }
    }
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    let row = rule_with(&gtk4_sheet, "row.spin spinbutton:focus-within", "outline: none;");
    assert!(row.is_some_and(|rule| rule.contains("border-color: transparent;")));
}

#[test]
fn every_button_family_has_five_states_from_its_cosmic_component() {
    let theme = decorations();
    let bg = |colour: Rgba| format!("background-color: {colour};");
    let text = |colour: Rgba| format!("color: {colour};");
    let half = |colour: Rgba| colour.with_alpha(colour.opacity() * 0.5);
    for (sheet, standard, suggested, destructive) in [
        (gtk3(None, Some(&theme)), "button", "button.suggested-action", "button.destructive-action"),
        (
            gtk4(None, Some(&theme), false),
            "button",
            "dialog.alert .response-area > button.suggested",
            "dialog.alert .response-area > button.destructive",
        ),
    ] {
        for (selector, declaration) in [
            (standard.to_string(), bg(theme.button_base)),
            (standard.to_string(), text(theme.button_on)),
            (format!("{standard}:hover"), bg(theme.button_hover)),
            (format!("{standard}:checked"), bg(theme.button_selected)),
            (format!("{standard}:checked:hover"), bg(theme.button_hover)),
            (format!("{standard}:active"), bg(theme.button_pressed)),
            (format!("{standard}:disabled"), bg(theme.button_disabled)),
            (format!("{standard}:disabled"), text(theme.button_on_disabled)),
            (suggested.to_string(), bg(theme.accent)),
            (format!("{suggested}:hover"), bg(theme.accent_hover)),
            (format!("{suggested}:active"), bg(theme.accent_pressed)),
            (format!("{suggested}:disabled"), bg(half(theme.accent))),
            (format!("{suggested}:disabled"), text(theme.accent_on_disabled)),
            (destructive.to_string(), bg(theme.destructive)),
            (format!("{destructive}:hover"), bg(theme.destructive_hover)),
            (format!("{destructive}:active"), bg(theme.destructive_pressed)),
            (format!("{destructive}:disabled"), text(theme.destructive_on_disabled)),
            ("button.flat:hover".into(), bg(theme.hover)),
            ("button.flat:active".into(), bg(theme.pressed)),
            ("button.flat:checked".into(), bg(theme.icon_selected)),
            ("button.flat:checked".into(), text(theme.active_icon)),
            ("button.flat:disabled".into(), text(theme.bg_on.with_alpha(0.5))),
            ("button.link:hover".into(), "background-color: transparent;".into()),
        ] {
            assert!(
                rule_with(&sheet, &selector, &declaration).is_some(),
                "{selector} lacks {declaration}"
            );
        }
    }
}

#[test]
fn gtk4_disabled_buttons_are_not_faded_twice() {
    let theme = decorations();
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    // `button:disabled` reaches every disabled button, flat ones included:
    // this provider outranks the theme whatever the specificity.
    for selector in ["button:disabled", "menubutton:disabled"] {
        assert!(rule_with(&gtk4_sheet, selector, "filter: none;").is_some(), "{selector}");
    }
    assert!(!gtk3(None, Some(&theme)).contains("filter:"));
}

#[test]
fn button_colours_are_never_mixed_by_this_library() {
    let theme = decorations();
    let mixed = theme.neutral_10.with_alpha(0.10).over(theme.accent).to_string();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        for rule in sheet.split('}').filter(|rule| rule.contains(&mixed)) {
            let selector = rule.split('{').next().unwrap_or_default().trim();
            assert!(
                selector.starts_with("switch"),
                "{selector}: a hover colour made up from neutral_10 (only the toggler does that)"
            );
        }
    }
}

#[test]
fn combo_buttons_are_libcosmic_dropdowns_in_both_toolkits() {
    let theme = decorations();
    let colours = |state: &str| {
        format!("combobox > box > button.combo:only-child:not(.suggested-action):not(.destructive-action){state}")
    };
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        for (selector, declaration) in [
            (colours(""), "background-color: transparent;".to_string()),
            (colours(""), format!("color: {};", theme.bg_on)),
            (colours(""), "border-color: transparent;".to_string()),
            (colours(":hover"), format!("background-color: {};", theme.bg_base)),
            (colours(":checked"), "background-color: transparent;".to_string()),
            (colours(":disabled"), format!("color: {};", theme.bg_on.with_alpha(0.5))),
            (
                "combobox > box > button.combo:only-child".to_string(),
                format!("border-radius: {}px;", theme.radii.m),
            ),
        ] {
            assert!(
                rule_with(&sheet, &selector, &declaration).is_some(),
                "{selector} lacks {declaration}"
            );
        }
        assert!(sheet.contains("box#combobox > button.combo:only-child"));
    }
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    assert!(
        rule_with(
            &gtk4_sheet,
            "dropdown > button.toggle:not(.suggested-action):not(.destructive-action):hover",
            &format!("background-color: {};", theme.bg_base),
        )
        .is_some()
    );
    let selected = rule_with(
        &gtk4_sheet,
        "dropdown > popover listview > row:selected",
        &format!("color: {};", theme.active_icon),
    )
    .expect("selected dropdown row");
    assert!(selected.contains("font-weight: 600;"), "libcosmic draws it semibold");
}

#[test]
fn combo_with_an_entry_keeps_the_field_look() {
    let theme = decorations();
    let gtk3_sheet = gtk3(None, Some(&theme));
    assert!(
        rule_with(
            &gtk3_sheet,
            "combobox button.combo",
            &format!("background-color: {};", theme.small_widget)
        )
        .is_some()
    );
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    assert!(
        rule_with(
            &gtk4_sheet,
            "combobox > box.linked > entry + button.combo",
            &format!("background-color: {};", theme.small_widget)
        )
        .is_some()
    );
    for sheet in [gtk3_sheet, gtk4_sheet] {
        for rule in sheet.split('}') {
            let selectors = rule.split_once('{').map_or("", |(selectors, _)| selectors);
            for selector in selectors.split(',') {
                assert!(
                    !(selector.contains("entry") && selector.contains("button.combo:only-child")),
                    "{selector}"
                );
            }
        }
    }
}

#[test]
fn high_contrast_outlines_the_dropdown_with_a_hairline() {
    let mut theme = decorations();
    theme.is_high_contrast = true;
    let outline = format!("box-shadow: inset 0 0 0 {HAIRLINE}px {};", theme.bg_component_border);
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(
            rule_with(
                &sheet,
                "combobox > box > button.combo:only-child:not(.suggested-action):not(.destructive-action)",
                &outline
            )
            .is_some()
        );
    }
}

#[test]
fn text_fields_follow_libcosmic_text_input_in_both_toolkits() {
    let theme = decorations();
    let divider = format!("border-color: {};", theme.bg_component_divider);
    let border = format!("border: {FIELD_BORDER}px solid {};", theme.bg_component_divider);
    let gtk3_sheet = gtk3(None, Some(&theme));
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    for sheet in [&gtk3_sheet, &gtk4_sheet] {
        assert!(rule_with(sheet, "entry", &border).is_some());
        assert!(rule_with(sheet, "entry", &format!("border-radius: {}px;", theme.radii.s)).is_some());
        assert!(rule_with(sheet, "entry:hover", &format!("border-color: {};", theme.accent)).is_some());
        assert!(rule_with(sheet, "entry:disabled", &divider).is_some(), "disabled is drawn as at rest");
        assert!(
            rule_with(
                sheet,
                "entry:disabled",
                &format!("color: {};", theme.bg_on.with_alpha(0.5).over(theme.bg_component_base.with_alpha(1.0)))
            )
            .is_some(),
            "text blended with component.base at 0.5, opaque"
        );
        assert!(rule_with(sheet, "entry.search", &format!("border-radius: {}px;", theme.radii.xl)).is_some());
        assert!(!sheet.contains(&format!("border-color: {};\n  background-image: none;\n}}", theme.bg_divider)));
    }
    assert!(rule_with(&gtk4_sheet, "entry:disabled", "filter: none;").is_some());
    // §20.1: a GTK 4 outline grows its radius with its offset, so the ring is
    // the field's own border, with the theme's radius.
    let focused = rule_with(&gtk4_sheet, "entry:focus-within", &format!("border-color: {};", theme.accent))
        .expect("focused field");
    assert!(focused.contains("outline: none;"), "{focused}");
    assert!(!gtk4_sheet.contains(&format!("outline-offset: {FOCUS_GAP}px;")));
    assert!(rule_with(&gtk4_sheet, "entry.error", &format!("border-color: {};", theme.destructive)).is_some());
    assert!(rule_with(&gtk3_sheet, "entry:focus", &format!("border-color: {};", theme.accent)).is_some());
    assert!(rule_with(&gtk3_sheet, "entry.error", &format!("border-color: {};", theme.destructive)).is_some());
    let underline = format!("border-bottom: {FIELD_BORDER}px solid {};", theme.accent);
    assert!(rule_with(&gtk3_sheet, "entry progress", &underline).is_some());
    assert!(rule_with(&gtk4_sheet, "entry > progress > trough > progress", &underline).is_some());
}

#[test]
fn a_disabled_combo_with_an_entry_keeps_one_border_colour() {
    let theme = decorations();
    let divider = format!("border-color: {};", theme.bg_component_divider);
    let border = format!("border: {FIELD_BORDER}px solid {};", theme.bg_component_divider);
    assert!(rule_with(&gtk3(None, Some(&theme)), "combobox button.combo:disabled", &divider).is_some());
    assert!(
        rule_with(
            &gtk4(None, Some(&theme), false),
            "combobox > box.linked > entry + button.combo:disabled",
            &border
        )
        .is_some()
    );
}

#[test]
fn checks_and_radios_follow_libcosmic_in_both_toolkits() {
    let theme = decorations();
    let half = |colour: Rgba| colour.with_alpha(colour.opacity() * 0.5);
    let lift = |under: Rgba| theme.neutral_0.with_alpha(0.1).over(under);
    let bg = |colour: Rgba| format!("background-color: {colour};");
    for (sheet, check, radio) in [
        (gtk3(None, Some(&theme)), "checkbutton check", "radiobutton radio"),
        (gtk4(None, Some(&theme), false), "check", "radio"),
    ] {
        for (selector, declaration) in [
            (check.to_string(), bg(theme.small_widget)),
            (check.to_string(), format!("border: {HAIRLINE}px solid {};", theme.neutral_8)),
            (check.to_string(), format!("border-radius: {}px;", theme.radii.xs)),
            (radio.to_string(), "border-radius: 9999px;".to_string()),
            (format!("{check}:hover"), bg(lift(theme.small_widget))),
            (format!("{radio}:hover"), bg(lift(theme.small_widget))),
            (format!("{check}:checked"), bg(theme.accent)),
            (format!("{check}:checked"), format!("color: {};", theme.accent_state_on)),
            (format!("{check}:indeterminate"), bg(theme.accent)),
            (format!("{radio}:checked"), format!("color: {};", theme.accent_state_on)),
            (format!("{check}:checked:hover"), bg(theme.accent_state_hover)),
            (format!("{radio}:checked:hover"), bg(lift(theme.accent))),
            (format!("{check}:disabled"), bg(half(theme.small_widget))),
            (format!("{radio}:disabled"), format!("border-color: {};", half(theme.neutral_8))),
            (format!("{check}:checked:disabled"), bg(half(theme.accent))),
            (format!("{check}:checked:disabled"), format!("color: {};", theme.accent_state_on)),
        ] {
            assert!(
                rule_with(&sheet, &selector, &declaration).is_some(),
                "{selector} lacks {declaration}"
            );
        }
    }
    let gtk3_sheet = gtk3(None, Some(&theme));
    assert!(rule_with(&gtk3_sheet, "treeview.view check:checked", &bg(theme.accent)).is_some());
    assert_eq!(TOGGLE_MARK + 2 * TOGGLE_PADDING + 2 * HAIRLINE, 16);
    for (sheet, check) in [(&gtk3_sheet, "checkbutton check"), (&gtk4(None, Some(&theme), false), "check")] {
        assert!(rule_with(sheet, check, &format!("min-width: {TOGGLE_MARK}px;")).is_some());
        assert!(rule_with(sheet, check, &format!("padding: {TOGGLE_PADDING}px;")).is_some());
    }
    assert!(!gtk3_sheet.lines().any(|line| line.starts_with("check:hover")));
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    assert!(rule_with(&gtk4_sheet, "radio:disabled", "filter: none;").is_some());
    assert!(rule_with(&gtk4_sheet, "popover.menu check:checked:hover", "background: none;").is_some());
}

#[test]
fn controls_take_their_size_from_the_cosmic_spacing_scale() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        for (sheet, gtk4) in [(gtk3(None, Some(&theme)), false), (gtk4(None, Some(&theme), false), true)] {
            let control = control_height(&theme, gtk4);
            for (selector, declaration) in [
                ("button.text-button", format!("min-height: {}px;", control - 2 * HAIRLINE)),
                ("button.text-button", format!("padding: 0 {}px;", spacing.s - HAIRLINE)),
                ("button.image-button", format!("padding: {}px;", spacing.xxs - HAIRLINE)),
                ("entry", format!("padding-left: {}px;", spacing.xxs - FIELD_BORDER)),
                ("tooltip", format!("padding: {}px;", spacing.xxs)),
                (
                    "entry, spinbutton:not(.vertical)",
                    format!("min-height: {}px;", control - 2 * FIELD_BORDER),
                ),
            ] {
                assert!(
                    sheet.contains(&format!("{selector} {{\n  {declaration}"))
                        || rule_with(&sheet, selector, &declaration).is_some(),
                    "{selector} lacks {declaration} ({spacing:?})"
                );
            }
            let (check, radio) = if gtk4 {
                ("checkbutton > check:dir(ltr)", "checkbutton > radio:dir(ltr)")
            } else {
                ("checkbutton check:dir(ltr)", "radiobutton radio:dir(ltr)")
            };
            assert!(rule_with(&sheet, check, &format!("margin: 0 {}px 0 0;", spacing.xxs)).is_some());
            assert!(rule_with(&sheet, radio, &format!("margin: 0 {}px 0 0;", spacing.xs)).is_some());
            assert!(sheet.contains(&format!("margin: 0 8px;\n  min-height: {HAIRLINE}px;")),
                "libcosmic's light divider is padded by a fixed 8px");
        }
        assert_eq!(control_height(&theme, true), spacing.l);
    }
}

#[test]
fn search_entries_are_as_tall_as_every_other_field() {
    for sheet in [gtk3(None, Some(&decorations())), gtk4(None, Some(&decorations()), false)] {
        let search = rule_with(&sheet, "entry.search", "border-radius").expect("search rule");
        assert!(!search.contains("min-height"));
    }
}

fn placeholders(css: &str) -> Vec<&str> {
    css.split("${")
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
        .collect()
}

fn every_variant() -> Vec<(&'static Toolkit, Option<Glass>, Option<Decorations>, bool)> {
    let mut themes = vec![None, Some(Decorations::default_dark())];
    let mut light = Decorations::default_light();
    light.is_high_contrast = true;
    themes.push(Some(light));
    let mut glasses = vec![None, Some(glass())];
    glasses.push(Some(Glass {
        opaque_when_maximized: false,
        ..glass()
    }));
    let mut variants = Vec::new();
    for toolkit in [&GTK3, &GTK4] {
        for theme in &themes {
            for glass in &glasses {
                for blur in [false, true] {
                    variants.push((toolkit, *glass, theme.clone(), blur));
                }
            }
        }
    }
    variants
}

#[test]
fn every_name_a_stylesheet_asks_for_has_a_value() {
    for (toolkit, glass, theme, blur) in every_variant() {
        let values = values_for(toolkit, glass.as_ref(), theme.as_ref(), blur);
        for sheet in sheets(toolkit, glass.as_ref(), theme.as_ref()) {
            for name in placeholders(sheet.css) {
                assert!(values.get(name).is_some(), "{} asks for ${{{name}}}", sheet.path);
            }
        }
        let css = stylesheet(toolkit, glass.as_ref(), theme.as_ref(), blur);
        assert!(!css.contains("${"), "a placeholder reached GTK");
        assert!(!css.contains("/*"), "a comment reached GTK");
    }
}

#[test]
fn every_value_is_asked_for_by_some_stylesheet() {
    let theme = decorations();
    let mut asked: Vec<&str> = Vec::new();
    let mut defined = Vec::new();
    for toolkit in [&GTK3, &GTK4] {
        let values = values_for(toolkit, Some(&glass()), Some(&theme), true);
        defined.extend(values.entries().iter().map(|(name, _)| *name));
        let mut files: Vec<&Sheet> = vec![toolkit.glass, toolkit.glass_maximized];
        files.extend(toolkit.components);
        files.extend([toolkit.headerbar, toolkit.headerbar_size]);
        asked.extend(files.iter().flat_map(|sheet| placeholders(sheet.css)));
    }
    for name in defined {
        assert!(asked.contains(&name), "nothing asks for ${{{name}}}");
    }
}

#[test]
fn every_file_in_css_reaches_the_stylesheet() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("css");
    let mut listed: Vec<&str> = vec![
        ACCENT.path,
        LIBREOFFICE_TOOLBAR.path,
        "gtk3/fallback-palette.css",
    ];
    for toolkit in [&GTK3, &GTK4] {
        listed.extend([
            toolkit.glass.path,
            toolkit.glass_maximized.path,
            toolkit.headerbar.path,
            toolkit.headerbar_size.path,
        ]);
        listed.extend(toolkit.components.iter().map(|sheet| sheet.path));
    }
    for dir in ["common", "gtk3", "gtk4"] {
        for entry in std::fs::read_dir(root.join(dir)).expect("the css folder") {
            let name = entry.expect("a file").file_name();
            let path = format!("{dir}/{}", name.to_string_lossy());
            assert!(listed.contains(&path.as_str()), "css/{path} is never loaded");
        }
    }
}

fn position(toolkit: &Toolkit, path: &str) -> usize {
    toolkit
        .components
        .iter()
        .position(|sheet| sheet.path == path)
        .unwrap_or_else(|| panic!("{path} is not a component"))
}

#[test]
fn libreoffice_shrinks_our_sizes_and_yields_to_the_libcosmic_controls() {
    let lo = position(&GTK3, "gtk3/libreoffice.css");
    assert_eq!(lo, position(&GTK3, "gtk3/sizes.css") + 1);
    for later in ["gtk3/tabs.css", "gtk3/spinbutton.css", "gtk3/dropdown.css"] {
        assert!(position(&GTK3, later) > lo, "{later} must follow libreoffice.css");
    }
    assert!(GTK4.components.iter().all(|sheet| !sheet.path.contains("libreoffice")));
}

#[test]
fn sizes_follow_the_colours_and_precede_the_libcosmic_controls() {
    for (toolkit, dir) in [(&GTK3, "gtk3"), (&GTK4, "gtk4")] {
        let sizes = position(toolkit, &format!("{dir}/sizes.css"));
        for earlier in ["corners", "button", "entry", "combobox"] {
            assert!(position(toolkit, &format!("{dir}/{earlier}.css")) < sizes);
        }
        for later in ["tabs", "spinbutton", "dropdown"] {
            assert!(position(toolkit, &format!("{dir}/{later}.css")) > sizes);
        }
    }
}

#[test]
fn gtk3_names_no_dropdown_widget_it_does_not_have() {
    for sheet in GTK3.components.iter().filter(|sheet| sheet.path.starts_with("gtk3/")) {
        assert!(!sheet.css.contains("dropdown >"), "{} names GTK 4's dropdown", sheet.path);
    }
}

#[test]
fn every_component_file_says_what_it_draws() {
    for toolkit in [&GTK3, &GTK4] {
        for sheet in toolkit.components {
            assert!(sheet.css.starts_with("/* "), "{} has no heading", sheet.path);
        }
    }
}

#[test]
fn header_and_glass_values_stay_in_their_own_files() {
    let owners: [(&[&str], &str); 2] = [
        (
            &[
                "header_height",
                "header_padding",
                "header_maximized_height",
                "header_maximized_padding",
            ],
            "headerbar-size.css",
        ),
        (
            &["window", "sidebar", "secondary", "backdrop", "no_backdrop"],
            "glass",
        ),
    ];
    for toolkit in [&GTK3, &GTK4] {
        let mut files: Vec<&Sheet> = vec![toolkit.glass, toolkit.glass_maximized];
        files.extend(toolkit.components);
        files.extend([toolkit.headerbar, toolkit.headerbar_size]);
        for sheet in files {
            for name in placeholders(sheet.css) {
                for (names, owner) in owners {
                    assert!(
                        !names.contains(&name) || sheet.path.contains(owner),
                        "{} asks for ${{{name}}}, which belongs to {owner}",
                        sheet.path
                    );
                }
            }
        }
    }
}

#[test]
fn no_rule_repeats_what_its_own_shorthand_set() {
    for toolkit in [&GTK3, &GTK4] {
        let css = stylesheet(toolkit, None, Some(&decorations()), false);
        for rule in css.split('}') {
            let Some((selector, body)) = rule.split_once('{') else {
                continue;
            };
            let declared = |property: &str| {
                body.split(';')
                    .any(|declaration| declaration.trim().starts_with(&format!("{property}:")))
            };
            let selector = selector.trim();
            if declared("border") {
                assert!(!declared("border-image"), "{selector}: `border` already resets border-image");
            }
            if body.contains("background: none") {
                for property in ["background-color", "background-image"] {
                    assert!(!declared(property), "{selector}: `background: none` already sets {property}");
                }
            }
        }
    }
}

#[test]
fn menus_take_their_colours_from_the_background_component() {
    let theme = decorations();
    let hover = format!("background-color: {};", theme.bg_component_hover);
    let accel = format!(
        "color: {};",
        theme.bg_component_on.with_alpha(theme.bg_component_on.opacity() * 0.75)
    );
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    assert!(rule_with(&gtk4_sheet, "popover.menu modelbutton:hover", &hover).is_some());
    assert!(rule_with(&gtk4_sheet, "menubar > item:selected", &hover).is_some());
    assert!(rule_with(&gtk4_sheet, "popover.menu accelerator", &accel).is_some());
    let gtk3_sheet = gtk3(None, Some(&theme));
    assert!(rule_with(&gtk3_sheet, "popover modelbutton:hover", &hover).is_some());
    assert!(rule_with(&gtk3_sheet, "menubar > menuitem:hover", &hover).is_some());
    assert!(rule_with(&gtk3_sheet, "menu menuitem accelerator", &accel).is_some());
    for sheet in [&gtk3_sheet, &gtk4_sheet] {
        assert!(rule_with(sheet, "popover separator", &format!("background-color: {};", theme.bg_divider)).is_some());
    }
}

#[test]
fn calendar_days_are_the_buttons_libcosmic_draws_them_with() {
    let theme = decorations();
    let sheet = gtk4(None, Some(&theme), false);
    for (selector, declaration) in [
        ("calendar > grid > label.day-number", format!("color: {};", theme.active_icon)),
        ("calendar > grid > label.day-number.today", format!("background-color: {};", theme.button_base)),
        ("calendar > grid > label.day-number:selected", format!("background-color: {};", theme.accent)),
        ("calendar > grid > label.day-number:selected", format!("color: {};", theme.accent_on)),
    ] {
        assert!(rule_with(&sheet, selector, &declaration).is_some(), "{selector} lacks {declaration}");
    }
    let gtk3_sheet = gtk3(None, Some(&theme));
    assert!(rule_with(&gtk3_sheet, "calendar:selected", &format!("background-color: {};", theme.accent)).is_some());
    for css in [&sheet, &gtk3_sheet] {
        for rule in css.split('}').filter(|rule| rule.trim_start().starts_with("calendar")) {
            assert!(!rule.contains("font-weight"), "no calendar day is bold in libcosmic: {rule}");
        }
    }
}

#[test]
fn osd_surfaces_use_the_opaque_libcosmic_overlay_colour() {
    let theme = decorations();
    let surface = format!("background-color: {};", theme.neutral_2);
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(sheet.contains(&surface));
        assert!(!sheet.contains(&theme.neutral_2.with_alpha(0.85).to_string()));
        assert!(sheet.contains(&theme.hover.over(theme.neutral_2).to_string()));
    }
}

#[test]
fn high_contrast_tracks_follow_libcosmic_slider_and_progress_bar() {
    let border = |theme: &Decorations| format!("border: 1px solid {};", theme.bg_component_border);
    let mut dark = Decorations::default_dark();
    dark.is_high_contrast = true;
    let mut light = Decorations::default_light();
    light.is_high_contrast = true;
    for (theme, outlined, trough) in [
        (&dark, false, dark.neutral_6),
        (&light, true, light.neutral_4),
    ] {
        let sheet = gtk4(None, Some(theme), false);
        let rule = rule_with(&sheet, "progressbar > trough", "min-height: 4px;").expect("trough");
        assert!(rule.contains(&format!("background-color: {trough};")), "{rule}");
        assert_eq!(rule.contains(&border(theme)), outlined, "{rule}");
        let slider = rule_with(&sheet, "scale > trough", "min-height: 4px;").expect("slider");
        assert_eq!(slider.contains(&border(theme)), outlined, "{slider}");
    }
    let normal = Decorations::default_dark();
    let sheet = gtk4(None, Some(&normal), false);
    let rule = rule_with(&sheet, "progressbar > trough", "min-height: 4px;").expect("trough");
    assert!(rule.contains(&format!("background-color: {};", normal.bg_divider)), "{rule}");
}

#[test]
fn gtk3_focus_rings_follow_the_radius_of_their_button() {
    // GTK 3 does not round the focus outline with the border: libcosmic draws
    // the ring with the control's own radius, so each button radius carries
    // the same outline radius.
    let sheet = gtk3(None, Some(&decorations()));
    let mut checked = 0;
    for rule in sheet.split('}') {
        let Some((selectors, body)) = rule.split_once('{') else {
            continue;
        };
        let focusable = selectors.split(',').any(|s| {
            let last = s.split_whitespace().last().unwrap_or("");
            last.starts_with("button") || last.starts_with("switch")
        });
        let radius = body.lines().find_map(|l| l.trim().strip_prefix("border-radius:"));
        if let (true, Some(radius)) = (focusable, radius) {
            let ring = format!("-gtk-outline-radius:{radius}");
            assert!(body.contains(&ring), "{selectors}: {body}");
            checked += 1;
        }
    }
    assert!(checked > 10, "only {checked} button radii found");
    let focus = rule_with(&sheet, "button:focus", "outline-width: 1px;").expect("focus rule");
    assert!(!focus.contains("-gtk-outline-radius"), "{focus}");
}

#[test]
fn window_controls_keep_their_size_in_every_state() {
    // libadwaita's window controls are `button.image-button`. If the rule that
    // zeroes their padding at rest loses to `button.image-button` (0,1,1),
    // they measure 46px at rest and 32px under the pointer, and the title bar
    // shifts on hover.
    for sheet in [
        gtk4(None, Some(&decorations()), false),
        gtk4(Some(&glass()), Some(&decorations()), false),
        gtk4(None, None, false),
    ] {
        let rule = rule_with(&sheet, "windowcontrols > button.image-button", "padding: 0;")
            .expect("rest rule for window controls");
        for state in ["windowcontrols > button:hover", "windowcontrols > button:active"] {
            assert!(rule.contains(state), "{state} must share the rest rule");
        }
        assert!(rule.contains("min-width: 32px;") && rule.contains("min-height: 32px;"));
    }
}

#[test]
fn inactive_tabs_and_switcher_items_are_normal_weight_like_libcosmic() {
    // libcosmic draws the inactive items of a tab bar or segmented control in
    // the normal weight and only the active one semibold. libadwaita's buttons
    // are bold, so without this the inactive switcher items outweighed the
    // active one.
    let theme = decorations();
    for (sheet, items) in [
        (gtk4(None, Some(&theme), false), &["viewswitcher button", "stackswitcher > button", "toggle-group.flat > toggle", "tabbar tab"][..]),
        (gtk3(None, Some(&theme)), &["notebook > header > tabs > tab"][..]),
    ] {
        for item in items {
            assert!(rule_with(&sheet, item, "font-weight: normal;").is_some(), "{item}");
        }
    }
}

#[test]
fn state_colours_change_at_once_like_libcosmic() {
    // libcosmic animates no colour change on hover, press or selection; the
    // switch is the one control it animates, so it keeps the theme's.
    let theme = decorations();
    for (sheet, nodes) in [
        (gtk4(None, Some(&theme), false), &["button", "toggle-group > toggle", "row", "entry", "check", "scrollbar > range > trough"][..]),
        (gtk3(None, Some(&theme)), &["button", "row", "entry", "check", "radio", "scrollbar slider"][..]),
    ] {
        for node in nodes {
            assert!(rule_with(&sheet, node, "transition: none;").is_some(), "{node}");
        }
        assert!(rule_with(&sheet, "switch", "transition: none;").is_none());
    }
}

#[test]
fn scroll_bars_keep_their_size_under_the_pointer() {
    // An overlay indicator is narrower until hovered in both themes; libcosmic's
    // bar is one size in every state.
    let theme = decorations();
    let gtk4 = gtk4(None, Some(&theme), false);
    assert!(rule_with(&gtk4, "scrollbar.vertical > range > trough", "margin-left: 8px;").is_some());
    assert!(rule_with(&gtk4, "scrollbar.horizontal > range > trough", "margin-top: 8px;").is_some());
    let gtk3 = gtk3(None, Some(&theme));
    let thumb = rule_with(&gtk3, "scrollbar slider", "min-width: 8px;").expect("thumb");
    assert!(thumb.contains("margin: -1px;") && thumb.contains("border: 4px solid transparent;"), "{thumb}");
}

#[test]
fn disabled_headerbar_icon_buttons_dim_instead_of_keeping_accent() {
    let theme = decorations();
    let dimmed = format!("color: {};", theme.bg_on.with_alpha(0.50));
    let fallback = "color: alpha(@headerbar_fg_color, 0.5);";
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(
            rule_with(&sheet, &format!("headerbar {PLAIN_ICON}:disabled"), &dimmed).is_some(),
            "disabled headerbar icon buttons must dim with the COSMIC theme"
        );
    }
    for sheet in [gtk3(None, None), gtk4(None, None, false)] {
        assert!(
            rule_with(&sheet, &format!("headerbar {PLAIN_ICON}:disabled"), fallback).is_some(),
            "disabled headerbar icon buttons must dim without a COSMIC theme"
        );
    }
}

#[test]
fn marked_scales_keep_hover_active_and_disabled_in_gtk4() {
    let sheet = gtk4(None, Some(&decorations()), false);
    assert!(!sheet.contains(".marks-before.marks-after > trough > slider"));
    assert!(rule_with(&sheet, "scale > trough > slider:hover", "border-color:").is_some());
    assert!(rule_with(&sheet, "scale:disabled > trough > slider", "background-color:").is_some());
}

#[test]
fn vertical_stack_switcher_active_bar_follows_the_horizontal_checked_rule() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        let horizontal = sheet
            .find("stackswitcher.linked > button:checked,")
            .expect("horizontal linked stackswitcher rule");
        let vertical = sheet
            .find("stackswitcher.linked.vertical > button:checked,")
            .expect("vertical linked stackswitcher rule");
        assert!(
            vertical > horizontal,
            "vertical stackswitcher 4px 100% bar must come after the horizontal 100% 4px rule"
        );
    }
}

#[test]
fn zero_spacing_never_underflows_control_metrics() {
    let mut theme = decorations();
    theme.spacing = Spacing {
        xxxs: 0,
        xxs: 0,
        xs: 0,
        s: 0,
        m: 0,
        l: 0,
    };
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(!sheet.contains("6553"), "u16 underflow leaked into CSS");
        assert!(rule_with(&sheet, "button.text-button", "min-height: 0px;").is_some());
    }
}

#[test]
fn link_buttons_keep_square_radius_zero_like_libcosmic() {
    let theme = decorations();
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        assert!(rule_with(&sheet, "button.link", "border-radius: 0px;").is_some());
    }
    assert!(
        rule_with(&gtk3(None, Some(&theme)), "button.link", "-gtk-outline-radius: 0px;").is_some()
    );
}

#[test]
fn sidebar_rows_match_libcosmic_navbar_on_hover_and_press() {
    let theme = decorations();
    let accent = format!("color: {};", theme.active_icon);
    let pressed = format!("background-color: {};", theme.neutral_5.with_alpha(0.25));
    for (sheet, row) in [
        (gtk3(None, Some(&theme)), ".sidebar row"),
        (gtk4(None, Some(&theme), false), ".navigation-sidebar > row"),
    ] {
        assert!(rule_with(&sheet, &format!("{row}:hover"), &accent).is_some());
        assert!(rule_with(&sheet, &format!("{row}:active"), &accent).is_some());
        assert!(rule_with(&sheet, &format!("{row}:selected:active"), &pressed).is_some());
    }
}

#[test]
fn gtk3_tiled_windows_on_any_edge_drop_corner_radius() {
    let sheet = gtk3(None, Some(&decorations()));
    for edge in ["tiled-top", "tiled-bottom", "tiled-left", "tiled-right"] {
        assert!(
            rule_with(
                &sheet,
                &format!("window.csd:not(.popup).{edge} decoration"),
                "border-radius: 0px;"
            )
            .is_some(),
            "{edge} must drop corner radius"
        );
    }
}

#[test]
fn disabled_segmented_toggles_dim_in_gtk4() {
    let theme = decorations();
    let dimmed = format!(
        "color: {};",
        theme
            .bg_component_on
            .with_alpha(theme.bg_component_on.opacity() * 0.5)
    );
    assert!(
        rule_with(
            &gtk4(None, Some(&theme), false),
            "toggle-group:not(.flat) > toggle:disabled",
            &dimmed
        )
        .is_some()
    );
}

#[test]
fn menu_bars_share_the_title_bar_background() {
    let theme = decorations();
    let frosted = glass();
    for sheet in [
        gtk3(Some(&frosted), Some(&theme)),
        gtk4(Some(&frosted), Some(&theme), false),
    ] {
        assert!(rule_with(&sheet, "menubar", "background: none;").is_some());
        assert!(rule_with(&sheet, "menubar:backdrop", "background: none;").is_some());
        assert!(rule_with(&sheet, "menubar", "box-shadow: none;").is_some());
        assert!(rule_with(&sheet, "menubar", "border: none;").is_some());
        assert!(
            rule_with(&sheet, "menubar", "background-color: @window_bg_color;").is_none(),
            "a frosted window's menu bar must not paint an opaque strip under the title bar"
        );
        assert!(
            rule_with(&sheet, "menubar", "box-shadow: inset 0 -1px").is_none(),
            "libcosmic draws no bottom line under a menu bar"
        );
        assert!(sheet.contains(".maximized menubar"));
        assert!(sheet.contains(".fullscreen menubar"));
    }
}

#[test]
fn chrome_bars_and_containers_draw_no_unwanted_borders_like_libcosmic() {
    let theme = decorations();
    let gtk3_sheet = gtk3(None, Some(&theme));
    let gtk4_sheet = gtk4(None, Some(&theme), false);

    // Chrome bars, frames, calendars, scrollbars, notebook headers, cards and
    // boxed lists carry no outer border or drop shadow in libcosmic.
    for sheet in [&gtk3_sheet, &gtk4_sheet] {
        for sel in [
            "headerbar",
            "menubar",
            "actionbar > revealer > box",
            "searchbar > revealer > box",
            "infobar > revealer > box",
            ".inline-toolbar",
            "notebook > header",
            ".frame",
            "calendar",
            "list.boxed-list",
            ".card",
        ] {
            assert!(
                rule_with(sheet, sel, "border: none;").is_some(),
                "{sel} must drop its border like libcosmic"
            );
        }
        assert!(rule_with(sheet, "list.boxed-list", "box-shadow: none;").is_some());
        assert!(rule_with(sheet, ".card", "box-shadow: none;").is_some());
    }
    for sel in ["toolbar", "statusbar", ".sidebar:not(separator)", "scrollbar.top", "calendar.header"] {
        assert!(
            rule_with(&gtk3_sheet, sel, "border: none;").is_some(),
            "GTK 3 {sel} must drop its border"
        );
    }
    assert!(rule_with(&gtk4_sheet, "tabbar .box", "box-shadow: none;").is_some());
    assert!(rule_with(&gtk4_sheet, "undershoot.top", "box-shadow: none;").is_some());
    assert!(rule_with(&gtk4_sheet, "calendar > header", "border: none;").is_some());

    // GTK 4 sidebar borders follow libcosmic `ContextDrawer`: transparent
    // normally, `primary.divider` in high contrast.
    assert!(gtk4_sheet.contains("--headerbar-border-color: transparent;"));
    assert!(gtk4_sheet.contains("--sidebar-border-color: transparent;"));
    assert!(gtk4_sheet.contains("--secondary-sidebar-border-color: transparent;"));

    let mut hc = decorations();
    hc.is_high_contrast = true;
    let gtk4_hc = gtk4(None, Some(&hc), false);
    assert!(gtk4_hc.contains(&format!("--sidebar-border-color: {};", hc.primary_divider)));
    assert!(gtk4_hc.contains(&format!(
        "--secondary-sidebar-border-color: {};",
        hc.primary_divider
    )));

    // Tiled windows drop corner radius while keeping the 1px window border.
    assert!(
        rule_with(
            &gtk4_sheet,
            "window.csd:not(.maximized):not(.fullscreen)",
            &format!("box-shadow: inset 0 0 0 1px {};", theme.bg_divider)
        )
        .is_some()
    );
    assert!(
        rule_with(
            &gtk3_sheet,
            "window.csd:not(.popup):not(.maximized):not(.fullscreen) decoration",
            &format!("border: 1px solid {};", theme.bg_divider)
        )
        .is_some()
    );
}

#[test]
fn libreoffice_toolbar_gets_divider_lines_above_and_below_only_for_libreoffice() {
    let theme = decorations();
    let general = gtk3(None, Some(&theme));
    assert!(
        !general.contains("toolbar.toolbar"),
        "non-LibreOffice GTK 3 apps must not receive the LibreOffice toolbar lines"
    );
    let lo = libreoffice_toolbar(&theme);
    let divider = theme.bg_divider;
    let rule = rule_with(
        &lo,
        "toolbar.toolbar",
        &format!("linear-gradient({divider}, {divider})"),
    )
    .expect("LibreOffice's toolbar area is outlined in the divider colour");
    assert!(rule.contains("background-size: 100% 1px, 100% 1px;"), "1px, full width");
    assert!(rule.contains("background-position: left top, left bottom;"), "above and below");
    for colour in [theme.accent, theme.active_icon] {
        assert!(!rule.contains(&colour.to_string()), "the lines never use the accent");
    }
}

#[test]
fn dialog_windows_leave_their_shadow_to_the_compositor_and_sheets_keep_libcosmics() {
    let theme = decorations();
    let shadow = format!("0 4px 16px {}", theme.shade);
    let gtk4_sheet = gtk4(None, Some(&theme), false);
    let gtk3_sheet = gtk3(None, Some(&theme));

    for toplevel in ["window.dialog:not(.maximized)", "window.messagedialog.csd:not(.solid-csd)"] {
        let rule = rule_with(&gtk4_sheet, toplevel, "box-shadow:")
            .expect("a GTK 4 dialog window keeps its 1px border");
        assert!(!rule.contains(&shadow), "{toplevel} must not draw an outer shadow");
    }
    assert!(
        rule_with(&gtk4_sheet, "floating-sheet > sheet", &shadow).is_some(),
        "libadwaita's in-window dialogs are libcosmic's Container::Dialog and keep its shadow"
    );
    assert!(
        rule_with(&gtk4_sheet, "window.csd.tiled", "border-radius: 0px;").is_some()
            && !gtk4_sheet.contains("window.dialog:not(.maximized) {\n  border-radius"),
        "a tiled GTK 4 dialog drops its corners like any tiled window"
    );

    let floating = rule_with(
        &gtk3_sheet,
        "dialog.csd:not(.popup):not(.maximized) decoration",
        "box-shadow: none;",
    )
    .expect("a GTK 3 dialog window draws no outer shadow");
    assert!(floating.contains(&format!("border: 1px solid {};", theme.primary_divider)));
    assert!(!gtk3_sheet.contains(&shadow), "no GTK 3 surface draws the dialog shadow itself");
    assert!(
        rule_with(&gtk3_sheet, "dialog.csd:not(.popup).tiled decoration", "border-radius: 0px;")
            .is_some(),
        "a tiled GTK 3 dialog drops its corners"
    );
}

#[test]
fn every_tab_has_the_same_size_wherever_it_sits() {
    for (name, spacing) in [
        ("standard", Spacing::STANDARD),
        ("compact", Spacing::COMPACT),
        ("spacious", Spacing::SPACIOUS),
    ] {
        let mut theme = decorations();
        theme.spacing = spacing;
        for (gtk4_toolkit, sheet) in [(false, gtk3(None, Some(&theme))), (true, gtk4(None, Some(&theme), false))] {
            // Notebook tabs, libadwaita tabs and stack switcher buttons share
            // one rule: 32px tall, 76px wide at least, no gap.
            let tab = sheet
                .split('}')
                .find(|rule| {
                    rule.contains("notebook > header > tabs > tab, tabbar tab,")
                        && rule.contains("stackswitcher > button, stackswitcher > button.text-button {")
                })
                .unwrap_or_else(|| panic!("{name}: one rule for every tab"));
            assert!(tab.contains("min-height: 32px;"), "{name}: {tab}");
            let min_width = 76 - 2 * spacing.s;
            assert!(tab.contains(&format!("min-width: {min_width}px;")), "{name}: 76px wide at least");
            assert!(tab.contains(&format!("padding: 0 {}px;", spacing.s)), "{name}: space_s at the sides");
            assert!(tab.contains("margin: 0;"), "{name}: no gap between tabs");
            if gtk4_toolkit {
                assert!(rule_with(&sheet, "tabbar tabbox", "min-height: 32px;").is_some());
                assert!(rule_with(&sheet, "viewswitcher button.toggle", "min-height: 32px;").is_some());
                assert!(rule_with(&sheet, "viewswitcher", "border-spacing: 0;").is_some());
            }
        }
    }
}

#[test]
fn text_classes_follow_libcosmic_typography() {
    // libcosmic `widget/text.rs`: (class, size px, line height px, weight).
    const STEPS: [(&str, f64, f64, u16); 8] = [
        (".title-1", 35.0, 52.0, 600),
        (".title-2", 29.0, 43.0, 600),
        (".title-3", 24.0, 36.0, 700),
        (".title-4", 20.0, 30.0, 700),
        (".heading", 14.0, 21.0, 700),
        (".body", 14.0, 21.0, 400),
        (".caption-heading", 12.0, 17.0, 600),
        (".caption", 12.0, 17.0, 400),
    ];
    const BODY: f64 = 14.0;
    let theme = decorations();
    for (gtk4_toolkit, sheet) in [(false, gtk3(None, Some(&theme))), (true, gtk4(None, Some(&theme), false))] {
        for (class, size, line, weight) in STEPS {
            let rule = rule_with(&sheet, class, &format!("font-weight: {weight};"))
                .unwrap_or_else(|| panic!("{class} has libcosmic's weight {weight}"));
            let percent = rule
                .split("font-size: ")
                .nth(1)
                .and_then(|rest| rest.split('%').next())
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or_else(|| panic!("{class} sizes itself relative to the body"));
            assert!((percent / 100.0 * BODY - size).abs() < 0.01, "{class}: {size}px");
            let has_line = rule.contains("line-height");
            assert_eq!(has_line, gtk4_toolkit, "{class}: line-height only where GTK has it");
            if gtk4_toolkit {
                let em = rule
                    .split("line-height: ")
                    .nth(1)
                    .and_then(|rest| rest.split("em").next())
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or_else(|| panic!("{class}: line height in em, Pango multiplies a bare number"));
                assert!((em * size - line).abs() < 0.05, "{class}: {line}px tall");
            }
        }
    }
}

#[test]
fn toasts_are_padded_and_spaced_like_libcosmic_toaster() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let sheet = gtk4(None, Some(&theme), false);
        let padding = format!(
            "padding: {}px {}px {}px {}px;",
            spacing.xxs, spacing.s, spacing.xxs, spacing.m
        );
        let toast = rule_with(&sheet, "toast", &padding)
            .expect("toaster pads [space_xxs, space_s, space_xxs, space_m]");
        assert!(toast.contains(&format!("border-spacing: {}px;", spacing.xxs)));
        let gap = spacing.s - spacing.xxs;
        assert!(
            rule_with(&sheet, "toast > widget", &format!("margin: 0 {gap}px 0 0;")).is_some(),
            "the message ends space_s before the buttons"
        );
        assert!(rule_with(&sheet, "toast > widget > label.heading", "font-weight: 400;").is_some());
        assert!(
            rule_with(&sheet, "toast > button.text-button", &format!("color: {};", theme.active_icon))
                .is_some(),
            "the action is a text button in accent_text"
        );
    }
}

#[test]
fn alert_dialogs_are_spaced_like_libcosmic_dialog() {
    let theme = decorations();
    let space = theme.spacing;
    let sheet = gtk4(None, Some(&theme), false);
    let message = rule_with(&sheet, "dialog.alert .message-area", &format!("padding-top: {}px;", space.m))
        .expect("space_m above the title");
    assert!(message.contains(&format!("border-spacing: {}px;", space.xxs)), "space_xxs title to body");
    assert!(rule_with(&sheet, "dialog.alert.short .message-area", &format!("padding-top: {}px;", space.m)).is_some());
    assert!(rule_with(
        &sheet,
        "dialog.alert .message-area.has-heading.has-body",
        &format!("border-spacing: {}px;", space.xxs)
    )
    .is_some());
    assert!(rule_with(&sheet, "dialog.alert .message-area > .body", &format!("padding-left: {}px;", space.m)).is_some());
    assert!(rule_with(
        &sheet,
        "dialog.alert .response-area",
        &format!("padding: {}px {}px {}px {}px;", space.l, space.m, space.m, space.m)
    )
    .is_some(), "space_l above the buttons, space_m around them");
    assert!(
        rule_with(&sheet, "dialog.alert .message-area > .heading-bin > label.title-2", "font-size: 171.429%;")
            .is_some(),
        "the title is title3"
    );
}

#[test]
fn libadwaita_rows_are_list_column_items_holding_a_settings_item() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let sheet = gtk4(None, Some(&theme), false);
        let header = rule_with(&sheet, "row > box.header", &format!("margin-left: {}px;", spacing.m))
            .expect("list_column pads items space_m at the sides");
        assert!(header.contains(&format!("margin-right: {}px;", spacing.m)));
        assert!(header.contains("min-height: 48px;"));
        assert!(header.contains(&format!("border-spacing: {}px;", spacing.xs)), "space_xs before the control");
        let title = rule_with(&sheet, "row > box.header > box.title", &format!("margin-top: {}px;", spacing.xxs))
            .expect("space_xxs above and below the text");
        assert!(title.contains("border-spacing: 2px;"), "settings::item puts the description 2px below");
        assert!(rule_with(&sheet, "row.entry > box.header > .editable-area", "padding: 0;").is_some());
    }
}

#[test]
fn navigation_sidebars_are_spaced_like_libcosmic_nav_bar() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let sheet = gtk4(None, Some(&theme), false);
        let (xxs, s) = (spacing.xxs, spacing.s);
        assert!(rule_with(&sheet, ".navigation-sidebar", &format!("padding: {xxs}px {xxs}px 0 {xxs}px;")).is_some());
        let row = rule_with(&sheet, ".navigation-sidebar > row", &format!("margin: 0 0 {xxs}px 0;"))
            .expect("space_xxs between items");
        assert!(row.contains(&format!("padding: 0 {s}px;")), "space_s at the sides of an item");
        assert!(rule_with(&sheet, "sidebar .navigation-sidebar > row", "padding: 0;").is_some());
        let inner = rule_with(&sheet, "sidebar .navigation-sidebar > row > box", &format!("padding: 0 {s}px;"))
            .expect("AdwSidebar pads its inner box");
        assert!(inner.contains(&format!("border-spacing: {xxs}px;")));
        assert!(rule_with(
            &sheet,
            "placessidebar .navigation-sidebar > row image.sidebar-icon:dir(ltr)",
            &format!("padding-right: {xxs}px;")
        )
        .is_some());
    }
}

#[test]
fn settings_lists_are_sections_of_list_column_items() {
    let sheet = gtk4(None, Some(&decorations()), false);
    assert!(
        rule_with(&sheet, "list.boxed-list > row", "padding: 0;").is_some(),
        "a list_column item is its 48px content, without libadwaita's 2px"
    );
    assert!(rule_with(&sheet, "preferencesgroup > box", "border-spacing: 8px;").is_some());
    assert!(rule_with(&sheet, "preferencesgroup > box > box.header:not(.single-line)", "margin-bottom: 0;").is_some());
}

#[test]
fn gtk3_sidebars_are_spaced_like_libcosmic_nav_bar() {
    let theme = decorations();
    let (xxs, s) = (theme.spacing.xxs, theme.spacing.s);
    let sheet = gtk3(None, Some(&theme));
    let around = format!("padding: {xxs}px {xxs}px 0 {xxs}px;");
    assert!(rule_with(&sheet, ".navigation-sidebar", &around).is_some());
    assert!(rule_with(&sheet, "placessidebar list", &around).is_some(), "GTK 3's places list has no .navigation-sidebar");
    assert!(rule_with(&sheet, ".navigation-sidebar > row", &format!("padding: 0 {s}px;")).is_some());
    assert!(rule_with(&sheet, "placessidebar list > row", &format!("margin: 0 0 {xxs}px 0;")).is_some());
    assert!(rule_with(&sheet, "placessidebar row > revealer", &format!("padding: 0 {s}px;")).is_some());
    assert!(rule_with(&sheet, "placessidebar row image.sidebar-icon:dir(ltr)", &format!("padding-right: {xxs}px;")).is_some());
}

#[test]
fn warning_info_bars_are_libcosmic_warning_banners() {
    let mut theme = decorations();
    theme.warning = Rgba::new(0x12, 0x34, 0x56, 0xFF);
    theme.warning_on = Rgba::new(0x65, 0x43, 0x21, 0xFF);
    for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
        let banner = rule_with(&sheet, "infobar.warning > revealer > box", &format!("background-color: {};", theme.warning))
            .expect("the banner is warning.base");
        assert!(banner.contains(&format!("color: {};", theme.warning_on)));
        assert!(banner.contains("border-radius: 0px;") && banner.contains("padding: 10px;"));
        assert!(rule_with(&sheet, "infobar.warning > revealer > box label", &format!("color: {};", theme.warning_on)).is_some());
        assert!(rule_with(
            &sheet,
            "infobar.warning > revealer > box button:not(.suggested-action):not(.destructive-action)",
            &format!("color: {};", theme.warning_on)
        )
        .is_some(), "buttons take the banner colour like libcosmic's close button");
    }
}

#[test]
fn gtk4_calendar_days_are_libcosmic_44px_buttons() {
    let sheet = gtk4(None, Some(&decorations()), false);
    assert!(rule_with(&sheet, "calendar > grid", "padding: 0 12px 8px 12px;").is_some());
    let name = rule_with(&sheet, "calendar > grid > label.day-name", "font-size: 85.714%;")
        .expect("weekday names are caption");
    assert!(name.contains("margin: 0;"));
    let day = rule_with(&sheet, "calendar > grid > label.day-number", "min-height: 44px;")
        .expect("days are 44px buttons");
    assert!(day.contains("min-width: 44px;") && day.contains("margin: 0;") && day.contains("padding: 0;"));
}

#[test]
fn fields_are_padded_from_their_outer_edge_like_libcosmic() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let side = spacing.xxs - 2;
        let g3 = gtk3(None, Some(&theme));
        let g4 = gtk4(None, Some(&theme), false);
        for sheet in [&g3, &g4] {
            assert!(
                rule_with(sheet, "entry", &format!("padding-left: {side}px;")).is_some(),
                "space_xxs from the outer edge, less the 2px border"
            );
        }
        assert!(rule_with(&g4, "dropdown > button.toggle", &format!("padding: 0 {side}px;")).is_some());
        assert!(rule_with(&g4, "spinbutton:not(.vertical) > text", &format!("padding: 0 {side}px;")).is_some());
        assert!(rule_with(&g3, "combobox button.combo", &format!("padding: 0 {side}px;")).is_some());
        assert!(rule_with(&g4, "entry.search:dir(ltr)", &format!("padding-left: {}px;", side + 8)).is_some());
        assert!(rule_with(&g4, "entry.search", "border-spacing: 8px;").is_some());
        assert!(rule_with(&g4, "entry.search > image:first-child:dir(ltr)", "margin-right: 8px;").is_some());
        let icon = rule_with(&g3, "entry image.left", "margin-left: 8px;").expect("GTK 3 leading icon");
        assert!(icon.contains("margin-right: 16px;"));
        let icon = rule_with(&g3, "entry image.right", "margin-left: 16px;").expect("GTK 3 trailing icon");
        assert!(icon.contains("margin-right: 8px;"));
        assert!(rule_with(&g4, "entry.password:dir(ltr)", &format!("padding-right: {}px;", side + 8)).is_some());
        assert!(rule_with(&g4, "entry.password", "border-spacing: 8px;").is_some());
        assert!(rule_with(&g4, "entry.search > image:last-child:dir(ltr)", "margin-left: 8px;").is_some());
    }
}

#[test]
fn headerbar_regions_are_spaced_like_libcosmic_header_bar() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let sheet = gtk4(None, Some(&theme), false);
        assert!(rule_with(&sheet, "headerbar > windowhandle > box > box.start", &format!("border-spacing: {}px;", spacing.xxxs)).is_some());
        assert!(rule_with(&sheet, "headerbar > windowhandle > box > box.end", &format!("border-spacing: {}px;", spacing.xxs)).is_some());
        assert!(rule_with(&sheet, "headerbar > windowhandle > box > widget > box.start", "border-spacing: 0;").is_some());
        assert!(
            rule_with(
                &sheet,
                "headerbar > windowhandle > box > widget > box.end",
                &format!("border-spacing: {}px;", spacing.xxs.saturating_sub(6))
            )
            .is_some(),
            "AdwHeaderBar's 6px in code plus CSS make space_xxs"
        );
    }
}

#[test]
fn split_buttons_and_button_content_follow_libcosmic_buttons() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let sheet = gtk4(None, Some(&theme), false);
        let control = control_height(&theme, true);
        let both = rule_with(&sheet, "splitbutton > button", &format!("min-height: {}px;", control - 2 * HAIRLINE))
            .expect("both halves are as tall as a text button");
        assert!(both.contains("padding-top: 0;") && both.contains("padding-bottom: 0;"));
        assert!(rule_with(&sheet, "splitbutton > menubutton > button", "padding-top: 0;").is_some());
        assert!(rule_with(
            &sheet,
            "splitbutton.text-button > button",
            &format!("padding-left: {}px;", spacing.s - HAIRLINE)
        )
        .is_some());
        let icon = rule_with(
            &sheet,
            "splitbutton.image-button > button",
            &format!("padding-left: {}px;", spacing.xxs - HAIRLINE),
        )
        .expect("an icon split button is an icon button");
        assert!(icon.contains("min-width: 16px;"), "not libadwaita's 24");
        assert!(rule_with(&sheet, "buttoncontent > box", &format!("border-spacing: {}px;", spacing.xxxs)).is_some());
        assert!(rule_with(&sheet, "buttoncontent > box > label", "padding: 0;").is_some());
        assert!(rule_with(&sheet, "splitbutton.image-text-button > button > box", &format!("border-spacing: {}px;", spacing.xxxs)).is_some());
    }
}

#[test]
fn dropdowns_keep_libcosmics_gap_between_text_and_arrow() {
    let theme = decorations();
    let g4 = gtk4(None, Some(&theme), false);
    assert!(rule_with(&g4, "dropdown > button > box", "border-spacing: 4px;").is_some());
    assert!(rule_with(&g4, "combobox > box > button.combo > box", "border-spacing: 4px;").is_some());
    let g3 = gtk3(None, Some(&theme));
    assert!(rule_with(&g3, "combobox button.combo arrow:dir(ltr)", "margin-left: 4px;").is_some());
    assert!(rule_with(&g3, "combobox button.combo arrow:dir(rtl)", "margin-right: 4px;").is_some());
}

#[test]
fn gtk3_visited_links_keep_accent_text() {
    let theme = decorations();
    let sheet = gtk3(None, Some(&theme));
    assert!(
        rule_with(&sheet, "*:visited", &format!("color: {};", theme.active_icon)).is_some(),
        "libcosmic links have no visited state"
    );
}

#[test]
fn slider_handles_sit_on_a_4px_rail_and_marks_are_background_on() {
    let theme = decorations();
    let g4 = gtk4(None, Some(&theme), false);
    let handle = rule_with(&g4, "scale:not(.color) > trough > slider", "margin: -11px;")
        .expect("-(26 - 4) / 2 keeps the rail at 4px");
    assert!(handle.contains("transform: none;"), "libcosmic has no pointer handle");
    assert!(rule_with(&g4, "scale > marks", &format!("color: {};", theme.bg_on)).is_some());
    let g3 = gtk3(None, Some(&theme));
    assert!(rule_with(&g3, "scale:not(.color) slider", "margin: -11px;").is_some());
    assert!(rule_with(&g3, "scale marks", &format!("color: {};", theme.bg_on)).is_some());
}

#[test]
fn gtk3_level_bars_are_as_thin_as_libcosmic_progress_bars() {
    let theme = decorations();
    let g3 = gtk3(None, Some(&theme));
    let block = rule_with(&g3, "levelbar block", "min-height: 4px;").expect("empty blocks too");
    assert!(block.contains("min-width: 4px;"));
}

#[test]
fn checked_menu_items_show_libcosmics_object_select_mark() {
    let theme = decorations();
    let icon = "-gtk-icon-source: -gtk-icontheme(\"object-select-symbolic\");";
    let g4 = gtk4(None, Some(&theme), false);
    for sel in ["popover.menu check:checked", "popover.menu radio:checked"] {
        assert!(rule_with(&g4, sel, icon).is_some(), "{sel}");
    }
    let size = rule_with(&g4, "popover.menu check", "-gtk-icon-size: 16px;").expect("16px mark");
    assert!(size.contains("padding: 0;"));
    assert!(rule_with(&g4, "popover.menu check.left", &format!("margin-right: {}px;", theme.spacing.xxs)).is_some());
    let g3 = gtk3(None, Some(&theme));
    for sel in ["menu menuitem check:checked", "menu menuitem radio:checked", "popover modelbutton radio:checked"] {
        assert!(rule_with(&g3, sel, icon).is_some(), "{sel}");
    }
    assert!(rule_with(&g3, "menuitem check:dir(ltr)", &format!("margin-right: {}px;", theme.spacing.xxs)).is_some());
    assert!(rule_with(&g3, "popover modelbutton check:dir(ltr)", "margin-right").is_none(), "the mark sits after the text");
}

#[test]
fn menu_folders_end_with_libcosmics_pan_end_arrow() {
    let theme = decorations();
    let g4 = gtk4(None, Some(&theme), false);
    assert!(rule_with(&g4, "popover.menu modelbutton arrow", "opacity: 1;").is_some(), "not libadwaita's 30%");
    let arrow = rule_with(&g4, "popover.menu modelbutton arrow.right", "-gtk-icon-source: -gtk-icontheme(\"pan-end-symbolic\");")
        .expect("libcosmic folder arrow");
    assert!(arrow.contains("margin-right: 0;"));
    assert!(rule_with(&g4, "popover.menu check.right", &format!("margin-left: {}px;", theme.spacing.xxs)).is_some());
}

#[test]
fn placeholders_are_libcosmics_opaque_blend_in_both_toolkits() {
    let theme = decorations();
    let expected = theme.bg_on.with_alpha(0.70).over(theme.small_widget.with_alpha(1.0));
    let g4 = gtk4(None, Some(&theme), false);
    let rule = rule_with(&g4, "entry > text > placeholder", &format!("color: {expected};")).expect("opaque blend");
    assert!(rule.contains("opacity: 1;"));
    let g3 = gtk3(None, Some(&theme));
    assert!(g3.contains(&format!("@define-color placeholder_text_color {expected};")));
}

#[test]
fn tab_close_buttons_are_libcosmics_bare_icon_8px_from_the_edge() {
    for spacing in [Spacing::COMPACT, Spacing::STANDARD, Spacing::SPACIOUS] {
        let mut theme = decorations();
        theme.spacing = spacing;
        let margin = 8 - i32::from(spacing.s);
        for sheet in [gtk3(None, Some(&theme)), gtk4(None, Some(&theme), false)] {
            assert!(rule_with(&sheet, "tabbar tab button.image-button", "padding: 0;").is_some());
            assert!(rule_with(
                &sheet,
                "tabbar tab button.tab-close-button:dir(ltr)",
                &format!("margin-right: {margin}px;")
            )
            .is_some());
            assert!(rule_with(
                &sheet,
                "notebook tab button.image-button:dir(rtl)",
                &format!("margin-left: {margin}px;")
            )
            .is_some());
            for selector in [
                "notebook > header > tabs > tab button.flat:hover",
                "notebook > header > tabs > tab button:active",
                "tabbar tab button.image-button.tab-close-button:hover",
                "tabbar tab button.image-button.tab-close-button:active",
            ] {
                let rule = rule_with(&sheet, selector, "background-color: transparent;").expect(selector);
                assert!(rule.contains("color: inherit;"), "{selector} takes the tab's text colour");
            }
        }
    }
}

#[test]
fn spin_row_buttons_are_libcosmic_icon_buttons() {
    let theme = decorations();
    let sheet = gtk4(None, Some(&theme), false);
    let rule = rule_with(&sheet, "row.spin spinbutton > button.up", &format!("padding: {}px;", theme.spacing.xxs))
        .expect("16px icon + space_xxs = 32");
    assert!(rule.contains("margin: 0;"), "libadwaita's 10px margin makes the row 56px");
}

#[test]
fn expander_rows_are_list_column_items_too() {
    let sheet = gtk4(None, Some(&decorations()), false);
    for selector in ["row.expander list > row.header", "row.expander list.nested > row"] {
        assert!(rule_with(&sheet, selector, "padding: 0;").is_some(), "{selector}");
    }
}

#[test]
fn selections_and_selected_table_rows_take_accent_on_not_the_buttons_text() {
    // §7 and §15: selected text and table rows are `accent.base` with
    // `accent.on`; `accent_button.on` is the suggested button's own text.
    let theme = Decorations::default_light();
    assert_ne!(theme.accent_on, theme.accent_state_on);
    let state_on = format!("color: {};", theme.accent_state_on);
    let button_on = format!("color: {};", theme.accent_on);
    for (sheet, rows) in [
        (gtk4(None, Some(&theme), false), "columnview > listview > row:selected"),
        (gtk3(None, Some(&theme)), "treeview.view:selected"),
    ] {
        let at = sheet.find("\nselection {").expect("selection rule");
        let selection = &sheet[at..at + sheet[at..].find('}').unwrap()];
        assert!(selection.contains(&state_on), "{selection}");
        assert!(!selection.contains(&button_on));
        assert!(rule_with(&sheet, rows, &state_on).is_some(), "{rows}");
    }
}

#[test]
fn pane_handles_draw_libcosmics_pane_grid_split_lines() {
    let theme = decorations();
    let g4 = gtk4(None, Some(&theme), false);
    assert!(
        rule_with(&g4, "paned > separator", "box-shadow: none;").is_some(),
        "libadwaita's inset lines would flank ours"
    );
    for (state, colour) in [(":hover", theme.accent_state_hover), (":active", theme.accent)] {
        assert!(
            rule_with(&g4, &format!("paned > separator{state}"), &format!("background-color: {colour};"))
                .is_some(),
            "{state}"
        );
        assert!(
            rule_with(
                &g4,
                &format!("paned.horizontal > separator.wide{state}"),
                "background-size: 2px 100%;"
            )
            .is_some(),
            "{state}: libcosmic draws the split 2px wide"
        );
    }
    let g3 = gtk3(None, Some(&theme));
    assert!(rule_with(
        &g3,
        "paned > separator:selected",
        &format!("linear-gradient({0}, {0})", theme.accent)
    )
    .is_some());
    assert!(
        !g3.contains("paned > separator:hover"),
        "GTK 3 never marks a pane handle under the pointer"
    );
}

#[test]
fn spinners_take_the_fill_of_libcosmics_circular_progress() {
    for (theme, fill) in [
        (decorations(), decorations().accent),
        (
            Decorations {
                is_high_contrast: true,
                active_icon: Rgba::new(1, 2, 3, 255),
                ..decorations()
            },
            Rgba::new(1, 2, 3, 255),
        ),
    ] {
        let fill = format!("color: {fill};");
        let g4 = gtk4(None, Some(&theme), false);
        assert!(rule_with(&g4, "image.spinner", &fill).is_some());
        assert!(rule_with(&g4, "button image.spinner", "color: inherit;").is_some());
        let g3 = gtk3(None, Some(&theme));
        assert!(rule_with(&g3, "spinner", &fill).is_some());
        assert!(rule_with(&g3, "button spinner", "color: inherit;").is_some());
    }
}

#[test]
fn nodes_the_themes_round_on_their_own_take_cosmic_radii() {
    let mut theme = decorations();
    theme.radii.s = 3.0;
    theme.radii.m = 5.0;
    theme.radii.xl = 7.0;
    let g4 = gtk4(None, Some(&theme), false);
    assert!(
        rule_with(&g4, "tabbar tabbox > tabboxchild", "border-radius: 3px 3px 0px 0px;").is_some(),
        "libadwaita clips every tab to a 9px tabboxchild"
    );
    let g3 = gtk3(None, Some(&theme));
    for sheet in [&g4, &g3] {
        assert!(rule_with(sheet, "notebook > header > tabs > arrow", "border-radius: 7px;").is_some());
    }
    assert!(rule_with(&g3, "notebook > header > tabs > arrow", "-gtk-outline-radius: 7px;").is_some());
    assert!(rule_with(&g3, ".app-notification", "border-radius: 0px 0px 5px 5px;").is_some());
    assert!(rule_with(&g3, "levelbar block", "border-radius: 7px;").is_some());
    assert!(rule_with(&g3, "scale fill", "border-radius: 7px;").is_some());
}

#[test]
fn gtk4_focus_rings_keep_the_themes_radius() {
    // A GTK 4 outline grows its radius by its offset and width: the ring is the
    // control's edge, except where an accent fill would hide it.
    let sheet = gtk4(None, Some(&decorations()), false);
    let ring = rule_with(&sheet, "button:focus-visible", "outline-width: 1px;").expect("ring");
    assert!(ring.contains("outline-offset: -1px;"), "{ring}");
    for visible in ["button.suggested-action:focus-visible", "switch:focus-visible", "checkbutton:focus-visible"] {
        assert!(rule_with(&sheet, visible, "outline-offset: 0px;").is_some(), "{visible}");
    }
    assert!(!sheet.contains("outline-width: 2px;"), "no field ring grows past the theme's radius");
}

#[test]
fn dialog_sheets_draw_their_border_above_their_children() {
    // An inset shadow is painted under the children: a sidebar covered the
    // border, and libadwaita's own outline (white at 7%) lightened the rest.
    let theme = decorations();
    let sheet = gtk4(None, Some(&theme), false);
    let rule = rule_with(&sheet, "floating-sheet > sheet", &format!("outline: 1px solid {};", theme.primary_divider))
        .expect("the sheet's border is an outline");
    assert!(rule.contains("outline-offset: -1px;"), "{rule}");
    assert!(!rule.contains("inset"), "{rule}");
    assert!(rule_with(&sheet, "bottom-sheet > sheet > outline", "box-shadow: none;").is_some());
}

#[test]
fn sidebar_panes_are_libcosmic_nav_bar_panels_inset_from_the_window_edge() {
    let theme = decorations();
    for glass in [None, Some(glass())] {
        let sheet = gtk4(glass.as_ref(), Some(&theme), false);
        let panel = rule_with(&sheet, ".sidebar-pane > toolbarview > :not(revealer)", "margin: 0px 0px 7px 7px;")
            .expect("the panel sits 7px inside the 1px window border");
        assert!(panel.contains(&format!("border-radius: {}px;", theme.radii.s)), "{panel}");
        assert!(rule_with(&sheet, "window.maximized .sidebar-pane > toolbarview > :not(revealer)", "margin: 0px 0px 8px 8px;").is_some());
        assert!(sheet.contains("\n.sidebar-pane {\n  background-color: transparent;\n}"), "the header bar spans the window");
        assert!(
            sheet.contains(".sidebar-pane .sidebar-pane:not(.content-pane):not(.overlay-pane) > navigation-view > navigation-view-page > toolbarview > :not(revealer) {\n  background-color: transparent;\n  border-radius: 0px;\n  margin: 0px;"),
            "a nested pane stays flush"
        );
    }
    assert!(gtk4(None, Some(&theme), false).contains(&format!("\n.tag {{\n  border-radius: {}px;", theme.radii.xl)));
}

#[test]
fn shortcut_rows_are_padded_like_list_column_items() {
    let theme = decorations();
    let sheet = gtk4(None, Some(&theme), false);
    let space = theme.spacing;
    assert!(sheet.contains(&format!(
        "list.boxed-list > row.shortcut-row {{\n  min-height: 32px;\n  padding: {}px {}px;",
        space.xxs, space.m
    )));
}

#[test]
fn gtk3_classic_windows_float_their_toolbar_and_content_like_libcosmic_panels() {
    let theme = decorations();
    let sheet = gtk3(None, Some(&theme));
    let panel = sheet
        .split("\n\n")
        .find(|rule| rule.contains("window.background > box.vertical > scrolledwindow,"))
        .expect("the content is a floating panel");
    assert!(panel.contains("window.background > box.vertical > toolbar,"), "{panel}");
    assert!(panel.contains(&format!("border-radius: {}px;", theme.radii.s)), "{panel}");
    assert!(panel.contains("margin: 0px 7px 7px 7px;"), "{panel}");
    assert!(sheet.contains("window.background > box.vertical > toolbar {\n  margin-bottom: 8px;"));
    assert!(sheet.contains("margin: 0px 8px 8px 8px;"), "8px when maximized");
}

#[test]
fn split_view_content_is_a_second_floating_box_and_sidebar_cards_stay_cards() {
    let theme = decorations();
    let sheet = gtk4(Some(&glass()), Some(&theme), false);
    assert!(sheet.contains(".content-pane > toolbarview > :not(revealer),"));
    assert!(sheet.contains("margin: 0px 7px 7px 8px;"), "8px after the nav bar panel, 7px from the window's edges");
    assert!(sheet.contains(".content-pane .content-pane:not(.sidebar-pane):not(.overlay-pane) > toolbarview > :not(revealer)"));
    assert!(!sheet.contains(".sidebar-pane list >"), "boxed lists in a sidebar keep their card rows");
    assert!(sheet.contains("switch > slider {\n  min-width: 18px;\n  min-height: 20px;\n  margin: 0px 1px;"));
    for toolbar in [sheet.as_str(), gtk3(None, Some(&theme)).as_str()] {
        assert!(toolbar.contains("-gtk-icon-style: symbolic;"), "toolbars prefer symbolic icons");
    }
}

#[test]
fn button_labels_have_libcosmics_normal_weight() {
    let theme = decorations();
    for (sheet, extra) in [
        (gtk3(None, Some(&theme)), &["button.font > box > box > label"][..]),
        (
            gtk4(None, Some(&theme), false),
            &["button.font > box > box > label", "buttoncontent > box > label", "toggle-group > toggle"][..],
        ),
    ] {
        assert!(rule_with(&sheet, "button", "font-weight: normal;").is_some());
        for selector in extra {
            assert!(rule_with(&sheet, selector, "font-weight: normal;").is_some(), "{selector}");
        }
    }
}

#[test]
fn gtk3_hand_built_popover_menus_run_edge_to_edge_and_tree_selections_stay_whole() {
    let theme = decorations();
    let sheet = gtk3(None, Some(&theme));
    let inset = format!("-{}px", theme.spacing.xxs);
    let items = rule_with(&sheet, "popover.background:not(.menu) > box > modelbutton", "margin-left")
        .expect("hand-built popover menus");
    assert!(items.contains(&format!("margin-left: {inset};")), "{items}");
    assert!(items.contains(&format!("margin-right: {inset};")), "{items}");
    assert!(rule_with(&sheet, "popover.background:not(.menu) > box > modelbutton:first-child", &format!("margin-top: {inset};")).is_some());
    assert!(rule_with(&sheet, "popover.background:not(.menu) > box > modelbutton:last-child", &format!("margin-bottom: {inset};")).is_some());
    assert!(rule_with(&sheet, "popover.background:not(.menu) > box > separator.horizontal", "margin-left: 0;").is_some());
    assert!(rule_with(&sheet, "treeview.view:selected", "border-radius: 0;").is_some());
}

#[test]
fn gtk3_tree_views_are_libcosmic_tables() {
    let theme = decorations();
    let sheet = gtk3(None, Some(&theme));
    let rows = rule_with(&sheet, "treeview.view", "box-shadow").expect("table rows");
    assert!(rows.contains(&format!("padding: {}px;", theme.spacing.xxs - 2)), "{rows}");
    assert!(rows.contains(&format!("box-shadow: inset 0 1px {};", theme.bg_divider)), "{rows}");
    let header = sheet
        .split('}')
        .find(|rule| rule.contains("treeview.view header button:disabled, treeview header button:disabled {"))
        .expect("column headers");
    assert!(!header.contains("border-bottom"), "the first row's divider is the header's: {header}");
    assert!(rule_with(&sheet, "window#gtk-combobox-popup-window treeview.view", "box-shadow: none;").is_some());
}

#[test]
fn gtk4_column_views_are_libcosmic_tables() {
    let theme = decorations();
    let sheet = gtk4(None, Some(&theme), false);
    let divider = format!("border-top: 1px solid {};", theme.bg_divider);
    assert!(rule_with(&sheet, "columnview > listview > row", &divider).is_some());
    assert!(rule_with(&sheet, "columnview > listview:not(.horizontal).separators > row:not(.separator)", &divider).is_some());
    let header = rule_with(&sheet, "columnview > header > button", "border: none;").expect("column headers");
    assert!(!header.contains("border-bottom"), "the first row's divider is the header's: {header}");
    assert!(rule_with(&sheet, "treeview.view > header > button", &format!("border-bottom: 1px solid {};", theme.bg_divider)).is_some());
}
