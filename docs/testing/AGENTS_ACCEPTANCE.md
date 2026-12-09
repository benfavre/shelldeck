# Agents workflow acceptance

This is the completion gate for the user's Agents experience, not a list of
features to copy wholesale. Existing ShellDeck/Automonique ownership, native SSH,
permission boundaries and local work remain authoritative.

Reference reviewed: [T3 Code](https://github.com/pingdotgg/t3code/tree/6575ce32508bd7908444241f3719aa33aaf77f90)
(snapshot 2026-10-30), particularly `docs/user/thread-sidebar.md`,
`docs/user/composer.md`, `docs/user/remote-access.md` and their implementation.
The user's supplied screenshots also define the intended compact layout,
project/session sidebar, composer, and browser beside the conversation.

## Required journeys

| Journey | Acceptance conditions | Evidence / remaining gate |
| --- | --- | --- |
| Open the app | Agents is the default; Agents is second in the full shell rail; shell toggle works in Agents mode; resizing retains navigation and composer. | Source reviewed and native fixture clicked: Agents startup, second activity after Connections (below brand), sidebar toggle, 900px resize; composer remains usable. |
| Add/open a project | Local folder picker or saved SSH connection plus remote folder browser; standard SSH folders require no helper install; successful add lands in Agents; Cancel returns without losing draft. | Native fixture clicked: Add project → local folder → Agents; canonical re-add retains one project/name and selects existing chat. SSH browsing covered by earlier onboarding work; not repeated against a live host in this pass. |
| Start another task | New conversation has explicit project, server, agent and model; existing project sessions are selectable; archived sessions do not reopen implicitly; nested checkouts do not duplicate rows. | Navigator/project-picker corrections and regression coverage in this pass. |
| Manage the list | Search matches project/server/session; collapsed groups remain manageable; active/archived state is clear; archive and restore have distinct actions; hiding an SSH list does not delete server history. | Native fixture clicked: archive → archived filter → restore retains unsent draft; pins above folders, hidden attention and current-row retention, provider-mixed SSH folders and temporary search reveal. SDTEST-2859–2861 cover exact folder scope, pin/unpin, paging, drafts and legacy collapse migration. SSH page/hide state regressions remain. No implied parity with T3 snoozing/drag ordering. |
| Discover remote work | Automonique and native SSH are clearly separate and grouped; selecting a saved SSH server loads fresh metadata; last successful fetch and failures are visible; large histories and older inventory pages remain accessible. | Paged inventory and large-file fixtures plus live read-only verification. Candidate/time/output bounds must remain explicit. |
| Reconnect and read | Exact server/provider/native ID/directory; full provider-retained history is reachable in pages; reading never runs tools; source reference survives restart; explicit revalidation restores resume authority. | SDUC-562/563 parser/storage/UI regressions and native reconnect walkthrough. Deleted/compacted server content cannot be recreated. |
| Continue after external changes | Refresh can read current server history without duplicating retained local messages; compaction recovery preserves draft and resume identity; late responses cannot switch conversations. | SDTEST-2818 and private refreshed-history/back-to-chat walkthrough. |
| Compose and choose a model | Context is visible, controls retain valid draft choices; availability/loading/error states are honest; model options come from actual provider support; failed attachment intake leaves a recoverable draft. | Composer/model/context tests in this pass; live provider catalog claims require a real provider read. |
| Send, work, stop, retry | Transcript remains ordered, no transport lifecycle spam; draft/queue survives failed admission; tool/approval activity remains usable; stopping is distinct from failure; background streams do not steal focus. | Core/UI runtime and queue tests plus controlled native fixture. A fixture is not evidence of a real provider turn. |
| Inspect the work | Files/Changes/Terminal actions are coherent; browser is a companion pane; no duplicate toolbars/errors; unavailable capabilities explain an actionable next step. SSH Claude/Codex can share the desktop browser with the same tab scope and control permissions. | Earlier inspector/browser walkthrough; SDTEST-2862–2867 cover scoped SSH forwarding, private provider configuration and grant retirement. The packaged-CEF SSH fixture checks actual snapshots, PNG screenshots, clicks, typing and refusal of read-only/out-of-scope actions. Real provider and external SSH runs remain distinct opt-in evidence. |
| Recover account/network failures | Errors are local to the failed operation; last known list/catalog is retained; refresh is meaningful; logout cancels/invalidate pending reads; no silent new chat on failed native resume. | Request identity/epoch/destination tests and error-state walkthrough. |
| Reopen after restart | Local text and drafts preserved; saved SSH choice can refresh once visible; collapse choice survives; native history reads passively; original conversation resumes only after revalidation. | Automated preference/source round-trips; private full-app restart retained selected project, unsent draft and sidebar visibility. SSH auto-refresh-on-restore is state-tested; resume revalidation remains explicit. |

## Completion rule

For each touched journey: inspect the reference behavior, identify the gap, fix
its root cause, exercise the success path and at least one relevant recovery
path, then record concrete evidence. Test counts alone do not satisfy a journey.
A reference screenshot is not proof that an interaction works. Distinguish:
**source reviewed**, **automated regression**, **native fixture clicked**, and
**live verified**. Do not mark an entire app or provider integration complete
because one layer passed. Record unverified gates before handing work back.

Run UI tests with isolated XDG directories. Private native fixtures must not
reuse the real profile or submit production changes. Preserve existing local
changes and provider histories. New user examples add regressions to the same
journey, rather than replacing this acceptance list with another one-off fix.

## Evidence recorded 2026-10-30

- **Automated regression:** 302 UI library tests passed on the final source, including
  SDTEST-2819–2822 and 2826–2829. Core remote discovery/history and preference
  checks passed; paged Python fixtures cover 451 sessions, concurrent new/updated
  files, foreign cursors, malformed input and large Jcode metadata. Core/UI strict
  all-target Clippy passed (existing patched-dependency warnings remain). Desktop
  and preview builds passed; EN/FR key and placeholder parity passed.
- **Native fixture clicked:** the real desktop binary ran with a disposable
  profile, hidden real home and isolated network against a local account stub.
  Project creation/reopen, archive/restore, project search, sidebar toggle, resize
  and app restart were exercised without sending a provider prompt. Screenshots:
  `/tmp/shelldeck-acceptance-qa/07-project-agents.png`,
  `09-reopened-project.png`, `10-archived.png`, `11-restored-search.png`,
  `12-shell-toggle-narrow.png`, `17-final-sidebar.png`, `18-help-narrow.png`.
  Setup/sign-in instructions now expand on demand; unassigned chats have their
  own collapsible group. The provider-free preview also clicked inventory
  continuation (Claude count 1 → 2), native reconnect, retained history paging
  (97–160 → 33–96 of 160) and Hide server while preserving the imported chat.
  Evidence: `/tmp/shelldeck-acceptance-preview/02-older-inventory.png`,
  `04-history.png`, `05-older-history-hidden-server.png`. Preview typography
  lacks the full app's loaded fonts; use the full-binary captures for visual QA.
- **Live verified, read-only:** the actual SSH native inventory returned 5,261
  unique conversations across 15 pages, zero duplicates and zero omission
  warnings. The 57,846,771-byte Jcode conversation appeared on page 13. This
  replaces the previous scan's 200-per-provider terminal cap and 8 MiB Jcode
  omission. Paging still enforces documented filesystem/time/output bounds and
  reports real omissions. No provider was launched or history modified.

### Explicit remaining gates

This pass does not certify every app feature or platform. Live generation, tool
approval, cancellation and reconnect-send must be exercised per supported
provider before a provider-wide release claim. The model catalog is discovered
for local Codex; other contexts retain Automatic/custom model entry and must not
claim inferred reasoning support. Live Automonique runtime control and Chromium
agent interaction were not re-executed in this pass. Windows/macOS packaging and
Linux desktop portals require their own native checks. The preceding browser and
transcript audits retain their separately recorded evidence.

## T3-first follow-up

[T3_CODE_REVIEW_2026-10-30.md](T3_CODE_REVIEW_2026-10-30.md) records the reference
source and actual release walkthrough, the remaining gaps, and the deliberate
exceptions (ordinary SSH, full retained native history, conservative permissions).
The first follow-up implements stable navigation order, attention-aware collapsed
groups and explicit imported-conversation context transitions. Do not mistake
that slice for complete parity with the reference.

### Second T3 parity pass

- Completed tool activity and plans now fold inline without dropping trace
  payloads or hiding pending work, failures or recovery controls. Inspector
  navigation reveals its exact trace rather than scrolling to the chat end.
- Sidebar actions support rename, pin, duplicate, copy/export and archive with
  Undo. Native clicks verified both menu entry points, rename with Enter and
  archive/Undo. Background actions preserve the selected conversation's draft.
- Draft bundles retain context, effort, attachments and paused follow-ups across
  restart. Restored images require verification and restored follow-ups never
  execute automatically. Automated regressions cover these recovery contracts.
- Validation: 24 core session/storage tests and 311 UI library tests passed;
  final presentation fixes passed strict all-target core/UI Clippy and desktop
  and preview builds. EN/FR key/placeholder parity and whitespace checks passed.
  Native dark/light and 900-pixel-wide renders caught and resolved message action
  clipping and an invisible tooltip blocking the first row's ellipsis menu.
  Final capture: `/tmp/shelldeck-parity-render/verified-draft-menu.png`.

No live provider prompt was submitted for this pass. The remaining gates above
still apply; the T3 review tracks remaining parity work. The real running app
was left untouched while the isolated preview was tested.

### Encoded transcript follow-up — 2026-10-30

- **Source reviewed:** the pinned T3 `TimelineWorkEntryRow.tsx` initializes tool
  disclosure collapsed and presents plain output in monospace. Native retained
  history now follows that presentation while keeping the conversation as its
  sole vertical scroll owner. Long base64/hex runs fold behind a size notice in
  both native history and locally retained messages/trace output. Reveal/hide and
  copy-original controls operate on presentation/original text respectively;
  snapshot hashes, stored entries and export text are unchanged.
- **Automated regression:** all 313 isolated-profile UI tests passed, including
  SDTEST-2842/2843. All five native-history Python fixtures passed. UI compilation,
  strict all-target UI Clippy, preview build, FR/EN key/placeholder parity and
  whitespace checks passed.
- **Native fixture clicked:** `SHELLDECK_PREVIEW_BLOBS=1` reproduces an encoded
  image diff and an inline data URI without a provider. On the desktop with a
  disposable XDG profile, hidden real home and disabled network, verified initial
  tool collapse, expanded literal output with the data folded, explicit original
  reveal, hide again, and a usable composer at 900×700 in Dark and Solarized Light.
  Captures: `/tmp/shelldeck-transcript-qa/04-history.png`, `05-tool-folded.png`,
  `06-original-visible.png`, `07-rehidden.png`, `08-narrow.png`, and
  `11-light-tool.png`. Xvfb's black rendering could not validate this fixture;
  the final captures use the desktop display and the same isolated test profile.
  Clipboard copying was source-reviewed; the native walkthrough exercised the
  reveal/hide controls. No live SSH history or provider turn was exercised here.

### T3-inspired test-suite increment — 2026-10-30

The test-source comparison at upstream `9b1d351` is recorded in
`T3_CODE_REVIEW_2026-10-30.md` (§ Test-suite follow-up). SDTEST-2844–2847 add
production-handler scenarios with a private clipboard, source/page replacement,
1,000-event tool replays for all four provider choices, durable failure ordering,
and a wrapping/streaming/Unicode corpus. The corpus reproduced a short wrapped
base64 tail leaking into display; the final rule includes that tail without
consuming the readable prose after the block. Stale copy/reveal callbacks now
resolve their exact retained source before changing presentation or clipboard.

All 317 isolated-profile UI tests, all three Python discovery/history suites,
strict all-target UI Clippy and the preview build passed locally. CI now has an
independent `agent-history` job for those reader suites; no remote CI run is
claimed. Handler tests execute the same methods bound by the controls, without
rendering GPUI or writing the desktop clipboard. The subsequent rendered
interaction increment below covers actual control dispatch and layout. The prior
native screenshots retain their narrower manual-fixture meaning.

The rebuilt native preview also rechecked the updated source-bound reveal/hide
callbacks on the desktop at 900×700 with a disposable profile, hidden real home
and disabled network. The inline native attachment revealed its complete text,
hid it again, and kept the composer accessible. Evidence:
`/tmp/shelldeck-t3-native-qa/03-reveal.png` and `04-hide.png`. Exact clipboard
content and stale-action rejection were exercised through the private test
clipboard by SDTEST-2844/2845; the desktop clipboard was not used.


### Rendered interaction suite — 2026-10-30

SDTEST-1713 and SDTEST-2848–2854 use one shared GPUI harness around the production
cockpit. The suite dispatches actual clicks, keyboard input, Enter and wheel
events, checks emitted requests and drafts, and measures rendered bounds. The
reveal/copy matrix covers local and native transcripts at 1280×900, 900×700 and
620×560 in Dark and Solarized Light. Other journeys cover conversation focus,
streaming while reading older content, Jump to latest, footer retry and paging,
once-only queued admission, durable draft reload and pending question/approval
responses. Clipboard tests use GPUI's private clipboard.

The tests reproduced and drove fixes for Send/Stop sizing (both now 28 px),
new/restored composer focus, footer Retry visibility during loading/error layout
changes, and duplicate approval decisions. Approval controls remain disabled
until the exact interaction resolves or its transport rejects the submission;
uncorrelated failures cannot release a pending decision. Restart tests use their
own durable stores and never execute a restored draft.

This layer exercises real layout and input dispatch on GPUI's test platform.
Native GPU paint evidence and real provider runs remain separate: the suite does
not claim to test external processes or the broader split-pane/restart journey
SDTEST-2480/2482. CI runs it by default with serialized tests and disposable XDG
roots, alongside the independent Python reader suites.

Validation: `cargo test --workspace --locked --offline -- --test-threads=1`
passed 1,130 tests (325 UI); nine existing live/doc tests were ignored. All
three Python reader/discovery suites passed. Strict workspace all-target Clippy,
formatting, translation key/placeholder parity and whitespace checks passed.
The native preview was exercised on the real desktop with a disposable profile,
hidden real home and disabled network. Tool expansion, original reveal/hide and
fixed composer containment were checked at 900×700 and 620×560 in Dark, plus
folded tool/attachment rendering in Solarized Light at both sizes. Evidence:
`/tmp/shelldeck-rendered-suite-qa/02-folded.png`, `03-tool-expanded.png`,
`04-raw.png`, `05-narrow.png`, `06-light.png`, `07-light-narrow.png`.
The desktop clipboard and real providers were not used. These screenshots show
native GPU paint; SDTEST-2848–2854 separately verify layout and event behavior.


### Release follow-up — current-chat focus and missing SSH recovery

SDTEST-2855 reproduced typing staying in navigator search after selecting the
already-open chat. Selection now requests surface focus even when its session ID
is unchanged, without resetting unsent context choices. SDTEST-2738 uses the
rendered project/reconnect pickers, actual search input and commit controls
across EN/FR, Dark/Solarized Light and 900×700/620×560. Missing targets block
click/Enter execution while preserving editable multiline drafts; chat switching
retains separate local/remote drafts; no-match searches recover; explicit repair
admits exactly one request for the selected server and original remote folder.
The harness records the admitted request without running SSH or a provider.
Its locale is restored on drop, including after a failed assertion.

The follow-up workspace sweep passed 1,132 tests, including 327 UI tests; the
same nine existing live/doc tests remain ignored. Strict workspace all-target
Clippy passed. The French Solarized Light preview at 900×700 showed the retained
remote draft, disabled Send, both project and Reconnect SSH controls, and exact
folder `/srv/customer project` (`/tmp/shelldeck-release-qa/02-missing-selected.png`).
This walkthrough also exposed an overflowing older-conversations sidebar label;
its visible text is now shorter in both languages, with the full action in a
tooltip. The preview supports `SHELLDECK_PREVIEW_MISSING_SSH=1` and
`SHELLDECK_PREVIEW_FR=1` for repeating this case without SSH/provider access.

### Screenshot follow-up — native titles and cropped command cards

SDTEST-2856 reproduced `agent session name is too long` with the screenshot's
240-byte French title before the correction. Discovery accepts longer titles
than local session names. Native import now bounds only the display label to
160 bytes with a UTF-8-safe ellipsis; manual naming and control-character checks
remain strict. The matrix covers all four provider variants, multibyte and
boundary-length titles, saved transcript/rename preservation, exact resume
authority and distinct conversations sharing a display prefix. SDTEST-2857
clicks the production reconnect button for all three native formats at 900×700
and 620×560, loads a validated history page, reuses the same chat and preserves
both local and native drafts without emitting Run.

Technical trace cards, expanded completed-work groups, transcript bodies and
run details now explicitly retain their natural height. A command icon cannot
shrink, and wrapped titles have an explicit full-width header and line height.
SDTEST-2858 covers Dark/Solarized Light at 900×700, 620×560 and 900×400 with and
without multiline Unicode output. It checks complete child bounds, separation
from the preparing indicator and run details, real wheel reachability and a
fixed composer with completed work collapsed/expanded. The initial Linux
fixture and simple headless geometry did not reproduce the exact compressed
Windows card from the user screenshot; this is layout hardening with regression
coverage, not a claim of a Windows GPU reproduction.

The wheel harness waits for GPUI's 70 ms smooth-scroll animation, which uses
`std::time::Instant` rather than the test dispatcher clock. Checking geometry
before that animation settled caused an intermittent offscreen-click failure;
the harness now moves the pointer and waits 80 ms before measuring. No assertion
was widened and no production scrolling code was changed.

Native Linux GPU walkthroughs used fresh isolated XDG profiles, a masked real
home and disabled networking. The synthetic browser traces did not execute a
browser, SSH command or provider. Dark at 900×700 shows the complete warning,
preparation indicator and run details (`/tmp/shelldeck-chat-qa/03-warning-dark.png`);
900×400 keeps the complete warning reachable by wheel while the composer stays
fixed (`06-short-scrolled-dark.png`). Solarized Light at 620×560 covers both
collapsed and expanded completed work
(`/tmp/shelldeck-chat-light-qa/03-warning-light.png`, `04-expanded-light.png`).
The full-title native preview reconnects into retained history at 1280×900
(`/tmp/shelldeck-long-title-qa/02-preview.png`, `03-reconnected.png`). Repeat with
`SHELLDECK_PREVIEW_CROPPED_TRACE=1` or
`SHELLDECK_PREVIEW_SSH=1 SHELLDECK_PREVIEW_LONG_TITLE=1`; add
`SHELLDECK_PREVIEW_FR=1` and optionally `SHELLDECK_PREVIEW_LIGHT=1`.

Final isolated offline workspace sweep: 1,135 tests passed, including 510 core
and 329 UI tests; the same nine existing live/doc tests remain ignored. Strict
workspace all-target Clippy, formatting and whitespace checks passed. Logs:
`/tmp/shelldeck-chat-final-tests.log`, `/tmp/shelldeck-chat-final-clippy.log`.

### Sidebar grouping follow-up — 2026-10-31

Source review of T3 Code's optional project-folder sidebar at `cb9629e` is in
`T3_CODE_REVIEW_2026-10-30.md`. ShellDeck now keeps active pins above catalog
projects, uses exact execution target/workdir folders for uncatalogued chats,
and groups native SSH discovery by server/folder across providers. Catalog
ownership still uses the most specific matching checkout. Group membership
never depends on display names, provider binaries or hashed preference keys.
Collapsed groups retain the current chat/native preview; their badges and
attention describe the other hidden rows. Native server actions are compact
icon controls, and each native folder owns its own visible-row limit.

SDTEST-2859 covers exact target/path scope, identical server/folder labels,
cross-provider grouping, pin/catalog exclusion and stable ordering during
streaming. SDTEST-2860 dispatches real pin/unpin, collapse, search and navigation
controls in EN/Dark and FR/Solarized Light at 900×700 and 620×560. It flushes
separate drafts to the real isolated store and restores a legacy closed catch-all
into closed folder groups without losing the selected chat. SDTEST-2861 clicks
mixed-provider discovery folders, independently grows two folders, retains the
current preview when its folder/server closes, and searches across server/title
terms without mutating saved collapse. All callbacks are fixture-only; neither
Run nor native reconnect execution is admitted by these grouping scenarios.
Existing SDTEST-2744 additionally persists the bounded folder/server/pin keys.

Native Linux GPU walkthrough used fresh XDG profiles, a masked home, no network,
providers or desktop clipboard. The old layout is captured at
`/tmp/shelldeck-sidebar-before/01-sidebar.png`. Dark 1280×900 evidence:
`/tmp/shelldeck-sidebar-qa/01-grouped.png` (pins, catalog and uncatalogued folders),
`02-hidden-attention.png` (closed project with hidden approval),
`03-current-in-closed-project.png` (current chat retained),
`05-native-folder-closed.png` (selected native preview retained), and
`06-search-reveals.png` / `07-cleared-search.png` (temporary reveal and restored
collapse). Solarized Light 620×560 evidence:
`/tmp/shelldeck-sidebar-light-qa/02-narrow-sidebar.png` and
`03-narrow-native-folders.png`; the overlay scrolls independently and the
underlying composer keeps its width. The standalone fixture uses its existing
Ctrl+Shift+B session toggle. Repeat with
`SHELLDECK_PREVIEW_SSH=1 SHELLDECK_PREVIEW_GROUPS=1`; add
`SHELLDECK_PREVIEW_ATTENTION=1`, `SHELLDECK_PREVIEW_FR=1` or
`SHELLDECK_PREVIEW_LIGHT=1` as needed. This is native ShellDeck fixture evidence,
not a new T3 runtime or live-provider walkthrough.

Validation: the isolated offline workspace sweep passed 1,138 tests, including
332 UI tests, with the same nine existing live/doc ignores. The final focused
folder run passed all ten selected scenarios after the migration, source-selection
and visible-count refinements. Strict workspace all-target Clippy and formatting
passed. Logs: `/tmp/shelldeck-sidebar-final-tests.log`,
`/tmp/shelldeck-sidebar-reviewed-tests.log`, `/tmp/shelldeck-sidebar-final-lint.log`.

### Tree gutter follow-up — 2026-10-31

Catalog, pinned, uncatalogued and native SSH folder children share one decorative
guide wrapper. A one-pixel themed border aligns below the parent chevron; child
rows have six pixels of padding before their existing chrome. Nested worktrees
add a second guide level. A closed empty group has no visible rail, while a
retained current conversation keeps its guide. Headers use matching chevron
insets. Conversation controls and their event routing remain the existing ones.

The ten focused folder scenarios passed. SDTEST-2860 additionally measures guide
alignment and child containment in wide/narrow Dark and Solarized Light layouts;
the light fixture uses a labelled checkout to exercise nested guides. This
expanded scenario and strict UI all-target Clippy passed afterward. Logs:
`/tmp/shelldeck-tree-gutter-tests.log`, `/tmp/shelldeck-tree-gutter-nested.log`,
`/tmp/shelldeck-tree-gutter-final-clippy.log`.

Native Linux GPU evidence: `/tmp/shelldeck-tree-gutter-qa/01-dark.png`,
`02-collapsed-current.png`, `03-empty-closed.png`, and
`/tmp/shelldeck-tree-gutter-light-qa/01-light.png`, `02-narrow.png`,
`03-narrow-ssh.png`. The isolated fixtures used no providers, network or desktop
clipboard. The production app was rebuilt separately; the user's running
instance was left open.

### Remote agents sharing the desktop browser — 2026-10-31

**Source review:** Workspace attaches browser access after normal run admission,
using the exact run UUID, saved connection UUID and execution context. Local MCP
launch options remain local-only. Remote Claude Code and Codex receive a separate
scoped descriptor. The ordinary SSH connection (including ProxyJump) requests a
server-allocated loopback reverse forward. A fixed Python launcher receives all
private arguments and the capability on SSH stdin, writes a mode-0700 temporary
directory with mode-0600 files, and supplies ephemeral MCP options to the provider.
No local executable path, capability in argv, project MCP mutation or persistent
remote install is used. A bounded cleanup guard releases forwarding on future
drop as well as completion, Stop and browser-grant retirement.

Provider scope matches available private launch configuration. Jcode's current
CLI/configuration was reviewed at
[`33e27ca4790684179512854d013c78048f5a1ae6`](https://github.com/1jehuang/jcode/tree/33e27ca4790684179512854d013c78048f5a1ae6)
(`src/cli/args.rs` and `crates/jcode-base/src/mcp`): it reads global/project MCP files and has no
per-run override suitable for this bridge. Jcode and DeepSeek remain unsupported;
Automonique keeps its existing local ACP transport. The browser uses desktop
network semantics; remote loopback web services require an explicit port forward.

**Deterministic fixture coverage:** SDTEST-2862 uses actual encrypted SSH channels
and loopback TCP bytes, checks the exact listener/origin, rejects other ports and
non-loopback peers, and revokes active streams without stopping the provider.
SDTEST-2863 refuses stale run/server identities, invalid endpoints, unsupported
providers, expired grants, denied forwarding and cancelled setup before exec.
SDTEST-2864 streams 512 KiB of private input alongside output, retains exit status
after EOF, and checks Stop/drop while a zero SSH receive window blocks stdin.
SDTEST-2865 executes the production Python launcher/proxy against harmless
Claude/Codex stand-ins, including resume arguments, Unicode temporary paths,
notification framing, exact stdin, unchanged project configuration, normal and
failed exit, TERM/HUP cleanup and input bounds. SDTEST-2866 exercises the production
UI attachment path and actual Stop/close/logout handlers with a draining helper;
local Claude keeps its private-file lifetime and unsupported providers get no
capability.

**Native runtime evidence:** SDTEST-2867 ran with the staged 0.14.1 CEF runtime,
a disposable browser profile and a loopback HTML fixture. Both fake providers
start the production Python adapter using the payload received through SSH.
Every MCP byte crosses forwarded-tcpip channels. Observation lists only the
allowed tab, reads actual accessibility content and captures a PNG. Control
clicks/types into Chromium, checked through trusted fixture DOM inspection.
Read-only mutation and a foreign tab are rejected. Completion removes private
files and cancels the exact listener. This native gate is wired into Linux/macOS
browser CI; normal tests compile the transport on Windows too.

No real model/provider, saved SSH server, provider credentials, desktop profile
or clipboard was used. These are fixture and native-runtime results, not a live
remote-provider walkthrough. The user's running app is retained; the rebuilt
binary will apply on its next restart.

Validation: the isolated offline workspace sweep passed **1,142 runnable tests**,
including 333 UI tests and 72 SSH tests. Ten tests remain explicitly ignored: the
previous nine live/doc gates plus the new packaged-CEF SSH gate, which passed
separately. The standalone Python suite passed its three scenario groups. Strict
workspace all-target Clippy passed with only existing patched-dependency warnings.
Logs: `/tmp/shelldeck-remote-browser-workspace-final.log`,
`/tmp/shelldeck-remote-browser-focused-reviewed.log`,
`/tmp/shelldeck-remote-browser-python-final.log`,
`/tmp/shelldeck-remote-browser-native-reviewed.log`,
`/tmp/shelldeck-remote-browser-clippy.log`.

### Operation layout and large-conversation performance — 2026-10-31

Completed work now puts a bounded single-line command preview beneath its
summary. Expanded groups expose a themed floating collapse button when their
header has left the viewport; it returns to that exact summary without changing
the draft or following a stream. Running operations have explicit status and a
small opacity pulse confined to the dot. Text stays opaque, and no operation
frames are requested for offscreen/completed/cancelled/reduced-motion indicators.
The preparation caption stays stable instead of leasing a recurring text timer.
Unfinished operations show Cancelled after their owning turn is stopped, or an
unknown result if it ends without a final tool event; reported success/failure
and retained source details are preserved. SDTEST-2870 checks the rendered
post-Stop caption in addition to stopped motion.

The render-path review removed full-history presentation clones, empty-query
message scans in the navigator, and full message copies in action callbacks.
Large local conversations, expanded operation children and native pages share
GPUI's variable-height virtual list, with 160px overdraw and positive estimates
until measured. Descriptors store identities/indices, while visible rows borrow
the canonical source. Source retention limits and persisted payloads are unchanged.
Independent header/footer changes preserve intervening measured row sizes.

SDTEST-2868–2874 cover actual multiline preview/expansion, two themes, narrow
layouts and larger fonts, visible/reduced/finished motion, floating collapse,
240-operation expansion without jumping, same-length text snapshots, exact
copy/reveal, surviving anchors after retention pruning, background-session
updates, draft switching, resize, paging and fresh-history/back source recovery.
The isolated offline workspace sweep passed **1,149 top-level tests**, including
340 UI tests; the same ten explicit live/doc gates remain ignored. The core
single-instance tests also execute two nested subprocess probes. Strict workspace
all-target Clippy, formatting and whitespace checks passed (the fork retains
CRLF; whitespace verification uses `core.whitespace=cr-at-eol`).

**Measurement correction:** the native cadence figures below came from a preview
that enabled GPUI test-support and enumerated the OS font catalogue per root
render. They are retained as historical fixture observations, not production FPS.
The corrected production fixture and follow-up are documented in
[AGENTS_PERFORMANCE.md](AGENTS_PERFORMANCE.md). The headless render-work counts
remain useful as test-platform measurements.

The 80-exchange rendered fixture at 900×700 fell from **320 transcript body
renders / 1.469 s** to **3 renders / about 29 ms** for the two-frame harness redraw.
Steady redraw median was about 26 ms. These are test-platform layout measurements,
not GPU FPS. Native Linux debug/Xwayland cadence measured 179 intervals with real
wheel input in each fixture: large conversation p50 **49.93 ms**, p95 **50.18 ms**;
short control p50 **49.93 ms**, p95 **50.26 ms**. This setup shows a shared roughly
20-FPS cadence ceiling and no additional measured large-history penalty after
virtualization; it does not establish release-build or Windows/macOS 60 FPS.
Individual large message bodies remain atomic rows and are still laid out in full
when visible. Workspace render/menu review confirmed that only the active surface is attached,
Agents presentation skips the contextual sidebar refresh, and the menu consumes
small metadata values rather than transcripts. Support already uses native list
state; the terminal's channel-driven/coalesced grid repaint and `shape_line` hot
path were left intact. This benchmark renders the full Agents fixture window,
including its navigator and composer; it does not profile authenticated Workspace
chrome, other modes, or live provider/terminal workloads.

Native GPU walkthroughs used fresh XDG profiles, a masked real home and disabled
network. Actual Send invokes a synthetic event adapter, with no provider, SSH
host or desktop clipboard. Dark 1280×900: operation status, multiline disclosure,
floating collapse and return to summary; Dark 620×560: fixed accessible composer.
French Solarized Light 620×560: the same running, expanded and collapsed controls.
Evidence: `/tmp/shelldeck-operation-native.OPbj72/02-running.png`,
`04-scrolled-floating.png`, `05-collapsed.png`, `06-narrow.png`, and
`/tmp/shelldeck-operation-light.QWegfM/02-running-light.png`,
`03-floating-light.png`, `04-collapse-light.png`. The repeatable fixture flags are
`SHELLDECK_PREVIEW_ACTIVITY=1`, `SHELLDECK_PREVIEW_PERF=1` and
`SHELLDECK_PREVIEW_PROFILE=1`; profile mode needs external native wheel input for
scroll cadence. Large/short benchmark root paths are recorded in
`/tmp/shelldeck-operation-perf-root` and `/tmp/shelldeck-operation-perf-short-root`.

Logs: `/tmp/shelldeck-operations-workspace-reviewed.log`,
`/tmp/shelldeck-operations-focus-final.log`,
`/tmp/shelldeck-operations-clippy-release.log`. The final caption follow-up passed
`/tmp/shelldeck-operations-status-final-test.log` and strict all-target Clippy in
`/tmp/shelldeck-operations-status-reviewed-clippy.log`. This is controlled ShellDeck
fixture evidence, not a live model or remote-server performance claim.


### Project renaming — 2026-11-09

The catalog project's kebab menu now opens the shared Dialog with its current
name and focused text field. Save/Enter trims surrounding whitespace and changes
only the catalog display name. Cancel, Escape from the focused input, close and
backdrop dismissal preserve the original name. Failed saves retain the typed
name and show the error so the user can retry.

SDTEST-2928 saves and reloads a Unicode project name with local/SSH checkouts and
a retained workspace, rejects blank/missing-project changes, and checks stable
IDs, paths and workspace ownership. SDTEST-2728 also verifies failed rename
persistence rolls back both the name and revision. SDTEST-2929 dispatches the
production menu, input, Enter, Save, Cancel and Escape in EN/Dark at 1000×720
and FR/Solarized Light at 620×560; it covers blank validation, failed-write retry,
selection and draft retention without admitting a provider run.

The native Linux production preview verified menu discovery, autofocus, full-width
input and right-aligned actions, visible blank-name validation, and Escape
returning focus to the composer in Dark at 1100×900. French/Solarized Light at
620×900 also verified the same modal over the narrow navigator overlay. It used a disposable XDG profile, a masked home,
a private Xvfb/compositor and disabled networking. Native preview interaction is
fixture coverage; catalog save/reload and failed-write recovery are covered by
the automated workflows above. No real provider or saved SSH server was used.

Validation: all 368 UI library tests passed in an isolated XDG profile; the
focused core rename persistence test, strict UI library Clippy, production
preview build, formatting and whitespace checks passed. This is local source
validation, not a published release or an installed-app update.

### Sidebar project removal with retained workspaces — 2026-11-09

The existing project menu and confirmation now remove a sidebar entry even when
it owns saved workspaces. Removal persists a catalog display flag rather than
deleting checkout/workspace records or touching local/SSH files and retained
runtime surfaces. The existing Agents completion path archives conversations
under their exact checkout and machine. Explicit re-add restores the same saved
project; removal and restoration both roll back on a failed catalog write.
Running conversations still block at dispatch, and unsettled workspace creation
returns a specific wait/cancel explanation. Completed creation no longer blocks.

SDTEST-2930 covers the persisted flag, old profiles without that field, reload,
restoration and active/archived workspace ownership. SDTEST-2931 exercises the
actual Hub removal, sidebar projection, live/completed creation, failed removal
and restoration writes, reload and re-add of the same SSH checkout. SDTEST-2923
continues to exercise rendered menu/confirmation/cancel/retry controls, exact
nested/remote session ownership, files and drafts in English/Dark and French/Light.

Validation: 537 core library tests passed (7 pre-existing opt-in tests ignored); all 369 UI library tests passed in a fresh isolated XDG profile. The Hub regression completes startup recovery and advances the real creation reducer before exercising the completed-workspace path. Formatting, whitespace and French/English locale-key parity passed. The optimized Linux native preview was checked at 1100×900 on a private Xvfb/Mutter display with a disposable XDG profile, masked home and disabled network. Actual menu clicks verified confirmation, Cancel preserving the project/draft, confirmed removal, and opening the archived conversation with its original unsent draft. Evidence: `/tmp/shelldeck-project-removal-native.563wa5_x/04-confirmation.png`, `05-cancelled.png`, `07-removed.png`, `09-archived.png`, and `10-archived-draft.png`. The preview acknowledges catalog removal through its fixture adapter; durable Hub mutation and failure recovery are verified by SDTEST-2931. No live provider or saved SSH host was used.

### Idle collapse and hover disclosures — 2026-11-10

The current sidebar supersedes the earlier retained-idle-row and tree-guide
walkthrough above. Collapsed groups hide idle selected conversations and native
history previews; only a selected conversation with an active run remains
visible. Completion hides that row again. Hidden totals include idle selections.
Disclosures reveal chevrons on header hover or keyboard focus without moving
labels. SDTEST-2935 checks project and uncatalogued-folder idle/live/completed
transitions, search overrides, selection and draft preservation offline. Current
native pixel painting has not been verified in this session.

2026-11-10 icon/alignment follow-up: headers retain folder/globe/server/cloud icons at rest and exchange them for chevrons on hover or keyboard focus in one fixed slot. Top-level SSH and Automonique labels align with project labels; SDTEST-2936 checks exact rendered alignment and stationary hover geometry in dark/light themes, desktop/narrow windows and normal/large fonts. Native painting remains unverified in this session.

### Shared floating Assistant — 2026-11-10

The floating Chat now hosts the same retained Agents entity and Workspace
runtime, with the original providers, models, access, conversations and drafts.
Main Agents and retained workspace panes relinquish their presentation host
while the companion owns it; Continue here hands it back. Regular users retain
the existing contextual helper and never gain Dev access. Legacy assistant
messages remain readable through Archive; Clippy/workflow tools keep their
existing opt-ins. Primary Assistant and palette entry points are available to
authorized Agents users independently of the legacy helper backend setting.
Pointer motion no longer calls window.refresh on every move: only resize-edge
transitions notify the container, and the expensive child stays cached.
SDTEST-2937–2940 exercise production controls and fake-run stream routing offline;
no live provider was invoked. Native GPU painting and live provider handoff have
not been verified in this session.


### Local CLI discovery and provider marks — 2026-11-10

- **Source reviewed:** saved-server Python discovery remains remote-only; desktop discovery/history uses bounded Rust filesystem readers and the existing native preview/history/reconnect controls. Local source identity is explicit and old saved SSH UUID references retain their wire format. Rows/tabs show Claude Code/OpenAI marks (other agents use existing semantic icons), independently of status and unread indicators.
- **Automated regression:** SDTEST-2950–2953 cover >200-session inventory pages, configured-root cursor isolation, malformed/subagent omission, saved Codex thread titles, canonical/event duplicate suppression, immutable-prefix paging, native local ID/read-only preparation and loss of resume authority after serialization. The large-record fixture includes a >3 MiB saved image, UTF-8 chunk joining and duplicate-source rejection. The Dark/light rendered journey clicks local discovery, preview and reconnect, checks provider-mark geometry and retained drafts, then exercises failed refresh and Hide/late-response recovery. The prior no-icon sidebar assertion now pins the requested mark/title spacing while retaining its hover/collapse checks.
- **Live verified, read-only:** `local_agent_sessions_probe --history` found 120 desktop conversations (48 Claude Code, 72 Codex), no warnings, in 325 ms. It read passive latest pages from Claude (1,676 retained entries, 64-entry page, 2,744 ms) and Codex (322 entries, 64-entry page, 244 ms). The probe prints only counts/timing; no provider was launched and no native history was modified.
- **Native startup smoke:** the provider-free native fixture ran at 900×700 in French/Solarized Light with `SHELLDECK_PREVIEW_LOCAL=1` and disposable XDG roots, exiting normally. This confirms native startup, not pixel appearance or a manual click walkthrough. Native pixel review, Windows/macOS runtime checks and a live provider resume/send remain separate gates.

The user's native screenshot confirmed local discovery and provider marks rendering, then identified extra title indentation. The follow-up moves sidebar marks into the existing tree gutter: retained labels keep their exact previous left edge, native Button labels retain their original padding, and the mark remains clickable. The rendered sidebar-spacing and local-discovery journeys now assert these positions and icon-click routing.

## Evidence recorded 2026-11-10 — Projects sidebar resizing

- **Automated regression:** all 385 UI library tests passed with disposable XDG
  roots. SDTEST-2953 dispatches actual handle input at 16/20px rem sizes in
  desktop/narrow layouts and Dark/Solarized Light, checks outside release,
  serialized width/draft retention, minimum width and double-click reset.
- **Native fixture clicked:** production `agent-console-preview`, native X11
  on the GNOME compositor, disposable profiles, no provider execution. Both
  themes passed 280 → 440px dragging, release below the window, saved width,
  double-click reset to 280px and the 480px upper bound. Draft text stayed
  unchanged and the composer remained contained. Screenshots and JSON receipts:
  `/tmp/shelldeck-sidebar-resize-native-73z7uq9o` (Dark) and
  `/tmp/shelldeck-sidebar-resize-native-t37e0b_l` (Solarized Light).
- **Build:** locked production release build passed for `shelldeck` and
  `agent-console-preview`. The installed build retains the release update
  verification key. No live provider, SSH, Google account or browser-password
  integration is claimed by these checks.

## Evidence recorded 2026-11-10 — full Chrome preview and provider highlights

- **Native Chrome fixture:** `scripts/test-chrome-wrapper.py --native --save-at
  844 375` passed against installed Google Chrome 152 using disposable profiles,
  dummy credentials and a loopback HTTP server. Verified Unicode input, one
  submission, native Save, saved-password autofill after restart, retained
  cookies, tab/copy shortcuts, profile exclusion, resize and idle frame retention.
  Artifacts: `/tmp/shelldeck-chrome-acceptance-8lbioxtr`. A separate native-input
  pass checked exact uppercase ASCII and shifted punctuation.
- **Native GPUI fixture clicked:** production `agent-console-preview` with
  `SHELLDECK_PREVIEW_CHROME=1`, disposable XDG roots, real pointer and keyboard
  events on GNOME/X11. The complete Chrome UI appeared inside the GPUI viewport;
  the fixture received the exact username/password once, and Chrome's own Save
  password prompt appeared inside the same pane. Artifacts:
  `/tmp/shelldeck-chrome-ui-native-26trr_rq`.
- **Scope:** no Google account was signed in. Actual Google password sync needs
  the user's sign-in to the app-owned profile. The preview is Linux/manual
  browsing; agent grants and screenshot attachment remain disabled for it.
- Provider highlights now include the entire icon and retain title alignment.
  SDTEST-2934/2952 cover containment plus the existing menu/reconnect/draft flows.
- **Native highlight review:** selected retained rows and hovered discovered
  rows include the full provider glyph in Dark and Solarized Light. Artifacts:
  `/tmp/shelldeck-sidebar-resize-native-xsf4cnt5` and
  `/tmp/shelldeck-sidebar-resize-native-l8on08km` (`02-provider-hover.png`).
- **Regression/build:** the full UI sweep passed 384 tests and exposed one
  obsolete tree-guide assertion that excluded the provider gutter. The corrected
  assertion checks title/action placement; its targeted rerun passed, as did
  SDTEST-2934, 2952, 2953 and 2866 on the final test binary. Both locked release
  binaries built successfully. The application contains the update verification
  key. No Windows/macOS native Chrome wrapper is claimed; those platforms retain
  CEF, with compilation left to the existing CI matrix.

### Scheduled tasks in Automations

The native task surface offers Manage or this computer per new task. Local
tasks reuse the existing AgentSessionCollection and AgentWorkflowsUi controller.
SDTEST-3203 checks the successful run-now/scheduled path with run UUID routing,
then blocks dispatch after context/permission drift and role loss. SDTEST-3204
clicks the actual execution target and Save controls, scrolls a short local form
to its footer, and exercises inactive-save/activate/pause/delete. Deleting a task
retains agent history. No live runtime subscriber or provider was used. Core
SDTEST-3202 covers DST, coalescing, one-shot restart recovery and legacy interval
compatibility.

Calendar persistence uses envelope version 2 only when calendar tasks exist.
Interval-only files retain version 1 compatibility. SDTEST-3202 verifies the
version boundary, refuses calendar intent disguised as a legacy file, and
round-trips legacy interval data. Older binaries therefore reject the newer
file rather than executing calendar tasks at the fallback minute interval.
