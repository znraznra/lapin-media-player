# Radio

[Back to the technical reference](../TECHNICAL.md)

## Radio

- There are no built-in stations. Add one with a name, a stream address, and an optional genre and logo (a picture address or a file, PNG or JPEG), or import `.m3u` or `.json`. Both formats can be exported. Saved stations can be edited, deleted, made favourites and reordered (the move buttons are hidden while a filter is typed).
- **Find stations** searches [radio-browser.info](https://www.radio-browser.info/) by name, genre and country. Its homepage states that the data is public domain and the software GPL. The directory is contacted only when you press Search, Show more or the update button, with a User-Agent that holds the player's name and version and nothing else. A result can be played without saving it, or added.
- Updating brings the stations that came from the directory up to date and keeps their order and favourites. A station the directory no longer lists is kept as it was. One it still lists but whose address now fails the address check below is removed, and the note says how many were. Stations that share one address are each checked and updated; only search results leave out repeats. Editing the name, address, genre or logo of such a station detaches it, so updates leave it alone.
- A station that had played and then stops is tried again after 2, 5, 10, 20 and 30 seconds. One that never played is not retried, and a notice says it could not be played. A station that played for a minute gets all the tries again.
- Directory requests and logo downloads go through `curl` (a package dependency) with `.curlrc` ignored, size and time limits, and HTTPS only for the directory. Logos are fetched when you add, save or update a station and kept in `~/.config/dev.lapinux.MediaPlayer/logos/`, so opening the player contacts nothing. Search results show no logos.
- These checks apply to what the directory sends (search results and updates), not to addresses you type or import. Directory addresses that are not public http or https addresses are left out. Host names are looked up when a list is made, and a station or logo whose name points at a private address is dropped; on an update a refused logo is not replaced by the saved one. A name that cannot be looked up (an error, or no answer within 5 seconds) keeps its address, and a name that changes its answer afterwards is not caught.


