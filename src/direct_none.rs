// SPDX-License-Identifier: GPL-3.0-only
//! Stands in for `direct.rs` on Windows. The graphics-card route is Wayland and
//! GBM only, so there mpv always draws plain pixels. `Direct` has no values:
//! `open` always refuses, so the video code never holds one, and the methods
//! below exist only so the shared video code compiles on both platforms.

use std::ffi::c_int;

use crate::mpv_ffi as ffi;

/// Never built: see the module note above.
pub enum Direct {}

impl Direct {
    pub fn open(_nudge: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        Err("the graphics-card route is only available on Linux".into())
    }

    pub fn render_context(&mut self, _handle: *mut ffi::mpv_handle) -> Result<*mut ffi::mpv_render_context, c_int> {
        match *self {}
    }

    pub fn surfaces(&self) -> bool {
        match *self {}
    }

    pub fn ready(&mut self, _size: (u32, u32)) -> bool {
        match *self {}
    }

    pub fn copy(&mut self, _rc: *mut ffi::mpv_render_context, _size: (u32, u32), _pixels: &mut Vec<u32>) -> bool {
        match *self {}
    }

    pub fn rest(&mut self) {
        match *self {}
    }
}
