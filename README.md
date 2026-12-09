# Lapin Media Player

A player for music and video that works offline, with internet radio when you ask for it. It is the media player of [Lapin UX](https://github.com/znraznra/lapin-ux), a desktop you already know how to use, and it lives in this repository so it can be updated on its own.

[Documentation](docs/TECHNICAL.md) · [Architecture](docs/ARCHITECTURE.md) · [Roadmap](docs/ROADMAP.md) · [Work log](docs/WORKLOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Features

- **Music library.** Listen Now, albums, artists, songs, genres, years, composers and folders, favourites, playlists and search.
- **Video.** Plays inside the window, with chapters, audio and subtitle tracks, playback speed, A-B repeat, and picture adjustments.
- **Radio.** Add your own stations, or find some in the [Radio Browser](https://www.radio-browser.info/) directory. No station list is built in.
- **The usual controls.** A menu bar, media keys, a mini player, a choice of output device, `.m3u` and `.pls` playlists, and file details with tag and cover editing that never writes into the original file.
- **Settings** for playback, audio, video, subtitles, the library, the network, keyboard and mouse, and advanced options. It follows the system's light or dark theme.

Nothing leaves your computer until you ask for it: playing a station, opening a web address, searching or updating from the station directory, or adding or saving a station that has a logo.

The mpv engine does the playing. The player keeps its own mpv settings, so your own mpv setup is never changed.

## Quick start

Lapin UX builds from before the move to this repository include the player. Update Lapin UX first, since its new build leaves the player out, and then install this package. Prebuilt packages from Lapin's own package repository aren't published yet.

To build the package yourself on Arch Linux:

```sh
git clone https://github.com/znraznra/lapin-media-player.git
cd lapin-media-player/packaging/arch
makepkg -si
```

`makepkg -s` installs what the build and the player need. Remove it with `sudo pacman -R lapin-media-player`. Your settings stay in `~/.config/dev.lapinux.MediaPlayer`.

For development:

```sh
cargo build
cargo test
```

A plain `cargo build` uses the libraries as published. The package build also applies Lapin UX's patches (screen readers, text contrast, drag and drop) to a private cargo home, so test those through `makepkg`.

The title bar label, slider widgets and the crash log come from the `lapin-ux-ui` and `lapin-ux-core` crates in Lapin UX. `Cargo.toml` pins both to one commit, and the patches are taken from that same commit, so move the two revisions together.

## Documentation

| Document | What it covers |
|---|---|
| [Technical reference](docs/TECHNICAL.md) | How the player is built, with one file per area under [`docs/technical/`](docs/technical/) |
| [Architecture](docs/ARCHITECTURE.md) | The two engines, the shared event type, and who owns playback state |
| [Roadmap](docs/ROADMAP.md) | What is still to build, and what needs a real display to test |
| [Work log](docs/WORKLOG.md) | The days the player was worked on, from the commit history |
| [Testing](TESTING.md) | How to check a change before a pull request |
| [Credits](CREDITS.md) | Third-party parts and trademarks |

## Get involved

- Report a bug or ask for a feature with the [issue templates](https://github.com/znraznra/lapin-media-player/issues/new/choose).
- Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.
- Report a security problem privately, as described in [SECURITY.md](SECURITY.md).
- Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Copyright © 2026 Znra. Released under the GNU General Public License, version 3 only (GPL-3.0-only), see [LICENSE](LICENSE). The Lapin UX crates it builds on are under the same licence. Third-party parts and trademarks are listed in [CREDITS.md](CREDITS.md).
