# Development

Start with one user-visible outcome and a way to reproduce it. Check the
[rebuild plan](docs/rebuild.md) and [legacy scenarios](docs/legacy-inventory.md)
when restoring a feature. Keep the change, regression test and any user-facing
instructions together. Write commits and pull requests in English.

1. Branch from `main` for one change. Describe the starting behavior and expected result.
2. Exercise the public interface first. Add a regression test for the failure or
   new behavior and a denial, cancellation or stale-data case where relevant.
3. Keep filesystem choices and desktop dependencies outside `sillage-retrieval`.
   Confirm this with `cargo tree -p sillage-retrieval` when adding dependencies.
4. Run the checks below. For UI changes include a keyboard path and a screenshot
   with synthetic data. Report untested environments and any change to permissions,
   retention or resource use.
5. Make conventional commits such as `fix(launcher): ignore superseded file hits`.
   Open a focused pull request. Review its diff and the Linux, Windows, macOS and retrieval checks before merging.
   Keep the previous behavior recoverable by reverting that change.

## Checks

On Ubuntu 24.04 install the [build dependencies](README.md#run-the-launcher)
plus `dbus-x11 xvfb xauth xdotool xclip`. Use stable Rust with rustfmt and Clippy.

```sh
cargo test --locked -p sillage-retrieval --all-targets
scripts/check.sh
```

The script runs formatting, Clippy with warnings denied, all workspace tests,
the desktop build and an isolated X11 smoke test. The smoke test uses a temporary
home, a private display and bus, and a synthetic desktop entry. It checks calculator
copy, a real launch, reactivation and return from Sources. The debug test
sets `SILLAGE_TEST_STANDBY=1` to shorten the hidden-window timeout to two
seconds, verifies destruction, then checks the clipboard and a new calculation
after restoring the webview. The separate CI library
job runs without installing desktop build dependencies.

The desktop jobs also start the compiled debug app with `SILLAGE_CHECK_UI=1`.
The [in-app check](crates/launcher/tests/render.js) verifies compact startup, the font, logical
dimensions, theme switching, selection position, actions and a live calculation. Run it in an
isolated session with no resident instance. The environment switch only exists
in debug builds. For a visual review compare application suggestions, a document
query and the Ctrl+K menu with the captures linked from the README.

For document changes, add a file containing two lines with the same search term.
Check that preview is initially closed. Use Ctrl+J and Alt+Down to change lines.
Copy a citation and compare it with the original. Summon again, search, then edit
the file externally and check that another copy fails until the index refreshes. Add an image and a two-page PDF as
individual files and verify zoom, paging and dismissal. Test the same views
in all three themes, then repeat with reduced motion.

For layer shell changes run `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings`
and `cargo test --locked --workspace --all-features` with GTK 3 layer shell installed.
On a supported compositor check that the overlay receives input, releases it to
the chooser and returns focus on cancel. Verify Escape and reactivation.

## Performance

```sh
cargo run --release --locked -p sillage-retrieval --example measure
```

This fixture indexes 10,000 small synthetic documents on one thread. For each
query it checks the answer, discards ten warm-ups and reports p50 and p95 over
100 searches. On one Core Ultra 7 258V Linux run with stable Rust 1.99, indexing
took 1.03 seconds. Observed p95 was 0.71 ms for `dossier 9876`, 11.06 ms for
`meeting` in every file and 0.039 ms for a miss. These are local observations.
The measurement excludes scanning, file validation, GTK and rendering.

For performance claims compare the same corpus, machine, power mode and build
profile on both revisions. Report ranking regressions alongside timing, peak
memory and idle CPU. Measure activation to first frame, key to visible results
and cancellation under indexing separately. Avoid hard timing thresholds on
shared CI workers. Use synthetic data for public artifacts.

### Linux launcher measurements

Before the compact interface, a local run compared release builds on the same laptop in powersave mode.
Each process used an isolated 1600 × 1000 Xvfb desktop at 96 DPI, the same
application catalog and no document sources. After three warm-ups, 20
iterations injected `f` via XTest, sampled the first result for a pixel
change, cleared the query and hid the launcher. Each iteration then timed
spawning the activation command until X11 reported the window as viewable.
This excludes completion of the opening animation. Values are median / p95.

| Build and activation method | Map resident window | First changed result pixels |
| --- | ---: | ---: |
| `2b09434` executable | 94.3 / 121.0 ms | 33.5 / 52.2 ms |
| `b4a4172` executable | 75.4 / 99.1 ms | 40.2 / 52.4 ms |
| `b4a4172` via `scripts/summon-linux.sh` | 15.6 / 19.4 ms | 35.6 / 38.2 ms |

The shortcut helps activation. The input samples do not establish an improvement
in typing latency. With the window hidden, proportional memory from
`smaps_rollup` for the process tree was 254 MiB before and 260–261 MiB after.
The eight-second CPU samples were 0.25% before and 0.25–0.38% after.
The Linux executable grew from 17.0 to 25.7 MiB with local media rendering.
Repeat on a hardware-accelerated desktop before drawing conclusions about
frame rate, typing or idle resource use. This run missed the 16 ms input,
100 MiB memory and 0.1% idle CPU targets.

### Compact launcher and standby

A separate Linux release run used the same Xvfb geometry, an isolated profile
and no document sources. After hiding the initial field, the launcher and
children used 234 MiB of proportional memory. At 64 seconds the rendering
process was gone and the remaining processes used 124 MiB, still above the
100 MiB target. No CPU ticks were recorded over the next six seconds.
Rebuilding the window took 526 ms in that run, measured from invoking the
shortcut to detecting a visible X11 window with xdotool. This is one sample,
not a latency percentile. Check a short hide and a full minute separately
when comparing future builds. The earlier remapping timings only cover a
resident window.
