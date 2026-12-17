# Performance

Consult these before changing how anything is drawn, and update them after.

- **This page:** current numbers, targets and how to measure.
- [LEAPS.md](LEAPS.md): what made it faster, and by how much.
- [PROBLEMS.md](PROBLEMS.md): open problems, dead ends and traps.

## Scoreboard

Test laptop: i5-1240P, Iris Xe, 4096x2560 at 60 Hz, 7.5 GB RAM, Ubuntu 26.10, GNOME 51 on Wayland. Fire at 30 FPS.

| Date | Version | GPU busy | CPU, one core | Graphics memory |
|---|---|---|---|---|
| 2026-12-16 | v1: one full-screen layer | 22.7% | 1.7% | 177 MiB |
| 2026-12-16 | **v2: painting + hearth layers (current)** | **11.3-11.5%** | 2.1% | 201 MiB |
| 2026-12-16 | v2, full-screen window on top | 0.6% | 0.07% | not measured |

v1 at 60 FPS used 46.7% GPU. v2 has not been measured at 60.

## Targets

| | Target | Now |
|---|---|---|
| GPU, visible | under 10% | 11.4%, missed |
| GPU, covered by full-screen | near 0 | 0.6%, met |
| GPU, covered by maximized | near 0 | not met, P1 |
| Fire | 30 FPS | met |

The remaining effects still have to fit in this budget.

## Measuring

```bash
cargo build --release
./measure.sh                     # about 25 s, desktop visible
./measure.sh --fps 60            # any engine options work
INSPECT=1 ./measure.sh           # also prints window details
```

To test pausing, cover the desktop during a run:

```bash
(sleep 2; python3 tools/cover-window.py full 24) & ./measure.sh   # or: max
```

Rules for a fair comparison:

1. Stop any running copy first: `~/.local/bin/emberwood-engine stop`. A second copy refuses to start.
2. Run it at least twice. Only compare runs with the same screen size, frame rate and power source.
3. Check the printed frame rate. A low GPU number means nothing if frames were dropped or paused.
4. Record failures too.

What the numbers leave out:

- **GNOME's own work** putting the wallpaper on screen is not counted.
- **GPU busy is time, not power.** The GPU changes its clock speed, so the same work can show a different percentage. Battery drain has not been measured.
- The original browser version has not been measured, so we cannot claim a speedup over it.
