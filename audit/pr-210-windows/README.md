# Windows verification of PR #210

The production source tested is `e14e9a5289fe00a77a5277ecabcaab30c125662a`. Its source tree matches merged `dev` commit `92295189aef3f3eefb109c90da914edb3731d22a` under `crates`, `tools`, `Cargo.toml` and `Cargo.lock`.

The baseline is `eee1121015e6e093f22b57b3472d9587d4a27298`. Measurements used a checkout with the documentation-only changes from #205. There were no runtime source changes in that baseline.

Tested on Windows 11 x86_64, build 26200, Rust 1.98.0, default release settings. The performance probe uses one rendering thread, 25 warm-up frames and 120 samples. Shadow frames are invalidated and timed around the draw or full frame call. Stable text frames assert zero damaged area. Three runs alternate baseline-first and PR-first order. No builds ran concurrently with the measurements.

## Reproduce

```powershell
cargo test --locked -p cpui --test audit_labels_210 --test audit_shadows_210
cargo run --locked --release -p cpui --example audit_performance
cargo build --locked --release -p cpui --example hello
cargo run --locked --release -p cpui-bench -- --skip-window
```

The label tests compare each frame with a fresh `Context` while editing, inserting, removing and reordering labels, changing width and line clamp, interleaving rich text, replacing the target, and changing font weights at 1×, 1.25× and 2×.

The shadow test compares whole shadows with eight-logical-pixel strips over opaque, empty transparent and partially transparent areas. It covers clipping, occlusion, widths around 32 pixels, two radii, three blur sizes and three opacities at 1×, 1.25× and 2×. All 1,080 cases pass.

The unmodified PR passed format, workspace Clippy with warnings denied, and workspace tests with all features. Additional tests pass and their Clippy checks pass. Gallery light/dark and six popup screenshots match the baseline. The narrow gallery has timing-dependent differences in its fading scrollbar.

See `performance-ab.txt` for raw p50/p95 milliseconds and `bench.txt` for the standard benchmark. Several 6K and executable-size budgets are exceeded on both revisions. Default release `hello` grows from 2,924,032 to 2,937,856 bytes. Text that changes in every label every frame is slightly slower in the recorded p50 measurements.
