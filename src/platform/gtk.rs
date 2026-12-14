// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! Common GLib, GObject, and GTK symbols resolved from the host process.

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};

pub(crate) use super::ffi::GBoolean;
use super::ffi::{resolve, GQuark, GType, Library};
use crate::log;

pub(crate) const SOURCE_REMOVE: GBoolean = 0;
pub(crate) const KEEP_EMISSION_HOOK: GBoolean = 1;

#[repr(C)]
pub(crate) struct GList {
    pub(crate) data: *mut c_void,
    pub(crate) next: *mut GList,
    pub(crate) prev: *mut GList,
}

pub(crate) type SourceFunc = extern "C" fn(*mut c_void) -> GBoolean;
pub(crate) type EmissionHook =
    extern "C" fn(*mut c_void, c_uint, *const c_void, *mut c_void) -> GBoolean;
pub(crate) type FdSourceFunc = extern "C" fn(c_int, c_uint, *mut c_void) -> c_int;
pub(crate) type AddFdSource =
    extern "C" fn(c_int, c_int, c_uint, FdSourceFunc, *mut c_void, *const c_void) -> c_uint;
pub(crate) type TimeoutAdd = extern "C" fn(c_uint, SourceFunc, *mut c_void) -> c_uint;

pub(crate) struct Gtk {
    pub(crate) type_check_instance_is_a: extern "C" fn(*mut c_void, GType) -> GBoolean,
    pub(crate) signal_add_emission_hook:
        extern "C" fn(c_uint, GQuark, EmissionHook, *mut c_void, *const c_void) -> c_ulong,
    pub(crate) signal_connect_data: extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_void,
        *mut c_void,
        *const c_void,
        c_uint,
    ) -> c_ulong,
    pub(crate) value_get_object: extern "C" fn(*const c_void) -> *mut c_void,
    pub(crate) object_get_data: extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    pub(crate) object_set_data_full:
        extern "C" fn(*mut c_void, *const c_char, *mut c_void, *const c_void),
    pub(crate) quark_from_static_string: extern "C" fn(*const c_char) -> GQuark,
    pub(crate) type_get_qdata: extern "C" fn(GType, GQuark) -> *mut c_void,
    pub(crate) type_set_qdata: extern "C" fn(GType, GQuark, *mut c_void),
    pub(crate) idle_add: extern "C" fn(SourceFunc, *mut c_void) -> c_uint,
    pub(crate) timeout_add: Option<TimeoutAdd>,
    pub(crate) unix_fd_add_full: Option<AddFdSource>,
    pub(crate) list_free: extern "C" fn(*mut GList),
    pub(crate) widget_get_mapped: extern "C" fn(*mut c_void) -> GBoolean,
    pub(crate) widget_queue_draw: extern "C" fn(*mut c_void),
    pub(crate) window_list_toplevels: extern "C" fn() -> *mut GList,
    pub(crate) css_provider_new: extern "C" fn() -> *mut c_void,
    pub(crate) map_signal: c_uint,
    pub(crate) show_signal: c_uint,
    pub(crate) window_type: GType,
}

pub(crate) struct ObjectRefs {
    pub(crate) object_ref: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(crate) object_unref: extern "C" fn(*mut c_void),
}

impl Gtk {
    pub(crate) unsafe fn load(library: &Library) -> Option<Self> {
        let type_class_ref: extern "C" fn(GType) -> *mut c_void =
            resolve!(library, c"g_type_class_ref");
        let signal_lookup: extern "C" fn(*const c_char, GType) -> c_uint =
            resolve!(library, c"g_signal_lookup");
        let widget_get_type: extern "C" fn() -> GType = resolve!(library, c"gtk_widget_get_type");
        let window_get_type: extern "C" fn() -> GType = resolve!(library, c"gtk_window_get_type");

        let widget_type = widget_get_type();
        type_class_ref(widget_type);
        let map_signal = signal_lookup(c"map".as_ptr(), widget_type);
        let show_signal = signal_lookup(c"show".as_ptr(), widget_type);
        if map_signal == 0 {
            log!("the map signal is not registered yet");
            return None;
        }

        let timeout_add: Option<TimeoutAdd> = library.symbol(c"g_timeout_add");
        let unix_fd_add_full: Option<AddFdSource> = library.symbol(c"g_unix_fd_add_full");
        if timeout_add.is_none() || unix_fd_add_full.is_none() {
            log!("no main loop fd sources, the appearance will not follow live changes");
        }

        Some(Self {
            type_check_instance_is_a: resolve!(library, c"g_type_check_instance_is_a"),
            signal_add_emission_hook: resolve!(library, c"g_signal_add_emission_hook"),
            signal_connect_data: resolve!(library, c"g_signal_connect_data"),
            value_get_object: resolve!(library, c"g_value_get_object"),
            object_get_data: resolve!(library, c"g_object_get_data"),
            object_set_data_full: resolve!(library, c"g_object_set_data_full"),
            quark_from_static_string: resolve!(library, c"g_quark_from_static_string"),
            type_get_qdata: resolve!(library, c"g_type_get_qdata"),
            type_set_qdata: resolve!(library, c"g_type_set_qdata"),
            idle_add: resolve!(library, c"g_idle_add"),
            timeout_add,
            unix_fd_add_full,
            list_free: resolve!(library, c"g_list_free"),
            widget_get_mapped: resolve!(library, c"gtk_widget_get_mapped"),
            widget_queue_draw: resolve!(library, c"gtk_widget_queue_draw"),
            window_list_toplevels: resolve!(library, c"gtk_window_list_toplevels"),
            css_provider_new: resolve!(library, c"gtk_css_provider_new"),
            map_signal,
            show_signal,
            window_type: window_get_type(),
        })
    }

    pub(crate) unsafe fn is_window(&self, instance: *mut c_void) -> bool {
        (self.type_check_instance_is_a)(instance, self.window_type) != 0
    }

    pub(crate) unsafe fn is_mapped(&self, widget: *mut c_void) -> bool {
        (self.widget_get_mapped)(widget) != 0
    }

    pub(crate) unsafe fn is_a(&self, instance: *mut c_void, kind: GType) -> bool {
        !instance.is_null() && (self.type_check_instance_is_a)(instance, kind) != 0
    }

    pub(crate) unsafe fn each_in_list(&self, list: *mut GList, mut visit: impl FnMut(*mut c_void)) {
        let mut node = list;
        while !node.is_null() {
            visit((*node).data);
            node = (*node).next;
        }
        if !list.is_null() {
            (self.list_free)(list);
        }
    }
}

impl ObjectRefs {
    pub(crate) unsafe fn load(library: &Library) -> Option<Self> {
        Some(Self {
            object_ref: resolve!(library, c"g_object_ref"),
            object_unref: resolve!(library, c"g_object_unref"),
        })
    }
}
