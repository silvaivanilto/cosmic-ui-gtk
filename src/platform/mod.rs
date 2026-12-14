// SPDX-License-Identifier: LGPL-3.0-or-later
// Copyright (C) 2026 Marcelo

//! Low-level host platform bindings (FFI, GLib/GTK, Wayland, and blur state).

pub(crate) mod blur;
pub(crate) mod ffi;
pub(crate) mod gtk;
pub(crate) mod wayland;
