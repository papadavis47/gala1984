# Gala 1984

Two original fixed-screen arcade shooters in one Rust and Bevy app. No ROMs or external game assets are needed.

* **Star Drift**: line up each shot before firing. Only one laser can be in flight at once. Enemies peel off a sliding formation one at a time.
* **Twin Relay**: hold fire against a pulsing formation and paired dives. Shoot a gold ship marked `+` to link a second fighter. The pair survives between waves and absorbs one hit before you lose a life.

Each run starts with three lives. Shoot a ship in formation for 100 points or during a dive for 300. Clear the formation to advance to a faster wave.

## Run on Linux

Install [stable Rust](https://rustup.rs/), a Vulkan driver for your GPU, and X11 or XWayland. On Debian or Ubuntu, install the development packages and run from this directory:

```sh
sudo apt install build-essential pkg-config libasound2-dev libudev-dev libxkbcommon-x11-0 libx11-dev libxi-dev libxcursor-dev libxrandr-dev
cargo run --locked
```

Use `cargo run --release --locked` for an optimized build. Run `cargo test --locked` for the simulation tests. The same Cargo commands target Windows and macOS with a native Rust toolchain. Only Linux has been tested.

## Controls

| Keys | Action |
| --- | --- |
| Up / Down, then Enter | Select and start a game |
| 1 / 2 | Start Star Drift / Twin Relay directly from the menu |
| Left / Right or A / D | Move |
| Space | Fire (hold to repeat) |
| P | Pause or resume |
| Enter after game over | Retry the same game |
| Esc | Return to the menu, or quit from the menu |

## License

Gala 1984 is available under the [MIT License](LICENSE).
