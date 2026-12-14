// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

use std::ffi::{c_char, c_uint, c_void};

use crate::platform::ffi::{resolve, GBoolean, GType, Library};

const BLUR_PROTOCOL_MINOR: c_uint = 24;
const BLUR_PROTOCOL_PRERELEASE: (c_uint, c_uint) = (23, 3);

pub(crate) struct Symbols {
    pub(super) gtk_owns_blur: bool,
    pub(super) native_get_surface: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(super) surface_get_display: extern "C" fn(*mut c_void) -> *mut c_void,
    pub(super) css_provider_load_from_string: extern "C" fn(*mut c_void, *const c_char),
    pub(super) add_provider_for_display: extern "C" fn(*mut c_void, *mut c_void, c_uint),
    pub(super) popover_type: GType,
    pub(super) popover_set_has_arrow: extern "C" fn(*mut c_void, GBoolean),
}

impl Symbols {
    pub(super) unsafe fn load(library: &Library) -> Option<Self> {
        let minor_version: extern "C" fn() -> c_uint = resolve!(library, c"gtk_get_minor_version");
        let micro_version: extern "C" fn() -> c_uint = resolve!(library, c"gtk_get_micro_version");
        let (minor, micro) = (minor_version(), micro_version());
        let popover_get_type: extern "C" fn() -> GType =
            resolve!(library, c"gtk_popover_get_type");
        Some(Self {
            gtk_owns_blur: (minor >= BLUR_PROTOCOL_MINOR
                || (minor, micro) >= BLUR_PROTOCOL_PRERELEASE)
                && !crate::claimed_blur(),
            native_get_surface: resolve!(library, c"gtk_native_get_surface"),
            surface_get_display: resolve!(library, c"gdk_surface_get_display"),
            css_provider_load_from_string: resolve!(library, c"gtk_css_provider_load_from_string"),
            add_provider_for_display: resolve!(
                library,
                c"gtk_style_context_add_provider_for_display"
            ),
            popover_type: popover_get_type(),
            popover_set_has_arrow: resolve!(library, c"gtk_popover_set_has_arrow"),
        })
    }
}
