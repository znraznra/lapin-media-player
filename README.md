# Lapin Media Player

A player for music and video that works offline, with internet radio when you ask
for it. It is the media player of [Lapin UX](https://github.com/znraznra/lapin-ux),
a desktop you already know how to use, and it lives here so it can be updated on
its own.

## What it does

- **Music library.** Listen Now, albums, artists, songs, genres, years, composers
  and folders, favourites, playlists and search.
- **Video.** Plays inside the window, with chapters, audio and subtitle tracks,
  playback speed, A-B repeat, and picture adjustments.
- **Radio.** Add your own stations, or find some in the
  [Radio Browser](https://www.radio-browser.info/) directory. No station list is
  built in.
- **The usual controls.** A menu bar, media keys, a mini player, a choice of
  output device, `.m3u` and `.pls` playlists, and file details with tag and cover
  editing that never writes into the original file.
- **Settings** for playback, audio, video, subtitles, the library, the network,
  keyboard and mouse, and advanced options. It follows the system's light or dark
  theme.

Nothing leaves your computer until you ask for it: playing a station, opening a
web address, searching or updating from the station directory, or adding or
saving a station that has a logo.

The mpv engine does the playing. The player keeps its own mpv settings, so your
own mpv setup is never changed.

## Install

Lapin UX builds from before the move to this repository include the player.
Update Lapin UX first, since its new build leaves the player out, and then
install this package. Prebuilt packages from Lapin's own package repository
aren't published yet.

To build the package yourself on Arch Linux:

```sh
git clone https://github.com/znraznra/lapin-media-player.git
cd lapin-media-player/packaging/arch
makepkg -si
```

`makepkg -s` installs what the build and the player need. Remove it with
`sudo pacman -R lapin-media-player`. Your settings stay in
`~/.config/dev.lapinux.MediaPlayer`.

## For developers

```sh
cargo build
cargo test
```

A plain `cargo build` uses the libraries as published. The package build also
applies Lapin UX's patches (screen readers, text contrast, drag and drop) to a
private cargo home, so test those through `makepkg`.

The window, title bar and slider widgets and the crash log come from the
`lapin-ux-ui` and `lapin-ux-core` crates in Lapin UX. `Cargo.toml` pins both to
one commit, and the patches are taken from that same commit, so move the two
revisions together.

How the player works, and what still needs testing on real hardware, is in
[docs/technical.md](docs/technical.md).

## Licence

MIT, see [LICENSE](LICENSE). The program also includes the GPL-3.0-only Lapin UX
crates, so the GPL-3.0 terms apply to what is built with them. Third-party parts
and trademarks are listed in [CREDITS.md](CREDITS.md).
