# Leaps

Newest first. Each entry says what changed, the measured result, and why it worked.

## L2. Pause under full-screen windows (2026-12-16)

**Result:** 11.4% to 0.6% GPU, and 2.1% to 0.07% CPU, while covered.

GNOME holds back frames when a full-screen window is on top, and the engine waits for them (`PresentMode::Fifo`). It drops to about 1 FPS with no detection code.

**Keep:** `Fifo`. Other present modes may not wait, which could lose this.

## L1. Two layers at different speeds (2026-12-16)

**Result:** 22.7% to about 11.4% GPU, with the fire still at 30 FPS. Graphics memory rose from 177 to 201 MiB.

| Layer | Size | Rate | Pixels per second |
|---|---|---|---|
| v1, everything | 4096x2560 | 30 | 315 million |
| v2 painting | 4096x2560 | 10 | 105 million |
| v2 hearth | 1471x1325 | 30 | 58 million |

That is 48% fewer pixels, close to the 50% drop in GPU time. **Pixels drawn per second is the main cost.**

The painting can run at 10 FPS because it moves so slowly. Breathing shifts it by at most about 5 screen pixels over a 5-second cycle, so each step is under one pixel. Whether it looks smooth, and whether the hearth's edge is invisible, still needs checking by eye.

**Keep:** new effects go in the slowest layer that still looks right. Enlarging the hearth box costs 30 redraws a second.
