<div align="center">

<img src="./assets/hero-banner.webp" alt="Two travelers beside a flickering campfire in a moonlit Nordic forest, captured from the running wallpaper" width="100%" />

# Emberwood Engine

**A native live wallpaper for Linux, written in Rust.**<br />
It draws a living campfire behind your desktop icons with no browser, and nearly stops when a full-screen app is on top.

[![Status](https://img.shields.io/badge/Status-Early_prototype-F08A24?style=for-the-badge&labelColor=03131B)](#status)
[![Rust](https://img.shields.io/badge/Rust-2024_edition-D9531E?style=for-the-badge&labelColor=03131B&logo=rust&logoColor=white)](./Cargo.toml)
[![wgpu](https://img.shields.io/badge/wgpu-Vulkan-2F7F95?style=for-the-badge&labelColor=03131B)](https://wgpu.rs)
[![Platform](https://img.shields.io/badge/Linux-GNOME_on_Wayland-5B8C5A?style=for-the-badge&labelColor=03131B&logo=linux&logoColor=white)](#quick-start)
[![Last commit](https://img.shields.io/github/last-commit/Otterdays/TOOL-Emberwood-Engine?style=for-the-badge&labelColor=03131B&color=F5C542)](https://github.com/Otterdays/TOOL-Emberwood-Engine/commits)

<p align="center">
  <a href="#highlights">Highlights</a> &nbsp;·&nbsp;
  <a href="#status">Status</a> &nbsp;·&nbsp;
  <a href="#how-it-works">How It Works</a> &nbsp;·&nbsp;
  <a href="#quick-start">Quick Start</a> &nbsp;·&nbsp;
  <a href="#usage">Usage</a> &nbsp;·&nbsp;
  <a href="#performance">Performance</a> &nbsp;·&nbsp;
  <a href="#project-structure">Structure</a> &nbsp;·&nbsp;
  <a href="#license">License</a>
</p>

</div>

The banner above is a recording of the wallpaper running, not a mockup.

## Highlights

| | |
|---|---|
| **Behind your icons** | Desktop icons stay visible and clickable. Clicks pass through the wallpaper. |
| **Two speeds** | The fire runs at 30 FPS and the slow-moving painting at 10, which halved GPU use. |
| **Steps aside** | Under a full-screen window it drops to about 1 FPS and 0.6% GPU. |
| **One click** | One icon starts and stops it. No terminal window. |
| **All Rust** | The engine, the controls and the background process are one program. Shaders are WGSL. |

**The goal:** an all-Rust live wallpaper app to rival [Lively Wallpaper](https://github.com/rocksdanister/lively), on Linux first and Windows later. Emberwood is its first scene.

## Status

This is early. It has been tested on one laptop, running Ubuntu 26.10 with GNOME 51.

| Part | State |
|---|---|
| Painting, breathing, head movement, wind | Working |
| Fire and hearth glow | Working |
| Pausing under full-screen windows | Working |
| Start and stop from the desktop | Working |
| Pausing under maximized windows | Not working yet ([P1](docs/performance/PROBLEMS.md)) |
| Embers, mist, fireflies, shooting stars, sound, settings | Not ported yet |
| Other wallpapers | Not supported yet |
| Several monitors | Uses the primary one |
| KDE, Hyprland, Sway, Windows | Not tested |

## How It Works

```mermaid
flowchart LR
  icon["Desktop icon"] -->|toggle| control["control.rs<br/>local socket"]
  control -->|start / stop| engine["main.rs"]
  engine -->|10 FPS| painting["Painting window<br/>full screen"]
  engine -->|30 FPS| hearth["Hearth window<br/>around the fire"]
  painting --> gnome["GNOME desktop"]
  hearth --> gnome
  gnome -.->|holds back frames<br/>when full-screen| engine
```

- **Painting:** shifts the artwork slightly to make the travelers breathe and the branches sway.
- **Hearth:** a smaller child window that adds the fire and its glow. Both layers share the same slow clock, so they line up where they meet.
- **Desktop placement:** the painting is an X11 desktop-type window, through XWayland on Wayland. GNOME keeps it below other windows.

## Quick Start

You need a recent stable [Rust](https://rustup.rs) toolchain, a working Vulkan driver, and GNOME with XWayland.

```bash
git clone https://github.com/Otterdays/TOOL-Emberwood-Engine.git
cd TOOL-Emberwood-Engine
./install.sh
```

Then double-click **Emberwood** on the desktop, or open it from the app menu. Open it again to stop it.

<details>
<summary><strong>Try it without installing</strong></summary>

```bash
cargo run --release -- --seconds 20
```

</details>

<details>
<summary><strong>Uninstall</strong></summary>

```bash
~/.local/bin/emberwood-engine stop
rm ~/.local/bin/emberwood-engine
rm ~/.local/share/applications/emberwood.desktop
rm ~/.local/share/icons/hicolor/256x256/apps/emberwood.png
rm "$(xdg-user-dir DESKTOP)/Emberwood.desktop"
```

</details>

## Usage

```bash
~/.local/bin/emberwood-engine toggle
~/.local/bin/emberwood-engine start --fps 60 --painting-fps 15
~/.local/bin/emberwood-engine status
```

| Command | Does |
|---|---|
| `start` | Start in the background |
| `status` | Print `running` or `stopped` |
| `stop` | Stop it |
| `toggle` | Start if stopped, stop if running |
| none | Run in the foreground, for development |

| Option | Default | Does |
|---|---|---|
| `--fps N` | `30` | Frame rate of the fire |
| `--painting-fps N` | `10` | Frame rate of the painting, rounded to fit evenly into `--fps` |
| `--seconds N` | off | Exit after this long |

Only one copy can run at a time. Background output goes to `~/.local/state/emberwood/engine.log`, which is replaced at each start. It does not start at login.

## Performance

Measured at 4096x2560 on Intel Iris Xe graphics, with the fire at 30 FPS:

| | One layer | Two layers (current) | Under a full-screen window |
|---|---|---|---|
| **GPU busy** | 22.7% | 11.4% | 0.6% |
| **CPU, one core** | 1.7% | 2.1% | 0.07% |
| **Graphics memory** | 177 MiB | 201 MiB | not measured |

The target is under 10% GPU while visible. GNOME's own work putting the wallpaper on screen is not included.

> [!IMPORTANT]
> Read the [performance docs](docs/performance/README.md) before changing anything that draws. They cover how to measure, [what made it faster](docs/performance/LEAPS.md), and [open problems and dead ends](docs/performance/PROBLEMS.md).

## Project Structure

```text
.
├── assets/
│   ├── forest.png         # The painting, 1672 x 941
│   ├── hero-banner.webp   # Recording used in this README
│   └── icon.png           # App icon
├── docs/
│   └── performance/       # Scoreboard, leaps and problems
├── src/
│   ├── control.rs         # Start, stop, toggle, status
│   ├── main.rs            # Windows, GPU setup and timing
│   └── scene.wgsl         # Fire, glow and movement shaders
├── tools/
│   └── cover-window.py    # Covers the desktop to test pausing
├── Cargo.lock
├── Cargo.toml
├── README.md
├── install.sh             # Build and install for the current user
└── measure.sh             # Report GPU, CPU and memory use
```

## License

No license has been chosen yet, so all rights are reserved for now, including the artwork.

<p align="right"><a href="#emberwood-engine">Back to top</a></p>
