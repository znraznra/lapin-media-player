// SPDX-License-Identifier: GPL-3.0-only
//! Desktop settings that libcosmic reads from its configuration. There is no
//! such store in this port, so the defaults are used.

/// The interface font, as libcosmic's configuration gives it.
pub struct InterfaceFont {
    /// The family's name.
    pub family: String,
}

/// The interface font by name: Windows' own interface font there, and the
/// fontconfig alias for the default sans-serif elsewhere.
pub fn interface_font() -> InterfaceFont {
    InterfaceFont { family: if cfg!(windows) { "Segoe UI" } else { "sans-serif" }.to_owned() }
}
