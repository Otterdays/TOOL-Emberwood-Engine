# Problems

## Open

### P1. No pausing under maximized windows
It keeps running at full rate, about 10-11% GPU, with nothing visible. Probably the biggest everyday waste.
- **Known:** GNOME holds back frames only for full-screen windows. Tested with Wayland and X11 windows.
- **Blocked:** the engine cannot see Wayland windows, and GNOME refuses its window list to ordinary apps (`AccessDenied`).
- **Next:** a small GNOME extension that tells the engine when the desktop is covered.

### P2. GPU use is just over the 10% target
About 11.4% before the remaining effects are added.
- **Ideas, untested:** a lower painting rate, a smaller hearth box, fire drawn at lower resolution, skipping the movement maths where nothing moves.

### P3. Graphics memory is 201 MiB
On this laptop it comes out of the 7.5 GB of system RAM. Each full-screen buffer is 40 MiB, so the window buffers are probably most of it.
- **Ideas, untested:** fewer buffers per window.

### P4. Not tested
Lock screen, battery drain, several monitors, sleep and resume, long runs, Windows. There is no battery mode.

### P5. Unexplained stop (2026-12-16)
A copy left running in the background was gone within minutes. It may have been stopped by hand. The system log shows no crash, but its output was being discarded, so a crash is not ruled out. A 45-second rerun was fine.
- **Next:** if it happens again, read `~/.local/state/emberwood/engine.log` before restarting. A normal stop ends with "stopped on request".

## Dead ends

### D1. Sizing the wallpaper between the panels (2026-12-16)
The idea was that a maximized window would then cover it completely and trigger pausing. It did not, even with an opaque window of exactly the same size. Removed.
It measured 8.6% GPU, partly because it drew fewer pixels. Do not quote that as the current figure.

## Traps

- **Pausing tests that test nothing.** If the covering window fails to open, the result looks like "pausing is broken". Confirm that the window appeared.
- **Use exact script paths.** A wildcard once picked up another project's script and ran that instead.
- **Keep wgpu and winit pinned** (26 and 0.30) unless upgrading on purpose, then re-measure. Newer versions exist.
