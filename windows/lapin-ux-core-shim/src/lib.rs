// SPDX-License-Identifier: GPL-3.0-only
//! Windows stand-in for Lapin UX's `lapin-ux-core` crate, with the two parts
//! the player calls. The Lapin UX crate reads Unix process and file details
//! that Windows does not have, so it is not built here.

/// Crash reports: the program name is kept for the report, and a panic is
/// written to standard error. There is no crash log folder on Windows yet.
pub mod crash {
    /// Records panics for `program`.
    pub fn install(program: &'static str) {
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            eprintln!("{program} stopped: {info}");
            default(info);
        }));
    }
}

/// Sound cues. Windows has no cue player in this port, so these are silent.
pub mod sound {
    /// Plays the cue named `event`. Silent on Windows for now.
    pub fn play(event: &str) {
        let _ = event;
    }
}
