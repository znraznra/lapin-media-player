# Settings

[Back to the technical reference](../TECHNICAL.md)

## Settings

Settings is the last item in the sidebar, and Edit > Preferences opens it too. Its pages are listed on the left, with the chosen page beside them. Everything is kept in `settings.json` in the player's own folder, and nothing is shared with another app. Changes reach both engines while they run, unless noted.

- **Playback.** "Continue long videos and recordings where you stopped" covers files on this computer of ten minutes or more, never web addresses or stations. Stopping in the first 30 s changes nothing, stopping in the last 30 s forgets the place. The places are kept in `positions.json`. Also the speed new files start at (50% to 200%), volume matching with ReplayGain (off, per song, per album) and "Clear what I have played", which forgets the places too.
- **Audio.** Sound output, speakers (Automatic, Stereo, Mono, 5.1, 7.1), "Make quiet and loud parts more even" (the `dynaudnorm` filter with a short window, `f=100:g=9:p=0.9`, so the sound is at full level about half a second after a start, seek or station change; the filter's defaults look 15 seconds around and left the sound almost silent that long), and the equaliser: "Use the equaliser" turns on ten bands from -12 to +12 dB, each a vertical slider that moves in 2 dB steps, and "Set every band flat" puts them back to zero. Drags are ignored while the equaliser is off. "Preset" offers twelve ready-made settings (Flat, More bass, More treble, Vocal, Spoken word, Rock, Pop, Jazz, Classical, Electronic, Hip-hop, Acoustic); picking one sets the bands and turns the equaliser on, and the list shows "Custom" while the bands match none. Under "Effects" are two sliders that start at Off: "Virtualizer" widens stereo in 10% steps up to 100% (`extrastereo` and `stereowiden`), and "Bass boost" raises the low end in 2 dB steps up to +12 dB (the `bass` filter at 100 Hz). Whenever a band, the bass boost or the virtualizer raises the sound, the chain ends in `alimiter` (limit 0.95, no make-up gain) so it cannot clip.
- **Video.** The graphics card switch, "Smooth interlaced video", scaling, picture shape and the five colour values new files start from, and screenshots: the folder (Pictures/Screenshots unless you choose another) and PNG or JPEG.
- **Subtitles.** Use the system font, size, height on screen, text encoding, and adding subtitle files found next to a video.
- **Library.** The folders with your music and videos (add, remove, look again), reading titles from the files and showing album pictures.
- **Network.** Read-ahead memory (Normal 150 MiB, Large 512 MiB, Small 32 MiB) and the name sent to servers (user agent). A cleared name takes full effect at the next start.
- **Keyboard and mouse.** What a double click and the mouse wheel on the picture do, and a list of the keys that work while the picture is shown inside the window, each with Change and Reset. A key does one thing, so giving it to one action takes it from another. Escape always leaves full screen.
- **Advanced.** Extra engine options as `name=value` lines. "Copy my mpv settings" reads the options in your `mpv.conf` up to the first profile and copies those the player accepts. The file is only read. Options the player depends on, or that load other code or write files, are refused. A removed option takes effect at the next start.
- **Screenshots** are taken from the View menu, the video right-click menu or the screenshot key. The file is named after the title and the time in the video, and an existing file is never replaced.


