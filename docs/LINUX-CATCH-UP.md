# Linux on iced

Written 2026-12-12 on the branch `linux-iced-port`. Delete this file once the
checks below are done on real hardware. The Linux build compiles and its unit
tests pass; **none of it has been run on a screen.**

## What changed

Linux now uses iced 0.14 like the Windows build (see the exception in `CLAUDE.md`).

- `Cargo.toml` no longer names libcosmic, `lapin-ux-core`, `lapin-ux-ui` or the
  Wayland crates. The three stand-in crates in `windows/` serve both systems.
- `packaging/arch/PKGBUILD` takes nothing from Lapin UX and applies no patches.
  libmpv is no longer linked; the player loads it (`src/mpv_ffi.rs`).
- One copy runs through a socket in `$XDG_RUNTIME_DIR` (`src/handover_unix.rs`).
  A second launch hands its files to the first.
- Window edges are grips that start the window system's resize. File dialogs go
  through the desktop portal. The popups use the rabbit icon too; the SVG in
  `data/icons` is the source of the Windows icon, so both already match.

## Dropped

- Screen readers, on purpose.
- The Wayland video route (`src/direct.rs`) and its "Send video straight to the
  screen" switch, on purpose. Video is drawn by mpv's own renderer.
- Not decided separately: the crash report file and sound cues (they came from
  `lapin-ux-core`), and COSMIC's accent colour and tiling flag.

## Check on Linux

- [ ] `cd packaging/arch && makepkg -f` builds and the tests pass.
- [ ] libmpv is found in `/usr/lib/leapy/lib`; `mpv.log` has no load error.
- [ ] The window opens on Wayland and X11 with the rabbit icon and resizes from
      every edge; the mini player switch works both ways and the window
      really shrinks to the mini player (760 by 150) and grows back.
- [ ] A second launch (`leapy song.mp3`, "Open with") plays in the running copy;
      files picked together join the queue; a stale socket after `kill -9` is
      replaced.
- [ ] File dialogs show the right types, including capital endings (`SONG.MP3`).
- [ ] Video in the window and in full screen, with the graphics card switch on and
      off; music, radio, MPRIS, media keys, Trash, Show in folder, File types.
- [ ] The theme follows the desktop's light or dark mode: at start (set the
      desktop to light first) and while the player runs. It is read from the
      desktop portal (`color-scheme`) and COSMIC's `is_dark` file, never written.
- [ ] The subtitle font in mpv is the desktop's interface font (portal key
      `org.gnome.desktop.interface font-name`), "sans-serif" without a portal.
- [ ] Ellipsis on long titles, small windows float at a fixed size, quitting
      saves positions and settings, large libraries are watched without trouble.

## Left to do

- The icon's alternative text in `README.md` still describes the old film strip.
- The stand-in crates keep the folder name `windows/`.
