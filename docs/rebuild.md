# Rebuilding Sillage

Sillage should help someone launch an app or recover a specific passage in a
few keystrokes, even on a laptop with no model or network. A different program
should be able to use the same search engine without inheriting desktop policy.

## What changed in the product brief

The September and October 2026 development discussions, the October desktop
retrieval study and the [source inventory](legacy-inventory.md) informed these
decisions. The inventory includes local work beyond the archived GitHub tip.
The table summarizes product decisions without reproducing private transcripts.

| Evidence from development | Decision for this repository | How to tell if it works |
| --- | --- | --- |
| The September launcher pivot retained a broad agent runtime. Basic actions had to stay fast even when retrieval failed. | Keep app discovery, calculation and launch independent of document work. | Disable every source, then launch an app, summon again and copy a result. Repeat while indexing. |
| October feedback called out dense text, tiling and accidental dismissal when the pointer was elsewhere. | Start with one input, one selection, contextual actions and a separate Sources view. Start with a compact field and offer a Wayland overlay. Focus loss alone never dismisses. | Run keyboard-only checks with the pointer outside the launcher and while opening a chooser. |
| Single-file Markdown preparation and folder approval diverged. | Use one source list for both. Make indexing an explicit choice and keep it session-only initially. | Select one file, search for a sibling-only term, pause, resume and remove. Confirm that a late response cannot restore results. |
| The library must work for callers with different access policies. | The engine accepts caller IDs and text. It never picks a home folder or owns a desktop session. | Build and run the standalone example on a machine without GTK. |
| The quality-first study prioritized the intended file and inspectable evidence over chunk counts. | Return one hit per file with its strongest matching title or line. Establish a lexical baseline before adding learned ranking. | Measure first-result accuracy, citation correctness and no-answer cases in English and French. |
| Large build directories and long verification cycles slowed iteration. | Use one workspace, a small default check, separate performance runs and scoped commits. | Report changed behavior and the command that verifies it. Track build size when adding dependencies. |

## Architecture today

- **[Retrieval](../crates/retrieval/src/lib.rs)** owns an in-memory SQLite FTS5 index.
  The interface is `new`, `put`, `remove`, `search` and `matching_lines`. A transaction replaces all
  lines of a document together. Bound literal terms, prefix matching on the last
  word and weighted BM25 provide a baseline. Each title and nonblank line is a
  separate searchable row. This favors precise citations and misses phrases
  spanning lines. Revisit passage segmentation with a judged corpus.
- **[Launcher](../crates/launcher/src/main.rs)** uses Tauri 2 to display one
  [local interface](../crates/launcher/ui) with shared typography, keyboard
  navigation, suggestions and actions. OS-specific code discovers and launches
  applications, opens pickers and manages the clipboard. Rust retains source
  paths and checks the query serial and file identity for each document action.
  The UI receives display data and sends row IDs back. The native webviews
  introduce a startup and memory cost to measure independently of retrieval.
  The transparent macOS window uses Tauri's private API option. Distribution
  through the Mac App Store needs a separate compatibility review.
- **[Sources](../crates/launcher/src/sources.rs)** owns decoding, exclusions, read
  limits and evidence checks. It compares device or volume, file ID and content digest on
  reopen. The external viewer receives a path after that check. A file can still
  change between validation and the viewer opening it.
- **[Standby](../crates/launcher/src/standby.rs)** schedules a single timer
  after dismissal. A quick return cancels it. After 60 seconds hidden it
  destroys the native window and keeps the Rust session available for the
  next activation. A request during teardown is deferred until the old window
  has gone. Explicit quit exits the process.
- **[Preview](../crates/launcher/src/sources/preview.rs)** reads verified bytes
  for a current result, produces a short text excerpt or rasterizes a media
  file on a background thread. One render runs at a time. A serial check
  rejects superseded searches and a separate UI counter rejects late selection
  changes. The renderer never receives a filesystem read command. It builds
  text nodes for document contents. Theme names persist separately from queries.
- **[Worker](../crates/launcher/src/worker.rs)** owns the index on one background
  thread. The queue retains the most recent request. A source change advances a
  generation so older scans stop between entries. Replies carry a query serial
  and the UI ignores superseded replies. A full rebuild temporarily delays file
  results. File checks immediately before user actions still run on the UI thread.

## Delivery order

The [seven legacy scenarios](legacy-inventory.md#representative-acceptance-scenarios-for-a-rebuild)
are the reference for parity. A source review establishes what to test. Record
a passing run against the new executable before marking a scenario complete.

| Priority | Deliverable | Acceptance example |
| --- | --- | --- |
| 1 | Incremental source updates and resilient scans | Edit, rename and delete during indexing. Keep results from healthy roots, expose skipped paths and recover after a drive returns. Revoke a root during a scan. |
| 2 | Mixed documents and richer evidence | Find the same phrase in Markdown, PDF and DOCX. Open a cited page or section, reject stale evidence and handle malformed or oversized input within measured limits. |
| 3 | Optional persistence and independent consumers | Remember roots and retain indexed data as separate choices. Demonstrate restart, purge and isolated client access. Port the socket client, MCP and Dify against this contract. |
| 4 | Desktop parity | Test installed builds on X11, Hyprland and KDE, including shortcuts, chooser focus, accessibility, themes and upgrade. Restore conversions, snippets, quicklinks and opt-in clipboard history with explicit actions. |
| 5 | Retrieval quality and resource profiles | Build a judged bilingual corpus with exact names, code, distractors, abstentions, scans and photos. Compare lexical, OCR, embeddings and reranking separately. Require explicit download consent and offline fallback. |
| 6 | Extension lifecycle and remaining clients | Prove sandbox failure, permission review, revocation, cancellation and upgrade handling before executing third-party code. Evaluate the former Studio, memory and task surfaces as separate consumers. |

The archive retains its original default branch. The historical Sillage code is
on [dev/sillage](https://github.com/brio-labs/sillage-legacy/tree/dev/sillage).
No automatic profile migration, model installation or extension import takes place.
