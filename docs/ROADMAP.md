# Roadmap

[Back to the README](../README.md) · [Technical reference](TECHNICAL.md) · [Work log](WORKLOG.md)

The player is feature complete for what it ships. Most of the work left is checking on real hardware (see [testing status](technical/testing-status.md)).

## Still to build

- **Always on top.** No way for an app to ask for it was found (Wayland has no such request), so the View menu does not offer it.

Built since the first release, and waiting for a real display and speakers: the audio equaliser (Settings, Audio: ten bands, plus or minus 12 dB) and gapless playback (the next song is handed to the engine shortly before the current one ends).

## Waiting for a real display

- Music pages, video in the window, menus and tags, settings, radio, and the experimental direct route. Each list is in [testing status](technical/testing-status.md).
