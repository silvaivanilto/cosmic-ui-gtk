// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! The stylesheets handed to GTK. The rules live in `css/`, one file per
//! component and one per application that needs its own (LibreOffice, GNOME
//! Disks); they are built into the library. A file asks for a value with
//! `${name}`, and `values.rs` computes every name from the COSMIC theme.
//!
//! GTK loads our provider at priority 801, above every theme, so between our
//! rules and the theme's only the priority counts. Between two of our own
//! rules of equal specificity the later one wins, so the order of the lists
//! below matters. It keeps the winner of every such pair, rule by rule, as it
//! was when the stylesheet was written as one: `corners.css` before the
//! components that refine a radius, `sizes.css` after the colours of what it
//! sizes, `libreoffice.css` right after `sizes.css`, and the libcosmic tab,
//! spin button and dropdown rules after both. Moving a file can change which
//! of two rules wins: check the pairs it shares with the files it passes.

mod values;

#[cfg(test)]
mod tests;

use std::ffi::CStr;

use crate::cosmic::{Decorations, Glass};
use values::{keys, Values};

pub const SIDEBAR_TITLEBAR_CLASS: &CStr = c"cosmic-sidebar-titlebar";
pub const GTK3_FALLBACK_PALETTE: &str = include_str!("../../css/gtk3/fallback-palette.css");

/// One stylesheet file: its path under `css/` and its text.
struct Sheet {
    path: &'static str,
    css: &'static str,
}

macro_rules! sheet {
    ($path:literal) => {
        Sheet {
            path: $path,
            css: include_str!(concat!("../../css/", $path)),
        }
    };
}

const ACCENT: Sheet = sheet!("common/accent.css");
const LIBREOFFICE_TOOLBAR: Sheet = sheet!("gtk3/libreoffice-toolbar.css");

/// GTK 4: what frosted glass adds, the component files in cascade order, and
/// the header bar, which is drawn with or without a COSMIC theme.
const GTK4_GLASS: Sheet = sheet!("gtk4/glass.css");
const GTK4_GLASS_MAXIMIZED: Sheet = sheet!("gtk4/glass-maximized.css");
const GTK4_COMPONENTS: &[Sheet] = &[
    sheet!("common/lines.css"),
    sheet!("gtk4/colors.css"),
    sheet!("gtk4/typography.css"),
    sheet!("gtk4/corners.css"),
    sheet!("gtk4/window.css"),
    sheet!("gtk4/frame.css"),
    sheet!("gtk4/button.css"),
    sheet!("gtk4/sidebar.css"),
    sheet!("gtk4/entry.css"),
    sheet!("gtk4/combobox.css"),
    sheet!("gtk4/sizes.css"),
    sheet!("gtk4/list.css"),
    sheet!("gtk4/separator.css"),
    sheet!("gtk4/switch.css"),
    sheet!("gtk4/check.css"),
    sheet!("gtk4/menu.css"),
    sheet!("gtk4/scale.css"),
    sheet!("gtk4/tabs.css"),
    sheet!("gtk4/spinbutton.css"),
    sheet!("gtk4/calendar.css"),
    sheet!("gtk4/colorchooser.css"),
    sheet!("gtk4/avatar.css"),
    sheet!("gtk4/tooltip.css"),
    sheet!("gtk4/scrollbar.css"),
    sheet!("gtk4/dropdown.css"),
    sheet!("gtk4/transitions.css"),
];
const GTK4_HEADERBAR: Sheet = sheet!("gtk4/headerbar.css");
const GTK4_HEADERBAR_SIZE: Sheet = sheet!("gtk4/headerbar-size.css");

/// GTK 3: the same layout, plus the files for applications that paint their
/// own nodes. `libreoffice.css` restates LibreOffice's compact toolbar rules
/// over our sizes, so it comes right after `sizes.css`.
const GTK3_GLASS: Sheet = sheet!("gtk3/glass.css");
const GTK3_GLASS_MAXIMIZED: Sheet = sheet!("gtk3/glass-maximized.css");
const GTK3_COMPONENTS: &[Sheet] = &[
    sheet!("common/lines.css"),
    sheet!("gtk3/colors.css"),
    sheet!("gtk3/typography.css"),
    sheet!("gtk3/corners.css"),
    sheet!("gtk3/window.css"),
    sheet!("gtk3/frame.css"),
    sheet!("gtk3/gnome-disks.css"),
    sheet!("gtk3/button.css"),
    sheet!("gtk3/sidebar.css"),
    sheet!("gtk3/filechooser.css"),
    sheet!("gtk3/entry.css"),
    sheet!("gtk3/combobox.css"),
    sheet!("gtk3/list.css"),
    sheet!("gtk3/sizes.css"),
    sheet!("gtk3/libreoffice.css"),
    sheet!("gtk3/separator.css"),
    sheet!("gtk3/switch.css"),
    sheet!("gtk3/menu.css"),
    sheet!("gtk3/check.css"),
    sheet!("gtk3/scale.css"),
    sheet!("gtk3/calendar.css"),
    sheet!("gtk3/colorchooser.css"),
    sheet!("gtk3/avatar.css"),
    sheet!("gtk3/tooltip.css"),
    sheet!("gtk3/scrollbar.css"),
    sheet!("gtk3/tabs.css"),
    sheet!("gtk3/spinbutton.css"),
    sheet!("gtk3/dropdown.css"),
    sheet!("gtk3/transitions.css"),
];
const GTK3_HEADERBAR: Sheet = sheet!("gtk3/headerbar.css");
const GTK3_HEADERBAR_SIZE: Sheet = sheet!("gtk3/headerbar-size.css");

/// The files of one toolkit.
struct Toolkit {
    gtk4: bool,
    glass: &'static Sheet,
    glass_maximized: &'static Sheet,
    components: &'static [Sheet],
    headerbar: &'static Sheet,
    headerbar_size: &'static Sheet,
}

const GTK4: Toolkit = Toolkit {
    gtk4: true,
    glass: &GTK4_GLASS,
    glass_maximized: &GTK4_GLASS_MAXIMIZED,
    components: GTK4_COMPONENTS,
    headerbar: &GTK4_HEADERBAR,
    headerbar_size: &GTK4_HEADERBAR_SIZE,
};

const GTK3: Toolkit = Toolkit {
    gtk4: false,
    glass: &GTK3_GLASS,
    glass_maximized: &GTK3_GLASS_MAXIMIZED,
    components: GTK3_COMPONENTS,
    headerbar: &GTK3_HEADERBAR,
    headerbar_size: &GTK3_HEADERBAR_SIZE,
};

/// Colours COSMIC defines and the toolkit's own theme reads by name.
pub fn palette_overrides(theme: &Decorations) -> String {
    let mut values = Values::default();
    values.set(keys::ACTIVE_ICON, theme.active_icon);
    values.set(keys::BG_DIVIDER, theme.bg_divider);
    let mut sheet = String::new();
    render(&mut sheet, &ACCENT, &values);
    sheet
}

/// Divider lines above and below LibreOffice's toolbar area, loaded only
/// inside LibreOffice's GTK 3 process.
pub fn libreoffice_toolbar(theme: &Decorations) -> String {
    let mut values = Values::default();
    values.set(keys::BG_DIVIDER, theme.bg_divider);
    let mut sheet = String::new();
    render(&mut sheet, &LIBREOFFICE_TOOLBAR, &values);
    sheet
}

pub fn gtk4(
    glass: Option<&Glass>,
    decorations: Option<&Decorations>,
    gtk_owns_blur: bool,
) -> String {
    stylesheet(&GTK4, glass, decorations, gtk_owns_blur)
}

pub fn gtk3(glass: Option<&Glass>, decorations: Option<&Decorations>) -> String {
    stylesheet(&GTK3, glass, decorations, false)
}

/// The files that apply, in cascade order: glass first, then, with a COSMIC
/// theme, every component, then the header bar.
fn sheets(
    toolkit: &Toolkit,
    glass: Option<&Glass>,
    decorations: Option<&Decorations>,
) -> Vec<&'static Sheet> {
    let mut sheets = Vec::new();
    if let Some(glass) = glass {
        sheets.push(toolkit.glass);
        if glass.opaque_when_maximized {
            sheets.push(toolkit.glass_maximized);
        }
    }
    if decorations.is_some() {
        sheets.extend(toolkit.components);
    }
    sheets.push(toolkit.headerbar);
    if decorations.is_some() {
        sheets.push(toolkit.headerbar_size);
    }
    sheets
}

fn values_for(
    toolkit: &Toolkit,
    glass: Option<&Glass>,
    decorations: Option<&Decorations>,
    gtk_owns_blur: bool,
) -> Values {
    let mut values = Values::default();
    values::chrome(&mut values, decorations);
    if let Some(theme) = decorations {
        values::theme(&mut values, theme, toolkit.gtk4);
    }
    if let Some(glass) = glass {
        values::glass(&mut values, glass, gtk_owns_blur);
    }
    values
}

fn stylesheet(
    toolkit: &Toolkit,
    glass: Option<&Glass>,
    decorations: Option<&Decorations>,
    gtk_owns_blur: bool,
) -> String {
    let values = values_for(toolkit, glass, decorations, gtk_owns_blur);
    let mut out = String::new();
    for sheet in sheets(toolkit, glass, decorations) {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        render(&mut out, sheet, &values);
    }
    out
}

/// Appends one file with its comments left out and every `${name}` replaced
/// by its value. Every name a file asks for is defined (the tests check it);
/// an unknown one would be left out rather than reach GTK as `${…}`.
fn render(out: &mut String, sheet: &Sheet, values: &Values) {
    let mut rest = sheet.css;
    let mut at_line_start = true;
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix("/*") {
            let end = comment.find("*/").map_or(comment.len(), |end| end + 2);
            rest = &comment[end..];
            if at_line_start {
                rest = rest.trim_start_matches(['\n', ' ']);
            }
            continue;
        }
        if let Some(placeholder) = rest.strip_prefix("${") {
            if let Some(end) = placeholder.find('}') {
                let name = &placeholder[..end];
                match values.get(name) {
                    Some(value) => out.push_str(value),
                    None => debug_assert!(false, "{} asks for an unknown ${{{name}}}", sheet.path),
                }
                rest = &placeholder[end + 1..];
                at_line_start = false;
                continue;
            }
        }
        let next = rest
            .char_indices()
            .skip(1)
            .find(|&(_, c)| c == '/' || c == '$')
            .map_or(rest.len(), |(at, _)| at);
        let text = &rest[..next];
        out.push_str(text);
        at_line_start = text.ends_with('\n');
        rest = &rest[next..];
    }
}
