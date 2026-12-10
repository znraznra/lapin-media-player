// SPDX-License-Identifier: GPL-3.0-only
//! Desktop settings that libcosmic reads from its configuration. Windows has
//! no such store in this port, so the defaults are used.

/// The interface font, as libcosmic's configuration gives it.
pub struct InterfaceFont {
    /// The family's name.
    pub family: String,
}

/// The interface font: Windows' own interface font, by name.
pub fn interface_font() -> InterfaceFont {
    InterfaceFont { family: "Segoe UI".to_owned() }
}
