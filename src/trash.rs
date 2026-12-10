// SPDX-License-Identifier: GPL-3.0-only
//! Moving music files to the Trash, the way a file manager does it: the file
//! goes to `Trash/files` and a note with its old place goes to `Trash/info`,
//! so it can be put back. Nothing is erased here.
//!
//! A file on the home drive goes to the home Trash. A file on another drive
//! goes to that drive's own Trash, as the freedesktop trash spec says, because
//! a file cannot be renamed across drives.

use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

/// The Trash folder of the user's data, as the freedesktop trash spec names it.
fn trash_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".local/share")).join("Trash")
}

/// Moves a file on this computer to the Trash.
pub fn move_to_trash(file: &Path) -> Result<(), String> {
    if !file.is_absolute() {
        return Err("the file's place is not known".into());
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let home = trash_dir();
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let home_drive = std::fs::metadata(&home).map_err(|e| e.to_string())?.dev();
    let file_drive = std::fs::metadata(file).map_err(|e| e.to_string())?.dev();
    if file_drive == home_drive {
        return move_into(&home, &encode_path(file), file, now);
    }
    let top = drive_top(file, file_drive);
    let relative = file.strip_prefix(&top).map_err(|_| "the file is not on its drive".to_string())?;
    let trash = drive_trash_dir(&top)?;
    move_into(&trash, &encode_path(relative), file, now)
}

/// The top folder of the drive a file is on: the highest folder above it that is
/// still on the same drive.
fn drive_top(file: &Path, drive: u64) -> PathBuf {
    let mut top = file.parent().unwrap_or(Path::new("/")).to_path_buf();
    while let Some(up) = top.parent() {
        match std::fs::metadata(up) {
            Ok(m) if m.dev() == drive => top = up.to_path_buf(),
            _ => break,
        }
    }
    top
}

/// The Trash of another drive, as the freedesktop spec sets it out: `.Trash/<uid>`
/// when the drive's `.Trash` is a sticky folder that is not a link, otherwise
/// `.Trash-<uid>` at the top of the drive. Both are created if missing.
fn drive_trash_dir(top: &Path) -> Result<PathBuf, String> {
    let uid = current_uid()?;
    let shared = top.join(".Trash");
    if let Ok(meta) = std::fs::symlink_metadata(&shared) {
        if meta.is_dir() && meta.mode() & 0o1000 != 0 {
            let own = shared.join(uid.to_string());
            ensure_private_dir(&own)?;
            return Ok(own);
        }
    }
    let own = top.join(format!(".Trash-{uid}"));
    ensure_private_dir(&own)?;
    Ok(own)
}

/// Creates a folder only the user can open. An existing one is kept as it is.
fn ensure_private_dir(path: &Path) -> Result<(), String> {
    match std::fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// The user's id, read from the owner of this process's folder under /proc.
fn current_uid() -> Result<u32, String> {
    std::fs::metadata("/proc/self").map(|m| m.uid()).map_err(|e| e.to_string())
}

/// Moves `file` into the Trash folder `trash`. `info_path` is what the note
/// records as the file's old place: absolute on the home drive, relative to the
/// drive's top folder on other drives.
fn move_into(trash: &Path, info_path: &str, file: &Path, now: u64) -> Result<(), String> {
    let name = file.file_name().ok_or("the file has no name")?.to_string_lossy().into_owned();
    let files = trash.join("files");
    let info = trash.join("info");
    std::fs::create_dir_all(&files).and_then(|()| std::fs::create_dir_all(&info)).map_err(|e| e.to_string())?;
    // a name already in the Trash gets a number, as the file manager gives it
    for n in 0.. {
        let candidate = if n == 0 { name.clone() } else { format!("{name}.{n}") };
        let note = info.join(format!("{candidate}.trashinfo"));
        let body = format!("[Trash Info]\nPath={info_path}\nDeletionDate={}\n", iso_time(now));
        // creating the note reserves the name; a clash just tries the next number
        let mut out = match std::fs::OpenOptions::new().write(true).create_new(true).open(&note) {
            Ok(out) => out,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        };
        let target = files.join(&candidate);
        if target.exists() {
            drop(out);
            let _ = std::fs::remove_file(&note);
            continue;
        }
        let moved = out.write_all(body.as_bytes()).and_then(|()| std::fs::rename(file, &target));
        if let Err(e) = moved {
            let _ = std::fs::remove_file(&note);
            return Err(e.to_string());
        }
        return Ok(());
    }
    unreachable!("the loop returns once a name is free")
}

/// A path as the trash spec writes it: percent-encoded, with `/` kept.
fn encode_path(path: &Path) -> String {
    let mut out = String::new();
    for b in path.to_string_lossy().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The time as `YYYY-MM-DDThh:mm:ss`, in UTC (the trash shows it only as a date).
fn iso_time(secs: u64) -> String {
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    // the civil date from a day count since 1970 (proleptic Gregorian)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("lapin-trash-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn times_and_paths_are_written_as_the_spec_has_them() {
        assert_eq!(iso_time(0), "1970-01-01T00:00:00");
        assert_eq!(iso_time(1_700_000_000), "2023-11-14T22:13:20");
        assert_eq!(encode_path(Path::new("/music/Å b/a&c.flac")), "/music/%C3%85%20b/a%26c.flac");
    }

    #[test]
    fn a_file_goes_to_the_trash_with_a_note_and_a_clash_gets_a_number() {
        let root = scratch("home");
        let trash = root.join("Trash");
        let music = root.join("music");
        std::fs::create_dir_all(&music).unwrap();
        let first = music.join("song.mp3");
        std::fs::write(&first, b"one").unwrap();
        move_into(&trash, &encode_path(&first), &first, 0).unwrap();
        assert!(!first.exists());
        assert_eq!(std::fs::read(trash.join("files/song.mp3")).unwrap(), b"one");
        let note = std::fs::read_to_string(trash.join("info/song.mp3.trashinfo")).unwrap();
        assert!(note.starts_with("[Trash Info]\nPath="));
        // the same name again goes to a numbered copy, and keeps both
        std::fs::write(&first, b"two").unwrap();
        move_into(&trash, &encode_path(&first), &first, 0).unwrap();
        assert_eq!(std::fs::read(trash.join("files/song.mp3.1")).unwrap(), b"two");
        assert!(move_into(&trash, "", &music.join("gone.mp3"), 0).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn another_drive_uses_its_own_trash_folder() {
        let root = scratch("drive");
        // no shared Trash folder: the drive gets `.Trash-<uid>`
        let plain = root.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        let dir = drive_trash_dir(&plain).unwrap();
        assert_eq!(dir.parent(), Some(plain.as_path()));
        assert!(dir.file_name().unwrap().to_string_lossy().starts_with(".Trash-"));
        assert!(dir.is_dir());
        assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);

        // a sticky `.Trash` folder gets the user's own folder inside it
        let sticky = root.join("sticky");
        std::fs::create_dir_all(sticky.join(".Trash")).unwrap();
        std::fs::set_permissions(sticky.join(".Trash"), std::fs::Permissions::from_mode(0o1777)).unwrap();
        let inside = drive_trash_dir(&sticky).unwrap();
        assert_eq!(inside.parent(), Some(sticky.join(".Trash").as_path()));
        assert!(inside.is_dir());

        // a file on that drive is recorded by its place from the drive's top
        let file = sticky.join("music/song.mp3");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"three").unwrap();
        let relative = file.strip_prefix(&sticky).unwrap();
        move_into(&inside, &encode_path(relative), &file, 0).unwrap();
        assert!(!file.exists());
        assert_eq!(std::fs::read(inside.join("files/song.mp3")).unwrap(), b"three");
        let note = std::fs::read_to_string(inside.join("info/song.mp3.trashinfo")).unwrap();
        assert!(note.contains("Path=music/song.mp3\n"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
