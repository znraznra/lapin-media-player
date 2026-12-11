// SPDX-License-Identifier: GPL-3.0-only
//! The music engine. Music, radio and the video fallback play through libmpv in
//! this process (see `video::audio_subscription`), so no separate `mpv` program
//! runs. libmpv reads `~/.config/dev.lapinux.Leapy/mpv/` only, never the
//! user's own mpv settings. This file holds the commands and events both engines
//! share.

use std::path::PathBuf;

use cosmic::iced::Subscription;
use serde_json::{Value, json};
use tokio::sync::mpsc;

/// What a track of the playing file carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Audio,
    Subtitle,
    Video,
}

/// One audio, subtitle or video track of the file that is playing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: i64,
    pub kind: TrackKind,
    pub title: String,
    pub lang: String,
    pub selected: bool,
}

/// What the player tells the window.
#[derive(Debug, Clone)]
pub enum Event {
    /// mpv is running; commands can be sent through the handle.
    Ready(Engine),
    Pause(bool),
    Time(f64),
    Duration(f64),
    Volume(f64),
    Mute(bool),
    Speed(f64),
    /// The chapters of the file: title and start time in seconds (video only).
    Chapters(Vec<(String, f64)>),
    /// The chapter that is playing, counted from 0; -1 before the first one (video only).
    Chapter(i64),
    /// One end of the A-B loop was set or cleared (`false` is A, `true` is B; video only).
    LoopPoint(bool, bool),
    /// `media-title`, or the stream's own title when it sends one.
    Title(String),
    Artist(String),
    Album(String),
    /// The station's current song (ICY title).
    StreamTitle(String),
    /// A picture or video track is playing (mpv opens its own video window).
    HasVideo(bool),
    /// The turn the video's pictures carry, in degrees clockwise (video engine only).
    FrameRotation(u16),
    /// The turn the video file itself asks for, in degrees clockwise.
    TrackRotation(u16),
    /// The audio and subtitle tracks of the file (video engine only).
    Tracks(Vec<Track>),
    /// The sound outputs mpv can use: (name, description).
    Devices(Vec<(String, String)>),
    /// The output in use (mpv's `audio-device` name).
    Device(String),
    /// mpv began opening a file. A file-end that arrives before this belongs to
    /// the file that was playing before.
    Started,
    Loaded,
    /// mpv refused a command that carried an id (see `Engine::seek_to`).
    Rejected { id: u64, why: String },
    /// The screenshot asked for is written.
    ShotSaved,
    /// A value for the statistics: (mpv property, text to show).
    Stat(String, String),
    /// The file ended by itself (`error` is mpv's reason when it failed).
    Ended { error: Option<String> },
    Failed(String),
}

/// Sends commands to mpv. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Engine {
    tx: mpsc::UnboundedSender<(Vec<Value>, Option<u64>)>,
}

/// `request_id` of the first option from the Advanced page; each later one counts
/// up from it, so every id from here to [`SHOT_ID`] belongs to one of them.
pub const OPTION_ID: u64 = 8000;
/// `request_id` of a screenshot.
pub const SHOT_ID: u64 = 9000;
/// `request_id` of seeks, so a refused seek (a stream that cannot seek) is told apart.
pub const SEEK_ID: u64 = 9001;
/// `request_id` of adding a subtitle file, so a file that cannot be read is reported.
pub const SUB_ID: u64 = 9002;
/// `request_id` of the first picture filter (turn and colours); each later one
/// counts up from it, so every id from here on belongs to a filter.
pub const FILTER_ID: u64 = 9003;

impl Engine {
    /// A handle plus the receiving end, for an engine that is not the mpv process (the embedded video one).
    pub fn channel() -> (Engine, mpsc::UnboundedReceiver<(Vec<Value>, Option<u64>)>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Engine { tx }, rx)
    }
    pub fn command(&self, args: Vec<Value>) {
        let _ = self.tx.send((args, None));
    }
    fn command_with_id(&self, args: Vec<Value>, id: u64) {
        let _ = self.tx.send((args, Some(id)));
    }
    pub fn load(&self, target: &str) {
        self.command(vec![json!("loadfile"), json!(target), json!("replace")]);
    }
    /// Queues a file behind the one that is playing, so the engine can go on to
    /// it without a gap.
    pub fn preload(&self, target: &str) {
        self.command(vec![json!("loadfile"), json!(target), json!("append")]);
    }
    /// Takes back a file queued with `preload`, leaving the one that plays.
    pub fn drop_preload(&self) {
        self.command(vec![json!("playlist-clear")]);
    }
    pub fn stop(&self) {
        self.command(vec![json!("stop")]);
    }
    pub fn set(&self, name: &str, value: Value) {
        self.command(vec![json!("set_property"), json!(name), value]);
    }
    /// Set an option from text, and be told under `id` if the engine does not take it.
    pub fn set_option(&self, name: &str, value: &str, id: u64) {
        self.command_with_id(vec![json!("set_property"), json!(name), json!(value)], id);
    }
    /// Write the picture of the video, without subtitles or other text, to `path`.
    pub fn screenshot(&self, path: &str) {
        self.command_with_id(vec![json!("screenshot-to-file"), json!(path), json!("video")], SHOT_ID);
    }
    pub fn seek_to(&self, seconds: f64) {
        self.command_with_id(vec![json!("seek"), json!(seconds), json!("absolute")], SEEK_ID);
    }
    pub fn seek_by(&self, seconds: f64) {
        self.command_with_id(vec![json!("seek"), json!(seconds), json!("relative")], SEEK_ID);
    }
    pub fn toggle(&self, name: &str) {
        self.command(vec![json!("cycle"), json!(name)]);
    }
    /// Add a subtitle file to what is playing and show it.
    pub fn add_subtitle(&self, path: &str) {
        self.command_with_id(vec![json!("sub-add"), json!(path), json!("select")], SUB_ID);
    }
    /// Replace the video filters with this one; empty removes them.
    pub fn set_filter(&self, filter: &str, seq: u64) {
        self.command_with_id(vec![json!("set_property"), json!("vf"), json!(filter)], FILTER_ID + seq);
    }
}

pub fn config_dir() -> PathBuf {
    config_base().join("dev.lapinux.Leapy")
}

fn config_base() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// Moves the folder saved under the player's old app ID, so settings, playlists,
/// stations and history carry over. Call before anything reads `config_dir`.
pub fn migrate_config_dir() {
    if let Err(error) = migrate_in(&config_base()) {
        eprintln!("Could not move the old settings folder: {error}");
    }
}

/// A folder already saved under the new name is never touched.
fn migrate_in(base: &std::path::Path) -> std::io::Result<()> {
    let (old, new) = (base.join("dev.lapinux.MediaPlayer"), base.join("dev.lapinux.Leapy"));
    if old.is_dir() && !new.exists() { std::fs::rename(old, new) } else { Ok(()) }
}

#[cfg(test)]
mod migrate_tests {
    use super::migrate_in;

    #[test]
    fn the_old_folder_moves_once_and_never_overwrites() {
        let base = std::env::temp_dir().join(format!("leapy-migrate-{}", std::process::id()));
        let (old, new) = (base.join("dev.lapinux.MediaPlayer"), base.join("dev.lapinux.Leapy"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("settings.json"), "old").unwrap();
        migrate_in(&base).unwrap();
        assert!(!old.exists());
        assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "old");

        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("settings.json"), "stale").unwrap();
        migrate_in(&base).unwrap();
        assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "old");
        std::fs::remove_dir_all(base).unwrap();
    }
}

pub(crate) fn property(name: &str, data: &Value) -> Vec<Event> {
    let num = data.as_f64();
    match name {
        "pause" => data.as_bool().map(Event::Pause).into_iter().collect(),
        "mute" => data.as_bool().map(Event::Mute).into_iter().collect(),
        "time-pos" => vec![Event::Time(num.unwrap_or(0.0))],
        "duration" => vec![Event::Duration(num.unwrap_or(0.0))],
        "volume" => num.map(Event::Volume).into_iter().collect(),
        "speed" => num.map(Event::Speed).into_iter().collect(),
        "media-title" => vec![Event::Title(data.as_str().unwrap_or("").to_string())],
        "audio-device" => vec![Event::Device(data.as_str().unwrap_or("auto").to_string())],
        "audio-device-list" => {
            let list = data
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|d| {
                            let name = d.get("name")?.as_str()?.to_string();
                            let desc = d.get("description").and_then(Value::as_str).unwrap_or(&name).to_string();
                            Some((name, desc))
                        })
                        .collect()
                })
                .unwrap_or_default();
            vec![Event::Devices(list)]
        }
        // `vid` is a track number while a video or cover picture shows, false otherwise.
        "vid" => vec![Event::HasVideo(data.as_i64().is_some())],
        "metadata" => {
            let mut out = Vec::new();
            if let Some(map) = data.as_object() {
                // mpv spells tag names however the file did.
                let get = |key: &str| {
                    map.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).and_then(|(_, v)| v.as_str()).unwrap_or("").to_string()
                };
                out.push(Event::Artist(get("artist")));
                out.push(Event::Album(get("album")));
                out.push(Event::StreamTitle(get("icy-title")));
            } else {
                out.extend([Event::Artist(String::new()), Event::Album(String::new()), Event::StreamTitle(String::new())]);
            }
            out
        }
        n if super::info::STATS.iter().any(|(s, _)| *s == n) => vec![Event::Stat(n.into(), super::info::stat_text(data))],
        _ => Vec::new(),
    }
}

/// The music engine: libmpv runs in this process on its own thread.
pub fn subscription() -> Subscription<Event> {
    crate::video::audio_subscription()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_properties() {
        assert!(matches!(property("pause", &json!(true)).as_slice(), [Event::Pause(true)]));
        assert!(matches!(property("time-pos", &json!(12.5)).as_slice(), [Event::Time(t)] if (*t - 12.5).abs() < 1e-9));
        // No data: the file closed, the position is back at the start.
        assert!(matches!(property("time-pos", &Value::Null).as_slice(), [Event::Time(t)] if *t == 0.0));
        assert!(property("no-such-property", &json!(1)).is_empty());
    }

    #[test]
    fn tags_in_any_case_and_station_title() {
        let e = property("metadata", &json!({"ARTIST": "A", "album": "B", "icy-title": "A - Song"}));
        assert!(matches!(&e[0], Event::Artist(a) if a == "A"));
        assert!(matches!(&e[1], Event::Album(a) if a == "B"));
        assert!(matches!(&e[2], Event::StreamTitle(a) if a == "A - Song"));
        let e = property("metadata", &Value::Null);
        assert!(matches!(&e[2], Event::StreamTitle(a) if a.is_empty()));
    }

    #[test]
    fn video_track() {
        assert!(matches!(property("vid", &json!(1)).as_slice(), [Event::HasVideo(true)]));
        assert!(matches!(property("vid", &json!(false)).as_slice(), [Event::HasVideo(false)]));
    }

    #[test]
    fn output_devices() {
        let list = json!([{"name": "auto", "description": "Autoselect device"}, {"name": "pipewire/alsa_output.x", "description": "Speakers"}]);
        match property("audio-device-list", &list).as_slice() {
            [Event::Devices(d)] => {
                assert_eq!(d.len(), 2);
                assert_eq!(d[1], ("pipewire/alsa_output.x".to_string(), "Speakers".to_string()));
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(matches!(property("audio-device", &json!("auto")).as_slice(), [Event::Device(d)] if d == "auto"));
    }
}
