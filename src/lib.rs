// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! GIO module entry point, session lifecycle, and stylesheet dispatch.

pub mod cosmic;
mod platform;
pub mod style;
mod toolkit;
mod watch;

use std::cell::RefCell;
use std::ffi::{c_char, c_uint, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::OnceLock;
use std::thread::ThreadId;

use cosmic::{Appearance, Decorations, Glass};
use platform::blur::BlurState;
use platform::ffi::{self, GBoolean, Library};
use platform::gtk::{self, Gtk, ObjectRefs, KEEP_EMISSION_HOOK, SOURCE_REMOVE};
use toolkit::Toolkit;

macro_rules! log {
    ($($arg:tt)*) => {
        if $crate::logging_enabled() {
            eprintln!("[cosmic-ui-gtk] {}", format_args!($($arg)*));
        }
    };
}

pub(crate) use log;

pub(crate) fn logging_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os(ENV_DEBUG).is_some())
}

const MIN_OPACITY: f64 = 0.05;
const ENV_DEBUG: &str = "COSMIC_UI_GTK_DEBUG";
const ENV_DISABLE: &str = "COSMIC_UI_GTK_DISABLE";
const ENV_NO_CSS: &str = "COSMIC_UI_GTK_NO_CSS";
const ENV_CSS: &str = "COSMIC_UI_GTK_CSS";
const ENV_CSS_EXTRA: &str = "COSMIC_UI_GTK_CSS_EXTRA";
const ENV_ALPHA: &str = "COSMIC_UI_GTK_ALPHA";
const ENV_WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
const GDK_SKIP_PROTOCOLS: &str = "GDK_WAYLAND_DISABLE";
const BLUR_MANAGER: &str = "ext_background_effect_manager_v1";
const SKIP_SEPARATORS: [char; 5] = [':', ';', ',', ' ', '\t'];
const PROCESS_OWNER_KEY: &CStr = c"cosmic-ui-gtk-owner";
const GLIB_SONAME: &CStr = c"libglib-2.0.so.0";
const IDLE_ADD_SYMBOL: &CStr = c"g_idle_add";
const SELF_PAINTING_ENGINES: [&CStr; 1] = [c"libxul.so"];
const LIBREOFFICE_LIBRARIES: [&CStr; 2] = [c"libsofficeapp.so", c"libvclplug_gtk3lo.so"];

static CLAIM_TOKEN: u8 = 1;
static OBJECT_REFS: OnceLock<ObjectRefs> = OnceLock::new();

struct Session {
    library: Library,
    gtk: Gtk,
    toolkit: Toolkit,
    blur: BlurState,
    decorations: Option<Decorations>,
    glass: Option<Glass>,
    styling: bool,
    libreoffice: bool,
    provider: *mut c_void,
    provider_display: *mut c_void,
    css: Option<CString>,
    frosted: bool,
    stale: bool,
    watching: bool,
    watched: Vec<std::path::PathBuf>,
    owner: ThreadId,
}

struct SessionCell(RefCell<Option<Session>>);

unsafe impl Sync for SessionCell {}

static SESSION: SessionCell = SessionCell(RefCell::new(None));

fn is_owner(session: &Session) -> bool {
    if session.owner != std::thread::current().id() {
        log!("ignoring a call from a thread that did not start the session");
        return false;
    }
    true
}

fn with_session<T>(act: impl FnOnce(&Session) -> T) -> Option<T> {
    let Ok(borrowed) = SESSION.0.try_borrow() else {
        log!("skipping a re-entrant call into the session");
        return None;
    };
    let session = borrowed.as_ref()?;
    is_owner(session).then(|| act(session))
}

fn with_session_mut<T>(act: impl FnOnce(&mut Session) -> T) -> Option<T> {
    let Ok(mut borrowed) = SESSION.0.try_borrow_mut() else {
        log!("skipping a re-entrant call into the session");
        return None;
    };
    let session = borrowed.as_mut()?;
    is_owner(session).then(|| act(session))
}

#[used]
#[link_section = ".init_array"]
static INITIALIZER: extern "C" fn() = on_library_loaded;

extern "C" fn on_library_loaded() {
    let _ = catch_unwind(|| unsafe { schedule_start() });
}

#[no_mangle]
pub extern "C" fn g_io_module_load(_module: *mut c_void) {}

#[no_mangle]
pub extern "C" fn g_io_module_unload(_module: *mut c_void) {}

#[no_mangle]
pub extern "C" fn g_io_module_query() -> *mut *mut c_char {
    ptr::null_mut()
}

unsafe fn resident_toolkit() -> Option<(Library, &'static CStr)> {
    toolkit::SONAMES
        .into_iter()
        .find_map(|soname| Library::resident(soname).map(|library| (library, soname)))
}

unsafe fn paints_its_own_background() -> bool {
    let Some(engine) = SELF_PAINTING_ENGINES
        .into_iter()
        .find(|soname| Library::resident(soname).is_some())
    else {
        return false;
    };
    log!(
        "{} paints its own window background, leaving this process alone",
        engine.to_string_lossy()
    );
    true
}

unsafe fn is_libreoffice() -> bool {
    LIBREOFFICE_LIBRARIES
        .into_iter()
        .any(|soname| Library::resident(soname).is_some())
}

static CLAIMED_BLUR: OnceLock<bool> = OnceLock::new();

pub(crate) fn claimed_blur() -> bool {
    CLAIMED_BLUR.get().copied().unwrap_or(false)
}

fn blur_manager_is_skipped(listing: &str) -> bool {
    listing
        .split(SKIP_SEPARATORS)
        .any(|name| name == BLUR_MANAGER)
}

fn listing_with_blur_manager(listing: &str) -> String {
    if listing.is_empty() {
        BLUR_MANAGER.to_string()
    } else {
        format!("{listing},{BLUR_MANAGER}")
    }
}

fn thread_count_from_status(status: &str) -> Option<usize> {
    status.lines().find_map(|line| {
        let rest = line.strip_prefix("Threads:")?;
        rest.trim().parse().ok()
    })
}

fn is_single_threaded() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .as_deref()
        .and_then(thread_count_from_status)
        .is_some_and(|count| count == 1)
}

unsafe fn claim_blur() {
    CLAIMED_BLUR.get_or_init(|| {
        let listing = std::env::var(GDK_SKIP_PROTOCOLS).unwrap_or_default();
        if blur_manager_is_skipped(&listing) {
            log!("GDK was told to skip {BLUR_MANAGER}, the blur is ours to drive");
            return true;
        }
        if resident_toolkit().is_some() {
            log!("GTK is already loaded, the blur stays with it");
            return false;
        }
        if !is_single_threaded() {
            log!("process is already multithreaded, leaving {GDK_SKIP_PROTOCOLS} untouched");
            return false;
        }
        std::env::set_var(GDK_SKIP_PROTOCOLS, listing_with_blur_manager(&listing));
        log!("asked GDK to skip {BLUR_MANAGER}");
        true
    });
}

unsafe fn schedule_start() -> Option<()> {
    let disabled = std::env::var_os(ENV_DISABLE).is_some();
    let on_wayland = std::env::var_os(ENV_WAYLAND_DISPLAY).is_some();
    if disabled || !on_wayland || paints_its_own_background() {
        return None;
    }
    claim_blur();
    let glib = Library::resident(GLIB_SONAME).unwrap_or_else(Library::global);
    let idle_add: extern "C" fn(gtk::SourceFunc, *mut c_void) -> c_uint =
        glib.symbol(IDLE_ADD_SYMBOL)?;
    if !ffi::pin_in_memory(on_library_loaded as *const c_void) {
        log!("could not pin the library in memory, giving up");
        return None;
    }
    idle_add(start, ptr::null_mut());
    Some(())
}

extern "C" fn start(_data: *mut c_void) -> GBoolean {
    let _ = catch_unwind(|| unsafe {
        start_session();
    });
    SOURCE_REMOVE
}

unsafe fn claim_this_process(gtk: &Gtk) -> bool {
    let quark = (gtk.quark_from_static_string)(PROCESS_OWNER_KEY.as_ptr());
    if !(gtk.type_get_qdata)(gtk.window_type, quark).is_null() {
        return false;
    }
    (gtk.type_set_qdata)(
        gtk.window_type,
        quark,
        (&raw const CLAIM_TOKEN).cast_mut().cast(),
    );
    true
}

unsafe fn start_session() -> Option<()> {
    if SESSION.0.try_borrow().is_ok_and(|held| held.is_some()) {
        return Some(());
    }

    if paints_its_own_background() {
        return None;
    }
    let Some((library, soname)) = resident_toolkit() else {
        log!("no GTK in this process, nothing to do");
        return None;
    };
    let gtk = Gtk::load(&library)?;
    let toolkit = Toolkit::load(&library, soname)?;
    let _ = OBJECT_REFS.set(ObjectRefs::load(&library)?);
    if !claim_this_process(&gtk) {
        log!("another copy of this library already drives this process, standing down");
        return None;
    }
    let appearance = Appearance::from_config();
    let glass = resolve_glass(appearance.as_ref());
    log!(
        "toolkit {}, COSMIC theme {}, frosted glass {}, palette {}",
        toolkit.name(),
        if appearance.is_some() {
            "loaded"
        } else {
            "not found, falling back to GTK colours"
        },
        if glass.is_some() { "on" } else { "off" },
        if cosmic::palette(toolkit.config_dir()).is_some() {
            "followed"
        } else {
            "left to GTK"
        }
    );

    let session = Session {
        library,
        gtk,
        toolkit,
        blur: BlurState::new(),
        decorations: appearance.as_ref().map(|found| found.decorations),
        glass,
        styling: std::env::var_os(ENV_NO_CSS).is_none(),
        libreoffice: is_libreoffice(),
        provider: ptr::null_mut(),
        provider_display: ptr::null_mut(),
        css: None,
        frosted: false,
        stale: true,
        watching: false,
        watched: Vec::new(),
        owner: std::thread::current().id(),
    };
    *SESSION.0.try_borrow_mut().ok()? = Some(session);

    with_session(|session| {
        (session.gtk.signal_add_emission_hook)(
            session.gtk.map_signal,
            0,
            on_window_mapped,
            ptr::null_mut(),
            ptr::null(),
        );
        if session.styling {
            session.toolkit.drop_popover_arrows(&session.gtk);
            session.toolkit.shrink_toolbar_icons(&session.gtk);
        }
        each_toplevel(session, |window| defer_apply(session, window));
    })
}

extern "C" fn on_window_mapped(
    _hint: *mut c_void,
    parameter_count: c_uint,
    parameters: *const c_void,
    _data: *mut c_void,
) -> GBoolean {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if parameter_count < 1 {
            return;
        }
        with_session(|session| unsafe {
            let instance = (session.gtk.value_get_object)(parameters);
            if instance.is_null() || !session.gtk.is_window(instance) {
                return;
            }
            defer_apply(session, instance);
        });
    }));
    KEEP_EMISSION_HOOK
}

unsafe fn each_toplevel(session: &Session, visit: impl FnMut(*mut c_void)) {
    let toplevels = (session.gtk.window_list_toplevels)();
    session.gtk.each_in_list(toplevels, visit);
}

unsafe fn defer_apply(session: &Session, window: *mut c_void) {
    if window.is_null() {
        return;
    }
    let Some(refs) = OBJECT_REFS.get() else {
        return;
    };
    (refs.object_ref)(window);
    (session.gtk.idle_add)(apply_to_window, window);
}

extern "C" fn apply_to_window(window: *mut c_void) -> GBoolean {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        with_session_mut(|session| unsafe { session.apply(window) });
    }));
    if let Some(refs) = OBJECT_REFS.get() {
        let _ = catch_unwind(AssertUnwindSafe(|| (refs.object_unref)(window)));
    }
    SOURCE_REMOVE
}

impl Session {
    unsafe fn apply(&mut self, window: *mut c_void) -> Option<()> {
        if !self.gtk.is_mapped(window) {
            return None;
        }
        if !self.toolkit.is_decorated_toplevel(window) {
            log!("skipping popup window {window:p}");
            return None;
        }
        let surface = self.toolkit.surface_of(window);
        if surface.is_null() {
            return None;
        }

        let frosted = self.blur.attach(
            &self.library,
            &self.gtk,
            &self.toolkit,
            self.glass.is_some(),
            window,
            surface,
        );
        if self.styling {
            self.toolkit.shrink_toolbars_in(&self.gtk, window);
        }
        if frosted && self.styling {
            self.toolkit.mark_sidebar_titlebars(&self.gtk, window);
        }
        self.refresh_stylesheet(surface, frosted);
        self.start_watching();
        Some(())
    }

    unsafe fn refresh_stylesheet(&mut self, surface: *mut c_void, frosted: bool) {
        if !self.styling {
            return;
        }
        let display = self.toolkit.display_of(surface);
        let same_display = self.provider.is_null() || self.provider_display == display;
        if !self.stale && same_display && self.frosted == frosted {
            return;
        }
        let Some(css) = self.compose_stylesheet(frosted) else {
            log!("could not compose a stylesheet, leaving the last one in place");
            return;
        };
        if same_display && self.css.as_deref() == Some(css.as_c_str()) {
            self.frosted = frosted;
            self.stale = false;
            return;
        }
        if self.provider.is_null() || !same_display {
            let provider = self.toolkit.add_stylesheet(&self.gtk, surface, &css);
            if provider.is_null() {
                return;
            }
            if !self.provider.is_null() {
                if let Some(refs) = OBJECT_REFS.get() {
                    (refs.object_unref)(self.provider);
                }
            }
            self.provider = provider;
            self.provider_display = display;
        } else {
            self.toolkit.load_stylesheet(self.provider, &css);
        }
        self.css = Some(css);
        self.frosted = frosted;
        self.stale = false;
        log!(
            "stylesheet applied ({}, frosted glass {})",
            self.toolkit.name(),
            if frosted { "on" } else { "off" }
        );
    }

    fn compose_stylesheet(&self, frosted: bool) -> Option<CString> {
        let glass = if frosted { self.glass } else { None };
        let mut css = cosmic::palette(self.toolkit.config_dir())
            .unwrap_or_else(|| self.toolkit.fallback_palette().to_string());
        if let Some(theme) = self.decorations.as_ref() {
            css.push_str(&style::palette_overrides(theme));
        }
        css.push_str(
            &read_env_file(ENV_CSS).unwrap_or_else(|| {
                let mut sheet = self
                    .toolkit
                    .stylesheet(glass.as_ref(), self.decorations.as_ref());
                if self.libreoffice && self.toolkit.is_gtk3() {
                    if let Some(theme) = self.decorations.as_ref() {
                        sheet.push('\n');
                        sheet.push_str(&style::libreoffice_toolbar(theme));
                    }
                }
                sheet
            }),
        );
        if let Some(extra) = read_env_file(ENV_CSS_EXTRA) {
            css.push('\n');
            css.push_str(&extra);
        }
        match CString::new(css) {
            Ok(text) => Some(text),
            Err(error) => {
                log!(
                    "the stylesheet holds a nul byte at {}",
                    error.nul_position()
                );
                None
            }
        }
    }

    unsafe fn start_watching(&mut self) {
        let directories = cosmic::watched_directories(self.toolkit.config_dir());
        if self.watching && directories == self.watched {
            return;
        }
        let Some(add_source) = self.gtk.unix_fd_add_full else {
            return;
        };
        let Some(timeout_add) = self.gtk.timeout_add else {
            return;
        };
        let borrowed: Vec<&std::path::Path> = directories.iter().map(AsRef::as_ref).collect();
        if watch::directories(&borrowed, add_source, timeout_add, on_appearance_changed) {
            self.watching = true;
            self.watched = directories;
        }
    }
}

fn on_appearance_changed() {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        with_session_mut(|session| {
            let appearance = Appearance::from_config();
            session.decorations = appearance.as_ref().map(|found| found.decorations);
            session.glass = resolve_glass(appearance.as_ref());
            session.stale = true;
            log!(
                "appearance changed, frosted glass {}",
                if session.glass.is_some() { "on" } else { "off" }
            );
        });
        with_session(|session| unsafe {
            each_toplevel(session, |window| defer_apply(session, window));
        });
    }));
}

fn resolve_glass(appearance: Option<&Appearance>) -> Option<Glass> {
    let configured = appearance.and_then(|found| found.glass);
    let Some(forced) = forced_opacity() else {
        return configured;
    };
    let is_dark = appearance.is_none_or(|found| found.decorations.is_dark);
    let opaque_when_maximized = configured.is_none_or(|glass| glass.opaque_when_maximized);
    Some(Glass::from_window_opacity(
        forced,
        is_dark,
        opaque_when_maximized,
    ))
}

fn parse_opacity(raw: &str) -> Option<f64> {
    let value: f64 = raw.parse().ok()?;
    value.is_finite().then(|| value.clamp(MIN_OPACITY, 1.0))
}

fn forced_opacity() -> Option<f64> {
    parse_opacity(&std::env::var(ENV_ALPHA).ok()?)
}

fn read_env_file(variable: &str) -> Option<String> {
    let path = std::env::var(variable).ok()?;
    match std::fs::read_to_string(&path) {
        Ok(contents) => Some(contents),
        Err(error) => {
            log!("could not read {path}: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listing_that_names_the_manager_hands_us_the_blur() {
        for listing in [
            BLUR_MANAGER,
            "wp_viewporter:ext_background_effect_manager_v1",
            "a,ext_background_effect_manager_v1,b",
            "wp_viewporter ext_background_effect_manager_v1",
        ] {
            assert!(blur_manager_is_skipped(listing));
        }
    }

    #[test]
    fn a_name_that_only_looks_like_it_does_not() {
        for listing in ["", "wp_viewporter", "ext_background_effect_manager_v10"] {
            assert!(!blur_manager_is_skipped(listing));
        }
    }

    #[test]
    fn asking_for_the_manager_keeps_what_was_already_listed() {
        assert_eq!(listing_with_blur_manager(""), BLUR_MANAGER);
        assert!(blur_manager_is_skipped(&listing_with_blur_manager(
            "wp_viewporter"
        )));
        assert!(listing_with_blur_manager("wp_viewporter").starts_with("wp_viewporter"));
    }

    #[test]
    fn thread_count_reads_proc_status_lines() {
        assert_eq!(thread_count_from_status("Name:\tapp\nThreads:\t1\n"), Some(1));
        assert_eq!(thread_count_from_status("Threads:\t4\n"), Some(4));
        assert_eq!(thread_count_from_status("Name:\tapp\n"), None);
    }

    /// Rule 0.3: a panic must never unwind into GTK, GLib or libwayland, so
    /// every function they call back runs its body inside `catch_unwind`.
    #[test]
    fn every_callback_the_host_calls_catches_panics() {
        let sources = [
            ("lib.rs", include_str!("lib.rs")),
            ("platform/blur.rs", include_str!("platform/blur.rs")),
            ("watch.rs", include_str!("watch.rs")),
            ("platform/wayland.rs", include_str!("platform/wayland.rs")),
            ("toolkit/mod.rs", include_str!("toolkit/mod.rs")),
        ];
        let empty_entry_points = ["g_io_module_load", "g_io_module_unload", "g_io_module_query"];
        let mut checked = 0;
        for (file, source) in sources {
            for (at, _) in source.match_indices("extern \"C\" fn ") {
                let rest = &source[at + "extern \"C\" fn ".len()..];
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if name.is_empty() || empty_entry_points.contains(&name.as_str()) {
                    continue;
                }
                let Some(open) = rest.find('{') else {
                    continue;
                };
                if rest[..open].contains(';') {
                    continue;
                }
                let body = &rest[open..];
                if body.starts_with("{}") {
                    continue;
                }
                let first_statement = body.lines().nth(1).unwrap_or_default();
                assert!(
                    first_statement.contains("catch_unwind"),
                    "{file}: {name} must start with catch_unwind"
                );
                checked += 1;
            }
        }
        assert!(checked >= 12, "only {checked} callbacks were found");
    }

    #[test]
    fn parse_opacity_rejects_non_finite_and_clamps_range() {
        assert_eq!(parse_opacity("NaN"), None);
        assert_eq!(parse_opacity("inf"), None);
        assert_eq!(parse_opacity("-inf"), None);
        assert_eq!(parse_opacity(""), None);
        assert_eq!(parse_opacity("0.0"), Some(MIN_OPACITY));
        assert_eq!(parse_opacity("2.5"), Some(1.0));
        assert_eq!(parse_opacity("0.78"), Some(0.78));
    }
}
