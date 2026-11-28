# Performance

What CPUI measures, the budgets it holds itself to, and measurements of other Rust UI frameworks
running the same program. All numbers come from one machine: an Apple M4 Pro with 24 GB of
memory, release builds, at a scale factor of 2.

## Budgets

A budget is an upper limit for a measurement. The items below are measured by `cpui-bench`, the
benchmark in this repository. Exceeding a budget is treated as a bug.

Frame times are measured offscreen, without a window. Each run yields a p95: the time that 95%
of its frames stay under. "Typical" is the median p95 of 20 runs and "worst" is the largest.
The budget is twice the worst value, rounded up.

| Frame, p95 | Typical | Worst | Budget |
|---|---|---|---|
| Idle, 800×600 | 0.005 ms | 0.008 ms | 0.02 ms |
| Hover, 800×600 | 0.015 ms | 0.024 ms | 0.05 ms |
| Typing, 800×600 | 0.077 ms | 0.094 ms | 0.20 ms |
| Full frame, 800×600 | 0.098 ms | 0.122 ms | 0.25 ms |
| Full frame of Arabic text, 800×600 | 0.235 ms | 0.255 ms | 0.55 ms |
| Scrolling a 100,000-row list, 800×600 | 0.192 ms | 0.235 ms | 0.50 ms |
| Scrolling the list, 6K full screen | 0.516 ms | 0.617 ms | 1.25 ms |
| Full frame of the list, 6K full screen | 0.545 ms | 0.652 ms | 1.35 ms |

Items that need a real window are measured on macOS:

| Window | Measured | Budget |
|---|---|---|
| Memory while idle, 800×600 and visible | 27 MB | ≤ 30 MB |
| Frames drawn in 5 idle seconds | 0 | 0 |
| CPU time in 5 idle seconds | 0–20 ms | ≤ 30 ms |
| Peak memory in the first 2 seconds | 27.4–29.6 MB | ≤ 30 MB |
| Time from `run` to the window appearing | 56–90 ms | ≤ 100 ms |
| Size of the `hello` executable | 2.0 MB | ≤ 2.5 MB |

Window measurements are valid only when the window stays in front and receives no pointer or
keyboard input during startup. The benchmark flags runs that were disturbed or covered.

## Where the memory goes

An AppKit program that only opens a system window and draws nothing uses 19 MB. An idle 800×600
CPUI window adds about 8 MB:

- 7.5 MB is one presentation buffer, the image handed to the window (800×600 at 2×, 4 bytes per
  pixel). A CPU renderer needs at least this buffer while the window is visible.
- The rest is heap, of which CPUI allocates about 0.7 MB, including 0.3 MB of glyph cache.

Presentation buffers are returned to the system while the window is idle, unfocused or covered.
While the pointer moves over the window, the window is redrawn continuously and holds two more
buffers; the peak is about 43 MB.

## Compared with other frameworks

Measured on 2026-11-18. Each framework runs the same program: a line of Chinese text, a counter
button and a text input.

- **Memory** is the `phys_footprint` reported by `footprint`, which is the Memory column of
  Activity Monitor and includes GPU memory. It was sampled once per second for 10 seconds. The
  tables give the median, with the maximum in parentheses.
- **CPU per frame** is the CPU time between the 2nd and the 10th second divided by the number of
  frames. The counter changes on every frame during that interval.

800×600 window:

| | Rendering | Memory, idle | Memory, redrawing | CPU per frame |
|---|---|---|---|---|
| CPUI 0.1.0 | CPU | 27 MB (36) | 42–43 MB | 0.33–0.49 ms |
| iced 0.14, tiny-skia | CPU | 52 MB | 59–60 MB | 4.7–5.0 ms, one core saturated |
| Slint 1.19, software | CPU | 52 MB | 52 MB | not obtained, 35–58% CPU |
| GPUI 0.2.2 | Metal | 52 MB (166) | 167 MB | 0.61–0.70 ms |
| iced 0.14, wgpu | GPU | 43 MB (238) | 238–239 MB | 0.70–0.80 ms |
| Slint 1.19, femtovg | GPU | 74 MB (191) | 196–199 MB | 0.7–1.2 ms |
| egui 0.37, wgpu | GPU | 97 MB (305) | 288–298 MB | 0.92–1.13 ms |

Full screen on a 5120×2880 display, where the system limited the window to 2316×1410 logical
pixels:

| | Memory, idle | Memory, redrawing | Frames per second | CPU per frame |
|---|---|---|---|---|
| CPUI | 69 MB (118) | 167 MB | 60 | 0.37–0.45 ms |
| iced, tiny-skia | 228 MB | 228–229 MB (255) | 36–38 | 27.8–29.4 ms, one core saturated |
| iced, wgpu | 141 MB (337) | 336–353 MB | 60 | 1.73–1.92 ms |
| egui, wgpu | 257 MB (464) | 392–413 MB | 60 | 1.70–1.94 ms |
| GPUI, in a 1835×1187 window | 104–251 MB | 251–252 MB | 60 | 1.25–1.41 ms |

### What the comparison does not show

- The programs are simple and change one piece of text per frame. This favors a framework that
  redraws only what changed, as CPUI does. For the cost of a frame that changes entirely, see the
  budget table above; it is measured offscreen and excludes presentation to the window.
- The GPUI program draws a border in place of a real text input, so it does less work than the
  others.
- The full-screen windows differ in size. Some programs have no full-screen data, because the
  system moved their windows to another display.
- Slint's software backend has no render callback, so its frame rate and CPU per frame were not
  obtained.
- All measurements come from one machine. The measurement scripts and the programs for the other
  frameworks are not in this repository, so the comparison cannot be reproduced from it.

## Finding unnecessary redraws

Set `CPUI_TRACE=1` to write window events and every frame to standard error. An idle window
writes nothing.
