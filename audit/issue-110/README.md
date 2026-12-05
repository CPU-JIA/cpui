# Issue 110 reproduction

Measured on CPUI `dev` at `eee1121015e6e093f22b57b3472d9587d4a27298`, on Windows x86_64,
using the workspace's default release profile and locked dependencies.

The ignored `audit_issue_110_hinting_matrix` test added on this branch draws each glyph through
`Renderer::draw` and reads the resulting snapshot. It covers 3,600 combinations of hinting on/off,
grayscale/RGB antialiasing, Mono/UI fonts, 1/1.25/2 display scale, logical sizes 12 through 24 in
half-pixel steps, and the characters `基期量Aem`. Each renderer starts with a fresh glyph cache.

The default Windows font stack selects Microsoft YaHei for these CJK characters. The tested
`C:/Windows/Fonts/msyh.ttc` has SHA-256
`d79c55e68b1131eea0cc1c47be4f572d964f28c682e143db2ad09c1e4cb07a3f`.
Fonts are supplied by the operating system.

Run the measurement in PowerShell with an output directory of your choice.

```powershell
$env:CPUI_HINTING_OUTPUT = Join-Path $env:TEMP 'cpui-issue-110'
cargo test --locked --release -p cpui-render --lib audit_issue_110_hinting_matrix -- --ignored --nocapture
```

`current-dev.csv` contains per-channel coverage sums, their mean, and a deterministic snapshot
hash. Coverage is `(paper - pixel) / (paper - ink)`, clamped to `[0, 1]`, summed over the image.
The blue-channel column matches the method in the original issue. RGB measurements also retain
all three channels to make channel differences visible. `ji.png` shows the key samples at 5x
nearest-neighbor magnification.

At 1.25 scale, Mono `基` gives the following mean coverage sums.

| Logical size | Hinted gray | Hinted RGB | Unhinted gray | Unhinted RGB |
|---|---:|---:|---:|---:|
| 18 | 209.9201 | 210.1731 | 200.0687 | 200.2268 |
| 18.5 | 209.9201 | 210.1731 | 213.8780 | 213.8434 |
| 19 | 251.8135 | 252.2721 | 222.3786 | 222.3426 |
| 19.5 | 243.1125 | 243.1777 | 237.2287 | 237.0632 |
| 20 | 243.1125 | 243.1777 | 247.1076 | 247.1416 |

Both hinted modes retain the approximately 20% jump between 18 and 19, and identical snapshots
at 18/18.5 and 19.5/20 within each mode. The UI font path has the same CJK coverage sums in this
case. Turning off hinting also changes Latin glyphs, which are included in the full CSV.
Coverage sums alone do not establish legibility or select a hinting policy.

## Additional diagnostic experiment

`symmetric-off.csv` uses a separate local copy of swash 0.2.10. Its
`src/scale/hinting_cache.rs` imports `Target` and `SmoothMode` in place of `HintingMode` and
`LcdLayout`, and replaces its `HINTING_MODE` constant with the following target.

```rust
const HINTING_MODE: Target = Target::Smooth {
    mode: SmoothMode::Lcd,
    symmetric_rendering: false,
    preserve_linear_metrics: true,
};
```

Pass `--config 'patch.crates-io.swash.path="PATH_TO_THE_COPY"'` to Cargo and omit `--locked`
for that experiment. Cargo updates the lockfile for the local dependency. Restore the lockfile
before rerunning the registry baseline.

For the same `基` case, hinted grayscale coverage is 175.0278 at 18 and 262.6541 at 19.
That approximately 50% jump rules out changing this setting alone as a fix for the tested case.

These measurements support a policy discussion in CPUI issue #110. The branch contains the
measurement probe and evidence. It is intended to reproduce the behavior for review.
