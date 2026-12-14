// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! GTK 3 / GTK 4 abstraction, `show` emission hooks, and sidebar titlebar detection.

mod gtk3;
mod gtk4;

use std::ffi::{c_int, c_uint, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::OnceLock;

use crate::cosmic::{Decorations, Glass};
use crate::log;
use crate::platform::ffi::{resolve, GBoolean, GType, Library};
use crate::platform::gtk::{Gtk, KEEP_EMISSION_HOOK};
use crate::style;

const TOPLEVEL_WINDOW: c_int = 0;
const USER_PRIORITY: u32 = 800;
const OVERRIDE_PRIORITY: u32 = USER_PRIORITY + 1;
const SIDEBAR_CLASS: &CStr = c"sidebar";
const HEADERBAR_NODE: &CStr = c"headerbar";
const SEPARATOR_NODE: &CStr = c"separator";
const MAX_WALK_DEPTH: u32 = 12;

struct ShowHook<F: Copy> {
    widget_type: GType,
    apply: F,
    value_get_object: extern "C" fn(*const c_void) -> *mut c_void,
    is_a: extern "C" fn(*mut c_void, GType) -> GBoolean,
}

unsafe fn run_show_hook<F: Copy>(
    slot: &OnceLock<ShowHook<F>>,
    parameter_count: c_uint,
    parameters: *const c_void,
    act: impl FnOnce(F, *mut c_void),
) {
    let Some(hook) = slot.get() else {
        return;
    };
    if parameter_count < 1 {
        return;
    }
    let instance = (hook.value_get_object)(parameters);
    if instance.is_null() || (hook.is_a)(instance, hook.widget_type) == 0 {
        return;
    }
    act(hook.apply, instance);
}

unsafe fn register_show_hook<F: Copy>(
    slot: &OnceLock<ShowHook<F>>,
    gtk: &Gtk,
    widget_type: GType,
    apply: F,
    callback: crate::platform::gtk::EmissionHook,
    message: &str,
) {
    if gtk.show_signal == 0 {
        return;
    }
    let first = slot
        .set(ShowHook {
            widget_type,
            apply,
            value_get_object: gtk.value_get_object,
            is_a: gtk.type_check_instance_is_a,
        })
        .is_ok();
    if !first {
        return;
    }
    (gtk.signal_add_emission_hook)(gtk.show_signal, 0, callback, ptr::null_mut(), ptr::null());
    log!("{message}");
}

static POPOVER_ARROWS: OnceLock<ShowHook<extern "C" fn(*mut c_void, GBoolean)>> = OnceLock::new();

/// COSMIC popups have no tail. GTK 4 draws the tail as part of the popover's
/// own outline, so no stylesheet can take it away: the popover has to be told.
extern "C" fn drop_popover_arrow(
    _hint: *mut c_void,
    parameter_count: c_uint,
    parameters: *const c_void,
    _data: *mut c_void,
) -> GBoolean {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        run_show_hook(&POPOVER_ARROWS, parameter_count, parameters, |set_has_arrow, instance| {
            set_has_arrow(instance, 0);
        });
    }));
    KEEP_EMISSION_HOOK
}

static TOOLBAR_ICONS: OnceLock<ShowHook<extern "C" fn(*mut c_void, c_int)>> = OnceLock::new();

/// `GTK_ICON_SIZE_SMALL_TOOLBAR`: 16px.
const SMALL_TOOLBAR: c_int = 2;

/// libcosmic's toolbar buttons are `button::icon` with a 16px icon (§10.3).
/// A GTK 3 toolbar asks for 24px icons, and no stylesheet can change that:
/// a scalable COSMIC icon then fills 24px next to a fixed 24px icon drawn 16px
/// inside its canvas. Every toolbar is told to use 16px icons.
extern "C" fn shrink_toolbar_icons(
    _hint: *mut c_void,
    parameter_count: c_uint,
    parameters: *const c_void,
    _data: *mut c_void,
) -> GBoolean {
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        run_show_hook(&TOOLBAR_ICONS, parameter_count, parameters, |set_icon_size, instance| {
            set_icon_size(instance, SMALL_TOOLBAR);
        });
    }));
    KEEP_EMISSION_HOOK
}

pub(crate) const SONAMES: [&CStr; 2] = [c"libgtk-4.so.1", c"libgtk-3.so.0"];

pub(crate) enum Toolkit {
    Gtk3(gtk3::Symbols),
    Gtk4(gtk4::Symbols),
}

impl Toolkit {
    pub(crate) unsafe fn load(library: &Library, soname: &CStr) -> Option<Self> {
        if soname == SONAMES[0] {
            gtk4::Symbols::load(library).map(Toolkit::Gtk4)
        } else {
            gtk3::Symbols::load(library).map(Toolkit::Gtk3)
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        match self {
            Toolkit::Gtk3(_) => "GTK3",
            Toolkit::Gtk4(_) => "GTK4",
        }
    }

    pub(crate) fn is_gtk3(&self) -> bool {
        matches!(self, Toolkit::Gtk3(_))
    }

    pub(crate) fn config_dir(&self) -> &'static str {
        match self {
            Toolkit::Gtk3(_) => "gtk-3.0",
            Toolkit::Gtk4(_) => "gtk-4.0",
        }
    }

    pub(crate) unsafe fn is_decorated_toplevel(&self, window: *mut c_void) -> bool {
        match self {
            Toolkit::Gtk3(s) => (s.window_get_window_type)(window) == TOPLEVEL_WINDOW,
            Toolkit::Gtk4(_) => true,
        }
    }

    pub(crate) unsafe fn surface_of(&self, window: *mut c_void) -> *mut c_void {
        match self {
            Toolkit::Gtk3(s) => (s.widget_get_window)(window),
            Toolkit::Gtk4(s) => (s.native_get_surface)(window),
        }
    }

    pub(crate) unsafe fn display_of(&self, surface: *mut c_void) -> *mut c_void {
        match self {
            Toolkit::Gtk3(s) => (s.window_get_display)(surface),
            Toolkit::Gtk4(s) => (s.surface_get_display)(surface),
        }
    }

    pub(crate) unsafe fn load_stylesheet(&self, provider: *mut c_void, css: &CStr) {
        match self {
            Toolkit::Gtk3(s) => {
                (s.css_provider_load_from_data)(provider, css.as_ptr(), -1, ptr::null_mut());
            }
            Toolkit::Gtk4(s) => (s.css_provider_load_from_string)(provider, css.as_ptr()),
        }
    }

    pub(crate) unsafe fn add_stylesheet(
        &self,
        gtk: &Gtk,
        surface: *mut c_void,
        css: &CStr,
    ) -> *mut c_void {
        let provider = (gtk.css_provider_new)();
        if provider.is_null() {
            return provider;
        }
        self.load_stylesheet(provider, css);
        match self {
            Toolkit::Gtk3(s) => {
                let screen = (s.window_get_screen)(surface);
                if !screen.is_null() {
                    (s.add_provider_for_screen)(screen, provider, OVERRIDE_PRIORITY);
                }
            }
            Toolkit::Gtk4(s) => {
                let display = (s.surface_get_display)(surface);
                if !display.is_null() {
                    (s.add_provider_for_display)(display, provider, OVERRIDE_PRIORITY);
                }
            }
        }
        provider
    }

    pub(crate) fn stylesheet(
        &self,
        glass: Option<&Glass>,
        decorations: Option<&Decorations>,
    ) -> String {
        match self {
            Toolkit::Gtk3(_) => style::gtk3(glass, decorations),
            Toolkit::Gtk4(s) => style::gtk4(glass, decorations, s.gtk_owns_blur),
        }
    }

    pub(crate) fn gtk_owns_blur(&self) -> bool {
        match self {
            Toolkit::Gtk3(_) => false,
            Toolkit::Gtk4(s) => s.gtk_owns_blur,
        }
    }

    pub(crate) fn fallback_palette(&self) -> &'static str {
        match self {
            Toolkit::Gtk3(_) => style::GTK3_FALLBACK_PALETTE,
            Toolkit::Gtk4(_) => "",
        }
    }

    pub(crate) unsafe fn drop_popover_arrows(&self, gtk: &Gtk) {
        let Toolkit::Gtk4(symbols) = self else {
            return;
        };
        register_show_hook(
            &POPOVER_ARROWS,
            gtk,
            symbols.popover_type,
            symbols.popover_set_has_arrow,
            drop_popover_arrow,
            "popovers open without an arrow",
        );
    }

    pub(crate) unsafe fn shrink_toolbar_icons(&self, gtk: &Gtk) {
        let Toolkit::Gtk3(symbols) = self else {
            return;
        };
        register_show_hook(
            &TOOLBAR_ICONS,
            gtk,
            symbols.toolbar_type,
            symbols.toolbar_set_icon_size,
            shrink_toolbar_icons,
            "toolbars use 16px icons",
        );
    }

    /// The toolbars a window already holds when it maps, shown before the
    /// emission hook was in place.
    pub(crate) unsafe fn shrink_toolbars_in(&self, gtk: &Gtk, window: *mut c_void) {
        let Toolkit::Gtk3(symbols) = self else {
            return;
        };
        shrink_toolbars_below(symbols, gtk, window, 0);
    }

    pub(crate) unsafe fn mark_sidebar_titlebars(&self, gtk: &Gtk, window: *mut c_void) {
        let Toolkit::Gtk3(symbols) = self else {
            return;
        };
        let titlebar = (symbols.window_get_titlebar)(window);
        mark_beside_sidebar(symbols, gtk, window, titlebar, 0);
    }
}

unsafe fn is_node(symbols: &gtk3::Symbols, widget: *mut c_void, name: &CStr) -> bool {
    if widget.is_null() {
        return false;
    }
    let context = (symbols.widget_get_style_context)(widget);
    if context.is_null() {
        return false;
    }
    let path = (symbols.style_context_get_path)(context);
    if path.is_null() {
        return false;
    }
    let object = (symbols.widget_path_iter_get_object_name)(path, -1);
    !object.is_null() && CStr::from_ptr(object) == name
}

unsafe fn has_class(symbols: &gtk3::Symbols, widget: *mut c_void, class: &CStr) -> bool {
    if widget.is_null() {
        return false;
    }
    let context = (symbols.widget_get_style_context)(widget);
    !context.is_null() && (symbols.style_context_has_class)(context, class.as_ptr()) != 0
}

unsafe fn children(symbols: &gtk3::Symbols, gtk: &Gtk, widget: *mut c_void) -> Vec<*mut c_void> {
    let mut found = Vec::new();
    if !gtk.is_a(widget, symbols.container_type) {
        return found;
    }
    let list = (symbols.container_get_children)(widget);
    gtk.each_in_list(list, |child| found.push(child));
    found
}

unsafe fn shrink_toolbars_below(
    symbols: &gtk3::Symbols,
    gtk: &Gtk,
    widget: *mut c_void,
    depth: u32,
) {
    if depth > MAX_WALK_DEPTH {
        return;
    }
    if gtk.is_a(widget, symbols.toolbar_type) {
        (symbols.toolbar_set_icon_size)(widget, SMALL_TOOLBAR);
        return;
    }
    for child in children(symbols, gtk, widget) {
        shrink_toolbars_below(symbols, gtk, child, depth + 1);
    }
}

unsafe fn mark_beside_sidebar(
    symbols: &gtk3::Symbols,
    gtk: &Gtk,
    widget: *mut c_void,
    titlebar: *mut c_void,
    depth: u32,
) {
    if depth > MAX_WALK_DEPTH {
        return;
    }
    let kids = children(symbols, gtk, widget);
    for (at, divider) in kids.iter().enumerate().skip(1) {
        if !is_node(symbols, *divider, SEPARATOR_NODE)
            || !has_class(symbols, *divider, SIDEBAR_CLASS)
        {
            continue;
        }
        let before = kids[at - 1];
        let mut candidates = vec![before];
        candidates.extend(children(symbols, gtk, before));
        for candidate in candidates {
            if candidate == titlebar
                || !is_node(symbols, candidate, HEADERBAR_NODE)
                || has_class(symbols, candidate, style::SIDEBAR_TITLEBAR_CLASS)
            {
                continue;
            }
            let context = (symbols.widget_get_style_context)(candidate);
            if context.is_null() {
                continue;
            }
            (symbols.style_context_add_class)(context, style::SIDEBAR_TITLEBAR_CLASS.as_ptr());
            log!("the title bar above a sidebar now follows it");
        }
    }
    for child in kids {
        mark_beside_sidebar(symbols, gtk, child, titlebar, depth + 1);
    }
}

pub(crate) struct Wayland {
    surface_get_type: extern "C" fn() -> GType,
    surface_get_wl_surface: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(crate) display_get_wl_display: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(crate) display_get_wl_compositor: extern "C" fn(*mut c_void) -> *mut c_void,
}

impl Wayland {
    pub(crate) unsafe fn load(library: &Library, toolkit: &Toolkit) -> Option<Self> {
        let (get_type, get_wl_surface) = match toolkit {
            Toolkit::Gtk3(_) => (
                c"gdk_wayland_window_get_type",
                c"gdk_wayland_window_get_wl_surface",
            ),
            Toolkit::Gtk4(_) => (
                c"gdk_wayland_surface_get_type",
                c"gdk_wayland_surface_get_wl_surface",
            ),
        };
        Some(Self {
            surface_get_type: resolve!(library, get_type),
            surface_get_wl_surface: resolve!(library, get_wl_surface),
            display_get_wl_display: resolve!(library, c"gdk_wayland_display_get_wl_display"),
            display_get_wl_compositor: resolve!(library, c"gdk_wayland_display_get_wl_compositor"),
        })
    }

    pub(crate) unsafe fn wl_surface_of(&self, gtk: &Gtk, surface: *mut c_void) -> *mut c_void {
        if (gtk.type_check_instance_is_a)(surface, (self.surface_get_type)()) == 0 {
            return ptr::null_mut();
        }
        (self.surface_get_wl_surface)(surface)
    }
}
