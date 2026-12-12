# Legacy Sillage inventory

Inspected the local Maestria `dev/sillage` working tree at HEAD `106670e326e08cc79f1677bb4441cd458014df8b`.
The checkout was dirty, including modified launcher and daemon code, deleted tests and untracked parser,
watcher and runtime files. HEAD alone cannot reproduce this snapshot. Paths below are relative
to the legacy repository. This is a source review only. No builds, tests or installed applications were run.

## Implemented user journeys

- **Linux launcher.** A resident Slint window ranks installed apps and registered commands. Users can
  launch an app, choose a file, calculate, convert units, set preferences and opt into autostart.
  Typed input has no general shell action. See `crates/apps/sillage-launcher/src/query.rs` (`search_catalog`),
  `crates/apps/sillage-launcher/src/actions.rs` (`command_definitions`) and `crates/apps/sillage-launcher/ui/launcher.slint`.
- **Utilities.** Saved HTTP(S) quicklinks encode query arguments. Snippets expand query and UTC tokens.
  Clipboard history requires explicit capture and lives in memory for one hour, up to 100 items of 64 KiB each.
  See `crates/apps/sillage-launcher/src/utilities.rs` and `crates/apps/sillage-launcher/src/utilities/clipboard.rs` (`capture_at`).
- **Optional folder search.** The launcher works without search. Preferences stages multiple folder additions
  and removals before explicit application, despite the one-folder description in `README.md`. A separate
  read-only process resumes saved consent. Disable clears the connection without promising data erasure.
  See `crates/apps/sillage-launcher/src/application/search_setup.rs` (`choose_folder`, `remove_root`, `enable`),
  `crates/apps/sillage-launcher/src/search_setup/resume.rs` and `crates/apps/sillage-launcher/src/search_setup/consent.rs`.
- **Find and inspect.** Lexical results include path matches and passages grouped by file. Users can inspect
  an excerpt, copy a passage or citation and open the source. Reopening checks identity, location and content
  hash. An external viewer may open at the beginning. See `crates/apps/sillage-launcher/src/application/passages/evidence.rs`
  (`parse_progressive_lexical`) and `crates/apps/sillage-launcher/src/application/passages/evidence_open.rs` (`parse_reopened`).
- **Single Markdown file.** Choose one file, authorize reading and press Prepare. This session suspends
  folder search. Remembering controls and retaining indexed data are independent. Revocation retires work.
  Purge is explicit. See `crates/apps/sillage-launcher/src/application/search_setup/route.rs` and
  `crates/apps/sillage-daemon/tests/selected_markdown_session.rs` (`repeated_retention_listing_then_retire_and_purge_removes_generation`).
- **Standalone search.** Owners initialize roots, start the service and issue or revoke grants. Consumers use
  a local socket and a profile referencing a credential file for search, status and bounded evidence opening.
  See `crates/apps/sillage-search/src/cli.rs` (`OwnerCommands`), `crates/apps/sillage-search/src/dispatch.rs` and
  `crates/apps/sillage-search/src/consumer.rs` (`resolve_consumer_connection`). MCP stdio and a Dify HTTP adapter
  exist separately. See `crates/apps/sillage-search/src/mcp/service.rs` and `crates/apps/sillage-dify/src/service_tests.rs`
  (`retrieval_returns_opened_evidence_with_rank_score_and_provenance`).
- **Extensions.** Users review permissions, approve bundles, disable, revoke or remove them. Workers require
  Bubblewrap and brokered capabilities. See `crates/apps/sillage-launcher/src/application/extensions/management.rs`
  (`Mutation`) and `crates/apps/sillage-launcher/src/application/extensions/sandbox.rs` (`worker_command`).
- **Other legacy workflows.** The CLI includes repository indexing, symbol and reference lookup, retrieval
  traces, diagnostics, task evidence, validation, approvals and separate memory proposal and promotion.
  Authenticated loopback Studio exposes notebooks, agent questions, search and indexing. See
  `crates/apps/sillage-cli/src/cli_types/search.rs`, `crates/apps/sillage-cli/src/cli_types.rs` (`Commands`),
  `crates/apps/sillage-studio/src/server.rs` (`StudioServer::start`) and `crates/apps/sillage-studio/src/http/router.rs`.

## Representative acceptance scenarios for a rebuild

1. **Start offline.** With no daemon or model, invoke twice, launch a ranked app once, reactivate and
   copy a calculation. Reject duplicate actions and results from an older query.
   See `crates/apps/sillage-launcher/src/ipc/session_tests.rs` (`validates_accepted_action_and_prevents_double_dispatch`).
2. **Prove consent and content search.** Put a unique phrase inside a neutrally named Markdown file and
   a text PDF. Stage a folder and cancel. Neither file should appear. Apply approval, observe progress,
   find the phrase, check the exact line or page and copy the cited text. Restart and repeat without duplicates.
   See `crates/apps/sillage-daemon/tests/vertical_slice.rs` (`vertical_slice_init_index_search_evidence`)
   and `crates/apps/sillage-cli/tests/durable_workflow.rs` (`pdf_indexing_workflow`).
3. **Change the evidence.** Edit, rename or delete a hit before Copy. Reject stale actions, then show
   only current matches. An unavailable root must remain pending while healthy roots progress. A path
   check outside scope must reveal no root details. See `crates/apps/sillage-daemon/src/watcher_tests/e2e.rs`,
   `crates/apps/sillage-daemon/src/api/search_roots_status_inventory.rs` (`unfinished_specific_root_is_pending_not_confirmed_missing`)
   and `crates/apps/sillage-daemon/src/api/source_path_diagnostic_tests.rs` (`out_of_scope_diagnostic_returns_no_root_or_path_revision`).
4. **Isolate one file.** Restore a remembered path without reading it. Authorize and prepare, search for
   a sibling-only phrase and get no fallback. Cancel during preparation and verify no late result appears.
   See `crates/apps/sillage-launcher/src/application/source_choice/state_tests.rs` and
   `crates/apps/sillage-launcher/src/application/source_choice/controller/lifecycle/tests.rs` (`source_lifecycle_rejects_cancelled_prepare_publication`).
5. **Separate consumers.** Give two clients disjoint roots. Verify isolation of inventory, hits and evidence
   after restart. Deny opening with search-only permission and reject revoked access.
   See `crates/apps/sillage-daemon/tests/vertical_slice/consumer_root_grants.rs` and
   `crates/apps/sillage-daemon/tests/vertical_slice/federation.rs` (`federation_search_is_bounded_and_revocable`).
6. **Degrade gracefully.** Require separate consent for local semantic downloads. Keep lexical results usable
   during preparation and after cancellation or disable. A late semantic response must preserve newer input and selection.
   See `crates/apps/sillage-launcher/src/application/search_setup/route_tests.rs`
   (`semantic_ready_refresh_preserves_selected_file_and_foreground_query_authority`).
7. **Revoke an extension.** Review permissions, approve a text conversion and copy only on explicit action.
   Revoke it, restart and verify the action stays unavailable. Refuse execution when isolation fails.
   See `crates/apps/sillage-launcher/src/application/extensions/broker.rs` (`CapabilityBroker`) and
   `crates/apps/sillage-launcher/ui/extensions.slint`.

## Constraints, partial coverage and outstanding validation

- Watcher scans honor privacy exclusions and ignore rules, reject symlink races and skip oversized files.
  The 64 MiB limit bounds admitted source bytes. Measure total memory separately. See
  `crates/apps/sillage-daemon/src/watcher.rs` (`MAX_ADMITTED_SOURCE_BYTES`) and `crates/apps/sillage-daemon/src/watcher_tests/scan.rs`.
- `crates/ecosystem/sillage-parsers/src/registry.rs` (`ParserRegistry::with_defaults`) registers text, code,
  DOCX, PDF, images, HTML, notebooks, slides and spreadsheets. Validate end-to-end citations per format,
  especially the untracked HTML and structured parsers. Scanned PDFs without a text layer need OCR. Verify stale preview
  denial with `crates/apps/sillage-daemon/src/evidence_open_tests.rs` (`automatic_html_preview_requires_current_receipt_and_chunk_not_raw_blob`).
- `crates/runtime/sillage-runtime/src/filesystem_sources.rs` (`SourceWorkRegistry`) provides headless work
  ownership. A complete enterprise retrieval API remains aspirational. Exercise overlapping permissions,
  pause and failed purge retries against real storage. See `crates/runtime/sillage-runtime/src/filesystem_sources_tests.rs`.
- Recheck installed X11 and Wayland activation, shortcut fallback, selected-file consent and purge, package
  upgrades, extension credential provisioning, latency and resource use on large folders. Measure retrieval
  quality before enabling advanced ranking by default. Prior smoke reports in `README.md` and `docs/ROADMAP.md`
  cover specific environments. Full desktop parity, SDK stability and combined release readiness remain open.
