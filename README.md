# Sillage

A keyboard launcher for Linux, Windows and macOS with an independent Rust search library.
The launcher starts with applications and a calculator. Choose files or folders
to search their contents. Every matching passage carries its original line number.

![Sillage with application suggestions and commands](docs/home.png)

[File results with citations](docs/launcher.png) · [Contextual actions](docs/actions.png)

This is the first working version of a from-scratch rebuild. It uses a fresh
repository and leaves existing profiles and indexes alone. See the
[rebuild plan](docs/rebuild.md) and [legacy inventory](docs/legacy-inventory.md)
for feature coverage and the [archived branch](https://github.com/brio-labs/sillage-legacy/tree/dev/sillage)
for the previous implementation.

## Run the launcher

Use stable Rust and the native build tools for your platform. The interface,
icons for built-in commands and Inter font are bundled. No JavaScript build
step or local web server is required.

| Platform | Build requirements | Application discovery |
| --- | --- | --- |
| Linux | C compiler, pkg-config, GTK 3, WebKitGTK 4.1 and GTK layer shell development packages, desktop bus and a kernel with `openat2` | Visible desktop entries |
| Windows | MSVC build tools, Windows SDK and WebView2 | Shortcuts in the user and system Start Menu Programs folders |
| macOS | Xcode command line tools | Bundles in /Applications, /System/Applications and ~/Applications |

On Ubuntu 24.04 install `build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libgtk-layer-shell-dev libayatana-appindicator3-dev librsvg2-dev patchelf`.

```sh
cargo run --locked -p sillage
```

Run the executable again to summon the resident window. You can bind it to a
shortcut in desktop settings. Supported Wayland compositors use a centered
overlay by default. To build without GTK layer shell, pass `--no-default-features`.
The native file picker, installed app icons and text rasterization can vary by OS.

Use Command in place of Ctrl on macOS. Pins and recent launches last for the session.

| Key | Action |
| --- | --- |
| ↑ / ↓ | Select a result |
| Tab / Shift+Tab | Cycle through All, Applications, Files and Commands |
| Ctrl+K | Open the selected result’s action menu |
| Ctrl+P | Pin or unpin an application |
| Ctrl+1 through Ctrl+9 | Activate a result by position |
| Enter | Open an application, copy a calculation, passage or matched path |
| Ctrl+, | Add, pause, resume or remove sources |
| Ctrl+R | Rebuild the index from active sources |
| Ctrl+O | Open the selected document in the default viewer |
| Ctrl+Shift+C | Copy the source path, line number and passage for a text hit |
| Escape | Close the menu, return from Sources, clear input, reset the filter or hide |
| Ctrl+Q | Quit and discard the in-memory index |

Try `2 + 3 * (4 - 1)` or add a Markdown file containing “Café des Arts” and
type `cafe des ar`. Click the Sillage mark or press Ctrl+, to manage access.

### What gets indexed

Only the paths selected in **Add files** or **Add folders** are in scope.
Confirming the native chooser starts indexing. Search covers file names and
individual lines of UTF-8 text, including Markdown, CSV, JSON and
[these code and text formats](crates/launcher/src/sources.rs). Folder scans
skip hidden entries, symbolic links and common build directories. Choose
folders carefully. Ignore files such as `.gitignore` are not interpreted.
An independently approved parent folder can still cover a paused child.

The current session admits up to 10,000 files, 32 MiB of text, 300,000 lines,
1 MiB per file and 32 directory levels. Use Ctrl+R after changes. Results
are rechecked against the file before display and again before actions.
An external viewer opens by path and may start at the beginning. Removing a
source rebuilds the in-memory index and leaves the original files untouched.
The launcher saves no source list or index on exit. Clipboard managers and
external viewers have their own retention behavior.

## Use retrieval without a desktop

```sh
cargo run --locked -p sillage-retrieval --example search
cargo test --locked -p sillage-retrieval
```

The [example](crates/retrieval/examples/search.rs) supplies text and numeric IDs
directly. The library needs neither GTK nor a running launcher, service, network
connection or model. The caller decides which documents can be read and when
a result needs revalidation.

[Development and benchmarks](CONTRIBUTING.md) · [Apache 2.0](LICENSE) · [Inter font license](crates/launcher/ui/fonts/OFL.txt)
