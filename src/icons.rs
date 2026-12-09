//! The player's own icons: small SVGs drawn on one 16 px grid, so every glyph
//! has the same weight and sits on the same centre line whatever icon theme is
//! installed. They are symbolic, so they take the colour of the text around
//! them. A name with no drawing here falls back to the icon theme.

use cosmic::widget::icon as theme_icon;

macro_rules! svg {
    ($($body:expr),+) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="black" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round">"#,
            $($body,)+
            "</svg>"
        )
    };
}

/// The star, filled for a favourite and outlined otherwise.
macro_rules! star {
    () => {
        "M8 1.9l1.85 3.75 4.1.6-2.97 2.9.7 4.1L8 11.3l-3.68 1.95.7-4.1L2.05 6.25l4.1-.6z"
    };
}

fn drawing(name: &str) -> Option<&'static str> {
    Some(match name {
        // Transport: solid, as in the prototype.
        "media-playback-start-symbolic" => svg!(r#"<path d="M4.5 2.8v10.4L13 8z" fill="black" stroke="none"/>"#),
        "media-playback-pause-symbolic" => svg!(r#"<g fill="black" stroke="none"><rect x="3.5" y="2.8" width="3" height="10.4" rx="1"/><rect x="9.5" y="2.8" width="3" height="10.4" rx="1"/></g>"#),
        "media-skip-backward-symbolic" => svg!(r#"<g fill="black" stroke="none"><rect x="2.5" y="3" width="2" height="10" rx="1"/><path d="M13.5 3v10L5.5 8z"/></g>"#),
        "media-skip-forward-symbolic" => svg!(r#"<g fill="black" stroke="none"><path d="M2.5 3v10L10.5 8z"/><rect x="11.5" y="3" width="2" height="10" rx="1"/></g>"#),
        "media-playlist-shuffle-symbolic" => svg!(r#"<path d="M2 4.5h2c3.5 0 4.5 7 8 7h2M2 11.5h2c1.2 0 2-.9 2.7-2.1M9.3 6.6C10 5.4 10.8 4.5 12 4.5h2M12 2.5l2 2-2 2M12 9.5l2 2-2 2"/>"#),
        "media-playlist-repeat-symbolic" => svg!(r#"<path d="M2.5 7.5V6.5a2 2 0 0 1 2-2h9M11.5 2.5l2 2-2 2M13.5 8.5v1a2 2 0 0 1-2 2h-9M4.5 13.5l-2-2 2-2"/>"#),
        "media-playlist-repeat-song-symbolic" => svg!(r#"<path d="M2.5 7.5V6.5a2 2 0 0 1 2-2h9M11.5 2.5l2 2-2 2M13.5 8.5v1a2 2 0 0 1-2 2h-9M4.5 13.5l-2-2 2-2"/><path d="M7.3 7.3L8.3 6.6V9.6" stroke-width="1.1"/>"#),
        // Sound and output.
        "audio-volume-high-symbolic" => svg!(r#"<path d="M2.5 6h2l3-2.5v9l-3-2.5h-2z"/><path d="M10 5.7a3.2 3.2 0 0 1 0 4.6M11.9 3.8a5.9 5.9 0 0 1 0 8.4"/>"#),
        "audio-volume-muted-symbolic" => svg!(r#"<path d="M2.5 6h2l3-2.5v9l-3-2.5h-2z"/><path d="M10.5 6.2l3.6 3.6M14.1 6.2l-3.6 3.6"/>"#),
        "audio-headphones-symbolic" => svg!(r#"<path d="M2.5 11V8.5a5.5 5.5 0 0 1 11 0V11"/><rect x="2.5" y="9.5" width="2.6" height="4" rx="1"/><rect x="10.9" y="9.5" width="2.6" height="4" rx="1"/>"#),
        "view-list-symbolic" => svg!(r#"<path d="M5.5 4h8M5.5 8h8M5.5 12h8"/><g fill="black" stroke="none"><circle cx="2.7" cy="4" r=".9"/><circle cx="2.7" cy="8" r=".9"/><circle cx="2.7" cy="12" r=".9"/></g>"#),
        // Favourites.
        "starred-symbolic" => svg!(r#"<path d=""#, star!(), r#"" fill="black"/>"#),
        "non-starred-symbolic" => svg!(r#"<path d=""#, star!(), r#""/>"#),
        "emblem-favorite-symbolic" => svg!(r#"<path d="M8 13.3S2.3 10 2.3 6.1A2.9 2.9 0 0 1 8 5a2.9 2.9 0 0 1 5.7 1.1C13.7 10 8 13.3 8 13.3z"/>"#),
        // Sidebar and kinds of thing.
        "audio-x-generic-symbolic" => svg!(r#"<path d="M6 12V3.6l7-1.5v8.4"/><circle cx="4.3" cy="12" r="1.8"/><circle cx="11.3" cy="10.5" r="1.8"/>"#),
        "video-x-generic-symbolic" => svg!(r#"<rect x="1.5" y="3.5" width="13" height="9" rx="1.5"/><path d="M6.6 6.1v3.8L9.9 8z" fill="black"/>"#),
        "media-optical-symbolic" => svg!(r#"<circle cx="8" cy="8" r="6.3"/><circle cx="8" cy="8" r="1.8"/>"#),
        "avatar-default-symbolic" => svg!(r#"<circle cx="8" cy="5.3" r="2.8"/><path d="M2.6 14a5.4 5.4 0 0 1 10.8 0"/>"#),
        "x-office-calendar-symbolic" => svg!(r#"<rect x="2" y="3" width="12" height="11" rx="1.5"/><path d="M2 6.5h12M5 1.6v2.8M11 1.6v2.8"/>"#),
        "document-open-recent-symbolic" => svg!(r#"<circle cx="8" cy="8" r="6.3"/><path d="M8 4.6V8l2.4 1.5"/>"#),
        "folder-symbolic" => svg!(r#"<path d="M1.6 4.4a1 1 0 0 1 1-1h3.3l1.6 1.6h5.9a1 1 0 0 1 1 1v6.6a1 1 0 0 1-1 1H2.6a1 1 0 0 1-1-1z"/>"#),
        "folder-music-symbolic" => svg!(r#"<path d="M1.6 4.4a1 1 0 0 1 1-1h3.3l1.6 1.6h5.9a1 1 0 0 1 1 1v6.6a1 1 0 0 1-1 1H2.6a1 1 0 0 1-1-1z"/><path d="M9 11.2V7.6l2.2-.6" stroke-width="1.1"/><circle cx="8" cy="11.2" r="1" stroke-width="1.1"/>"#),
        "network-wireless-symbolic" => svg!(r#"<path d="M2 6.6a8.5 8.5 0 0 1 12 0M4.2 8.9a5.3 5.3 0 0 1 7.6 0M6.4 11.1a2.2 2.2 0 0 1 3.2 0"/><circle cx="8" cy="13.1" r=".9" fill="black" stroke="none"/>"#),
        "preferences-system-symbolic" => svg!(r#"<circle cx="8" cy="8" r="2.1"/><path d="M6.9 1.6h2.2l.4 1.9 1.3.7 1.8-.7 1.1 1.9-1.4 1.3v1.5l1.4 1.3-1.1 1.9-1.8-.7-1.3.7-.4 1.9H6.9l-.4-1.9-1.3-.7-1.8.7-1.1-1.9 1.4-1.3V7.3L2.3 6l1.1-1.9 1.8.7 1.3-.7z"/>"#),
        "image-x-generic-symbolic" => svg!(r#"<rect x="2" y="2.5" width="12" height="11" rx="1.5"/><circle cx="5.6" cy="6" r="1.2"/><path d="M2.5 12l3.5-3.5 2.5 2.5 2-2 3.3 3.3"/>"#),
        "media-view-subtitles-symbolic" => svg!(r#"<rect x="1.5" y="3.5" width="13" height="9" rx="1.5"/><path d="M4 7h2M7.5 7H12M4 9.8h4.5M10 9.8h2"/>"#),
        // Actions.
        "list-add-symbolic" => svg!(r#"<path d="M8 3v10M3 8h10"/>"#),
        "list-remove-symbolic" => svg!(r#"<path d="M3 8h10"/>"#),
        "go-up-symbolic" => svg!(r#"<path d="M4 10l4-4 4 4"/>"#),
        "go-down-symbolic" => svg!(r#"<path d="M4 6l4 4 4-4"/>"#),
        "go-previous-symbolic" => svg!(r#"<path d="M10 4L6 8l4 4"/>"#),
        "go-next-symbolic" => svg!(r#"<path d="M6 4l4 4-4 4"/>"#),
        "pan-down-symbolic" => svg!(r#"<path d="M4.5 6.5L8 10l3.5-3.5"/>"#),
        "document-edit-symbolic" => svg!(r#"<path d="M10.4 2.6l3 3-7.9 7.9H2.5v-3z"/><path d="M8.9 4.1l3 3"/>"#),
        "edit-delete-symbolic" => svg!(r#"<path d="M2.5 4.5h11M6 4.5V2.8h4v1.7M4 4.5l.7 8.7h6.6l.7-8.7"/>"#),
        "view-fullscreen-symbolic" => svg!(r#"<path d="M2.5 6V2.5H6M10 2.5h3.5V6M13.5 10v3.5H10M6 13.5H2.5V10"/>"#),
        "view-restore-symbolic" => svg!(r#"<path d="M6 2.5V6H2.5M10 2.5V6h3.5M13.5 10H10v3.5M2.5 10H6v3.5"/>"#),
        "system-search-symbolic" => svg!(r#"<circle cx="7" cy="7" r="4.5"/><path d="M10.4 10.4L14 14"/>"#),
        "edit-clear-symbolic" => svg!(r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/>"#),
        // Window buttons.
        "lapin-window-mini" => svg!(r#"<rect x="2.5" y="4.5" width="11" height="7" rx="1" stroke-width="1"/>"#),
        "lapin-window-minimise" => svg!(r#"<path d="M3 8.5h10" stroke-width="1" stroke-linecap="butt"/>"#),
        "lapin-window-maximise" => svg!(r#"<rect x="3.5" y="3.5" width="9" height="9" rx="1" stroke-width="1"/>"#),
        "lapin-window-close" => svg!(r#"<path d="M4 4l8 8M12 4l-8 8" stroke-width="1"/>"#),
        _ => return None,
    })
}

/// The icon called `name`: the player's own drawing, or the theme's.
pub fn get(name: &str) -> theme_icon::Handle {
    match drawing(name) {
        Some(svg) => theme_icon::from_svg_bytes(svg.as_bytes()).symbolic(true),
        None => theme_icon::from_name(name).handle(),
    }
}

/// The icon called `name`, `size` pixels square.
/// The player's own app icon, in colour, for its title bar. It is built in,
/// so it shows even before the package has installed it into the icon theme.
pub fn app(size: u16) -> theme_icon::Icon {
    theme_icon::icon(theme_icon::from_svg_bytes(APP_ICON)).size(size)
}

const APP_ICON: &[u8] = include_bytes!("../data/icons/hicolor/scalable/apps/dev.lapinux.MediaPlayer.svg");

pub fn icon(name: &str, size: u16) -> theme_icon::Icon {
    get(name).icon().size(size)
}

/// The glyph on a cover with no picture. Drawn large, so its lines are thinned
/// to keep about the weight of the text around it instead of growing with it.
pub fn cover(name: &str, size: u16) -> theme_icon::Icon {
    let Some(svg) = drawing(name) else { return icon(name, size) };
    let scale = 16.0 * 1.8 / (1.3 * f32::from(size.max(16)));
    theme_icon::from_svg_bytes(thin(svg, scale).into_bytes()).symbolic(true).icon().size(size)
}

/// `svg` with every `stroke-width` multiplied by `scale`.
fn thin(svg: &str, scale: f32) -> String {
    const KEY: &str = "stroke-width=\"";
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(at) = rest.find(KEY) {
        let (head, tail) = rest.split_at(at + KEY.len());
        out.push_str(head);
        let end = tail.find('"').unwrap_or(tail.len());
        let width: f32 = tail[..end].parse().unwrap_or(1.3);
        out.push_str(&format!("{:.2}", width * scale));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    /// Every name the code asks for has a drawing, so nothing comes from the
    /// icon theme by accident.
    #[test]
    fn every_used_icon_is_drawn() {
        let src = [
            include_str!("main.rs"),
            include_str!("pages.rs"),
            include_str!("prefs.rs"),
            include_str!("radio_page.rs"),
            include_str!("menus.rs"),
        ]
        .concat();
        let mut missing = Vec::new();
        for (i, _) in src.match_indices("-symbolic\"") {
            let start = src[..i].rfind('"').unwrap() + 1;
            let name = &src[start..i + "-symbolic".len()];
            if super::drawing(name).is_none() && !missing.contains(&name) {
                missing.push(name);
            }
        }
        assert!(missing.is_empty(), "no drawing for {missing:?}");
    }

    #[test]
    fn covers_are_drawn_thinner() {
        let svg = super::thin(super::drawing("folder-music-symbolic").unwrap(), 0.5);
        assert!(svg.contains("stroke-width=\"0.65\"") && svg.contains("stroke-width=\"0.55\""));
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn app_icon_is_built_in() {
        let svg = std::str::from_utf8(super::APP_ICON).unwrap();
        assert!(svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"));
    }

    #[test]
    fn drawings_are_well_formed() {
        for name in ["starred-symbolic", "non-starred-symbolic", "lapin-window-close"] {
            let svg = super::drawing(name).unwrap();
            assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
            assert!(svg.contains(star!()) || !name.contains("starred"));
        }
    }
}
