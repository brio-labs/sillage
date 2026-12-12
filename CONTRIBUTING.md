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
copy, a real launch, reactivation and return from Sources. The separate CI library
job runs without installing desktop build dependencies.

The desktop jobs also start the compiled debug app with `SILLAGE_CHECK_UI=1`.
The [in-app check](crates/launcher/tests/render.js) verifies the font, logical
dimensions, selected row, actions menu and a live calculation. Run it in an
isolated session with no resident instance. The environment switch only exists
in debug builds. For a visual review compare application suggestions, a document
query and the Ctrl+K menu with the captures linked from the README.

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
