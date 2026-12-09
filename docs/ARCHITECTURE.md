# How it fits together

[Back to the README](../README.md) · [Technical reference](TECHNICAL.md)

Lapin Media Player is a single Rust program built on the Lapin UX crates (`lapin-ux-ui` for the widgets and `lapin-ux-core` for shared logic). It plays through two engines:

- **libmpv inside the process** for music, radio and the video fallback. A thread named `lapin-audio` owns a libmpv handle with no picture. No separate `mpv` program runs. A codec crash inside libmpv closes the whole window; that is the accepted trade-off.
- **libmpv inside the process** for video in the window. A thread named `lapin-video` owns the mpv handle and the render context.

Both engines report through the same event type, so the rest of the player does not care which one is playing. The MPRIS service (`mpris.rs`) and the window are the only owners of playback state.

Details for each part are in the [technical reference](TECHNICAL.md).
