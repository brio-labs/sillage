# Sillage

A keyboard launcher for Linux and a Rust library for searching inside documents.
The launcher starts with applications and a calculator. Choose files or folders
to search their contents. Every matching passage carries its original line number.

![Sillage showing six local documents that mention Orion, with excerpts and line numbers](docs/launcher.png)

This is the first working version of a from-scratch rebuild. It uses a fresh
repository and leaves existing profiles and indexes alone. See the
[rebuild plan](docs/rebuild.md) and [legacy inventory](docs/legacy-inventory.md)
for feature coverage and the [archived branch](https://github.com/brio-labs/sillage-legacy/tree/dev/sillage)
for the previous implementation.

## Run the launcher

Use stable Rust, a C compiler, pkg-config, GTK 4.10 or later with development
headers, a desktop session bus and Linux with `openat2`. On Ubuntu 24.04 the
native build dependencies are `build-essential pkg-config libgtk-4-dev`.

```sh
cargo run --locked -p sillage
```

Run the same executable again to summon the resident window. You can bind
the compiled executable to a shortcut in your desktop settings. On Wayland
compositors supporting layer shell, install the GTK 4 layer shell development
package and run `cargo run --locked -p sillage --features overlay` to use a
centered overlay. The standard build uses a normal undecorated window.

| Key | Action |
| --- | --- |
| ↑ / ↓ | Select a result |
| Enter | Open an application, copy a calculation, passage or matched path |
| Ctrl+, | Add, pause, resume or remove sources |
| Ctrl+R | Rebuild the index from active sources |
| Ctrl+O | Open the selected document in the default viewer |
| Ctrl+Shift+C | Copy the source path, line number and passage for a text hit |
| Escape | Return from Sources, clear the query, then hide the window |
| Ctrl+Q | Quit and discard the in-memory index |

Try `2 + 3 * (4 - 1)` or add a Markdown file containing “Café des Arts” and
type `cafe des ar`. Use the folder button or Ctrl+, to manage access.

### What gets indexed

Only the paths selected in **Add files** or **Add folders** are in scope.
The chooser confirms with **Add and index**. Search covers file names and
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

[Development and benchmarks](CONTRIBUTING.md) · [Apache 2.0](LICENSE)
