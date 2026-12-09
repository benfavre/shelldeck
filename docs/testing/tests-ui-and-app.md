# SDTEST inventory — `shelldeck-ui`, `shelldeck`, `shelldeck-update`

## Assistant docking and floating windows

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1956 | `ai_dock::layout::initial_dock_uses_primary_display_and_usable_edges_on_either_side` | SDUC-434 | Green | Primary display wins over array/pointer order; left/right placement, negative monitor origins, usable area, small screens, floating size and physical positioning coordinates. |
| SDTEST-1957 | `ai_dock::layout::native_tiles_change_the_frame_without_treating_maximized_or_crossing_windows_as_docked` | SDUC-434 | Green | Completed left/right native tiles change shape; floating monitor crossings and maximized bounds do not masquerade as attached panels. |
| SDTEST-1958 | `ai_dock::layout::reopening_cancels_a_pending_hide_without_cancelling_the_next_close` | SDUC-434 | Green | A stale exit timer cannot hide a reopened window or complete a later close. |
| SDTEST-1959 | `ai_dock_placement::xrandr_dock_inventory_retains_primary_negative_origins_and_work_area` | SDUC-434 | Green | Physical X11 monitors remain separate despite sharing a GPUI root display ID; primary flag and usable areas survive parsing. |
| SDTEST-1960 | Native docking/drag/rounding and macOS/Windows compile matrix | SDUC-434 | Yellow | Linux build and pure geometry/lifecycle tests run locally. Native multi-monitor pointer QA and macOS/Windows matrix remain required before release; Wayland exact placement is unavailable, with native movement/snapping retained. |

> Rules for this file live in [`.agents/testing.md`](../../.agents/testing.md).
> Use case IDs (`SDUC-…`) resolve in [`USE_CASES.md`](./USE_CASES.md).

**Big picture.** These crates now have broad pure-helper and reducer coverage,
including command routing, settings, tray behavior, desktop companion physics,
drag/snap/follow lifecycle, and update helpers. Live GPUI/native integration is
still the main gap because view and platform-window behavior requires real
desktop sessions; see `.agents/testing.md`.

The recipe is: **push logic out of `Render` blocks into pure helpers,
then unit-test the helpers**. The two working models already in the
codebase are `command_palette::fuzzy_match` (pure fn — trivial to
test) and `sidebar::fuzzy_match_indices` (pure fn — trivial to test).
Anything that is stateful but *not* GPUI-touching (reducers, filters,
key-decoders, formatters) belongs in the same bucket.

`shelldeck-update` is different — it is mostly async I/O against
Cloudflare + a small platform-key helper. Every field of that surface
matters and is testable without GPUI.

---

## 1. `shelldeck-ui/command_palette.rs`

Existing: **0 tests.**

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1000 | `command_palette.rs::empty_needle_matches_everything` | SDUC-300 | Green | Added 2026-07-09. |
| SDTEST-1001 | `command_palette.rs::subsequence_must_appear_in_order` | SDUC-300 | Green | Added 2026-07-09. |
| SDTEST-1002 | `command_palette.rs::haystack_case_folded_but_needle_taken_as_is` | SDUC-300 | Green | Added 2026-07-09. **Contract correction** — the fn only lowercases the haystack; the caller must pre-lowercase the needle. Not "double-sided case-insensitive" as my original inventory claimed. |
| SDTEST-1003 | `command_palette.rs::utf8_accented_chars_match` | SDUC-300 | Green | Added 2026-07-09. Comparison is by unicode `char`; `é` and `e` are distinct. |
| SDTEST-1343 | `command_palette.rs::recent_actions_are_deduplicated_capped_and_followed_by_the_full_list` | SDUC-417 | Green | Recent commands are ordered newest-first, missing actions are dropped, the cap is enforced, and the remaining full list contains no duplicates. |
| SDTEST-1004 | *to write* — CommandPalette::set_actions replaces the action list wholesale | SDUC-303 | **Red / P1** | No accidental append. |
| SDTEST-1005 | *to write* — update_filter is deterministic for identical input | SDUC-303 | **Red / P1** | Idempotent guarantee. |
| SDTEST-1006 | *to write* — select_next / select_prev wrap at bounds | SDUC-305 | **Red / P1** | |
| SDTEST-1007 | *to write* — selected_action returns None on empty filter | SDUC-305 | **Red / P2** | |
| SDTEST-1008 | *to write* — reset_input clears the query and selection index | SDUC-305 | **Red / P2** | |

---

## 2. `shelldeck-ui/sidebar.rs`

Existing: **0 tests.**

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1020 | `sidebar.rs::empty_needle_returns_empty_indices` | SDUC-301 | Green | Added 2026-07-09. |
| SDTEST-1021 | `sidebar.rs::returns_char_positions_not_bytes` | SDUC-301 | Green | Added 2026-07-09. **Contract correction** — returned indices are CHAR positions in the lowercased haystack, not byte offsets (consumer walks a `Vec<char>` at the same index). My original inventory was wrong. |
| SDTEST-1022 | `sidebar.rs::no_match_returns_none` | SDUC-301 | Green | Added 2026-07-09. Also covers double-sided case-insensitivity (unlike `fuzzy_match`, this fn lowercases the needle too). |
| SDTEST-1023 | `sidebar.rs::no_filter_matches_every_connection` | SDUC-302 | Green | Added 2026-07-09. |
| SDTEST-1024 | `sidebar.rs::filter_matches_bound_site_and_all_unbound_connections` | SDUC-302 | Green | Added 2026-07-09. Test hits the extracted pure fn `conn_matches_site_filter(Option<Uuid>, Option<Uuid>) -> bool` so no GPUI `Context` needed. The method still exists and delegates. |
| SDTEST-1025 | `sidebar::tests::connection_search_matches_all_fields_case_insensitively` | SDUC-306 | Green | Added 2026-09-30 after native uppercase-search failure. Alias, hostname, user, group and tags accept mixed/uppercase fuzzy queries; empty query, alias fallback, ordered subsequences and accent distinctions retain their behavior. The missing tag branch failed the regression before correction. |
| SDTEST-1026 | *to write* — set_width clamps within [MIN, MAX] | SDUC-307 | **Red / P1** | |
| SDTEST-1027 | *to write* — toggle_collapsed toggles state and preserves other state | SDUC-308 | **Red / P2** | |

---

## 3. `shelldeck-ui/workspace/mod.rs` (pure helpers only)

**Do not** attempt to unit-test the `Render` impl. Instead: extract
these helpers as free `pub(crate) fn`s (they mostly already are) and
test them.

Existing: **0 tests.**

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1050 | *(covered by SDTEST-184)* — effective_mode(): logged-out → defensive User behind welcome | SDUC-309, SDUC-152 | Green | Pure resolver is safe even if a future render path misses the welcome interception. |
| SDTEST-1051 | *(covered by SDTEST-184)* — effective_mode(): superadmin returns persisted mode | SDUC-309 | Green | Same file/test as SDTEST-184. |
| SDTEST-1052 | `cloud_account.rs::resolve_effective_mode_regular_user_and_client_admin_forced_to_user` (+ full-truth-table sibling) | SDUC-309, SDUC-152 | Green | **P0 security invariant** — regular/customer-admin accounts cannot land on Support or Dev; `inklura_support` is clamped to User/Support; super-admin gets all three. |
| SDTEST-1053 | `cloud_account.rs::can_switch_true_for_signed_in_inklura_support_or_superadmin` | SDUC-309 | Green | Pure predicate for the dedicated Support and super-admin tiers. |
| SDTEST-1056 | *to write* — refresh_command_palette produces stable action list for stable input | SDUC-303 | **Red / P1** | Reducer-style test on the action-builder. |
| SDTEST-1057 | `cloud_account.rs::allowed_modes_matches_the_tier_table` | SDUC-152, SDUC-303 | Green | Pins User-only, User+Support, and full User+Support+Dev mode lists. Workspace switcher and palette consume this exact list. |
| SDTEST-1602 | `workspace::palette::tests::logged_out_palette_contains_only_public_or_recovery_actions` | SDUC-152, SDUC-303 | Green | The standalone palette remains a recovery/login surface before authentication and excludes settings, sync, sites, requests, AI, terminals and Dev navigation even when those features are configured locally. |
| SDTEST-1058 | *to write* — action-list contains SwitchSite entries capped at 20 | SDUC-303 | **Red / P2** | |
| SDTEST-1059 | `workspace/polling.rs::no_surface_polls_behind_settings_or_while_signed_out` + `::each_surface_polls_only_where_it_is_displayed` | SDUC-168, SDUC-188, SDUC-227, SDUC-249 | Green | 2 tests. The four inline predicates (Support, Issues, Monique, bext) are extracted into one pure `should_poll(PollContext, PolledSurface)`, so the whole decision table is asserted without a GPUI context. The shared rules — Settings covers the surface, a signed-out session shows the welcome screen — are checked once at the top and swept across every mode × view × surface combination. The context carries more than the `(active_view, feature)` this line proposed: mode, sign-in and per-surface availability all gate polling, and omitting them would have made the predicate untestably incomplete. |
| SDTEST-1667 | *to write* — GPUI Monique console interaction smoke | SDUC-470, SDUC-471, SDUC-473, SDUC-474 | **Red / P1** | Open the staff console, render status/history/process metrics and multiple native accounts, submit one turn, and approve/reject a staged action without exposing alternate bot controls. Core HTTP/account contracts are Green in SDTEST-1662..1671. |

---

## 4. `shelldeck-ui/editor_buffer.rs`, `file_editor/*`, `syntax/*`

Existing: **0 tests.**

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1080 | *to write* — EditorBuffer: insert / delete / move-cursor round-trip preserves content | *(new SDUC)* | **Red / P1** | Log a new SDUC when this crate ships; the surface is still moving. |
| SDTEST-1081 | *to write* — syntax highlighter: bash tokenises `$VAR`, `${VAR}`, `"$(cmd)"` correctly | *(new SDUC)* | **Red / P2** | Table-driven per language. |
| SDTEST-1082 | *to write* — highlighter never yields overlapping ranges | *(new SDUC)* | **Red / P1** | Contract — the renderer assumes non-overlap. |

*(These require SDUC entries — deferred until the file editor surface
stabilises. Marker so we don't forget.)*

---

## 5. `shelldeck-ui/{login_form,connection_form,port_forward_form,script_form}.rs`

Existing: **0 tests.**

Extract validation into pure helpers first, then test:

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1100 | *to write* — LoginForm::submit_disabled_when_empty | SDUC-315 | **Red / P1** | |
| SDTEST-1101 | *to write* — LoginForm OIDC button passes correct provider | SDUC-149, SDUC-150 | **Red / P1** | |
| SDTEST-1102 | *to write* — ConnectionForm: alias uniqueness against store | SDUC-313 | **Red / P1** | |
| SDTEST-1103 | *to write* — ConnectionForm: hostname required, port defaults to 22 | SDUC-313 | **Red / P1** | |
| SDTEST-1104 | *to write* — PortForwardForm: picker filters by connectable hosts | SDUC-314 | **Red / P1** | |
| SDTEST-1105 | *to write* — ScriptForm: variable list mirrors extract_variables() on body edit | SDUC-060 | **Red / P1** | Cross-referenced with SDTEST-034. |

---

## 6. `shelldeck/main.rs` + `actions.rs`

Existing: **0 tests.**

`main.rs` is entry glue — mostly untestable. `actions.rs` is a
`gpui::actions!` block — also untestable directly, but the
*handlers* it wires can be tested via the workspace helpers above.

The one real test worth having is the startup-sequence smoke:

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1150 | *to write* — startup cloud sync is bounded by the documented timeouts (4s / 10s) | SDUC-100 | **Red / P0** | Regression sensor: a runaway startup sync freezes the launch. |
| SDTEST-1151 | *to write* — startup account check does not touch `[cloud_sync]` when it 401s | SDUC-154 | **Red / P1** | |
| SDTEST-1152 | *to write* — shutdown() closes tunnels + sessions cleanly | SDUC-048, SDUC-052 | **Red / P1** | Regression: leaked ports. |

---

## 7. `shelldeck-update` — auto-update client

Existing: **0 tests.**

This crate is a strong candidate for a proper unit-test pass — its
surface is small, contract-heavy, and 100% testable without GPUI.

### `platform.rs`

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1200 | `platform.rs::linux_uses_linux_prefix` (`#[cfg(target_os = "linux")]`) | SDUC-280 | Green | Added 2026-07-09 (cluster J). Runs on Linux CI. |
| SDTEST-1201 | `platform.rs::macos_uses_macos_prefix_never_darwin` (`#[cfg(target_os = "macos")]`) | SDUC-280 | Green | Added 2026-07-09 (cluster J). **Contract-critical** — asserts `macos-*` AND explicitly forbids `darwin-*`. macOS CI runner needed to exercise the assertion. |
| SDTEST-1202 | `platform.rs::windows_uses_windows_prefix` (`#[cfg(target_os = "windows")]`) | SDUC-280 | Green | Added 2026-07-09 (cluster J). Windows CI. |
| SDTEST-1203 | `platform.rs::arch_is_a_known_value` + `platform_string_shape_is_os_dash_arch` | SDUC-280 | Green | 2 tests, added 2026-07-09 (cluster J). Runs on every target; warns (not errors) if a new arch slips in as `unknown`. |

### `lib.rs` — `AutoUpdater`

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1220 | *to write* — poll cadence: first check immediate, then hourly | SDUC-281 | **Red / P0** | Use a mockable clock or an `Instant`-injecting trait. |
| SDTEST-1221 | *to write* — set_enabled(false) cancels the poll task and no-ops check_for_update | SDUC-285 | **Red / P0** | User can turn it off. |
| SDTEST-1222 | `shelldeck-update::tests::release_info_parses_signed_worker_contract` | SDUC-282 | Green | Pins the platform, digest, size, publication date and Ed25519 signature returned by the Worker. |
| SDTEST-1223 | *to write* — ReleaseInfo Errs on a missing per-platform URL | SDUC-282 | **Red / P1** | |
| SDTEST-1224 | *to write* — AutoUpdateEvent stream fires the expected transitions | SDUC-281 | **Red / P1** | State machine — Idle → Checking → Available/UpToDate → Downloading → Ready → Installed. |
| SDTEST-1225 | `lib.rs::tests::update_checks_require_both_user_opt_in_and_a_verification_key` | SDUC-285 | Green | A local build without an embedded public key stays silently disabled; a signed build polls only when the persisted setting is enabled. |

### `installer.rs`

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1240 | `installer::tests::sha256_mismatch_removes_partial_download` | SDUC-283 | Green | Streams a fixture through a local HTTP socket, rejects the digest and leaves neither destination nor partial archive. |
| SDTEST-1241 | *to write* — download_and_verify streams bytes (does not buffer the whole archive) | SDUC-283 | **Red / P1** | Regression sensor for memory on macOS DMG (~200 MB). |
| SDTEST-1242 | `installer::tests::linux_binary_replacement_is_atomic_and_keeps_backup` | SDUC-284 | Green | Verifies the same-filesystem rename and retained rollback copy on Linux. |
| SDTEST-1243 | `installer::tests::windows_pending_replace_keeps_a_rollback_and_restores_it_on_failure` (`#[cfg(target_os = "windows")]`) | SDUC-284 | Green | Found a real defect: the Windows swap renamed the running exe aside and copied the new one in, but **nothing undid the rename when the copy failed** — a full disk, a locked file or an antivirus left the user with no executable at all. The Unix path had always rolled back. Extracted as `pending_replace_file` and now executed on the Windows runner. |
| SDTEST-1244 | `installer::tests::an_archive_without_the_binary_fails_before_touching_the_installation` | SDUC-284 | Green | The binary lookup runs before any swap, so an archive missing `shelldeck`/`shelldeck.exe` fails with nothing outside the staging directory touched. |
| SDTEST-1592 | *to write* — Windows `Expand-Archive` command builder doubles single quotes in paths | SDUC-284 | **Red / P2** | Extract the PowerShell command string into a pure builder fn and pin the `''`-doubling for both the archive and staging paths (an apostrophe in an install path must neither break nor inject the command — fixed 2026-08-06). `install_windows` is `cfg(windows)`, so the builder must live outside the cfg gate to be testable and type-checked on Linux. |

### Cross-repo smoke

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1260 | `lib.rs::release_parity_tests::every_shipping_key_appears_in_release_workflow` + `every_shipping_key_appears_in_update_worker` + `current_platform_matches_a_release_key_or_is_explicitly_unsupported` | SDUC-286, SDUC-287 | Green | 3 tests, added 2026-07-09 (cluster J). `include_str!` reads `.github/workflows/release.yml` + `cloudflare/update-worker/src/index.ts` at compile time; asserts each shipping key (`linux-x86_64`, `macos-aarch64`, `windows-x86_64`) is a literal string in BOTH sources + round-trips to `current_platform()`. |
| SDTEST-1261 | `lib.rs::release_parity_tests::darwin_prefix_is_forbidden_in_release_contract` | SDUC-287 | Green | Added 2026-07-09 (cluster J). Explicit forbid on `darwin-x86_64`, `darwin-aarch64`, `darwin-arm64` in workflow AND worker source. AGENTS.md contract. |

---

## 8. `shelldeck-ui/i18n.rs` — rust-i18n helpers

Existing: **2 tests.** First non-view module in `shelldeck-ui` to
carry unit tests — the pattern to copy for any future pure-logic
helper extracted out of a `Render` block.

⚠️ **Global-state footgun.** `rust_i18n::set_locale` writes a
process-wide value. Any test that calls `apply_ui_language` races
with any other. Keep locale-mutating tests **sequential inside a
single `#[test]` fn** (see `locale_fr_and_en` for the canonical
form). Do **not** add per-locale tests — they will flake under
parallel `cargo test`.

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1300 | `i18n.rs::locale_fr_and_en` | SDUC-401, SDUC-403, SDUC-434, SDUC-439 | Green | Fused fr+en scenario — deliberate (locale is process-global); also pins translated tray action, plural-counter labels, and connection-identified SSH notification copy. |
| SDTEST-1301 | `i18n.rs::resolve_locale_system_is_fr_or_en` | SDUC-401 | Green | Smoke test that `System` resolves to a known locale on the CI runner regardless of OS. |
| SDTEST-1302 | `i18n.rs::fr_en_locale_key_parity` | SDUC-403 | Green | Added 2026-07-09. Loads both TOMLs via `include_str!`, diffs the `toml::Table` key sets. Adds a `toml` dev-dependency to `shelldeck-ui` (workspace version). |
| SDTEST-1303 | ~~missing key falls back to the French value~~ | ~~SDUC-403~~ | **Retired** | Subsumed by SDTEST-1302 (strict parity means the fallback path is never exercised in practice) and SDTEST-1300 (which proves the locale actually switches by asserting `"Se connecter"` ≠ `"Sign in"` — if fallback were silently masking, en would return the fr value). Any manufactured "canary key" would itself break parity. Kept in the inventory to preserve the sticky ID. |
| SDTEST-1304 | *to write* — `rel_time(at_ms)` produces localized strings per locale | SDUC-404 | **Red / P1** | Same sequential pattern; assert "à l'instant" (fr) vs "just now" (en) at t=now. |
| SDTEST-1305 | *to write* — `t!("login.device", device = "…")` interpolates `%{device}` | SDUC-405 | **Red / P1** | |
| SDTEST-1306 | *to write* — `t!()` with no variables ignores extras without erroring | SDUC-405 | **Red / P2** | Defensive; matches rust-i18n behaviour. |
| SDTEST-1307 | *to write* — `UiLanguage` round-trips through `shelldeck.toml` as snake_case | SDUC-400 | **Red / P1** | Lives in `shelldeck-core::config::app_config` — add there, not here. Cross-linked. |
| SDTEST-1308 | *to write* — Config without `ui_language` still parses (defaults to `System`) | SDUC-400 | **Red / P1** | Same location; back-compat with pre-i18n configs. |
| SDTEST-1309 | *to write* — Unknown OS locale resolves to `"fr"`, not `"en"` | SDUC-401 | **Red / P1** | Product default per AGENTS.md; regression sensor if someone flips the fallback. Needs an injectable locale-reader trait to test deterministically. |
| SDTEST-1704 | `i18n.rs::assert_operational_vocabulary_is_localized` (called by `locale_fr_and_en`) | SDUC-482 | Green | In both locales, unknown server status/priority tokens become a translated generic label; status-bar counters distinguish one/many and describe live activity; Server Sync and Recent Activity have identical names in the rail, Go menu, and view title. Folded into the one locale-mutating test to avoid process-global races. |

---

## 8a. `shelldeck-ui/terminal_view.rs` — CLI discovery helpers

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1333 | *retired — see § Retired tests* | SDUC-410 | Retired | 2026-08-06: coverage moved to SDTEST-1591 (`shelldeck-core` util). |
| SDTEST-1334 | *retired — see § Retired tests* | SDUC-410 | Retired | 2026-08-06: coverage moved to SDTEST-1591 (`shelldeck-core` util). |

## 8b. `shelldeck/src/tray/mod.rs` — pinned menu routing

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1336 | `tray::tests::pinned_menu_id_routes_to_connection` | SDUC-412 | Green | A tray id containing a valid UUID routes to that exact pinned connection. |
| SDTEST-1337 | `tray::tests::unknown_or_malformed_menu_id_is_ignored` | SDUC-412 | Green | Counter rows, unknown actions and malformed UUIDs cannot trigger a connection. |

---

## 8c. `shelldeck-ui/ai_assistant.rs`

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1341 | `ai_assistant.rs::stale_ai_response_is_rejected_after_context_invalidation` | SDUC-414 | Green | Pure request-generation gate extracted from the GPUI view; a response from a closed/previous context cannot overwrite the current draft. |
| SDTEST-1578 | `ai_assistant.rs::reopening_the_same_context_preserves_the_in_flight_request` | SDUC-414, SDUC-434 | Green | Added 2026-08-06. Reopening the Dock (same surface + title, payload may differ) re-prepares the Global context *without* invalidating the request gate, so a pending reply still lands with its loading state; a genuine surface/title switch still invalidates and drops the stale reply. Guards the Dock-reopen bug where the reply vanished without spinner or error. |
| SDTEST-1425 | *to write* — durable AI conversation renders Markdown for both roles | SDUC-414 | **Red / P1** | GPUI rendering: user and assistant messages interpret headings, emphasis, lists, links, fenced code, and tables; short user bubbles stay compact/right-aligned, long or structured bubbles use the 88% cap and grow to every wrapped line instead of clipping or collapsing to min-content; constrained conversation/header labels end with an ellipsis instead of a hard clip; the context chip never duplicates the composer action icons; the main-window overlay clips both outer right corners once, with no dim inner wedge; assistant Copy retains the exact Markdown source. Manually smoked on X11 on 2026-08-11 with short, threshold, long, hard-break, URL and structured-Markdown turns plus 8× top/bottom-right corner captures. On 2026-09-10 a Markdown table inside a Sheet answer collapsed every column to one glyph and the thread auto-scrolled into blank space; after the definite answer width of SDTEST-1925 it was re-smoked on X11 with that table conversation and a short "Bonjour" turn (readable columns, single-line bubble, metadata directly under the reply). |
| SDTEST-1600 | `ai_assistant.rs::compact_sheet_swaps_history_instead_of_reserving_a_column` | SDUC-414 | Green | The Sheet permits the scaled 240 px history column only at its 780 px design width. At 600 px the conversation retains the full 600 px reading measure and history becomes an exclusive full-width panel behind the header toggle, so no clipped rail can steal width from messages or the Composer. |
| SDTEST-1925 | `ai_assistant::tests::sdtest_1925_thread_widths_are_definite_and_bubbles_never_narrower_than_text` | SDUC-414 | Green | Added 2026-09-10. The thread content width is the reading measure minus both side paddings and never negative, and a compact user bubble is always at least its measured text plus padding, capped by the reading width. Guards two GPUI layout regressions: an assistant answer shaped at min-content collapsed a Markdown table to one glyph per column and inflated the scroll height, and a 6.5 px-per-character estimate wrapped the last glyph of short turns ("Bonjour" shown as "Bonjou" then "r"). |
| SDTEST-1601 | `ai.rs::conversation_titles_mark_new_and_legacy_truncation_with_an_ellipsis` | SDUC-414 | Green | New 56-character conversation titles append a Unicode ellipsis when the first message continues; legacy stored titles are recognized against the retained first user message and repaired for display. The history renderer also gives its title/meta column a definite post-button width so GPUI shapes an ellipsis instead of hard-clipping the row. Manually validated on X11 on 2026-08-17 with three long title/context pairs in an isolated profile, including the selected-row background. |
| SDTEST-1621 | `adabraka-ui::display::rich_text::tests::compact_heading_scale_is_relative_and_document_sizes_are_unchanged` | SDUC-414 | Green | A 12.5 px compact body produces the 18/16.5/15/14/13.25/12.5 px H1–H6 ramp, while document H1/H4/H6 stay 32/20/16 px. Manually validated with H1–H4 in an isolated 480 px GPUI render on X11 on 2026-08-17. |
| SDTEST-1426 | `ai_workflow.rs::only_read_only_free_form_ai_capabilities_render_as_markdown` | SDUC-418 | Green | Exhaustive capability classification renders Support/request summaries and Script explain/review as Markdown, while structured triage/diagnostic/naming and raw replies/scripts/commands/dispatch payloads cannot enter the Markdown path. |
| SDTEST-1604 | `markdown.rs::markdown_links_only_accept_absolute_http_urls_without_credentials` | SDUC-460 | Green | The application link boundary accepts normal public and loopback HTTP(S), while rejecting JavaScript/data/file/custom schemes, relative URLs, missing hosts and deceptive credential-bearing authorities before clipboard/open state exists. |
| SDTEST-1605 | `markdown.rs::ecosystem_domains_require_an_exact_host_or_subdomain_boundary` | SDUC-460 | Green | External-warning suppression is limited to exact Inklura/Bext/ShellDeck hosts and true subdomains; suffix and query-string spoofing remain external. |
| SDTEST-1606 | `adabraka-ui::display::markdown::tests::unsafe_markdown_destinations_stay_inert` | SDUC-460 | Green | The renderer itself preserves an unsafe link label without emitting an interactive `RichInline::Link`, providing defense in depth below the application popover. |
| SDTEST-1607 | `adabraka-ui::display::markdown::tests::markdown_images_are_links_not_automatic_network_fetches` | SDUC-460 | Green | A Markdown image becomes a deliberate validated link and never reaches the renderer's network-backed image block. |
| SDTEST-1608 | `adabraka-ui::display::markdown::tests::raw_html_is_not_exposed_as_rendered_content` | SDUC-460 | Green | Raw block/inline HTML tags and semantics are discarded while harmless inner text and surrounding Markdown prose remain plain and renderable. |
| SDTEST-1609 | *to write* — every free-form prose surface renders the shared secure Markdown interaction | SDUC-460 | **Red / P1** | GPUI integration: Requests/Tickets, Assistant chat/read-only tasks, Clippy result, Fleet prompt/result, Monique conversation/actions and site notes render headings/lists/code/tables; unsafe destinations and image syntax never fetch/open; every valid link shows the same copy/open panel and external-host warning; Copy/Edit/diff retain exact source. |
| SDTEST-1620 | `adabraka-ui::display::markdown::tests::adjacent_email_label_becomes_the_autolink_label_only` + link-shape regression table | SDUC-460 | Green | A Postmark/Outlook `[generated alt]<https://destination>` pair renders one link whose visible text is the generated label. Standard labelled Markdown, standalone/spaced autolinks and unsafe schemes retain their existing text, interaction and security behavior. Manually validated on the real `RE: CORRECTION JEU RENTREE` e-mail on X11 on 2026-08-17: no raw URL/brackets remained and clicking the label opened the external-domain confirmation. |
| SDTEST-1610 | `external_content.rs::slack_links_use_their_label_or_readable_url` | SDUC-461 | Green | Labeled Slack links and mail addresses expose their human label while a bare HTTP(S) link remains readable as its URL. |
| SDTEST-1611 | `external_content.rs::slack_references_are_readable_but_unknown_angle_text_is_preserved` | SDUC-461 | Green | Known channel, broadcast and user-group references gain readable prefixes, while unknown angle-bracket content survives unchanged. |
| SDTEST-1612 | `external_content.rs::external_titles_are_trimmed_and_kept_on_one_line` | SDUC-461 | Green | External titles collapse line breaks and repeated whitespace into the single-line label required by compact request surfaces. |
| SDTEST-1613 | *to write* — User request detail opens on the latest message and scrolls independently of its fixed identity and reply composer | SDUC-228 | **Red / P1** | GPUI integration: a short thread starts immediately below the fixed identity and grows downward; a thread taller than the 480 px detail sheet initially opens at the bottom, then wheels to both limits while only `user-sheet-body` moves. The complete title/status/site/age/actions heading and the non-shrinking composer footer remain visible and interactive at compact and wide widths. Manually revalidated on X11 on 2026-09-08 at 600 px with the short Avivre request and a real long request; the automated GPUI harness is still missing. |
| SDTEST-1428 | *to write* — both Assistant surfaces open the routed unsent request form | SDUC-452 | **Red / P0** | GPUI wiring: the main sheet closes into a prefilled New Request sheet; the standalone Dock reveals the main window and does the same; priority is preserved, normal chat stays in-place, logged-out routing only warns, and neither path calls the create API before the existing Create action. |
| SDTEST-1429 | `ai_assistant.rs::quick_actions_distinguish_immediate_submit_from_composer_prefill` | SDUC-453 | Green | Script Generate/Convert, Terminal Command, and Create Request on Issue/Terminal use dedicated editable-template keys; context-complete analyses such as Summary submit immediately, while chat Triage uses readable prose rather than the workflow-only JSON prompt. Since the 2026-08 tile redesign the two modes are no longer visually distinguished (no tooltips, no button-variant coding) — the pinned contract is purely behavioral: Submit sends immediately, Prefill only fills the composer. |
| SDTEST-1431 | `workspace::ai::tests::assistant_request_target_resolution_rejects_stale_and_ambiguous_matches` | SDUC-454 | Green | Exact case-insensitive ID/title and unique partial matches resolve; stale model-proposed IDs, missing targets, and ambiguous partial titles cannot navigate. |
| SDTEST-1432 | *to write* — both Assistant surfaces reuse typed workflows without finalizing actions | SDUC-454 | **Red / P0** | GPUI wiring: Script opens an unsaved generated form; Terminal and Support open the exact active target with routed instructions; Monique stages the existing confirmation; request navigation opens the resolved detail; missing/stale targets warn; no save, execute, send, or dispatch occurs before the existing explicit action. |
| SDTEST-1433 | `workspace::requests::tests::user_issue_refresh_forces_owner_scope_while_support_keeps_triage_filters` | SDUC-228 | Green | User polling always emits `mine=1` with no stale Support filters; Support retains the active triage query. |
| SDTEST-1715 | `workspace::requests::tests::owner_scoped_issue_rows_do_not_depend_on_requested_by_formatting` | SDUC-228 | Green | Once Manage answered an owner-scoped query, every returned request remains visible despite a divergent `requested_by`; a stale broader cache still requires the local identity match and cannot leak another requester's row. Manually validated on X11 on 2026-08-25: the demo returned two composite authors, and both the User overview count and request list remained at 2. |
| SDTEST-1716 | `workspace::user_home::tests::managed_site_public_links_are_normalized_and_http_only` | SDUC-440 | Green | A bare Manage host becomes an HTTPS public destination; existing HTTP(S) paths survive, while empty, non-web and credential-bearing values cannot produce an openable link. Manually validated on X11 on 2026-08-25: the two-site fixture exposed public, Manage and selection as three distinct actions, and choosing Atelier promoted its rich card. |
| SDTEST-1717 | `workspace::user_home::tests::user_information_uses_one_role_source_and_hides_empty_values` + `i18n::tests::fr_en_locale_key_parity` | SDUC-484 | Green | A non-empty normalized CM role bag wins even over contradictory capability flags, duplicates disappear, custom slugs become readable, legacy bag-less accounts get exactly one coherent fallback, and whitespace-only optional values produce no field row. The FR/EN catalogues keep matching singular/plural site-count keys. Manually validated on X11: the two human role badges agree with the header, absent timestamp rows vanish, and the Organisation card renders `1 site` or `N sites` without `site(s)`. |
| SDTEST-1718 | `settings::tests::user_general_settings_hide_every_dev_session_control` | SDUC-310 | Green | The shared General tab exposes both reconnect-on-startup and automatic tmux attachment only at the same Dev capability tier that unlocks Terminal and Editor; User/Support-only accounts expose neither. Manually validated on X11 on 2026-08-25 across both tiers: all four elements disappeared for the client and remained available for the super-admin. Extended 2026-11-11 (SDUC-574): the session daemon toggle follows the same tier and is offered on Unix only. |
| SDTEST-1719 | `support_view::tests::support_total_never_falls_below_the_received_ticket_list` | SDUC-440 | Green | A missing, zero, or stale-low `counts.all` is raised to the received ticket-list length before the shared Support presentation cache is updated; a higher server total and the genuine empty state remain unchanged. Manually validated on X11 on 2026-08-26 with `counts.all` omitted: the tab, header and All filter all displayed 4 above the four received rows. |
| SDTEST-1720 | `shortcut_reference::tests::shortcut_surfaces_share_one_ordered_platform_aware_catalog` | SDUC-485 | Green | Dashboard and empty Terminal resolve to the identical ordered reference; onboarding remains an ordered capability-safe subset; platform-specific split and zoom labels resolve correctly on macOS and elsewhere; every catalogue label resolves through i18n. Manually validated on X11 on 2026-08-26: Dashboard and Terminal rendered the same complete two-group reference without clipping, while About exposed the shared list plus Close/Quit through its existing scroll. |
| SDTEST-1721 | `sidebar::tests::rail_landmarks_keep_clear_icons_and_one_tool_group` | SDUC-443 | Green | The compact Dev rail has one divider before Recent Activity, which uses the same clock icon as the Go menu. Retired tools and Workspaces do not consume rail slots. |
| SDTEST-1722 | `onboarding_view::tests::sdtest_1722_dev_artwork_keeps_one_focus_and_badges_above_the_caption` | SDUC-481 | Green | At the 560×200 runtime size, the dense Scripts and Assistant compositions retain one product fragment and one semantic callout at most; every badge previously placed from the bottom is anchored from the safe top edge above the caption gradient. Manually validated on X11 on 2026-08-26: Dev steps 3 and 5 expose readable commands/composer content, and step 2's badge remains wholly above its caption. |
| SDTEST-1723 | `cloud_account::tests::forgot_password_url_targets_the_manage_recovery_page` | SDUC-315 | Green | Password recovery follows the configured Manage origin, trims a trailing slash, and lands on the server's real `/manage/forgot-password` page. |
| SDTEST-1724 | `login_form::tests::alternative_login_methods_are_complete_and_collapsed_by_default` | SDUC-315 | Green | Other methods starts closed and retains exactly SSO, Google, GitHub, and provider-less browser password routing. Manually validated on X11 on 2026-08-26: the native form is the only initial path, its recovery link sits beside Password, and one disclosure reveals four distinctly labelled alternatives. |
| SDTEST-1725 | `config::issues::tests::issue_counts_follow_filter_and_optimistic_mutations` + `support_view::requests::tests::request_status_pills_map_to_server_counts_in_display_order` + `support_view::tests::request_total_keeps_the_server_universe_above_the_loaded_page` + Manage `ShellDeck issue status counts` | SDUC-486 | Green | Manage counts all six statuses only inside the authorized/non-status-filter universe; ShellDeck defaults and deserializes the additive payload, maps the four visible pills in display order, keeps totals coherent across optimistic status/create/delete changes, and retains a server total larger than the capped loaded page for home/navigation labels. The virtual list remains bounded to received rows. Manually validated on X11 on 2026-08-26: Toutes 5, À traiter 2, En cours 2 and Résolues 1 remained stable after À traiter narrowed the list to two rows. |
| SDTEST-1793 | `i18n::tests::locale_fr_and_en` | SDUC-484 | Green | Les timestamps de compte RFC 3339 deviennent aujourd’hui/hier/date dans le fuseau local, avec ordre de date français ou anglais ; une ancienne valeur non RFC 3339 reste lisible au lieu de disparaître. |
| SDTEST-1794 | *to write* — User request detail keeps identity, metadata and destructive actions on separate levels | SDUC-228 | **Red / P1** | GPUI integration at 550 px: the complete non-ellipsized title owns the first row beside one round overflow trigger; a full-width border precedes the thread; 22 px status/site chips retain the state dot, site icon and full customer-facing name; opening age and GitHub context wrap with them; the titled Actions popover exposes deletion, dismisses itself and opens the existing confirmation without issuing a delete call. |
| SDTEST-1795 | `workspace::user_home::tests::user_home_compact_breakpoint_tracks_ui_scale` | SDUC-440 | Green | L’en-tête du compte, la bannière et les lignes Sites/Demandes passent ensemble dans leur composition compacte à 600 px logiques ou moins, restent larges au-dessus et suivent le facteur d’échelle de l’interface. Validation X11 à 600, 700, 900, 1000, 1081 et 1210 px : identité et actions ne débordent pas ; la bannière reste lisible ; à 600 px, nom ou titre possède sa rangée, les métadonnées sont séparées de 8 px et les slots de 4 px ; à 1000 px, les lignes horizontales restent intactes. |
| SDTEST-1796 | `settings::tests::settings_compact_breakpoint_tracks_ui_scale` | SDUC-310 | Green | À 600 px logiques, le rail fixe devient une barre horizontale complète et le scroller est borné par un shell `flex_1 + min_w(0)` ; Général garde ses toggles, Apparence replie ses cartes, À propos conserve sa carte et ses valeurs. Le breakpoint suit l’échelle UI. Validation X11 à 600 et 1000 px, avec coins bas arrondis flottants portés par la racine opaque des Paramètres. |
| SDTEST-1797 | `support_view::thread::tests::cid_markers_resolve_to_attachment_names_or_a_readable_fallback` | SDUC-460 | Green | Les marqueurs Outlook `[cid:filename@opaque-id]` sont adaptés uniquement à l'affichage : un fichier du même message est nommé comme image intégrée jointe, une référence absente devient une image intégrée indisponible, et ni l'identifiant opaque ni une fin de message après marqueur mal formé ne sont perdus. Tickets, Demandes Support et détail Utilisateur partagent cet adaptateur ; la source et l'action Copier restent intactes. Validation X11 à 600 px avec la fixture Ticket non persistante : les deux substituts apparaissent au-dessus de la galerie, sans aucun fragment CID. |
| SDTEST-1798 | `fleet_view::tests::platform_cockpit_switches_to_one_accessible_panel_at_compact_width` | SDUC-476 | Green | Sous 1 000 px logiques, le poste de contrôle remplace ses deux colonnes fixes par deux vues Ressources/Sessions explicites et pleine largeur ; le breakpoint suit l'échelle UI. Les actions Ressource et Session possèdent leur propre rangée compacte, l'en-tête conserve état de connexion et actualisation, et les badges de type/état gardent leur largeur intrinsèque devant un identifiant secondaire tronquable. |
| SDTEST-1799 | `workspace::fleet::tests::platform_failure_policy_backs_off_and_logs_once_per_outage` | SDUC-476 | Green | La projection saine est relue au plus toutes les 10 s. Un épisode d'échec ne journalise que sa première erreur Plateforme et borne ses nouvelles tentatives réseau à 30, 60 puis 120 s ; Actualiser reste immédiat. L'alerte persistante réserve sa propre rangée au-dessus des panneaux. |
| SDTEST-1800 | `recent_view::tests::recent_compact_layout_and_row_heights_are_scale_aware` | SDUC-409 | Green | Sous 1 000 px logiques, l'en-tête et la recherche d'Activité se superposent ; chaque entrée réserve 116/136 px pour un titre sur deux lignes et une rangée d'actions distincte. Les hauteurs virtuelles et le breakpoint suivent l'échelle UI. Validation X11 à 600 et 1210 px : aucun titre ni bouton n'est coupé et le gabarit large reste intact. |
| SDTEST-1801 | `sites_view::tests::sites_compact_layout_breakpoint_is_scale_aware` | SDUC-443 | Green | Sous 1 000 px logiques, Sites force des cartes pleine largeur contenues et remplace la liste par un détail unique dont informations et actions partagent le même scroller ; le tableau large reste inchangé. Le breakpoint suit l'échelle UI. Validation X11 à 600 et 1210 px avec 2 466 sites et ouverture/défilement du détail. |
| SDTEST-1802 | `script_editor::tests::scripts_compact_layout_breakpoint_is_scale_aware` | SDUC-443 | Green | Sous 1 000 px logiques, Scripts n'affiche qu'un niveau à la fois : liste pleine largeur, puis éditeur avec retour explicite ; le master/detail large reste inchangé. Le breakpoint suit l'échelle UI. Validation X11 à 600 px sur liste, sélection, retour et actions d'éditeur. |
| SDTEST-1803 | `status_bar::tests::status_bar_compact_breakpoint_tracks_ui_scale` | SDUC-443 | Green | Sous 800 px logiques, la barre d'état Dev conserve les trois compteurs d'activité et l'espace borné d'une notification/mise à jour, mais masque branche Git, aide de palette et version par défaut ; la rangée complète revient au seuil et suit l'échelle UI. Validation X11 à 600 et 1 210 px : aucune collision étroite, métadonnées larges intactes. |
| SDTEST-1804 | `workspace::chrome::tests::global_overlay_transition_closes_all_titlebar_menus` | SDUC-496 | Green | Une transition globale remet ensemble à faux les propriétaires des menus compte, mode et site. Raccourci, menu d'application et entrée publique ouvrent la palette par ce même chemin ; changer de destination répète la fermeture. Validation X11 réelle : compte ouvert → `Ctrl+Maj+P` → « Plateforme » n'empile aucun calque et ne laisse aucun menu sur la vue cible. |
| SDTEST-1805 | `ai_assistant::tests::compact_sheet_header_title_has_a_visible_ellipsis` | SDUC-414 | Green | Dans le Sheet compact, un titre façonné de plus de 32 caractères est raccourci aux frontières Unicode et se termine réellement par `…` avant les pastilles/actions intrinsèques ; un titre court ou tout titre large reste identique. Validation X11 à 600 px avec cinq tâches : historique, titre, compteur, séparateur et fermeture tiennent dans le header. |
| SDTEST-1806 | `workspace::chrome::tests::site_switcher_labels_keep_an_explicit_ellipsis` | SDUC-497 | Green | Les libellés longs du sélecteur de site portent un marqueur `…` source-level aux frontières Unicode, tandis que les valeurs courtes restent intactes et que la valeur complète alimente le tooltip. Validation X11 réelle à 600 et 1 210 px : lignes de sites contenues, troncature visible même devant le badge « connexions », nom intégral révélé au survol et panneau toujours dans la fenêtre. |
| SDTEST-1807 | `i18n::tests::locale_fr_and_en` + `i18n::tests::fr_en_locale_key_parity` | SDUC-498 | Green | Un `instance SDK request failed: HTTP 404` reçoit dans les deux locales un diagnostic Instance/route/version sans « portail », code HTTP ni URL interne ; une panne transport masque aussi l’adresse loopback. Les sept classes Instance possèdent des clés FR/EN en parité. Validation X11 réelle à 600 et 1 210 px : le 404 de `/__bext/sdk/site/list` produit une alerte bornée et arrondie, tandis que le détail exact reste dans le log. |
| SDTEST-1808 | `status_bar::tests::status_metrics_have_distinct_semantic_icons` + `status_bar::tests::status_bar_compact_breakpoint_tracks_ui_scale` | SDUC-443 | Green | Connection and running-script counters retain distinct semantic icons (`server`, `play`) and localized tooltips. The retired manual-forward counter is absent. |
| SDTEST-1910 | `support_view::tests::support_detail_compacts_at_a_scale_aware_short_height` | SDUC-229 | Green | Sous 520 px logiques de hauteur, Tickets et Demandes Support activent la même variante courte ; le seuil suit l'échelle UI. Validation X11 à 600 × 400 puis 1 210 × 810 : titre et sélecteurs essentiels restent dans l'en-tête, les métadonnées secondaires et aides clavier cèdent leur place, et le fil conserve une zone lisible au-dessus du Composer accessible. |
| SDTEST-1911 | *to write* — User New Request sheet scrolls to its primary action at minimum height | SDUC-228 | **Red / P0** | GPUI integration at 600 × 400: the form keeps its natural height inside the single sheet-body scroller; wheel navigation reaches title, body, attachment state and Create without clipping the Composer footer. Manually validated on X11 on 2026-09-08 with an unsent title/body draft; Create became visible and enabled, and no request was submitted. |
| SDTEST-1912 | `support_view::tests::support_drafts_are_scoped_by_surface_and_record` | SDUC-229 | Green | Le stockage de session distingue Ticket et Demande même si leurs identifiants coïncident, isole chaque dossier et retire uniquement le brouillon explicitement vidé. Validation X11 à 600 × 600 : texte Demande conservé après Retour à la liste, texte Ticket conservé séparément, puis brouillon Demande restauré après le changement d'onglet ; aucun envoi. |
| SDTEST-1913 | `workspace::user_home::tests::user_sites_empty_state_distinguishes_account_from_filtered_results` + `i18n::tests::locale_fr_and_en` + `i18n::tests::fr_en_locale_key_parity` | SDUC-440 | Green | Le modèle distingue une collection réellement vide d'un filtre sans résultat et les libellés FR/EN interpolent la requête sans laisser de placeholder littéral. Validation X11 sur le vrai compte de 100 sites à 600 × 600 : une recherche absente masque Manage/Sync, affiche seulement « Effacer la recherche », puis le clic vide le champ et restitue immédiatement la liste. |
| SDTEST-1914 | `workspace::request_views::tests::user_request_sheets_share_a_scale_aware_full_width_compact_layout` | SDUC-228 | Green | Création et détail utilisent une décision de layout unique : 600 px à l'échelle normale et 1 200 px à 200 % produisent une feuille plein écran ; au-dessus du breakpoint, la feuille conserve 480 px. Validation X11 à 600 × 600 : « Nouvelle demande » ne laisse plus de bande du contenu précédent ; à 1 210 × 810, la composition latérale demeure inchangée. |
| SDTEST-1915 | *to write* — User shell and Sites heading stay reachable while the directory scrolls | SDUC-440 | **Red / P1** | GPUI integration with 100 sites at 600 × 600: twelve wheel steps change the visible virtualized rows without moving the account shell, four User tabs, Mes sites title, or live search; switching to Demandes remains immediate from that scrolled state. Manually validated on X11 on 2026-09-08; the automated GPUI harness is still missing. |
| SDTEST-1916 | *to write* — User actions expose visible focus and keyboard activation | SDUC-440 | **Red / P1** | GPUI integration: Tab/Shift+Tab traverse account Manage/sync, four User tabs, New Request, public/Manage/select/wp-admin/area actions, recent requests, and main request rows; every target paints the same 2 px theme ring without geometry movement or mouse-focus residue, and Enter/Space execute exactly the click behavior. Manually validated on X11 on 2026-09-09 at 1 210 × 810: Tab from Sites search visibly framed the first public action and Enter opened that exact destination; the automated GPUI harness is still missing. |
| SDTEST-1917 | `workspace::requests::tests::new_request_discard_guard_covers_text_ai_url_and_attachments` | SDUC-228 | Green | Whitespace-only buffers remain clean, while title, details, AI prompt, a pending attachment URL, or any attached image independently activate the discard guard. Manual X11 validation on 2026-09-09 at 1 210 × 810 covered close × and Escape, safe Continue/second-Escape focus return with the title/body intact, explicit destructive discard, and a clean reopened sheet; no request was submitted. |
| SDTEST-1918 | `navigation::menu::tests::menu_height_tracks_available_viewport` | SDUC-443 | Green | Le plafond du menu reste à 400 px en fenêtre haute, suit exactement l'espace disponible sous son ancre à 400 px, et conserve un plancher utile lorsque l'ancre est très basse. Validation X11 à 600 × 400 : le panneau « Aller » reste intégralement dans la fenêtre et la molette atteint sa dernière ligne. |
| SDTEST-1919 | `sidebar::tests::rail_scroll_index_accounts_for_tool_group_divider` | SDUC-443 | Green | ScrollHandle indices count the divider before Recent; Agents, Recent and File Editor target the current children. Removed rail slots (Connections included) have no scroll index and Settings stays pinned outside the scroller. |
| SDTEST-1920 | `menu_bar::tests::dev_go_marks_only_the_current_destination` | SDUC-443 | Green | Une seule destination « Aller » reçoit l'état actif qui pilote le scroll initial ; Bext Cloud peut être sélectionné tout en bas sans marquer une seconde entrée. Validation X11 à 600 × 400 : après navigation vers Bext Cloud puis réouverture, le menu révèle directement sa dernière ligne cochée sans dépasser la fenêtre. |
| SDTEST-1345 | *to write* — integrated AI affordances follow backend and per-surface availability | SDUC-413, SDUC-418 | **Red / P1** | GPUI wiring: Support/Script buttons stay hidden when disabled and emit the exact selected target when enabled. |
| SDTEST-1346 | *to write* — accepting an integrated draft prepares but never finalizes the action | SDUC-414, SDUC-418 | **Red / P0** | GPUI workflow: Support fills the reply composer without sending; Scripts fills the inline buffer without saving or executing. |
| SDTEST-1349 | *to write* — Script form AI generation populates only unsaved form fields | SDUC-414, SDUC-418 | **Red / P1** | GPUI wiring: explicit prompt → loading state → validated name/description/language/category/body insertion; target/host unchanged, no save and no execution. |
| SDTEST-1351 | *to write* — failed latest Script execution exposes correction without auto-run | SDUC-414, SDUC-418 | **Red / P0** | GPUI wiring: button hidden for running/success/no-history, visible for the selected script's latest non-zero exit, accepting opens unsaved inline editing only. |
| SDTEST-1354 | *to write* — request AI actions use the selected issue and never submit | SDUC-414, SDUC-420 | **Red / P0** | GPUI wiring: reply/summary/triage target the selected request; accepting a reply fills the composer without posting a comment. |
| SDTEST-1355 | *to write* — large User and Support lists preserve row routing while virtualized | SDUC-421 | **Red / P1** | GPUI integration: with 250 mixed records, scroll/filter/select/context-menu/delete still target the exact visible record while only the viewport range is rendered. |
| SDTEST-1357 | *to write* — New Request AI generation only fills the current unsent sheet | SDUC-414, SDUC-422 | **Red / P0** | GPUI wiring: AI panel starts collapsed and resets on close; explicit instructions show loading, valid structured output fills title/body/priority without submitting, and a response arriving after close cannot overwrite a later draft. |
| SDTEST-1359 | *to write* — structured request triage requires explicit staff confirmation | SDUC-414, SDUC-423 | **Red / P0** | GPUI wiring: staff sees before/after priority and assignee plus rationale/actions; apply revalidates target and agent, non-staff cannot emit mutations, and no-change/invalid proposals keep Apply disabled. |
| SDTEST-1360 | *to write* — Support conversion opens a source-aware unsent draft | SDUC-424 | **Red / P0** | GPUI wiring: Convert pre-fills title/body and `source=support`, does not call create, and close followed by New Request resets the source to `user`. |
| SDTEST-1361 | *to write* — Terminal diagnostic context opens a bounded request draft | SDUC-425 | **Red / P0** | GPUI wiring: selection wins over visible output, session identity is revalidated, source is `shelldeck`, and opening/AI adjustment never executes or creates anything. |
| SDTEST-1362 | `ai.rs::generated_name_json_is_short_single_line_text` | SDUC-426 | Green | Strict JSON naming accepts a short one-line name and rejects multiline or over-80-character output. |
| SDTEST-1363 | `workspace/ai_routing.rs::a_resumed_name_never_lands_on_a_different_form` + `::terminal_names_by_session_id_and_the_request_draft_by_being_open` | SDUC-426 | Green | 2 tests. Found a real defect, not a drift risk: Script and Tunnel naming carried the **literal** `"script-form"` / `"tunnel-form"` as their target, which named no entity at all. Since a naming task can be parked and resumed from the task center once another form is open, an accepted name landed on whichever form happened to be open. Both now carry the form's GPUI entity id, and `resolve_naming_application` compares it. The Accept-only and Cancel halves stay uncovered — those are view wiring. |
| SDTEST-1364 | `ai.rs::action_plan_rejects_mismatched_payload_and_redacts_content_from_audit` | SDUC-427, SDUC-428 | Green | Rejects kind/payload mismatches and proves audit metadata excludes the executable payload. |
| SDTEST-1365 | `workspace/ai_routing.rs::only_an_automatic_policy_on_a_non_high_risk_action_skips_the_dialog` + `::an_automatic_policy_never_promotes_an_action_the_caller_cannot_perform` + `::each_payload_is_gated_by_the_surface_that_owns_it` + `::a_signed_out_session_performs_no_ai_action` | SDUC-427 | Green | 4 tests. The staging decision is extracted into a pure `route_ai_action`, so the safety rules of [`.agents/ai.md`](../../.agents/ai.md) are checkable without a GPUI context: `High` risk always confirms whatever the policy says, `Preparation` never executes, and **permission is decided before policy** so an `Automatic` setting cannot promote an action the caller may not perform. The automatic path still routes through `confirm_ai_action`, which revalidates the target — a skipped dialog, not a bypassed gate. What stays uncovered here is the *dialog rendering* half (Accept inserts, Cancel is inert): that is genuine view wiring and belongs to whatever harness REL-006's remaining lines get. |
| SDTEST-1366 | `workspace/ai_routing.rs::a_timeout_never_stops_a_run_it_does_not_own` | SDUC-428 | Green | No fake clock needed as this line assumed: what matters is not *when* the timer fires but *what it decides* when it does. That decision is extracted into `ai_timeout_outcome` and both timers — script and terminal — call it. An AI timeout is detached and cannot be cancelled, so it always outlives its run; firing on whatever occupies the target at that moment would stop a newer, unrelated execution. Covers the three ways ownership is lost: a newer action took the target, the run finished and was untracked, and the target is no longer running. |
| SDTEST-1368 | *to write* — AI task center routes exact targets and only exposes valid actions | SDUC-429 | **Red / P0** | GPUI wiring: actionable count matches the titlebar badge; resume/open/stop/delete route by task ID, active tasks survive sheet closure, and stale active states recover as cancelled after restart. |
| SDTEST-1370 | *to write* — AI policy controls drive the executable workflow action | SDUC-430 | **Red / P0** | GPUI wiring: Settings persists each capability independently; Prepare hides/blocks Execute, Confirm opens the second dialog, Automatic executes moderate actions directly, and High risk still opens confirmation. |
| SDTEST-1372 | *to write* — Terminal diagnostic steps remain explicit and target-safe | SDUC-431 | **Red / P0** | GPUI wiring: structured steps render without raw JSON, each step revalidates the active session and opens high-risk confirmation, full-plan execution advances only after matching OSC 133 completion, stops on failure, and Ctrl+C remains available. |
| SDTEST-1374 | `issue_attachments.rs::rejects_extension_spoofing` + `recognizes_png_magic` | SDUC-432 | Green | Pure local intake guard: accepted formats are identified by bytes, never filename alone. |
| SDTEST-1375 | *to write* — attachment picker routes URL/paste/drop/file/capture drafts to the exact composer | SDUC-432 | **Red / P0** | GPUI integration: each source adds one removable preview to the active New Request, request comment, Support request comment, ticket reply, or internal note; changing target clears drafts; submission uploads once and preserves drafts on failure. Opening a preview must reuse the shared lightbox; it and the capture annotator repeat the floating-window radius on their opaque roots and stay square when maximized. |
| SDTEST-1593 | *to write* — Linux area capture distinguishes tool-missing from user cancellation | SDUC-432 | **Red / P2** | `issue_attachments.rs::capture_region` filters `gnome-screenshot`/`spectacle`/`import` through `util::executable_on_path` and must return the dedicated `attachments.capture.tool_missing` error when none is installed, and the cancelled message otherwise. Extract the installed-tools decision into a pure helper to test without spawning anything. |
| SDTEST-1423 | `attachment_annotator.rs::empty_export_preserves_original_draft` + `annotation_export_is_a_valid_changed_png` | SDUC-432 | Green | Pins cancel/no-op preservation and proves a real annotation exports a distinct valid PNG without touching the original capture. |
| SDTEST-1376 | *to write* — shared multi-line Input follows native wrapped-line editing semantics | SDUC-433 | **Red / P0** | GPUI integration: Up/Down retain visual X, Shift selection paints across hard/soft lines, Home/End stay on the visual row, mouse placement matches the glyph, wheel input scrolls a capped field, and `max_rows` keeps the caret visible. |
| SDTEST-1377 | `workspace/palette.rs::a_regular_account_is_offered_no_support_or_dev_command` + `::inklura_support_reaches_triage_but_never_dev` + `::a_super_admin_gets_dev_commands_only_while_in_dev_mode` + `::ai_commands_appear_only_when_their_backend_is_configured` | SDUC-152, SDUC-310 | Green | 4 tests. **Not GPUI integration** as this line assumed: `base_palette_actions` is already a pure associated fn, so the whole role × surface matrix is asserted directly. The load-bearing case is a super-admin standing in User mode — Dev commands follow the *surface*, not the privilege, and gating them on capability alone would leak the Dev block into the customer-facing palette. Execution-side gating is deliberately left where it is: every Dev route goes through `enter_dev_mode`, which both checks the capability **and** performs the switch, so a central pre-gate would duplicate it rather than consolidate it. The Settings tab half (`set_dev_tabs_enabled`) stays uncovered — its only logic is three lines bouncing the active tab, and its input `can_access_mode(Dev)` is already pinned by SDTEST-184. |

---

## 8d. `shelldeck` AI Dock and desktop companion

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1380 | `tray::tests::assistant_menu_id_routes_to_dock_show` | SDUC-434 | Green | The stable tray item ID routes to idempotent `ShowAiDock`. |
| SDTEST-1381 | `main::tests::ai_dock_toggle_reuses_the_existing_window` | SDUC-434 | Green | Pure window-state decision: absent creates, hidden shows, visible hides; repeated toggles never request a second creation. |
| SDTEST-1383 | `main::tests::companion_hidden_start_requires_an_available_tray` | SDUC-435, SDUC-558 | Green | Default Agents and explicit full-app launches honor hidden start only with a live tray and defer Workspace creation; explicit `--agents` forces a visible window. Every no-tray combination stays recoverable. |
| SDTEST-1384 | `main::tests::ai_dock_is_anchored_to_the_display_right_edge` | SDUC-434 | Green | The fixed 480 px Dock preserves the supplied display's vertical bounds and shares its right edge. |
| SDTEST-1385 | `main::tests::ai_dock_global_shortcut_is_parseable` | SDUC-434 | Green | The platform-specific default global shortcut is accepted by GPUI's keystroke parser. |
| SDTEST-1386 | `main::tests::command_palette_global_shortcut_is_parseable` | SDUC-436 | Green | The standalone palette's platform-specific global shortcut is accepted by GPUI's keystroke parser. |
| SDTEST-1388 | `main::tests::reachable_dynamic_icons_are_embedded` | SDUC-438 | Green | Every dynamically selected icon used by AI actions and Alert variants resolves to an SVG embedded in the application binary. |
| SDTEST-1424 | `main::tests::contextual_inklura_animations_are_embedded_webp_assets` | SDUC-438, SDUC-566 | Green | Every contextual Inklura motion used by AI generation and terminal/site empty states resolves to an embedded RIFF/WebP payload. |
| SDTEST-1390 | *to write* — New Request site picker searches, defaults, resets, and submits the exact site | SDUC-222, SDUC-228 | **Red / P1** | GPUI wiring: options mirror the Manage directory, the active site is selected on open, « Aucun site précis » clears targeting, close resets the draft, and submission resolves the selected id back through the current directory before posting. |
| SDTEST-1391 | `main::tests::hidden_companion_start_defers_workspace_creation` | SDUC-435 | Green | The boot policy constructs `Workspace` only for a visible main-window start; implicit default Agents startup preserves hidden companion mode and its retained launch intent until a command needs application state. |
| SDTEST-1393 | `main::tests::companion_runtime_owns_global_shortcut_routing` | SDUC-434, SDUC-436 | Green | The application-level runtime maps only the two registered global IDs to Dock/palette commands and rejects unknown IDs. |
| SDTEST-1394 | `main::tests::deferred_workspace_data_merge_preserves_ssh_alias_precedence` | SDUC-435 | Green | The deferred loader preserves startup merge semantics: SSH aliases retain precedence and unique manual connections are appended. |
| SDTEST-1396 | Linux controlled process benchmark (`2e0501c` vs `4139880`) | SDUC-435 | Green | Same debug target/config: hidden-ready time moved from 663 ms to 478 ms (−28 %); RSS after 1 s remained effectively flat at 182004 vs 182092 KiB and thread count stayed 32. Indicative local measurement, not a release-build performance gate. |
| SDTEST-1397 | `global_hotkey::wayland::tests::{portal_trigger_uses_xdg_shortcut_syntax,portal_ids_round_trip_and_reject_foreign_values,unsupported_portal_key_is_rejected_before_requesting_permission}` | SDUC-434, SDUC-436 | Green | GPUI fork tests pin XDG trigger syntax (`CTRL+SHIFT+space`), activation-ID routing, and rejection before any permission request for keys the portal cannot express. Live portal dialogue/activation remains an environment test on Wayland. |
| SDTEST-1398 | `main::tests::companion_shortcuts_register_and_unregister_without_restart` | SDUC-434 | Green | A fake platform registry proves initial registration, no duplicate operation for an unchanged snapshot, immediate unregister, failed-register state retention, and a successful retry without restarting. |
| SDTEST-1399 | Linux/X11 runtime smoke: Settings palette toggle off → on | SDUC-434 | Green | The live Settings event persisted `global_palette_shortcut_enabled`, crossed the Workspace/runtime boundary, logged immediate native `unregistered`, then `registered` on re-enable without restarting ShellDeck. The preference was restored enabled afterward. |
| SDTEST-1401 | `settings::tests::shortcut_capture_requires_modifier_and_rejects_duplicate` | SDUC-434 | Green | Capture rejects a bare key, rejects the other Companion shortcut, accepts and canonicalizes a modified key, and formats the persisted combination for display. |
| SDTEST-1402 | `main::tests::custom_shortcuts_replace_native_registration_and_surface_conflicts` | SDUC-434 | Green | Changing a persisted combination unregisters the previous native binding before registering the replacement; a duplicate leaves only one binding and exposes Conflict for the other. |
| SDTEST-1403 | `main::tests::wayland_portal_result_replaces_pending_status` | SDUC-434 | Green | The runtime state reducer replaces Wayland pending with Registered or the exact asynchronous portal error. |
| SDTEST-1404 | `global_hotkey::wayland::tests::portal_registration_results_report_partial_acceptance` | SDUC-434 | Green | A partial portal response reports accepted IDs and explicit failure for omitted shortcuts, allowing Settings to leave pending state per shortcut. |
| SDTEST-1405 | `main::tests::assistant_deep_link_show_is_idempotent` | SDUC-407, SDUC-434, SDUC-435 | Green | After the shared auth gate, the Assistant deep link creates a missing Dock and shows a hidden or already-visible Dock without toggling it off. |
| SDTEST-1406 | `command_palette::tests::keyboard_navigation_wraps_and_pages_without_leaving_results` | SDUC-436 | Green | Arrow/Tab navigation wraps, Home/End select bounds, Page Up/Page Down clamp by eight results, and an empty result set stays at index zero. |
| SDTEST-1408 | `tray::tests::ai_tasks_menu_id_routes_to_task_center` | SDUC-429, SDUC-434 | Green | The stable clickable AI-task row routes to the task center command rather than toggling the Dock or revealing the main window. |
| SDTEST-1409 | `main::tests::task_center_request_always_shows_the_existing_dock` | SDUC-429, SDUC-434 | Green | A missing Dock is created and a hidden or visible Dock is shown idempotently, so selecting the tray task indicator never hides it. |
| SDTEST-1410 | `tray::tests::macos_template_asset_is_retina_monochrome_with_transparent_background` | SDUC-434 | Green | The dedicated 36×36 Retina asset decodes, contains only black visible pixels, keeps transparent corners/background, and has non-trivial bounded mark coverage. macOS alone enables AppKit template rendering. |
| SDTEST-1411 | `tray::tests::native_menu_snapshot_preserves_fail_closed_actions_counters_and_pins` | SDUC-429, SDUC-412, SDUC-434 | Green | One immutable GPUI menu snapshot keeps signed-out session actions non-interactive, retains exact live counters, and binds a pinned label to its exact UUID command. Native visual/event smoke remains a release check. |
| SDTEST-1812 | `tray::tests::sdtest_1812_windows_tray_asset_is_a_decodable_ico` | SDUC-434, SDUC-435 | Superseded | The generic Windows `image` decoder rejects an embedded PNG color format that Win32 accepts, so this smoke is no longer a CI gate. SDTEST-1814 exercises GPUI's actual ICO selector and SDTEST-1815 proves the shipped resource crosses the native HICON boundary. |
| SDTEST-1813 | `platform::windows::{platform::tests::sdtest_1813_taskbar_created_message_registration_is_live, tray::tests::sdtest_1813_explorer_restart_readd_is_authoritative_and_retains_icon}` | SDUC-435 | Green | Native Windows registers Explorer's recovery broadcast. A restart clears stale availability before the retry, sends the retained HICON through an exact icon-bearing `NIM_ADD`, preserves custody on refusal, and marks the tray available only on acceptance. |
| SDTEST-1814 | `platform::windows::tray::tests::sdtest_1814_ico_resource_selects_closest_then_highest_depth` | SDUC-434, SDUC-435 | Green | GPUI's actual ICONDIR parser selects the closest requested dimensions, breaks equal-size ties toward higher depth, and rejects overlapping or invalid directory ranges. |
| SDTEST-1815 | `platform::windows::tray::tests::sdtest_1815_shell_deck_ico_creates_a_native_hicon` | SDUC-434, SDUC-435 | Green | Native Windows CI passes ShellDeck's shipped ICO through GPUI's selector and the real `CreateIconFromResourceEx` boundary, then destroys the returned HICON. |
| SDTEST-1412 | `workspace::ssh::tests::only_unexpected_ssh_transport_loss_notifies_with_exact_identity` | SDUC-439 | Green | The session-end reducer keeps explicit tab closes and clean remote exits silent, while unexpected transport loss emits one notification carrying the exact connection display name. |
| SDTEST-1414 | *to write* — User/Support home dashboards route to their operational tabs | SDUC-440 | **Red / P1** | GPUI integration: both modes start on Accueil; every Support counter clears stale constraints and opens the exact advertised queue; the greeting addresses « équipe Support » directly; the action banner and priority-list column keep distinct headings; priority-ticket and recent-request rows open their real detail; User exposes Sites/Requests only as primary tabs, keeps New Request as its sole quick action, and gives each site distinct public/Manage/select actions; sync acts on the current Manage account; onboarding omits Dev cards/media/shortcuts for non-Dev roles. Manually validated on X11: the User quick action opened creation on 2026-08-25, and the Support greeting rendered exactly « Bonjour, équipe Support » on 2026-08-26. |
| SDTEST-1614 | `support_view::home::tests::support_home_targets_route_to_the_expected_section_and_ticket_filter` | SDUC-440 | Green | The five home destinations map exhaustively to Requests or to the exact All/Open/SLA/Unassigned ticket filter, preventing a visually correct card from opening the wrong queue. |
| SDTEST-1615 | `support_view::home::tests::support_home_attention_orders_sla_then_urgent_then_unassigned` | SDUC-440 | Green | The attention preview excludes closed tickets and orders actionable work by SLA risk, urgent priority, missing owner, then recency. |
| SDTEST-1616 | `workspace::render::tests::workspace_status_bar_is_exclusive_to_authenticated_dev_mode` | SDUC-437 | Green | User, Support and the mandatory welcome screen omit the technical footer; an authenticated Dev workspace retains it. |
| SDTEST-1617 | *to write* — Support Tickets and Requests expose the same functional refresh control | SDUC-462 | **Red / P1** | GPUI integration: both list headers show the same icon, localized label, geometry and focusable `Button`; clicking Tickets emits `Refresh`, clicking Requests emits `IssuesRefresh`, and neither control alters filters or selection. Manually validated on X11 on 2026-08-17 after rebuilding `dev`; the automated GPUI harness is still missing. |
| SDTEST-1695 | `onboarding_view::tests::sdtest_1695_the_run_follows_the_mode_and_the_modes_slide_follows_capability` | SDUC-481 | Green | One table pins all three runs plus the cross cases: the sequence follows the effective mode while the closing modes slide follows `allowed_modes`, so a super-admin in User mode gets the User run with the Dev-accented slide. Across every tier and landing mode the modes slide appears exactly once, only when switchable, and always last. |
| SDTEST-1696 | `onboarding_view::tests::sdtest_1696_every_slide_resolves_its_copy` | SDUC-481 | Green | Every slide resolves `title`/`intro`/`media_caption` and a title/body pair per bullet, plus the shared mode and shortcut keys. `rust_i18n` renders a missing key as the key itself, so a typo in `key()`/`bullets()` or a forgotten locale line would otherwise ship `onboarding.dev.tunnels.presets_body` to the user. Uses the ambient locale deliberately — `set_locale` is process-global and races the suite; SDTEST-1302 already pins fr/en parity. |
| SDTEST-1697 | `onboarding_view::tests::sdtest_1697_every_slide_asset_is_embedded_and_listed` | SDUC-481 | Green | Each slide's artwork appears in both `main.rs` tables (`include_bytes!` and `Assets::list`). Neither is compiler-checked, and an unregistered path fails the image load silently, leaving an empty hero zone. |
| SDTEST-1698 | `onboarding_view::tests::sdtest_1698_runs_cover_every_slide` | SDUC-481 | Green | The union of every reachable run accounts for all fifteen slides, so the test-local `ALL_STEPS` cannot drift from the enum and no slide becomes unreachable. |
| SDTEST-1699 | *to write* — the tour card keeps one stable height and its footer reachable at every window size and UI scale | SDUC-481 | **Red / P2** | GPUI integration: every slide occupies the same 90% window height, only the body scrolls, and Passer/Précédent/Suivant/Terminer stay at one vertical coordinate on the longest run (Dev: three modes plus four shortcut rows). Manually validated on X11 on 2026-08-26 at 1210×810: all six Dev slides kept the card at y=40–769 and the primary action at y=713–754; clicking the same point traversed the complete run, whose final body remained scrollable. The automated harness is still missing. |
| SDTEST-1700 | `workspace::palette::tests::sdtest_1700_quit_is_never_the_preselected_first_entry` | SDUC-152 | Green | La palette présélectionne son premier résultat. « Quitter » y figurait en tête, si bien qu'ouvrir la palette et valider fermait l'application — sans recours clavier, puisque Échap n'était pas délivré non plus. Le test vérifie sur les quatre combinaisons de rôle que Quitter reste joignable mais jamais en première position. |
| SDTEST-1701 | `settings::tests::sdtest_1701_shortcut_failures_are_classified_never_dumped` | SDUC-449 | Green | Aucun échec d'enregistrement de raccourci global ne doit atteindre l'écran sous forme de `Debug` Rust. L'onglet Général affichait littéralement `X11 error X11Error { error_kind: Access, error_code:`, tronqué au milieu, dès qu'une autre application détenait déjà la combinaison — le cas courant, pas une anomalie. Le test pinne les trois classes, dont la forme exacte relevée sur cette machine. |
| SDTEST-1702 | `sidebar::tests::rail_lists_activities_not_destinations` | SDUC-152 | Green | La liste des activités qui gardent un panneau est close et vérifiée par égalité, non par exception nommée : un panneau ne se justifie que s'il montre ce que sa propre vue ne montre pas. Cinq activités répétaient la liste rendue juste à côté. |
| SDTEST-1703 | `workspace::render::tests::mode_transition_loader_fades_without_a_loading_hold` | SDUC-151, SDUC-152 | Green | The short neutral veil covers the mode commit midpoint and clears fully with no loading hold; timing and retained entity behavior are exercised by SDTEST-2944. |
| SDTEST-1709 | `workspace::tests::post_login_progress_stays_complete_while_the_splash_fades` | SDUC-483 | Green | Le passage de la clé d'animation `visible` à `fade-out` reconstruit les animations imbriquées. Le réducteur d'affichage force la barre et le pourcentage à 100 % pendant chacun des repaints du fondu, tout en laissant le départ de la phase visible à 0 %. |
| SDTEST-1618 | `support_view::tests::support_master_detail_switches_at_a_scale_aware_width` | SDUC-463 | Green | The compact master/detail predicate switches immediately below 760 px at baseline rem size and scales the same threshold at 2× UI size. |
| SDTEST-1619 | *to write* — Support master lists remain usable from minimum to wide window sizes | SDUC-463 | **Red / P2** | GPUI integration: at 600, 1200 and 1500 px, Tickets and Requests share the same bounded proportional column; below the compact threshold list and detail replace each other, Back restores the filtered list, copy never overflows, resizing preserves the open record, and rendering an empty detail performs no selection or network action. Manually validated on X11 on 2026-08-17 at 600 and 1210 px for both Tickets and Requests, including each distinct Back action and the wide empty detail. |
| SDTEST-1415 | `workspace::tests::only_conflict_and_error_count_as_failures` | SDUC-444 | Green | `Disabled`, `Applying` and `PendingPortal` are in-flight or intentional states and must never announce a failure. |
| SDTEST-1416 | `workspace::tests::only_the_transition_into_failure_toasts` | SDUC-444 | Green | Settings republishes statuses on every save, so only the transition into a failure toasts; repeats and recoveries stay silent. |
| SDTEST-1417 | `workspace::tests::each_shortcut_reports_independently` | SDUC-444 | Green | The Dock and palette shortcuts report separately; one failing neither masks nor duplicates the other. |
| SDTEST-1418 | `workspace::tests::portal_absence_stays_in_settings_but_other_errors_pass_through` | SDUC-444 | Green | Missing Wayland portal stays explained in Settings without duplicate startup toasts; independent conflicts and unrecognized platform errors still surface. |
| SDTEST-1419 | `settings::tests::portal_missing_matches_ashpd_shapes_only` | SDUC-444 | Green | The classifier catches both ashpd shapes (resolved interface name, raw `ServiceUnknown`) without swallowing keycode, `BadAccess`, or portal-refused errors. |
| SDTEST-1420 | *to write* — tray-mode registration results survive until the Workspace exists | SDUC-444 | **Red / P1** | GPUI integration: with `start_hidden`, a portal answer arriving before the first window must be the status the Workspace is seeded with — the bug behind the silent `PendingPortal` badge. Covered by construction today (the root reads the live registration state instead of a boot snapshot). |
| SDTEST-1478 | `companion_desktop.rs::runtime_route_requires_enabled_character` | SDUC-447, SDUC-448 | Green | The overlay exists only when desktop mode is explicitly enabled and the selected roster entry is not None. |
| SDTEST-1479 | `companion_desktop.rs::runtime_uses_core_simulation_and_clamps_after_monitor_removal` | SDUC-448, SDUC-449 | Green | The native owner consumes the tested core simulation and recovers into a smaller surviving work area. |
| SDTEST-1480 | `companion_desktop.rs::paused_and_reduced_motion_request_no_continuous_frames` | SDUC-448, SDUC-449 | Green | Pause and reduced motion make the overlay event-idle rather than maintaining a render poll. |
| SDTEST-1481 | `companion_desktop.rs::character_assets_route_to_existing_pngs` | SDUC-447 | Green | Runtime roster IDs resolve to embedded production PNG paths. |
| SDTEST-1483 | `.github/workflows/release.yml` Linux/macOS/Windows compile matrix | SDUC-448, SDUC-449 | Green | The GPUI top-level movement and geometry APIs are platform-gated; every release target must type-check before assets or manifests publish. |
| SDTEST-1484 | `tray::tests::clippy_menu_id_routes_directly_to_clippy` | SDUC-445 | Green | The stable native menu id opens the dedicated Clippy surface instead of toggling the generic Assistant or revealing the main window. |
| SDTEST-1485 | `companion_desktop.rs::external_window_target_perches_above_the_window_inside_the_work_area` | SDUC-448, SDUC-449 | Green | Eligible external window tops produce an on-screen perch target; tiny invalid surfaces are rejected before the native overlay moves. |
| SDTEST-1486 | `companion_desktop.rs::frame_elapsed_uses_real_refresh_delta_after_the_first_frame` | SDUC-448 | Green | Animation-frame simulation uses real elapsed time and accumulates sub-33 ms refresh deltas, so 60 Hz and 30 Hz displays both advance at the configured fixed-step speed without freezing or running fast. |
| SDTEST-1487 | `ai_assistant.rs::automatic_clipboard_import_requires_opt_in_and_an_empty_draft` | SDUC-445, SDUC-446 | Green | Shortcut clipboard import is disabled by default and never overwrites an existing Clippy draft. |
| SDTEST-1488 | `ai_assistant.rs::backend_result_must_satisfy_clippy_proposal_bounds_before_display` | SDUC-445, SDUC-446 | Green | Blank or oversized model output is rejected through the core proposal contract before it can enter the result preview, diff, clipboard, or edit paths. |
| SDTEST-1489 | `settings::tests::choosing_a_visible_character_enables_it_and_none_disables_it` | SDUC-447, SDUC-450 | Green | Selecting a real mascot cannot leave a hidden selected-but-disabled state; choosing None reliably turns the desktop runtime off. |
| SDTEST-1490 | `tray::tests::choose_character_menu_id_routes_to_targeted_settings` | SDUC-450 | Green | The stable native tray ID opens the targeted character settings command rather than pausing movement or opening generic Settings. |
| SDTEST-1603 | `main::tests::tray_session_commands_require_authentication` | SDUC-152, SDUC-412, SDUC-434 | Green | Show, palette and quit remain public recovery commands; Assistant, Clippy, AI tasks, character controls and pinned connections are independently auth-gated by the dispatcher rather than trusting disabled native rows. |
| SDTEST-1491 | `companion_desktop.rs::user_drag_preserves_grab_offset_and_routes_across_display_bounds` | SDUC-448, SDUC-451 | Green | Native hit windows exactly track the selected mascot scale; dragging keeps the pointer-to-character grab offset, scales deltas for mixed-DPI Windows displays, supports negative monitor origins, selects the display under the character center, and clamps the final window origin to it. |
| SDTEST-1492 | `companion_desktop.rs::clicks_start_bounded_playful_reactions_from_the_current_position` | SDUC-448, SDUC-451 | Green | A click starts a bounded short hop; a sequential double-click upgrades that in-flight hop to the opposite display edge while preserving vertical work-area bounds and continuous-frame policy only during motion. |
| SDTEST-1493 | `main.rs::every_authored_character_state_is_embedded_in_the_binary_asset_source` | SDUC-447, SDUC-451 | Green | The production asset source lists and loads all 48 idle, listening, thinking, success, warning, error, and sleeping resources across the six mascots, preventing live drag/click reactions from resolving to missing embedded files. |
| SDTEST-1494 | `companion_desktop.rs::procedural_pose_values_stay_inside_safe_visual_bounds` | SDUC-451 | Green | Every mascot and semantic visual state produces bounded translation, scale, rotation, opacity, and sparkle values while continuing to render the production PNG. |
| SDTEST-1495 | `companion_desktop.rs::character_personalities_are_visibly_and_kinetically_distinct` | SDUC-451 | Green | Grounded and airborne mascots have distinct speed, bounce, tilt, and pose profiles rather than sharing one generic motion. |
| SDTEST-1496 | `companion_desktop.rs::playful_targets_are_bounded_varied_and_cooldown_aware` | SDUC-448, SDUC-451 | Green | Deterministic personality-driven roam candidates remain inside the work area, vary their routes, examine every candidate exactly once before repeating a cooled action, and keep speeds within the character profile. |
| SDTEST-1497 | `companion_desktop.rs::frame_scheduling_policy_is_event_driven_and_honors_reduced_motion` | SDUC-449, SDUC-451 | Green | Static idle and one-shot idle flourishes do not request a companion runtime frame loop; movement/reaction/landing do, while reduced/off/still modes suppress continuous frames. |
| SDTEST-1498 | `companion_desktop.rs::dpi_aware_drag_threshold_preserves_clicks_and_native_moves_are_gated` | SDUC-448, SDUC-451 | Green | Drag classification scales with desktop coordinates on high-DPI displays; sub-threshold pointer jitter leaves the overlay stationary for click delivery, and visual-only animation frames cannot issue redundant native origin updates after initial placement. |
| SDTEST-1499 | `companion_desktop.rs::procedural_pose_phase_tracks_wall_clock_time_not_refresh_count` | SDUC-451 | Green | Procedural pose phase is derived from elapsed wall-clock time, so visual animation cadence remains consistent on 30 Hz, 60 Hz, and higher-refresh displays. |
| SDTEST-1500 | `companion_desktop.rs::attachment_preserves_top_edge_offset_when_window_moves` | SDUC-448, SDUC-451 | Green | A perched character retains the same pixel offset from the external window's left edge when the window moves, enters the stable Perched state, and marks exactly one native origin update. |
| SDTEST-1501 | `companion_desktop.rs::attachment_clamps_offset_when_window_resizes` | SDUC-448, SDUC-451 | Green | Resizing a followed window clamps the saved perch offset to its new usable top edge instead of leaving the companion floating beyond the window. |
| SDTEST-1502 | `companion_desktop.rs::attachment_unchanged_window_does_not_request_native_move` | SDUC-448, SDUC-451 | Green | Repeating an identical external-window snapshot keeps the attachment alive without scheduling a redundant native overlay move. |
| SDTEST-1503 | `companion_desktop.rs::attachment_missing_window_detaches_safely` | SDUC-449, SDUC-451 | Green | When the stable native window ID disappears from the next snapshot, the runtime invalidates the follow generation, clears the attachment, and returns to normal event-driven roaming. |
| SDTEST-1504 | `companion_desktop.rs::attachment_cancellation_and_scheduler_policy_bump_generations` | SDUC-449, SDUC-451 | Green | The 100 ms follow refresh exists only while attached; drag and explicit cancellation invalidate stale callbacks by generation and leave no scheduled watcher behind. |
| SDTEST-1512 | `companion_desktop.rs::drag_release_snap_candidate_ranking_prefers_vertical_gap_then_horizontal_distance` | SDUC-451 | Green | Drag release near multiple eligible tops chooses deterministically by smallest vertical gap, then nearest horizontal distance. |
| SDTEST-1513 | `companion_desktop.rs::drag_release_rejects_maximized_like_snap_windows` | SDUC-451 | Green | Maximized-like windows are rejected for drag-release snapping and physics platforms. |
| SDTEST-1514 | `companion_desktop.rs::drag_release_does_not_snap_outside_vertical_or_overlap_thresholds` | SDUC-451 | Green | Candidate tops outside the vertical snap band or horizontal overlap threshold are ignored. |
| SDTEST-1515 | `companion_desktop.rs::drag_release_velocity_is_bounded_from_logical_desktop_samples` | SDUC-451 | Green | Release velocity comes from logical desktop samples and is bounded by horizontal speed and terminal-velocity limits. |
| SDTEST-1516 | `companion_desktop.rs::dynamic_fall_lands_on_window_and_maps_attachment` | SDUC-451 | Green | After release without immediate snap, gravity lands on a window top and maps the stable contact back to its native window ID for attachment. |
| SDTEST-1517 | `companion_desktop.rs::dynamic_fall_lands_on_display_floor_without_window` | SDUC-451 | Green | Falling with no eligible window lands on the display work-area floor and transitions to Sleeping. |
| SDTEST-1518 | `companion_desktop.rs::missing_attached_window_falls_only_when_full_motion_allowed` | SDUC-451 | Green | A disappeared attachment restarts gravity in full motion, but reduced motion suppresses dynamic falling. |
| SDTEST-1519 | `companion_desktop.rs::reduced_motion_release_never_starts_dynamic_frames` | SDUC-451 | Green | Reduced-motion drag release never enters Dynamic or requests continuous physics frames. |
| SDTEST-1520 | `companion_desktop.rs::subthreshold_drag_jitter_does_not_move_native_overlay` | SDUC-451 | Green | Pointer jitter below the drag threshold preserves click delivery and does not move the native overlay. |
| SDTEST-1521 | `companion_desktop.rs::immediate_snap_release_starts_attachment_follow_lifecycle` | SDUC-451 | Green | A valid near-top release snaps immediately, creates an attachment, and starts the follow lifecycle without a redundant timer. |
| SDTEST-1522 | `companion_desktop.rs::floor_landing_policy_schedules_roam_only_when_unattached_and_not_dragging` | SDUC-451 | Green | Screen-floor landing schedules normal roaming only for unattached, non-dragging landings. |
| SDTEST-1523 | `companion_desktop.rs::disappeared_attachment_requests_dynamic_frame_restart_when_falling` | SDUC-451 | Green | Losing the attached window requests a dynamic frame restart when the character begins falling. |
| SDTEST-1524 | `companion_desktop.rs::window_climbing_disabled_prevents_snap_platforms_and_window_attachment` | SDUC-451 | Green | Disabling window climbing prevents snap platforms and window attachment, so the character falls to the screen floor. |
| SDTEST-1525 | `companion_desktop.rs::maximized_like_rejects_taskbar_inset_but_keeps_ordinary_large_window` | SDUC-451 | Green | Taskbar-inset maximized windows are rejected while ordinary large windows remain eligible. |
| SDTEST-1526 | `companion_desktop.rs::stale_mouse_up_velocity_is_zeroed` | SDUC-451 | Green | Stale drag velocity samples are zeroed at mouse-up instead of launching the character with old motion. |
| SDTEST-1527 | `companion_desktop.rs::disabling_window_climbing_mid_fall_clears_cached_window_platforms` | SDUC-451 | Green | Turning off window climbing while already falling clears cached window platforms/windows and lands on the screen floor instead of a stale top. |
| SDTEST-1528 | `companion_desktop.rs::snapped_window_display_becomes_disappearance_fall_floor_context` | SDUC-451 | Green | Snapping to a window on another display updates the simulation display, so a later disappearance fall lands on that monitor floor instead of an old display or virtual gap. |
| SDTEST-1529 | `companion_desktop.rs::magnetic_snap_acquires_early_and_releases_only_beyond_hysteresis` | SDUC-451 | Green | Dragging near an eligible outer top acquires a visible magnetic preview before the strict release band and keeps the same stable window ID until the wider exit threshold is crossed. |
| SDTEST-1530 | `companion_desktop.rs::magnetic_snap_position_lands_on_top_and_preserves_minimum_overlap` | SDUC-451 | Green | Magnetic placement aligns the mascot bottom exactly with the window top while retaining the configured minimum horizontal overlap at either edge. |
| SDTEST-1531 | `companion_desktop.rs::active_magnetic_preview_commits_attachment_on_release` | SDUC-451 | Green | Releasing an active preview commits the same native window ID, exact perch origin, stable attachment, and follow lifecycle. |
| SDTEST-1534 | `companion_desktop.rs::drag_window_snapshots_are_throttled_to_the_refresh_interval` | SDUC-451 | Green | Full external-window enumeration obeys its low-rate refresh interval instead of running on every pointer or animation frame. |
| SDTEST-1535 | `companion_desktop.rs::runtime_floor_collision_subtracts_companion_extent_exactly_once` | SDUC-451 | Green | Runtime passes the raw work area to core physics, so the floor settles at work-area bottom minus one mascot extent rather than leaving an extra-height gap. |
| SDTEST-1536 | `companion_desktop.rs::magnetic_release_never_switches_preview_window_id` | SDUC-451 | Green | Fresh release enumeration may reorder or reveal a closer competitor, but release revalidates and commits only the stable ID shown by the preview. |
| SDTEST-1537 | `companion_desktop.rs::missing_preview_window_does_not_fallback_to_another_window` | SDUC-451 | Green | If the previewed native ID closes, minimizes, or vanishes before mouse-up, release falls normally and never silently attaches to another candidate. |
| SDTEST-1538 | `companion_desktop.rs::preview_release_and_follow_share_the_same_perch_origin` | SDUC-451 | Green | Preview, release commit, and the first follow refresh use identical top-edge geometry, including a window narrower than the mascot, preventing visible jumps. |
| SDTEST-1539 | `companion_desktop.rs::windows_snap_metrics_scale_extent_and_thresholds_for_target_display` | SDUC-451 | Green | Windows physical-desktop coordinates scale mascot extent, acquisition bands, and overlap thresholds with the candidate display's scale factor; logical-coordinate platforms remain unchanged. |
| SDTEST-1540 | `companion_desktop.rs::drag_snapshot_policy_separates_full_list_and_locked_window_refreshes` | SDUC-451 | Green | A locked preview uses targeted stable-ID geometry refreshes while the expensive full external-window list remains on its slower cadence. |
| SDTEST-1541 | `companion_desktop.rs::autonomous_climb_ignores_maximized_like_windows` | SDUC-451 | Green | Autonomous climbing applies the same eligibility filter as snapping and physics, ignoring the nearer maximized/taskbar-inset surface in favor of an ordinary unmaximized window. |
| SDTEST-1542 | `companion_desktop.rs::invalidated_preview_blocks_retargeting_for_the_rest_of_the_drag` | SDUC-451 | Green | Once a locked preview native ID disappears, the current drag cannot silently acquire or release onto a different cached window. |
| SDTEST-1543 | `companion_desktop.rs::hysteresis_preview_release_and_follow_use_the_canonical_perch_overlap` | SDUC-451 | Green | Hysteresis uses a relaxed eligibility overlap but preview placement, release, and follow retain the canonical perch overlap without a first-refresh jump. |
| SDTEST-1544 | `companion_desktop.rs::autonomous_climb_respects_single_monitor_routing` | SDUC-451 | Green | Disabling multi-monitor movement restricts autonomous climbing to eligible windows on the character's current display. |
| SDTEST-1545 | `companion_desktop.rs::autonomous_climb_ranks_vertical_gap_then_horizontal_distance_then_native_id` | SDUC-451 | Green | Autonomous targets are ranked deterministically by vertical gap, horizontal distance, and stable native ID. |
| SDTEST-1546 | `companion_desktop.rs::moved_preview_geometry_invalidates_the_drag_without_competitor_fallback` | SDUC-451 | Green | A still-visible preview that moves outside hysteresis or becomes ineligible invalidates the locked drag and cannot retarget to a competing window. |
| SDTEST-1551 | `companion_desktop.rs::physics_catchup_reports_first_landing_while_preserving_final_body_state` | SDUC-448, SDUC-451 | Green | Multi-step catch-up preserves the first landing event while returning the final sleeping body position and velocity, so the frame loop terminates correctly. |
| SDTEST-1552 | `companion_desktop.rs::duration_timing_preserves_submillisecond_remainder_and_no_first_frame_invention` | SDUC-448, SDUC-451 | Green | Fixed-step timing retains sub-millisecond remainder and contributes zero on an uninitialized first frame instead of inventing 33 ms. |
| SDTEST-1553 | `companion_desktop.rs::dynamic_physics_refresh_tracks_captured_windows_on_cadence` | SDUC-448, SDUC-449, SDUC-451 | Green | After initial discovery, dynamic falls refresh the selected stable ID at a bounded cadence, track its moved top, and remove it when closed before collision. |
| SDTEST-1554 | `companion_desktop.rs::unrelated_config_transition_preserves_attachment_but_disabling_climb_detaches_safely` | SDUC-449, SDUC-451 | Green | Unrelated settings keep an attachment; disabling climbing immediately falls under full motion or rests safely under reduced motion. |
| SDTEST-1555 | `companion_desktop.rs::invalid_attachment_geometry_enters_dynamic_fall_or_reduced_motion_rest` | SDUC-449, SDUC-451 | Green | A resized target that no longer supports the mascot uses the same safe detach lifecycle as a missing native window. |
| SDTEST-1556 | `companion_desktop.rs::release_commit_position_change_marks_pending_native_move` | SDUC-448, SDUC-451 | Green | Fresh same-ID release revalidation requests the canonical native origin when the target moved inside hysteresis after the last preview sample. |
| SDTEST-1557 | `companion_desktop.rs::stale_late_mouse_move_zeroes_throw_velocity_sample` | SDUC-451 | Green | A pointer event after the velocity sampling deadline clears the old throw vector rather than making it look fresh. |
| SDTEST-1558 | `companion_desktop.rs::pause_rest_stops_dynamic_body_and_requests_idle_visual_state` | SDUC-449, SDUC-451 | Green | Pause and motion-policy interruption clear dynamic velocity/contact and return to an event-idle visual state. |
| SDTEST-1559 | `companion_desktop.rs::active_drag_lifecycle_types_are_zero_sized_and_outside_release_is_idempotent` | SDUC-448, SDUC-451 | Green | GPUI active-drag delivery plus inside/outside mouse-up share one idempotent release lifecycle, preventing a native snap from stranding drag state. |
| SDTEST-1560 | `companion_desktop.rs::rounded_native_origin_gate_skips_subpixel_redundant_moves` | SDUC-448 | Green | Native placement is issued only when the rounded platform origin changes, suppressing redundant subpixel movement calls. |
| SDTEST-1561 | `companion_desktop.rs::system_motion_preference_honors_platform_reduced_motion` | SDUC-449, SDUC-451 | Green | System motion follows the OS reduced-motion preference, while explicit Full remains an intentional override. |
| SDTEST-1562 | `companion_desktop.rs::idle_flourish_duty_cycle_stays_below_the_playful_background_budget` | SDUC-448, SDUC-451 | Green | Idle flourishes remain occasional and below one fifth of their waiting interval, reducing background GPU/CPU activity without removing personality. |
| SDTEST-1570 | `settings::tests::native_wayland_companion_limitation_is_reported_without_misclassifying_x11` | SDUC-449, SDUC-450 | Green | Appearance uses the same GPUI compositor detection as the runtime, shows a localized native-Wayland limitation, and does not misclassify X11. |
| SDTEST-1571 | `companion_desktop.rs::gravity_fall_discovers_window_platforms_after_starting_with_an_empty_snapshot` | SDUC-448, SDUC-451 | Green | Gravity that starts without cached geometry discovers current visible window tops, lands at the companion extent above the chrome, and maps the contact back to the stable window ID. |
| SDTEST-1572 | `companion_desktop.rs::dynamic_physics_refresh_switches_to_stable_id_updates_after_initial_scan` | SDUC-448, SDUC-449, SDUC-451 | Green | A fall performs one full visible-window discovery, then updates only the trajectory-selected captured stable ID without admitting newly appeared windows or repeating an expensive full X11 scan. |
| SDTEST-1573 | `adabraka_gpui::platform::linux::x11::client::companion_external_window_tests::x11_frame_extents_require_cardinal_32_and_bounded_exact_values` | SDUC-448, SDUC-449, SDUC-451 | Yellow | The vendored-fork parser test accepts only exact CARDINAL/32 four-value `_NET_FRAME_EXTENTS` payloads inside a defensive bound. It passes in the isolated patch harness but is not yet executed by the root workspace test command. |
| SDTEST-1574 | `companion_desktop.rs::dynamic_physics_refresh_budget_prefers_a_reachable_diagonal_collision` | SDUC-448, SDUC-449, SDUC-451 | Green | Each 100 ms physics refresh simulates the next fixed-step trajectory and targets at most the first reachable captured window, including fast diagonal motion without current horizontal overlap. |
| SDTEST-1575 | `companion_desktop.rs::targeted_refresh_does_not_promote_an_unvalidated_cached_fallback` | SDUC-448, SDUC-449, SDUC-451 | Green | If the one revalidated target closes or disappears, no older unrefreshed cached window is promoted into the active collision set and no phantom landing can occur. |
| SDTEST-1576 | `companion_desktop.rs::trajectory_refresh_orders_collisions_within_the_same_fixed_step` | SDUC-448, SDUC-451 | Green | Two reachable tops crossed in one fixed step are ordered by exact projected vertical time of impact, not current overlap or coarse step number. |
| SDTEST-1577 | `companion_desktop.rs::drag_release_predicts_first_interval_platforms_from_release_velocity` | SDUC-448, SDUC-451 | Green | The production drag-release path enters Dynamic mode with the bounded throw velocity before selecting its first 100 ms collision platform. |
| SDTEST-1594 | `main.rs::x11_pointer_coordinates_are_not_offset_twice` | SDUC-448, SDUC-449 | Green | Back-labelled 2026-08-06. X11 pointer math applies the display origin exactly once. The coordinate-space decision feeding it now comes from `companion_desktop::is_x11_session` (`gpui::guess_compositor()`), never `XDG_SESSION_TYPE` — fixing the `XDG_SESSION_TYPE=x11` + `WAYLAND_DISPLAY` disagreement. |
| SDTEST-1595 | `main.rs::xrandr_geometry_preserves_each_monitor_origin` | SDUC-448, SDUC-449 | Green | Back-labelled 2026-08-06. `xrandr`-parsed monitor bounds keep every monitor's true origin. `xrandr`/`xprop` are optional runtime soft deps: spawn errors, non-zero exits and unparseable output warn and fall back to GPUI display bounds. |
| SDTEST-1596 | `main.rs::x11_workarea_excludes_the_system_toolbar` | SDUC-448, SDUC-449 | Green | Back-labelled 2026-08-06. `_NET_WORKAREA` (via `xprop`) excludes panels/taskbars from the roaming area; absence degrades to full display bounds. |
| SDTEST-1597 | SDPATCH-113 X11 external-window filter — compile-check only (`cargo check -p adabraka-gpui`) | SDUC-449 | Yellow | The EWMH dock/menu/toolbar/tooltip/popup-menu/dropdown-menu/splash/notification/utility + `WM_TRANSIENT_FOR` exclusions in the vendored fork have no runnable test: a live X server would be required, and the fork's own tests are not executed by the workspace test command (same limitation as SDTEST-1573). |
| SDTEST-1599 | `support_view::requests::tests::thread_refresh_preserves_reading_position_but_not_new_or_bottom_threads` | SDUC-459 | Green | Poll-driven rebuilds restore an active virtual-list offset; a newly selected thread and a reader already at the bottom retain bottom alignment. |

### `shelldeck-ui/server_sync_view.rs` — file-browser breadcrumbs

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1589 | `server_sync_view.rs::breadcrumb_segments_remote_is_unix_regardless_of_host` + `server_sync_view.rs::breadcrumb_segments_local_matches_remote_shape_on_unix` | SDUC-457 | Green | 2 tests, added 2026-08-06. Remote panes keep pure Unix string math on every host platform (a Windows host never receives backslash paths from a Linux server); the local pane's `std::path`-components breadcrumbs are byte-identical to the remote flavor on Unix, while Windows locals get `C:\` round-trip and a `..` row that disappears at filesystem roots. |

### Application chrome (menu bar, sidebar rail, scaling)

| ID | Test | Use case | Status | Notes |
|---|---|---|---|---|
| SDTEST-1200 | `menu_bar::tests::logged_out_bar_exposes_no_session_commands` | SDUC-442 | Green | Logged out the bar offers sign-in and quit only; every session-dependent command and the whole Go menu are absent, matching the no-guest-mode rule in `.agents/roles.md`. |
| SDTEST-1201 | `menu_bar::tests::user_mode_hides_every_dev_only_command` | SDUC-442 | Green | User mode keeps requests but drops quick-connect, terminals, scripts, editor, sidebar toggle, splits and terminal zoom, and omits the Terminal menu entirely. |
| SDTEST-1202 | `menu_bar::tests::staff_consoles_follow_availability_flags` | SDUC-442 | Green | Monique and Fleet appear only when configured, so a super-admin without a Monique config gets no dead entry. bext Cloud is capability-gated only. |
| SDTEST-1203 | `menu_bar::tests::view_toggles_reflect_current_state` | SDUC-442 | Green | The sidebar and menu-bar checkmarks report live state rather than a constant, so the tick never lies about what is on screen. Since 2026-10-29 the sidebar button and menu titles share the titlebar (SDPATCH-047); layout, menu scrolling and window dragging require native visual validation. |
| SDTEST-1204 | `menu_bar::tests::entry_ids_are_unique_across_the_whole_bar` | SDUC-442 | Green | Entry ids become GPUI `ElementId`s; duplicates would make two rows share hover/click state. Checked across all four mode/sign-in combinations with every optional menu enabled. |
| SDTEST-1205 | `menu_bar::tests::accel_renders_platform_modifiers` | SDUC-442 | Green | Shortcut hints resolve `secondary` to Cmd on macOS and Ctrl elsewhere, from the same vocabulary `actions.rs` binds with. |
| SDTEST-1210 | `sidebar::tests::total_width_is_rail_plus_panel` | SDUC-443 | Green | The rail and the panel each contribute exactly their own width. A collapsed panel must still reserve the rail, or the terminal grid is sized underneath it. |
| SDTEST-1211 | `sidebar::tests::collapsed_panel_width_is_ignored_at_any_size` | SDUC-443 | Green | A collapsed panel leaks no width back in at either end of the 180–400px resize clamp. |
| SDTEST-1213 | `sidebar::tests::activity_without_a_panel_contributes_no_panel_width` | SDUC-443 | Green | An activity with no contextual rows hides the panel while not collapsed; counting the panel there would offset every terminal past a column that is not on screen. The two reasons to hide must not compound. |
| SDTEST-1216 | `sidebar::tests::total_width_always_reserves_the_rail` | SDUC-443 | Green | The rail is unconditional across every panel-collapse / panel-less combination. Guards the v0.6.3 retirement of the hide-nav toggle, whose "hidden" state swapped in a second navigation UI that had already drifted out of sync with the rail. |
| SDTEST-1214 | `sidebar::tests::rail_lists_activities_not_destinations` | SDUC-443 | Green | Workspaces, retired server tools, Monique, Fleet, bext Cloud and Settings never consume a rail slot. Connections is retired too, and no activity keeps a contextual panel. |
| SDTEST-1215 | *to write* — panel content follows the selected activity | SDUC-443 | **Red / P1** | GPUI integration: selecting each rail activity swaps the panel to that activity's rows, a row click performs its open/focus action, empty activities show their localized hint, and a panel-less activity collapses the panel. Regression guard for the 2026-07-25 mislabelled-panel defect. |
| SDTEST-1676 | `workspace::agents::tests::sdtest_1676_local_runner_streams_and_stops_the_process_group` (`#[cfg(unix)]`) | SDUC-475 | Green | A fake streaming agent crosses the real local runner, then Stop kills its shell plus sleeping child and returns promptly instead of hanging on inherited output pipes. |
| SDTEST-1677 | *to write* — local and SSH agent console end-to-end smoke | SDUC-475 | **Red / P1** | GPUI + fake SSH harness: select each provider and target, stream remote output, browse a remote directory with stale-response reordering, close the remote channel, cover Windows process-tree Stop, and prove a removed connection cannot launch. The release-critical access gate is covered separately by SDTEST-1679 without requiring the missing GPUI harness. |
| SDTEST-1678 | `agent_console_view::tests::sdtest_1678_session_resume_requires_the_exact_execution_context` | SDUC-475 | Green | A provider session token is reused only when provider, target, access, workdir, and model still match; changing permissions or hosts necessarily starts a new session. |
| SDTEST-1679 | `agent_console_view::tests::sdtest_1679_mutating_access_always_requires_confirmation` | SDUC-475 | Green | Read-only runs may start directly; workspace-write and full-access runs must stop at the separate confirmation disposition before Workspace receives a launch event. |
| SDTEST-1681 | `workspace::agents::tests::sdtest_1681_remote_stream_reassembles_split_utf8_and_json_lines` | SDUC-475 | Green | SSH packet boundaries may split a multibyte glyph or JSON line; the byte accumulator reconstructs the complete UTF-8 line before provider parsing. |
| SDTEST-1883 | `workspace::agents::tests::sdtest_1883_parallel_agent_runs_are_bounded_without_a_singleton_gate` | SDUC-475 | Green | The native runner admits four independently stoppable local/SSH agents by default instead of treating the first run as a global lock, while refusing launches at the configured desktop capacity boundary. |
| SDTEST-1897 | `workspace::agents::tests::sdtest_1897_local_stream_discards_newline_free_oversize_then_recovers` | SDUC-499 | Green | The real local reader consumes fixed-size chunks, emits one bounded omission for a newline-free oversized record, and resumes provider parsing at the next valid JSONL record. The SSH path uses the same bounded framer. |
| SDTEST-1687 | `follow_scroll.rs::tests::detects_bottom_with_small_layout_rounding_slop` | SDUC-477 | Green | The shared pre-append decision follows an empty or bottom-aligned viewport, tolerates GPUI's rounded layout offset, and refuses to repin a reader who is above the end. |
| SDTEST-1690 | `motion.rs::tests::repeating_phase_wraps_at_the_shared_period` | SDUC-479 | Green | Recurring indicators derive stable quarter-cycle phases from the common epoch and wrap exactly at their period. |
| SDTEST-1691 | SDPATCH-115 reduced-motion element policy — compile-check plus manual platform preference smoke | SDUC-479 | Yellow | The vendored GPUI path compiles on Linux; CI must compile macOS/Windows, and a platform smoke confirms one-shots snap final, loops stay static, animated WebP uses the static badge, and no recurring clock remains leased. |
| SDTEST-1705 | `agent_console_view::tests::sdtest_1705_agent_context_panel_uses_scale_aware_explicit_rows` | SDUC-475 | Green | The 720/960 logical-pixel breakpoints select narrow, compact, and wide rows at both 1× and 2× UI scale. Agent, target and permissions remain three divided cells inside one context frame; they cannot fall back to intrinsic wrapping, while the free-form model override lives in the composer popover. |
| SDTEST-1707 | `agent_console_view::tests::sdtest_1707_agent_activity_deduplicates_and_keeps_a_bounded_popover_tail` | SDUC-475 | Green | Eight consecutive identical Ready labels collapse to one; the header popover exposes only the twelve newest labels from a longer technical trace, preventing control chatter from entering or pushing the conversation. |
| SDTEST-1711 | `agent_console_view::tests::sdtest_1711_agent_preparing_is_visible_only_before_the_first_output` | SDUC-475 | Green | The response-column preparation indicator is present only while a run is active with neither visible output nor error; first content, failure, and completion all remove it. |
| SDTEST-1712 | `agent_console_view::tests::sdtest_1712_agent_turns_use_spacing_without_a_markdown_rule` | SDUC-475 | Green | Consecutive agent turns are separated by whitespace only; the stored Markdown cannot recreate the unexplained full-column horizontal rule. |
| SDTEST-1713 | `agent_console_view/interaction_tests.rs::rendered_send_stop_controls_share_the_same_compact_footprint` | SDUC-475 | Green | Actual rendered Send/Stop controls each measure 28×28 px; Stop click enters Stopping. Independent thread scrolling, stable reading position and fixed Composer are exercised by SDTEST-2850. |
| SDTEST-1714 | *to write* — structured Agents Markdown stays inside the conversation measure | SDUC-475 | **Red / P1** | GPUI integration: render a two-column table with multiple long subjects at wide and compact window widths; cells wrap to the definite Markdown width, every suffix remains visible, and neither the table nor ordinary prose crosses or gets clipped by the 860 px conversation cap. |
| SDTEST-1882 | `agent_console_view::tests::sdtest_1882_cockpit_trace_presentations_cover_structured_events` | SDUC-499 | Green | The dense cockpit assigns distinct icon/status/stat presentation to commands and diffs, keeps exit/diff summaries visible, and derives a bounded task-tab name from a long first prompt. |
| SDTEST-1899 | `agent_console_view::tests::sdtest_1899_terminal_errors_always_fail_and_only_clean_stop_cancels` | SDUC-499 | Green | Transport and spawn errors fail the exact routed session even without an exit code; only a clean user stop without an error becomes cancelled. |
| SDTEST-1900 | `agent_console_view::tests::sdtest_1900_worktree_selection_reuses_bound_session_or_clones_context` | SDUC-499 | Green | Worktree selection reuses an exact target-and-path session or creates a new session from the current provider/model context; identical SSH paths on different connections never alias. |
| SDTEST-1901 | `agent_console_view::tests::sdtest_1901_stop_request_enters_stopping_before_runtime_completion` | SDUC-499 | Green | Stop immediately transitions the canonical session to Stopping before the asynchronous local process tree or SSH channel reports completion. |
| SDTEST-1902 | `agent_console_view::tests::sdtest_1902_inspector_projects_latest_files_and_diff_focus_from_trace` | SDUC-499 | Green | The inspector deduplicates read and changed paths by their latest structured event while retaining the exact newest diff identity, counts and preview source used for timeline focus. |
| SDTEST-1903 | `agent_console_view::tests::sdtest_1903_target_switch_defaults_and_validation_are_target_aware` | SDUC-475, SDUC-499 | Green | Local→SSH replaces only the inherited local default with the exact remote-home sentinel, SSH→Local restores the native default, explicit worktree paths survive, and validation accepts only target-appropriate absolute paths. |
| SDTEST-1905 | `workspace::agents::tests::sdtest_1905_remote_launch_maps_an_inherited_local_checkout_path` | SDUC-475 | Green | A stale Local→SSH run maps the longest matching local checkout authority to the one unambiguous same-project SSH checkout on the selected connection, preserving a validated relative suffix; unrelated and explicit remote paths are untouched. |
| SDTEST-1907 | `workspace::agents::tests::sdtest_1907_automonique_never_falls_back_from_ssh_to_local_acp` | SDUC-475, SDUC-480 | Green | Automonique ACP admits the local target with its provider-owned model, rejects an SSH target instead of executing locally on the wrong host, and rejects a CLI model override that the ACP contract cannot honor. |
| SDTEST-1908 | Retired 2026-10-15 — remote home shell probe replaced by canonical-root JSON helper | SDUC-475 | Retired | Superseded by SDTEST-2510..2515. |
| SDTEST-1909 | `agent_console_view/editor.rs::sdtest_1909_agent_file_open_stays_inside_the_selected_local_session_root` | SDUC-499, SDUC-551 | Green | Uses production local snapshot loader; canonical scope, regular-file reads and symlink escape refusal. |
| SDTEST-1708 | `workspace::user_home::tests::sdtest_1708_welcome_height_breakpoint_tracks_ui_scale` | SDUC-441 | Green | The welcome screen centers its authentication task and pins the publisher at normal heights, then switches to one scrollable column below 560 logical pixels; the same boundary holds at 1× and 2× App Font Size. |
| SDTEST-1710 | *to write* — the wrapped welcome promise stays centered with the authentication task | SDUC-152, SDUC-441 | **Red / P2** | GPUI integration: in French and English, at wide and compact widths, every wrapped tagline line remains centered beneath the title and above the two centered actions. |
| SDTEST-1212 | *to write* — Workspace surfaces re-layout at non-default App Font Size | SDUC-441 | **Red / P2** | GPUI integration: at 10px and 22px the User home, welcome screen and account/site/mode titlebar dropdowns scale proportionally while the client inset, shadow geometry and window-resize border stay in device pixels. Needs a `TestAppContext` harness we do not have yet. |

---

## 8e. `shelldeck-ui/settings.rs` — interface typography

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1653 | `settings.rs::the_ui_font_shortlist_offers_no_monospace_family` | SDUC-467 | Green | The interface shortlist and the terminal/editor shortlist stay disjoint, and Inter leads the interface list. |
| SDTEST-1654 | `settings.rs::monospace_and_the_legacy_sentinel_never_survive_as_interface_families` | SDUC-467 | Green | The branches of `normalize_ui_font_family` that need no `TextSystem`: monospace families and the retired sentinel are both refused as interface families. |
| SDTEST-1656 | `i18n.rs::assert_portal_failures_stay_readable` (appelé par `locale_fr_and_en`) | SDUC-468 | Green | In both locales, a portal failure never shows the internal URL, reqwest's wording or an HTTP code, and "unreachable" and "session expired" do not collapse into one message. Folded into the single locale test because `set_locale` is process-global. |

---

## 8f. `patches/adabraka-ui` — coloured text runs

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1658 | `input_state.rs::runs_tile_the_text_exactly_once` | SDUC-468 | Green | The split runs cover the text exactly once and only the highlighted one carries the colour and its background. |
| SDTEST-1659 | `input_state.rs::invalid_ranges_are_dropped_rather_than_clamped` | SDUC-468 | Green | Out-of-bounds, inverted, empty and mid-character ranges are dropped; the run lengths still sum to the text. |
| SDTEST-1660 | `input_state.rs::overlapping_ranges_keep_the_first_and_never_double_count` | SDUC-468 | Green | Overlapping highlights cannot make the run lengths exceed the text, which would panic the shaper. |
| SDTEST-1661 | `input_state.rs::no_highlight_yields_the_untouched_run` | SDUC-468 | Green | The no-highlight path is the untouched single run. |

---

## 8g. Task-scoped workspace navigation — deferred integration coverage

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1736 | `workspace::workspaces::tests_file::tests::{keyed_gpui_workspace_entity_retention_preserves_hidden_terminal_state,retained_terminal_activation_keeps_the_complete_runtime_config,uncorroborated_completion_cannot_spawn_a_second_authorized_terminal,uncorroborated_completion_for_vanished_folder_has_no_side_effect,loading_existing_workspace_with_missing_root_is_fail_closed_and_localized}` and `terminal_view::tests::{canonical_workspace_cwd_reaches_tabs_splits_and_cli_created_terminals,missing_required_workspace_cwd_blocks_open_and_cli_without_home_fallback,disappearing_required_workspace_cwd_blocks_split_of_a_live_local_session,native_workspace_snapshot_reapplies_split_focus_and_ratio}` | SDUC-490 | Yellow | Tests prove stable GPUI workspace/terminal entity identity across A→B→A, native terminal snapshot round-tripping, canonical checkout-cwd inheritance, fail-closed localized behavior for a disappearing or already-missing catalog root, rejection of uncorroborated completion, a real guarded secondary spawn attempt from an existing live local tab, and retained-terminal runtime configuration hydration. Editor/files/browser pane restoration and a live multi-workspace PTY archive/resume journey are not covered and remain unsupported. |
| SDTEST-1885 | `workspace/workspaces_tests.rs::terminal_reconciliation_preserves_typed_tabs_splits_and_focus` | SDUC-490, SDUC-493 | Green | Refreshing live terminal bindings inside a retained surface preserves its local-agent and files tabs, split axis and ratio, and exact focused agent tab instead of flattening the cockpit back into a terminal-only leaf. |
| SDTEST-1886 | `workspace/workspaces_tests.rs::closing_agent_session_removes_every_duplicate_and_repairs_focus` | SDUC-490 | Green | Closing one local agent runtime removes every duplicate retained reference across split leaves, repairs each active tab, moves workspace focus to the first surviving active tab, and leaves an empty split leaf valid. |
| SDTEST-1887 | `workspace/workspaces_tests.rs::split_action_moves_the_active_tab_into_a_distinct_native_pane` | SDUC-490 | Green | The pane-header split action moves the active typed tab into a new 50/50 native pane while keeping the surviving terminal tab active in the original pane. |
| SDTEST-1888 | `workspace/workspaces_tests.rs::workspace_editor_path_resolution_requires_an_existing_authorized_entry` | SDUC-490 | Green | Editor/files activation returns only an existing canonical `AuthorizedLocalPath` admitted by `ProjectCheckout`; a missing relative entry yields no host path instead of being formed with `root.join`. |
| SDTEST-1889 | `workspace/workspaces_tests.rs::split_resize_controls_adjust_the_exact_divider_and_stay_bounded` | SDUC-490 | Green | Clickable divider controls adjust the targeted split by five percentage points and clamp its ratio to the usable 10–90% range; a foreign divider identity cannot mutate it. |
| SDTEST-1890 | `workspace/workspaces_tests.rs::browser_pane_open_action_admits_only_safe_http_locations` | SDUC-490 | Green | The explicit in-pane Open action admits bounded HTTP(S) locations only; script schemes, credential-bearing URLs, missing hosts and control characters remain disabled. |
| SDTEST-1737 | `workspace::workspaces::tests_file::tests::{existing_folder_executor_streams_intermediate_progress,native_worktree_executor_uses_exact_typed_arguments_and_completes_all_phases,launcher_prefills_all_external_kinds_through_one_validated_model,failed_multi_step_catalog_mutation_rolls_back_before_persistence,uncorroborated_completion_after_catalog_change_prevents_native_attach,late_completion_from_prior_retry_has_no_terminal_side_effect,completion_during_cancellation_has_no_terminal_side_effect,premature_completion_has_no_terminal_side_effect}` | SDUC-488, SDUC-489, SDUC-491 | Yellow | The production adapter is wired for exact existing folders, ShellDeck-owned Git worktrees, and ordinary SSH folders over standard PTY/exec with no server installation. The SSH path retains the connection and prepared working-directory channel on a dedicated runtime, closes before resume on cancellation, and publishes the resumed terminal only after the catalog commit. The optional managed subsystem remains separately covered by SDTEST-1786..1790. Reducer/UI tests pin manual/external intake, cancellation, revision conflicts, retry fencing, receipt ownership and transactional catalog rollback. Native ordinary-SSH validation is recorded with SDTEST-2720; automated rendered archive/resume coverage remains a gap. |
| SDTEST-1738 | `workspace::workspaces::tests_file::tests::{workspace_card_keeps_external_and_provider_authorities_distinct,git_source_never_erases_provider_or_conflict_evidence,provider_only_observation_never_presents_retained_git_as_current}` | SDUC-489, SDUC-490 | Yellow | Pure aggregation/projection tests prove external-task versus orchestration separation and that unavailable or unobserved Git cannot borrow provider freshness or present retained Git facts as current. A live provider observation subscription and rendered interaction coverage are not implemented. Exact provider-to-workspace admission remains covered separately by core SDTEST-1734. |
| SDTEST-1763 | `workspace::workspaces::native_lifecycle::tests::sdtest_1763_durable_journal_restarts_only_an_exact_clean_worktree` | SDUC-491 | Green | A real temporary worktree survives the crash window between effect and acknowledgement, is adopted only after exact restart validation, keeps its committed journal, and refuses cleanup once untracked user data appears. |
| SDTEST-1764 | `workspace::workspaces::native_lifecycle::tests::sdtest_1764_adoption_refuses_detached_wrong_oid_wrong_repo_and_dirty_targets` | SDUC-491 | Green | Adoption independently refuses detached HEAD, a moved branch OID, untracked dirt, and a different repository substituted at the same lexical target; cleanup preserves the substituted repository. |
| SDTEST-1765 | `workspace::workspaces::native_lifecycle::tests::sdtest_1765_private_root_and_target_authority_never_follow_symlinks` | SDUC-491 | Green | Unix no-follow directory walking rejects an initial symlink and an already-open private-root descriptor remains bound to the original directory after lexical replacement; revalidation then fails closed. Windows exercises the same reparse rejection through its compile/test matrix. |
| SDTEST-1766 | `workspace::workspaces::native_lifecycle::tests::sdtest_1766_closed_ui_receiver_cannot_publish_or_leak_a_ready_receipt` | SDUC-491 | Green | Closing the UI channel after checkout preparation makes launch fail, compensates the detached receipt, and leaves no receipt available for a forged completion. |
| SDTEST-1767 | `workspace::workspaces::native_lifecycle::tests::sdtest_1767_cancellation_terminates_and_reaps_the_entire_process_group` | SDUC-491 | Green | Linux native evidence spawns a shell plus grandchild, cancels the operation, and verifies the descendant disappears from `/proc`; portable cancellation code remains compile-checked on Windows/macOS. |
| SDTEST-1768 | `workspace::workspaces::native_lifecycle::tests::sdtest_1768_descendant_pipe_holder_cannot_deadlock_command_completion` | SDUC-491 | Green | A successful parent that leaves a pipe-owning descendant cannot block completion indefinitely: the bounded drain expires, kills the process group, and verifies the descendant disappears from `/proc`. |
| SDTEST-1769 | `terminal_view::tests::prepared_workspace_pty_stays_detached_until_explicit_publication` | SDUC-491 | Green | A workspace PTY can be prepared and dropped without creating any tab or active session; only the explicit post-persistence publication call makes it visible. |
| SDTEST-1770 | `workspace::workspaces::native_lifecycle::tests::sdtest_1770_cleanup_binds_leaf_and_rechecks_quarantine_identity` | SDUC-491 | Green | Registered Git cleanup retains an open authority for the exact worktree leaf so a later pathname exchange cannot redirect Git, and recursive quarantine deletion refuses an object whose post-rename identity does not match the journal. |
| SDTEST-1780 | `workspace::workspaces::native_lifecycle::tests::sdtest_1780_ssh_launch_refuses_before_progress_without_saved_connection` | SDUC-491 | Green | Without the requested saved SSH connection, the executor returns a typed retryable runtime-unavailable failure before publishing progress and leaves no receipt or cancellation owner behind. |

---

## 8h. `shelldeck-ui/fleet_view.rs` — canonical review rendering

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1779 | `fleet_view.rs::review_render_tests::canonical_semantic_keys_drive_the_actual_review_badge_words` | SDUC-494 | Green | The exact semantic keys exercised by the shared corpus drive the visible native Fleet badge words for all five attention states and every review, check/required, pull-request/readiness, delivery, preview/sanitization and freshness case. The render path remains presentation-only. |
| SDTEST-1782 | `workspace/fleet.rs::review_mutation_result_rechecks_connection_target_and_original_action_attribution` | SDUC-495 | Green | A review mutation result is applied only when the complete captured Platform connection, active project/workspace target, and preview attribution still agree; changed credentials, switched workspaces, and mismatched result targets are dropped while the original idempotency key remains lookup-only. |
| SDTEST-1783 | `fleet_view.rs::review_render_tests::review_dispatch_reducer_switches_permanently_from_execute_to_lookup` | SDUC-495 | Green | The pure native review reducer emits one execute directive only before dispatch; once an unresolved original key exists, lookup-only dominates even if a later draft also exists, preventing blind replay. |
| SDTEST-1785 | `fleet_view.rs::review_render_tests::unresolved_review_keys_remain_bound_to_their_exact_workspace` | SDUC-495 | Green | An ambiguous review key blocks and reconciles only its exact project/workspace target; switching to another workspace neither replays the old action nor disables the new context, and returning selects the original key. |
| SDTEST-1792 | `fleet_view.rs::review_render_tests::review_selections_survive_only_the_same_exact_target_and_revision` | SDUC-495 | Green | Line and comment selections may survive a refresh only when the complete project/workspace target and snapshot revision are unchanged; a workspace switch, revision advance, or unavailable review clears them before another action can be prepared. |
| SDTEST-1828 | `fleet_view.rs::review_render_tests::rerun_control_is_absent_without_capability_or_custody` | SDUC-495 | Green | Fleet renders no rerun control unless both an exact server-advertised rerun capability and an available durable custody store are present; remote review observation alone remains inert. |
| SDTEST-1850 | `fleet_view.rs::review_render_tests::sdtest_1850_only_populated_lanes_render_and_conflicts_lead` | SDUC-495 | Green | The combined review paints only the lanes holding a file, most blocking first, so a clean index does not render four zero-count headers. Only the conflicted lane reads as destructive; staged, unstaged and untracked stay secondary. |
| SDTEST-1851 | `fleet_view.rs::review_render_tests::sdtest_1851_every_withheld_reason_has_distinct_copy_in_both_locales` | SDUC-495 | Green | Every declared lane, preview-withheld and staging-withheld state resolves to a distinct non-empty localized label present in both `fr.toml` and `en.toml`. A new protocol variant therefore cannot reach the user as a raw key or silently reuse another state's copy. |
| SDTEST-1852 | `fleet_view.rs::review_render_tests::sdtest_1852_anchor_identity_survives_a_file_listed_in_two_lanes` | SDUC-495 | Green | A partially staged file renders in two lanes, so the anchor button identity binds lane, file and hunk. GPUI routes a click by element id: colliding ids would select the other lane's anchor. The identity is also stable across renders. |
| SDTEST-1859 | `fleet_view.rs::review_render_tests::preparation_requires_custody_for_every_action_family` | SDUC-495 | Green | Preparation of any review mutation now requires the durable custody store, not merely an idle non-ambiguous surface; the rerun gate stays strictly narrower, and a custody refusal is reported with copy distinct from a moved snapshot so the user's next step differs. |
| SDTEST-1866 | `fleet_view.rs::review_render_tests::every_delivery_withheld_reason_has_its_own_key_in_both_shipped_locales` | SDUC-495 | Green | Each batch-delivery withheld reason resolves to its own non-empty localized explanation in both `fr.toml` and `en.toml`, never reuses another delivery reason's copy, and never borrows the staging lane's copy — the two are withheld for different reasons and fixed differently. A retracted delivery advertisement is also reported with copy distinct from a changed rerun digest. |
| SDTEST-1872 | `fleet_view.rs::review_render_tests::sdtest_1872_every_staging_control_has_its_own_label_in_both_shipped_locales` | SDUC-495 | Green | Stage, unstage, commit and the two conflict sides each resolve to their own non-empty localized label in both `fr.toml` and `en.toml`, and none reuses another's copy. They are separately granted, so a shared label would let a reader believe the control in front of them is the one their deployment denied; and a file with both conflict sides recorded renders both buttons side by side, where only the label says which blob would land. |
| SDTEST-1873 | `fleet_view.rs::review_render_tests::sdtest_1873_staging_withheld_reasons_stay_distinct_from_the_delivery_lane` | SDUC-495 | Green | The three staging withheld reasons resolve to distinct localized copy in both locales, never reuse a delivery-lane explanation, and no longer name the contract gap that PR #225 closed — a surface still telling the user to wait for a capability that already shipped would send them to a fix that does not exist. |
| SDTEST-1811 | `workspace/workspaces_tests.rs::sdtest_1811_retained_gpui_attention_opens_exact_workspace_pane_and_tab` | SDUC-493 | Green | A retained GPUI workspace renders the typed state, unread state, and nested-agent path. After A→B, activating A's captured attention revision returns to its exact retained pane/tab and marks only that revision read; a newer replay makes the old activation stale and stays unread. |
| SDTEST-1830 | `workspace/fleet.rs::orchestration_attention_remains_discoverable_without_a_review_snapshot` | SDUC-493 | Green | The exact typed review-not-found refusal is treated as authoritative review absence, so orchestration/provider attention inventory loading continues; transport/refusal ambiguity remains fail-closed and retains prior board custody. |
| SDTEST-1831 | `main.rs::same_process_attention_notifications_activate_only_explicit_open_actions` | SDUC-493 | Green | The pure callback admission policy accepts only the native default/open action strings; dismissal and unknown actions cannot enqueue navigation. Production wiring retains the handle in its blocking same-process worker, while native delivery/activation remains a release acceptance check rather than something this classifier unit test simulates. Cold-launch deep links remain deliberately out of scope. |
| SDTEST-1832 | `workspace/workspaces_tests.rs::retained_provider_activation_focuses_only_the_exact_native_tab_and_mapping` | SDUC-493 | Green | A retained provider binding activates only when its exact mapped Platform workspace, provider session, pane, and native tab still agree; successful activation switches workspace and selects that native tab, while a foreign session refuses. |
| SDTEST-1833 | `workspace/platform_attention.rs::workspace_attention_gap_hides_the_source_until_the_next_poll_baseline` | SDUC-493 | Green | A discontinuous source successor is hidden and records an explicit resync requirement; only the following authenticated complete snapshot may restore that source and clear the resync marker. |
| SDTEST-1834 | `workspace/platform_attention.rs::whole_poll_failure_hides_every_board_and_mapping_replacement_recovers_cleanly` | SDUC-493 | Green | The board reducer hides every retained projection after a whole-poll failure, recognizes missing/remapped exact context as retirement, removes old board/resync state, and admits a distinct replacement in memory. Durable cleanup/restart and inactive-workspace preservation are SDTEST-1837..1832. |
| SDTEST-1835 | `workspace/platform_attention.rs::activation_routes_each_destination_to_a_visible_surface_before_read_custody` | SDUC-493 | Green | Destination classification requires Workspaces for workspace/retained panes and Fleet for sessions. The custody predicate refuses a failed open, Settings, non-Dev mode, an in-flight transition, or the wrong active surface; exact native pane/session opening remains SDTEST-1832. |
| SDTEST-1836 | `workspace/platform_attention.rs::attention_mode_admission_closes_settings_and_stages_dev_mode` | SDUC-493 | Green | The real Workspace admission transition from authenticated User mode with Settings open closes Settings and stages the permitted Dev transition before any attention destination may open. |
| SDTEST-1837 | `config/platform_attention.rs::sdtest_1837_retirement_fence_survives_failed_cleanup_and_restart` | SDUC-493 | Green | A target/source retirement fence blocks overlay mutation, survives an injected cleanup-write failure and restart, and only a successful exact finish removes overlay and fence. The same test proves unqualified v1 custody is discarded and subsequent v2 custody is target-qualified. |
| SDTEST-1838 | `workspace/platform_attention.rs::workspace_context_removal_and_restart_flush_durable_retirement_custody` | SDUC-493 | Green | The production Workspace reconciler keeps a board unavailable when initial fence persistence fails, retries before removal, and flushes a durable retirement from a fresh store handle even when no board survived restart. |
| SDTEST-1839 | `workspace/platform_attention.rs::inactive_workspace_revisit_preserves_distinct_board_and_overlay_custody` | SDUC-493 | Green | The production context-retirement reducer preserves all non-active retained workspace boards when one exact active context is reconciled; only a truly absent global context selects every orphan for retirement. |
| SDTEST-1840 | `workspace/platform_attention.rs::real_workspace_waits_for_dev_visibility_across_modes_settings_and_inflight_transition` | SDUC-493 | Green | A real Workspace with an exact catalog, authoritative board, local store and injected Platform snapshot keeps unread custody through User and Support transitions, Settings, and an unrelated in-flight transition; only completed Dev/Workspaces visibility on a later UI turn records read. |
| SDTEST-1841 | `workspace/platform_attention.rs::authority_change_between_open_and_visible_confirmation_stays_unread` | SDUC-493 | Green | If the authoritative source becomes unavailable between exact destination opening and the later visible-surface confirmation, current re-resolution fails and the activation remains unread. |
| SDTEST-1857 | `workspace/platform_attention.rs::sdtest_1857_cross_workspace_activity_is_ordered_by_observation_not_by_board` | SDUC-493 | Green | Flattening per-workspace boards into one activity list re-orders on the authoritative observation instant instead of keeping every row of the first board ahead of the second; equal observations fall back to the item revision, and the desktop toast body names the destination workspace, degrading to the reason alone when the catalogue no longer names it. |

---

## 9. Cross-platform coverage (referenced from everywhere)

CI matrix already runs `cargo check` on all three targets. The SDTEST
entries that carry cross-platform stakes and must run on multiple
targets (not just Linux) are cross-linked here for the release
checklist:

- SDTEST-121, SDTEST-122 (keychain macOS/Windows)
- SDTEST-1410, SDTEST-1411, SDTEST-1812..1815 (native tray template/menu
  snapshot, Explorer-restart custody, Windows ICO-to-HICON smoke, plus the
  Linux/macOS/Windows CI compile matrix)
- SDTEST-960..968 (PTY spawn on all three)
- SDTEST-1579..1581 (shell resolution — pure fn asserts both platform
  branches from any target, no cfg gate)
- SDTEST-1201, SDTEST-1202 (platform key mapping)
- SDTEST-1242, SDTEST-1243 (installer replace on Unix / Windows)
- SDTEST-1260, SDTEST-1261 (install-script + manifest parity)
- SDTEST-1483 (desktop overlay native movement, work-area, reduced-motion, and no-focus platform APIs)
- SDTEST-1584 (`#[cfg(windows)]` Jcode executor spawn — **no CI target
  compiles or runs it today**; needs a windows-latest test or
  `cargo check --tests --target x86_64-pc-windows-msvc` job)
- SDTEST-1729, SDTEST-1735, SDTEST-1739..1743 (portable
  catalog schema/CAS/path, native atomic replacement, interprocess lock, and
  executor/PTY path-admission primitives; the `platform-core-tests` CI matrix
  runs the core tests plus SDTEST-1743 on macOS and Windows in addition to the
  Linux check job)
- SDTEST-1744 (Yellow — the Windows runner runs the patched `portable-pty`
  unit, but no live CreateProcessW race is executed)
- SDTEST-1745 (Yellow — Linux and macOS run the patched Unix command-builder
  unit, but no live native process-creation race is executed)
- SDTEST-1737 (Red / P0 launcher lifecycle and portable-path integration)

The release-day rule: **all P0 cross-platform tests must be green on
the matching CI runner before the tag goes out.** This maps directly
to AGENTS.md's `cross-platform.md` mandate that "if any of the three
builds fails, the release + manifest jobs are skipped entirely".

---

## Retired tests

- **SDTEST-1392 / SDTEST-1395** (2026-08-13) — hidden-start Dock runtime
  smokes whose core assertion required `Workspace` to remain absent. The Dock
  now deliberately initializes Workspace to validate the authoritative
  session before exposing account-bound AI. Their visual/idempotency portions
  remain covered separately; a replacement signed-in runtime smoke is needed.
- **SDTEST-1333 / SDTEST-1334** (2026-08-06) — `terminal_view.rs` command
  discovery tests. `command_available` now delegates to
  `shelldeck_core::util::executable_on_path`, whose contracts (multi-dir PATH
  walk, PATHEXT extensions, unix `+x` check — a stricter superset) are pinned
  by SDTEST-1591 in `tests-core.md`. IDs stay reserved per the sticky-ID rule.

## Native visual regression follow-up — 2026-09-30

These render/focus regressions were reproduced and rechecked in the running
Linux app. They remain Red for **automated GPUI coverage**, not for an unresolved
observed defect. Evidence and repeatable journeys live in
[the visual QA record](visual-qa-2026-09-30.md).

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1930 | *to write* — request-sheet focus lifecycle | SDUC-228 | **Red / P1** | Manual X11 pass: immediate typing after opening from the palette, User Settings, and Support ticket conversion reaches the title. Escape opens the dirty-draft guard; Continue restores the caret; body focus survives repaint/resize; clean close and explicit discard restore workspace shortcuts. An automated native focus harness is still missing. |
| SDTEST-1931 | *to write* — cockpit search viewports | SDUC-475, SDUC-476 | **Red / P1** | Manual X11 pass: Agents search accepts typing and filtering; Platform placeholder and entered query stay visible at 1200 × 850 and 820 × 600, across compact/desktop transitions and Light/Tokyo Night themes. Production session-data filtering was not exercised against a live Platform. On 2026-10-29, isolated native checks covered the compact header/toolbox and composer at 1360 × 900, 900 × 700 and 620 × 700: resizing alone switches to session tabs, long SSH labels stay bounded, permissions/Send remain visible, and Browser → Conversation retains the Browser tab. The unbundled debug fixture exercised the missing-browser-helper state, not Chromium navigation. |
| SDTEST-1932 | *to write* — workspace and agent inherited theme text | SDUC-475, SDUC-489 | **Red / P1** | Manual X11 screenshots reproduce black inherited text on dark backgrounds, then verify Workspaces onboarding and Agents heading/session/provider labels in Tokyo Night and Light. On 2026-10-29, the compact Agents layout, session status labels, message actions and composer were also inspected in Dark and Light at wide and narrow sizes. Automated rendered contrast coverage is still missing. |
| SDTEST-1933 | *to write* — filtered combobox row identity across outside-click dismissal | SDUC-314 | **Red / P0** | SDPATCH-046. Native X11 reproduction: click the sole filtered row, then verify its displayed selected label and the saved connection UUID before executing. Outside-click clears the filter before the row handler; selection must keep the original rendered identity. Keyboard selection must choose the same target. Automated GPUI event-order coverage is still missing. |
| SDTEST-1934 | *to write* — default secret masking, reveal lifecycle and API-key viewport | SDUC-310, SDUC-315 | **Red / P1** | Native X11 pass: freshly typed login password and API key are masked; eye toggles reveal/hide; login 401 keeps the secret masked and reopening starts masked; API-key value/reveal state survives resize at 1200 × 850, 820 × 600 and 580 × 600. Save/Delete remain reachable below the full-width input. No API key was stored and no provider request was sent. Automated native coverage remains missing. |
| SDTEST-1936 | *to write* — subscription setup visibility, copy command and target-host guidance | SDUC-413, SDUC-475 | **Red / P1** | Manual X11 pass: both CLI choices are fully labeled, show setup without API-key controls, and copy the exact sign-in command. Shared setup is visible in Agents and remains reachable at 1200 × 850 and 580 × 600. The SSH-host instruction branch now follows the selected controls before first run; both provider runs passed over the loopback SSH fixture using existing target-host subscription credentials (see feature-followup-qa-2026-09-30.md). Fresh remote-host login remains untested. Opening these surfaces does not launch login or inference. Automated rendered/click coverage remains missing. See subscription-qa-2026-09-30.md. |
| SDTEST-1937 | `workspace/manage_requests.rs::newer_detail_survives_delayed_response_and_independent_list_refresh` | SDUC-154, SDUC-161, SDUC-228 | Green | Replays B-before-A completion; only B publishes. List refresh remains independent. An old write may update its session cache but its captured detail stamp is retired by a new selection. |
| SDTEST-1938 | `workspace/manage_requests.rs::logout_and_relogin_retire_all_previous_reads_and_writes` | SDUC-152, SDUC-154 | Green | Logout/re-login rejects prior account reads, writes and logged-out callbacks, including identical bearer reuse; only the new session can publish. |
| SDTEST-1939 | `workspace/manage_requests.rs::permission_failures_keep_session_but_current_revocation_expires_once` | SDUC-152, SDUC-154 | Green | Current 403 stays local; current 401 expires the session once. Concurrent stale 401 and success cannot reject or repopulate a later session. |
| SDTEST-1940 | *to write* — native async session recovery and account draft cleanup | SDUC-152, SDUC-154, SDUC-228 | **Red / P1** | Manual X11 pass reproduced delayed-detail disappearance and lingering expired session on v0.9.10, then verified the rebuilt app retains the latest detail, returns to welcome on polling 401, and re-login opens an empty creation draft. Automated rendered/click coverage remains missing. See feature-followup-qa-2026-09-30.md. |
| SDTEST-1943 | `workspace/tunnel_starts.rs::stop_retry_and_account_shutdown_retire_pending_tunnel_results` | SDUC-052, SDUC-152 | Green | Cancellation reaches pending workers; delayed completions cannot remove a newer retry; account shutdown and owner drop retire all attempts. |
| SDTEST-1944 | *to write* — native tunnel setup cancellation and delayed reverse cleanup | SDUC-049, SDUC-050, SDUC-052 | **Red / P1** | Private X11 manual coverage in forward-qa-2026-09-30.md; rendered click automation is not part of CI. |

## Terminal link activation — 2026-10-14

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-1950 | *to write* — native modified link click and matching release delivery | SDUC-021 | **Red / P1** | Native replay should Ctrl/Cmd-click every row of a wrapped URL in tmux, assert the complete browser destination, and check that releasing the modifier before mouse-up does not send an unmatched remote release. Ordinary tmux clicks must remain delivered. Pure routing and URL reconstruction have automated coverage; live input automation is unavailable in this session. |


## Agents workspace parity — 2026-10-15

Core contracts SDTEST-2200..2205 (library), 2230..2234 (protocol),
2260..2272 (review), 2330..2334 (browser), 2360..2368 (local Codex),
2400..2406 (goals/tasks), 2440..2456 (delivery) and 2473..2475
(mapped checkout admission) are inventoried in
[tests-core.md](tests-core.md). See the [implementation audit](agent-parity-audit-2026-10-15.md)
for provider limits and the remaining native acceptance journeys.

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2273 | `agent_console_view/review.rs::sdtest_2273_diff_anchors_keep_deleted_new_context_and_no_newline_lines_distinct` | SDUC-552 | Green | Passed in the final UI run (216 passed; three unrelated baseline lifecycle failures). Diff old/new anchors distinguish deletions, additions, context, hunk boundaries and no-newline metadata. |
| SDTEST-2470 | `agent_console_view/composer.rs::sdtest_2470_queue_edit_preserves_images_effort_and_expanded_text_once` | SDUC-551 | Green | Passed in the final UI run (216 passed; three unrelated baseline lifecycle failures). Queued edit restores image paths and reasoning effort without duplicating expanded text context. |
| SDTEST-2471 | `agent_console_view/composer.rs::sdtest_2471_queue_edit_rejects_missing_or_reclassified_images` | SDUC-551 | Green | Passed in the final UI run (216 passed; three unrelated baseline lifecycle failures). Missing or reclassified images leave queued input unavailable for destructive restoration. |
| SDTEST-2472 | `agent_console_view/composer.rs::sdtest_2472_queue_edit_detects_input_or_context_changes_before_removal` | SDUC-551 | Green | Passed in the final UI run (216 passed; three unrelated baseline lifecycle failures). Queued edit snapshot rejects changed options, context or prompt before removing the original item. |
| SDTEST-2480 | *to write* — native conversation recovery, split panes and composer focus | SDUC-550, SDUC-551 | **Red / P1** | Restart with drafts, restored history and context boundaries; local/SSH target switches must update Files/preview/source authority. Test short and split panes, keyboard navigation, user scrolled away from latest, and queue editing with image-load failures. Workspace tab-layout durability remains an unimplemented feature, not a passing recovery claim.  Manual native follow-up on 2026-10-29 verified project search, per-session drafts and unsent model/access retention, agent-switch model reset, model search across rerenders, reasoning selection and the + menu. The real discovery path used an isolated initialize/model-list-only fake CLI; no inference ran. Dark/Light layouts at 900 × 700 and 620 × 700 kept Send and selectors visible. Automated rendered journey coverage remains missing. |
| SDTEST-2481 | *to write* — native review and delivery confirmation journeys | SDUC-552, SDUC-556 | **Red / P0** | Confirm review/delivery dialogs show the correct session, branch, commit, destination and actor; changing context or launching a run retires the old action. Exercise diff comments and safe stage/unstage/commit only in a throwaway local checkout. Native push/PR acceptance requires a separately authorized throwaway remote; none was mutated in this implementation session. |
| SDTEST-2482 | *to write* — native local Codex live questions, approvals and steering | SDUC-551, SDUC-554 | **Red / P1** | Real installed CLI/app-server compatibility, question entry, exact plan/patch/approval display, rejection preserving the draft, queue versus Send now, and priority Stop. Fake-pipe tests do not substitute for a native rendered interaction. |
| SDTEST-2483 | *to write* — native browser snapshots and local task lifecycle | SDUC-553, SDUC-555 | **Red / P1** | Installed Chromium capture/DOM/screenshot annotations and local Codex image delivery; missing-browser failures; native goals/recurring task create/edit/enable/pause/restart and write-access confirmation. Browser login/forms/live clicks, cloud execution and voice are unimplemented and cannot be marked covered by these snapshot/local-task checks. |

### Live input acknowledgment regressions (2026-10-15)

| ID | Use case | Test | Status |
|---|---|---|---|
| SDTEST-2486 | SDUC-554 | `agent_console_view::live_input::tests::sdtest_2486_live_acknowledgment_is_scoped_to_run_and_submitted_text` — unrelated run/text cannot consume a submitted draft | Green — final UI run passed this test |
| SDTEST-2487 | SDUC-554 | `sdtest_2487_live_input_reservation_preserves_first_submission` — rapid second submission cannot replace the outstanding input | Green — final UI run passed this test |
| SDTEST-2488 | SDUC-554 | Live acceptance matches delivered context without consuming newer draft edits | Green — final UI run passed this test |
| SDTEST-2489 | SDUC-554 | Exact question acceptance/rejection IDs preserve unrelated text and permit retry after cancellation | Green — final UI run passed this test |

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2300 | Retired 2026-10-15 — shell text preview replaced by bounded stdin JSON filesystem helper | SDUC-551 | Retired | Superseded by SDTEST-2510..2518; remote documents now use the native middle-pane editor. |


## Agent file explorer and embedded editor — 2026-10-15

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2495 | `file_editor/buffer.rs` | SDUC-475, SDUC-551 | Green | Storage-level read-only mode refuses every mutation entry point while preserving selection/copy. Passed in the isolated UI suite. |
| SDTEST-2496 | `file_editor/view/tab.rs` | SDUC-475, SDUC-551 | Green | Async save completion cannot erase newer edits or close a changed buffer. |
| SDTEST-2497 | `file_editor/view/tab.rs` | SDUC-475, SDUC-551 | Green | Stale/replayed acknowledgments and failed saves preserve dirty text and allow retry. |
| SDTEST-2498 | `file_editor/file_browser.rs` | SDUC-475, SDUC-551 | Green | Hidden-file controls, build/Git exclusions and bounded traversal. |
| SDTEST-2500 | `agent_console_view/explorer.rs` | SDUC-551 | Green | Remote parent navigation respects component-boundary roots. |
| SDTEST-2501 | `agent_console_view/explorer.rs` | SDUC-551 | Green | Breadcrumb paths never climb above the canonical remote root. |
| SDTEST-2502 | `agent_console_view/explorer.rs` | SDUC-551 | Green | Dotfile filtering excludes traversal/internal Git entries. |
| SDTEST-2503 | `agent_console_view/explorer.rs` | SDUC-551 | Green | Highlight only the active editor file, never directories or prefix matches. |
| SDTEST-2520 | `agent_console_view/editor.rs::local_editor_save_preserves_external_changes_and_scopes_the_target` | SDUC-551 | Green | Local explicit save refuses changed content and mismatched roots; accepted save replaces exact intended file. |
| SDTEST-2521 | Native middle-pane editor journeys | SDUC-551 | Yellow | Native isolated edit→Conversation→Editor→Save and two-tab activation passed; 1280px/700px captures inspected. Session-switch and real SSH-host journeys remain pending. See agent-editor-qa-2026-10-15.md. |
| SDTEST-2522 | `agent_console_view/editor.rs::remote_source_file_urls_keep_posix_paths_on_every_desktop` | SDUC-551 | Green | Remote file URI decoding is independent of desktop path semantics; other host/scheme/NUL URLs refuse. |


## Live native browser and engine updates — 2026-10-15

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2570 | `native_browser/geometry.rs` | SDUC-557 | Green | Browser-local pointer coordinates and captured drags across viewport bounds; passed in the 236-test UI suite. |
| SDTEST-2571 | `native_browser/geometry.rs` | SDUC-557 | Green | UTF-16 selection never splits a surrogate pair. |
| SDTEST-2572 | `native_browser/geometry.rs` | SDUC-557 | Green | Virtual keys and modifier translation retain browser shortcuts. |
| SDTEST-2573 | `native_browser.rs` | SDUC-557 | Green | Raw BGRA frames and screenshot PNG channel conversion remain distinct. |
| SDTEST-2574 | `native_browser.rs` | SDUC-557 | Green | Profile components cannot introduce path traversal. |
| SDTEST-2575 | `native_browser.rs` | SDUC-557 | Green | Popup screenshot composition respects HiDPI scaling and clipping. |
| SDTEST-2587 | `agent_console_view/live_browser.rs` | SDUC-557 | Green | Profiles separate session identities and full execution contexts. |
| SDTEST-2588 | `shelldeck-update/src/installer.rs` | SDUC-557 | Green | Publishing a versioned engine preserves active versions and rolls back on unsuccessful main replacement. |
| SDTEST-3033 | `shelldeck-update/src/installer.rs::sdtest_3033_session_daemon_files_are_staged_then_published_or_rolled_back` | SDUC-574 | Green | Linux. `SessiondPayload`: an archive without daemon files changes nothing; staging copies beside the installed files and leaves them as they are; dropping without commit removes the copies; commit renames them into place with mode 0755 and leaves no temporary name; a name that is not shipped is ignored; a non ELF file or a symlink stops the update before anything is staged. The call sequence inside `install_linux` is read only (it replaces the running executable). An archive without a build for SSH servers deletes the installed one (it belongs to another release), only after the update went through; the local daemon stays. |
| SDTEST-3034 | `scripts/test-sessiond-packaging.py::test_sdtest_3034_linux_archive_carries_the_session_daemon` | SDUC-574 | Green | The real `package-release.sh` on a fixture payload: no archive without the daemon; the daemon is in the archive beside `shelldeck`, executable; the two static remote builds ship when present and nothing else with that prefix; a non ELF file or a symlink under a shipped name stops the packaging. The same run also produces `shelldeck-sessiond-linux-x86_64.tar.gz`, which holds the daemon files and nothing else (the archive an install without the daemon fetches). |
| SDTEST-3035 | `scripts/test-sessiond-packaging.py::test_sdtest_3035_installer_places_the_session_daemon_beside_the_application` | SDUC-574 | Green | Node renders the real worker `install.sh` for a manifest pointing at a local fixture archive; the script runs under a temporary HOME with a restricted PATH (no desktop integration tools). The daemon and the remote build land in `~/.shelldeck/bin` beside the application, mode 0755; a second release replaces the daemon by rename (a file held open keeps the old content, the name has a new inode); a release without the daemon installs and leaves the files. Requires Node 22.6+, curl and Linux x86_64 (explicit skip otherwise). A release that carries no build for SSH servers deletes the installed ones (they belong to another release) and keeps the daemon. |
| SDTEST-3036 | `scripts/test-sessiond-packaging.py::test_sdtest_3036_remote_build_script_checks_targets_before_building` | SDUC-574 | Green | `build-sessiond-remote.sh` with stand-in `rustup` and `cargo`: an unsupported triple and a target that is not installed are refused before `cargo` runs. The build itself was never executed (no musl target on the development machine). |
| SDTEST-3057 | `shelldeck-update/src/sessiond.rs::sdtest_3057_daemon_manifest_entry_must_be_signed_for_this_release` | SDUC-574 | Green | Linux. The manifest entry of the daemon files is accepted when signed for the key `linux-x86_64-sessiond` and equal to the application version. Refused: the validly signed entry of the application archive, another release (reported as such, with its version), an entry changed after signing, a plain http address, an implausible size. |
| SDTEST-3058 | `shelldeck-update/src/sessiond.rs::sdtest_3058_daemon_archive_is_installed_or_refused_whole` | SDUC-574 | Green | Linux, real `tar`. An archive without the daemon for this machine, one whose daemon is not an ELF file and a file that is not an archive are refused and leave the directory empty. A real one puts the daemon and the build for SSH servers in place with mode 755; an extra file of the archive is not installed and no temporary name is left. |
| SDTEST-3064 | `scripts/test-agents-packaging.py::test_sdtest_3064_appimage_carries_the_session_daemon` | SDUC-574 | Green | The real `build-appimage.sh` on fixtures: the AppDir has the daemon and the shipped build for SSH servers in `usr/bin`, mode 755; a name that is not shipped and a symlink under a shipped name stay out; without the daemon the image is not built. |
| SDTEST-3065 | `scripts/test-macos-branding.py::test_sdtest_3065_bundle_and_archive_require_the_session_daemon` | SDUC-574 | Green | `build-dmg.sh` stops before touching an existing bundle when the daemon is missing; `package-release.sh` refuses to archive a bundle without `Contents/MacOS/shelldeck-sessiond`. |
| SDTEST-2589 | `shelldeck-update/src/installer.rs` | SDUC-557 | Green | Incomplete engine payload refuses before touching installed files. |
| SDTEST-2591 | Native GPUI browser fixture | SDUC-557 | Yellow | Native Wayland live viewport/DOM audit passed. Isolated native window click/type, form submit, address-focused Ctrl+T/Ctrl+W, tab state retention, native dropdown selection and exactly-once Enter submission passed; screenshots inspected. |
| SDTEST-2605 | `workspace/native_lifecycle.rs` | SDUC-491 | Green | Git 2.34 worktree-list fallback accepts only the precise unsupported-z diagnostic and preserves quoted/newline path authority. Full UI suite now passes all 236 tests, including the three previously failing lifecycle cases. |
| SDTEST-2606 | `native_browser/geometry.rs` | SDUC-557 | Green | Human Enter produces the Chromium CHAR action for form submission and newlines; printable IME text and modified shortcuts remain single events. |


## Production Agents launch packaging — 2026-10-15

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2630 | `scripts/test-agents-packaging.py::test_sdtest_2630_appimage_launches_agents_with_matching_browser_payload` | SDUC-558, SDUC-557 | Green | Offline temporary AppDir with fake AppImage tools executes AppRun against a harmless argv fixture: `--agents` and a spaced argument arrive intact. The default/protocol entry and Agents action coexist; matching browser resources/symlinks survive while stale versions are excluded. |
| SDTEST-2631 | `scripts/test-agents-packaging.py::test_sdtest_2631_appimage_refuses_missing_browser_and_failed_dependencies` | SDUC-558, SDUC-557 | Green | A missing browser resource refuses before tool execution; dependency-deployment failure, silent helper-loader failure and a foreign libcef resolution refuse before an AppImage artifact can be reported. Explicit helper scanning keeps one canonical versioned engine. No real application, browser or download is used. |
| SDTEST-2632 | `scripts/test-agents-packaging.py::test_sdtest_2632_installers_keep_production_agents_arguments_separate` | SDUC-558 | Green | Node renders the real worker install scripts; the generated Linux desktop heredoc preserves default URL handling and quoted executable paths containing spaces. Windows shortcut TargetPath/Arguments remain separate; real NSIS compiles a small offline payload. Requires Node TypeScript stripping and NSIS (explicit skip otherwise). Native Windows shortcut activation and macOS Launch Services remain platform acceptance work. |
| SDTEST-2633 | `shelldeck/cli.rs::sdtest_2633_launch_intents_preserve_agents_and_reject_ambiguous_targets` | SDUC-558 | Green | CLI parsing defaults normal/Finder-metadata launches to a nonempty Agents handoff, distinguishes implicit hidden-start policy from explicit visible Agents, preserves explicit `--main`/deep links, and refuses unknown/ambiguous targets before application I/O. Help/version remain side-effect-free launch commands. Passed in the isolated application/UI suite. |
| SDTEST-2639 | `workspace/tray.rs::sdtest_2639_agent_only_work_requires_first_close_warning_without_changing_opt_out_or_confirmation` | SDUC-558 | Green | A running agent with no terminal, tunnel or script requires the first close warning. An already-confirmed close, explicit confirmation opt-out and an idle workspace still close; existing resource categories retain the warning. Passed in the isolated application/UI suite. |

Linux validation also ran `bash -n` on both installer build scripts and
`desktop-file-validate` on the packaged desktop entry. These checks do not
publish a release or certify native Windows/macOS activation.


The `agents-packaging` Linux CI job installs Python 3.12, Node 24, NSIS and
`desktop-file-utils`, then runs SDTEST-2630..2632 and SDTEST-2644, browser archive/permission contracts, and shell/desktop syntax
checks. Its explicit tool preflight prevents SDTEST-2632 from silently skipping;
no Cargo compilation or Chromium download is needed for that job.


## Production Agents presentation — 2026-10-15

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2636 | `workspace/presentation.rs::sdtest_2636_agents_launch_waits_for_auth_and_clamps_staff_capabilities` | SDUC-558 | Green | A signed-out Agents request stays pending behind welcome; customer and Support capabilities resolve to the normal available mode after login. Only a Dev-authorized account activates Agents. Passed in the isolated 240-test UI suite. |
| SDTEST-2637 | `workspace/presentation.rs::sdtest_2637_agents_presentation_restores_saved_mode_without_persisting_dev` | SDUC-558 | Green | Agents temporarily resolves Dev for an authorized account across each saved mode; returning to the normal presentation restores that saved mode, and role loss retires the dedicated request. Passed in the isolated 240-test UI suite.  Native follow-up on 2026-10-29 verified cold `--main` and the focused window’s full-shell action both land on Agents with its sidebar item second after Connections. |
| SDTEST-2638 | `workspace/presentation.rs::sdtest_2638_agents_poll_visibility_follows_auth_mode_settings_and_selection` | SDUC-558 | Green | Agent foreground visibility requires current Dev authorization, effective Dev mode, a selected Agents host and closed Settings. Hidden User/Support/Settings surfaces do not count as visible. Passed in the isolated 240-test UI suite. |

The dedicated presentation retains the same account titlebar, Settings, status
bar and live AgentConsole entity while hiding the full application's outer
sidebar and application menu row. Normal launches and the titlebar's **Open full
ShellDeck** action restore the regular shell. Mode choices retire the transient
request; opening a different native Dev surface reveals that destination in the
full shell. Pending signed-out requests do not auto-open a login modal.


## Production Agents command line

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2640 | `scripts/test-agents-cli.py` | SDUC-558 | Green | The actual Linux executable handles help, version and invalid/ambiguous arguments with no display, instance discovery or profile writes. Disposable XDG homes remain empty. Passed against the final production executable. |
| SDTEST-2641 | `scripts/test-agents-cli.py` | SDUC-558 | Green | Actual secondary executable forwards the exact Agents URI for default/explicit launches, an empty explicit `--main` intent, or unchanged issue/Assistant deep links to a private primary fixture and exits before GUI/config initialization. Discovery identity and profile contents remain unchanged. Blocked startup returns nonzero before GUI/config initialization. Passed against the final production executable. |


## Public browser runtime permissions — 2026-10-15

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2642 | `scripts/test-browser-packaging.py::test_sdtest_2642_public_runtime_modes_preserve_executables_and_framework_links` | SDUC-557, SDUC-558 | Green | Runs the actual bundler with private-mode Linux/macOS fixture inputs. Published directory/data modes are 0755/0644, executable helpers retain executable roles, macOS framework symlinks remain links, and source modes stay unchanged. Unix-mode contract explicitly skips on Windows, where inherited installation ACLs apply. Runs in the lightweight Linux packaging CI job; no CEF download, native process or profile is involved. |
| SDTEST-2644 | `scripts/test-agents-packaging.py::test_sdtest_2644_appimage_includes_matching_dynamic_nss_modules` | SDUC-557, SDUC-558 | Green | Packages the exact NSS distribution discovered through Chromium's linked libnss3, including its dynamically loaded softokn/freebl/root/database modules. A missing source module or a bundler silently omitting modules refuses before compression. Offline fixture paths contain spaces. The Linux release job additionally enables the real packaged CEF fixture before compression. |

## Remote sessions in Agents — 2026-10-15

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2645 | `agent_console_view/remote_sessions.rs::sdtest_2645_remote_search_includes_observation_only_and_stale_sessions_without_checkout_filters` | SDUC-559 | Green | Directory search includes stale, unknown and observation-only sessions without checkout requirements; Unicode summary and case-insensitive ID matching. Passed in the isolated 243-test UI suite. |
| SDTEST-2646 | `agent_console_view/remote_sessions.rs::sdtest_2646_remote_selection_tracks_shared_directory_and_preserves_hidden_local_attention` | SDUC-559 | Green | Full-coordinate selection rejects a foreign authority, makes no attachment, retains unread local output while remote detail is active, and follows directory replacement and access loss. No real network/provider execution. Passed in the isolated 243-test UI suite. |
| SDTEST-2647 | `workspace/fleet.rs::sdtest_2647_remote_directory_refresh_follows_agents_visibility_and_authentication` | SDUC-559 | Green | Agents, Fleet and Workspaces share refresh admission; missing authentication, User/Support modes, Settings and unrelated views suppress polling. Passed in the isolated 243-test UI suite. |

## Durable task board state — 2026-10-28

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2704 | `fleet_view/tasks.rs` | SDUC-560 | Green | Task state rejects regressing revisions and foreign workspace snapshots; context reset retires pending work. |
| SDTEST-2705 | `fleet_view/tasks.rs` | SDUC-560 | Green | Exact-revision controls distinguish pause requested and terminal states; observations do not prove or replay an ambiguous mutation. |

## Private dependency release access — 2026-10-28

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2707 | `scripts/test-automonique-dependency-access.py` | SDUC-560 | Green | Runs production setup/cleanup with stubbed Git: owner-only key, pinned host, exact repository rewrite, Windows ACL command, no private value in logs or exported environment. |
| SDTEST-2708 | `scripts/test-automonique-dependency-access.py` | SDUC-560 | Green | Failed read probe removes temporary credentials without exporting state; cleanup refuses unrelated files. |
| SDTEST-2709 | `scripts/test-automonique-dependency-access.py` | SDUC-560 | Green | Public workflows exclude private Git caches, withhold keys from fork PRs, avoid pull_request_target, and always clean runner keys. |

| SDTEST-2711 | *to write* — folder-first workspace setup and responsive overview | SDUC-488, SDUC-489, SDUC-490 | **Red / P1** | Native journey: empty Add project, cancelled folder browse, optional inferred labels, existing-folder registration followed by workspace open, project/launcher mutual exclusion, advanced Git/external intake, error recovery and overview→retained workspace return. Cover EN/FR dark/light and 620px width; automated rendered coverage remains missing. Manual native validation on 2026-10-29 passed empty setup, invalid path refusal without persistence, Cancel error clearing, inferred labels, actual local terminal launch, overview return preserving unsent terminal input, and reopened workspace terminal entry at the same root. Dark/Light and French at 620 × 700 were checked. The OS folder chooser could not be verified in the isolated display; typed paths were verified. |

| SDTEST-2712 | `workspace::workspaces::tests_file::tests::inferred_folder_names_do_not_pair_unrelated_checkouts` | SDUC-488 | Green | Anonymous folders sharing a basename receive distinct repository identities and do not merge into the same project; pairing requires an explicitly matching repository and project name. Passed in the isolated 247-test UI library suite on 2026-10-29. |

| SDTEST-2713 | `workspace::workspaces::tests_file::tests::overview_and_forms_hide_retained_attention_without_replacing_entities` | SDUC-490, SDUC-493 | Green | Overview and forms hide retained agent/provider panes, emit visibility changes, preserve the retained identity, and clear dismissed errors. Attention cards have their own overview visibility gate. Passed in the isolated 247-test UI library suite on 2026-10-29. |

| SDTEST-2717 | `workspace::workspaces::remote_picker::tests::stale_listings_and_failed_navigation_never_authorize_an_unloaded_folder` | SDUC-488 | Green | Old results/error state cannot publish a selected path; editing the displayed path requires a successful new listing before selection. Passed in the isolated 250-test UI suite and final 40-test workspace rerun on 2026-10-29. |
| SDTEST-2718 | `workspace::workspaces::remote_picker::tests::old_directory_clicks_and_cancelled_results_cannot_navigate_or_select` | SDUC-488 | Green | Folder actions are bound to the loaded parent and generation; close invalidates pending requests and old callbacks. Passed in the isolated 250-test UI suite and final 40-test workspace rerun on 2026-10-29. |
| SDTEST-2719 | `workspace::workspaces::tests_file::tests::remote_folder_selection_is_scoped_to_current_form_and_connection` | SDUC-488 | Green | Reopening a form rejects old picker admission; label-only updates preserve a selected folder, but host/authentication changes retire its authority. Passed in the isolated 250-test UI suite and final 40-test workspace rerun on 2026-10-29. |
| SDTEST-2720 | *to write* — rendered SSH folder picker and workspace journey | SDUC-488, SDUC-491 | **Red / P1** | Automated rendered coverage remains missing. Manual native validation on 2026-10-29 used private loopback SSH servers, generated keys and pinned host keys: HOME/Up/direct paths, hidden directories, Unicode/exact spaces, refusal to select unsubmitted paths, stale-server response rejection, and reconnect. Follow-up standard SSH launch opened an ordinary non-Git folder containing spaces and quotes on a server that refuses the custom subsystem; real shell pwd matched the selected directory. Missing paths failed without a home fallback. Delayed preparation timed out in about 10 seconds with Retry/Remove; retry showed live preparation progress, Cancel closed the channel before shell startup, and the cancelled attempt could be removed. Remove dismissed a failed attempt while keeping its project; Remove project removed unused catalog metadata while preserving remote directories/files and the active workspace. French light/dark folder-picker layouts and wrapped error/Remove controls were checked at 620 × 700. No production hosts or user profiles were modified by the fixture. |

| SDTEST-2721 | `workspace::workspaces::native_lifecycle::tests::sdtest_2721_ssh_preparation_wait_runs_without_tokio_runtime` | SDUC-491 | Green | Reproduced the Open project no-reactor panic before the fix. Polls delayed receipt success, cancellation, and worker disconnection on a non-Tokio executor. Passed after the fix in the isolated 251-test UI library suite on 2026-10-29. |
| SDTEST-2723 | `workspace::workspaces::native_lifecycle::tests::sdtest_2723_ssh_steps_bound_silence_and_cancel_without_tokio_runtime` | SDUC-491 | Green | Silent preparation expires, cancellation wins and drops pending work, helper errors retain stage, and timeout reaches the localized failure outside Tokio. Passed in the final 46-test workspace UI sweep (2026-10-29). |
| SDTEST-2724 | `workspace::workspaces::native_lifecycle::tests::sdtest_2724_connection_refresh_retires_stale_executor_authority` | SDUC-491 | Green | A launch future captured before connection refresh cannot connect using a removed profile; refreshed registry replaces the startup snapshot. Passed in the final 46-test workspace UI sweep (2026-10-29). |
| SDTEST-2726 | `workspace::workspaces::native_lifecycle::tests::sdtest_2726_connection_refresh_identifies_only_retired_authority` | SDUC-491 | Green | Refresh reports removed/retargeted SSH authority for synchronous pending-creation cancellation, while label/status/tag updates preserve active preparation. Passed in the final 46-test workspace UI sweep (2026-10-29). |

| SDTEST-2725 | `workspace::workspaces::tests_file::tests::dismiss_failed_workspace_preserves_catalog_and_fences_late_events` | SDUC-488, SDUC-491 | Green | Removing failed/cancelled attempts preserves catalog and files, refuses active/cancelling operations, and rejects stale dismissal/callbacks and operation reuse. Passed in the isolated 255-test UI library suite on 2026-10-29. |
| SDTEST-2728 | `workspace::workspaces::project_removal::tests::removal_refuses_live_or_unknown_attempts_and_rolls_back_failed_persistence` | SDUC-488, SDUC-564 | Green | Project removal refuses live/unknown/mismatched attempts; a failed catalog save rolls back removal or renaming, including the original revision. Passed in the isolated 255-test UI library suite on 2026-10-29. |

| SDTEST-2731 | `workspace::workspaces::native_lifecycle::tests::sdtest_2731_ordinary_ssh_folder_errors_do_not_require_server_installation` | SDUC-491 | Green | Distinguishes unavailable folder, SSH timeout, connection failure and cancellation without requiring server installation. Passed in the full 258-test UI suite (2026-10-29). |
| SDTEST-2732 | `workspace::workspaces::native_lifecycle::tests::sdtest_2732_ssh_terminal_resumes_only_after_commit_activation` | SDUC-491 | Green | Fake controller sees no Resume during preparation or after shutdown/drop, exactly one after activation (including duplicate activation), and releases bridge custody after failure. Passed in the full 258-test UI suite (2026-10-29). |

| SDTEST-2733 | `workspace::workspaces::tests_file::tests::onboarding_opens_agents_with_saved_local_or_ssh_checkout_without_launching` | SDUC-488, SDUC-489 | Green | Local and SSH onboarding emits Agents navigation for the saved checkout, preserves exact target/path, and creates no pending runtime, workspace or terminal. Passed in the isolated 259-test UI suite on 2026-10-29. Native local/SSH Add project and existing project-row checks landed in Agents with exact checkout context; reopening preserved the existing conversation/draft. Fixture catalog contained two projects and zero workspaces, with zero PTY/provider launches. |

| SDTEST-2734 | `agent_console_view::tests::missing_ssh_refresh_never_retargets_controls_or_display_to_local` | SDUC-499 | Green | Real view refresh retains a disappeared SSH UUID in controls and display, represents a missing dropdown entry, refuses execution, and accepts a different saved target only after explicit selection. Passed in the isolated 262-test UI library suite on 2026-10-29. |
| SDTEST-2735 | `agent_console_view::tests::missing_bound_ssh_blocks_pending_run_without_mutating_its_context` | SDUC-499 | Green | Missing bound SSH remains immutable; direct pending-run admission refuses it without starting a run or changing to Local and records the target error. Passed in the isolated 262-test UI library suite on 2026-10-29. |

| SDTEST-2737 | `agent_console_view::connection_repair::tests::project_connection_repair_preserves_conversation_and_refuses_active_authority` | SDUC-488, SDUC-499 | Green | Staged repair retains transcript and unsent draft, clears provider resume, updates exact selected SSH authority, and refuses library-loading, running or workspace-bound sessions. Passed focused isolated-profile test on 2026-10-29. Full isolated UI suite: 262 passed on 2026-10-29. Native isolated reconnect also passed: exact folder, session/history/draft/provider/access preserved, catalog and session updated, zero SSH auth/PTY/provider calls. |

| SDTEST-2738 | `agent_console_view/interaction_tests.rs::rendered_missing_ssh_keeps_drafts_and_navigation_until_explicit_repair` | SDUC-499 | Green | Production clicks/key input across EN/FR × Dark/Solarized Light × 900×700/620×560: missing SSH retains project/reconnect controls, disables Send while draft edits remain available, preserves remote/local drafts through picker navigation, filters both pickers with explicit no-result recovery, and admits one exact SSH request only after explicit repair. Native label/layout checks supplement the control assertions; providers and SSH never execute in the harness. |

| SDTEST-2739 | *to write* — contextual titlebar sidebar toggle in Agents | SDUC-308, SDUC-499 | **Red / P1** | Automated rendered coverage remains missing. Verify full/focused Agents titlebar toggle, Ctrl/Cmd+B and View state; narrow local-session overlay dismissal; draft and selection preservation; other activities still collapse the shell panel. Native isolated validation on 2026-10-29 passed full/focused titlebar hide/show, Ctrl+B, live View checkmarks, 620×700 overlay dismissal and session selection, draft preservation, resize restoration and Connections panel regression. All 262 UI library tests passed; no provider/SSH execution. |

| SDTEST-2742 | `agent_console_view::review::presentation_tests::ssh_completion_skips_local_baseline_and_local_failures_remain_inspectable` | SDUC-499 | Green | Remote completion does not create local snapshot warnings; genuine local snapshot refusal remains inspectable in Changes. All 263 UI tests passed. Isolated native French wide/narrow light/dark full/focused previews verified collapsed/expanded usage, project navigation and composer visibility; screenshot fixtures do not execute providers. |

| SDTEST-2743 | `workspace::tests::workspace_test_profile_rejects_desktop_and_incomplete_overrides` | SDUC-153 | Green | Desktop/default, missing, relative and parent-traversing XDG roots are refused before Workspace test construction can save a fixture identity. CI supplies disposable profile roots. All 264 UI tests passed with the real desktop profile fingerprint unchanged. |

| SDTEST-2745 | `agent_console_view::navigator::collapse_tests::project_group_search_reveals_without_overwriting_saved_collapse` | SDUC-550 | Green | Search temporarily reveals collapsed project groups without changing persisted choices; collapse toggles remain independent by stable project ID and invalid IDs are rejected. All 266 UI tests passed; isolated native preview verified default collapse, expansion, attachable filtering, pagination from 20 to 40, search for entry 119, and directory-only selection without a task toolbar or implicit attachment. |

| SDTEST-2746 | `agent_console_view::remote_sessions::tests::sdtest_2746_remote_directory_pages_searches_and_labels_lifecycle_records` | SDUC-559 | Green | 119-record directory retains observation-only entries, newest-first sorting, page reset on search, full ID/authority search and honest lifecycle-title fallback. All 266 UI tests passed; isolated native preview verified default collapse, expansion, attachable filtering, pagination from 20 to 40, search for entry 119, and directory-only selection without a task toolbar or implicit attachment. |

## Script execution ownership audit — 2026-10-30

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2762 | `workspace::scripts::lifecycle_tests::sdtest_2762_cancelled_script_poller_cannot_own_restarted_execution` | SDUC-067 | Green | Production poller ownership predicate distinguishes cancelled/restarted executions even for the same script UUID. Passed with isolated XDG profile. |
| SDTEST-2763 | `workspace::scripts::lifecycle_tests::sdtest_2763_remote_completion_requires_confirmed_zero_status` | SDUC-067 | Green | Production activity/toast projection rejects absent and nonzero exit statuses as success. Passed with isolated XDG profile. |

| SDTEST-2750 | `workspace::account::tests::whoami_without_display_fields_replaces_capabilities_and_roles` | SDUC-154 | Green | Blank/missing account display fields cannot preserve revoked staff capabilities; new server roles replace the old set while missing display text keeps its prior value. Passed in the full workspace suite (2026-10-30). |
| SDTEST-2754 | `support_view::submitted_draft_tests::submitted_draft_only_matches_unchanged_content` | SDUC-229, SDUC-154 | Green | Send completion compares submitted text, attachment content and reply/note mode before clearing; newer unsent edits survive. Passed in the full workspace suite (2026-10-30). |

| SDTEST-2770 | `fleet_view::session_identity_tests::exact_session_navigation_isolates_authority_and_rejects_ambiguous_id` | SDUC-487, SDUC-559 | Green | Same-ID sessions from different authorities retain separate selection/drafts; ID-only ambiguity and mismatched retained control panes refuse. Directory navigation synchronizes composer input. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2771 | `fleet_view::session_identity_tests::accepted_follow_up_only_clears_matching_unchanged_draft` | SDUC-487, SDUC-559 | Green | Late follow-up acceptance cannot clear another authority's draft or overwrite text edited after dispatch. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2772 | `agent_console_view::live_browser::tests::browser_screenshot_rejects_stale_draft_context_without_launching_browser` | SDUC-557 | Green | Screenshot sharing requires the current displayed draft context and selected session; saved context cannot authorize a stale screenshot, and valid unsent context changes remain usable. No browser starts. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2764 | `workspace::scripts::lifecycle_tests::sdtest_2764_script_connection_cancels_without_dispatch` | SDUC-047 | Green | Injected pending connection is dropped on cancellation; a pre-cancelled connection is never polled. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2765 | `workspace::scripts::lifecycle_tests::sdtest_2765_thread_start_failure_settles_only_owned_history` | SDUC-067 | Green | Failed thread admission settles its execution and permits retry; stale failure cannot finish a newer run. Passed on Linux with isolated XDG profile (2026-10-30). |

| SDTEST-2780 | `shelldeck_update::tests::updater_serializes_operations_and_fences_disabled_downloads_before_install` | SDUC-281, SDUC-285 | Green | Duplicate/reentrant checks and installs cannot overlap; disabling invalidates a pending check/download, reenabling cannot revive it, an already-started swap finishes and an installed update is not reapplied. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2781 | `shelldeck_update::installer::tests::interrupted_download_cleans_partial_and_preserves_existing_destination` | SDUC-283 | Green | Truncated HTTP body leaves the previous archive intact and no partial files; a zero-size signed payload is refused before networking. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2782 | `shelldeck_update::tests::signed_manifest_for_another_platform_is_refused` | SDUC-280, SDUC-283 | Green | An otherwise valid signed manifest cannot be installed on a different platform. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2766 | `workspace::scripts::lifecycle_tests::sdtest_2766_local_script_cancel_closes_descendant_output_pipes` | SDUC-047, SDUC-067 | Green | Unix disposable sh/sleep tree: Cancel completes both pipe-reader joins within deadline, while an unrelated child remains alive. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2767 | `workspace::scripts::lifecycle_tests::sdtest_2767_local_script_completion_closes_background_descendants` | SDUC-067 | Green | Unix direct parent exit retains its exact status and terminates background descendants holding output pipes, avoiding reader-join hang. Passed on Linux with isolated XDG profile (2026-10-30). |
| SDTEST-2768 | `workspace::scripts::lifecycle_tests::sdtest_2768_windows_script_cancel_closes_owned_job_pipes` | SDUC-047, SDUC-067 | Yellow | Windows CI: production script worker uses existing suspended-child Job Object custody, and cancellation closes owned child output pipes. Not executable on Linux. |

| SDTEST-2785 | `menu_bar::tests::compact_menu_preserves_commands_shortcuts_and_capability_gates` | SDUC-442 | Green | Narrow/large-scale windows use one bounded scrolling menu derived from the same authorized command inventory; all commands, shortcuts, icons and toggle states survive for every mode/sign-in state. Passed on Linux with isolated XDG profile (2026-10-30). |

| SDTEST-2786 | `adabraka_ui::navigation::menu::compact_scroll_tests::compact_menu_keeps_user_scroll_instead_of_revealing_checked_row` | SDUC-442 | Green | Compact menu opts out of active-row scrolling; presentation change resets/ closes the old dropdown, repeated rebuilds preserve manual offset. Patched adabraka-ui lib regression passed explicitly; native 620px menu opens at top, scrolls to Help and retains offset (2026-10-30). |
| SDTEST-2769 | `workspace::scripts::lifecycle_tests::sdtest_2769_script_completion_keeps_output_queued_at_done_observation` | SDUC-067 | Green | Deterministic completion-observation interleaving enqueues the final output chunk before done; both production pollers drain it before finalizing, also preserving running/error diagnostics. Passed in the complete isolated Linux workspace suite (2026-10-30). |

| SDTEST-2790 | `workspace::workspaces::tests_file::tests::agent_project_setup_stays_onboarding_with_existing_checkout_and_returns_once` | SDUC-488, SDUC-551 | Green | Add project from Agents opens onboarding even with existing checkouts; cancellation returns once, while ordinary Workspaces forms stay there. No workspace/terminal starts. Passed in the isolated Linux UI suite (2026-10-30). |

| SDTEST-2791 | `adabraka_ui::virtual_list::offset_tests::variable_list_offset_stays_in_scrollable_range` | SDUC-409 | Green | Empty, short and exact-fit lists remain at the leading edge; overflowing lists preserve valid offsets and clamp stale offsets after filtering/resizing on both axes. Passed on Linux; native Recent Activity alignment verified at wide/narrow sizes (2026-10-30). |

| SDTEST-2793 | `workspace::agent_stream::tests::{bounded_frames_preserve_trailing_output_and_completion,worker_loss_drains_output_and_clean_stop_stays_cancelled}` | SDUC-475 | Green | 1,000 ordered events drain in bounded frames before completion; disconnected workers retain trailing output and clean Stop remains cancellation. |
| SDTEST-2794 | `agent_console_view::tests::batched_chat_events_preserve_session_identity_and_terminal_fence` | SDUC-475 | Green | Background streamed text stays in its conversation with unread attention; late events cannot revive a cancelled turn or affect the selected transcript. |
| SDTEST-2795 | `agent_console_view::tests::rejected_chat_run_releases_options_and_retains_conversation` | SDUC-475 | Green | Rejected admission releases attachments/options, unlocks controls, keeps the user's transcript and allows another turn. |

| SDTEST-2796 | `agent_console_view::auth_recovery::tests::consent_recovery_ignores_user_text_other_providers_and_previous_turns` | SDUC-475 | Green | DeepSeek's credential-import refusal receives actionable setup guidance in the current failed turn, including restored history; quoted user text, other providers and older failed turns do not trigger it. |

| SDTEST-2798 | `agent_console_view::live_browser::tests::companion_browser_keeps_conversation_draft_and_closes_only_its_runtime` | SDUC-557, SDUC-475 | Green | Conversation focus keeps the companion browser visible; hide retains its entity; close releases the browser without changing the selected session, execution context or draft. |

| SDTEST-2801 | `agent_console_view::tests::legacy_jcode_timeline_hides_only_known_transport_rows` | SDUC-475 | Green | Legacy Jcode transport rows are hidden without deleting retained diagnostics, real work or similarly named activity from other providers. |

| SDTEST-2802 | `fleet_view::agents::connection_tests::retained_connection_requires_server_evidence_and_new_revision` | SDUC-561 | Green | Exact-session fresh command state enables retained resume; mismatched, stale and refused replies do not. Revision fencing blocks another send until a newer server revision. |
| SDTEST-2803 | `fleet_view::agents::connection_tests::remote_resume_confirmation_is_exact_once_and_context_bound` | SDUC-561 | Green | Explicit check/review/confirmation without fabricated attachment or lease; stale/duplicate confirmation rejected, uncertain dispatch retains its key for reconciliation, account reset clears state. |
| SDTEST-2804 | `fleet_view::agents::connection_tests::remote_check_distinguishes_gateway_support_and_rechecks_capabilities` | SDUC-561 | Green | Automatic selection check, missing gateway resume capability distinguished from runtime failure, refreshed capabilities enable review without dispatch; EN/FR copy. |

| SDTEST-2805 | `fleet_view::agents::connection_tests::remote_checks_queue_latest_selection_and_directory_status_tracks_only_refreshes` | SDUC-561 | Green | Busy connection checks queue the latest selection; duplicate checks do not repeat; manual directory refresh remains requested until available; directory success time and errors stay separate from session failures; logout clears queued work. |

| SDTEST-2811 | `agent_console_view::ssh_sessions::tests::ssh_discovery_reconnect_preserves_native_identity_and_rejects_stale_callbacks` | SDUC-562 | Green | Out-of-order refresh/reconnect callbacks cannot replace current inventory; drafts survive, exact native resume is prepared without running; hidden conversations stay unread and Automonique navigation exits SSH preview. |
| SDTEST-2812 | `workspace::agent_remote_sessions::tests::imported_resume_refuses_edited_or_removed_ssh_destination` | SDUC-562 | Green | Changed host/user or removed saved profile blocks imported resume; cosmetic rename is allowed. |

| SDTEST-2818 | SDUC-563 | Native history paging rejects foreign/stale callbacks, retains pages on errors, remains passive, preserves cutoff, and clears account cache | `agent_console_view/native_history.rs::tests::native_history_paging_is_passive_and_fences_callbacks` | Green — isolated UI suite and recovery regression pass |

| SDTEST-2819 | SDUC-564 | Project search matches hierarchy and conversations belong to the most specific checkout once | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2820 | SDUC-564 | Opening a project chooses the newest exact unarchived conversation | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2821 | SDUC-564 | Archive and restore preserve draft text/model and exclude archived picker recents | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2822 | SDUC-564 | Re-adding the same canonical local or exact SSH folder reopens existing project without duplicates | `workspace/workspaces_tests.rs` | Green |
| SDTEST-2826 | SDUC-564 | Model discovery scope rejects obsolete results, preserves known choices on failure and exposes only advertised efforts | `agent_console_view/model.rs::tests::model_picker_preserves_known_choices_and_rejects_obsolete_discovery` | Green |
| SDTEST-2827 | SDUC-564 | Async attachment intake remains bound to original session and rejects changed context | `agent_console_view/composer.rs::tests::attachment_intake_keeps_original_session_and_rejects_changed_context` | Green |
| SDTEST-2828 | SDUC-564 | Queued read/write turns survive failed admission and dispatch once after successful admission | `agent_console_view/composer.rs::tests::queued_followup_survives_admission_failure_and_does_not_duplicate_dispatch` | Green |
| SDTEST-2829 | SDUC-564 | Saved server loads once, older pages merge by identity, failed reads preserve data, hiding invalidates callbacks | `agent_console_view/ssh_sessions.rs::tests::saved_server_discovery_pages_preserve_data_and_hide_cancels_loading` | Green |

| SDTEST-2831 | SDUC-564 | Rows and collapsed projects expose pending approval/input while read completion stays quiet | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2832 | SDUC-564 | Imported context changes require explicit separate conversation and preserve source, resume binding and draft | `agent_console_view/native_history.rs::tests` | Green |

| SDTEST-2840 | SDUC-564 | Completed activity disclosure retains all payloads, failure visibility and turn boundaries | `agent_console_view/activity.rs::tests` | Green |
| SDTEST-2833 | SDUC-564 | Background row actions preserve selected draft; empty imported local transcript cannot copy/export/duplicate | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2834 | SDUC-564 | Archive action revalidates live state and Undo restores the last draft | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2835 | SDUC-564 | Row duplicate restores source context and retains the outgoing unsent draft | `agent_console_view/navigator.rs::journey_tests` | Green |
| SDTEST-2838 | SDUC-564 | Restored follow-ups require review; missing images block Send while remaining removable | `agent_console_view/composer.rs::tests::saved_followups_require_review_and_missing_images_block_send` | Green |
| SDTEST-2839 | SDUC-564 | Shutdown flush retains complete scoped draft without debounce and retains explicit removals on reload | `agent_console_view/library.rs::tests::flush_preserves_complete_draft_without_waiting_for_debounce` | Green |
| SDTEST-2841 | SDUC-564 | Reusing a changed image path cannot replace an earlier queued approval; mismatch pauses both drafts | `agent_console_view/composer.rs::tests::queued_image_digest_preserves_first_approval_for_reused_path` | Green |
| SDTEST-2842 | SDUC-563, SDUC-564 | Encoded diff, wrapped base64, hex and data-URI payloads fold while surrounding Unicode and normal source remain exact | `agent_console_view/transcript.rs::tests::encoded_transcripts_fold_diff_data_without_losing_surrounding_text` | Green — passed with all 313 isolated-profile UI tests on 2026-10-30 |
| SDTEST-2843 | SDUC-563 | Native disclosure retains complete output, refuses stale/missing/prose rows and stays usable after read failure without execution | `agent_console_view/native_history.rs::tests::native_history_disclosure_preserves_payload_and_rejects_stale_rows` | Green — passed with all 313 isolated-profile UI tests on 2026-10-30 |
| SDTEST-2844 | SDUC-563, SDUC-564 | Production reveal/copy handlers preserve all original bytes for messages, commands, diffs, tests, tools and native entries; conversation switches reject stale actions without changing clipboard or exports | `agent_console_view/transcript_scenarios.rs::transcript_controls_copy_originals_and_isolate_conversation_disclosure` | Green — passed with all 317 isolated-profile UI tests on 2026-10-30 |
| SDTEST-2845 | SDUC-563, SDUC-564 | Replaced native snapshots, missing entries and account-reset caches refuse delayed actions; paging back to the same source retains its disclosure choice | `agent_console_view/transcript_scenarios.rs::transcript_callbacks_reject_replaced_native_pages_and_missing_sources` | Green — passed with all 317 isolated-profile UI tests on 2026-10-30 |
| SDTEST-2846 | SDUC-475, SDUC-564 | Replay 1,000 tool updates per provider; bounded retained work stays ordered, unfinished/failed/cancelled rows remain visible and late failure survives durable reload | `agent_console_view/transcript_scenarios.rs::long_tool_replays_preserve_retained_order_active_work_and_late_failures` | Green — passed with all 317 isolated-profile UI tests on 2026-10-30 |
| SDTEST-2847 | SDUC-563, SDUC-564 | Encoded corpus covers wrapping widths, diff prefixes, CRLF, Unicode context, source-like text and streamed data without damaging exports | `agent_console_view/transcript_scenarios.rs::encoded_transcript_corpus_preserves_context_and_streaming_originals` | Green — passed with all 317 isolated-profile UI tests on 2026-10-30; short wrapped tails failed before the folding fix |
| SDTEST-2848 | SDUC-563, SDUC-564 | Actual reveal/copy/collapse clicks preserve exact original bytes and fixed composer bounds across two themes, three sizes and local/native transcripts | `agent_console_view/interaction_tests.rs::rendered_transcript_reveal_copy_and_collapse_keep_the_composer_accessible` | Green — production GPUI layout/input, private clipboard; separate native paint evidence in AGENTS_ACCEPTANCE.md |
| SDTEST-2849 | SDUC-550, SDUC-551, SDUC-564 | Actual navigation restores per-chat drafts, disclosure and keyboard focus | `agent_console_view/interaction_tests.rs::rendered_navigation_preserves_drafts_and_disclosure_between_conversations` | Green |
| SDTEST-2850 | SDUC-475, SDUC-477 | Variable-height streaming follows at bottom, retains reading position after real wheel input, and Jump restores following while composer stays fixed | `agent_console_view/interaction_tests.rs::rendered_streaming_preserves_reading_position_and_fixed_composer` | Green |
| SDTEST-2851 | SDUC-551, SDUC-564 | Enter queues one follow-up during a run; completion admits it once and duplicate completion cannot replay it | `agent_console_view/interaction_tests.rs::rendered_enter_queues_one_followup_and_completion_admits_it_once` | Green |
| SDTEST-2852 | SDUC-563, SDUC-564 | Actual history paging/retry controls retain drafts, disable duplicate reads, reset pages to top, preserve footer access after error, and reject stale completion | `agent_console_view/interaction_tests.rs::rendered_native_history_paging_exposes_retry_and_preserves_the_draft` | Green |
| SDTEST-2853 | SDUC-550, SDUC-551, SDUC-564 | Flushed draft and transcript reload into a rendered cockpit with keyboard focus and exact copy; raw disclosure and execution do not restart | `agent_console_view/interaction_tests.rs::rendered_restart_restores_drafts_without_restoring_raw_disclosure` | Green — isolated durable store, no provider |
| SDTEST-2854 | SDUC-554 | Rendered question/approval controls emit exact decisions once, preserve unrelated draft, reject duplicate clicks and recover only after correlated transport rejection | `agent_console_view/interaction_tests.rs::rendered_questions_and_approvals_preserve_drafts_and_submit_once` | Green |

| SDTEST-2855 | SDUC-551, SDUC-564 | Selecting the already-open chat from a real navigator search returns typing to its draft without altering the search or context | `agent_console_view/interaction_tests.rs::rendered_reselecting_the_current_chat_returns_focus_from_search` | Green — failed before the visible-session focus correction |

| SDTEST-2857 | SDUC-562, SDUC-563 | A parsed 240-byte title reconnects through the rendered button in all three native formats, then reuses the same chat and draft without starting a run | `agent_console_view/interaction_tests.rs::rendered_long_native_titles_reconnect_and_preserve_existing_drafts` | Green — actual reconnect button and completion path; separate native fixture walkthrough |
| SDTEST-2858 | SDUC-475, SDUC-564 | Wrapped warning cards and expanded work retain room for all output and keep the composer fixed in narrow/wide light/dark layouts, including 400 px height and real wheel input | `agent_console_view/interaction_tests.rs::rendered_warning_cards_and_expanded_work_do_not_crop_output` | Green — production layout/input; Linux native paint checked separately, original Windows crop not reproduced locally |

| SDTEST-2859 | SDUC-562, SDUC-564 | Folder grouping keeps exact target/path identity across providers, excludes pins/catalog-owned sessions and stays stable during streaming; identical basename paths and server labels remain separate | `agent_console_view/navigation_groups.rs::sdtest_2859_folder_groups_keep_machine_path_and_catalog_identity` | Green |
| SDTEST-2860 | SDUC-551, SDUC-564 | Actual pin/unpin, project/folder collapse and search preserve selection and drafts while hiding idle selected rows; real store restore migrates old catch-all collapse in EN/FR, light/dark and wide/narrow layouts; plain indented rows remain contained | `agent_console_view/interaction_tests.rs::rendered_project_folders_keep_pins_current_chat_search_and_drafts` | Green |
| SDTEST-2861 | SDUC-562, SDUC-563 | SSH discovery groups mixed providers by exact server/folder; actual collapse/search/show-more/preview clicks preserve source identity and saved preferences without running agents | `agent_console_view/interaction_tests.rs::rendered_ssh_folders_preserve_source_search_collapse_and_independent_pages` | Green |

| SDTEST-2866 | SDUC-557, SDUC-573 | The full personal Chrome preview receives no agent grant; remote Claude/Codex browser grants stay tied to the admitted run/server/context; local behavior and unsupported-provider boundaries remain intact, including close/Stop/logout revocation | `agent_console_view/live_browser`, `workspace/agents` | Green |

| SDTEST-2868 | SDUC-475, SDUC-564 | Multiline completed commands have a bounded readable preview beneath the disclosure; expanded content retains every line across themes, widths and font sizes | `agent_console_view/activity`, `interaction_tests` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |
| SDTEST-2869 | SDUC-475, SDUC-564 | A floating control collapses the expanded group being read and reveals its summary, preserving draft, current conversation and unrelated groups through scroll and stream updates | `agent_console_view/interaction_tests` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |
| SDTEST-2870 | SDUC-475, SDUC-564 | Running-operation motion is limited to visible indicators, honors reduced motion and ceases after completion/cancellation without fading text or moving controls; unfinished work no longer says Running after Stop | `agent_console_view/activity` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |
| SDTEST-2871 | SDUC-475, SDUC-564 | Large retained conversations render bounded viewport work instead of rebuilding all Markdown/output during scroll, with before/after render-work timing and separate native fixture frame-cadence evidence | `agent_console_view/timeline`, `interaction_tests` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |
| SDTEST-2872 | SDUC-475, SDUC-564 | Virtualized rows preserve append/follow behavior, reading anchors, expansion, exact reveal/copy and conversation isolation | `agent_console_view/interaction_tests` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |

| SDTEST-2873 | SDUC-475, SDUC-564 | Expanding hundreds of completed operations switches to bounded virtual rows without jumping to the end, and floating collapse reveals the original group while preserving its payloads | `agent_console_view/interaction_tests` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |

| SDTEST-2874 | SDUC-563, SDUC-564 | Large native history pages render viewport entries lazily; original copy, actual paging, page-top reset, source identity and drafts remain intact | `agent_console_view/interaction_tests` | Green — rendered production layout/input; native fixture evidence in AGENTS_ACCEPTANCE.md |


| SDTEST-2883 | SDUC-566 | The production macOS archive packager passes the spaced Inklura Desktop bundle path intact and retains its signed application/browser bytes under compatible executable and archive names | `scripts/test-browser-packaging.py::test_sdtest_2883_macos_archive_keeps_renamed_bundle_and_legacy_payload_names` | Green |

SDUC-566 also extends SDTEST-2630/2632 (actual generated Linux desktop name and
Windows launcher arguments), SDTEST-2633 (CLI version/help and unchanged handoff),
and the existing FR/EN tray-label regression. Native installer execution on
macOS/Windows remains a release verification step; CI compiles both targets.


### Dev navigation simplification (2026-11-05)

| ID | Test | Use cases | Status | Contract |
|---|---|---|---|---|
| SDTEST-2884 | `sidebar::tests::workspace_and_retired_navigation_keep_the_agents_activity` | SDUC-443, SDUC-567 | Green | Retained workspace navigation selects Agents; stale retired-tool requests preserve the current selection; live tools still navigate. |

SDTEST-1214/1721/1919 now cover the six-entry rail, the divider before Recent,
and scroll indices with the four removed rail slots absent. SDTEST-1204 checks
that retired Go commands never appear for any account mode; SDTEST-1377's
Dev palette coverage excludes server sync and detected-site commands.
SDTEST-1808 now covers the remaining connection/script counters.
Legacy `shelldeck://tunnel/start/<id>` handling is reviewed to show the localized
retirement toast and return without invoking the forward handler; native visual
and deep-link walkthroughs remain manual acceptance checks.


### Native macOS brand packaging

| ID | Test | Use cases | Status | Contract |
|---|---|---|---|---|
| SDTEST-2885 | `scripts/test-macos-branding.py::test_sdtest_2885_canonical_icon_decodes_with_native_iconutil` | SDUC-566 | Green | Apple's native decoder accepts the committed ICNS and extracts correctly sized 256/1024 PNGs. Runs on macOS CI; explicitly skipped on Linux. |
| SDTEST-2886 | `scripts/test-macos-branding.py::test_sdtest_2886_dmg_build_refuses_missing_icon` | SDUC-566 | Green | Missing source icon fails before replacing an existing bundle. |
| SDTEST-2887 | `scripts/test-macos-branding.py::test_sdtest_2887_update_archive_refuses_missing_bundle_icon` | SDUC-566 | Green | Archive packaging rejects an iconless bundle before producing a ZIP. |
| SDTEST-2888 | `scripts/test-macos-branding.py::test_sdtest_2888_update_archive_preserves_the_canonical_icon` | SDUC-566 | Green | Native ditto preserves the exact ICNS bytes inside the correctly named app bundle. Runs on macOS CI; explicitly skipped on Linux. |


### Personal Share in User mode

| ID | Test | Use cases | Status | Contract |
|---|---|---|---|---|
| SDTEST-2893 | `share_view::tests::sdtest_2893_small_share_batches_keep_actions_reachable_and_account_switch_rejects_old_results` | SDUC-568 | Green | Render actual controls at 480×420, 620×560 and 1100×800 with 20 long drafts. Keep Send and Review visible without scrolling, inspect/remove selected files in a bounded dialog, copy a real viewer URL, cancel deletion, switch accounts with an outstanding completion and reject the stale gallery. Private test clipboard; no network. |
| SDTEST-2896 | `share_view::tests::sdtest_2896_stop_preserves_unshared_files_and_partial_success_restores_a_usable_session` | SDUC-568 | Green | Render Stop and progress at 480×420, cancel, apply partial completion, retain only unshared drafts, copy the completed link and restore usable account state. Review/clear selection through actual controls. |
| SDTEST-2904 | `linux_capture::tests::localized_pictures_dir_is_read_from_user_dirs` | SDUC-432 | Green | Resolve the localized XDG Pictures dir from `user-dirs.dirs`; a disabled entry (`$HOME/`) never makes the Print Screen fallback watch the whole home. |
| SDTEST-2911 | `parser::tests::osc_title_is_sanitized_for_display` | SDUC-443 | Green | OSC 0/2 titles drop control characters and surrounding whitespace before they reach the tab label. |
| SDTEST-2912 | `terminal_view::layout::title_tests::tab_label_follows_program_title_unless_named` | SDUC-443 | Green | Terminal tabs show the running program's title (prompt, vim, ssh, Claude Code), fall back to their base name, and an AI-given name wins. |
| SDTEST-2910 | `sidebar::tests::dev_rail_opens_on_agents_without_connections` | SDUC-443 | Green | Dev opens on Agents: Connections and its Dashboard view are retired, the rail starts with Agents, a fresh sidebar selects it and no panel is shown. |
| SDTEST-2905 | `linux_capture::tests::only_a_fresh_non_empty_screenshot_is_picked_up` | SDUC-432 | Green | The Print Screen fallback ignores pre-existing, copied-in (older mtime) and empty files and returns only the fresh screenshot. |
| SDTEST-2906 | `support_view::tickets::chip_label_tests::sdtest_2906_filter_chip_carries_its_count_inline` | SDUC-463 | Green | Ticket and request filter chips render "Label N" in one chip instead of a chip plus a detached count pill. |
| SDTEST-2907 | `support_view::requests::source_label_tests::sdtest_2907_issue_source_slugs_are_localized_or_hidden` | SDUC-463 | Green | Request rows show the localized source (Utilisateur, Support, E-mail...) and drop unknown or empty slugs instead of printing "user". |
| SDTEST-2908 | `icons::backend_label_tests::sdtest_2908_disabled_backend_is_localized_and_products_keep_their_name` | SDUC-463 | Green | The composer provider label localizes the disabled backend (fr "Désactivé") and keeps product names verbatim. |
| SDTEST-2909 | `workspace::user_home::tests::sdtest_2909_short_banner_only_where_the_subtitle_fits_on_one_line` | SDUC-440 | Retired | Retired 2026-11-16: the User home has no banner any more (SDUC-588, second mock-up). |

Native visual fixture: `cargo run -p shelldeck-ui --example share_preview` with
disposable XDG homes, no device credential and no real files. Screenshot/capture
selection and installed PDF application handoff remain manual OS acceptance;
transport and annotation reuse the existing request attachment implementation.
| SDTEST-2903 | `workspace::inklura_notifications::tests::a_single_arrival_names_itself_and_a_burst_collapses_to_one_count` | SDUC-570 | Green | One arrival carries its title, body and space in the OS notification; a burst collapses to a single count. Panel paint and browser handoff remain manual native acceptance. |

## Boat console

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-2913 | `workspace::palette::tests::sdtest_2913_boat_console_is_offered_only_in_authorized_dev_mode` | SDUC-571 | Green | Covers role/mode visibility. Live active-site browser handoff requires the paired Manage deployment. |

| SDTEST-2923 | SDUC-564 | Rendered project menu copies the exact path and confirms metadata removal; failed persistence, newly active sessions, nested checkout ownership, remote identities, files and drafts remain protected | `agent_console_view/interaction_tests` | Green — rendered offline interaction regression |
| SDTEST-2924 | SDUC-564 | Collapse/expand all, icon-triggered search, clear and Escape dismissal preserve selection and unsent drafts | `agent_console_view/interaction_tests` | Green — rendered offline interaction regression |

| SDTEST-2915 | SDUC-475, SDUC-564 | Unchanged visible transcript rows reuse measured layout/paint across unrelated redraws; actual copy, streaming replacement, disclosure, typography/width changes and source switches remain current | `agent_console_view/interaction_tests` | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |
| SDTEST-2916 | SDUC-564 | Native performance fixture resolves the production GPUI feature set and refuses test-support redraw semantics; opt-in frame phases and first-input-to-submit measurements accompany short/large/streaming native benchmarks | `scripts/test-agent-frame-benchmark.py`, native fixture | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |

| SDTEST-2917 | SDUC-475, SDUC-564 | Cached scene ranges preserve exact glyph and quad identities after primitive sorting and across repeated frame replay; native paint remains complete | GPUI scene test-support fixture, UI suite and native walkthrough | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |

| SDTEST-2918 | SDUC-564 | Windows DWM fallback converts full refresh ratios at 60/120/144/240 Hz and fractional rates without division by zero; invalid ratios use the existing fallback | UI suite pure converter; Windows CI compile gate | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |

| SDTEST-2919 | SDUC-564 | Actual pointer motion across content, corner and resize edges updates window chrome while preserving cached content paint | `window_chrome::tests::window_resize_pointer_updates_preserve_cached_content` | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |

| SDTEST-2920 | SDUC-475, SDUC-564 | A single long reply renders only viewport Markdown blocks, retains full copy actions and the exact block/offset across same-length snapshots, draft edits and resize in light/dark narrow/wide layouts | `agent_console_view/interaction_tests` | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |
| SDTEST-2921 | SDUC-475, SDUC-564 | Full-document references, code and table blocks survive prose partitioning; parsed ASTs are bounded and encoded payloads retain their disclosure path | `agent_console_view/timeline/markdown` | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |

| SDTEST-2922 | SDUC-551, SDUC-564 | Actual wheel motion and selected text deltas reuse sidebar paint; its cached search hitbox remains interactive and live transcript search matches refresh during streaming without changing drafts | `agent_console_view/interaction_tests` | Green — offline regression; native measurement/paint scope in AGENTS_PERFORMANCE.md |

| SDTEST-2925 | `agent_console_view::interaction_tests::rendered_activity_controls_change_capacity_open_and_stop_individual_runs` | SDUC-499, SDUC-550, SDUC-564 | Green | Production footer controls adjust/persist capacity, open a conversation, stop its own run, preserve the draft and emit the settings request in dark and light themes. |
| SDTEST-2926 | `agent_console_view::interaction_tests::rendered_settings_dialog_keeps_live_navigation_and_theme_controls` | SDUC-153, SDUC-564 | Green | The production modal host retains category/theme controls through repaints and contains its header/navigation at desktop and narrow sizes. GPUI layout/input evidence; native pixel painting is separate. |

SDTEST-1883 now checks the runtime admission boundary for every configurable
limit from one to eight.

| SDTEST-2929 | SDUC-564 | Rendered project rename validates blank names, cancels, submits via Enter, recovers failed saves and preserves draft/selection in EN/Dark and FR/Light narrow layouts | `agent_console_view/interaction_tests::rendered_project_rename_validates_cancels_and_recovers_failed_save` | Green — rendered offline input regression |

| SDTEST-2931 | SDUC-564 | Remove a project with retained workspaces, keep live creations visible, allow completed creation, roll back failed removal/restore writes, persist/reload removal and re-add the original SSH location without losing files or workspace identities | `workspace/workspaces_tests::sidebar_removal_keeps_retained_workspaces_and_recovers_failed_save` | Green — isolated local regression passed |

| SDTEST-2932 | SDUC-564 | Single-checkout projects omit the extra checkout row and keep sessions contained at 240px with long Unicode names and branches, 10/14/20px fonts and desktop/narrow windows; action menus and plus controls remain reachable; collapsed projects retain session creation and drafts in Dark and Solarized Light | `agent_console_view::interaction_tests::rendered_checkout_sidebar_keeps_rows_contained_and_creation_reachable` | Green — isolated rendered layout/input regression passed |

| SDTEST-2933 | SDUC-564 | Multi-checkout disclosure hides idle selected rows, summarizes hidden conversations, preserves drafts and creates sessions in the requested checkout | `agent_console_view::interaction_tests::rendered_checkout_disclosure_preserves_current_chat_and_other_checkout` | Green — isolated rendered interaction regression passed |

| SDTEST-2934 | SDUC-564 | Conversation row highlights contain complete provider marks and retain title alignment; project-name disclosure preserves selected chat/draft; hover action menus remain usable after moving into their popovers | `agent_console_view::interaction_tests::rendered_plain_sidebar_project_names_toggle_and_hover_menus_stay_interactive` | Green — isolated rendered interaction regression passed |

| SDTEST-2935 | SDUC-564 | Collapsed projects and directory groups hide idle selected chats, show selected live work, hide it on completion, preserve drafts and reveal search matches without changing collapse preferences | `agent_console_view::interaction_tests::rendered_collapsed_sidebar_hides_idle_selection_and_tracks_live_completion` | Green — isolated rendered regression passed |

| SDTEST-2936 | SDUC-564 | Project, SSH and Automonique headers align at desktop/narrow widths and normal/large fonts; semantic icon/chevron hover does not move labels; section toggles preserve selection | `agent_console_view::interaction_tests::rendered_sidebar_section_headers_align_and_hover_keeps_labels_stationary` | Green — isolated rendered regression passed |

| SDTEST-2937 | SDUC-434, SDUC-564 | Floating Assistant New/History/typing use the retained Agents provider/context and preserve drafts through returning to the main window, even with legacy AI disabled | `agent_console_view::interaction_tests::rendered_assistant_shares_agent_conversations_provider_drafts_and_history` | Green — isolated rendered interaction regression passed |
| SDTEST-2938 | SDUC-434, SDUC-564 | Pointer motion and resize-cursor transitions do not rebuild cached floating chat; typing remains live | `agent_console_view::interaction_tests::rendered_assistant_pointer_motion_preserves_cached_chat_and_live_typing` | Green — isolated rendered interaction regression passed |
| SDTEST-2939 | SDUC-434, SDUC-564 | Companion exclusively claims the same console, restores workspace host on return, removes it on Dev role loss and never enables legacy AI or grants generic admins access | `workspace::agent_companion::tests::shared_assistant_host_is_exclusive_and_revalidates_account_access` | Green — isolated workflow regression passed |
| SDTEST-2940 | SDUC-434, SDUC-564 | Live run identity and streamed replies survive floating-host removal and continue to completion without implicit stop | `agent_console_view::interaction_tests::rendered_assistant_rehosting_preserves_live_run_and_stream_routing` | Green — isolated rendered regression passed |

| SDTEST-2941 | SDUC-434, SDUC-564 | Floating Tasks reuses canonical agent activity controls; opening returns to the shared chat and Stop targets the exact run UUID | `agent_console_view::interaction_tests::rendered_assistant_tasks_open_and_stop_the_canonical_agent_run` | Green — isolated rendered regression passed |

| SDTEST-2942 | `tray::tests::tray_dropdown_retains_all_actions_and_pinned_hosts` | SDUC-434, SDUC-435 | Green | All eleven top-level actions retain valid routing, including Assistant, sharing, main window, character controls and Quit; pinned hosts remain a submenu. Icon clicks are native dropdown activation, not direct Assistant commands. |

| SDTEST-2943 | `agent_console_preview` + `scripts/check-wayland-remap.py` | SDUC-434, SDUC-435 | Yellow | Opt-in native Wayland lifecycle regression: two hide/show cycles must have no hidden buffer attachments and configure/ack before each remap presentation. Run with disposable XDG roots, SHELLDECK_PREVIEW_REMAP=1, SHELLDECK_PREVIEW_SECONDS=8, WAYLAND_DEBUG=1. Before SDPATCH-131 the checker fails on hidden buffer attachment. Passed on the native GNOME Wayland compositor 2026-11-10, including two Show calls per cycle without refreshing the retained view. Native compositor required; not a test-platform substitute. |

| SDTEST-2944 | `workspace::platform_attention::tests::mode_switches_reveal_retained_surfaces_within_two_hundred_ms` | SDUC-152 | Green | Real Workspace switches Dev → Client → Support → Dev with a virtual clock: commit within 80 ms, transition clears within 200 ms, canonical Agent entity retained. Isolated XDG, fixture credentials, no live providers. |
| SDTEST-2945 | `workspace::platform_attention::tests::menu_context_cache_skips_identical_frames_and_tracks_live_inputs` | SDUC-152, SDUC-442 | Green | Twenty unchanged menu samples cause zero rebuilds and preserve the open menu; responsive layout, locale, sidebar visibility, mode and sign-out each invalidate the cache. |

| SDTEST-2946 | `workspace::platform_attention::tests::poll_reconciliation_does_not_repeat_initial_network_reads` | SDUC-152, SDUC-227, SDUC-249 | Green | A loopback HTTP server counts real Workspace requests: five initial Monique reconciliations issue one status read; another reconciliation issues none; its 10 s poll and explicit Refresh each issue one. Five bext reconciliations issue one whoami/sites/dashboard bundle; another issues none. No live endpoint/provider. |

| SDTEST-2947 | Native Linux tray menu contract smoke | SDUC-434, SDUC-435 | Yellow | Passed with disposable XDG roots, 2026-11-10: ItemIsMenu=true, every dropdown option in GetLayout, Activate uses native menu-only UnknownMethod fallback and never dispatches Assistant. Metadata/layout/fallback round trips 3.86/4.16/3.29 ms. Native visual dropdown and Windows click walkthrough remain pending; Windows CI compiles its primary/secondary native-menu branch. |

| SDTEST-2948 | `terminal_view::empty_state::tests::terminal_welcome_centers_and_scrolls_without_losing_launch_actions` | SDUC-410 | Green | Rendered Dark/Light × English/French × tall/short/narrow viewports, including enlarged text: fitting content is centered, launch cards stay contained and non-overlapping, and wheel scrolling reveals the final shortcut rows. No terminals/providers are spawned. |

| SDTEST-2949 | `scripts/check-terminal-welcome-layout.py` with the provider-free native terminal fixture | SDUC-410 | Green | Native prepaint metrics (2026-11-10) verify all 3 cards and 11 shortcut rows at 100%, 125%, and enlarged French/light text. Text columns retain usable widths and bounded heights, icon/text centers align, and centering spacers match. This catches the native intrinsic-flex regression missed by the original outer-bounds-only test; these are actual native layout metrics, not pixel screenshots. |

| SDTEST-2952 | `agent_console_view::interaction_tests::rendered_local_cli_discovery_keeps_identity_drafts_and_last_good_results` | SDUC-572, SDUC-564 | Green | Rendered Dark/light controls: local discovery → source row → preview → explicit reconnect; original draft/native ID and complete provider-mark containment in the shared row highlight; refresh failure preserves list; Hide fences late responses. No provider process. |

| SDTEST-2953 | SDUC-564 | Pointer drag on the Projects edge resizes at normal/enlarged scale in desktop/overlay layouts; outside release ends the drag; width and draft persist; minimum and double-click reset remain usable | `agent_console_view::interaction_tests::rendered_projects_sidebar_resizes_resets_and_restores_without_losing_drafts` | Green — all 385 UI tests passed; native X11 Dark/Solarized Light verified dragging, outside release, saved width, reset and upper bound with unchanged drafts |

| SDTEST-2954 | SDUC-573 | Native Chrome form input, Unicode, exactly-once submit, Save, autofill after restart, retained cookies, tab/copy shortcuts, profile exclusion, resize and damage-based frame retention | `scripts/test-chrome-wrapper.py --native --save-at 844 375` | Green — opt-in Chrome 152 dummy fixture and native GPUI input walkthrough; actual Google sign-in/sync remains user-dependent and unverified. Non-Linux retains CEF; existing Windows/macOS CI compilation covers the unsupported-preview branch. |

## Session daemon tabs (2026-11-11)

Local app integration of the session daemon (SDUC-574, design in
[`session-daemon.md`](../design/session-daemon.md), section 15). These
tests never open a daemon session: the backend in
`terminal_view/daemon.rs` would use the real run directory. The daemon
side is covered in [`tests-sessiond.md`](./tests-sessiond.md)
(SDTEST-3004..3007) and the restore plan in
[`tests-core.md`](./tests-core.md) (SDTEST-3008..3010). What stays
unverified is listed in
[`session-daemon-qa.md`](./session-daemon-qa.md).

| ID | Location | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3011 | `terminal_view::layout::daemon_layout_tests::sdtest_3011_native_layout_maps_to_daemon_panes_and_back` | SDUC-574 | Green | No GPUI. A four pane native tree is described by daemon pane id and rebuilt with new leaf ids: same shape, directions and ratios, leftmost pane primary. Leaves that are not live daemon panes are left out and their splits collapse; a pane without a session is left out on rebuild; nothing left gives no tree. |
| SDTEST-3012 | `terminal_view::layout::daemon_layout_tests::sdtest_3012_tab_state_follows_the_daemon_pane_phase` | SDUC-574 | Green | No GPUI. Connecting, live and reconnecting are "running"; an exit keeps its code; a lost pane, an unreachable daemon and a pane under a daemon of another version are errors, each with its own text. |
| SDTEST-3013 | `terminal_view::tests::sdtest_3013_daemon_tabs_are_saved_by_pane_id_and_refocused` | SDUC-574 | Green | GPUI test context, attached sessions without a daemon. `daemon_tab_layouts`: a split tab is saved with its ratio and focused pane, its ended pane left out; a tab still connecting (no pane yet) is not saved; a single pane tab is saved. `activate_restored_tab` selects the tab and refocuses the saved pane, and ignores a pane that is not in the tab. A tab whose pane runs under a daemon of another version (`OtherVersion`) is saved with its pane id. `end_daemon_panes` (sign-out) asks all six sessions across tabs and splits to end; `close_all_sessions` (quit) ends none. A workspace-scoped view never takes daemon panes. |
| SDTEST-3021 | `workspace::remote_daemon::tests::sdtest_3021_remote_panes_are_offered_back_once` | SDUC-574 | Green | No GPUI. `ready_plan`: a connecting SSH tab takes the first live pane labelled by the app that no session shows, else spawns; the other such panes become tabs only when no other tab of the host is still connecting; dead panes, panes of other tools and panes another client is attached to (`clients > 0`: the app on another machine) are never offered. |
| SDTEST-3042 | `terminal_view::daemon::imp::tests::sdtest_3042_panes_shown_by_another_client_are_not_restored` | SDUC-574 | Green | No GPUI. Which panes of the local daemon are offered back at startup: live, labelled by the app, shown by no session of this process and attached by no other client (a second instance of the app). |
| SDTEST-3043 | `workspace::remote_daemon::tests::sdtest_3043_an_edited_connection_is_asked_again` | SDUC-574 | Green | No GPUI. `consent`: an "allow" recorded for a connection entry stays through display edits (alias, group) and reads as "ask" once the entry dials another host, user, port or jump host (same id); a "never" does not follow the entry either. Config side in [`tests-core.md`](./tests-core.md) (SDTEST-3014). |
| SDTEST-3050 | `workspace::remote_daemon::tests::sdtest_3050_every_install_failure_has_copy_in_both_locales` | SDUC-574 | Green | No GPUI. Every cause of a failed install (`InstallFailureKind`, including each fallback reason) maps to its own i18n key, present and not empty in `fr.toml` and `en.toml`: the toast never shows the English detail of the error or a variant name. |
| SDTEST-3052 | `workspace::remote_daemon::tests::sdtest_3052_cleanup_is_carried_merged_and_applied` | SDUC-574 | Green | No GPUI. Cleanup kept for the next contact with a server: what is saved (a host of this run saves what its supervisor still has to end and keeps the pending "everything" mark for the server it dials; a host not made in this run keeps what was carried; an entry edited to another server drops it; nothing left is not saved), the sign-out mark (allowed servers that are not reachable; a reachable one is not marked), and the purge (only a live shell of the app, not shown here nor by another client, is ended; the remaining listing offers nothing). |
| SDTEST-3056 | `toast::tests::sdtest_3056_a_long_notice_stays_longer_than_a_short_one` | SDUC-574 | Green | No GPUI. `dismiss_after`: a toast of up to 60 characters keeps the duration of its level (3 s, 5 s for warnings and errors); beyond that 40 ms per character, so the fallback notice of the session daemon (about 170 characters) stays between 7 and 8 s; never more than 12 s. |
| SDTEST-3059 | `sessiond_files::tests::sdtest_3059_appimage_and_bundle_directories_are_not_run_in_place` | SDUC-574 | Green | No GPUI. `is_transient`: a directory inside `$APPDIR` and, on macOS, one inside a `.app` are places the daemon is copied out of; an ordinary install directory is not, whatever `$APPDIR` another image left in the environment, and a `.app` path means nothing off macOS. |
| SDTEST-3060 | `sessiond_files::tests::sdtest_3060_bundled_daemon_is_copied_out_and_refreshed` | SDUC-574 | Green | No GPUI. `copy_out`: the copy is made with mode 755 and no temporary file left; an unchanged bundled daemon does not rewrite it (same inode); a changed one of the same length replaces it by a new file; a missing bundled daemon is an error and leaves the copy alone. |
| SDTEST-3061 | `sessiond_files::tests::sdtest_3061_status_of_the_daemon_files` | SDUC-574 | Green | No GPUI. `status_of`: present is "ready" whatever else; missing is "missing", "being fetched" or "last fetch failed" in a copy of the app that can fetch, and "unavailable" in one that cannot. |
| SDTEST-3062 | `sessiond_files::tests::sdtest_3062_fetched_files_are_removed_once_superseded` | SDUC-574 | Green | No GPUI. Fetched files are deleted only when they carry the fetch marker and the daemon is installed beside the application; files without the marker are kept, another file in the directory is kept and so is the directory. |
| SDTEST-3063 | `sessiond_files::tests::sdtest_3063_every_fetch_failure_has_a_translated_reason` | SDUC-574 | Green | No GPUI. Every `FetchErrorKind` has a sentence in `en.toml` and `fr.toml`. |
| SDTEST-3022 | `terminal_view::tests::sdtest_3022_an_ssh_tab_is_handed_over_to_a_daemon_pane_in_place` | SDUC-574 | Green | GPUI test context. `replace_session`: tab id, position, connection and active tab stay, the new session takes the id of the one it replaces (`tab.id == pane.sessions[i].id`, found by `session_by_id`, selectable with `select_tab`), the old session is dropped without `terminate`, the new one gets sized; an unknown id replaces nothing; a split pane is replaced under its key; tabs of an SSH connection are not saved as local daemon layouts. |
| SDTEST-3023 | `toast::tests::sdtest_3023_a_prompt_toast_waits_for_its_answer` | SDUC-574 | Green | GPUI test context, no rendering. A question toast survives the visible limit while plain notifications are dropped oldest first; closing it runs no answer; an answer runs its handler. The buttons on screen are not covered. |
| SDTEST-3037 | `terminal_view::tests::sdtest_3037_the_refresh_loop_restarts_after_the_last_tab_was_closed` | SDUC-574 | Green | GPUI test context, real local PTY. Closing the last tab stops the refresh loop; the next terminal starts a new one on a channel that is open. Found in the running app: the dropped loop owned the only receiver, so later terminals repainted on input events only and session daemon panes looked frozen. |

## Workspace views (2026-11-12)

| ID | Test | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3086 | `shelldeck/cli.rs::sdtest_3086_terminal_and_editor_flags_launch_their_focused_view` | SDUC-575 | Green | `--terminal`, `--editor` and their links resolve to one intent each: the presentation of the first window, the payload handed to a running instance and a visible window. Other links and `--main` start on the full application, the default stays Agents, two different views on one command line are refused. |
| SDTEST-3087 | `workspace/presentation.rs::sdtest_3087_every_focused_view_waits_for_auth_and_never_persists_dev` | SDUC-575 | Green | No GPUI. Each focused view stays pending signed out, falls back to the full application for an account without Dev, resolves Dev for a capable account over each saved mode and leaves the saved mode in place otherwise. |
| SDTEST-3088 | `workspace/presentation.rs::sdtest_3088_a_focused_window_follows_its_view_or_opens_the_full_app` | SDUC-575 | Green | No GPUI. From each focused view, opening Agents, Terminal or the file editor selects that focused view; Scripts, Recent, Workspaces, Monique, Fleet, bext Cloud and Support select the full application; the full application never becomes focused by navigation. |
| SDTEST-3089 | `workspace/presentation.rs::sdtest_3089_the_cycle_shortcut_visits_every_view_once` | SDUC-575 | Green | No GPUI. `next()` visits the four views once in switcher order and returns to the start; switcher ids, window titles and icons are distinct per view. |
| SDTEST-3090 | `menu_bar.rs::next_view_follows_the_dev_capability_not_the_mode` | SDUC-575 | Green | No GPUI. The View menu offers "next view" in every mode of a Dev-capable account and for no other account, nor signed out. It is a single row: three rows pushed the dropdown past its 400 px limit and the last one had to be scrolled to (native walkthrough of 2026-11-12). |
| SDTEST-3091 | `workspace/palette.rs::sdtest_3091_view_rows_follow_the_dev_capability_in_every_mode` | SDUC-575 | Green | No GPUI. The palette offers the four views in order plus "next view" to a Dev-capable account in User, Support and Dev; a Support-only account, a customer and a signed-out palette get none. |
| SDTEST-3092 | `terminal_view::tests::sdtest_3092_full_width_terminal_starts_at_the_window_edge` | SDUC-575 | Green | No GPUI. The terminal content starts right of the sidebar and its handle, or at the window edge when the focused Terminal view draws no sidebar. |

Also extended: SDTEST-1383 (`--terminal` and `--editor` open the window when the
companion starts hidden), SDTEST-1320 (the two new verbs), SDTEST-2640 and
SDTEST-2641 in `scripts/test-agents-cli.py` (help text and hand-off payloads).
Not automated: the title bar control, focus hand-over, the terminal width
pushed from `Workspace::render` (full application and focused view) and the
hidden sidebar button. They were checked in the native walkthrough of
2026-11-12 listed under SDUC-575.

## Program status in tabs and view attention (2026-11-12)

| ID | Test | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3097 | `terminal_view::layout::title_tests::sdtest_3097_a_tab_asks_for_attention_until_seen_or_unblocked` | SDUC-576 | Green | No GPUI. A blocked or failed program asks for the user until its state changes, even after the tab was looked at; finished work asks until the tab has been in front; working and idle ask for nothing; any new report is unseen again. |
| SDTEST-3098 | `terminal_view::layout::title_tests::sdtest_3098_a_split_tab_shows_its_most_urgent_pane` | SDUC-576 | Green | No GPUI. The tab takes the most urgent report among its panes; the tooltip is the program name, what it is doing and its own message. |
| SDTEST-3099 | `workspace/presentation.rs::sdtest_3099_the_switcher_marks_only_views_that_are_not_on_screen` | SDUC-576 | Green | No GPUI. The switcher dot of Agents and Terminal follows their attention, is absent for the view on screen, and the full app and the editor never carry one. |

Not automated: the tab dot colour and size, the tooltip, the switcher dot and
the "seen" mark set while the terminal view renders in an active window.

## Keyboard shortcuts table (2026-11-12)

| ID | Test | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3100 | `shortcut_reference::tests::sdtest_3100_built_in_shortcuts_have_distinct_ids_and_keys` | SDUC-577 | Green | No GPUI. On Linux/Windows and on macOS no two built-in shortcuts share keys (compared in a canonical spelling), ids are distinct and round-trip through `from_id`. |
| SDTEST-3101 | `shortcut_reference::tests::sdtest_3101_the_keybindings_table_rebinds_unbinds_and_reports` | SDUC-577 | Green | No GPUI. A change and a removal are kept, the built-in keys in another spelling are not a change, an unknown action and invalid keys are reported and skipped. |
| SDTEST-3102 | `shortcut_reference::tests::sdtest_3102_a_change_onto_keys_in_use_is_refused_and_reported` | SDUC-577 | Green | No GPUI. A change onto keys in use is refused and names both actions; moving or removing the owner in the same table, and a swap, are accepted; two changes onto the same new keys are both refused. |

SDTEST-3103 (`[keybindings]` file format) is in `tests-core.md`. Not
automated: the registration of the resolved keys with GPUI and the labels in a
real window.

## Terminal session list and split panes (2026-11-12)

| ID | Test | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3108 | `terminal_view::layout::title_tests::sdtest_3108_the_session_list_groups_terminals_by_machine_in_tab_order` | SDUC-579 | Green | No GPUI. This machine first, connections in the order of their first tab, tab order kept inside a group, the machine name taken from whichever tab of the connection has one, no group for an empty list. |
| SDTEST-3109 | `terminal_view::layout::daemon_layout_tests::sdtest_3109_a_maximized_pane_is_laid_out_alone_and_the_tree_is_kept` | SDUC-579 | Green | No GPUI. A maximized pane gets the whole area with no divider; it follows the focus; a single pane cannot be maximized; restoring gives back the exact rectangles; the header height comes off the top of a pane and never exceeds it. |
| SDTEST-3110 | `terminal_view::tests::sdtest_3110_the_session_list_moves_the_content_and_replaces_the_tab_strip` | SDUC-579 | Green | No GPUI. The content starts right of the session list, with and without the application sidebar; the tab strip is the only row above the panes (no toolbar row, SDUC-580) and the session list leaves none. |

| SDTEST-3111 | `terminal_view::layout::daemon_layout_tests::sdtest_3111_the_grid_is_sized_inside_the_card` | SDUC-580 | Green | No GPUI. The cards are laid out inside the margin; the grid is what is left inside the border and the padding, without a header; a card smaller than its padding has an empty grid, never a negative one. |
| SDTEST-3112 | `terminal_view::layout::daemon_layout_tests::sdtest_3112_a_title_is_split_into_a_name_and_a_folder` | SDUC-580 | Green | No GPUI. `user@host: ~/folder` is split at the colon; another title is completed by the reported folder with the home shortened, another user's folder left whole; a colon not followed by a folder splits nothing; a folder already in the title is not repeated. |
| SDTEST-3121 | `terminal_view::layout::daemon_layout_tests::sdtest_3121_a_pane_is_placed_beside_another_with_its_share` | SDUC-581 | Green | No GPUI. The pane that is split keeps the rest of the share asked for; a split of a split pane stays inside it; the focus does not move; a pane that is not in the tab changes nothing; a share out of range is brought back. |
| SDTEST-3134 | `terminal_view::tests::sdtest_3134_a_shown_pane_is_a_new_tab_behind_the_active_one` | SDUC-583 | Green | GPUI test context, attached sessions without a daemon. With persistent sessions off `show` is refused. The first pane shown is the first tab; with a zoomed split active, a shown pane is a second, inactive tab under its name, and the active tab, its split and zoom, the focused pane and `needs_focus` are unchanged; `show` for a pane shown as a tab, a background tab or inside a split answers ok and opens nothing. Not covered: `daemon::attach` itself (needs a daemon). |

SDTEST-3109 now expects the grid under the header inside the card's border
and padding (SDUC-580). Not automated: the painting of the cards, headers
and tabs, the resize handle, the scrollbar and the context menu position
(native walkthrough of 2026-11-13 in SDUC-580).

SDTEST-3100 now also covers `maximize_pane` (24 actions). SDTEST-2945 toggles
the session list for its "sidebar" input: in the Terminal view the menu's
sidebar entry reflects that list. Not automated: the
painting of the list and of the headers, the pane buttons, the saved
preference and the tab menu layer.

## Terminal projects (2026-11-13)

| ID | Test | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3140 | `terminal_view::projects::tests::sdtest_3140_a_folder_belongs_to_the_nearest_repository_above_it` | SDUC-584 | Green | No GPUI, no disk (the `.git` probe is a closure). The repository itself, a folder deep inside it, a nested repository (the inner one inside it, the outer one beside it), and folders outside any repository, which are their own project. |
| SDTEST-3141 | `terminal_view::projects::tests::sdtest_3141_the_home_directory_and_unknown_folders_are_no_project` | SDUC-584 | Green | No GPUI, no disk. The home directory with and without a trailing slash, the root, an empty and a relative path are no project; a home that is a repository does not become the project of the folders under it; the root is never a project. |
| SDTEST-3142 | `terminal_view::projects::tests::sdtest_3142_a_remote_folder_is_its_own_project_without_any_lookup` | SDUC-584 | Green | No GPUI. The function for remote folders takes no probe at all: the folder as written (absolute or under `~`), nothing for `~`, `/root`, `/home/name`, `/Users/name`, the root and what is not a path. |
| SDTEST-3143 | `terminal_view::projects::tests::sdtest_3143_the_folder_of_a_tab_comes_from_the_report_the_title_or_the_start` | SDUC-584 | Green | No GPUI. The reported folder wins over the title, the title over the start folder; `~` is the local home; a program title with a colon is not a folder, even with a path after it (`Fix: /login page`); a reported `%20` or `%C3%A9` is the character on disk and a malformed escape is left as written; a remote `~/path` stays as written. |
| SDTEST-3144 | `terminal_view::projects::tests::sdtest_3144_tabs_are_grouped_by_project_in_tab_order` | SDUC-584 | Green | No GPUI. Projects in the order of their first tab, tab order kept, the same path locally and on a connection as two projects, the machine name from whichever tab has one, tabs without a project last and together whatever their machine. |
| SDTEST-3145 | `terminal_view::projects::tests::sdtest_3145_a_project_is_shown_as_a_name_and_the_path_that_holds_it` | SDUC-584 | Green | No GPUI. Name and parent path, the home as `~`, a folder directly under the root, a remote path left as written, `/home/annabel` not taken for a folder of `/home/ann`. |
| SDTEST-3146 | `terminal_view::projects::tests::sdtest_3146_moving_to_a_project_selects_its_most_recently_used_tab` | SDUC-584 | Green | No GPUI. Forward and back, round both ends, the most recently used tab of the project arrived at, its first tab when none was used, nothing with one project or an unknown active tab. |
| SDTEST-3147 | `terminal_view::projects::tests::sdtest_3147_a_git_directory_or_file_on_disk_marks_the_project` | SDUC-584 | Green | Temporary directory. The real probe: a `.git` directory (clone) and a `.git` file (worktree) both mark the project, the walk stops at the repository (three lookups), a folder that no longer exists is still its own project. |
| SDTEST-3148 | `terminal_view::projects::tests::sdtest_3148_a_folder_is_looked_up_off_the_render_path_and_refreshed_on_return` | SDUC-584 | Green | No GPUI. One lookup at a time per folder, nothing known before the answer, the answer kept while the folder is looked at again, a change of answer reported. |
| SDTEST-3149 | `terminal_view::tests::sdtest_3149_tabs_get_a_project_and_the_view_moves_between_projects` | SDUC-584 | Green | GPUI test context, temporary directory, sessions without a process. The local tabs have no project until the background lookups end; a connection tab with the same path as a local repository folder keeps its own folder as project (it was not looked for on this disk); next and previous project select the tab used last, unfold the project arrived at, forget a closed tab and do nothing with one project. |
| SDTEST-3151 | `shortcut_reference::tests::sdtest_3151_the_project_actions_have_no_keys_until_the_table_gives_some` | SDUC-584, SDUC-577 | Green | No GPUI. `next_project` and `previous_project` have no keys on either platform, take the keys the table gives them, are not a change or a conflict when left empty, and are refused keys in use. |
| SDTEST-3153 | `workspace::palette::tests::sdtest_3153_the_project_rows_are_offered_with_the_terminal_commands` | SDUC-584 | Green | No window. « Next Project » and « Previous Project » are in the Dev block of the palette under their own labels, and are not offered in User or Support mode. |

SDTEST-3100 now skips the actions without built-in keys (26 actions).
SDTEST-3150 (the configuration key) is in `tests-core.md`, SDTEST-3152 (the
screen that loses rows) in `tests-terminal.md`. Not automated: the painting
of the project headers and of the grouping button, folding by click, what
a palette row does once chosen, the registration of user keys for the two actions with GPUI,
and the workspace writing the choice to the configuration file
(`TerminalEvent::SessionGroupingChanged`).

## Tailscale machines in the connection form (2026-11-13)

| ID | Test | SDUC | Status | Notes |
|---|---|---|---|---|
| SDTEST-3167 | `connection_form::tests::sdtest_3167_the_tailscale_list_shows_the_machines_or_the_reason` | SDUC-585 | Green | `TestAppContext`, no window; the answers are given by hand and the local program is never run. Ordered rows with the saved machine marked; the answer to an earlier question, or to a list closed meanwhile, is dropped; a reason replaces the list. |
| SDTEST-3168 | `connection_form::tests::sdtest_3168_choosing_a_tailscale_machine_saves_a_normal_connection` | SDUC-585 | Green | `TestAppContext`. The `Save` event carries the MagicDNS host, the form's user name and port 22; nothing is saved for a marked machine, a row that does not exist or a list not yet shown; an emptied user field falls back to a name. |
| SDTEST-3169 | `connection_form::tests::sdtest_3169_every_tailscale_reason_has_its_own_sentence_in_both_languages` | SDUC-585 | Green | Every reason and label has a distinct sentence in `fr` and `en`. |

Not automated for SDUC-585: the painting of the button and the list, the
click on a row, and the workspace storing the connection (the existing
`Save` path).

## Inklura Pro web workspace

| ID | Test | Use case | Status | Notes |
| --- | --- | --- | --- | --- |
| SDTEST-3172 | Selected default, retained tools, native navigation, hidden-agent unread state, account refresh/replacement and central logout teardown | SDUC-586 | Green | `workspace/pro_web_tests.rs`; default-address auto-submit is exercised behind the missing-identity guard, without launching a browser; OS credential store replaced with in-process mock |
| SDTEST-3173 | Pro workspace native GPU visual walkthrough and embedded page input | SDUC-586 | Yellow | P1 partial: full native shell/form/logout pass; dedicated production browser preview now passes real CEF sign-in, CRM keyboard/mouse/scroll input, 600×600 resize, page dialog and web logout; the web compact-height fix passes at 600×400 plus client details/return at 600×320. Full Workspace + matching helper remains blocked by the extra test sandbox/host userns policy; macOS and Windows remain open. Manage fixture evidence covers route navigation only. [Evidence](screenshots/2026-11-13-pro-workspace/README.md) |
| SDTEST-3174 | Rendered Pro controls, compact titlebar, UI scaling and full-app navigation | SDUC-586 | Green | `workspace/pro_web_tests.rs`; final targeted run passes in French/English, 600–1280px widths and 10/14/20px fonts; includes hidden shared-Chrome selector |
| SDTEST-3175 | Dedicated web workspace refuses shared Chrome engine and agent grants | SDUC-586 | Green | `native_browser.rs`; final targeted run passes; dedicated workspace refuses Chrome launch, observation/control grants and control handle |

## The Inklura street (welcome screen, home banner, empty states)

| ID | Test | Use case | Status | Notes |
| --- | --- | --- | --- | --- |
| SDTEST-3177 | Every image of the street is exported, embedded in the binary and listed | SDUC-587 | Green | `ludique.rs`; an unregistered image fails to load without an error |
| SDTEST-3178 | The balloon leaves after a click, stays away, and is always back in place | SDUC-587 | Green | `ludique.rs`, pure function |
| SDTEST-3179 | What crosses the scene starts and ends out of sight; the banner keeps room for its copy | SDUC-587 | Green | `ludique.rs` |
| SDTEST-3180 | The scene plays its run, rests when the van is out of the picture, keeps its time, ignores time spent off screen, and plays again when shown or woken | SDUC-587 | Green | `ludique.rs`, `StageClock` driven with explicit instants and frame numbers |

| SDTEST-3181 | On the home page only a request that waits takes the warning colour; status labels start with a capital, accents included | SDUC-588 | Green | `workspace/user_home.rs`, pure functions |
| SDTEST-3183 | Home page data: the brand word of the title in French and English, the first name of the greeting, the « à traiter » count and the kind of a shared file | SDUC-588 | Green | `workspace/user_home.rs`, pure functions |
| SDTEST-3184 | A tap on Alt alone shows the menu row; Alt with a key or another modifier, or Shift alone, does not; closing a menu ends a one-use reveal once | SDUC-591 | Green | `workspace/menu.rs`, `MenuRowState` pure reducer; native walkthrough under SDUC-591 |
| SDTEST-3186 | Repeats of the same notification next to each other form one run; the same title from another space, with another text or further down stays its own row | SDUC-593 | Green | `workspace/inklura_notifications.rs`, `notification_runs` |
| SDTEST-3187 | The Go menu offers « Dock IA » only when the Dock is available, as the last row | SDUC-434 | Green | `menu_bar.rs`, `menu_bar_spec` |
| SDTEST-3188 | The site picker filters by label, address or company, ignoring case and spaces, and lists by label; a site's tile shows its first letter | SDUC-594 | Green | `workspace/site_picker.rs`, pure functions; native walkthrough under SDUC-594 |
| SDTEST-3189 | A picture is fetched only from a preview link Share serves, never from the file link (`/r/`) or another host; each file has a family (image, document, archive) for its icon and filters | SDUC-568 | Green | `share_view/preview.rs` |
| SDTEST-3190 | The Share gallery fits as many cards per row as the page width allows (1 to 6) | SDUC-568 | Green | `share_view/page.rs`, `columns_for_width`; layout tests SDTEST-2893 and the rename test scroll the page to reach a card |
| SDTEST-3192 | The gallery filters by family, searches names ignoring case, orders by date, name or size, and dates files (« Aujourd’hui », « Hier », …) and expiries (soon within three days, none) | SDUC-568 | Green | `share_view/gallery.rs` |
| SDTEST-3193 | Desktop makes a 480 px PNG thumbnail of a PNG it shares; unreadable bytes give none | SDUC-568 | Green | `share_view/preview.rs`, `make_thumbnail`; native walkthrough with cached thumbnails |
| SDTEST-3194 | The changed-files card lists the latest editing turn only, one row per path with summed +/− counts, skipping failed edits; a later turn without edits hides it | SDUC-595 | Green | `agent_console_view/cockpit.rs`, `sdtest_3194_turn_files_merge_paths_of_the_latest_editing_turn` |
| SDTEST-3195 | « Vérifications » shows the tests of the latest turn that ran any, in order, with their own status | SDUC-595 | Green | `agent_console_view/cockpit.rs`, `sdtest_3195_checks_come_from_the_latest_testing_turn` |
| SDTEST-3196 | Reply duration reads « 2 min 06 s » / « 45 s » / « 1 h 05 min »; the Tout / Local / SSH filter admits the right targets | SDUC-595 | Green | `agent_console_view/cockpit.rs`, `sdtest_3196_turn_duration_and_target_filter` |
| SDTEST-3197 | Rendered cockpit, Light and Dark: the empty session shows the start screen, the SSH filter hides a local project and Tout restores it without changing the selection, a starting point fills the composer, Détails opens and closes the session panel | SDUC-595 | Green | `agent_console_view/interaction_tests.rs`, `sdtest_3197_cockpit_filter_details_and_starting_points`; native walkthrough in `screenshots/2026-11-17-agents-mockup/` |
| SDTEST-3198 | Title-bar tabs: selecting a conversation opens its tab, × closes it without archiving, the neighbour is selected, closing the last tab opens a new session | SDUC-596 | Green | `agent_console_view/interaction_tests.rs`, `sdtest_3198_titlebar_tabs_close_without_archiving`; native walkthrough `screenshots/2026-11-17-agents-mockup/04-titlebar-tabs.png` |
| SDTEST-3182 | Every notice level has its own icon, embedded in the binary | SDUC-589 | Green | `toast.rs`; an icon that is not embedded draws nothing |
| SDTEST-3199 | `manage_automations::tests::automation_http_contract_preserves_scope_and_schedule_fields` (core) | SDUC-599 | Green | A real loopback request pins route, bearer, selected site, pagination, cron/time zone/run count and nullable next-run handling. |
| SDTEST-3200 | `automations_view::tests::rendered_task_templates_preserve_invalid_drafts_and_clear_on_scope_change` | SDUC-599 | Green | Runtime translation lookup, complete-gallery containment/centering, real template/form clicks and text input in EN/Dark and FR/Light; invalid saves retain edits and a scope reset removes all prior private state. |
| SDTEST-3201 | `manage_automations::tests::automation_errors_preserve_reconnect_and_refuse_foreign_handoffs` (core) | SDUC-599 | Green | Real HTTP reconnect errors keep their status and a foreign signed-looking destination is refused before any browser handoff. |
| SDTEST-3202 | `agent_workflows::calendar::tests::calendar_tasks_keep_wall_time_and_revalidate_dispatch` (core) | SDUC-555, SDUC-599 | Green | Spring/autumn DST preserve 09:00 wall time, missed ticks coalesce, context changes refuse dispatch, one-shot recovery prevents replay, legacy intervals deserialize, invalid cron/time zones fail, and calendar files use a format version that older interval-only readers refuse. |
| SDTEST-3203 | `agent_console_view::workflows::scheduled_tasks::tests::native_local_tasks_reuse_session_admission_and_permission_gates` | SDUC-555, SDUC-599 | Green | Normal run-now and scheduled turns use canonical session/run identities; previews preserve activation/next-run state; permission drift and role loss block dispatch; persistence retains calendar intent. No runtime subscriber or provider process. |
| SDTEST-3204 | `automations_view::tests::rendered_task_target_choice_saves_to_the_local_scheduler` | SDUC-599 | Green | Actual target-selector and save clicks route a template to the local scheduler, preserving the chosen session/time zone; save stays inactive, activation/pause/deletion use the shared controller. The long local form scrolls to a clickable Save action at 800px height. |

The rendering itself (layout over the sky, both themes, three window sizes, the
home page against the mock-up) was checked by hand: see the walkthroughs under
SDUC-587 and SDUC-588.
