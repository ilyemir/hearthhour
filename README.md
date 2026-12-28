# Hearthhour

A small pixel art focus timer. You pick a place, light the fire and work. The night outside moves with your timer, and when it runs out the sun comes up and your break begins.

![Knight](docs/knight.gif)

## Scenes

| Scene | While you focus | On a break | Every 10 minutes today |
| --- | --- | --- | --- |
| **Lighthouse** | The lamp turns, the keeper writes indoors | Tea next to the cat | A window lights on the far shore |
| **Knight** | A campfire burns beside an old suit of armour | Dawn falls through the arch | A rune wakes in the stones |
| **Cat** | Rain on the window, the cat sleeps | The rain stops, the cat wakes | A bulb lights on the string |
| **Station** | Snow, and a red train that comes and goes | The train waits at the platform | A lantern lights along the edge |
| **City** | Rain on the bridge, trains overhead, a delivery van on its rounds | The sky lightens and the van waits | A window lights in the tall tower |

![Station](docs/station.gif)
![City](docs/city.gif)
![Cat](docs/cat.gif)
![Lighthouse](docs/lighthouse.gif)

Some things only happen now and then. Try clicking the armour, the cat, the station clock or the van.

Each scene has its own menu frame, cursor and transition:

![Transitions](docs/transitions.gif)

## Install

You need [Rust](https://rustup.rs). On Debian or Ubuntu you also need `libasound2-dev`.

```sh
./install.sh          # build, install to ~/.local and add to the app menu
./install.sh remove   # uninstall, keeps your study log
```

Or run it in place with `cargo run --release`. It has only been tested on Linux.

## Timers

- **25/5** and **50/10**: fixed focus and break.
- **Open**: counts up and earns you one minute of break for every five you work.

If you stop a block early, the break shrinks to match. Sessions under a minute are not logged. After four still seconds the menu steps aside; move the mouse to bring it back.

## Keys

| Key | Action |
| --- | --- |
| Up, Down, Enter | Move through the menu |
| Space | Start, pause, resume |
| M | Take a break |
| B | Finish |
| D | Pick or add a subject |
| Tab | Study log |
| T | Next scene |
| S | Sound on or off |
| - / + | Lower or raise volume (or drag slider / mouse wheel) |
| 1 2 3 | Choose a timer |
| F11 | Full screen |

The mouse works for everything too.

## Your data

Everything stays on your computer, in `~/.local/share/hearthhour`. The log, `defter.tsv`, is plain text: end time, seconds, subject. If the app closes while a timer runs you lose 30 seconds at most. Set `HEARTHHOUR_DIR` to keep it elsewhere. If you used an early build called `nobet`, its folder is still used.

## Under the hood

Rust, drawn on the CPU at 12 frames a second, with no game engine or web view. The City is painted at the full resolution of your window; the other scenes use a coarser pixel grid. Names and comments in the code are in Turkish.

```sh
hearthhour --bench                                    # drawing cost of each scene
hearthhour --shot 1 out.png focus 0.5 1000 480 270 4  # one frame, no window (scene 0 to 4, last number is the scale)
```

Art and sound sources are in [CREDITS.md](CREDITS.md). The code is under the [MIT licence](LICENSE).
