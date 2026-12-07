# Work log

[Back to the README](../README.md) · [Roadmap](ROADMAP.md)

The days the player was worked on, taken from the commit history of `main`. Lapin Media Player began as Lapin UX's media player (znraznra/lapin-ux#222) and moved to this repository with its history.

| Day | What moved | Phase |
|---|---|---|
| Mon 23 Nov 2026 | First stage: music, radio and video on an mpv engine. Media keys and MPRIS, playback inhibit, favourite songs, output device, mini player. Native file dialogs through the portal. Tags and album pictures, Settings page, video playlist panel. Video plays inside the window through libmpv, with a control bar, full screen and a graphics card switch. Audio and subtitle menus, external subtitle files, subtitle delay and size, playback speed, A-B loop, chapter and video track menus. | Build |
| Tue 24 Nov 2026 | Station star on every route, saved output only if listed, non-UTF-8 paths. Private socket folder, stream keys kept out of `plays.json`. Covers retried after a day. Mute and output device reach the video engine. | Build |
| Sun 29 Nov 2026 | Socket folder only if this process created it. Embedded video review findings fixed. | Build |
| Mon 30 Nov 2026 | Picture controls for video. mpv as a build dependency. Startup, fallback and render review findings. Playing item kept apart from the queue. Music pages and playlists in the sidebar. Full menus, video right-click menu, properties and tags. Settings pages, screenshots and resume. Album order and album artists. Internet radio with the Radio Browser directory. Video sent straight to the screen as an experimental, off-by-default route. | Build |
| Mon 7 Dec 2026 | MIT licence, own README and build files. Repository layout follows Lapin UX: contributing and security guides, templates, technical reference split into area files. | Docs |
