// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! Per-window and per-display Wayland blur attachment lifecycle.

use std::ffi::{c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::ffi::{GBoolean, Library};
use super::gtk::Gtk;
use super::wayland::{self, BlurEffect, BlurManager};
use crate::log;
use crate::toolkit::{Toolkit, Wayland};

const WINDOW_DATA_KEY: &CStr = c"cosmic-ui-gtk";
const DISPLAY_CLOSED_SIGNAL: &CStr = c"closed";
const BLUR_EXTENT: i32 = 32767;

struct WindowBlur {
    effect: Option<BlurEffect>,
    wl_surface: *mut c_void,
}

extern "C" fn release_window_blur(data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !data.is_null() {
            unsafe { drop(Box::from_raw(data.cast::<WindowBlur>())) }
        }
    }));
}

extern "C" fn on_display_closed(_display: *mut c_void, _is_error: GBoolean, data: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if let Some(closed) = unsafe { data.cast::<AtomicBool>().as_ref() } {
            wayland::note_display_closed(closed);
        }
    }));
}

extern "C" fn release_display_flag(data: *mut c_void, _closure: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !data.is_null() {
            unsafe { drop(Arc::from_raw(data.cast::<AtomicBool>())) }
        }
    }));
}

pub(crate) struct BlurState {
    wayland: Option<Wayland>,
    searched_for_wayland: bool,
    compositor: *mut c_void,
    manager: Option<BlurManager>,
    display: *mut c_void,
    searched_for_blur: bool,
}

impl BlurState {
    pub(crate) const fn new() -> Self {
        Self {
            wayland: None,
            searched_for_wayland: false,
            compositor: ptr::null_mut(),
            manager: None,
            display: ptr::null_mut(),
            searched_for_blur: false,
        }
    }

    pub(crate) unsafe fn attach(
        &mut self,
        library: &Library,
        gtk: &Gtk,
        toolkit: &Toolkit,
        has_glass: bool,
        window: *mut c_void,
        surface: *mut c_void,
    ) -> bool {
        if !self.searched_for_wayland {
            self.searched_for_wayland = true;
            self.wayland = Wayland::load(library, toolkit);
            if self.wayland.is_none() {
                log!("this GTK build has no wayland backend");
            }
        }
        let Some(wayland) = self.wayland.as_ref() else {
            return false;
        };
        let wl_surface = wayland.wl_surface_of(gtk, surface);
        if wl_surface.is_null() {
            log!("surface does not come from the wayland backend");
            return false;
        }
        if !has_glass {
            Self::detach(gtk, surface);
            return false;
        }
        let display = toolkit.display_of(surface);
        if display.is_null() {
            return false;
        }
        if !self.connect(gtk, display) {
            return false;
        }
        if self.display != display {
            log!("surface belongs to another display, leaving its blur alone");
            return false;
        }
        if toolkit.gtk_owns_blur() {
            return true;
        }

        let record = Self::window_blur(gtk, surface);
        if (*record).wl_surface == wl_surface {
            return true;
        }
        (*record).effect = None;
        (*record).wl_surface = ptr::null_mut();

        let Some(effect) = self.manager.as_ref().and_then(|m| m.effect_for(wl_surface)) else {
            log!("get_background_effect failed");
            return false;
        };
        effect.set_region(self.compositor, BLUR_EXTENT);
        (*record).effect = Some(effect);
        (*record).wl_surface = wl_surface;
        (gtk.widget_queue_draw)(window);
        log!("blur attached to window {window:p}");
        true
    }

    unsafe fn connect(&mut self, gtk: &Gtk, display: *mut c_void) -> bool {
        if !self.searched_for_blur {
            self.searched_for_blur = true;
            let Some(wayland) = self.wayland.as_ref() else {
                return false;
            };
            let wl_display = (wayland.display_get_wl_display)(display);
            let compositor = (wayland.display_get_wl_compositor)(display);
            if wl_display.is_null() || compositor.is_null() {
                log!("no wl_display or wl_compositor");
            } else {
                self.compositor = compositor;
                self.display = display;
                self.manager = BlurManager::bind(wl_display);
                if let Some(manager) = self.manager.as_ref() {
                    Self::watch_display(gtk, display, manager.display_closed_flag());
                }
            }
        }
        match self.manager.as_ref() {
            None => false,
            Some(manager) if !manager.supports_blur() => {
                log!(
                    "compositor lacks the blur capability (caps=0x{:x})",
                    manager.capabilities()
                );
                false
            }
            Some(_) => true,
        }
    }

    unsafe fn watch_display(gtk: &Gtk, display: *mut c_void, closed: Arc<AtomicBool>) {
        let flag = Arc::into_raw(closed).cast_mut().cast();
        let connected = (gtk.signal_connect_data)(
            display,
            DISPLAY_CLOSED_SIGNAL.as_ptr(),
            on_display_closed as *const c_void,
            flag,
            release_display_flag as *const c_void,
            0,
        );
        if connected == 0 {
            drop(Arc::from_raw(flag.cast::<AtomicBool>()));
        }
    }

    unsafe fn detach(gtk: &Gtk, surface: *mut c_void) {
        let stored = Self::stored_blur(gtk, surface);
        if let Some(record) = stored.as_mut() {
            if record.effect.take().is_some() {
                record.wl_surface = ptr::null_mut();
                log!("blur released, frosted glass is off");
            }
        }
    }

    unsafe fn stored_blur(gtk: &Gtk, surface: *mut c_void) -> *mut WindowBlur {
        (gtk.object_get_data)(surface, WINDOW_DATA_KEY.as_ptr()).cast::<WindowBlur>()
    }

    unsafe fn window_blur(gtk: &Gtk, surface: *mut c_void) -> *mut WindowBlur {
        let stored = Self::stored_blur(gtk, surface);
        if !stored.is_null() {
            return stored;
        }
        let fresh = Box::into_raw(Box::new(WindowBlur {
            effect: None,
            wl_surface: ptr::null_mut(),
        }));
        (gtk.object_set_data_full)(
            surface,
            WINDOW_DATA_KEY.as_ptr(),
            fresh.cast(),
            release_window_blur as *const c_void,
        );
        fresh
    }
}
