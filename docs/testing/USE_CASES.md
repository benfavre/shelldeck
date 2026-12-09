# ShellDeck — Use Cases (SDUC catalogue)

> Every externally-observable behaviour ShellDeck ships has an
> `SDUC-NNN` ID here. IDs are **sticky**: once allocated, never
> re-used. See [`.agents/testing.md`](../../.agents/testing.md) for
> the rules that govern this file and how it maps to `SDTEST-NNN`
> entries in the per-crate inventories.

Legend (in the per-crate SDTEST tables, not here):
- **Green** — covered by an existing passing test.
- **Yellow** — partially covered / weak assertion / needs adaptation.
- **Red** — not covered; test to write. **P0** blocks release,
  **P1** current cycle, **P2** nice to have.
- **Retired** — behaviour removed on purpose (kept for ID stability).

---

## 1. Local terminal

`crates/shelldeck-terminal/`

### SDUC-001 — Grid stores and advances printable text

Writing printable bytes into the parser produces glyphs in the grid at
the expected cell, advances the cursor left-to-right, and wraps at the
right edge when auto-wrap is on. Combining characters attach to the
previous cell; wide characters occupy two cells.
At the right margin, a combining character attaches to the last written
glyph without resolving the pending wrap; the next spacing character wraps.

### SDUC-002 — Control chars behave per VT100

`\r` returns the cursor to column 0. `\n` moves down one row (and
scrolls at the bottom, accumulating scrollback). `\b` moves the cursor
back but never wraps past column 0. `\t` advances to the next
eight-column tab stop.

### SDUC-003 — SGR attributes render styled text

The parser recognises the full SGR family: single attribute, multiple
attributes in one CSI, named 8-colour, 256-colour indexed, truecolour
24-bit, curly / colon sub-parameter underlines, and the "reset"
sequence. An empty SGR resets attributes.

### SDUC-004 — Cursor movement CSI (`CUP`, `CUF/CUB/CUU/CUD`, `CHA`)

Absolute positioning is 1-indexed and clamps to bounds. Relative
movement clamps to bounds. `CHA` sets the absolute column only.
A vertical move stops at a margin of the scroll region only when the cursor
starts inside the region: above it, an upward move stops at the first line
of the screen, and below it a downward move stops at the last line.

### SDUC-005 — Erase display / line variants

`ED` modes 0/1/2/3 clear cursor-to-end, start-to-cursor, whole screen,
and scrollback respectively. `EL` variants mirror the behaviour on the
current line. Erases use the current background colour, not "black".
After a character in the last column the cursor waits past it for the wrap:
an erase "from the cursor to the end" (`EL` 0, `ED` 0) then leaves that
character in place, so a line exactly as wide as the terminal that ends with
`CSI K` (`grep --color`, `top`, `git diff`) keeps its last character.

### SDUC-006 — Scroll region and origin mode

Setting a scroll region homes the cursor and bounds subsequent
scrolling. Home is the first line of the screen, or the first line of the
region when origin mode is on. A region of less than two lines is ignored:
the margins and the cursor stay as they were.
Origin mode makes the cursor row relative to the region.
`RI` (reverse index) scrolls the region down at the top.

### SDUC-007 — Insert / delete lines and characters

`IL`, `DL`, `ICH`, `DCH`, `ECH` behave per VT220: insertions push
content, deletions pull content, erase-chars replace without shifting.

### SDUC-008 — Save / restore cursor

`ESC 7` / `ESC 8` (and CSI `s`/`u`) save and restore cursor position
and attributes: the colours, bold, underline and inverse in force at the
save come back, so a status line or a progress bar drawn in between does not
colour what follows. A restore with nothing saved goes to the home position
with the default rendition.

### SDUC-009 — Alt screen preserves and restores primary

Entering the alt screen isolates the buffer; leaving it restores the
primary buffer bit-for-bit including cursor position.
Entering does not move the cursor or show it again: a program that hid the
cursor before switching finds it still hidden.

### SDUC-010 — Scrollback ring buffer

The scrollback ring evicts oldest on overflow. Popping returns the
newest. `set_max_scrollback` shrinks by dropping oldest, keeping the
newest N lines. `pop`/`clear` semantics are correct for the alternate
scroll direction.

### SDUC-011 — Resize preserves content

Shrinking clamps the cursor; growing reflows soft-wrapped lines back
into the newly-available columns.

### SDUC-012 — Dirty tracking

Cells and lines mark dirty when written; `take_dirty` clears the
signal so the renderer paints only changed regions.

### SDUC-013 — Selection produces textual content

A mouse-drag selection membership check is inclusive at the anchor,
inclusive at the focus, and the extracted text preserves whitespace
and line breaks correctly across wraps.

### SDUC-014 — OSC sequences (title, palette, prompt marker)

`OSC 0/1/2` set the window title (BEL- or ST-terminated). `OSC 4`
overrides a palette entry. `OSC 133` prompt markers are recognised for
shell-integration features (jump-to-prompt).

### SDUC-015 — Charset switching (DEC special graphics)

`ESC ( 0` switches to the DEC special graphics charset and printable
bytes are translated to line-drawing glyphs until switched back.

### SDUC-016 — Bracketed paste mode

CSI `?2004h/l` toggles bracketed paste; pastes are wrapped in the
expected control sequences when the mode is on.

### SDUC-017 — Cursor visibility mode

CSI `?25h/l` toggles cursor visibility, observable via a public
`is_cursor_visible()` accessor.

### SDUC-018 — Full reset (`RIS`) and soft reset

`ESC c` (RIS) clears the grid, resets attributes, clears scrollback,
homes the cursor. Soft reset does the subset per VT220.
Full reset preserves the live session's PTY response channel and monotonic
command-completion generation while clearing its prompt markers and output.

### SDUC-019 — Cursor position report

`CSI 6n` responds with the current cursor position via the OS-write
channel when one is wired.

### SDUC-020 — Malformed sequences never panic

Truncated or invalid escape sequences are dropped without panicking
and the parser recovers on the next valid byte.
Malformed OSC palette values, including fragmented non-ASCII color strings,
leave existing palette entries intact.
A CSI sequence whose private marker (`<`, `=`, `>`, `?`) or intermediate
byte selects a function the emulator does not implement is ignored. It never
runs the standard function that shares its final byte: `CSI > 4 m` (xterm's
modifyOtherKeys, sent by Claude Code when it exits) does not underline,
`CSI ? u` (kitty keyboard query) does not restore the cursor, and
`CSI ? 1 ; 1 S` (graphics query) does not scroll.
Writing over one half of a wide character blanks the other half and keeps
its colours (SDUC-001), so a coloured row shows no hole.

### SDUC-021 — URL & path detection in scrollback

Selecting a screen region detects `http(s)://` URLs (trimming trailing
punctuation) and file paths with optional `:line[:col]` suffixes,
including paths that contain colons.
Ctrl-click (Cmd-click on macOS) opens a detected link locally even when tmux
or a TUI has enabled mouse reporting. The matching mouse release is consumed
locally; ordinary terminal clicks still reach tmux. Wrapped URLs share their
complete destination across every visible segment. Soft-wrap metadata is
honored in scrollback; full-width HTTP(S) query URLs explicitly redrawn with
hard newlines may continue through unindented URL tokens, stopping at whitespace,
blank lines, another URL, or a row that does not reach the right edge. Pointer
hitboxes use terminal columns, including Unicode and wide cells.

### SDUC-022 — Local PTY spawn on all platforms

`LocalPty::spawn` on Linux, macOS, and Windows produces a live process
with a writable stdin, readable stdout, correct initial size, and
`is_alive()` transitions to `false` after the child exits.
Every terminal announces 24-bit colour (`COLORTERM=truecolor`) and never
passes on what the application inherited from the terminal or the session it
was started from: the identity of another emulator (`VTE_VERSION`,
`TERM_PROGRAM`, ...), a multiplexer (`TMUX`, `STY`) or the markers of a
Claude Code session. The user's own settings stay.

### SDUC-455 — Local terminals honor the configured default shell with platform-correct fallbacks

`[terminal] default_shell` in `shelldeck.toml`, when set and non-blank, is the
shell spawned for every new local terminal and local split (previously a dead
config field). Without it, the fallback chain is platform-correct: Unix
resolves `$SHELL` then `/bin/bash`; Windows resolves `powershell.exe` when on
`PATH`, then `%COMSPEC%`, then `cmd.exe` — `$SHELL` is deliberately ignored on
Windows (MSYS/Git-Bash leakage). Blank candidates fall through to the next.
The PTY working directory falls back to the cross-platform home directory,
then `"."` — never a hardcoded `/`. `ShellFlavor` detection derives from the
same resolved shell the PTY actually spawns (one source of truth).

### SDUC-023 — Terminal session ties PTY to grid via async pipe

`TerminalSession::spawn_local` boots the PTY, forwards output into the
grid via the parser, and drives repaints via the output-notifier
channel (event-driven, **not** polled).

### SDUC-410 — Terminal launchers follow locally installed AI CLIs

The empty terminal surface always offers the default shell. It checks
`PATH` when the view starts and only adds Claude Code and Codex launchers
when `claude` and `codex` are installed; the live terminal toolbar follows
the same availability rules.

The welcome content centers horizontally and vertically when it fits. On short
or narrow windows it wraps actions and shortcut columns, keeps the first action
below the top inset, and scrolls through the entire reference. UI text scaling
and French/English labels retain contained, non-overlapping launch cards. The
default shell is the primary action; installed CLI launchers use quieter
provider cards and keep their existing commands and permission captions.

### SDUC-024 — Terminal session resize propagates

`TerminalSession::resize` reshapes the grid *and* the PTY window size
in the same call so downstream apps (`vim`, `htop`) see `SIGWINCH`.

### SDUC-025 — Terminal theme mapping (indexed → RGBA)

Named colours and 256-index colours map to the correct RGBA tuples per
theme (dark, light, pastel, high contrast); foreground vs background
inheritance is applied for `TermColor::Default`.

---

## 2. Local SSH — session, pool, tunnels, known hosts

`crates/shelldeck-ssh/`

### SDUC-040 — Parse SSH `~/.ssh/config`

Reads user's SSH config, honours `Include` directives, resolves
wildcards, strips comment / keyword prefixes, and populates the derived
`Connection` list. Never writes to `~/.ssh/config`.

### SDUC-041 — Parse jump host spec (`ProxyJump`)

Accepts `host`, `user@host`, `user@host:port`, `host:port`, and the
`ssh://` URI form. Trims whitespace. Rejects empty hostnames. Does not
attach an identity file (delegated to the SSH agent).

### SDUC-042 — Keychain read / write per host+user

`store_password`, `get_password`, `delete_password` round-trip via the
OS keychain (`keyring` crate) on Linux (Secret Service), macOS
(Keychain), Windows (Credential Manager). Same for key passphrases
keyed on `key_path`.

### SDUC-043 — Known hosts check and add

`check_known_host` returns `Match`, `Mismatch`, `NotFound`, or
`ReadError` for `~/.ssh/known_hosts` and hashed hostname entries.
`add_known_host` appends the new entry without truncating the file
and never rewrites existing entries.

The `known_hosts` path is resolved from the cross-platform home directory
(never `$HOME`-else-`/root`). When no home resolves, host-key persistence
degrades *explicitly*: `check_known_host` returns `NotFound` and
`add_known_host` skips the write, with a single once-per-process warning —
a non-persistent TOFU, never a write to a fabricated root-level path.

### SDUC-456 — Default SSH key discovery is home-resolved cross-platform

When a connection has no explicit identity file, the client probes
`~/.ssh/id_ed25519`, `~/.ssh/id_rsa`, then `~/.ssh/id_ecdsa` — built with
`PathBuf` joins off the resolved home directory on every platform, probe
order preserved. When no home resolves, the candidate list is empty (never
fabricated root-level `/.ssh/*` paths from an empty `$HOME`). The jump-spec
username fallback resolves the current user from `USER` → `LOGNAME` →
`USERNAME` (Windows covered), keeping `"root"` only as the explicit last
resort.

The production key authentication path also verifies Ed25519, RSA and P-256
OpenSSH key parsing and signed authentication. Encrypted key files reject a wrong
passphrase, and a server accepting a key still rejects a mismatched username.
SDTEST-2710 exercises those boundaries using generated fixtures and in-memory SSH
without accessing the operator's keychain or known-hosts file.

### SDUC-044 — Open interactive shell channel

`SshSession::open_shell(rows, cols)` returns a channel with initial
window size honoured, readable via `SshChannel::read`, writable via
`write`, resizable via `resize`, and clean EOF handling on `eof()`.

### SDUC-045 — One-shot command execution (`exec`)

`SshSession::exec` runs a command remotely, captures stdout, stderr,
and exit code, and returns a `success()` bit matching the exit code.
Output EOF does not end collection: the exit status may follow before
the server closes the channel.

### SDUC-046 — Streaming execution

`SshSession::exec_streaming` yields stdout / stderr chunks as they
arrive without buffering the whole output. Output EOF does not discard a later
exit status before channel closure.

### SDUC-047 — Cancellable execution

`SshSession::exec_cancellable` cooperates with a cancellation token so
a long-running remote command is interrupted client-side and the
remote process is signalled where possible. Cancellation while waiting for the
session handle prevents command admission. Once admitted, cancellation requests
TERM and closes the exact channel; remote termination remains server-owned.

### SDUC-048 — Legacy connect pool (not wired)

`ConnectionPool` is exported by `shelldeck-ssh`, but has no production caller.
ShellDeck currently opens dedicated `SshClient` sessions for terminals, scripts,
discovery, forwards and server sync. The former claim that repeated connections
reuse one pooled session is therefore not an observable product contract and is
not implemented by `ConnectionPool::connect`, which replaces the prior entry.
Before wiring this type, decide explicitly whether multiple terminals for one
Connection share a transport or remain isolated.

### SDUC-049 — Local port forward tunnel

`TunnelManager::start_local_forward` binds the saved local address and port
(loopback by default) and forwards each accepted connection over SSH. Bind
errors are returned before reporting success, including a port occupied on
the configured address. Bytes-transferred counters increment in both directions.

### SDUC-050 — Remote port forward tunnel

`TunnelManager::start_remote_forward` requests remote port binding via
the SSH channel using the saved remote bind address (loopback by default)
and forwards `ForwardedTcpIpEvent`s back to a local target.

### SDUC-051 — SOCKS forward tunnel

`TunnelManager::start_socks_forward` runs a SOCKS5 server locally that
proxies TCP through the SSH session.

### SDUC-052 — Tunnel lifecycle

`stop()` on a tunnel drains and closes cleanly. `stop_all` walks every
active tunnel. `cleanup` removes stopped entries so `active_count`
matches `tunnels().len()`. Reverse forwarding explicitly cancels the exact
server-side bind on stop, even if its owning SSH session remains connected.
Stopping during SSH setup cancels that attempt. Stop, retry, logout and workspace
shutdown retire older completions, so they cannot reactivate a stopped tunnel or
replace a newer retry. The worker keeps its runtime alive for bounded cleanup
before disconnecting SSH.

### SDUC-053 — Jump-host session

`SshSession::new_with_jump` connects through a jump host with its own
credentials and window resize; the caller sees the target session as
if the jump were transparent.

### SDUC-054 — SSH event stream

`event_rx()` yields `SshEvent`s (connected, disconnected, forwarded,
error) for the workspace's status bar and toast layer.

---

## 3. Scripts & remote execution

`crates/shelldeck-core/src/models/{script,script_runner,execution,templates}.rs`

### SDUC-060 — Script variables: extraction

`extract_variables(body)` finds every `{{name}}` (with optional
`{{name:default}}`), de-duplicates, preserves declaration order,
ignores escaped braces and code fences.

### SDUC-061 — Script variables: substitution

`substitute_variables(body, values)` replaces every placeholder with
the caller-provided value; missing values fall back to the inline
default (`{{name:default}}`) when present. **When neither a value nor a
default exists, the placeholder is left unchanged in the output** — not
replaced by empty. Downstream code relies on this to detect
missing-prompt cases and re-prompt or error out. Extra `values`
entries are ignored. Malformed placeholders (unclosed `{{`) never
panic — the stray brace is emitted verbatim.

### SDUC-062 — Runner spec per language

`ScriptLanguage::runner_spec()` returns the correct interpreter,
argument shape, and file extension per language (bash, sh, python,
node, ruby, php, sql). Custom runners round-trip through
`CustomRunner`.

### SDUC-063 — Package manager detection command

`build_package_manager_detect_command()` produces a shell snippet that
prints the first installed package manager on the remote host.

### SDUC-064 — Dependency install commands

`build_dependency_check_command(deps)` emits a probe. `get_install_command(pm, dep)`
returns the correct install line per package manager (apt, yum, dnf,
apk, brew, pacman, zypper).

### SDUC-065 — Built-in scripts round-trip

`Script::builtin_disk_usage`, `builtin_tail_logs`, `builtin_system_info`
serialise/deserialise identically and produce the expected runner spec.

### SDUC-066 — Script templates catalogue

`all_templates()` returns the shipped template list with unique IDs,
non-empty bodies, at least one variable exposed, and matching
categories. `to_script()` produces a valid `Script`.

### SDUC-067 — Execution record lifecycle

`ExecutionRecord::new` starts running; `append_output` accumulates
text; `finish(exit_code)` transitions to done; `succeeded()` matches
the exit code; `duration_secs()` is `None` while running and
monotonic-positive after finish.

Script completion and streamed output belong to an execution UUID, so cancelling
and restarting the same script cannot let the old poller overwrite the new run.
Only a confirmed zero remote exit status produces a success notification; missing
status or connection failure is reported as failure. Failure to create the worker
settles that execution instead of leaving it running; stopping during SSH connection
setup drops the pending connection before command execution. Local scripts reuse
the owned Unix process-group / Windows Job Object supervisor: cancellation and
parent completion end descendants before joining inherited output pipes. Pollers
observe completion before their final output drain, retaining output queued at the
completion boundary.

---

## 4. Discovery (remote server inventory)

`crates/shelldeck-core/src/models/discovery.rs`

### SDUC-070 — Parse `stat` output → `FileEntry`

Handles GNU and BSD `stat` shapes, mode bits, size, mtime, symlink
target.

### SDUC-071 — Parse `ls -la` output → file entries

Multi-word owners/groups, weird filenames with spaces, symlink target
extraction, dotfiles.

### SDUC-072 — Parse nginx configs → sites

Extracts `server_name`, `listen`, `root`, SSL flag, and log paths from
a typical `/etc/nginx/sites-*` snippet. Multiple `server_name`
directives yield multiple sites.

### SDUC-073 — MySQL discovery

Parses `SHOW DATABASES` + `information_schema.tables` output into
`DiscoveredDatabase` entries with size totals.

### SDUC-074 — PostgreSQL discovery

Same as MySQL but for `psql -l` and `pg_database_size` output.

### SDUC-075 — rsync command shape

`SyncOptions` produces a well-formed `rsync` argv (dry-run, delete,
exclude patterns, checksum flag, remote-user@host prefix).

### SDUC-076 — Sync operation progress

`SyncProgress::percent` returns a value in **`[0, 100]`** (a
percentage, not a ratio — corrected from initial catalogue) when
`total_bytes` is known; `Some(100.0)` as a safety when `total_bytes = 0`
(guards against 0/0 in the progress bar); `None` when
`total_bytes.is_none()`. Value is clamped to `100.0` even if
`bytes_transferred > total` (rsync sometimes over-reports during
verify).

`SyncOperation::overall_percent` is **size-weighted**, not
item-count-weighted: a 1 GB item at 50% dominates ten 1 KB items at
100% (aggregate stays ~50%, not ~95%). Returns `None` for an empty
operation OR when no item knows its total.

### SDUC-457 — Local discovery and file browsing are shell-free and cross-platform

Local service discovery never spawns `sh -c` (absent on Windows; GNU
`timeout` is not stock on macOS — local discovery used to be silently empty
on both): nginx vhosts are read via `std::fs` into the same `---FILE:` wire
format the SSH command emits (symlinks followed, dotfiles skipped, name
order), and `mysql`/`psql` run as direct argv commands (shared SQL consts, a
real tab instead of the `$'\t'` bash-ism, no empty arg on empty credentials,
nulled stdin, bounded 10 s poll-and-kill timeout). Missing binary, spawn
failure, timeout, and non-zero exit are logged so "tool errored" is
distinguishable from "nothing found"; results stay best-effort.

Local file listing joins paths via `std::path` (drive-letter-correct); on
non-Unix the permission string derives honestly from the readonly flag
(`drw`/`dr-`/`-rw`/`-r-`) and owner/group are empty — never a fabricated
`drwxr-xr-x`/`user`. The Server Sync local pane resolves home via the
cross-platform helper and builds breadcrumbs from `std::path` components
(`C:\Users\ben` round-trips, the root crumb shows the actual root, and the
`..` row disappears at filesystem roots); remote panes keep pure Unix string
math because remote servers are Unix. Remote discovery over SSH is unchanged
(shell command strings verified byte-identical). Known limitation: Windows
local nginx discovery only probes `C:\nginx\conf\sites-enabled` (no packaging
convention exists); absence is logged and honestly reported as no sites.

---

## 5. App config (`shelldeck.toml`)

`crates/shelldeck-core/src/config/app_config.rs` + `store.rs` + `workspace_state.rs`

### SDUC-080 — Round-trip `AppConfig` (non-default values)

All fields serialize back into the same TOML on disk, including nested
sections (`[cloud_sync]`, `[account]`, `[monique]`).

### SDUC-081 — Backward compat: missing sections still parse

A pre-cloud-sync `shelldeck.toml` with no `[cloud_sync]`, no
`[account]`, no `[monique]` still parses into
sane defaults (`#[serde(default)]` on every new section is the
contract).

### SDUC-082 — `[account]` omitted when logged out

`AppConfig` serialisation omits the `[account]` table when
`account` is `None` (`skip_serializing_if`), so a logout leaves no
trace in the file.

### SDUC-083 — `[monique]` overrides survive round-trip and stay absent when unset

A complete local `[monique]` overrides the server-delivered Monique config;
when `None`, the section is not written back.

### SDUC-085 — Load-from-missing returns defaults

`AppConfig::load` on a missing path yields defaults; no file is
created until an explicit save.

### SDUC-086 — Load-from-corrupt returns Err

Corrupt TOML surfaces an error rather than silently returning
defaults (dataloss prevention).

### SDUC-087 — Connection store round-trip

`ConnectionStore::load` / `save` round-trip an arbitrary
`Vec<Connection>` with sources, tags, port forwards, and script IDs
preserved.

### SDUC-088 — Connection store missing → empty; corrupt → err

Missing store file yields an empty list; corrupt JSON yields Err
(dataloss prevention).

### SDUC-089 — Workspace state (tabs) round-trip

`WorkspaceState` restores terminal tabs and their titles/PIDs across
restart. Missing state → default (no tabs). Corrupt state → Err.
`clear_at` removes the state file for a clean start.

### SDUC-090 — Config watcher notifies on external edit

`ConfigWatcher` fires the callback when `shelldeck.toml` is edited by
another process (editor, Manage sync). Debounced to coalesce burst
writes.

### SDUC-091 — Atomic write

`atomic_write(path, bytes)` never leaves a partial file on disk:
writes to `path.tmp`, fsyncs, renames. Failure at any step leaves the
prior file untouched. No stale `.tmp` files remain after success.

### SDUC-092 — Themes: builtins & lookup

`TerminalTheme::builtins()` returns the four shipped themes.
`by_name(name)` returns the matching theme, or the dark theme as a
safe fallback for unknown names.

### SDUC-093 — App defaults are stable

Fresh `AppConfig::default()` values (window size, theme, font,
sidebar width) match documented defaults so a user with no config
gets the intended first-run experience.

---

## 6. Cloud sync (Inklura Manage → connection store)

`crates/shelldeck-core/src/config/cloud_sync.rs`

### SDUC-100 — Device check-in via POST, falling back to GET on 404/405

`sync_now()` first tries `POST /api/manage/shelldeck/sync`; on 404 or
405 falls back to `GET`. Any other error surfaces to the caller. The
check-in reports the machine's real hostname on every platform (env
`HOSTNAME`/`COMPUTERNAME`, then the platform lookup); the terminal
fallback is `"ShellDeck"` (changed 2026-08-06 from `"unknown"` — Manage
must not key on the literal `"unknown"`).

### SDUC-101 — Merge: adds new profiles

Cloud profiles absent locally are appended as
`ConnectionSource::CloudSync` connections with the matching UUID.

### SDUC-102 — Merge: updates existing while preserving local-only fields

For a UUID that exists locally as `CloudSync`, cloud fields (hostname,
user, port, tags) are refreshed but local-only fields (last-used
timestamp, port-forward customisations, tag additions) are preserved.

### SDUC-103 — Merge: removes vanished cloud profiles

A cloud profile that stops appearing in the payload is deleted from
the local store on the next sync. The payload must explicitly contain its
`connections` collection; omitted/null collections are malformed responses,
not an authoritative empty directory.

### SDUC-104bis — Connection accessors (display_name / connection_string)

`display_name()` returns a borrowed slice: the `alias` when it is
non-empty, otherwise the `hostname`. There is **no UUID fallback** —
callers must ensure at least one of `alias`/`hostname` is set at
construction (both `new_manual` and cloud-sync paths do). Every
sidebar row consumes this to render its label. `connection_string()`
returns `user@host:port` — the port is **always included**, even
when it is the default 22 (opinionated toward unambiguous strings).

### SDUC-104 — Merge: never touches Manual / SshConfig connections

Connections with `ConnectionSource::Manual` or `ConnectionSource::SshConfig`
are never modified or deleted by cloud sync, even if a UUID collides.

### SDUC-105 — Merge: unparseable IDs are skipped, others still processed

A malformed UUID in the payload is skipped without aborting the merge.

### SDUC-106 — Merge: copies site binding

`site_id` and `site_label` are copied onto the local Connection so the
sidebar site filter (SDUC-125) can scope it.

### SDUC-107 — Merge: no-change report when nothing moves

A merge where the cloud payload matches the local store produces a
no-change signal so the UI does not toast a redundant "synced".

### SDUC-108 — `CloudSyncConfig` back-compat

Config without `active_site_id` / `active_site_label` still parses
(older configs).

### SDUC-109 — `is_configured` semantics

`is_configured()` is true only when `enabled && !token.is_empty()`.

### SDUC-110 — `RemoteProfile` tolerates nulls / missing fields

A payload entry with `null` for optional string fields still parses
(defensive against Manage schema drift).

### SDUC-111 — `SitesPayload` example round-trip

The example payload from the Manage API contract parses into all
`sites` + `areas` + `manage_origin` fields.

### SDUC-112 — Live sync smoke (opt-in)

`SHELLDECK_LIVE=1` — hit real Manage with a test token; assert we get
at least one profile back and the merge produces a stable count.

---

## 7. Manage sites, areas, and site switcher

`crates/shelldeck-core/src/config/manage_sites.rs`

### SDUC-120 — Fetch sites returns `SitesPayload`

`fetch_sites()` GETs `…/sites` with the Bearer token and returns
`SitesPayload { manage_origin, sites, areas, monique? }`.

### SDUC-121 — Sites payload from contract example

The reference JSON example in AGENTS.md parses without loss.

### SDUC-122 — Manage area URL encoding

`manage_area_url(origin, site, area_path)` builds
`…/api/manage/switch?tenantId=…&siteId=…&host=…&label=…&next=…`
with each param URL-encoded. Empty `host` is handled without producing
`host=`.

### SDUC-123 — Display label fallback

`ManagedSiteInfo::display_label()` prefers `label`, falls back to
`host`, then `tenant.name`, then `siteId`.

### SDUC-124 — Active site persistence

Selecting a site persists `active_site_id`/`active_site_label` into
`CloudSyncConfig`, survives restart, and is exposed via
`Workspace::active_site_*`.

### SDUC-125 — Sidebar filter: active site + unbound

`SidebarView::set_site_filter(Some(uuid))` shows connections bound to
that site *and* connections with no site binding (`site_id.is_none()`).
`None` disables the filter.

### SDUC-126 — Refresh sites is non-blocking

`Workspace::refresh_sites` runs on `background_executor`, never on the
UI thread.

---

## 8. Manage account & authentication

`crates/shelldeck-core/src/config/cloud_account.rs`

### SDUC-140 — Password login

`login_password(email, password)` POSTs `{"action":"login", …}`, returns
`AccountInfo` with `token`, `email`, and `is_superadmin` (defaulted to
false if missing). Authentication requests refuse HTTP redirects, including
307/308 redirects that would otherwise replay the password body.

### SDUC-141 — Whoami

`whoami(token)` GETs `?action=whoami`, returns `AccountInfo`; label
falls back to email when server-side `label` is missing.

### SDUC-142 — Whoami parses `is_superadmin` from top level

The superadmin flag is at the whoami response top level (not nested)
and defaults to false when absent.

### SDUC-143 — Logout revokes token (best effort)

`logout(token)` POSTs `{"action":"logout"}`; errors are logged but
never surface (the local state clears regardless).

### SDUC-144 — Browser connect URL shape

`browser_connect_url(port, state, device, provider?)` produces
`…/manage/shelldeck/connect?port=…&state=…&device=…[&provider=…]`
with every value percent-encoded. `provider=None` targets the Manage
password page.

### SDUC-145 — Browser connect listener validates `state`

`browser_connect_listen(port, expected_state, timeout)` accepts the
first request whose `state` param matches, ignores favicon and
mismatched states, and returns the token from the redirected URL.

### SDUC-146 — Browser connect listener times out

If no matching request arrives within the timeout, `browser_connect_listen`
returns Err (default 180s per AGENTS.md).

### SDUC-147 — Browser connect percent-decodes token

Tokens delivered with percent-escaped characters are decoded before
storage.

### SDUC-148 — 401 / 403 detection

`is_auth_rejected(err)` returns true for 401 and 403 status codes so
the workspace can transparently trigger re-login.

### SDUC-149 — Provider defaults to Manage password page

`start_password_login` / `start_oidc_login(None)` targets the Manage
web password login (round-trips back via `?next=`).

### SDUC-150 — Provider OIDC branches

`provider = sso | google | github | linkedin` targets the CM on-host
OIDC endpoint.

### SDUC-151 — App mode default is Dev

`AppMode::default()` is `Dev`; `CloudSyncConfig.mode` back-compat →
Dev when the field is absent. This persistence default never bypasses
authentication: a logged-out workspace renders the welcome screen.

### SDUC-152 — Mode enforcement per role

Mode navigation uses a 60 ms outgoing / 100 ms incoming veil with no first-visit
or repeat loading hold; reduced motion commits immediately. Destinations load
asynchronously and retained terminal/Agent entities remain alive. The menu
samples mode, authorization, responsive width and locale each render but only
rebuilds items when those inputs change. Hidden contextual sidebar rows are not
copied each frame. Monique and bext poll reconciliation starts one initial read
per activation, rather than another read whenever navigation reconciles an
already running poll.


Logged-out users are intercepted by the welcome screen. That installed-product
surface presents one ShellDeck promise and the sign-in/create-account paths;
broader Inklura marketing, unsupported trial claims, and unsourced business
statistics remain on the public website rather than competing with login. The
promise remains centered under the title across its wrapped lines, on the same
axis as both authentication actions.
Authenticated regular users and customer admins are forced to User mode.
`inklura_support` accounts may switch between User and Support;
super-admins may additionally enter Dev. The titlebar, command palette,
keyboard actions, activity links, and deep links must expose and execute
only operations allowed by that same role matrix. Application-level entry
points outside the rendered view tree (global shortcuts, standalone palette,
AI Dock, native tray and pinned connections) enforce the same gate in their
handlers. Logout closes authenticated auxiliary windows, stops terminals,
tunnels and scripts, clears account-scoped caches, and persists an empty
terminal workspace so runtime authority cannot cross an account boundary.
Pending Manage reads/writes cannot publish into a later session, even when a
re-login reuses the same token. Request creation/comment drafts, attachment
imports, pending AI request drafts and mention identities clear on sign-out.

### SDUC-153 — Login persists identity, enables cloud sync, toasts profile count

`apply_login` writes `[account]`, sets `cloud_sync.enabled = true`, stores the
bearer in the OS keychain (never TOML), runs a sync, and toasts the number of
profiles merged.

### SDUC-154 — Startup account check refreshes silently

`check_account_on_startup` runs whoami in the background and refreshes the
Workspace and Settings identity together. Server capabilities and roles always
replace the prior values, even when display name/email are omitted. A current 401 from whoami, sync,
sites, requests or Support invalidates credentials, clears account state and
stops authenticated polls. A 403 remains a permission failure; transient
network/server failures retain the session for retry. Old-session responses
cannot reject or restore the new account. Independent surfaces may refresh
concurrently; the newest read of each surface owns its result, so an older
request/ticket detail cannot replace a newer selection. Successful writes may
update the list cache but cannot replace another selected detail or its draft.

---

## 9. Manage support

`crates/shelldeck-core/src/config/manage_support.rs`

### SDUC-160 — List tickets

`support_list(token)` GETs `…/support`, returns `SupportList` with
tickets ordered by `lastAt` desc; tolerates null `lastAt`.

### SDUC-161 — Ticket detail messages classification

`support_ticket(token, id)` parses the message list, assigning
user/agent/system origin from `from` (with `null` treated as
agent-side per AGENTS.md).

### SDUC-162 — Ticket detail tolerates nulls

`null` for `message.from` and top-level string fields is accepted
(`de_nullable_string`).

### SDUC-163 — Flex timestamp parsing

`lastAt`, `at`, `createdAt` etc. accept both integer epoch-ms *and*
ISO-8601 strings (`de_flex_millis` chrono-parsed to epoch ms).

### SDUC-164 — Channel glyph fallback

`SupportChannel` returns a fallback glyph when the channel is unknown
so the UI never renders empty.

### SDUC-165 — Agent list

`support_agents(token)` returns the assignable agent list (staff
context).

### SDUC-166 — Reply, note, status, priority, assign, resolve, mark-read

Each write endpoint POSTs the correct body shape and Bearer token.
Non-staff callers get 403 surfaced.

### SDUC-167 — Composer semantics

The support view composer treats Enter as send and Shift+Enter as
newline; the empty body cannot be sent.

### SDUC-168 — Poll while visible

The workspace polls support every 30s only while `ActiveView` is a
support surface — no wasted requests when the user is elsewhere.

### SDUC-169 — Convert ticket to request

`ConvertToIssue` action creates an Issue with `source="support"`,
linking back to the originating ticket ID.

### SDUC-170 — `createdAt` / `created_at` alias parses

Message and ticket timestamps deserialize from both the camelCase
`createdAt` field and the snake_case `created_at` alias (Manage may
send either shape depending on route). Epoch seconds are up-scaled
to milliseconds.

### SDUC-171 — `message.lastAt` alias parses as message timestamp

Older Manage builds emit `lastAt` on individual messages instead of
`at`; both forms accepted. Ensures backward compat with legacy tenants.

### SDUC-172 — `channel_lucide(channel)` maps every documented channel

`SupportTicket::channel_lucide()` returns the Lucide icon slug for
each known channel (`email` → `mail`, `livechat` → `reply`, …).
Unknown channel → `inbox` fallback (safe default, per SDUC-164 for the
glyph variant).

---

## 10. Monique dashboard client

### SDUC-469 — Monique configuration is complete and staff-scoped

`MoniqueConfig` requires an HTTP(S) URL plus both Basic-auth fields. A complete
local `[monique]` override wins over the server value; otherwise only a signed-in
super-admin may receive the Manage-delivered configuration.

### SDUC-470 — Monique runtime state is typed and freshness-aware

ShellDeck reads `/api/status` and `/api/processes`, preserving queue,
reconciliation, generation, provider, job, hierarchy and bounded progress
fields. The console calls Monique ready only when the snapshot is current,
provider is available and intake is accepting work.

### SDUC-471 — Monique conversation and approvals remain durable

The native console reads retained history, sends turns through `/api/chat`,
starts a new conversation through `/api/chat/new`, and renders any returned
Manage action for an explicit approve/reject decision through
`/api/chat/action`.

### SDUC-472 — Dashboard credentials never cross redirects

The native client uses HTTP Basic only against the configured canonical URL and
refuses redirects, preventing credentials from being forwarded to a different
origin. Authentication and structured server errors remain visible without
printing the credential.

### SDUC-473 — Monique is the sole bot integration

The application contains no alternate dashboard client, state poller, action
transport, or configuration field. An unavailable Monique endpoint surfaces an
error and cannot activate another service as a fallback.

### SDUC-474 — Native subscription accounts remain isolated and plural

ShellDeck reads and mutates Monique's authoritative native-account registry
through `/api/agent-accounts` and `/api/agent-accounts/action`. Any number of
bounded Codex CLI and Claude Code profiles may coexist on one host. Adding or
re-authenticating an account uses the provider's native subscription flow;
ShellDeck receives only aliases, opaque IDs, health evidence and strictly
allowlisted authorization links—never token material or filesystem paths.
Selecting a worker account remains an explicit operator action, so concurrent
jobs never trigger silent account rotation. Simultaneous native login sessions
retain independent authorization-code state and poll only the account endpoint
at a short cadence; background runtime refreshes never erase an in-flight chat.

---

## 10b. Local and SSH agent runtime

### SDUC-475 — Coding agents run on an explicit local or SSH target

The focused cockpit uses one compact session header with primary Files/Changes/Terminal controls and an expandable secondary toolbox. Conversation is the uncluttered default middle pane; document/browser tabs appear only when needed and remain available while their surface is retained. The centered composer keeps execution target and permissions visible, and navigator rows show readable run states. Saved pane widths remain authoritative; new profiles start with a 280px navigator. Resizing updates the responsive layout immediately without requiring pointer or keyboard input; long target labels cannot displace permissions or Send/Stop.

Files open in a retained middle-pane custom editor, with Conversation/Editor switching and explicit local/SSH Save. Remote navigation stays rooted to the session; file revisions protect against stale saves, and pending saves preserve newer edits. SDUC-551 details this editor and explorer contract.

The session search has a usable text viewport, and inherited navigator/provider
labels follow the active theme in both light and dark appearances
(SDTEST-1931/1932, manual native validation).

Technical trace cards, expanded completed work and run details keep their natural
height inside the timeline. Wrapped command titles and retained output remain
readable without overlapping the preparation indicator; short windows scroll
the output while keeping the composer fixed (SDTEST-2858).

Completed operations use a single-line command preview beneath their disclosure.
Expanded groups expose a floating collapse control while reading their children;
collapse reveals the matching summary without changing the draft or execution.
Running operations show explicit status and a small motion indicator; completed,
cancelled, offscreen and reduced-motion indicators schedule no animation frames.
Large retained conversations, expanded operation groups and loaded native SSH
pages use one variable-height virtual list. Rendering reads canonical source by
identity for visible rows and a small overdraw, preserving exact copy/export,
logical reading anchors during stream/retention updates, inspector reveal,
Jump to latest and the fixed composer (SDTEST-2868–2874).

The empty Claude Code/Codex session shows the shared subscription sign-in
guide. SSH targets require their own installed CLI and provider login; local
provider credentials are never forwarded to them.

Dev mode exposes one provider-neutral agent console for Claude Code, Codex,
Automonique ACP, DeepSeek through Jcode, and Jcode's configured/default provider.
Every run names a target-valid working directory (a native absolute path locally,
an absolute POSIX path or the exact remote-home sentinel over SSH), an explicit
local machine or existing ShellDeck SSH connection, an optional model override
when the provider supports one, and a closed access level. Read-only is the
default. Workspace-write and full
access require a separate confirmation that repeats the provider, target,
working directory, and permission level. Output streams into the console and
Stop terminates the local process or closes the remote SSH channel. The
contextual drafting assistant remains a separate no-tools surface, and Monique
may dispatch work without becoming an alternate execution implementation.
Successful runs retain the provider's opaque conversation ID in memory, so a
follow-up resumes only when provider, target, permissions, workdir, and model
still match exactly. Changing any of them starts a fresh provider session, and
the operator can always choose “Nouvelle session” explicitly. Session IDs are
never shared across local and SSH targets or persisted by ShellDeck. The
three execution choices render as divided cells inside one context frame, with
the editable working directory on its final row. Their rows remain explicit
and scale-aware instead of wrapping intrinsically. The free-form model override
lives in a compact composer popover because it applies to the next message, and
the prompt keeps one centered frame with one round execution action from narrow
windows to wide desktop layouts. Provider control records never masquerade as repeated user
status: Claude reports Ready only for its `system/init` event and consecutive
activity labels collapse. Technical activity stays out of the transcript and
opens from a round header button in a popover limited to the twelve newest
labels. Once a prompt has left, a shared animated thinking mark and explicit
preparation label occupy the response column until the first visible output or
error, so provider latency never looks like a frozen console. Provider API
errors remain errors rather than being duplicated as synthetic Agent replies.
The transcript uses conversation-density Markdown so roles, quoted prompts,
and response paragraphs keep an 8 px rhythm instead of document-sized gaps;
turns use that spacing rather than rendering a Markdown horizontal rule. Its
renderer is clipped to the centered conversation measure, so other full-width
blocks cannot escape toward the window edge on wide layouts. Every direct
child of the single thread scroller retains its intrinsic height: long output
scrolls independently while the Composer stays fixed, and automatic following
stops once the reader moves away from the end. The prompt stays on the shared
Composer, whose frame uses the same themed radius, input border, shadow, hover
border and focus ring as every ShellDeck entry field. While a run is active,
its destructive Stop action occupies the same round 28 px control footprint as
the normal Send action, with an explicit tooltip rather than a competing text
button. The Markdown renderer receives that conversation measure as a definite
width, so structured output such as tables wraps inside it instead of being
laid out intrinsically and clipped at the right edge.
When a session changes from the local machine to an SSH target without an
authorized catalog checkout, its canonical working-directory default is `~`;
the remote shell expands that exact sentinel to its own `$HOME`. ShellDeck
never sends a quoted literal tilde and never treats an inherited client-only
absolute path as the remote default. An explicit catalog checkout root remains
authoritative when one is available.

### SDUC-499 — Agent work remains independently identifiable and observable

A disappeared saved SSH target remains visibly SSH, never silently becoming
This machine. Run admission checks current connection availability, including
queued or confirmed runs, and refuses missing targets until explicitly repaired.
The project switcher stays available beside Reconnect SSH, so a missing profile
does not trap navigation. Send is visibly disabled for empty drafts, loading
attachments and missing targets; the draft remains editable. Answers to an
existing live provider question keep their separate active-process route.
Identical project/checkout names are displayed once in the composer chooser,
and project and connection searches show explicit no-match feedback.

Each new agent reply retains its original provider attribution across later
provider changes and durable reload. Older history without author metadata
remains readable. Empty-session subscription guidance follows the provider and
local/SSH target currently selected before the first run.

The Dev cockpit retains multiple named provider-neutral agent sessions rather
than replacing one global transcript. Up to four run concurrently by default,
with a hard bound of eight, and every session retains its own exact execution
context, lifecycle timestamps, transcript, structured technical trace, unread
count and attention state. Selecting a session clears ordinary unread state;
failures remain attention-worthy until explicitly acknowledged. Commands,
file reads, diffs, tests and other tool activity are typed independently from
conversation prose. Provider output and retained histories have byte and item
bounds, secret-shaped values are redacted from technical trace fields, and
malformed control payloads are never rendered verbatim. Durable cockpit state
never serializes a provider resume identifier, and an active status recovered
after application restart becomes an interrupted failure rather than claiming
that an absent process is still running. Messages and technical events share a
stable monotonic session sequence, so equal wall-clock timestamps and later
delta/status updates cannot reorder an already-presented timeline row. Local
and SSH byte streams retain at most one admitted provider line; a newline-free
oversized record emits one bounded omission, discards through its newline, and
then resumes framing later records. A run mapped to a catalog checkout opens
its exact retained Workspace cockpit; local checkouts place an
authority-resolved file pane beside the agent, while typed split controls can
keep the retained terminal visible concurrently. A session-to-checkout binding
is immutable until that session closes, and closing it removes every retained
pane reference. On wide desktops the session navigator is the single session
selector rather than being repeated as a second tab strip. A persistent
inspector shows the actual local working-directory tree and opens selected
local files through a typed event only after canonical containment beneath the
selected session root. SSH trees are requested through the exact
selected session, connection, and requested path; asynchronous results must
match all three before their separately resolved canonical directory may
replace the current listing. The `~` default becomes a remote path only after
that host returns one bounded, valid absolute home directory. The Changes tab projects changed files, diff
counts, and bounded previews from structured trace events, and selecting one
highlights that exact event in the ordered timeline.

---

## 11. Shared platform client

`crates/shelldeck-core/src/config/platform.rs`

### SDUC-200 — Canonical remote contract

The desktop uses `automonique-platform-client` and the shared protocol types;
the exact canonical frame travels over authenticated HTTPS. When AI Operations
is the authentication and federation boundary, an explicit HTTPS endpoint
preserves Manage's namespaced route instead of assuming the direct Automonique
`/api/platform` path.

### SDUC-201 — Native session cockpit

The cockpit renders federated resources, capabilities, models, pending
approvals, receipts and sessions. Searchable discovery opens multiple observation panes with one
resume cursor, unread count and stream status per exact session/client
attachment. Attach, detach, claim-control and release-control are typed
requests. Mutating run actions show the authority, target and expected
revision before confirmation, then reconcile the typed receipt rather than
retrying an ambiguous mutation. Pending approvals expose grant and deny only
through the same revision-bound preview and receipt flow. A control conflict
remains a typed ownership refusal instead of becoming an opaque network error.

### SDUC-202 — Retired: desktop fleet subprocess executor

Retired 2026-08-22. ShellDeck no longer ships a provider subprocess executor.

### SDUC-203 — Retired: desktop provider stream parsing

Retired 2026-08-22 with the desktop fleet subprocess executor.

### SDUC-204 — Retired: desktop auto-execution loop

Retired 2026-08-22. AI Operations owns execution and automation policy.

### SDUC-205 — Retired: desktop claim loop

Retired 2026-08-22. ShellDeck observes jobs without claiming them.

### SDUC-206 — ShellDeck is always client-only

There is no runtime configuration, subprocess executor, heartbeat, job claim
loop, or handwritten platform wire model in the shipping workspace.

### SDUC-207 — Retired: desktop executor concurrency

Retired 2026-08-22 with the desktop execution loop.

### SDUC-208 — Auth failures surface 401

Wrong Bearer token surfaces 401 without silently retrying forever.

### SDUC-458 — Retired: JCode subprocess rollout

Retired 2026-08-22. JCode is now reached through the shared platform contract,
not launched as a ShellDeck child process.

### SDUC-209 — Retired: desktop runtime identity

Retired 2026-08-22. ShellDeck no longer registers as an execution runtime.

### SDUC-476 — Fleet observation and control use the shared platform boundary

The session search displays its placeholder and query in both the fixed desktop
column and compact full-width view, preserving text across resize and theme
changes (SDTEST-1931, manual native validation).

ShellDeck is a presentation client. It may read scoped fleet state and request
typed server-side control, but it never opens a provider process, claims a job,
or owns an execution lease locally. The first load is a snapshot; subsequent
loads resume shared resource and independent pane cursors. An explicit
`resync_required` response re-snapshots or reattaches that exact stream.
Disconnect drops local control authority, preserves observation panes, marks
them offline, and requires a new server-side lease after reconnect. Stale
runtime configuration cannot restore the removed behavior.

The native cockpit stays fully operable at compact widths. Below 1,000 logical
pixels it replaces the fixed 380 px resource column plus session column with
explicit Resources and Sessions views; their counters remain visible and each
view owns the full available width. Session attach/control and approval actions
move to a dedicated row instead of leaving the viewport. The compact header
keeps connection state and Refresh, while the desktop two-column composition
returns at and above the breakpoint. Type and state badges keep their intrinsic
width; only secondary identifiers may truncate. The breakpoint follows UI
scale.

Opening the cockpit still triggers an immediate projection read. While healthy,
automatic reads run at most every 10 seconds. An unavailable Platform emits one
Platform-labelled warning for the outage and backs automatic network retries
off to 30, 60, then 120 seconds; the explicit Refresh action bypasses that wait.
A successful read resets the outage and retry state. Persistent request and
control errors occupy an in-flow notice above the panels, never an overlay over
resource or session actions.

---

## 12. Hosted issue management (requests)

`crates/shelldeck-core/src/config/issues.rs`

### SDUC-220 — List issues (list shape)

`list_issues(token)` parses `IssueList` (snake_case, ISO timestamps →
`de_flex_millis`).

### SDUC-221 — Detail parse

`get_issue(token, id)` parses the full `Issue` including comments and
GitHub linkage fields.

### SDUC-222 — Create issue

`create_issue(token, body)` POSTs the correct shape; supports
`source = "user" | "support"` and an optional `site_id` + `site_label`
target. Untargeted requests omit both site fields so Manage stores `null`.

### SDUC-223 — Comment on issue

`comment_issue(token, id, body)` POSTs the comment; body is required.

### SDUC-224 — Anyone can list / create / comment

The regular-user token is accepted for the read + create + comment
endpoints.

### SDUC-225 — Staff-only actions surface 403 for non-staff

`set_status`, `assign`, `set_priority`, `dispatch_issue`,
`github_push`, `github_refresh` return 403 for regular users.

### SDUC-226 — Missing Bearer → 401

Any endpoint without an auth header returns 401.

### SDUC-227 — Poll cadence

Workspace polls issues every 15s while User or Support is visible.

### SDUC-228 — User "Mes demandes" view

The New Request title receives focus once the sheet is visible, including after
a mode transition or opening from Settings. Later renders preserve the chosen
field. Clean close and explicit discard return focus to the workspace so
keyboard shortcuts continue working (SDTEST-1930, manual native validation).

`render_user_requests` shows the caller's own issues with expand-to-comment
and create composer. The composer exposes a searchable site picker backed by
the signed-in account's Manage directory, defaults to the active site when
available, and offers an explicit no-specific-site choice. User-mode polling
requests `mine=1`. A successful owner-scoped response is authoritative even if
`requested_by` is formatted differently from the account name or email. While
a broader Support cache is still present during a mode transition, the
overview and request list retain the local identity check defensively; another
requester's title must never flash in the User dashboard. In the
New Request sheet, the form keeps its natural height inside the sheet body's
single vertical scroller: at the 600 × 400 window minimum, the title, body,
attachment state and explicit Create action remain reachable instead of the
Composer shrinking and clipping its own footer. In the compact User flow,
both New Request and detail sheets occupy the complete viewport width below
the titlebar; above the scale-aware breakpoint, both keep the 480 px
right-side sheet composition. Every user-initiated New Request close path —
header close, backdrop, and Escape — passes through one dirty-draft guard.
Title, body, AI prompt, pending attachment URL, or attached images keep the
sheet mounted and open a focused confirmation. Continue, confirmation
backdrop, and Escape restore the previous focus without changing any buffer;
only explicit discard or a successful creation may reset the draft. In the
right-side detail sheet, the chronological thread is the only scrollable
region; the reply composer is a non-shrinking footer outside that region and
must remain visible at every reading position. Opening a detail starts on the
latest message when scrolling is actually necessary: a short thread starts
immediately below the fixed identity and grows downward, while a longer thread
scrolls to its bottom without moving the footer.

The detail header gives the complete, non-ellipsized request title its own
primary row and separates it from the thread with a border. The 22 px status
and site chips (status dot, site icon and full customer-facing site name), the
opening age and optional GitHub context wrap together below it. Deletion is
absent from the default chrome and lives behind one round overflow button in a
titled Actions popover. Choosing that menu item still opens the existing
destructive confirmation before any request is deleted. That complete identity
header stays outside the chronological scroller at compact and wide widths, so
opening or reading a long thread can never move its title, state, site, age, or
actions out of view.

### SDUC-229 — Support "Requests" section

`SupportView` gains a `Requests` tab distinct from Tickets, with a
staff bar exposing status / priority / assign / dispatch / github when
the user is `issues_staff`. In the selected-request header, status, priority,
and assignee are compact semantic selectors (colored state dots and an `@`
marker), not decorative filled badges. The title keeps its own line, two quiet
actions remain at the right edge — an explicit, labeled AI summary action and
a horizontal overflow menu — and tenant plus relative update time are one
non-breaking context phrase before optional site/GitHub chips. Every selector
opens as an anchored overlay; the searchable assignee list is height-bounded
and virtualized, so even hundreds of agents never change the header height.
The shared reply composer stays compact at rest and puts attachments plus the
AI suggestion action in its footer. Requests keep the real AI backend/model
picker in the right-hand option slot; they do not invent a destination picker
because the current Issues API has no internal-note field. Tickets use that
slot as a real reply/internal-note popover because their API supports both.
Below 520 logical pixels of viewport height, both selected-detail surfaces use
the same scale-aware short layout: primary title and triage selectors remain,
secondary context and keyboard hints yield their space, and the virtualized
thread retains a non-zero readable viewport above the still-accessible
composer. The shared composer retains one in-memory draft per surface and
record id: text, pending attachments, attachment-panel state, and the Ticket
reply/internal-note destination survive list navigation, section switches, and
mode switches without leaking into another Ticket or Request. Only a successful
send clears that record's draft only if its text, attachments and reply/note
mode still match the submitted content. Edits made while sending and failed
sends preserve the draft; logout clears the whole Support draft session.

### SDUC-459 — A request thread preserves every semantic message state

The Support request detail renders one chronological, virtualized timeline for
the opening message, human comments, status/GitHub/fleet notes, day separators,
rich Markdown (including disabled task checkboxes and code), attachment-only
messages, attributed quotes, external links, delivery/read/failure states,
live typing, an AI suggestion, a local draft, and retry affordance. Message
actions stay contextual and never turn an AI suggestion into a sent reply
without explicit review. Periodic issue refreshes must preserve the reader's
virtual-list position instead of snapping the thread back to its newest item.

The wire contract is additive and future-ready: per-comment `channel`, `quote`,
and `delivery`, plus issue-level `thread_state`, are optional and default empty
so payloads from the current Manage API remain valid. The local demo fixture
contains all thirteen states even while production omits unavailable data.

### SDUC-460 — Dynamic prose uses one secure Markdown boundary

Markdown is rendered only where the value is genuinely free-form prose: the
opening message and comments of Requests/Tickets, both roles in durable AI
conversations, read-only AI summaries/explanations/reviews, the Clippy result
preview, Fleet job prompts/results, Monique conversation/actions,
and managed-site notes. Short previews, names, statuses, errors and control
metadata remain plain text; editable replies/drafts and the Clippy diff retain
their exact source; scripts, terminal output and executable AI payloads retain
their dedicated raw/code renderers.

Every rich surface shares the same security boundary. Raw HTML is ignored,
Markdown images never trigger an automatic network request, and only absolute
HTTP(S) destinations without embedded credentials may become interactive.
`file:`, `data:`, custom/deep-link schemes, relative destinations and malformed
URLs retain their visible label but are inert. A valid link still cannot open
directly: selecting it first shows the shared copy/open panel, with an external
warning unless the parsed host is exactly an Inklura/Bext/ShellDeck ecosystem
domain or one of its real subdomains. The host is parsed, never inferred from a
suffix or query-string occurrence.

Known e-mail plain-text compatibility is handled inside that same boundary.
Outlook/Office signatures received through Postmark may represent a linked
image as `[generated alternative text]<https://destination>`. When the
non-empty bracket label touches a safe HTTP(S) autolink, the conversation shows
only that label as the link text and retains the shared confirmation panel.
Standard `[label](destination)` Markdown, standalone or whitespace-separated
autolinks, unsafe schemes, code and image syntax are not reinterpreted.

Outlook may also leave an inline-image Content-ID marker such as
`[cid:image003.png@opaque-id]` in the plain-text body. Conversation rendering
matches the filename before `@` against attachments belonging to that exact
message: a match becomes a localized pointer to the attachment gallery; a miss
becomes an explicit unavailable-image label. The opaque transport identifier is
never rendered. Ticket, Support-request and User-request threads use the same
presentation adapter, while cached source text and copy actions stay untouched.

### SDUC-461 — External Support titles remain readable without rewriting source data

Ticket subjects and request titles received through Slack may contain mrkdwn
references such as `<https://example.test|incident>` or a bare
`<https://example.test>`. Every title surface in User and Support modes derives
a single-line display label from those tokens: labeled links show their label,
bare links show their URL, and channel or broadcast references keep a readable
`#` or `@` prefix. Unknown angle-bracket content is preserved instead of being
guessed or discarded. This is a presentation-only adapter; the issue title
retained in the cache and sent back to Manage is never mutated.

### SDUC-462 — Support list refresh is visible and consistent

The Tickets and Requests list headers expose the same localized, standard
refresh button with a visible `refresh-cw` glyph. Each control keeps its own
read-only workflow — Tickets refreshes the support queue and Requests refreshes
the issue queue — and merely rendering either header performs no network work.

### SDUC-463 — Support master lists adapt without stealing the detail pane

Tickets and Requests share one responsive master-column contract: 38% of the
available console width, bounded between 280 and 440 scale-aware pixels. Long
subjects gain useful room on standard and wide windows. Below a scale-aware
760 px threshold, the two-pane layout becomes master/detail navigation: the
list takes the whole width until selection, then the detail replaces it and
offers an explicit localized Back to list action. Resizing preserves the open
record. Empty-detail copy is width-contained and never auto-opens an arbitrary
item, which could trigger read or fetch side effects.

---

## 13. Bext Cloud

`crates/shelldeck-core/src/config/bext_cloud.rs`

### SDUC-240 — Config default and connected semantics

`BextCloudConfig::default()` is unconnected. `is_connected()` requires
a non-empty `bext_…` token.

### SDUC-241 — CLI login URL shape

`cli_login_url(port)` targets `…/cli/login?port=…` — **no state param**
(server uses a port-scoped cookie).

### SDUC-242 — Browser connect returns token

`browser_connect_listen(port, timeout)` returns the token from the
redirect on match. Favicon requests are ignored, then the real request
is accepted.

### SDUC-243 — whoami

`whoami(token)` returns the account (superadmin flag included).

### SDUC-244 — List sites (tolerates nulls)

`list_sites(token)` parses the sites list even when optional fields
are `null`.

### SDUC-245 — Create site body shape

`create_site(token, body)` sends the correct shape (name, plan, region).

### SDUC-246 — Site actions (`go_live`, `config`, `destroy`)

Each POST hits the correct path with the site ID and returns the
updated site.

### SDUC-247 — Destroy is confirmed via `AlertDialog`

The Bext view routes destroy through a confirm dialog before firing
the API call (guard against accidental clicks).

### SDUC-248 — Dashboard + admin instances

`dashboard(token)` and `list_instances(token)` parse. `list_instances`
is only invoked for superadmin tokens.

### SDUC-249 — Bext poll cadence

Workspace refreshes bext every 15s while `ActiveView::BextCloud` is
visible.

---

## 14. Bext Instance (single WordPress instance)

`crates/shelldeck-core/src/config/bext_instance.rs`

### SDUC-260 — Instance SDK requests carry `X-Bext-App-Id`

Every instance SDK request carries the configured `X-Bext-App-Id` header.
`list_sites(instance)` GETs `/__bext/sdk/site/list`; the other read and write
operations preserve the same authentication contract.

### SDUC-261 — Create site body shape

`create_site(instance, body)` POSTs the correct shape.

### SDUC-262 — Per-site actions

`get_site`, `go_live`, `config_site`, `destroy_site` hit the right
paths.

### SDUC-263 — Manage-bext connection button targets loopback

`Workspace::manage_bext_for_connection` targets
`http://127.0.0.1` (v1 local loopback). The remote-over-SSH-tunnel
variant is a follow-up (not shipped).

---

## 15. Update client & release pipeline

`crates/shelldeck-update/` + `.github/workflows/` + `cloudflare/update-worker/`

### SDUC-280 — Platform key is `{os}-{arch}` with `macos-*`

`current_platform()` returns `linux-x86_64`, `linux-aarch64`,
`macos-x86_64`, `macos-aarch64`, `windows-x86_64` — **never
`darwin-*`** (contract-critical: manifest, worker, workflow, client
must agree).

### SDUC-281 — Poll cadence hourly

`AutoUpdater::start_polling` fires the first check after a 10-second startup delay and then
every hour. Checks and installation are serialized; an installed update remains
pending restart rather than downloading the same version again.

### SDUC-282 — Release info parses

`ReleaseInfo` parses the Cloudflare Worker JSON contract (version,
tag, per-platform URL + SHA-256).

### SDUC-283 — Download and hash verification

`installer::download_and_verify` streams the archive, computes SHA-256,
compares against the expected hash, and Errs on mismatch (never
installs an unverified binary). Signed manifests must target the current platform
and declare a positive size. Requests have connection/total deadlines and any
failed stream removes its partial archive while preserving the prior destination.

### SDUC-284 — Install replaces binary safely per platform

`installer::install` on Linux/macOS moves-with-rename; on Windows uses
the pending-replace pattern (rename-old-then-rename-new post-exit).
No half-installed state on failure. The Windows `Expand-Archive`
PowerShell invocation doubles single quotes in the archive and staging
paths before interpolation, so an install path containing `'` can
neither break nor inject the command.

### SDUC-285 — Auto-update disabled respects setting

`set_enabled(false)` cancels the poll task and future manual
`check_for_update` no-ops until re-enabled. A development build compiled
without `SHELLDECK_UPDATE_PUBLIC_KEY_BASE64` behaves as disabled even when the
persisted setting is on: it performs no request and shows no misleading
verification error. Official tagged builds still require the key at build time
and verify every manifest signature.

### SDUC-286 — Install scripts serve both platform pairs

`install.sh` covers Linux + macOS (arch-detect via `uname -m`);
`install.ps1` covers Windows x86_64. Both live in
`cloudflare/update-worker/` and are served under `/install.sh`
`/install.ps1`.

### SDUC-287 — Release manifest matches workflow outputs

`.github/workflows/release.yml` produces per-platform asset names that
the worker manifest expects (naming drift is the highest-risk
regression class).

---

## 16. UI helpers (pure logic)

`crates/shelldeck-ui/src/{command_palette,sidebar,workspace}.rs`

### SDUC-300 — Fuzzy match: palette

`command_palette::fuzzy_match(haystack, needle)` returns true iff
every char of `needle` appears in the *lowercased* haystack in order.
**The needle is taken as-is** — the caller
(`CommandPalette::update_filter`) pre-lowercases the query. Empty
needle matches every haystack, including empty. Comparison is by
unicode `char`, not byte, so accented characters (`é`, `à`, `ü`) do
not silently match their ASCII counterparts.

### SDUC-301 — Fuzzy match with indices: sidebar

`sidebar::fuzzy_match_indices(haystack, needle)` returns the **char
positions** in the lowercased haystack (not byte offsets — the
consumer walks a `Vec<char>` at the same index). Case-insensitive on
both sides. Empty needle returns `Some(vec![])` (match, no
highlights); no match returns `None`.

### SDUC-302 — Sidebar site filter

`SidebarView::conn_matches_site(conn)` matches when
`site_filter == conn.site_id` **or** when `conn.site_id.is_none()`
(unbound connections always show).

### SDUC-303 — Command palette rebuild is deterministic

`Workspace::refresh_command_palette` produces the same action list for
the same input state (idempotent — no dupes on repeat calls).

### SDUC-304 — Palette selection preview event

Moving up/down in the palette emits the preview event so the workspace
can flash the target surface without confirming.

### SDUC-305 — Palette keyboard flow

Enter confirms, Escape dismisses, arrow keys move selection, typing
filters.

### SDUC-306 — Sidebar search bar filters connections

`conn_matches_search` matches on alias, hostname, user, group, and tags.
Queries are normalized case-insensitively before fuzzy matching; uppercase
letters must not make a visible connection disappear (SDTEST-1025).

### SDUC-307 — Sidebar resize width bounds

`set_width` clamps within `[MIN_SIDEBAR_WIDTH, MAX_SIDEBAR_WIDTH]`.

### SDUC-308 — Sidebar collapse toggle

`toggle_collapsed` flips the state; when collapsed, the sidebar
renders only nav icons.
On Agents, the top-left titlebar toggle, View menu and Ctrl/Cmd+B control the
session navigator instead of the hidden outer panel. The focused Agents window
also exposes this toggle. Local conversations in narrow windows use an overlay
that dismisses on outside click or session selection; their wide-window navigator
preference, session, draft and execution context remain intact. Other activities
retain the existing rail-and-panel behavior.

### SDUC-309 — Effective app mode

`Workspace::effective_mode()` delegates to the tested role matrix:
logged out → defensive User fallback behind the welcome screen;
regular/customer-admin → forced User; `inklura_support` → persisted
User/Support with Dev clamped to User; super-admin → persisted mode.

### SDUC-310 — Mode and Settings switches preserve active surfaces

Switching between Dev / User / Support hides the Dev surface without
destroying terminal sessions (SDUC-023 must not be interrupted).
Settings is a closable personal surface available in every authenticated
mode. The AI API-key field starts masked, supports explicit reveal/hide, and
keeps its full text viewport with Save/Delete below it at compact and desktop
widths. User/Support expose General, AI, Appearance and About; Dev-capable
accounts additionally expose Terminal and Editor. The shared General tab also
applies that capability boundary to its SSH-session controls: reconnecting
terminal sessions on startup and automatically attaching tmux are absent for a
User/Support-only account. Opening Settings pauses surface-only polling and
closing it returns to the intact current mode.

At 600 logical pixels or less, the fixed Settings rail becomes one compact
horizontal tab bar above a shrinkable, full-width scroll body. Every tab and
interactive control remains reachable; Appearance card groups wrap inside the
available width and About keeps its complete brand, values, and links. Above
the breakpoint the side rail remains. The opaque Settings root owns the two
bottom window corners while floating and leaves them square when maximized.

### SDUC-311 — Toasts respect level

`show_toast` renders Info / Success / Warn / Error variants with the
correct styling and auto-dismiss timer.

### SDUC-312 — Confirm-window-close guards unsaved work

`Workspace::confirm_window_close` returns false (block) when there is
in-flight work (script running, sync in progress) and true otherwise.

### SDUC-313 — Connection form validation

Aliases must be unique; hostname required; port defaults to 22 and
validates via `port_forward::validate_port`.

### SDUC-314 — Port forward form connection picker

Picker shows only connected (or connectable) hosts; disabled when
none. Filtered mouse rows retain their original connection identity even if
outside-click dismissal clears the query before selection. Keyboard selection
uses the same identity, and the committed label shows the actual chosen host
rather than stale search text (SDPATCH-046, SDTEST-1933).

### SDUC-315 — Login form flows

Email + password is the one primary path and submit stays disabled while either
field is empty. Newly opened password fields start masked; explicit reveal/hide
is retained across repaint, and failed sign-in does not change that choice.
Password recovery opens the active Manage origin's public
`/manage/forgot-password` page. SSO, Google, GitHub, and browser-password login
are collapsed under Other methods by default; expanding it preserves their
exact provider routing, with browser password emitting `StartOidc(None)`.

---

## 17. Cross-platform

Applies globally — see [`cross-platform.md`](../../.agents/cross-platform.md).

### SDUC-330 — Path helpers use `dirs::`

No hardcoded `/`, `~`, or backslashes anywhere. Config, data, cache
paths resolve via the platform-appropriate helper.

### SDUC-331 — Browser open helper spawns the right binary

`open_in_browser(url)` shells out to `xdg-open` (Linux), `open`
(macOS), or `start` (Windows). Failure to spawn returns Err (does not
silently swallow).

### SDUC-332 — CI matrix builds all three targets

`.github/workflows/release.yml` builds `linux`, `macos`, `windows`;
one failure skips the release + manifest jobs.

### SDUC-333 — Rust toolchain pin is enforced

`rust-toolchain.toml` pins `nightly-2026-03-06` for the pathfinder_simd
regression. Any PR that changes the toolchain must document the reason.

### SDUC-334 — Keychain works on each platform

SDUC-042 must pass on Linux (Secret Service), macOS (Keychain),
Windows (Credential Manager).

---

## 18. Internationalisation (i18n)

`crates/shelldeck-ui/src/i18n.rs` +
`crates/shelldeck-core/locales/{fr,en}.toml` — governed by
[`.agents/i18n.md`](../../.agents/i18n.md).

### SDUC-400 — `[general].ui_language` persists across restart

`UiLanguage` (`System` / `Fr` / `En`, `snake_case` on disk) round-trips
in `shelldeck.toml`. Absent field parses back to `System` (the
default) — **backward compat with configs written before i18n
landed**.

### SDUC-401 — Locale resolution is French-biased

`resolve_locale(&Fr)` → `"fr"`. `resolve_locale(&En)` → `"en"`.
`resolve_locale(&System)` returns `"fr"` when the OS locale starts
with `fr*` **and also when the OS locale is unknown / not readable**
(product default per AGENTS.md is French, not English).

### SDUC-402 — Locale is applied at startup and on config change

`apply_ui_language` runs once at boot (in `main.rs`) and once per
`SettingsEvent::ConfigChanged` (in the workspace) — `rust_i18n::set_locale`
is process-global; `cx.notify()` follows to repaint every open view.

### SDUC-403 — Missing keys fall back to French, not English

`rust_i18n::i18n!(fallback = "fr")` — a key present only in `fr.toml`
still renders in the UI when the active locale is `en`, and vice versa
never the reverse. Guarantee: no key ever renders as its raw slug.

### SDUC-404 — `rel_time(at_ms)` is fully localized

Relative timestamps ("à l'instant" / "just now" / "il y a 3 min" /
"3 min ago") go through `t!("time.just_now")`,
`t!("time.ago_minutes", count = …)`, `ago_hours`, `ago_days` — no
hardcoded French strings in the view layer.

### SDUC-405 — `t!()` accepts named variable interpolation

`t!("login.device", device = self.device)` interpolates `%{device}`
in the source key. The interpolation contract survives locale
switches; a key without `%{…}` placeholders ignores extra vars
without erroring.

### SDUC-482 — Operational vocabulary stays localized and consistent

Server-owned ticket statuses, request statuses, and priorities never appear as
raw protocol tokens when a newer value reaches an older ShellDeck client; an
unknown value uses a localized generic label. The Dev status bar localizes and
inflects its live connection, port-forward, and running-script counts, and its
labels describe activity rather than stored inventory. A navigation
destination keeps the same localized name in the activity rail, the Go menu,
and the destination title.

---

## 19. Deep links (`shelldeck://`)

### SDUC-406 — `shelldeck://…` URLs parse to typed actions

`DeepLink::parse` turns an OS-delivered URL into a typed variant
(`Assistant`/`OpenConnection`/`SshConnect`/`TunnelStart`/`OpenSite`/`OpenIssue`/
`OpenTicket`/`FleetConfirm`). The scheme is case-insensitive; embedded
UUIDs are validated (bad UUID → `None`); query strings, fragments and
trailing slashes are ignored; unknown verbs and wrong schemes parse to
`None` so the router can no-op instead of guessing. Server-side IDs
(sites/tickets/issues/Monique jobs) keep their original casing.
`FleetConfirm` retains its job id across an asynchronous Fleet refresh and opens
the matching job detail rather than only navigating to the Fleet surface.

### SDUC-407 — Single instance + deep-link hand-off

ShellDeck runs as one process per user session. A second launch (or a
`shelldeck://` link followed while the app is open) forwards its
payload to the running instance over a loopback socket guarded by a
shared token, then exits — never a duplicate window. A stale discovery
file (crashed primary) is taken over by the next launch instead of
stranding it, and a hand-off carrying the wrong token is dropped so a
rogue local process cannot inject links.
The `shelldeck://assistant` payload follows the same authenticated hand-off,
but lands directly in the lightweight companion runtime instead of creating
the full Workspace or revealing the main window.

---

## 20. Recent activity

### SDUC-408 — Durable local activity log

ShellDeck records user-visible activity to a local JSONL log
(`activity.jsonl`) and reloads the newest entries at startup. The log
captures the activity kind, timestamp, message, optional target/action, and
optional detail (for example script exit code). Reads return newest-first,
respect the requested limit, and skip malformed lines so one bad append does
not prevent the app from opening.

### SDUC-409 — Recent activity surface

Dev mode exposes an "Activité" surface with search, kind filters, relative
timestamps, and contextual open actions. Entries can route back to the
matching surface when enough target data is present: terminal, connection,
script, tunnel, support ticket, hosted request, site, Monique, Fleet, or bext.
When Recent AI is enabled, a row can explicitly open the assistant with only
that activity entry and the bounded host directory as context.

Below 1,000 logical pixels the header and search stack, while each activity
entry reserves a multiline identity row above its contextual actions. Long
titles wrap instead of running under the buttons, and variable virtual-list
extents match the compact row height at every UI scale.

---

## 21. Pinned connections

### SDUC-411 — Pinned connections persist and remain connection-scoped

Only connections can be pinned. Their UUIDs and order round-trip through
`AppConfig.pinned_connections`; configurations written before the feature
default to an empty list. The sidebar shows matching pins in a dedicated
top section and exposes pin/unpin as a localized row hover action. Deleting a
connection also removes its stale pin.

### SDUC-412 — Tray quick access connects the selected pinned host

The native tray submenu mirrors the current persisted pins on every desktop
platform. Each menu id embeds
the connection UUID, so clicks route to that exact host even after the list is
updated. Selecting an entry restores ShellDeck and starts the same SSH flow as
the sidebar connection action. Unknown and malformed menu ids are ignored.

---

## 22. Contextual AI assistant

### SDUC-413 — Provider configuration and real connection test

Settings → IA selects one local CLI (Claude Code, Codex, Aider) or API
provider (OpenAI, Anthropic), an optional model, and per-surface opt-outs. API
keys live only in the OS keychain. Codex and Claude Code CLI backends also
reuse their provider-owned subscription login, without requiring a ShellDeck
API key. Settings labels those options and shows sign-in/copy/status guidance;
API billing remains a separate choice and CLI-configured credentials can
override subscription usage. A gated live smoke checks both subscription
methods before completing with API-key environment variables removed.
The assistant affordance remains hidden
when AI or the current surface is disabled, or when a selected local CLI is
not executable. The explicit connection test sends a real minimal completion
and reports the provider/model result, but does not become a per-launch lock.

### SDUC-414 — Contextual drafts never execute automatically

The shared AI sheet receives bounded structured context from Support,
requests, scripts, terminal, Monique, naming, or recent activity. Every call is
explicit and every result remains a draft: ShellDeck never sends a reply,
executes a terminal command, mutates a request, or overwrites a script from an
AI response. In the durable assistant conversation, both user and assistant
message bodies render Markdown structure—including headings, emphasis, lists,
links, code blocks, and tables—while the assistant copy action preserves the
original source text. User messages form right-aligned surface bubbles: short
one-line turns keep a compact width measured from their shaped text, so the
bubble never wraps its last glyph, while long or structured Markdown is
capped at 88% of the reading column and receives a definite layout width so
every wrapped line contributes to the bubble height instead of being clipped.
Assistant responses remain unframed prose laid out at the thread's definite
content width, so a Markdown table keeps usable columns and the scroll height
matches what is painted. Both roles use compact
conversation block spacing without a document-style trailing margin. Compact
headings use a body-relative H1–H6 ramp (1.44× down to 1×) suited to the 480 px
Dock instead of the fixed 32–16 px document typography; ordinary Markdown keeps
that document ramp unchanged. At the Sheet's full 780 px design width, opening
the 240 px history column reduces that definite bubble measure before Markdown
shaping, so long turns remain wholly inside the conversation viewport instead
of extending beneath history. Below that scale-aware breakpoint, history and
conversation are exclusive full-width panels selected by the header button:
the compact conversation never keeps a clipped or unusable history rail. In
that compact Sheet header, actions and task count keep intrinsic width while a
long shaped conversation title receives a Unicode-safe visible ellipsis; wide
headers and short titles retain their complete text. In
the main window, the
right-side Assistant Sheet preserves the floating window's top-right and
bottom-right 12 px `radius_xl`; the complete overlay is clipped once at the
host boundary so no dim-backdrop wedge appears between the panel and those
outer client corners.

### SDUC-415 — AI context and API privacy boundaries

Sensitive named fields are recursively redacted and serialized context is
capped before transmission. Provider system guardrails are sent separately
from untrusted context on OpenAI/Anthropic, and OpenAI Responses requests set
`store=false`. Contexts include a bounded host directory (display identity,
hostname, port, user, grouping, tags, site) so host aliases are understood,
but never include identity-file paths or credentials.

### SDUC-416 — Local CLI isolation

Local AI subprocesses run outside the project by default with tools, project
rules, persistence, MCP servers, repository writes, and analytics disabled
where the provider supports those controls. Claude defaults to the `sonnet`
alias instead of inheriting a potentially expensive user-selected model.

### SDUC-417 — Recently used command-palette actions

With an empty search, the command palette shows up to five commands used most
recently in the current session, newest first, followed by the remaining full
command list without duplicates. Executing the same command moves it back to
the top. A non-empty search ignores sections and filters all available
commands normally.

### SDUC-418 — Integrated AI drafts for Support and Scripts

When the configured provider and matching surface are enabled, Support exposes
explicit reply, summary, and triage actions; Scripts exposes generation,
explanation, and review actions. Reply and script-generation drafts remain
editable; analysis results are read-only, internally scrollable, and adjusted
through guidance plus regeneration. Nothing is sent, saved, or executed
automatically: accepting a reply fills the Support composer, accepting
generation opens the selected script in its unsaved inline editor, and
accepting an analysis copies it to the clipboard. The New/Edit Script form also
offers a compact AI instruction field. Its provider response must validate
against the structured name/description/language/category/body contract before
all five unsaved fields are populated; one corrective regeneration is attempted
for invalid JSON. The selected target and host are never changed implicitly. A
free-form read-only analysis (Support/request summary, script explanation, or
script review) renders as Markdown in both its workflow and task preview.
Structured JSON keeps its dedicated typed presentation, while editable replies,
commands, and script bodies remain raw so formatting cannot alter the payload. A
failed latest execution exposes a contextual correction action using its exact
exit code and output log; accepting opens the corrected body in the unsaved
inline editor and never reruns it automatically. A draft put on hold is
persisted under its distinct capability and target, capped to the latest 100
entries, and restored when reopened.

---

## 23. Launch at login

### SDUC-419 — Autostart uses the native per-user mechanism on every platform

The Settings launch-at-login toggle creates a per-user XDG autostart entry on
Linux, a Launch Agent on macOS, and an HKCU Run entry on Windows. Constructing
the backend must compile against each platform-specific `auto-launch` API;
macOS explicitly selects the Launch Agent path and never falls back to an
AppleScript login item.

### SDUC-420 — Requests expose contextual AI drafts and scripts show changes

When the Issues surface is enabled, the selected request exposes explicit AI
actions to draft a reply, summarize the thread, and propose triage. Accepting
a reply only fills the unsent comment composer; summaries and triage remain
read-only analyses copied explicitly. Every capability keeps a distinct
persistent pending draft. Script generation and correction show a bounded,
scrollable line diff against the current saved body before the user accepts
the unsaved replacement.

---

## 24. Virtualized operational lists

### SDUC-421 — Large request and support lists render only visible rows

User-mode requests, Support requests, and Support tickets use uniform virtual
lists. Loading hundreds of records must construct and paint only the visible
range while preserving filters, selection, row actions, contextual menus, and
scrolling. User-mode requests retain the same four-pixel visual separation
between compact rows and cap their nested viewport at 600 pixels, matching the
existing virtualized sites list.

---

## 25. AI-assisted request creation

### SDUC-422 — AI prepares but never submits a new request

When Issues AI is enabled, the New Request sheet accepts explicit instructions
from an AI panel that is collapsed by default and asks the configured provider
for a validated JSON draft containing title, structured description, and
priority. Existing form values and the bounded host directory are context only.
Valid output replaces the local unsent form fields; malformed output receives
one schema-repair attempt. Closing the sheet collapses the panel, invalidates
the pending response, and neither generation nor insertion creates the request.

### SDUC-423 — Staff explicitly applies structured AI triage

From the selected Support request, staff may ask AI for a strict triage proposal
containing an optional supported priority, an optional exact agent email, a
rationale, and bounded next actions. The review shows current and proposed
values. Applying is a separate explicit action and revalidates staff access,
request identity, schema, and agent availability before sequential API writes.
Non-staff users never see the applicable triage action. Tags remain excluded
until the Issues API exposes a dedicated mutation.

### SDUC-424 — Support conversion opens an unsent request draft

Converting a Support ticket switches to the New Request sheet with title and
description prefilled and source set to `support`. The user may edit or use AI,
and only the existing Create action sends the request. Closing the sheet resets
the source so a later ordinary request remains `user`.

### SDUC-425 — Terminal output becomes a bounded unsent request draft

With diagnostic context available, the Terminal AI toolbar can open New
Request with session, working directory, and the current selection or latest
120 visible lines. The draft source is `shelldeck`; no command runs and no
request is created until the existing Create action is confirmed.

### SDUC-426 — AI proposes reviewable entity names

When Naming AI is enabled, the Script form, Terminal toolbar, Tunnel form, and
New Request sheet expose a visually consistent AI naming action. The provider
receives only the current entity context plus the bounded host directory and
must return a strict one-line JSON name of at most 80 characters. The shared
workflow previews the proposal; only Accept updates the still-local field or
session title. Cancelling, closing, or losing the original target changes
nothing and never saves, creates, connects, or executes an entity.

### SDUC-427 — AI actions require a typed plan and separate confirmation

An executable AI result remains a draft after generation and after the normal
Accept/Insert action. Execute or Send creates an in-memory `AiActionPlan` with
the exact target, action kind, risk, provider/model, timeout, and payload, then
opens a second confirmation dialog showing what will affect the real system.
The final click revalidates target and permissions. Terminal commands target
the exact active session; generated/fixed scripts run without saving; Support
replies, Monique sends, and Fleet dispatches reuse their existing service clients.

### SDUC-428 — Confirmed AI actions are stoppable and safely audited

Confirmed script executions reuse the existing Stop control and are forcibly
stopped after 30 minutes. Completion, failure, manual cancellation, and timeout
remove the action-specific tracker so stale timers cannot affect later runs.
Network actions retain their bounded client timeouts. Durable activity entries
record action ID, capability, kind, risk, target, provider/model, timeout, and
status, but never command bodies, replies, prompts, terminal output, or secrets.
Terminal submission is audited as submitted; completion remains observable in
the PTY and is interrupted manually with Ctrl+C.

### SDUC-429 — AI tasks remain visible outside their originating workflow

Integrated AI generations and confirmed actions appear in a shared Tasks tab
inside the assistant sheet. The durable task state distinguishes generation,
ready and pending drafts, confirmation, execution, application, success,
failure, and cancellation. Legacy persisted drafts load as pending tasks.
Actionable tasks contribute to the titlebar assistant badge; a task can reopen
its exact workflow or target, and active Terminal/Script actions reuse their
existing Stop path. A generation completed after its workflow closes produces
one in-app result notification. Restarted active states become cancelled rather
than pretending that a lost process or request is still running. The system
tray exposes a localized running count limited to `Generating` and `Executing`;
confirmation waits and ready drafts do not inflate it. Selecting that indicator
shows the existing single-instance Dock directly on its Tasks tab without
revealing the main window. Every desktop backend updates the count live on the
thread that owns its native menu.

### SDUC-430 — Executable AI capabilities obey persisted autonomy policies

Settings exposes `Prepare`, `Confirm`, and `Automatic` policies for Support
send, Support triage, Terminal execution, Script execution, Monique dispatch, and Fleet dispatch;
surface toggles remain the single disabled state. Older configurations default
every executable capability to confirmation. Preparation hides or blocks the
final executable action. Automatic skips the second dialog only for low or
moderate risk; high-risk Terminal, Script, and Fleet plans always require the
dialog. The exact effective policy is frozen into `AiActionPlan`, target and
permissions are still revalidated, and redacted audit metadata records the
autonomy used without recording executable content. A capability the current
desktop cannot support (today `clippy_replace_selection`, until a production
desktop context provider lands) shows a disabled, localized "not available on
this desktop yet" row instead of autonomy level buttons — an unreachable
capability must never offer an `Automatic` setting — while its config field
stays parsed and persisted for forward-compat.

### SDUC-431 — Terminal diagnosis produces bounded executable steps

Terminal diagnosis returns a strict structured plan containing a concise
summary and one to five distinct steps. Core validation accepts only bounded,
read-only commands from an explicit executable and subcommand allowlist; shell
operators, elevation, mutation, continuous follow modes, and duplicate steps
are rejected. The workflow renders each command and explanation separately.
Running a step revalidates both the command and exact active terminal session,
then stages a high-risk Terminal action, so confirmation remains mandatory
under every autonomy policy. A full plan may advance step by step only after a
deduplicated `OSC 133;D` completion event; missing shell integration is framed
by ShellDeck, non-zero exit stops the sequence, output is bounded, and Ctrl+C
remains the stop path.
The completion generation stays monotonic across a terminal reset, so an
already attached observer can still detect the next command's completion.

### SDUC-432 — Requests and Support tickets accept image evidence through every desktop path

The New Request, request-comment, Support request-comment, ticket-reply, and
internal-note composers accept up to five PNG, JPEG, or WebP images (9 Mo each,
leaving multipart headroom below Bext's 10 MiB request cap) from an image URL, the native file picker,
Ctrl/Cmd+V, drag-and-drop, or the platform's interactive area capture. Local
drafts show a removable preview and are not uploaded until submission.
On Linux, an area capture needs no extra package: ShellDeck tries the
xdg-desktop-portal Screenshot interface, then GNOME Shell's own area selector
(holding the allow-listed `org.gnome.Screenshot` bus name only for the call),
then `gnome-screenshot`, `spectacle`, ImageMagick `import` or `grim` + `slurp`.
When none answers, it shows an OS notification asking for Print Screen and
picks up the new screenshot from the XDG Pictures directory (90 s window).
Cancelling the selector is a cancellation, never an error.
An area capture opens a native annotation editor before it becomes a draft,
with freehand, arrow, rectangle, text, undo, clear, and color controls; saving
exports a PNG while cancelling preserves the unedited capture.
ShellDeck obtains a short-lived, single-use, issue-scoped ticket from Manage,
uploads the bytes directly to Inklura Share, and sends only opaque receipts
back to Manage. Manage validates tenant and issue scope before persisting
structured attachments. Request and comment attachments remain visible to
User and Support surfaces and are mirrored as image links to GitHub/Monique.
Ticket attachments remain structured in the helpdesk thread and their Share
viewer links are routed to the originating email, livechat, Manage, or SMS channel.
Issue uploads never appear in the uploader's personal Share gallery.
The shared image lightbox preserves the floating window's outer radius and
becomes edge-to-edge with square corners only while the window is maximized.
The full-window capture annotator follows the same corner ownership contract.
After publication, request owners and internal staff can permanently delete an
image from the native gallery after a destructive confirmation. Manage removes
the thread reference and uses a short-lived, single-use scope capability so
Share deletes only the blob belonging to that exact request or Support ticket.

### SDUC-433 — Multi-line inputs behave like native textareas

Every multi-line Input uses its wrapped visual layout for cursor movement and
selection. Up/Down retain the preferred visual column, Shift+Up/Down extends
the selection, and Home/End move to the current visual line edges. Selections
remain visible across hard newlines and soft wraps. When `max_rows` caps the
field, mouse-wheel scrolling moves through the whole value and keyboard
editing scrolls the internal viewport to keep the caret visible instead of
growing the surrounding screen or typing off-screen.

### SDUC-434 — The tray opens one standalone AI Dock

Inside the main window the Dock is reached from the Go menu (« Dock IA », for an account with the Dev capability or a ready AI backend), the global shortcut and the tray; the titlebar has no Dock button since 2026-11-16.

The tray icon opens the complete native dropdown, including Assistant, Clippy,
sharing, main window, palette, character controls, pinned hosts, counters and Quit.
Clicking the icon never substitutes a direct Assistant action. For an
authenticated account, selecting Assistant creates, shows and focuses one Dock
without making the main ShellDeck window visible. A
logged-out invocation reveals the mandatory login surface instead. On desktops
that allow window positioning, the first invocation slides a 480 px panel in
from the right edge of the primary monitor's usable work area (excluding
system bars). A draggable titlebar can detach it into a shorter, fully rounded,
resizable window with minimize/maximize/hide controls. The attached panel
rounds only the two exposed corners; docking to the left mirrors the frame.
Left/right controls dock on the current monitor, and a monitor menu chooses
either edge of any connected display. Native desktop edge tiling also updates
the frame. Dragging a detached window between monitors remains native.
The full-height 56 px activity rail and conversation column sit below the
shared window titlebar, which is available in Chat, History, Tasks and Clippy.
The conversation header names the thread without duplicating close controls.
Repeated invocations reuse the existing
Dock rather than creating duplicates. Closing the Dock hides it and keeps an
in-flight request alive. Reopening it re-prepares the same Global context
*without* invalidating the pending request gate — the reply still lands with
its loading state intact — while a genuine surface/title switch still
invalidates the gate and drops the stale reply. It inherits ShellDeck's UI font and scale, uses a
bounded context and exposes an explicit action to reopen ShellDeck.
Accounts authorized for Agents use the same retained AgentConsoleView, session
library, provider/model/access choices, drafts and Workspace runtime in Chat.
Only one window or workspace pane hosts that console at a time; the main view
provides Continue here while the companion owns it. New and History operate
on the Agents library without starting a provider. Closing/reopening or moving
the host does not cancel runs or replace request routing. Role loss removes
that binding immediately. Legacy helper conversations remain in a separate,
read-only Archive. Clippy and contextual workflow tasks retain their existing
opt-in AiConfig and AiClient execution paths. Accounts without Agents access
keep that contextual helper and its configuration requirements.
The independent `AiCompanionController` owns these legacy helper completions
and forwards contextual workflow actions to Workspace; shared Agent chat uses
Workspace's canonical runtime. When startup was deferred, the first invocation
initializes Workspace to validate the authoritative session before hosting chat. `CompanionRuntime` retains the Dock and palette
window handles and owns global-shortcut routing, so repeated invocations do
not depend on scanning or constructing the main application surface.
The enabled-by-default global shortcut toggles that same single Dock from any
application: Ctrl+Shift+Space on Windows/Linux and Cmd+Shift+Space on macOS.
After hiding, subsequent invocations retain its current position and docking
state instead of moving it to the pointer's monitor. The close control animates
it out; Escape remains available to shared Agents dialogs and navigation, while
legacy helper Escape also hides its window, preserving in-flight requests; reopening during that
animation cancels the pending hide. Attached panels also hide on focus loss;
floating windows stay open when focus moves to another app.
Wayland owns top-level placement and does not report a primary monitor. There,
the assistant opens as a normal floating window, with native dragging, resizing
and compositor edge snapping; explicit placement controls are disabled with
an explanation. It does not claim an exact initial monitor or edge placement
that the compositor cannot provide. Reduced-motion preferences skip sliding.
On Wayland, both startup shortcuts are submitted together through one XDG
Global Shortcuts portal session; accepted `Activated` signals route through
the same runtime IDs as native backends. Portal absence, user refusal, or an
empty accepted set is non-fatal and leaves the tray path available.
Changing either global-shortcut toggle in Settings registers or unregisters
that shortcut immediately without restarting ShellDeck. The runtime tracks
successful registrations, avoids duplicate work for unchanged settings, and
can retry a failed registration on the next enable/sync transition.
Each shortcut can be captured independently and persists in GPUI keystroke
syntax; old configs receive platform defaults. Capture requires Ctrl, Alt,
Cmd, or Super, rejects a duplicate Dock/palette combination, supports reset
to default, and applies immediately. Settings shows disabled, applying,
active, portal-pending, conflict, and native error states. Wayland portal
acceptance or refusal replaces the pending state asynchronously.
Following `shelldeck://assistant` creates or focuses this same Dock
idempotently: an already visible Dock stays visible instead of being toggled
off, and the main ShellDeck window remains hidden. Every visible tray label,
including zero/one/many counter forms and the empty pinned-connections row,
follows the selected French or English UI locale. A live language change
republishes the tray snapshot so every desktop backend updates the native menu
immediately. Counters and pinned connections rebuild the same immutable GPUI
native-menu snapshot on its foreground executor. Informational counters and
signed-out session actions are native disabled labels, while command dispatch
independently rechecks authentication. Linux uses GPUI's
StatusNotifierItem/`ksni` backend without GTK or AppIndicator; its
service-thread events are marshalled back to the GPUI foreground executor
before application dispatch. The Dock header and rail toolbox use keyboard-focusable controls
with visible localized names or tooltips; Escape remains an explicit hide
action. On macOS, the tray uses a dedicated
36 px black-and-alpha Monolith mark as an AppKit template image, so the system
controls its light, dark, pressed, and accessibility appearance. Linux and
Windows retain the colored app icon.

### SDUC-435 — Companion startup never strands an invisible process

`companion.start_hidden` keeps the main ShellDeck window hidden on startup only
when the system tray was created successfully. The default remains a visible
start for old and fresh configurations. If the tray backend is unavailable,
ShellDeck ignores the hidden-start preference and opens its main window so the
process is always recoverable. On Windows, an Explorer restart authoritatively
re-adds the retained icon; a failed re-add makes tray availability false rather
than claiming a notification-area entry that no longer exists. Tray and
deep-link show actions explicitly show
the hidden window before activating it. A hidden start initially owns only a
lightweight `CompanionRoot`: it does not construct `Workspace`, its views or
its pollers until a tray, deep-link, palette, Dock or task-target command needs
application state or authoritative authentication. After that gate, the
standalone AI Dock, including the `shelldeck://assistant` route, is served by
the companion controller
and is not such a command. SSH config parsing and the connection
store are deferred to that first Workspace demand; configured startup Cloud
Sync begins afterward on the background executor instead of blocking process
startup or the UI thread. When `tray.close_to_tray` is enabled, both the native window-close
request and ShellDeck's custom titlebar × hide the main window without shutting
down the workspace or tray.

### SDUC-436 — The global shortcut opens only the standalone command palette

With the main ShellDeck window hidden, Ctrl+Alt+Space on Windows/Linux or
Cmd+Alt+Space on macOS opens one borderless command-palette window with the
search input focused. Repeated triggers reuse and toggle that window. Escape
and command confirmation hide it, as does moving focus to another window. The
palette is centered on the display containing the pointer and migrates between
displays on its next invocation. Commands that navigate ShellDeck reveal the
main window after selection; background commands can complete without showing
it. Labels, icons and shortcut hints remain contained at the minimum palette
width. Linux/Wayland registration failure remains non-fatal and the tray entry
opens the same standalone palette. The search field exposes a localized
accessible name and keyboard description. Up/Down and Tab/Shift+Tab wrap
through results, Home/End jump to the edges, Page Up/Page Down move by a bounded
page, Enter activates the selected command, and Escape dismisses the palette.

---

## Retired use cases

*(none yet)*

---

## 26. Workspace Git status

### SDUC-437 — Compact Git status

When ShellDeck runs inside a Git repository, the status bar displays the
current branch and counts staged, modified, and untracked paths. Collecting
that snapshot uses a single porcelain-status invocation and pauses while the
main window is hidden in the tray. This technical chrome is rendered only for
an authenticated Dev workspace: User, Support and the mandatory welcome screen
do not reserve its 28 px footer. Hiding the element does not destroy its state
or disable updater events; important updater results remain available through
the shared toast channel.

---

## 27. Embedded icon integrity

### SDUC-438 — Reachable icons and Monolith motions render instead of blank slots

Every named Lucide icon selected dynamically by ShellDeck's AI actions and
shared Alert variants is present in the curated asset directory and registered
in the binary asset source. Contextual Monolith WebP motions used during AI
generation and on terminal/site empty states follow the same contract. Missing
assets or non-WebP study exports must fail a unit test instead of silently
rendering an empty fixed-size slot in the interface.

### SDUC-439 — Only unexpected SSH transport loss produces an OS notification

Each primary SSH terminal reports an explicit lifecycle result to the
Workspace. Closing its tab and exiting the remote shell normally update the
connection state without an OS notification. A transport that disappears
without EOF, channel close, or an exit status is treated as unexpected: the
connection leaves its active state, the tray counter refreshes, and—when the
existing SSH notification preference is enabled—the OS notification names the
exact connection. Another live tab for the same connection keeps the shared
sidebar status connected. Notification copy follows the selected French or
English locale.

### SDUC-440 — User and Support modes have a real home

User mode opens on an Accueil tab summarizing available sites and open
requests. Sites and Requests remain the adjacent primary tabs instead of being
duplicated inside the page; the single quick action opens the distinct new
request composer. Its three most recent requests open directly from the
dashboard, while a compact status card exposes the Manage session, active site,
synchronized directory, and a manual sync action. A dashboard-specific network
illustration with a contrast gradient gives the page a clear identity without
reducing the readability of those operational cards. At 600 logical pixels or
below, the banner gains enough height for the localized copy and narrows its
padding while keeping the counter, title, subtitle, artwork, and ShellDeck mark
inside distinct safe zones; the wide composition remains unchanged above the
breakpoint. In Mes sites, choosing a site is explicitly labelled as selection
rather than activation. Every row also offers separate public-site and
Manage-page destinations; a host without a scheme becomes HTTPS, while
non-HTTP(S) or credential-bearing URLs stay inert.
Search emptiness is derived from both the unfiltered directory and the current
query. A query that matches none of an otherwise populated directory names the
query, offers only a clear-search action, and restores the full directory when
cleared. Manage and synchronization actions remain exclusive to a genuinely
empty account.
The account strip shares the User tab row: the tabs on the left, then the
avatar, display name, role badge, Open Manage and an icon-only synchronize
action on the right, so no full-width card sits above the tabs. At 600 logical
pixels or below only the avatar and both actions remain beside the wrapping
tabs (the e-mail stays in Mes informations). The breakpoint follows UI scale;
a long display name truncates with an ellipsis instead of pushing the actions
out or collapsing into vertical glyphs. On Accueil the two counters are
one-line shortcuts that open Mes sites and Mes demandes. The banner is 104 px
tall from 1100 logical pixels, where its subtitle fits on one line, 132 px
below that and 136 px at the compact breakpoint; below 1100 the quick actions
sit in one row under their title instead of a tall right-hand column. Mes informations flows its
cards two per row when the window is wide enough. Support ticket and request
filters carry their count inside the chip ("Ouverts 2").
The same breakpoint gives compact site and request rows two explicit levels:
the site identity or request title remains above, while actions or metadata
move below. A title that still exceeds its full row uses an ellipsis only
because opening it exposes the complete value in the fixed detail heading.
Their virtualized slots preserve a fixed 4 px interval,
and request badges, counters, and relative dates retain an explicit 8 px
separation instead of depending on component-internal padding. Above the
breakpoint, the original single-line rows remain unchanged.
The tab row with its account strip forms fixed shell chrome while each tab
owns the remaining scrollable height. In Mes sites, the section title and live
search also stay outside the virtualized directory, so scrolling hundreds of
rows never removes the current-page identity, filter, or routes to another
User section.
Every actionable User control participates in one keyboard sequence. Shared
labelled and icon-only buttons expose the same theme focus ring without moving
their geometry; rich request rows preserve their information layout through a
single keyboard-action wrapper with the identical treatment. Tab and Shift+Tab
therefore reach account shortcuts, tabs, site destinations and selection,
wp-admin/Manage areas, recent requests, and the main request list. Enter and
Space activate the focused action through the native GPUI click path, while a
mouse click does not leave a misleading keyboard-focus ring behind.
Support mode opens on its own Accueil tab with open,
SLA-risk, unassigned, and hosted request counters. Every counter is a route,
not decoration: it opens the matching Tickets/Requests queue after clearing
stale search and advanced constraints so the visible rows agree with the
announced count. The Support payload's reported all-ticket total is reconciled
against the received list length before presentation: an omitted, zero, or
stale-low count can never make the home, Tickets tab, header, and All filter
announce fewer tickets than the rows already available. The home also exposes
up to four actionable tickets ordered by
SLA risk, urgency, missing owner, then recency, plus the four most recently
updated visible requests; selecting either kind opens its real detail. The
action banner says « Commencer le triage » while the list it introduces is
named by its contents, « Urgences et non attribués », so two adjacent blocks
never present different roles under the same heading. Its greeting addresses
the team directly (« Bonjour, équipe Support ») instead of presenting it with
an article.
Operational lists remain separate tabs. The first-run tour that follows a
sign-in is role-aware in its own right — see SDUC-481.

### SDUC-481 — The first-run tour is built for the mode the account lands in

The post-login tour is three sequences, not one. The run is chosen from the
mode the account actually lands in (`Workspace::effective_mode`): User gets
welcome / request / follow / ai, Support gets welcome / prioritize / context /
ai, Dev gets welcome / terminal / scripts / tunnels / ai. A customer is never
shown a terminal, and platform staff are never taught to file a request.

A closing mode-switching slide is appended only when `allowed_modes` holds more
than one mode, and it carries the artwork of the highest surface the account can
reach — `dev-06-modes` when Dev is reachable, `support-05-modes` otherwise. Its
bullets enumerate the modes that account can actually reach, so the tour never
advertises a surface the user would find missing. Run and capability are
independent: a super-admin sitting in User mode gets the User run closed by the
Dev-accented modes slide.

Shortcuts no longer own a slide. The last slide of every run ends on a strip
that lists the palette and settings bindings for everyone, plus the terminal and
sidebar bindings only for a Dev-capable account.

Every slide carries role-aware artwork from
`assets/images/onboarding/role-aware/`, embedded and listed in `main.rs`, and
resolves its own `title` / `intro` / `media_caption` plus a title/body pair per
bullet in both locales. The card always occupies 90% of the window height,
regardless of the current slide. Its body is the only elastic scrolling row,
so the footer stays reachable on the longest run and Previous / Next / Finish
never move under the pointer while stepping through a run.

Artwork is composed for its actual 560×200 display size, not for the 1120×400
export canvas: dense product screens crop to one readable interaction. Number
badges stay above the runtime caption gradient rather than competing with its
bottom-left label.

---

## 28. Application chrome

### SDUC-441 — Every Workspace-drawn surface scales with the App Font Size

The App Font Size setting drives the window rem size, and the surfaces the
Workspace renders itself — User mode's home, the pre-login welcome screen, the
titlebar chrome, and the account / site / mode dropdowns — grow and
shrink with it exactly as the child views (sidebar, Support, Settings,
Dashboard) already did. Genuine device-pixel call sites stay absolute: the
window client inset, the rem size itself, box-shadow geometry, window-edge
resize hit-testing, and the sidebar width the terminal grid is offset by.

### SDUC-442 — An application menu row is available in every mode

A File / Edit / View / Go / Terminal / Help row sits inside the titlebar in
User, Support and Dev, and on the pre-login welcome screen. Its contents follow
the account: logged out it offers only sign-in, quit, interface zoom, command
palette, documentation and menu recovery;
User mode omits every SSH, terminal and staff-console command; the staff
consoles (Monique, Fleet) appear only when both the capability and the
configuration are present. Commands route through the same handler the command
palette and the keyboard shortcuts use. The row can be hidden from View → Menu
Bar; the preference persists without changing the content height. In Dev mode,
a sidebar toggle sits before the menus and follows the same Ctrl+B action.
Below 1000 logical pixels (including interface scale), one Menu trigger exposes
the same authorized commands grouped by their original menus. Its dropdown
scrolls within the viewport, preserving shortcuts and toggles without clipping
Terminal or Help behind account/window controls. Wider windows keep the named
menu row. Mode chip and palette labels follow the selected interface language.

### SDUC-443 — The Dev sidebar is an activity rail plus a contextual panel

Dev mode shows a fixed-width icon rail listing the navigation sections that
have a contextual panel behind them, with the active one marked, Settings
pinned to the bottom, and connected-host / open-tab counts carried as badges.
Destinations without a panel — Monique, Fleet, bext Cloud — are reached from
the Aller menu and the command palette rather than taking a rail slot.

The rail keeps the ShellDeck mark small and monochrome so it does not compete
with navigation. The selected activity has a filled tile, outline and side
marker; a divider separates primary work from secondary tools. Every glyph has
its localized label in a tooltip, and Recent Activity uses the same clock icon
as the Aller menu rather than an ambiguous pulse trace.

Dev opens directly on Agents, the first rail entry. The Connections activity
and its Dashboard view are retired (SDTEST-2910): saved hosts are reached from
the Agents target picker, the quick-connect form and the terminal, and the
`shelldeck://open/connection/<uuid>` link lands on Agents. No activity keeps a
contextual panel, so every activity uses its main surface at full width. The current rail and retirement behavior are specified in SDUC-567;
retained workspaces are reached through Agents.

The rail is unconditional: no state renders the Dev sidebar without a
navigation surface, and there is no setting to hide it. The panel collapses
independently via the sidebar toggle, leaving the rail. The terminal grid is
offset by whatever is actually on screen, for both panel collapse and
panel-less activities.

At the 600 × 400 minimum window size, only the activity group scrolls: the
ShellDeck mark remains fixed above it and Settings remains pinned below it.
Selecting a clipped activity from another navigation surface scrolls that rail
entry into view. Application and context menus are bounded to the live viewport
and scroll vertically; the Aller menu marks the current Dev destination and
automatically reveals that row when opened.

The panel header names the active activity, so the list below it does not
repeat that name as its own section header.

The Dev status bar follows the same compact vocabulary. Its three live activity
counts render as distinct semantic Lucide icons plus numbers; hovering each
20-pixel target reveals the complete localized meaning. Below the compact
breakpoint, branch, palette hint, and default version metadata disappear. On a
wide layout the Git branch is positioned at the geometric center independently
of the left counters and right metadata, so either side can grow without moving
or gluing it to a neighbor.

The main Sites and Scripts surfaces also preserve this navigation contract at
narrow Dev widths. Sites uses contained full-width cards and replaces the list
with one fully scrollable detail view; Scripts shows either its full-width
master list or the selected editor with an explicit return action. At wide
widths their table and side-by-side master/detail layouts remain unchanged.

The Dev status bar follows the same scale-aware containment rule. Below 800
logical pixels it keeps the three live activity counters, hides the secondary
Git branch, palette hint, and default version, and still gives an update or
notification the remaining bounded space. Wide windows retain the complete
metadata row.

### SDUC-444 — A global shortcut that cannot register says why

A global shortcut whose registration is refused reports it instead of looking
like a shortcut that merely "rarely works": once as a toast on the transition
into failure, and durably as a status badge next to the combination in
Settings. Repeat publications of the same failure stay silent, and the two
shortcuts report independently. A missing Wayland Global Shortcuts portal is a stable
desktop capability: it remains explained in Settings without duplicate startup toasts.

The reason reaches the user in their own language when it is one ShellDeck can
explain. A Wayland session whose portal stack does not implement
`org.freedesktop.portal.GlobalShortcuts` cannot grant a global grab to any
application at all, so that case is named as the environmental limitation it
is rather than forwarded as the ashpd/D-Bus sentence. Platform errors ShellDeck
cannot interpret still reach the user verbatim.

The status the Workspace shows is the current one, not the one that existed
when the process started. A portal answers asynchronously and a tray-mode
launch (`start_hidden`) has no Workspace to receive that answer, so the first
window to open is seeded from the live registration state.

---

## 29. Assistant routing and typed workflows

### SDUC-452 — The assistant can prepare a real request form

When the latest chat message explicitly asks ShellDeck to create or prepare a
new customer request, the provider returns a strict routed request draft.
The main Assistant sheet and the standalone Dock both open the existing New
Request sheet with title, description, and priority prefilled. The conversation
records a clear acknowledgement, while the existing Create button remains the
only operation that submits the request. Questions, explanations, quoted
instructions, malformed routing output, and ordinary chat continue through the
normal Markdown response path.

### SDUC-453 — Assistant shortcuts declare whether they send or prefill

Every contextual Assistant shortcut has an explicit interaction mode. Actions
that are complete from the current context submit immediately into the
conversation. Actions that require the user to provide an objective — Script
Generate, Script Convert, Terminal Command, and Create Request on Issue or
Terminal — insert a localized, editable fill-in template and focus the composer,
without creating a conversation message or starting an AI request.
Context-complete analyses such as Summary submit immediately. Chat Triage uses
a readable analysis prompt; the strict JSON prompt remains reserved for the
typed triage workflow. Since the 2026-08 empty-screen redesign the shortcuts
render as uniform tiles: there is no per-mode tooltip and no button-variant
visual code. The submit-versus-prefill distinction is behavioral only, pinned
per surface by SDTEST-1429.

### SDUC-454 — Natural-language actions reuse typed ShellDeck workflows

An explicit conversational instruction can open the existing unsaved Script
form and generate its draft, prepare a command for the currently active
Terminal workflow, draft a reply for the selected Support ticket, stage a Monique
dispatch behind its existing confirmation, or navigate to one visible hosted
request by exact ID/title or an unambiguous partial match. The assistant never
executes a command, saves a script, sends a reply, or dispatches to Monique by
itself. Missing, stale, unauthorized, or ambiguous targets stop at a localized
warning instead of being guessed.

---

## 30. Clippy assistant and desktop characters

### SDUC-445 — Clippy transforms explicitly supplied clipboard text

The AI Dock (tray → rail), the command palette ("Ouvrir Clippy" via the
`OpenClippy` action, shown only when a usable backend is configured and the
Clippy surface is enabled), and a Clippy header pill in the main assistant
Sheet can all open the dedicated Clippy surface. The Sheet pill mirrors the
tasks pill and toggles Chat↔Clippy; it stays visible while on Clippy even if
the capability drops, so the route back never vanishes. Clipboard text
enters ShellDeck only after the user presses **Use clipboard** or pastes it into
the source field. Rewrite, translate, shorten, summarize, explain, draft reply,
and custom operations use the configured AI backend. The response remains a
reviewable draft with a secure Markdown preview, a raw line diff and explicit
Edit, Regenerate, Copy, and Cancel controls. Preview rendering never changes
the exact source used by Edit/Copy/replacement. Clippy is an opt-in AI surface
and is disabled by default.

### SDUC-446 — Desktop context is bounded, untrusted, and replacement-safe

Clippy delimits application text from trusted instructions, redacts common
credential forms, blocks password-role selections, and bounds source, result,
instruction, and screenshot metadata. Logs and durable audit details retain
only operation and size metadata, never source or generated text. A native
selection replacement can proceed only when the adapter still reports the same
window, identity, and text that produced the reviewed result. Unsupported,
closed, permission-denied, and stale targets preserve Copy as the fallback.

### SDUC-447 — The selected companion character persists everywhere

Companion settings offer no character plus Clippy, Shelly, Spark, Byte, Orbit,
and Nox with real embedded previews. Character, motion preference, scale,
desktop enablement, roaming level, window-climbing preference, and multi-screen
preference persist in `[clippy]`. Unknown future character IDs fall back safely
to Clippy. The selected mascot appears as an independent desktop character
without being embedded in the AI Dock, and updates without requiring a restart.

### SDUC-448 — Desktop roaming is transparent, interactive, and event-driven

On X11, Windows, and macOS, an enabled desktop character uses one transparent,
no-focus pointer-enabled overlay and native top-level window movement. A
fixed-step simulation caps catch-up, clamps positions to available platform work areas,
preserves fractional refresh time and landing events across catch-up steps,
stops animation-frame requests at rest, and wakes from one-shot timers for
occasional or playful actions rather than polling continuously. When enabled,
multi-display routing cycles through connected displays and recovers after
monitor changes. Windows and macOS use per-display taskbar/dock-aware work areas;
X11 currently applies the root EWMH `_NET_WORKAREA`. Active GPUI drag
delivery and inside/outside release handling keep interaction alive even when a
magnetic preview moves the native overlay away from the pointer. Tray actions
pause/resume movement and return the character to a safe screen corner.

### SDUC-449 — Unsupported desktop capabilities degrade honestly and safely

Wayland does not permit reliable arbitrary top-level positioning, so ShellDeck
does not fake roaming there: it keeps the desktop character disabled and reports
the platform limitation in Appearance. System motion honors the OS reduced-
motion preference; Reduced/Off motion and Still roaming request no continuous
frames. Overlay creation or native movement failures pause the character
without stealing keyboard focus, and Windows overlays use non-activating native
styles and show paths. External-window climbing is used
only when the platform geometry provider can supply eligible visible window
edges; invalid, minimized, fullscreen, and desktop surfaces are excluded. The
X11 external-window filter is at parity with the Windows
(`WS_EX_TOOLWINDOW`/owned) and macOS (layer-0) filters: EWMH
`_NET_WM_WINDOW_TYPE_{DOCK,MENU,TOOLBAR,TOOLTIP,POPUP_MENU,DROPDOWN_MENU,
SPLASH,NOTIFICATION,UTILITY}` windows and windows with `WM_TRANSIENT_FOR` set
are never climbable (SDPATCH-113). The X11-vs-Wayland decision follows GPUI's
own compositor detection (`companion_desktop::is_x11_session`, backed by
`gpui::guess_compositor()`); `XDG_SESSION_TYPE` is no longer consulted
anywhere in the `shelldeck` crate, so pointer coordinate-space math always
agrees with the backend GPUI actually connected with. An
X11 backend can observe X11 and XWayland clients only. Native Wayland windows,
including browsers or messaging apps using their Wayland backend, are not
presented as climbable because GNOME and other compositors do not expose a
standard permitted global window-geometry API.

### SDUC-450 — Character selection is discoverable and immediately visible

Authenticated users can open the character cards directly from the File menu,
command palette, or native tray instead of finding them below unrelated theme
controls. The targeted route opens Appearance with the six mascot previews at
the top. Choosing any mascot enables its desktop runtime immediately; choosing
None disables it. The separate motion, size, roaming, window-climbing, and
multi-monitor controls remain available directly below the cards.

### SDUC-451 — The desktop character responds directly to the user

The selected mascot is rendered only in its transparent desktop window, never
inside the AI Dock. Pressing and dragging the character preserves the exact grab
offset, pauses autonomous movement, follows the pointer across monitor bounds,
and clamps the dropped position to the selected display. Approaching the outer
top edge of an eligible unmaximized window shows a live magnetic preview with a
larger acquisition band and stable-ID hysteresis, so small pointer movements do
not flicker between targets. Releasing revalidates that exact preview ID against
a fresh native snapshot; it never silently switches to a competing window if the
preview moved, minimized, or disappeared. Once a preview ID is invalidated, that
drag remains unsnapped until release instead of acquiring a different cached
window. A click triggers a short hop;
a double-click triggers a larger bounded dash and no keyboard focus theft. Each
mascot keeps its production PNG artwork while procedural poses provide distinct
walking, flying, dragging, reaction, and landing motion. Character-specific
speeds, bounce, tilt, and target choices make their movement visibly different.
Static idle periods use no continuous runtime frames; an occasional one-shot
flourish adds life without turning the overlay into a permanent render loop.
Motion preference changes apply immediately, and the tray can pause/resume the
character or return it to a safe screen corner. When window climbing is enabled,
the character chooses an eligible external top-level window by its stable native
lifetime ID, climbs or snaps from drag release to its outer top edge, and treats
window tops as one-way floors for falling only from above. Snap and autonomous-
climb candidates exclude maximized/taskbar-inset windows and are ranked
deterministically by vertical gap, horizontal distance, then stable native ID
with target-display DPI-scaled bands, overlap, extent, and size thresholds.
Preview, release commit, and follow all use the same perch-origin calculation,
including windows narrower than the mascot, so mouse-up and the first follow
refresh cannot jump, including when the preview remains locked only through the
wider hysteresis exit band. Autonomous climbing obeys the multi-monitor setting:
when cross-monitor movement is disabled, only windows on the current display are
eligible. The attached character
preserves its horizontal perch offset as the window moves between displays or
resizes; a snap also adopts the supporting window's display so later
screen-floor recovery uses that monitor instead of an old display or virtual
layout gap. If no eligible top is reached, the display work-area floor is the
safe fallback landing surface. The single-body deterministic AABB solver also
clamps and reflects against display side walls and the ceiling, settles tiny
post-impact horizontal velocities, and prevents fast descending motion from
tunnelling through one-way window tops. Cached platform snapshots feed the
runtime instead of native enumeration on every animation frame: one initial
full list seeds the fall, then each 100 ms refresh simulates the next fixed-step
trajectory and revalidates at most the first reachable stable ID. If that target
moves or closes, only its fresh geometry may become the active collision
surface; no unvalidated cached fallback is promoted, and the remaining cached
windows are reconsidered on a later refresh. Closing, minimizing, or otherwise
losing the target window detaches safely, restarts falling only when full motion
is allowed, and otherwise returns to still/reduced-motion behavior. Screen-floor
landings resume the one-shot roaming schedule only when the character is not
attached or being dragged. Dragging, clicking, pausing, returning to a corner,
disabling climbing, or closing the overlay cancels the attachment and its
generation-guarded refresh timer immediately; disabling climbing during a fall
clears cached window platforms so the character continues to the screen floor.
Subthreshold pointer jitter must preserve click delivery and avoid native overlay
moves. Pause, reduced-motion transitions, clicks, and new drags clear stale
dynamic velocity/contact immediately; native movement is gated by rounded
platform origins. When gravity starts without cached geometry, the runtime
performs one full visible-window discovery, then simulates the next fixed-step
trajectory and refreshes at most the first reachable collision candidate's
stable native ID per 100 ms tick. This bounds synchronous native lookup work
independently of the total visible-window count and prevents a closed target
from activating an older unvalidated cache entry. Per-pixel native hit testing
remains a platform-hardening
follow-up, so the transparent overlay is still bounded by its configured mascot
viewport rather than its exact alpha silhouette.

---

## 31. Assistant composer references and attachments

`crates/shelldeck-core/src/ai/mentions.rs`,
`crates/shelldeck-core/src/ai/attachments.rs`,
`crates/shelldeck-ui/src/ai_assistant/composer.rs`,
`crates/shelldeck-ui/src/workspace/mentions.rs`.
Full contract: [`docs/ai-mentions.md`](../ai-mentions.md).

### SDUC-464 — The assistant can be pointed at a specific ShellDeck entity

The composer's `@` control opens a picker over a directory the host builds from
live application state: SSH connections, hosted requests, support tickets, open
terminals, saved scripts, Manage sites, port forwards, open editor files, fleet
instances, and people. Clicking `@` inserts the trigger at the caret and the
picker reads its query out of the draft, so typing `@` behaves identically; the
rows are ranked (prefix, then substring, then subsequence) and grouped by kind,
and a kind token (`@host`, `@ticket`) narrows to that kind. Accepting a row —
by click, or with Enter on the top row — writes a readable `@Label` at the
caret and adds a removable chip.

The draft is authoritative: deleting a mention's text removes it from the sent
turn, repeated labels are matched by occurrence count, and removing a chip
removes one occurrence of its token. The turn carries each surviving reference
resolved against the live directory as bounded, redacted, kind-specific facts,
appended to the user message inside a clearly delimited untrusted block — never
to the system guardrail. Because they are structured *text*, mentions reach
every backend identically, including the CLI backends invoked with no tools.

Two independent gates decide what may be referenced, both applied when the
directory is built and re-applied at send. The kind gate follows the effective
app mode: User reaches sites, requests and people; Support adds tickets; Dev
adds hosts, tunnels, scripts, terminals, files and fleet instances. The row
gate follows the tenant and the active site: a site-bound candidate is offered
to a non-staff caller only when it belongs to the active site, unbound
candidates (local connections, local scripts, local terminals, open files) are
always in scope, and staff see cross-site rows with an explicit site badge.
Nothing from another tenant is ever offered to a non-staff caller.

People carry an extra rule: a super-admin is never mentionable by anyone, and a
person is only offered when the source proves their role. The signed-in account
and the Manage people directory are the only such sources; request and ticket
participants are deliberately not offered. The directory endpoint ships
separately in the `bext` repository, and its absence degrades to an empty
"Personnes" section rather than an error.

### SDUC-468 — A resolved mention is visibly a mention

A reference that resolved is painted with the accent colour on a low-opacity
wash of the same hue, both in the composer while it is typed and in the thread
once it is sent. Text that merely looks like a mention is left alone: the
colour means the reference resolved, not that the text contains an `@`. It
appears on the keystroke that completes a mention and disappears on the one
that breaks it.

The wash is shaped like a chip — padded on both sides, inset vertically and
rounded — rather than a bare rectangle, so it reads as one object instead of as
selected text. The same treatment appears wherever a turn is quoted rather than
composed: the recent-threads list and the history panel.

The rendered source is never altered. Mention labels travel with the message
rather than being re-derived at display time, so an old turn keeps the colours
it was sent with even after the directory that resolved them has changed.
Highlight ranges that no longer fit the text — stale, overlapping, or landing
mid-character — are dropped rather than clamped, because a missing colour is
cosmetic while a bad shaping range is a crash.

### SDUC-465 — Attachments are carried or refused, never silently dropped

The composer's `+` control stages local bytes: a file chosen from disk, the
clipboard (image or text), or an interactive region capture. The kind is
decided from the content, not the extension. A region capture passes through
the shared annotation editor before it is staged, and a staged image can be
opened full-size in the shared image viewer from its chip — the same two
components the request and ticket composers use, so a draft image is inspected
and annotated exactly like a posted one. Text attachments are inlined into
the prompt inside untrusted delimiters and therefore reach every backend; image
attachments travel as a provider content block and reach API backends only.

The distinction is stated in the UI before it can bite: on a text-only backend
the image entries in the `+` menu are disabled with the reason, and the menu
explains that images would not be transmitted. If a backend switch makes a
staged image undeliverable, the composer marks it and the turn is refused
rather than sent without the evidence the question is about. Image bytes never
appear in the prompt text and never enter `AiContext::data` — the same rule
Clippy applies to desktop screenshots. Attachments are bounded per kind, capped
in number, truncated with a visible marker rather than silently, and cleared
once the message they belong to has left.

### SDUC-467 — The interface always renders in one sans-serif family

Application text renders in Inter, which ShellDeck embeds and registers at
startup, on every window root: the workspace, the AI Dock and the standalone
command palette. The configured family is resolved once, and the resolution
never yields a value that cannot be applied — an empty setting, the legacy
`"System Default"` sentinel, an uninstalled family and a monospace family all
resolve to Inter. Consequently no surface can fall through to the platform
toolkit's own default, and the application never renders two typefaces at once.

The font picker for the interface offers sans-serif families only; monospace
families remain available where they belong, in the terminal and editor
settings. Older configurations carrying the retired sentinel keep parsing and
are rewritten to the resolved family on the next save.

### SDUC-466 — A composer commits on Enter and breaks the line on Shift+Enter

Every ShellDeck composer prints "⏎ envoyer · ⇧⏎ nouvelle ligne" under the
field, and both halves hold: Enter sends the message (or, in the assistant,
completes an open mention first), Shift+Enter inserts a newline. Multi-line
fields that were given no commit handler — script bodies, request details —
keep plain textarea behaviour, where Enter inserts a newline.

### SDUC-468 — A portal failure is reported in the user's own words

Every request ShellDeck sends to Inklura Manage — cloud sync, sites, support,
requests, the Monique fleet, bext Cloud, the account itself — reports a failure as
a sentence the reader can act on, in the interface language. What went wrong is
classified once, from the message the client produced: the portal is
unreachable, it timed out, the session expired, the account lacks access, the
item is gone, the portal erred, or its answer could not be read. The technical
detail — the internal URL, the HTTP status, the transport library's wording —
goes to the logs and never to the screen.

A portal that cannot be reached degrades the session without truncating it. The
account stays signed in, and every command the account can run stays reachable
from the command palette and the application menu alike, so the user can retry
once the network returns.

---

## 30. Reading continuity and motion

### SDUC-477 — Streaming output follows the reader, not just the producer

The contextual Assistant and the coding-agent console keep new streamed output
visible while the reader is already at the bottom. If the reader scrolls up to
inspect an earlier answer or log line, incoming output preserves that reading
position instead of forcing the viewport back to the latest item. Returning to
the bottom resumes following on the next update. Sending a new turn, starting a
new agent run, or explicitly selecting a conversation is navigation to current
work and deliberately pins the view to the latest output.

### SDUC-478 — Terminal selections remain attached to retained text

A terminal selection is anchored to its row in retained history, so new output
and scrollback navigation cannot silently move the highlight or copied text to
different glyphs that later occupy the same screen coordinate. The highlight
reappears when its row is scrolled back into view. If the configured scrollback
limit evicts either selection endpoint, the selection clears; a column-width
reflow or an alternate-screen boundary also clears it because the original row,
column, or buffer identity no longer exists.

### SDUC-479 — Application motion follows one accessible, bounded policy

The operating system's reduced-motion preference applies to every GPUI element
animation: one-shot transitions render their final state, repeating transitions
render a stable initial state, and neither schedules more animation frames.
ShellDeck's animated Monolith assets switch to a static badge under the same
preference. With motion enabled, recurring lightweight indicators share one
approximately 30 Hz clock instead of each repainting at the display refresh
rate; the clock stops once no rendered view renews it.

---

### SDUC-480 — ShellDeck hosts stable ACP agents without becoming an executor

ShellDeck can launch an explicitly configured ACP v1 agent without a shell,
negotiate the official protocol, create or reload its durable session, submit
baseline and rich prompt content, and preserve every ordered session update.
Permission requests reach an injected user-decision broker and only an option
the agent actually offered can be returned. With no broker the request is
cancelled. ShellDeck advertises no filesystem or terminal service, so ACP
cannot bypass its typed confirmation paths or Automonique's execution
authority. Automonique is the built-in launch profile (`automonique acp`) and
is a first-class coding-agent provider: its message chunks and tool lifecycle
stream into the shared Agent timeline, its durable session ID resumes only in
the exact execution context, and Stop sends `session/cancel` before the guarded
ACP process tree is dropped. The local ACP launch never substitutes for an SSH
selection; remote Automonique work remains reachable only through an exact AI
Operations Platform workspace/session mapping. Read-only cancels every ACP
permission request, while a separately confirmed mutating run may select only
an exact one-shot allow option the agent offered and never persists that grant.

### SDUC-483 — Successful sign-in progress completes exactly once

After a successful Manage sign-in, the full-window preparation splash remains
visible for at least its minimum duration while profiles synchronize. Its bar
and percentage advance monotonically to 100%. Once synchronization completes,
both stay visibly complete throughout the fade-out; changing the splash's
animation phase must never restart either indicator at 0% before the signed-in
home appears.

### SDUC-484 — Account information is customer-facing and internally consistent

User → Mes informations presents account, access, session and organisation data
in customer-facing language. The portal origin belongs only in the account card,
not beside the e-mail in the persistent header. Optional whoami values such as
device label, sign-in date and last activity render only when non-empty; an absent
value never creates a dash-only row. Dates returned by Manage use the machine's
local timezone and a short localized presentation (today, yesterday, or a date);
the RFC 3339 wire value is never exposed verbatim.

The normalized CM role bag is the sole display source whenever it is present.
Known roles receive localized labels and custom slugs receive a readable label.
For an older token that omitted the bag entirely, exactly one access label may be
derived from its explicit server-issued capability flags. That fallback is never
merged into a non-empty bag. Both the header badge and the information card consume
this same presentation, so a malformed or transitional payload cannot display two
different access levels.

The organisation card uses localized singular/plural site counts: `1 site`
and `N sites` in both languages. Development notation such as `site(s)` never
appears in the customer-facing surface.

### SDUC-485 — Shortcut references are one platform-aware catalogue

Every in-app shortcut reference consumes one ordered catalogue and one shared,
non-interactive row component. The Dev dashboard and empty-terminal reference
contain the same items in the same order; Settings → About extends that source
with Close Tab and Quit rather than maintaining another hand-written list. The
last onboarding slide filters the same order by capability: palette and
settings for everyone, plus terminal and sidebar only for Dev-capable accounts.
Its modifiers therefore follow the host platform instead of advertising Ctrl
on macOS. The application's keybinding registration imports the catalogue's
binding constants, so changing a displayed binding cannot silently leave the
real action behind.

### SDUC-486 — Request status filters retain one authorized count universe

The Manage Issues list response includes a total and one count for every issue
status. It computes them only after tenant/owner authorization and all active
non-status filters, but before applying the selected status filter. Switching a
Support request chip therefore narrows the returned rows without making the
other chip counts disappear or exposing information outside the caller's scope.

ShellDeck defaults missing counts to zero for compatibility with older servers,
uses the server values for the Support request pills, and keeps them coherent
during local create, status-change, and delete updates until the next poll. The
Support home counter and Requests tab show that same authorized total even when
the returned list is capped to a smaller loaded page; the virtual list still
renders only the rows actually received. The four visible filters use the same
compact button plus secondary count badge as the neighboring Tickets queue.

### SDUC-496 — Global Workspace overlays have one visible owner

Opening the in-window command palette closes every titlebar dropdown — account,
mode, and site — before its backdrop renders. The shortcut action, application
menu command, and public Workspace entry point all use that same transition.
Changing the active Dev destination also clears those dropdown owners, so an
action selected from the palette cannot leave its former menu attached to the
new surface.

### SDUC-497 — Site scope labels disclose every truncation

The titlebar site chip, site-switcher rows, and Manage-area links remain bounded
inside their available flex space. A label that cannot fit ends with a visible
ellipsis rather than an unexplained fragment. The complete unmodified label is
retained as the tooltip for every interactive row; the titlebar chip keeps the
same full-scope tooltip. Short labels remain unchanged, and truncation follows
Unicode scalar boundaries instead of slicing encoded text.

The explicit source-level ellipsis is intentional: GPUI can clip flex text after
layout without painting its configured overflow marker. Layout truncation remains
as a second containment layer, while the source marker guarantees that the user
can see that more text exists.

### SDUC-498 — Bext Instance failures keep their service context

Errors returned by the single-instance SDK never pass through the Manage portal
error presenter. The raw HTTP status, internal SDK route, and loopback address
remain in logs, while the UI identifies the Bext instance and gives guidance
appropriate to the failure class. A 404 says that a resource or SDK route is
missing on the targeted instance and suggests checking the target and version;
it never claims that a portal item was deleted.

The mapping distinguishes unreachable, timeout, rejected, not-found, server,
bad-response, and fallback failures in both supported locales. The persistent
Instance notice stays inset and rounded at compact widths and is capped on wide
layouts, so a more useful message cannot overflow its owning view.

### SDUC-487 — Retained Automonique sessions continue through an exact native pane

An attached Fleet session owns an independent sanitized-history cursor, command
state, draft, and receipt obligation. A retention gap replaces only that exact
transcript from a fresh bounded snapshot and preserves the draft. Messages,
run/tool summaries, unknown projections, evidence class, truncation, freshness,
and pending approvals remain typed and contain no raw provider payload.

Observation remains available without control. A follow-up is enabled only for
the exact attached session with its matching control client and a fresh session
revision. ShellDeck prepares one durable idempotency key, uses the dedicated
session follow-up method, and never replays text after an ambiguous response;
it reconciles the original key until a receipt is known. An admitted receipt
fences the next mutation until a later command-state read advances the exact
session revision. Detach, lease loss, sign-out, directory disappearance, and
late responses remove or ignore only the affected session state. Provider
session authority never implies terminal, repository, or filesystem authority.

### SDUC-488 — Projects group portable local and SSH checkouts without credentials

SSH project setup offers Connect & browse for the selected saved connection.
A disposable authenticated session lists folders, including hidden folders, starts
at remote HOME or the entered path, and supports Home, Up and direct path navigation.
Only Use this folder copies a successfully listed canonical path into the draft;
browsing never registers a checkout or starts a terminal. Switching server/mode,
cancelling, leaving the surface, signing out or closing the app retires the browser.
Stale results and changed saved host/authentication coordinates cannot reuse a path.
Listings use the existing bounded Python/POSIX helper and SSH trust/authentication
policy; errors remain visible and allow reconnecting. Imported SSH connection IDs
remain stable across reparses of unchanged authority; changing the target or credentials
never silently rebinds a catalog checkout. Unused projects can be explicitly removed
from the catalog once no workspace or creation is active; local and remote files remain
untouched. Failed and cancelled creation attempts can be removed independently, with
old operation IDs fenced against late callbacks.

Missing saved SSH connections can be explicitly repaired from Agents through
Reconnect SSH. Selecting a current saved connection updates the chosen checkout
and idle conversations matching its former SSH ID and exact folder, preserving
transcripts and drafts while clearing provider resume state. Stale selections,
active conversations and persisted workspace bindings refuse repair. No remote
operation starts merely from reconnecting the saved metadata.

The revisioned project catalog groups one repository's checkouts under explicit
local-device or existing ShellDeck SSH-connection hosts. Local roots use the
native path representation; SSH roots use a validated absolute POSIX path and
store only the connection ID. Passwords, private-key paths, and Automonique
grants never enter this file. Compare-and-swap persistence rejects stale
writers through an OS-level interprocess lock and native atomic replacement,
and schema-v1 and schema-v2 records migrate explicitly to schema v3 without
silently losing legacy run display metadata. A workspace
launcher selects an already-catalogued checkout instead of admitting an
arbitrary path, so local and SSH workspaces share one model without widening
host or filesystem authority.

### SDUC-489 — Manual and external-task intake share one workspace lifecycle

The Workspaces entry starts with one Add project action. Folder-first setup can
browse an existing local directory or select an authorized SSH connection and
absolute remote path. Names default to the selected folder; checkout and repository
labels are optional advanced fields. Inferred display names never pair local/SSH
repositories: anonymous folders receive separate internal identities; grouping
checkouts requires an explicitly matching repository identity. Explicit Open project saves the validated
catalog entry and opens Agents with that exact checkout, target and folder selected.
Clicking a project in the overview uses the same Agents destination, preserving an
existing matching session or creating an idle conversation. Adding/opening a project
never starts an SSH terminal or provider; New workspace remains the explicit workspace
launcher. Browse/cancel do not register or launch anything. Only one setup form is shown; Git worktrees and linked
issues/tasks remain under Advanced options. Empty overview has no reserved terminal
pane, and active workspaces use two panes (or one at narrow widths), keeping retained
entities alive when the project overview is shown. A restarted local workspace
with no retained tabs exposes the standard terminal entry controls, still scoped
to its required checkout folder; it does not claim that a shell survived restart.

Workspace onboarding inherits the active primary text color so checkout labels
remain readable in dark and light themes (SDTEST-1932, manual native validation).

Manual creation and issue, pull-request, or task-prefilled creation enter the
same validated launcher and produce the same resumable local workspace record.
Local UUIDs are never treated as Platform identities: a durable project,
checkout, and user-workspace mapping carries the authoritative Platform v2 IDs
and revisions plus a monotonic, expected-prior-fenced reconciliation revision.
Pending evidence cannot demote an exact mapping, and identity changes must pass
through an explicit diverged transition. Archive and resume have one catalog
owner. An external tracker item and an internal Automonique orchestration run
remain separate typed identities, and no session may bind until the mapping is
exact and names that same authoritative user workspace.

### SDUC-490 — Workspace switching preserves one exact retained work surface

Navigation keys pane trees, tab order, active tabs, focus, editor and terminal
drafts, terminal viewport positions, and stable live-terminal bindings by user
workspace. Switching or archiving changes visibility only. Hidden workspace
state stays retained, so resuming restores the exact coherent surface instead
of opening disconnected Fleet and terminal views. Invalid split ratios,
ambiguous focus, duplicate tabs, authority-mismatched checkout/SSH bindings,
cross-workspace terminal reuse, and stale card observations are refused before
they can replace valid state. Live GPUI entity retention remains release-blocking
integration coverage rather than an inference from snapshot equality.

### SDUC-491 — Background workspace creation has a typed cancellable lifecycle

Create operations report monotonic phases and bounded step progress without
blocking the UI. SSH preparation waits and cancellation also run on the native
background executor without requiring a Tokio runtime on the caller thread.
Connection and preparation phases are visible as they happen, have finite deadlines,
and use the current saved connection list. Unavailable remote folders and refused SSH channels are recoverable
failures with Retry and Remove actions.
Cancellation, host/worktree/branch/catalog conflicts,
classified failures, completion, and retry are distinct states. Every event is
fenced by its operation ID and starting catalog revision. Phase transitions and
step totals are monotonic, completion requires the finished final phase, and
Start cannot bypass retryability. Once retry starts, a late completion or
failure from the earlier attempt is rejected and cannot overwrite the new
operation.

For local creation, the production adapter either revalidates an exact existing
catalog folder or creates a new Git worktree below ShellDeck's private
application-data root. The selected checkout must be the repository top-level;
branch and start-point arguments are separately validated, the start point is
resolved once to an immutable commit OID, and fixed Git subcommands receive
typed arguments without shell parsing. Before creating a target, ShellDeck
durably journals the source repository identity, OID, branch, reserved target
identity, and catalog commit state below an opened no-follow private root.
Restart either validates the exact same repository/worktree registration,
symbolic branch, OID, target identity, and clean status or fails closed without
deleting substituted or dirty user data. A retry adopts only that exact state.
Cancellations and bounded pipe-drain deadlines terminate and reap the in-flight
process group, so a descendant cannot keep completion blocked by retaining an
output pipe. Cleanup removes only the exact journal-owned worktree. Closed UI receivers
compensate the effect. Catalog, retained UI, and terminal-tab publication occur
only after the effect journal is durable; a prepared PTY remains detached and
is dropped if the atomic catalog save fails. Resume finishes journal
reconciliation and revalidates opened directory authority before the retained
terminal becomes interactive.

Existing SSH folders use standard SSH PTY/exec channels with no installed ShellDeck
subsystem, Python or Git requirement. A fixed POSIX shell script receives the exact
absolute folder as safely quoted data, enters it, and waits with that working directory
held until the client explicitly resumes. Paths are not executed as code. Failed `cd`,
channel refusal, timeout or cancellation cannot fall back to an unrelated home folder
or publish a terminal. Catalog commit and current connection/operation checks still
precede interactive shell startup. This ordinary SSH flow follows the account's normal
folder permissions and symlink semantics; it does not claim the administrator-defined
root or clean-Git enforcement of the optional managed helper.

The lower-level `shelldeck-workspace-v1` subsystem remains available for managed
integrations that require administrator-fixed roots, no-follow directory descriptors,
Git state validation and typed receipts. Its protocol tests remain in the SSH crate;
installation is not required for ordinary existing-folder workspaces. See
[`ssh-workspace-helper.md`](../ssh-workspace-helper.md).

### SDUC-492 — Workspace review mutations remain previewed, scoped, and exactly once

A workspace review combines staged, unstaged, untracked, and conflict state at
one observed repository revision. Text and recognized bounded images may be
previewed; HTML is escaped and displayed only as inert source, while oversized
or unknown binary content is refused. The core draft ledger persists line
comments against their exact file, section, unique hunk, side, line, and review
revision; its pre-anchor schema is refused rather than guessed, and only
explicitly selected current comments with unique comment IDs form a send batch.
Stage, approval, check, and delivery mutations are
separately scoped: provider-session control cannot grant repository, CI, or
pull-request authority. A crate-private grant can prepare only a workflow-owned
capability. Durable submit rechecks the current grant (including revocation,
supersession, actor and scope) and the exact fresh local-review,
provider-session/approval, Platform user-workspace identity plus reconciliation
revision, catalog-validated workspace surface, or delivery target fence.
Receipts echo the actor,
authority revision, typed target and one idempotency key. An in-flight operation
reloaded after restart becomes reconciliation-only work with that original key.
Prepared and terminal records remain enumerable after operation-ID loss; only
explicit abandonment and terminal acknowledgement release a bounded ledger slot.
Forced-process and real-adapter no-replay evidence remains a Red release gate.

### SDUC-493 — Agent attention always returns to its authoritative work context

Needs You, Working, Blocked, Done, and Idle are typed observations with unread
state and a nested-agent path. The legacy local board names a retained local
workspace/pane/session surface and validates all coordinates before returning
one exact tab. Shared Platform v2 attention instead retains the authoritative
project, user workspace, source-scoped opaque item identity, item revision, and
optional authority-qualified provider session exactly as supplied. It never
invents a pane, tab, terminal, path, or session from chronology or labels.
Platform sources are derived only from a bounded duplicate-free work-context
inventory and typed review presence. A complete source snapshot atomically
replaces its predecessor; exact replay is inert, stale/conflicting successors
are refused, valid absence removes an item, and refusal or transport failure
hides but does not discard predecessor custody. A documented source-scoped
UUIDv5 is presentation-only and collisions fail the entire replacement. A
fresh authenticated complete read may explicitly establish a baseline above
revision one; after a missed predecessor the same distinct resync operation may
bridge the gap while refusing source, observation, or surviving-item rollback.
Normal reads remain exact-predecessor fenced, and restart or source re-add never
silently treats a discontinuous snapshot as a successor.
Local read and notification custody is stored separately under exact
`(source,item,item_revision)` tuples. It is bounded and atomically persisted;
capacity, parse, or write failure suppresses new custody instead of evicting an
older tuple. A private no-follow/reparse-fenced storage boundary and an
exclusive sidecar lock serialize reload/compare/persist across independent
processes, so only one process may reserve a notification tuple. Version-two
overlay tuples also bind the exact Platform target; unqualified version-one
tuples are discarded during migration rather than inherited after a remap.
Target/source retirement fences are written to the same document before a
board disappears, and successful cleanup atomically removes both old overlay
and fence. A surviving fence blocks replacement custody after restart. The serialized
document must fit its read bound before replacement. The native Workspace and
Fleet surfaces now consume the same authoritative board. Every activation
re-resolves the current exact catalog mapping, full authority-qualified session
directory, and retained provider pane: missing, duplicate, foreign, or stale
coordinates refuse without consuming unread state. Review and orchestration
items open only their exact workspace attention surface; provider items open
only the fresh session bound to their authoritative WorkContext source, either
in Fleet or its unique retained pane. Whole-poll failures hide retained
projections. Loss of all active context retires orphan boards; an exact context
removal/remap retires only that workspace, so visiting a different retained
workspace preserves the first board and overlay. A failed retirement-fence
write leaves the old board unavailable and blocks replacement. Every destination
queues its exact activation until the real Dev transition finishes, opens the
required surface, then re-resolves authority and rendered visibility on a later
UI turn before durable read custody. User, Support, Settings, or an unrelated
in-flight transition cannot consume unread while the destination is hidden. Same-process
OS notification handles remain alive through activation/dismissal and route the
same tuple back through that current-catalog resolver. A failed durable
notification reservation suppresses the toast, whose body names the destination
workspace and degrades to the reason alone when the catalog no longer names it.
Attention is also presented as one chronological activity list ordered on the
authoritative `observed_at_ms`, never on poll arrival or source order; equal
observations fall back to the item revision and then to the authoritative
`(source,item)` key, so the sequence is identical in every process and stable
across workspaces. A hidden source contributes no chronology. Each row carries
only the activation token and re-resolves its workspace, session and pane
through the same resolver when opened. Native cold-launch/OS launch
protocol remains intentionally outside this milestone.
Delivery checks, review status, merge readiness, and delivery state carry their
observed authority and freshness. Once Fresh, they cannot be overwritten by a
Stale or Unknown projection even if that projection claims a higher revision.

### SDUC-494 — Shared Platform review meaning remains canonical and read-only

For an exactly reconciled catalog workspace, ShellDeck negotiates Platform v2
and reads the shared typed review snapshot without inventing a second wire
model. Its presentation seam preserves attention state, reason, source
revision and unread count; review, check, pull-request and delivery freshness
plus authority; and the complete bounded file, hunk, preview, conflict,
comment and proposal meaning. `needs_you` is a visual inspection prompt only.
The native Fleet UI projects the shared render-corpus keys for every declared
attention, review, check, pull-request/readiness, delivery, preview and
freshness state without losing source revisions above JavaScript's safe
integer ceiling.
Stale, unavailable and refused projections remain explicitly non-actionable,
and neither provider-session presence nor any remote review observation grants
filesystem, Git, CI, review, pull-request or delivery mutation authority.
The persisted local workspace-review schema remains independent and unmigrated.

### SDUC-495 — Native Platform review effects are exact and replay-safe

For an exactly reconciled Platform project/workspace, ShellDeck expands the
canonical review snapshot into bounded files, hunks, conflicts, safe preview
metadata, attributed comments, and attention chronology. A user may select an
exact hunk line and either persist a durable line-anchored note or prepare one
typed comment or review approval. A note retains the file, hunk, side, line and
captured snapshot revision it was written against, plus a durable
batch-delivery selection; a note captured on a superseded snapshot is retained
but reported non-actionable rather than re-anchored, and it is stored under the
same bounded, no-follow, cross-process-locked private boundary as review
custody. A note is a local draft and carries no server comment id, so its
durable selection marks which drafts to prepare, never what is delivered.

Batch delivery to the authorized session is exposed for exactly the comments
the server advertised in `agent_deliverable_comments` for this project,
workspace and snapshot revision. Each comment's id and expected revision are
sent verbatim from that capability, at the capability's own snapshot revision,
in the strictly ordered form the contract requires; the snapshot is consulted
only to prove the two reads agree and supplies no value that crosses the
network. A capability list for another coordinate, an entry the snapshot
contradicts or does not carry, a comment already delivered, a review that is
not fresh, and an empty advertised list each withhold the control with their
own stated reason.

This lane carries no confirmation digest and no receipt correlation, and that
is deliberate. The target session is registry-owned and never on the wire, the
snapshot revision is fenced twice server-side, and the note set is fenced by
the server's own batch arm, so exactly-once falls out of the domain state
machine; a minted correlation would additionally make the client's own receipt
unfindable, because the host's receipt lookup skips a retained action carrying
one. What replaces the digest is the advertisement, so ShellDeck re-reads it
after every settlement rather than reusing it: a batch preview is revalidated
against the current advertisement before it crosses the dispatch fence, and the
persisted selection is retained against that advertisement rather than the
snapshot, so a settled delivery empties it instead of allowing a stale list to
be posted under a fresh idempotency key.

A terminal CI check exposes rerun only when a separately
fetched server capability matches the exact project, workspace, snapshot
revision, check revision, authority, confirmation digest, and
receipt-correlation digest. Every exposed confirmation names the exact
workspace and captured snapshot or target revision before dispatch.

File-level staging, unstaging, committing and conflict resolution are exposed
on the same terms, against `ReviewCapabilities`' `staging` and
`conflict_resolutions` lists. Each entry names the commit `HEAD` the server's
preflight resolved to and a digest over the whole index it read, because a
worktree is shared substrate: another process running as the daemon uid can
move either between the advertisement and the action, and the snapshot revision
tracks only what the projection observed. The four actions require a
server-minted confirmation, so their unconfirmed spelling cannot be encoded on
either side of the wire, and their receipts are recovered through the
correlation digest rather than by re-sending an action whose confirmation the
write itself invalidated. A capability whose observation disagrees with a
fresher document stops matching, so the control withdraws locally rather than
being refused by the daemon.

A control exists only where a slot exists for that exact proposal. The three
staging kinds share one capability type but not one grant — an operator
installs index writes, committing and conflict resolution independently — so a
deployment that grants stage and unstage but not commit produces two controls
and not three, and the withheld one is *absent* rather than disabled. Absence
of the whole lane is reported with its own stated reason: no capability
response attributed to this coordinate, an exact response that advertised
nothing, or no durable custody lane. `conflict_resolutions` lists one entry per
side git actually recorded, because the side decides which blob lands and is
inside the confirmation digest, so a file holding both sides renders two
controls and a delete/modify pair renders one; nothing but a side ever crosses
that wire, so no caller-supplied content can be written.

Hunk-level staging remains unrepresentable: a proposal names file ids, and
`ReviewAnchor`'s hunk id serves comments only. The three pull-request slots
still ship empty because no provider adapter can preflight one, and the merge
preview is now a confirmed lane too, so it refuses at construction rather than
minting a request the transport cannot encode.

The read side presents those files as one combined worktree: conflicted first,
then staged, unstaged, and untracked, with empty lanes omitted. A partially
staged file appears on both sides and says so; an unresolved conflict is listed
only as conflicted, because git reports it unmerged and refuses to stage it,
while a resolved conflict returns to its own lane. Anchor identities bind lane,
file, and hunk so a twice-listed file cannot route one lane's click to the
other. The server's own stage, unstage, commit, and conflict-resolution
proposals are shown as per-file observations with their admissibility; a
control joins one only where the server advertised a slot for that exact
proposal, and the surface otherwise states which fence is missing. Hunk-level
staging is not representable at all — a proposal names files, never hunks.

Previews are decided from declared metadata, never from trust. Text is painted
only from bounded hunk previews, with control characters and invisible
reordering scalars replaced and line count and length capped; the protocol's
own control-free bound still admits a bidirectional override that would repaint
a diff line. A sanitized image is described beside an aspect-preserving
placeholder box that can never exceed its edge cap, and no pixels are decoded or
fetched. Sanitized HTML is described only: never interpreted as markup, never
re-emitted as source. An unsanitized payload, opaque binary, an absent preview,
a declared size or raster above the client budget, and a kind disagreeing with
its media type or content are each withheld with a distinct localized reason
present in both shipped locales.

Before any exposed review mutation crosses the network — comment, approval,
confirmed rerun or unconfirmed batch delivery — ShellDeck persists the inert
preview and then a dispatched
marker under a bounded, no-follow, cross-process-locked custody store. A
workspace owns at most one non-terminal effect at a time, and preparation is
refused outright when that store is unavailable. Accepted, unknown, or
transport-ambiguous outcomes retain the original idempotency key and use
correlated receipt lookup
only; restart never reposts a dispatched action, while an unconfirmed prepared
preview is reported as never started. Terminal receipts retain the server actor
for presentation. Async results are admitted only if both the complete
captured authenticated connection and `PlatformReviewTarget` still match the
active context. A missing proposal, wrong authority kind, unresolved-conflict
proposal, stale check, duplicate comment selection, or non-ready pull request
cannot construct a preview. Remote observation still grants nothing by itself:
the Automonique host may execute only after the exact separately configured
review, provider-session, Git, CI, or pull-request adapter resolves the action;
an unavailable adapter refuses before any effect.

### SDUC-500 — Managed SSH splits and pane controls belong to tmux

When automatic tmux attachment is enabled, the SSH terminal starts tmux
directly and binds a typed control channel to that client's PTY. Split H/V
and their shortcuts create server panes in the active pane's directory,
without another SSH connection or a native panel split. Next-pane focus,
layout cycling and pane zoom operate on that same client. Every action
re-resolves its current tmux session/window, including after user navigation.
Commands execute on a separate channel of the existing SSH connection and
never enter the foreground program's input. Missing/detached clients and
control failures are shown as errors without falling back to another client,
typing commands or creating a local panel. No pane-killing control is added.
Existing local and plain SSH terminals retain their native split behavior.
Tmux owns its pane layout across ShellDeck restarts and SSH disconnects.

## Change log

2026-11-16: SDUC-568 amended: Desktop keeps a thumbnail of the PNGs it shares and shows it in the gallery and on the home tiles. SDUC-591 amended: when the window is too narrow for the view switcher to stay centred beside the titlebar actions, it follows the logo; narrower still, the site chip keeps only its globe. SDTEST-3193.

2026-11-16: SDUC-568 and SDUC-588 amended: the Share page follows the owner's mock-up (head, intake card, « Mes fichiers » with filters, order, grid/list, cards with expiry and « … » menu) and the home « Partages récents » shows tiles; pictures only from a Share preview, never the view-counting file link. SDTEST-3189, SDTEST-3190, SDTEST-3191, SDTEST-3192.

2026-11-16: Added SDUC-594: an action that needs an active site opens « Choisir un site » instead of a warning. SDTEST-3188.

2026-11-16: SDUC-434 amended: the titlebar Dock button is gone; the Dock opens from Aller → « Dock IA » (plus the tray and global shortcut). SDTEST-3187.

2026-11-16: Added SDUC-593: notifications panel with rows that keep their height, kind tiles and runs of repeats collapsed into one row. SDTEST-3186.

2026-11-16: Added SDUC-592: one frame (margins, head, card titles, list rows) for every User screen; the street banner of "Mes informations" (SDUC-590) gives way to the common head.

2026-11-16: Added SDUC-591: Firefox-style menu row (Alt or the chevron beside the logo, « Toujours afficher la barre de menus »), new titlebar with the centred view switcher and the account avatar, User mode rail. SDUC-588 amended (rail, « Vue d'ensemble » / « Bonjour <name> » head, icon copy buttons). SDTEST-3184; SDTEST-2909 retired.

2026-11-16: Amended SDUC-588: the User home page follows the owner's second mock-up (greeting head, « Demandes récentes » beside « Mes sites », « Partages récents », Manage status foot); the street banner left this page. SDTEST-3181 amended, SDTEST-3183.

2026-11-16: Added SDUC-590: "Mes informations" redrawn from the owner's second mock-up (page head with the street, one illustrated panel per subject).

2026-11-16: Added SDUC-589: notices (toasts) redrawn as calm cards; the level is an icon on a tile of its colour. SDTEST-3182.

2026-11-16: Added SDUC-588: the User home page redrawn from the mock-up shared by the owner (navigation row, banner with the main action, panels, status pills). SDTEST-3181.

2026-11-16: Added SDUC-587: the street of inklura.fr on the welcome screen, the User home banner and the empty states of "Mes sites" and "Mes demandes". SDTEST-3177 to 3180.

2026-11-13: Added SDUC-586 for the dedicated Pro web workspace, account isolation, retained desktop tools and the user-selected app.inklura.fr default.

- **2026-11-13**: Added SDUC-583: `events` pushed by the daemon (`Subscribe`, `PaneEvent`, a second feature bit; an older daemon is still polled), `show` opens a pane as a tab behind the active one, `skill setup --with-hook` and `skill context` (Claude Code start hook). SDTEST-3124..3134.
- **2026-11-13**: Added SDUC-584: projects in the terminal session list (the repository or the folder each tab works in), grouping by machine or by project remembered in the configuration, next and previous project from the palette or keys the user gives them. SDUC-577 amended (26 actions, two without built-in keys). A screen that loses rows keeps what was printed at its top (the split pane of SDUC-581 that looked empty), `EMULATOR_REV` 3. SDTEST-3140..3153.
- **2026-11-13**: Added SDUC-585: machines of the Tailscale network offered as SSH connections in the new connection form, read from the local `tailscale status --json`. SDTEST-3156 to 3170.
- **2026-11-13**: Added SDUC-582: `focus`, `rename`, `zoom`, `unzoom` from the command line; `send` and `send-key` refuse a pane that waits for a permission. SDTEST-3122, 3123.
- **2026-11-13**: Added SDUC-581: pane commands for agents (`split`, `send-key`, `status`, `events`, `skill setup`, `read --format html`, `--json`), a pane knows its own id, the daemon keeps the reported status (`ListStatus`). SDUC-578 amended. SDTEST-3113..3121.
- **2026-11-13**: Added SDUC-580: terminal panes drawn as cards, a name and a folder in pane headers and tabs, tabs as pills, the space between cards as the resize handle. SDUC-579 amended (the look of a header moved to SDUC-580). The context menu opens at the pointer (it was about 36 px lower); the scrollbar is grabbed on the active pane's own edge. The toolbar row is removed: its actions open from a "⋯" button, Claude and Codex are beside "+". SDTEST-3111, SDTEST-3112; SDTEST-3109 follows the card padding, SDTEST-3110 the rows above the panes.
- **2026-11-12**: Added SDUC-579: terminal session list grouped by machine, headers on split panes with their actions, maximize a pane. SDUC-575 amended (the sidebar button and shortcut now act in the Terminal view), SDUC-577 amended (24 actions, `maximize_pane`). The tab context menu is drawn again. SDTEST-3108..3110.

- **2026-11-12**: Added SDUC-578: pane commands of `shelldeck-sessiond` for scripts and agents (`ls`, `run`, `send`, `read`, `wait`). SDTEST-3104..3107.

- **2026-11-12**: Added SDUC-577: application shortcuts can be changed or removed in a `[keybindings]` table of the configuration file; every label follows. SDTEST-3100..3103.

- **2026-11-12**: Added SDUC-576: a program in a terminal reports what it is doing through OSC 7501 (Program Status Protocol); the tab shows it and the view switcher marks the view that needs the user or has something new. SDTEST-3093..3099.

- **2026-11-12**: Added SDUC-575: the full application and the focused Agents, Terminal and Editor views are four presentations of one window, switched from the title bar, a shortcut, the palette, the View menu, `--terminal` / `--editor` and their links. The one-way "open the full application" button of SDUC-558 is replaced by the switcher. The terminal of the full application no longer loses the width of a sidebar panel that is not drawn. SDTEST-3085..3092.

- **2026-11-11**: SDUC-574: daemon files that are missing, after the first release (0.21.0). The AppImage and the macOS bundle carry the daemon and the application copies it to its configuration directory before starting it (SDTEST-3059, 3060, 3064, 3065); an install updated by 0.20.0 or older, which has the new application and no daemon, fetches the files from a small signed archive that every release now publishes (SDTEST-3057, 3058, 3062); Settings and toasts say what the state is instead of a silent fallback (SDTEST-3061, 3063); a daemon started from an AppImage keeps nothing of the image in the environment its terminals inherit (SDTEST-3066). Design doc section 15, "Daemon files that are missing".

- **2026-11-11**: SDUC-574: final review of the session daemon branch, eleven findings, all confirmed and addressed (two of them in part). Remote tabs keep retrying while they are open (`UNLIMITED_ATTEMPTS`); a pane being ended holds the connection until it is gone; panes closed while unreachable are ended at the next contact and not offered back; a handed-over SSH tab keeps one id; panes attached by another client are not taken; a saved daemon tab without live panes is restored as an ordinary tab; the install answer is bound to the server it was given for; a bundled remote build must carry the build marker of the app's release; a host that cannot execute the upload is uploaded to once per run; the run directory name includes the host name and has shorter forms before `/tmp`. SDTEST-3039..3048; SDTEST-3002, 3005, 3009, 3014, 3016, 3019, 3021, 3022 and 3025 changed. The app was not launched again: the visual checks of the earlier run were not repeated.

- **2026-11-11**: SDUC-574: first run of the session daemon in the real application (private headless desktop, throwaway profile; local path only, the remote path was not run). Three defects found and fixed: the refresh loop did not restart after the last tab was closed (SDTEST-3037), a widening resize left the screen short of its row count and the next `clear` panicked the parser, which closed the daemon pane (SDTEST-3038, `EMULATOR_REV` 2), and the Settings description was cut. SDTEST-3028 no longer races the `exec`. Results per check in `session-daemon-qa.md`, section "Checks in the running application".

- **2026-11-11**: SDUC-574: session daemon hardening, version skew and Linux packaging. Daemon: input backpressure with a non-blocking PTY writer, shutdown with lock handoff, idle exit that loses no connection, own descriptor limit raised and the original restored in pane programs (`exec-pane`), run directory named after the machine identity, log file with one rotated generation, history budget. App: a daemon left by another version is used when it speaks the protocol, otherwise left running with its tabs shown as "managed by another version". Packaging: the Linux tar.gz, the install script and the updater carry `shelldeck-sessiond`; the static remote builds are wired but were not built. SDTEST-2981..2984, SDTEST-3025..3036; SDTEST-3001, SDTEST-3012 and SDTEST-3013 extended. The app was not launched and nothing was released: manual checks in `session-daemon-qa.md`.

- **2026-11-11**: SDUC-574: remote (SSH) use of the session daemon behind the same opt-in: probe of the remote binary, upload with SHA-256 verification under a per-host consent (`[general.session_daemon_hosts]`, asked once by a non-blocking toast), one SSH connection per host for all its panes (`shelldeck_ssh::sessiond_host::RemoteHost`, `supervisor::Connector`), panes offered back at the next connect, typed fallback to the tmux attachment or a plain shell with one notice. SDTEST-3014..3024. No real SSH server and no app launch: manual checks pending in `session-daemon-qa.md`; the remote builds are not packaged.

- **2026-11-11**: SDUC-574: local app integration completed behind the opt-in: no daemon call on the UI thread (`supervisor::Supervisor`, sessions start in a "connecting" phase), automatic reattach with backoff after a connection loss and "session ended" for panes that did not survive, native layout saved by pane id in `workspace.json` and rebuilt at startup, Settings toggle, sign-out ends the panes. Workspace-scoped terminals stay in-process (reason in the design document). SDTEST-3004..3013; SDTEST-1718 and SDTEST-2992 extended. The app was not launched: manual checks pending in `session-daemon-qa.md`.

- **2026-11-11**: SDUC-574: review fixes for the session daemon prototype: attach without a size for panes offered back at startup, input accepted while a slow client waits to reattach, a dead pane is removed only by closing its tab and other viewers still get its end, decode budget for snapshots and history, connection slots and accept loop under descriptor exhaustion, handshake deadlines against trickled bytes, daemon found after a host name change, start repeated during the old daemon's exit. SDTEST-2997..3003; SDTEST-2978 and SDTEST-2995 changed.

- **2026-11-11**: SDUC-574: opt-in local use of the session daemon (`general.session_daemon`, default off): `TerminalSession::spawn_attached`, `shelldeck_sessiond::attached::LocalSessions`, local tabs and splits of the main terminal as daemon panes, panes offered back as tabs at startup. SDTEST-2992..2996. Manual checks pending in `session-daemon-qa.md`.

- **2026-11-11**: SDUC-574: session daemon SSH transport (`shelldeck_ssh::sessiond::connect`): exec channel to `shelldeck-sessiond proxy`, typed fallback errors, tunnel end reporting. SDTEST-2985..2991. No app wiring yet.

- **2026-11-11**: SDUC-574: session daemon prototype (`shelldeck-sessiond`): protocol v1, snapshot and restore of the terminal grid, stream boundary tail, attach handoff by byte offset, slow-client resync, history backfill, stdio proxy. SDTEST-2955..2980. No app wiring yet.

- **2026-11-04** — SDUC-565: Settings → Général and the palette set up the Inklura Chrome extension (download, stable folder, computed ID, chrome://extensions, optional Craft bridge). SDTEST-2875–2879.

- **2026-10-31** — SDUC-475/564: reuse unchanged visible row layout/paint with bounded retained views; invalidate on content, source, typography/locale and width changes. Correct native benchmarking to exclude GPUI test-support and per-frame font discovery; record frame phases and input-to-submit separately (SDTEST-2915/2916, AGENTS_PERFORMANCE.md).

- **2026-10-31** — SDUC-475/563/564: readable operation summaries, visible status motion and floating group collapse; large local/native timelines render viewport rows lazily while preserving drafts, reading anchors, source identity, exact copying and paging (SDTEST-2868–2874).

- **2026-10-31** — SDUC-557: Claude Code and Codex runs over SSH can share the desktop browser through a scoped reverse forward and private temporary MCP adapter. SDTEST-2862–2867 cover transport, launch configuration, lifecycle and native CEF.

- **2026-11-10** — SDUC-573: opt-in full Google Chrome preview retains native password prompts, profile state and user-owned sync; personal Chrome UI never receives page-scoped agent grants (SDTEST-2954, SDTEST-2866).
- **2026-11-10** — SDUC-564/572: provider marks share the complete conversation-row highlight, retaining the original title alignment (SDTEST-2934/2952).
- **2026-11-10** — SDUC-564: Projects supports scale-aware edge dragging, saved width, responsive bounds and double-click reset (SDTEST-2953).
- **2026-11-09** — SDUC-564: sidebar project removal supports retained workspaces, persists across restart and restores the same identity on explicit re-add (SDTEST-2930/2931).
- **2026-11-09** — SDUC-564: project menus support durable project renaming with validation and failed-write recovery.

- **2026-10-31** — SDUC-564: themed tree guides and indented children make folder/worktree ownership visible in the Agents navigator. SDTEST-2860 also checks guide alignment, containment and nested checkout indentation.

- **2026-10-31** — SDUC-551/562/564: pins stay above project folders; uncatalogued chats and native SSH history group by exact machine/server and workdir across providers. Closed folders retain the current chat/preview and summarize hidden work. Search preserves saved collapse; per-folder native pagination and legacy collapse migration are covered by SDTEST-2859–2861.

- **2026-10-30** — SDUC-562/563: valid native titles may exceed the local display-name budget; import bounds the UTF-8 label with an ellipsis while retaining exact resume authority and saved work (SDTEST-2856/2857). SDUC-475/564: technical warning and completed-work output must retain its natural height without cropping (SDTEST-2858).

- **2026-10-30** — SDUC-562: older-conversation discovery uses a short sidebar label with the complete action available in a tooltip, preventing the French caption from overflowing.

- **2026-10-30** — SDUC-499/551/564: selecting the current chat from search restores composer focus; missing SSH recovery is covered through actual picker/search/Send controls in both languages, themes and narrow/wide layouts (SDTEST-2738/2855).

- **2026-10-30** — SDUC-475/554/563/564: shared rendered cockpit scenarios dispatch actual clicks, keyboard and wheel events; fixes cover 28 px Send/Stop, chat focus, footer retry, scroll retention and once-only approval responses (SDTEST-1713, SDTEST-2848–2854).

- **2026-10-30** — SDUC-563/564: T3-inspired transcript scenarios cover exact copy, disclosure isolation, stale snapshot callbacks, long tool streams and a wrapped-data corpus (SDTEST-2844–2847). Native reader/discovery fixtures now have their own provider-free CI gate.

- **2026-10-30** — SDUC-563/564: long encoded payloads fold in the Agents transcript with explicit original-content disclosure; native tool/reasoning entries start collapsed and retain complete passive history (SDTEST-2842/2843).

- **2026-10-30** — Amended SDUC-046/047/067: retain streaming exit status after EOF, cancel queued/connecting execution, bind script UI updates to execution UUID, and report missing status/start failure truthfully (SDTEST-2760–2769), including local owned-process-tree cleanup.

- **2026-10-29** — SDUC-551: searchable project chooser, explicit agent/permissions/model controls, retained model search, reasoning labels and a shared context-intake menu. Draft choices survive project navigation. Native coverage remains tracked in SDTEST-2480.
- **2026-10-29** — SDUC-558: the full Dev shell also lands on Agents after startup/session restoration and focused-to-full navigation; Agents is second in the sidebar after Connections.
- **2026-10-29** — SDUC-475: compact session header, expandable toolbox, retained document/browser tabs, readable session states and centered composer with bounded execution-scope controls. SDTEST-1931/1932 track native viewport/theme coverage.
- **2026-10-29** — SDUC-558: normal startup/reopen defaults to Agents; explicit `--main`, deep links, login/role gates and hidden-companion startup remain available. SDTEST-2633/2641 and SDTEST-1383 cover routing and visibility.
- **2026-10-29** — SDUC-442: merged menus and Dev sidebar toggle into the titlebar; removed the separate menu-row reservation from terminal geometry.

- **2026-10-15** — Added SDUC-559 for remote Platform sessions in the Agents
  sidebar, shared retained detail, authenticated refresh and hidden local-session
  attention. Covered by SDTEST-2645..2647.
- **2026-10-15** — Added SDUC-558 for production `--agents` launch, single-instance
  presentation handoff and installed launchers; SDTEST-2630..2632 cover offline
  AppImage/installer contracts. Amended SDUC-557 for public runtime permissions
  (SDTEST-2642) and dynamic NSS completeness (SDTEST-2644). Linux release packaging
  runs the real CEF fixture before compression. Startup/routing/native checks are
  recorded in their own per-crate inventories.

- **2026-10-15**: Amended SDUC-551 and SDUC-475 for the retained middle-pane custom editor, scoped remote Files navigation, external document save acknowledgments, and explicit conflict handling. SDTEST-2495..2498, 2500..2503, 2510..2518 and 2520 cover editor buffers, explorer navigation, bounded SSH transport and local save conflicts.

- **2026-10-14**: Amended SDUC-434: primary-display opening, sliding visibility,
  detachable window chrome, monitor/edge selection and native snapping.
  SDTEST-1956..1959 cover placement, completed-tile detection, hide/reopen races
  and XRandR primary-monitor inventory. SDTEST-1960 tracks native/matrix QA.

- **2026-10-14**: Added SDUC-500 for tmux-native server pane management.
  SDTEST-1951..1955 cover startup framing, typed identity validation, scoped
  commands, independent control/input channels and exit status after EOF.
  Live fixture coverage is recorded in `tmux-pane-qa-2026-10-14.md`.

- **2026-10-14**: Amended SDUC-021 for Ctrl/Cmd-click precedence over tmux
  mouse reporting, full wrapped login URLs, scrollback wrap metadata, and
  Unicode cell coordinates. SDTEST-1945..1949 cover detection and click routing;
  SDTEST-1950 tracks native mouse-release/browser delivery coverage.

- **2026-09-30**: Amended SDUC-049/052 for saved local bind addresses, pending
  setup cancellation, retry ownership and bounded worker cleanup. Added
  SDTEST-1942..1944 and native forwarding QA evidence.

- **2026-09-30**: Amended SDUC-050/052/152/154 for configured reverse bind
  addresses, explicit remote listener cancellation, account-bound async
  results, current-token expiry and request draft cleanup. SDTEST-565 and
  SDTEST-1937..1939 pin the protocol and completion-order regressions.
  Native evidence and published Linux update validation are recorded in
  `feature-followup-qa-2026-09-30.md`. SDUC-499/SDTEST-1941 additionally pin
  retained reply authorship when the selected provider changes.

- **2026-09-30**: Amended SDUC-306/314 after loopback SSH/tunnel QA:
  uppercase/tag connection searches now match, and filtered combobox clicks
  preserve the displayed host identity (SDTEST-1025, SDPATCH-046/SDTEST-1933).
- **2026-09-30**: Amended SDUC-228/475/476/489 after native X11 visual QA:
  request-sheet opening/closing retains keyboard focus, cockpit searches keep a
  visible text viewport, and onboarding/navigator labels inherit theme text.
  SDTEST-1930..1932 record the remaining automated GPUI gaps; dated screenshots
  and verified journeys are in `visual-qa-2026-09-30.md`.
- **2026-09-30**: Amended SDUC-001/018/020/431 with SDTEST-1926 through
  SDTEST-1929: malformed Unicode palette colors are ignored safely, accents
  remain attached at the right margin, and full reset retains PTY replies and
  command-completion generations without retaining old output.

- **2026-09-10**: Amended SDUC-414 with SDTEST-1925: assistant answers are laid
  out at the thread's definite content width, so Markdown tables no longer
  collapse to one glyph per column, and compact user bubbles are sized from
  their shaped text instead of a per-character estimate.

- **2026-09-09** — Amended SDUC-443 with SDPATCH-045 and SDTEST-1918 through
  SDTEST-1920: the compact Dev rail scrolls independently between its fixed
  brand and Settings anchors, while viewport-bounded menus scroll and reveal
  their checked current destination.

- **2026-09-09** — Amended SDUC-228 with SDPATCH-044 and SDTEST-1917: all
  New Request close routes now share a complete dirty-draft guard, the safe
  confirmation action preserves buffers and restores focus, and only explicit
  discard or successful creation clears the draft. Confirm-dialog backdrops
  can own the transparent native window radius directly.

- **2026-09-09** — Amended SDUC-440 with SDPATCH-043 and SDTEST-1916: every
  User action now participates in Tab traversal, shared Button/IconButton
  controls paint a retained non-geometric focus ring, and rich recent/main
  request rows expose the same focus and Enter/Space activation contract.

- **2026-09-08** — Amended SDUC-440 with SDTEST-1913: Mes sites now
  distinguishes a genuinely empty account from a search with no matches. The
  latter names the interpolated query, exposes only a clear action, and restores
  the full 100-site directory without suggesting unrelated Manage or sync work.

- **2026-09-08** — Amended SDUC-440 with SDTEST-1915: User shell navigation
  and the Mes sites heading/search now stay outside the virtualized directory.
  The 100-site account can scroll deeply while the current page, filter, and
  all four User destinations remain available.

- **2026-09-08** — Amended SDUC-228 and SDUC-229 with
  SDTEST-1613/1910/1911/1912/1914:
  New Request preserves its natural form height inside the sheet scroller at
  600 × 400 and shares detail's full-width compact layout while retaining a
  480 px wide sheet; User request identity remains fixed above long threads at
  compact and wide widths, short threads align at the top, and long threads
  still open on their latest exchange; Support Tickets and Requests share a scale-aware short
  detail that keeps both the conversation and Composer usable at the same
  official window minimum. Support drafts are scoped by surface and record,
  survive navigation for the session, clear only after successful send, and
  are purged on logout.

- **2026-09-01** — Amended SDUC-499 with SDTEST-1902/1903/1909: the wide cockpit
  removes its duplicate session tab strip, adds a real local tree plus a
  session/host/path-fenced SSH browsing contract, and projects trace-backed
  changes into a persistent inspector. Manual Local↔SSH target switches now
  choose target-valid working-directory defaults instead of submitting a
  client-only path or rejecting the remote-home sentinel.

- **2026-09-01** — Amended SDUC-475 with SDTEST-1904/1905/1908: manual SSH
  targets use an exact remote-home sentinel instead of inheriting a local
  absolute path, while catalog-backed runs translate the matching checkout
  root and preserve their validated relative suffix. Remote browsing admits
  only one bounded absolute home returned by the selected SSH host.
- **2026-09-01** — Hardened SDUC-499 with SDTEST-1895..1898: a session-wide
  monotonic sequence now orders equal-time conversation and trace rows, while
  the shared local/SSH stream framer bounds newline-free provider output and
  recovers after one omission. Explicit surface visibility, not selected
  navigation identity, now consumes session unread state.

- **2026-09-01** — Added SDUC-499 and SDTEST-1879..1881 for named concurrent
  agent sessions, lifecycle/attention state, typed provider traces, bounded
  untrusted output, and restart-safe durable state that excludes provider
  resume identifiers.

- **2026-08-30** — Settled the hunk half of `benfavre/shelldeck#128` as a
  design record rather than a feature. No behaviour changes and no new SDUC or
  SDTEST: the outcome of `benfavre/shelldeck#163` is that hunk-level staging is
  not representable, and would not become representable by adding a field.
  SDUC-495 is already correct as written, because it describes the hunk as what
  it is: the anchor a comment resolves a line against.

  Three findings, each sufficient on its own. **A hunk has no identity to close
  a write over.** It is not a property of the repository but of a rendering:
  the same pair of blobs decomposes into three hunks at `-U2` and two at `-U3`,
  the boundary and the added lines both move when `diff.indentHeuristic` is
  toggled, `-w` yields a different set from the default, and a `.gitattributes`
  textconv driver makes the same blob pair produce none at all. Two hunks in
  one file can carry byte-identical bodies with their full context, so content
  addressing alone is ambiguous inside a single file. **The hunk on the wire is
  not an observation of the worktree a write would touch.** At the pinned
  revision, `DiffHunk` and `ReviewFile` are constructed in exactly one
  non-test place, the decoder, so nothing in `bext-stack/automonique` builds a
  hunk from a repository, and the git worktree adapter that PR #225 added
  contains no occurrence of "hunk" at all. A path is both server-owned and
  observed; a hunk id can only ever be the first. **And git offers no fenced
  mechanism.** `git add -p` is `git diff-files -p` followed by `git apply
  --cached`, which matches context at any line offset: it exits 0 against an
  index the patch was not minted from, and when the reviewed region has been
  removed it writes the change into a different, similar region instead, with
  no error.

  What *is* representable is a partial-file index write closed on the resulting
  blob object id, with the selection re-derived server-side from a pinned blob
  pair rather than named by the client. That keeps the file as the unit the
  server closes over, but it needs an upstream family and it inverts the
  invariant PR #225 was built on, where every write names a path and lets git
  supply the content. It is deliberately not built. The dormant `StageHunks` /
  `UnstageHunks` reducer in `workspace_review.rs` now carries the reason at the
  site, because its `MutationTargetFence::LocalReview` pins this crate's own
  review revision and would fence a git write against nothing.

- **2026-08-29** — Amended SDUC-495 with capability-fenced file-level staging,
  unstaging, committing and conflict resolution, and added SDTEST-1867..1873.
  This was the last open item of `benfavre/shelldeck#128`, and it was blocked
  on the same kind of contract gap as the batch delivery before it: a proposal
  id plus a snapshot revision does not pin a worktree, so a staging
  confirmation digest would have had to commit to the `HEAD` object id and the
  index state, and no projection carried either. `bext-stack/automonique`
  PR #225 earned that field set from a mutation-free preflight of the
  repository, and ShellDeck now consumes it.

  The controls follow `delivery.rs` rather than a second shape: a read-side
  projection reporting what the server proved, plus the exact missing fence
  when it proved nothing. Absence *is* the withholding — the three staging
  kinds share one capability type but not one grant, so a deployment that
  installs index writes without committing advertises no `Commit` entry and
  that proposal keeps its observation badge and grows no button. SDTEST-1867
  demonstrates that rather than asserting it: the same run drives stage and
  unstage end to end to a dispatchable confirmed preview, then grants the
  commit and watches the third control appear from unchanged projection code.

  `conflict_resolutions` lists one entry per side git actually recorded,
  because the side decides which blob lands and is therefore inside the
  confirmation digest; a file holding both sides renders two controls
  (SDTEST-1869). A stale worktree withdraws the control locally: the server
  mints the digest over the commit `HEAD`, the whole index and every named
  path, so comparing it against a fresher capability document is the
  head-and-index comparison, and the observation is exposed so a reader can see
  the fence rather than trust one exists (SDTEST-1868).

  Two findings worth recording. The confirmation guard in `review_action` was a
  local `matches!` on the rerun rather than the contract's own
  `requires_confirmation()`; the confirmed set grew from one member to eight
  with this protocol revision, and the stale spelling was already letting
  `merge_pull_request` mint previews the transport could no longer encode. And
  the custody disk format did not understand any of the four staging families,
  so preparation would have returned "unsupported action" and the dispatch
  would have died at the fence — the same defect PR #161 found for the batch
  delivery after PR #160 asserted the format already knew "these actions".
  SDTEST-1870/1871 drive the whole store rather than only the enum.

  Hunk-level staging is still not representable and was not invented: proposals
  list file ids, and `ReviewAnchor`'s hunk id serves comments only. The #128
  item therefore ticks for the file half and needs the hunk half called out as
  a protocol follow-up.

- **2026-08-29** — Expanded SDUC-495 with capability-fenced batch delivery of
  review comments to the authorized session, and added SDTEST-1863..1866. The
  item was blocked on a contract gap, not a client one: `ReviewCapabilities`
  advertised only `rerunnable_checks`, so nothing could fence the control.
  `bext-stack/automonique` PR #221 lands `agent_deliverable_comments`, and the
  send control now exists only for the comments it names, with every coordinate
  taken verbatim from it.

  This is the unconfirmed lane, deliberately. A rerun needs a digest because
  the client names the target and the effect fires in a system the daemon does
  not own; delivery reaches a registry-owned session that is never on the wire,
  at a snapshot revision fenced twice server-side, over a note set fenced by
  the server's batch arm. Minting a receipt correlation would have been worse
  than redundant — the host's receipt lookup skips a retained action carrying
  one, so the client would have made its own receipt unfindable.

  The advertisement is what replaces the digest, so it must be re-read after a
  receipt settles rather than reused; a reused list is stale by construction,
  because settling moves the comment out of `not_sent`/`refused` and bumps both
  the snapshot revision and the comment's own. SDTEST-1863 demonstrates that
  rather than asserting it: it replays the server's own eligibility rule, shows
  the advertisement retracting exactly the delivered comment, and shows the
  reused list refused even under a fresh idempotency key.

  The custody fence was not weakened to fit the lane. Batch delivery needs no
  confirmation digest but is still an exposed mutation, and the custody disk
  format knew only `AddComment`, `ApproveReview` and `RerunCheck` — so it could
  not be recorded at all and would have refused at the fence.

- **2026-08-29** — Expanded SDUC-495 with durable line-anchored review notes
  and extended the custody fence to every exposed mutation; added
  SDTEST-1853..1855, SDTEST-1858 and SDTEST-1859. Comments and approvals
  previously dispatched with no durable record at all: only the confirmed
  rerun crossed the fence, so a restart mid-dispatch left a posted comment
  indistinguishable from an unstarted one and its receipt actor was never
  retained. Notes are drafts bound to the snapshot revision they were written
  on, so a newer snapshot makes one explicitly stale instead of quietly moving
  it to a different line. Batch delivery of a selected note set to the
  authorized session stays unexposed:
  `automonique_protocol::platform_v2_transport::ReviewCapabilities` carries
  only `rerunnable_checks`, so the server can advertise no authority for that
  action and no receipt-correlation digest exists to make an ambiguous outcome
  recoverable.

- **2026-08-29** — Expanded SDUC-493 with a chronological attention activity
  surface and added SDTEST-1856/1857. The board carried the authoritative
  `observed_at_ms` but never used it: rows reached both surfaces in
  source-key order, so what looked like a feed was arbitrary, and a
  cross-workspace list kept every row of the first board ahead of the second.
  The desktop toast also named no destination, which made an actionable
  notification say only why it fired and never where it went.

- **2026-08-29** — Expanded SDUC-495 and added SDTEST-1843..1852: the review
  snapshot now projects into one combined conflicted/staged/unstaged/untracked
  worktree with per-file conflict state, and every preview is decided from
  declared metadata rather than trusted. Staging stays read-only and says why:
  Platform v2 `ReviewCapabilities` advertises rerunnable checks only, so no
  staging capability, confirmation digest, or receipt-correlation digest exists
  to fence a Git mutation, and a proposal's `git` authority inside the read
  snapshot is an observation rather than a capability. Hunk-level staging is
  not representable in the contract at all. The preview projection replaces
  invisible reordering scalars the protocol's control-free bound still admits,
  caps text shape, clamps declared rasters into a bounded placeholder box
  without decoding pixels, and describes sanitized HTML without ever
  interpreting it as markup or re-emitting it as source.

- **2026-08-29** — Added SDTEST-1842: the shared cross-client attention
  succession corpus (`platform-v2-attention-conformance-v1.json`, copied
  byte-for-byte from Automonique) replays against the authoritative board.
  `automonique.platform/attention/v1` is `atomic_replace`, so no single
  snapshot says what a client must conclude after a sequence of reads; the
  corpus fixes that sequence and ShellDeck now proves it reaches the same
  outcome the contract records, including the cases where the honest answer
  is that the source is hidden rather than empty.

- **2026-08-28** — Narrowed SDUC-495 to the controls that have explicit server
  authority and added SDTEST-1822..1828 for confirmed-rerun capability fencing,
  durable pre-dispatch custody, restart lookup-only recovery, correlated-only
  receipt routing, actor retention, storage refusal, and absent unsupported UI.

- **2026-08-28** — Expanded SDUC-493 and added SDTEST-1816..1821 for the
  canonical Platform v2 attention source inventory, source-atomic revision
  reducer, source-scoped deterministic UI identities, and bounded durable local
  read/notification custody. Follow-up hardening added authenticated complete
  baseline/gap resync, cross-process notification reservation, size admission,
  and no-follow/reparse-fenced storage. SDTEST-1829..1841 then activate the
  authenticated board in Workspace/Fleet: provider coordinates stay bound to
  their fresh WorkContext session, polling/remapping hides or retires stale
  boards, visible native surface transitions precede read custody, and
  same-process notifications retain exact revision-bound activation. Native
  cold-launch/OS-launch routing remains a separate integration milestone.

- **2026-08-28** — Hardened SDUC-435 and added SDTEST-1813..1815: Windows now
  handles Explorer's `TaskbarCreated` broadcast through an invisible top-level
  tray owner, re-adds the retained HICON with fail-closed availability, and
  exercises GPUI's ICO selector plus `CreateIconFromResourceEx` on native CI.

- **2026-08-28** — Amended SDUC-434/435 after moving every desktop tray to
  GPUI's native backend: Linux no longer initializes GTK/AppIndicator, native
  availability remains authoritative for hidden start, and counters/signed-out
  actions use portable disabled labels with foreground-thread event delivery.
  Added SDTEST-1812 for Windows ICO decoding and visible-icon registration.

- **2026-08-28** — Amended SDUC-443 and added SDTEST-1808: status counters
  now use semantic icons, numbers, 20 px hover targets, and localized tooltips;
  the wide Git branch is anchored to the geometric center outside the flex
  flow. Replayed at 600 and 1,210 px after catching the former flex regression.
- **2026-08-28** — Added SDUC-498 and SDTEST-1807: Instance SDK failures now
  use their own bilingual presentation instead of Manage semantics. The real
  loopback 404 was replayed at 600 and 1,210 px, with a contained error notice
  and the technical route/status retained only in logs.
- **2026-08-28** — Added SDUC-497 and SDTEST-1806: long labels in the titlebar
  site chip, site rows, section heading, and Manage-area rows now show an
  explicit Unicode-safe ellipsis and expose their untouched value in tooltips.
  The switcher was replayed at 600 and 1,210 px on the real Manage directory.
- **2026-08-28** — Amended SDUC-414 and added SDTEST-1805: compact Assistant
  Sheet titles gain a source-level visible ellipsis because GPUI can clip a
  multi-run `StyledText` without painting its CSS ellipsis; short and wide
  titles remain unchanged beside the intrinsic task/actions chrome.
- **2026-08-28** — Added SDUC-496 and SDTEST-1804: account, mode, and site
  dropdowns close before the command palette opens through any entry point and
  are reset again on destination changes, preventing stacked or surviving
  global chrome overlays.
- **2026-08-28** — Amended SDUC-443 and added SDTEST-1803: the compact Dev
  status bar prioritizes live counters and bounded notifications, suppressing
  branch, shortcut hint, and default version metadata below 800 scale-aware
  logical pixels while preserving the complete wide row.
- **2026-08-28** — Amended SDUC-409/443 and added SDTEST-1800/1801/1802: at
  narrow Dev widths, Recent Activity stacks actions below wrapping titles,
  Sites uses contained cards plus one scrollable detail view, and Scripts uses
  an explicit list/editor master-detail switch. All three breakpoints follow
  the UI scale and preserve their wide layouts.
- **2026-08-28** — Amended SDUC-476 and added SDTEST-1799: Platform polling
  uses a bounded failure backoff with one diagnostic per outage, while its
  persistent error notice reserves layout space instead of covering sessions.
- **2026-08-28** — Amended SDUC-476 and added SDTEST-1798: the Platform
  cockpit switches from fixed desktop columns to explicit full-width Resources
  and Sessions views below a scale-aware 1,000 logical pixels.
- **2026-08-28** — Amended SDUC-460 and added SDTEST-1797: Outlook Content-ID
  image markers resolve against same-message attachments or become a localized
  unavailable-image label across all request/ticket conversation surfaces.
- **2026-08-28** — Amended SDUC-486 and SDTEST-1725: Support navigation and
  home counters retain the authorized server total when the loaded request page
  is capped, while the virtual list remains bounded to the rows received.
- **2026-08-27** — Amended SDUC-414 and SDTEST-1600: below the Assistant
  Sheet's two-column breakpoint, history now swaps with the conversation as a
  full panel instead of collapsing into a clipped 94 px rail that steals width
  from messages and the Composer.
- **2026-08-27** — Amended SDUC-440 and SDTEST-1795: compact User site and
  request rows now place identity above actions or metadata, with explicit
  inter-item and inter-row spacing; the wide rows keep their original layout.
- **2026-08-27** — Amended SDUC-440 and SDTEST-1795: the User home header and
  illustrated banner now share a scale-aware 600 px compact breakpoint. The
  banner keeps its counter and localized copy inside a measured safe zone
  without changing the wide composition.
- **2026-08-28** — Added SDTEST-1809 for a real SSH transport acceptance of
  the fixed workspace subsystem: exact prepare/release plus prepare/resume into
  the descriptor-retained clean repository, using the production client and
  no path-bearing SSH exec request.
- **2026-08-28** — Expanded SDUC-493 and added SDTEST-1810/1811 for
  revision-bound retained attention rows and exact native workspace/pane/tab
  activation without inferring coordinates from review events.
- **2026-08-28** — Added SDTEST-1792 so line and comment selections cannot
  cross a project/workspace switch or review-snapshot revision boundary.
- **2026-08-28** — Expanded SDUC-495 and added SDTEST-1791 for exact
  batch-to-agent, Git proposal, CI rerun, and pull-request merge previews while
  preserving the existing dispatch-once and receipt-lookup-only lane.
- **2026-08-28** — Amended SDUC-491 and added SDTEST-1780 after auditing the
  SSH/SFTP boundary: remote lifecycle stays fail-closed before progress while
  no beneath/no-follow helper exists, and the minimum fixed-subsystem,
  descriptor-retained receipt protocol is now explicit.
- **2026-08-28** — Added SDUC-495 and SDTEST-1781..1785 for the exact native
  review comment/approval preview seam, captured connection/target revalidation,
  typed dispatch/lookup client lanes, the execute-once then lookup-only reducer,
  and workspace-bound ambiguous receipt lookup.
- **2026-08-28** — Added SDUC-494 and SDTEST-1772..1779 for the exact shared
  Platform v2 review fixture, semantic projection, stale/unavailable behavior,
  exact-mapping target admission, negotiated typed read lane, and apply-time
  rejection of review observations attributed to a switched workspace or a
  replaced Platform endpoint/credential generation, plus byte-exact render
  corpus parity and actual native badge semantics for every declared case.
- **2026-08-28** — Hardened SDUC-491 and added SDTEST-1763..1771 for durable
  restart journals, immutable OID/repository/clean-state adoption, no-follow
  root/target authority, leaf-bound Git cleanup with post-quarantine identity,
  closed-receiver compensation, and owned process-tree cancellation/reaping
  including Windows Job Objects and a descendant-held-pipe deadline, plus
  detached PTY publication after the durable catalog boundary.
- **2026-08-28** — Amended SDUC-489/491 with the production local-folder and
  ShellDeck-owned Git-worktree adapter, exact repository/branch/path adoption,
  operation-scoped cancellation cleanup, transactional catalog rollback, and
  resume-time root revalidation. SSH effects remain explicitly unavailable.
- **2026-08-27** — Bound comment/approval receipts to exact Platform mapping
  identity/revision and made attention resolve through workspace-keyed retained
  navigation, including same-checkout Browser isolation.
- **2026-08-27** — Hardened SDUC-492/493 and added SDTEST-1759..1762 with
  section/hunk-bound anchors,
  current-grant and exact-workspace revalidation, recoverable terminal ledger
  acknowledgement, no-follow maximum-plus-one persistence reads,
  catalog-validated attention surfaces, and Fresh-preserving delivery state.
- **2026-08-27** — Added SDUC-492/493 and SDTEST-1751..1758 for combined
  workspace review state, bounded inert previews, workspace-keyed draft CAS,
  separately scoped typed revision fences, durable reconciliation obligations,
  local-read-separated attention targets, nested-agent state, and stale-fenced
  delivery evidence. Native process, adapter, decoder, and retained-GPUI proof
  is explicitly tracked Red/Yellow rather than inferred from reducer tests.
- **2026-08-27** — Added SDUC-488..491 and SDTEST-1729..1742 for the revisioned
  local/SSH project catalog, Platform v2 reconciliation mapping, portable path
  and authority admission, interprocess/Windows-safe persistence, canonical
  local and delegated SSH-beneath path admission, shared manual/task launcher,
  stale-fenced navigation and creation reducers, plus explicit Red
  GPUI/executor/card integration gates.
- **2026-08-27** — Added SDUC-487 and SDTEST-1726..1728 for the native retained
  transcript/composer, retention-gap replacement, exact revision fence, and
  no-replay receipt reconciliation contract.
- **2026-08-26** — Added SDUC-486 and SDTEST-1725: Manage returns privacy-safe
  request status counts before the selected status slice, and Support renders
  them with the same pill/badge structure as Tickets.
- **2026-08-26** — Amended SDUC-315 and added SDTEST-1723/1724: password login
  is now the sole initially visible path, recovery targets the real Manage
  page, and the four browser alternatives remain complete behind one disclosure.
- **2026-08-26** — Amended SDUC-481 and added SDTEST-1722: the Scripts and
  Assistant banners now focus one readable interaction at 560×200, while every
  number badge previously anchored near the bottom moves above the caption.
- **2026-08-26** — Amended SDUC-443 and added SDTEST-1721: the Dev rail now
  subordinates its brand mark, strengthens its active state, separates primary
  work from tools, and aligns Recent Activity's clock with the Aller menu.
- **2026-08-26** — Added SDUC-485 and SDTEST-1720: four divergent shortcut
  references now consume one ordered, translated, platform-aware catalogue and
  shared row; application key registration imports the same binding constants.
- **2026-08-26** — Amended SDUC-440 and added SDTEST-1719: Support's shared
  all-ticket count now uses the received list length as a lower bound, keeping
  the home, tab, header, and filter coherent when Manage omits or under-reports
  `counts.all`.
- **2026-08-26** — Amended SDUC-440 and the pending SDTEST-1414 recipe: the
  Support greeting now addresses the team directly in natural French.
- **2026-08-25** — Amended SDUC-310 and added SDTEST-1718: the two Dev-session
  controls embedded in the shared General tab now follow the same capability
  boundary as the Terminal and Editor tabs.
- **2026-08-25** — Added SDUC-484 and SDTEST-1717 after Mes informations mixed
  raw CM slugs, absent-value dashes and a second flag-derived role source. Role
  presentation is now shared, humanized and bag-first; empty optional rows vanish.
- **2026-08-25** — Amended SDUC-440 and added SDTEST-1716: User site rows now
  distinguish choosing the active filter from opening the public site or its
  Manage page; the public URL boundary accepts only credential-free HTTP(S).
- **2026-08-25** — Amended SDUC-440 and the pending SDTEST-1414 recipe after
  removing the duplicate Sites/Requests actions from the User home; the sole
  quick action now opens the distinct New Request composer.
- **2026-08-25** — Amended SDUC-228 and added SDTEST-1715: a successful
  `mine=1` response is authoritative even when Manage formats `requested_by`
  differently; the local identity predicate now serves only as the privacy
  fallback for a stale broader cache during a mode transition.
- **2026-08-25** — Added SDUC-483 and SDTEST-1709 after the post-login splash
  was seen reaching 100%, then restarting at 0% during its fade-out.
- **2026-08-25** — Amended SDUC-152 after the welcome promise wrapped into a
  visually left-aligned second line inside an otherwise centered task.
- **2026-08-25** — Amended SDUC-475 after the session setup still looked like
  four unrelated administrative fields: Agent, target and permissions now
  share one divided execution-context frame, the directory is its editable
  final row, and the free-form model override moved into the shared Composer
  footer. The Select interaction remains shared through SDPATCH-041
  (SDTEST-1705).
- **2026-08-25** — Amended SDUC-475 after provider latency left a blank Agent
  reply and Claude synthetic API errors appeared twice: the conversation now
  carries a bounded preparation indicator, and those synthetic records stay
  error-only (SDTEST-1675, SDTEST-1711).
- **2026-08-25** — Amended SDUC-475 after a second live turn exposed a Markdown
  rule, a non-scrollable shrinking transcript, and a rectangular Stop action:
  turns now use spacing, thread children retain height, and Stop matches the
  round Composer control (SDTEST-1712; GPUI recipe SDTEST-1713).
- **2026-08-25** — Amended SDUC-475 after the restored scroll exposed the
  Markdown child's intrinsic width: it now fills the definite conversation
  measure so table cells wrap instead of being clipped (SDTEST-1714).
- **2026-08-25** — Amended SDUC-475 after Claude control records flooded the
  console with repeated Ready rows and the transcript inherited document
  spacing: initialization is subtype-specific, activity is deduplicated and
  moved behind a bounded header popover, and the thread opts into compact,
  column-clipped Markdown (SDTEST-1675, SDTEST-1707).
- **2026-08-25** — Amended SDUC-475 after the Agents prompt still read as a
  large rounded card rather than a ShellDeck field: the shared Composer now
  inherits the exact Input chrome tokens across Agents, Support, Requests and
  the assistant.
- **2026-08-25** — Amended SDUC-152 after the pre-login screen mixed ShellDeck
  authentication with a second Inklura marketing landing: the installed app
  now keeps one product promise and removes the unrelated trial/statistics
  block.
- **2026-08-24** — Added SDUC-480 and SDTEST-1693/1694 for the stable ACP v1
  client host and fail-closed permission boundary.
- **2026-08-24** — Renumbered the integrated onboarding and UX repair entries
  after parallel work allocated the same IDs: they now use SDUC-481/482 and
  SDTEST-1695..1704. The existing terminal, motion, Manage, and ACP entries
  retain SDUC-477..480 and SDTEST-1687..1694 as sticky IDs.
- **2026-08-24** — Added SDUC-482 and SDTEST-1704 for the NAV-06/D-05 UX
  repair: unknown operational values no longer leak protocol English, live
  status counters are explicit and inflected, and Server Sync / Recent
  Activity keep one name across navigation surfaces.
- **2026-08-24** — Amended SDUC-475 with the agent console's responsive chrome
  contract: explicit scale-aware control rows and one centered prompt frame
  with one visible execution action (SDTEST-1705).
- **2026-08-24** — Amended SDUC-432 after both full-window attachment surfaces
  were found repainting all four floating-window corners: the lightbox and
  capture annotator now own the common radius and deliberately drop it when
  maximized.
- **2026-08-24** — Enforced SDUC-201's ambiguous-mutation contract with a
  retained idempotency key, immediate receipt reconciliation, and an exact-key
  retry path (SDTEST-1706).
- **2026-08-24** — Amended SDUC-200 and added SDTEST-1692 for explicit,
  namespaced Manage federation endpoints.
- **2026-08-23** — Added SDUC-477..479 and SDTEST-1687..1691 for
  reader-preserving stream follow, history-anchored terminal selection, and a
  shared reduced-motion / bounded-cadence animation policy.
- **2026-08-23** — Amended SDUC-201 and SDUC-476 for cursor-based steady-state
  refresh, exact attachment cursors, searchable multi-pane observation,
  reconnect-safe lease loss, approval/run previews, typed ownership refusals,
  and receipt reconciliation through the shared client.
- **2026-08-22** — Added SDUC-476 and retired the desktop fleet executor
  contracts: ShellDeck now remains a shared-platform client under every stale
  runtime-config combination.
- **2026-08-22** — Added SDUC-475 for the provider-neutral local/SSH agent
  console (Claude Code, Codex, DeepSeek via Jcode), including explicit target,
  access confirmation, resumable same-context turns, streaming output, and
  cancellation.
- **2026-08-20** — Amended SDUC-468: the mention wash became a padded, rounded
  chip (SDPATCH-041 on the gpui fork, where a run background was a bare
  full-line-height rect), and quoted turns — recent threads and the history
  panel — are coloured like composed ones.
- **2026-08-20** — Added SDUC-468 and SDTEST-1655…1661: resolved `@` mentions
  are coloured and tinted in the composer and in the thread. Required
  SDPATCH-039 (coloured runs in `InputState`, plus the `paint_background` call
  gpui needs for a run background to be visible at all) and SDPATCH-040
  (token colouring on the parsed Markdown tree, leaving the source untouched).
- **2026-08-20** — Added SDUC-468 and SDTEST-1655/1656 after a sync failure was
  reported showing "Connection error: cloud sync request failed: error sending
  request for url (http://127.0.0.1:8899/api/manage/shelldeck/sync)" in a
  notification. Manage errors are now classified in
  `cloud_account::classify_api_error` and rendered by `i18n::api_error_message`;
  the previous funnel, `cloud_account::user_message`, only stripped the Display
  prefix and is retired. Verifying the fix surfaced a second defect in the same
  offline path: the command palette is built once before the account is known,
  and was only rebuilt when the portal answered — so an unreachable portal at
  startup silently emptied every signed-in command for the whole session while
  the menu bar, rebuilt each render, still listed them.

- **2026-08-19** — Amended SDUC-465: the assistant's `+` now reuses the whole
  shared attachment chain rather than half of it. A region capture opens the
  annotation editor before staging, and a staged image opens the shared viewer
  from its chip, which gained a source-agnostic `LightboxItem` so it serves
  in-memory drafts as well as uploaded attachments.
- **2026-08-19** — Added SDUC-467 and SDTEST-1653/1654 after the welcome screen
  was reported rendering in monospace. The `"System Default"` sentinel named no
  real family, so every root skipped setting one and GPUI's monospace default
  showed through beside adabraka's Inter. Inter is now the resolved default
  everywhere and the interface shortlist is sans-serif only.
- **2026-08-19** — Added SDUC-464/465/466 and SDTEST-1622…1651 for the
  assistant composer's `@` mentions and `+` attachments. The two placeholder
  affordances became functional: mentions resolve typed references to eleven
  ShellDeck entity kinds behind a mode gate and a tenant/site gate, attachments
  are carried or explicitly refused per backend capability, and SDPATCH-038
  made the "⏎ envoyer" hint true in all four composers for the first time.
- **2026-08-18** — Promoted SDTEST-1584 to Green and made SDTEST-1585
  native-runner-aware. CI now runs `shelldeck-core` on macOS ARM64 and Windows
  x86_64 in addition to the complete Ubuntu job. The first Windows execution
  exposed a test that incorrectly expected Unix separators from a native local
  path helper; the corrected test pins Unix paths on Unix and drive-letter
  paths on Windows, while the production helper remains unchanged.
- **2026-08-22** — Replaced the desktop fleet protocol and runtime compatibility
  with the shared platform SDK. The native cockpit now handles resources,
  sessions, observation attachments and control leases as a client only.
- **2026-08-18** — Clarified SDUC-260 and completed SDTEST-332/333: every
  single-instance Bext operation now has contract coverage for its route, body
  where applicable, and required `X-Bext-App-Id` header. Production already
  routed all calls through the authenticated GET/POST helpers; no runtime
  behavior changed.
- **2026-08-18** — Completed SDTEST-070/083 for SDUC-091. App configuration
  and connection-store saves now prove their existing atomic replacement
  behavior through preserved hard links to the prior file versions; no runtime
  behavior changed.
- **2026-08-18** — Completed SDTEST-181 for SDUC-140. The password login mock
  now pins the exact authentication route and JSON body (`action`, credentials,
  and device name) as well as the returned token and account identity; no
  runtime behavior changed.
- **2026-08-18** — Completed SDTEST-267..269 for SDUC-202. The legacy Claude
  executor now builds its `Command` through an inspectable, non-spawning path
  that pins bot-compatible argv, removal of `ANTHROPIC_API_KEY`, and inheritance
  of `CLAUDE_CODE_OAUTH_TOKEN`; runtime process behavior is unchanged.
- **2026-08-17** — Amended SDUC-414 and added SDTEST-1621: compact Markdown
  headings now scale from the conversation body size, while non-compact
  document headings retain their fixed typography. H1–H4 were manually checked
  in an isolated 480 px GPUI render.
- **2026-08-17** — Extended SDUC-460 with SDTEST-1620 after tracing two malformed
  Support rows to Postmark e-mail ingestion. The known Outlook/Office
  `[generated image alt]<https://destination>` plain-text convention now renders
  as one labelled link without changing standard Markdown, standalone/spaced
  autolinks or the secure external-link confirmation.
- **2026-08-17** — Added SDUC-463 and SDTEST-1618/1619: Support Tickets and
  Requests share one bounded proportional master column and switch to explicit
  master/detail navigation on narrow windows. Empty details remain contained
  and side-effect-free rather than auto-selecting an arbitrary record.
- **2026-08-21** — Added SDUC-481 and SDTEST-1695..1698, and amended SDUC-440,
  for the role-aware first-run tour. The single four-step sequence became three
  runs chosen from the effective mode, the shortcuts slide became a strip on the
  last slide, and the mode slide is appended only for an account that can
  switch. Capping the card at a window-relative height with a scrolling body
  fixed a footer clipped off the bottom of the longest run.
- **2026-08-17** — Added SDUC-462 and SDTEST-1617 after reproducing an invisible
  Requests refresh control. Tickets and Requests now share one standard,
  labeled button while retaining their separate read-only refresh events.
- **2026-08-17** — Amended SDUC-437 and added SDTEST-1616: the technical status
  bar is now exclusive to authenticated Dev mode while its state and updater
  notifications remain live outside the rendered tree.
- **2026-08-17** — Amended SDUC-440 and SDTEST-1414, then added
  SDTEST-1614/1615 for the operational Support home. Counters now route to clean
  exact queues, while priority tickets and recent requests fill the dashboard
  with directly actionable work.
- **2026-08-25** — Amended SDUC-440 for the Support-home information hierarchy:
  the action banner retains « Commencer le triage », while the adjacent ticket
  preview is titled by its actual contents, « Urgences et non attribués ».
- **2026-08-17** — Amended SDUC-228 and added pending SDTEST-1613 after
  reconciling the stale UX audit with the fix already shipped in `65c5c89`.
  The User request thread scrolls independently while its reply composer stays
  fixed; the current X11 recipe covered both scroll limits.
- **2026-08-17** — Added SDUC-461 and SDTEST-1610..1612 for readable Slack
  titles throughout User requests and Support tickets/requests. The adapter
  resolves known mrkdwn links/references and normalizes list whitespace without
  changing the cached or server-side title.
- **2026-08-13** — Added SDUC-460 and SDTEST-1604..1609 for the shared secure
  Markdown boundary. Dynamic prose now renders consistently across Support,
  Assistant, Clippy, Fleet, Monique and site notes; raw/editable/executable
  content remains outside the rich renderer. Raw HTML and automatic remote
  images are suppressed, unsafe schemes stay inert, and HTTP(S) links require
  the common copy/open confirmation with exact-host external warnings.
- **2026-08-13** — Hardened SDUC-152/303/412/434/442 after the logged-out
  Assistant affordance exposed a broader execution-boundary defect. The menu,
  standalone palette and native tray now fail closed; global shortcuts, deep
  links, pinned connections and Dev actions re-check authentication/role at
  execution time; logout closes authenticated companion/runtime state and
  prevents terminal restoration across account boundaries. Added SDTEST-1602
  and SDTEST-1603.
- **2026-08-11** — Amended SDUC-414 and the pending SDTEST-1425 contract: Dock
  user bubbles now receive a definite compact-or-88%-capped width before
  Markdown layout, preventing both single-line clipping and GPUI's min-content
  collapse to one character per line. The assistant remains unframed prose and
  compact Markdown removes the trailing document margin from both roles. The
  composer's attachment/target actions are also injected once regardless of
  whether its context chip is visible, instead of duplicating both icons. The
  main-window Assistant Sheet now also preserves the window's two right-hand
  12 px `radius_xl` corners instead of painting a square panel over them or exposing
  a second, darker inner corner.
- **2026-08-11** — Amended SDUC-434: the screen-edge AI Dock now mirrors the
  floating main window's client inset and theme radius on its two exposed left
  corners while keeping its right edge square. Its 56 px activity rail is now
  the full-height sibling shown in the prototype instead of starting below a
  duplicate host toolbar; the 44 px header is confined to the conversation
  column and « Ouvrir ShellDeck » lives only in the bottom toolbox. The existing
  SDTEST-1392 Linux runtime smoke was repeated with composite/window captures to
  verify both the curved pixels and this two-column hierarchy.
- **2026-08-10** — Added SDUC-459 and SDTEST-1598/1599 for the complete semantic
  Support-request timeline. The demo exercises all thirteen prototype cases;
  optional future API fields default empty for backward compatibility, and
  polling preserves the reader's virtual-list position.
- **2026-08-06** — Windows-portability wave: added SDUC-455 (the
  `[terminal] default_shell` field is honored for new local terminals and
  splits — it was dead — with the platform-correct shell fallback chain and a
  home-then-`"."` PTY cwd, never `/`), SDUC-456 (SSH default key discovery is
  home-resolved, empty without a home), and SDUC-457 (local discovery and the
  Server Sync file browser are shell-free with honest Windows
  permissions/owner and `std::path` breadcrumbs). Amended SDUC-043 (explicit
  non-persistent TOFU with one warning when no home resolves, never
  `/root/.ssh`), SDUC-100 (device check-in sends the real hostname; terminal
  fallback is now `"ShellDeck"`, not `"unknown"`), and SDUC-284 (quote-safe
  Windows `Expand-Archive` paths). New tests SDTEST-1579..1591;
  SDTEST-1584 is `#[cfg(windows)]` and Yellow until a Windows CI test target
  exists. Back-filled SDUC-458 for the Jcode fleet executor that shipped
  without a use-case entry.
- **2026-08-06** — Amended SDUC-434 and added SDTEST-1578: reopening the AI
  Dock re-prepares the same Global context without invalidating the in-flight
  request gate (the pending reply used to vanish without spinner or error);
  only a genuine surface/title switch discards a stale reply.
- **2026-08-06** — Amended SDUC-445 (Clippy is reachable from the Sheet host
  via the new `OpenClippy` palette entry and a Sheet header pill, in addition
  to the Dock rail and tray) and SDUC-430 (an unsupported
  `clippy_replace_selection` capability renders a disabled localized row
  instead of autonomy buttons). Amended SDUC-453 and the SDTEST-1429 row: the
  quick-action tile redesign removed the tooltips and the button-variant
  visual code the entry promised; the submit/prefill distinction is
  behavioral only.
- **2026-08-06** — Amended SDUC-449 for X11 external-window filter parity
  (SDPATCH-113: EWMH dock/menu/toolbar/tooltip/popup-menu/dropdown-menu/
  splash/notification/utility types and `WM_TRANSIENT_FOR` windows excluded,
  matching Windows/macOS) and the compositor-detection contract
  (`gpui::guess_compositor()` via `companion_desktop::is_x11_session`;
  `XDG_SESSION_TYPE` retired); registered SDTEST-1594..1597. Amended
  SDUC-432: Linux area capture reports a dedicated tool-missing error
  distinct from cancellation (SDTEST-1593 Red).
- **2026-08-06** — Renumbered the assistant-routing use cases to SDUC-452..454
  (formerly SDUC-445..447 on `feat/composer-partage`): the Clippy / desktop
  companion work merged first and holds SDUC-445..451. IDs are sticky, so the
  collision is resolved by giving the later allocation fresh numbers; the
  affected SDTEST rows (1427..1432) now reference the new IDs.
- **2026-08-06** — Reconciled SDUC-445 with SDUC-454 at merge time: Clippy
  transforms share the assistant Submit path but carry no user message, and
  `complete_assistant_turn` now skips the action router entirely for such
  turns, so untrusted clipboard content can never surface a typed action
  (extends SDTEST-1427). Clippy also became an `AiActivity` reachable from the
  Dock rail and both hosts of the redesigned assistant.
- **2026-07-30** — Extended SDUC-448/449/451 and added SDTEST-1571..1577 so
  gravity discovers windows after a fall starts, applies the actual drag-release
  velocity before prediction, trajectory-ranks the first reachable top by exact
  projected time of impact, and lands on visible chrome instead of falling directly to the
  display floor. Subsequent updates revalidate one captured stable ID and never
  promote an older unvalidated fallback, avoiding repeated synchronous full X11
  scans. X11 snapshots include validated EWMH `_NET_FRAME_EXTENTS` when
  available; native Wayland clients remain outside the X11 geometry provider.
- **2026-07-29** — Hardened SDUC-448/449/451 and added SDTEST-1547..1562 plus
  SDTEST-1570 for impact-time diagonal collision, deterministic platform ties,
  changed work-area floors, preserved catch-up landings, fractional frame time,
  bounded live fall-platform refresh, safe attachment/config cancellation,
  active-drag outside release, stale throw suppression, rounded native moves,
  OS reduced motion, a bounded idle-flourish duty cycle, true platform work
  areas, Windows no-focus overlays, and a localized native-Wayland capability
  warning.
- **2026-07-29** — Extended SDUC-451 and added SDTEST-1529..1546 for live
  magnetic preview, stable-ID hysteresis and release validation, shared
  preview/commit/follow perch geometry, target-display DPI scaling, throttled
  full-list plus targeted locked-window refresh, exact screen-floor bounds,
  autonomous unmaximized-window filtering, and deterministic wall/ceiling
  collision response.
- **2026-07-29** — Extended SDUC-451 and added SDTEST-1505..1528 for the
  standalone deterministic AABB companion physics/runtime: drag-release outer
  top-edge snapping, one-way window-top floors, screen-floor fallback, stable-ID
  attachment/follow after snapping or landing, disappearance-to-fall recovery,
  reduced/off/still suppression, cached event-driven snapshots, snap-display
  adoption before disappearance floor recovery, subthreshold-jitter click
  preservation, and mid-fall climbing-disable platform clearing.
- **2026-07-29** — Extended SDUC-451 and added SDTEST-1500..1504 for stable
  external-window identities, top-edge attachment, movement and resize following,
  redundant-move suppression, disappearance recovery, and generation-cancelled
  low-rate monitoring only while a character is attached.
- **2026-07-29** — Extended SDUC-451 and added SDTEST-1494..1499 for production
  PNG-backed procedural poses, distinct mascot personalities, bounded varied
  roam targets, one-shot idle flourishes, real-time frame pacing, DPI-aware drag
  thresholds, and suppression of redundant native window movement.
- **2026-07-29** — Added SDUC-451 and SDTEST-1491/1492 after clarifying that
  companions are standalone interactive desktop characters, not AI Dock art.
  The overlay now accepts direct dragging across displays, bounded click and
  double-click reactions, and resumes event-driven roaming after interaction.
- **2026-07-29** — Added SDUC-450 and SDTEST-1489/1490 after live launch showed
  the character picker was technically present but hidden below theme controls
  and required a second enable toggle. File, palette, and tray routes now land
  directly on visible cards, and selection applies immediately.
- **2026-07-29** — Added SDUC-445..449 and SDTEST-1460..1488 for the native
  Clippy clipboard assistant, privacy and stale-selection contracts, selectable
  character persistence, deterministic desktop simulation, multi-display
  routing, pointer-interactive overlays, and honest Wayland fallback.
- **2026-07-29** — Hardened SDUC-228 and added SDTEST-1433: User-mode request
  polling now forces owner scope, while the dashboard independently filters
  counters and recent titles to the signed-in requester.
- **2026-07-29** — Added SDUC-454 and SDTEST-1430..1432 for typed
  natural-language workflow routing, exact target revalidation, and the
  existing review/confirmation boundaries.
- **2026-07-29** — Added SDUC-453 and SDTEST-1429 for typed Assistant shortcut
  behavior: immediate contextual submissions versus editable composer prefill.
- **2026-07-29** — Extended SDUC-285 and added SDTEST-1225: development
  builds without the embedded update-verification key now keep the updater
  silently disabled, while signed release builds retain strict verification.
- **2026-07-29** — Added SDUC-452 and SDTEST-1427/1428 for explicit
  conversational request preparation from both Assistant surfaces, with strict
  routing, normal-chat fallback, and the existing unsent review boundary.
- **2026-07-29** — Extended SDUC-414/418 and added SDTEST-1425/1426 for
  Markdown rendering of durable conversations and free-form read-only analyses,
  while structured and executable/editable outputs retain their typed/raw
  presentation.
- **2026-07-29** — Extended SDUC-438 and added SDTEST-1424 for the contextual
  Monolith motions used by AI generation, terminal startup, and site discovery.
- **2026-07-27** — Extended SDUC-432 and added SDTEST-1421..1423 for native
  capture annotation plus confirmed, coordinated deletion of posted request
  and Support images from both the discussion and Share storage.
- **2026-07-25** — Added SDUC-444 and SDTEST-1415..1420 for global-shortcut
  failure reporting, and renumbered the v0.6.4 shortcut-toast tests off
  SDTEST-1220/1221/1222, which were already held by the updater rows.

- **2026-07-25** — Added SDUC-441/442/443 and SDTEST-1200..1205 / 1210..1211
  for application chrome: proportional scaling of Workspace-drawn surfaces, the
  cross-mode application menu row, and the VS Code style sidebar rail.

- **2026-07-24** — Added SDUC-439 and SDTEST-1412/1413 for session-scoped SSH
  lifecycle reporting: protocol terminators, voluntary tab closes and clean
  remote exits stay silent, while unexpected transport loss identifies the
  exact connection.
- **2026-07-24** — Extended SDUC-429/434 and added SDTEST-1411 for live
  counter, pinned-connection and locale snapshots on the native tray owner
  thread across Linux, macOS and Windows.
- **2026-07-24** — Extended SDUC-434 and added SDTEST-1410 for the dedicated
  Retina macOS tray template generated from the canonical Monolith mark.
- **2026-07-24** — Extended SDUC-429 and added SDTEST-1407..1409 for the
  running AI-task tray count and direct single-instance Tasks-tab routing.
- **2026-07-24** — Extended SDUC-434/436 and SDTEST-1300/1302/1406 with
  complete FR/EN tray labels, live Linux relocalization, named Dock controls,
  an accessible palette search field, and bounded full-keyboard navigation.
- **2026-07-24** — Extended SDUC-406/407/434/435 and SDTEST-1320/1405
  for the idempotent `shelldeck://assistant` hand-off into the lightweight
  Dock runtime.
- **2026-07-23** — Extended SDUC-434 with immediate dynamic registration and
  unregistration plus persisted shortcut capture, validation, reset, visible
  native results, and asynchronous Wayland portal outcomes
  (SDTEST-1398..1404).
- **2026-07-22** — Extended SDUC-222/228 with the searchable request-site
  target and added SDTEST-1389/1390 for its wire contract and UI wiring.
- **2026-07-22** — Added SDUC-438 and SDTEST-1388 after auditing reachable
  dynamic icon names against the embedded Lucide subset.
- **2026-07-21** — Added SDUC-434..436 and SDTEST-1380..1386 for the standalone,
  single-instance AI Dock plus recoverable hidden startup.
- **2026-07-21** — Extended SDUC-432 and SDTEST-1373/1375/1377 to cover image
  replies and internal notes on Support tickets plus the Support requests composer.

- **2026-07-20** — Added SDUC-432 and SDTEST-1373..1375 for request image
  attachments, byte-signature validation, Share receipts, and the five desktop
  intake paths.
- **2026-07-20** — Added SDUC-429 and SDTEST-1367/1368 for the durable AI task
  center, legacy-draft migration, titlebar badge, target routing, and stop path.
- **2026-07-20** — Added SDUC-430 and SDTEST-1369/1370 for persisted
  per-capability autonomy and the non-bypassable high-risk confirmation rule.
- **2026-07-20** — Added SDUC-431 and SDTEST-1371/1372 for strict bounded
  Terminal diagnostic plans and separately confirmed read-only steps.
- **2026-07-21** — Added SDUC-433 and SDTEST-1376 for native wrapped-line
  cursor, selection, and caret-follow behavior in shared multi-line Inputs.
- **2026-07-24** — Amended SDUC-433 and SDTEST-1376 to explicitly cover
  mouse-wheel scrolling inside capped multi-line Inputs.
- **2026-07-24** — Corrected SDUC-151/152/309/310 to the deployed three-tier
  role model, capability-filtered actions, mandatory welcome screen, and
  cross-mode personal Settings surface.
- **2026-07-24** — Added SDUC-440 and SDTEST-1414 for role-specific User and
  Support home dashboards and capability-filtered onboarding.
- **2026-07-17** — Added SDUC-423 and SDTEST-1358/1359 for validated,
  explicitly confirmed AI priority and assignment triage.
- **2026-07-17** — Added SDUC-424 for non-submitting Support-to-request drafts.
- **2026-07-17** — Added SDUC-425 for bounded Terminal-to-request drafts.
- **2026-07-17** — Added SDUC-426 and SDTEST-1362/1363 for explicit,
  schema-validated naming of scripts, sessions, tunnels, and requests.
- **2026-07-17** — Added SDUC-427/428 and SDTEST-1364..1366 for typed,
  separately confirmed, bounded, and redacted AI actions.
- **2026-07-17** — Added SDUC-422 and SDTEST-1356/1357 for structured,
  non-submitting AI preparation in the New Request sheet.
- **2026-07-17** — Added SDUC-421 and SDTEST-1355 for virtualized User/Support
  request and ticket lists.
- **2026-07-16** — Added SDUC-419 and SDTEST-1352 after the macOS release
  matrix caught the platform-specific fourth `auto-launch` constructor
  argument.
- **2026-07-16** — Added § 22 contextual AI assistant (SDUC-413..416) and
  SDTEST-1338..1342 for fake-CLI connection tests, provider payload privacy,
  executable validation, stale-response rejection, and credential-free config.
  The connection test is diagnostic rather than a volatile per-process gate.
- **2026-07-16** — Added command-palette recently used ordering (SDUC-417,
  SDTEST-1343), capped at five commands per session.
- **2026-07-16** — Added integrated Support/Script AI draft workflows and
  persistent per-target pending drafts (SDUC-418, SDTEST-1344).
- **2026-07-16** — Completed phase 1 integrated AI analysis workflows:
  Support summary/triage and Script explanation/review (SDUC-418,
  SDTEST-1347).
- **2026-07-16** — Made integrated analyses read-only and internally
  scrollable, added inline AI generation to the Script form, and exposed the
  non-secret host directory to contextual AI (SDUC-415/418,
  SDTEST-1348/1349).
- **2026-07-16** — Structured Script-form generation now validates and fills
  name, description, language, category and body together, with one repair
  attempt for malformed provider output (SDUC-418, SDTEST-1350).
- **2026-07-16** — Added contextual Script correction after a failed latest
  execution; correction remains unsaved and never auto-runs (SDUC-418,
  SDTEST-1351).
- **2026-07-15** — Added § 21 Pinned connections (SDUC-411 persistence/sidebar,
  SDUC-412 dynamic tray routing). Tests SDTEST-1335..1337 cover backward
  compatibility and tray menu-id dispatch.
- **2026-07-15** — Added SDUC-410 dynamic terminal launchers: default
  shell always visible, Claude Code / Codex gated by executable discovery.
- **2026-07-15** — Added § 20 Recent activity (SDUC-408 durable JSONL
  store, SDUC-409 Dev surface with filters/search/open actions). Core
  tests SDTEST-1330..1332 cover the durable file contract.
- **2026-07-15** — Added § 19 deep links (SDUC-406 parse grammar,
  SDUC-407 single-instance + hand-off) for the `shelldeck://` companion
  feature. Tests SDTEST-1320..1323 in `config/{deep_link,single_instance}.rs`.
- **2026-07-07** — Initial catalogue.
- **2026-07-22** — Added SDUC-437 for the event-efficient workspace Git
  status used by the background companion mode.
- **2026-07-09** — Added SDUC-170/171/172 (Support timestamp aliases,
  Lucide channel mapping) and § 18 i18n (SDUC-400..405) following the
  rust-i18n landing (`.agents/i18n.md`, commits `ae99be5` +
  `0837c74` + `c1ef0f3` + `4bd6d21` + `f8c2ac5`).
- **2026-07-09 (later)** — Amended SDUC-060/061/300/301 wording after
  implementing SDTEST-034/036/1000-1024/1302. Contract corrections:
  `fuzzy_match` needle is NOT lowercased (caller's job);
  `fuzzy_match_indices` returns CHAR positions, not byte offsets;
  `substitute_variables` LEAVES missing placeholders unchanged instead
  of emitting empty.
- **2026-07-09 (D)** — Cluster D landed: SDTEST-030/032/033/037/044
  (validate_port, Connection accessors, ScriptLanguage runner_spec
  table, ExecutionRecord lifecycle). Introduced SDUC-104bis for the
  Connection accessor contract; SDUC-104 no longer conflates that
  with the cloud-sync merge rule. `display_name` fallback corrected:
  alias → hostname only, **no UUID fallback**.
- **2026-07-09 (E)** — Cluster E landed: SDTEST-016/017/018/019/020
  (parse_ls edges, nginx include tolerance + multi-name limitation,
  SyncProgress percent, rsync argv coverage). SDUC-076 amended: 
  `percent()` returns a percentage 0..=100, not a ratio 0..=1
  (initial catalogue was wrong).
- **2026-07-09 (F)** — Cluster F long-tail: SDTEST-035 (fence
  behaviour pinned as-is), SDTEST-038/039/040 (PM detect +
  dependency check + install lookup), SDTEST-042/043 (templates
  catalog invariants + `to_script`), SDTEST-069 (AppConfig defaults
  first-run pin). Closes the last "no-infra" pockets in
  `shelldeck-core::models` + `config::app_config`.
- **2026-07-09 (G)** — Cluster G cloud_sync P0: SDTEST-152/153/154
  (404/405 → GET fallback, 401 without retry). First mock-based
  cluster of the session; extends the zero-dep `TcpListener` pattern
  from `platform` / `issues` / `manage_support` to cover the sync
  entry point. SDTEST-154 is the load-bearing safety test — a bad
  token can never reach `merge_profiles` with an empty payload and
  silently prune every CloudSync connection.
- **2026-07-09 (H)** — Cluster H user/support priority list from
  reviewer: SDTEST-1052/184 (effective_mode truth table — non-super
  forced User), SDTEST-225 (7 support write body shapes + 401),
  SDTEST-295 (create_issue source elision), SDTEST-1053/1057
  (can_switch predicate — palette leak fix drafted), SDTEST-1054/185
  (MoniqueConfig::resolve_effective precedence), SDTEST-227/228
  (support agents empty + list order preserved), SDTEST-298
  (dispatch_issue instance_id body), SDTEST-246 (format_via_shelldeck
  prefix shape). Ported 4 pure fns to `shelldeck-core` (`AppMode::can_switch`,
  `AppMode::resolve_effective`, `MoniqueConfig::resolve_effective`,
  `format_via_shelldeck`) so the truth tables are testable outside
  GPUI. Workspace delegate call-sites drafted in the working tree,
  land in a follow-up commit once the concurrent i18n WIP merges.
- **2026-07-09 (I)** — Cluster I `known_hosts` (SDTEST-580..585 +
  bonus). Extracted `check_known_host_in(contents, …)`,
  `build_known_host_line(…)`, `add_known_host_to(path, …)` as pure
  fns testable without `$HOME` mutation (parallel-safe). MITM sensor
  + append-never-overwrites property. Full SSH FakeTransport for
  session/pool/tunnel deferred → [`INFRA_BLOCKED.md`](./INFRA_BLOCKED.md).
- **2026-07-09 (J)** — Cluster J release contract (SDTEST-1200..1203,
  SDTEST-1260/1261). `platform.rs` OS/arch key format + `darwin-*`
  forbidden; `include_str!`-based parity check between
  `release.yml`, worker `index.ts`, and runtime `current_platform()`.
  AutoUpdater cadence + hash-verify need injectable clock/HTTP →
  [`INFRA_BLOCKED.md`](./INFRA_BLOCKED.md).
- **2026-07-09 (K)** — Cluster K PTY Unix smoke (SDTEST-960/962/963/965/966,
  `#[cfg(all(test, unix))]`). Spawn/echo round-trip/resize/exit-code
  on Linux CI. macOS/Windows deferred (CI matrix) →
  [`INFRA_BLOCKED.md`](./INFRA_BLOCKED.md). Zombie-on-drop
  (SDTEST-967) needs impl decision — deferred.
- **2026-07-09 (L)** — Cluster L keychain (SDTEST-120/123/124). Pure
  key builders (`entry_key`, `passphrase_entry_key`) + hostile
  namespace-isolation test (SSH key path spelling out `user@host`
  proves the `passphrase:` prefix is load-bearing). Live smoke gated
  by `SHELLDECK_LIVE_KEYCHAIN=1`. macOS/Windows deferred (CI matrix)
  → [`INFRA_BLOCKED.md`](./INFRA_BLOCKED.md).
- **2026-07-09 (M)** — Cluster M long tail: SDTEST-084 (store mix),
  SDTEST-106/108 (ssh_config Include + never-writes),
  SDTEST-130/131/132 (themes builtins + fallback + fields),
  SDTEST-045/046/047 (ManagedSite constructors + url elision),
  SDTEST-155/156 (cloud_sync tags overwrite policy + no-dup).
  Contract correction SDUC-102: cloud is authoritative on tags,
  local additions ARE overwritten (initial inventory said
  "preserves" — aspirational, reality tested and locked).


## 32. Agents workspace continuity, interaction, review and delivery — 2026-10-15

### SDUC-550 — Durable conversation library and explicit context boundaries

Agents saves bounded conversations, drafts and presentation preferences in its
private `agents/sessions.json` file, restores interrupted runs as interrupted,
and excludes live provider resume identifiers from disk. A damaged, oversized,
or newer-format file is retained rather than replaced by an empty library.
Rename, pin, archive/restore, transcript search, duplication and Markdown/JSON
export operate on the retained conversation. A duplicated or context-switched
conversation never acquires the old provider's live execution authority.
Visible context boundaries identify provider/target/access/workdir/model changes;
old visible messages are not silently replayed into a new context. This contract
does not persist executable processes, queued attachments, or workspace tab layouts.

### SDUC-551 — Provider-aware composer, activity and adjacent workspace tools

The project chooser above the message field searches catalog worktrees and recent
session contexts, showing the local/SSH target and retaining each session's draft.
Selecting the current project does not reset unsent choices. Agent and permission
menus, model/reasoning selection, and a shared + context menu sit beside the input;
all remain usable at narrow widths. Changing agent clears its incompatible model
and reasoning choices. Valid unsent execution context is retained through the
core context setter when navigating to another session, so resume tokens cannot
cross authority boundaries. Running and checkout-bound contexts stay locked.

The composer remains usable during a run and can queue follow-up turns with
captured context. Queued items can be edited, reordered or removed; failed image
restoration or changed inputs retain the original queued item. File/text context
is bounded and explicitly attached as data. Local Codex supports image intake,
clipboard/screenshot capture, preview and annotation; unsupported providers and
SSH image delivery refuse rather than dropping input. Local file mentions are
scoped to the selected workdir. Explicit local Codex `model/list` discovery
provides searchable advertised models and their supported reasoning levels;
named known models validate captured image and effort support before launch.
Discovery is bounded and creates no inference turn. A catalog recommendation
does not resolve an omitted model; Codex retains its configured automatic
selection. Model overrides remain available as free text for other providers,
SSH, unknown custom models and failed discovery. Catalog presence is not proof
of inference entitlement. Message copy, quote and
edit-to-draft actions preserve the transcript.

The transcript renders typed plans, usage, source/artifact links, activity,
questions and advertised approval choices. Claude partial blocks and Codex item
snapshots avoid duplicate visible text, and streaming credentials are redacted
across chunk boundaries. Adjacent panels expose files, actual Git review, retained
terminals, local instructions, sources, browser snapshots and the session library.
Files open in the middle pane in a retained instance of the native custom editor,
with per-session/context tabs, syntax highlighting, search, undo and unsaved-close
handling. Conversation/Editor switching preserves buffers. Local image/PDF/binary
previews reuse the custom editor. The right Files pane stays available; on narrow
panes its drawer closes after opening a file so the editor remains usable. Files
navigation has breadcrumbs, scoped parent navigation, refresh, hidden-file filtering,
keyboard-accessible rows and active-tab highlighting. Directory traversal and rendered
pages are bounded. Remote browsing and text editing require Python 3 with POSIX
filesystem support on the SSH host. Remote documents use explicit external identities
and never become local filesystem save paths. Human Save requests check the captured
content revision; changed files retain the draft and report a conflict. Save completion
cleans only the acknowledged snapshot, preserving edits typed while the save runs.
Pending or failed saves retain the buffer. These editor buffers survive in-app pane
and session changes; unsaved edits are not persisted across app exit.

The displayed target is also the inspector's context; asynchronous results are
fenced to their original session and context. This is not cross-provider model
or tool discovery,
voice input, persistent workspace layouts or a universal live provider protocol.

### SDUC-552 — Actual local Git review with confirmed file operations

Local review reads bounded NUL-delimited Git status, staged/unstaged/untracked
content and exact file/index/HEAD observations rather than treating provider
traces as authoritative diffs. Renames, conflicts, binary unknown counts and
line anchors remain distinct. Turn cards describe observed before/after changes;
they do not claim agent ownership from timing alone. Safe stage/unstage and
commit operations require a concrete preview, user confirmation, current fences
and Git locks, preserving unrelated work. Undo additionally requires exact
agent edit evidence, so current CLI traces generally leave it unavailable.
Line feedback is appended to the corresponding conversation draft for explicit
submission. SSH Git review, hunk staging and a provider-independent ownership
proof are outside this contract.

### SDUC-553 — Explicit isolated browser snapshots and visual feedback

Historical snapshot interface, superseded by SDUC-557 on 2026-10-15. The
bounded capture library remains covered by its existing core contract tests.

An explicit HTTP(S) visit uses installed Chrome/Chromium with a fresh private
profile to capture bounded rendered DOM and a PNG under a deadline. Invalid URLs,
credentials, oversized output and invalid images refuse. Back/forward/reload
navigate URL history; desktop/mobile captures, DOM filtering, screenshot preview,
annotation and attaching feedback/DOM are supported. Screenshot delivery is
capability-gated to local Codex. The preview is a snapshot: it does not retain
login cookies, accept live page clicks/forms, expose console/network panels, or
provide a continuous agent browser-control session.

### SDUC-554 — Live local Codex interaction and exact one-shot decisions

Local Codex uses the installed app-server protocol for turn streaming, steering,
questions, interruption and approvals. Server-provided choices retain exact
request/run scope, expire and are resolved once. Read-only or unsupported
permission requests never grant authority; file approvals require an exact,
complete proposed patch. Context/sandbox mismatches refuse before turn creation,
and Stop uses a priority path even when the normal input queue is full. Rejected
steering leaves the draft available. SSH Codex and other providers do not inherit
this live local transport; unsupported interactions remain unavailable.

### SDUC-555 — Bounded local goals, recurring tasks and CLI readiness

Goals persist their objective, verification criteria, budgets and progress;
completion requires the exact scoped final verification marker and a clean run.
Every turn rechecks target/access/context and current Dev authority. Explicitly
opted-in read-only continuation begins only with the user's Start action and
pauses for questions, approvals, errors, drift or budget limits. Write-access
runs still require their own concrete confirmation. Recurring tasks save paused,
require explicit enabling and coalesce missed runs while the desktop app is open.
A task run is bounded to ten minutes; this is not a cloud scheduler. Restart
pauses interrupted goals instead of resuming hidden execution. CLI readiness
checks use bounded argv, discard raw auth diagnostics and expose only installation,
version and authentication readiness.

### SDUC-556 — Explicit local Git push and GitHub PR delivery

Delivery shows the reviewed branch/commit, origin, upstream divergence and dirty
file count. GitHub PR/check/readiness data is fetched only on request through the
local `gh` CLI. Push and create-PR flows prepare an exact preview and require a
separate confirmation before any network write. The PR form captures title,
multiline body and base; a private prepared `--body-file` preserves newlines.

Delivery revalidates workdir/canonical location, repository, branch, HEAD, full
snapshot/index and effective remote configuration. Push uses the captured commit
SHA and destination without force. PR creation uses explicit head/repository,
requires the published head to match, rechecks duplicate absence and verifies the
created PR's author, branch, commit and base. The ShellDeck repository enforces its
trusted-actor policy; other repositories display their own authenticated actor.
Expired, mismatched and replayed confirmations refuse. Dirty files and the index
are never staged, checked out or committed by delivery. Branch creation uses the
existing workspace launcher. SSH delivery, distinct fetch/push repositories,
multiple origin destinations, noncanonical GitHub origins and incomplete review
snapshots are not supported. No live push or PR mutation is part of the test suite.

### SDUC-557 — Shared native Chromium browser and scoped computer use

2026-10-31: SSH Claude Code and Codex runs share their context's desktop browser
through a run/server-scoped loopback reverse forward and temporary Python MCP
adapter. Private launch data uses SSH stdin; no desktop executable path or token
enters remote argv or saved provider configuration. Setup refusal prevents the
provider from starting. Browser close revokes access while the provider may
continue; Stop, completion, rejection and logout release the run grant. Python 3
and SSH remote-forward permission are required. Browser URLs use desktop network
semantics; remote loopback services need an explicit web port forward.

2026-10-30: Browser opens as a resizable companion to the conversation and
composer, stacking below it in narrow windows. The header globe hides/reopens
retained tabs; the pane close action releases that session’s browser and grants
without clearing the chat draft. Engine failures appear once, in the browser
pane. The expanded toolbox does not repeat primary header actions. Development
launches use `scripts/run-dev.sh --main` to include the Chromium runtime.


Conversation and the native editor share the main work pane; a live Chromium
browser opens alongside the conversation. Up to four session/execution-context browser instances retain eight
tabs each, including forms, navigation, cookies and local storage in separate
ShellDeck profiles. Native input includes pointer/drag/scroll, keyboard, UTF-16
IME, clipboard text, find, HTML popup menus, page dialogs, file choosers and
explicit download destinations. Related browser windows retain opener messaging.
The browser can attach a screenshot only to the selected conversation and exact
currently displayed draft context; unsent context changes supersede saved context.

The CEF helper renders live BGRA frames into GPUI; no external Chrome install,
snapshot fallback, X11 child window, or public debugging port is involved. A
missing engine reports an error. Scoped MCP tools attach to the next local
Codex, Claude Code or Automonique run, or SSH Codex/Claude Code run. Observation is the default. Control also
requires the visible browser toggle and a confirmed writable execution context.
Tool grants admit only the matching helper's tabs, including newly opened related
tabs, and expire on completion, rejection, Stop, browser close or logout. Secrets
stay outside saved ShellDeck sessions and global provider configuration.
Unsupported providers receive no browser capability.

Release payloads include the matching CEF engine on Linux, macOS and Windows.
Published runtime directories and data remain readable by the installed desktop
user, including macOS framework bundles. Linux AppImages explicitly include
the matching NSS modules Chromium loads dynamically, and verify the packaged
helper before release compression; the engine remains in one versioned path.
Linux/Windows engine versions stay at stable paths during updates; publishing a
new engine precedes replacing the main executable, and a failed replacement
rolls the new engine back. macOS ships and updates a complete signed app bundle.
Camera, microphone, screen sharing and browser permission grants are outside the
initial browser contract. See `docs/native-browser.md` and the browser test
inventory for native platform verification status.


### SDUC-558 — Production Agents launch and single-instance presentation

A normal `shelldeck` launch, `--agents`, or a macOS reopen opens the Agents
presentation through the normal production entry point. An existing ShellDeck
process accepts the handoff through the typed `shelldeck://agents` route;
`--main` and the in-app full-application action restore the full presentation.
In Dev mode, that full presentation also opens on Agents, positioned second in
the activity sidebar after Connections. Session restoration keeps terminal tabs
available without replacing the Agents landing view.
Normal cold launches preserve the start-hidden companion preference and defer
Workspace creation until needed; explicit `--agents` opens the window immediately.
Explicit deep links keep their destination. Conversation/session state stays in
the existing Workspace rather than a second process or example fixture. Welcome/login and current Dev
capabilities remain authoritative before Agents is exposed or an agent runs.

A primary retains its persistent file lock through the listener lifetime. Slow
startup or delayed acknowledgements cannot authorize a second primary. Waiting
launches retry handoff within the startup deadline; an unavailable live primary
returns a startup error, while a dropped/crashed primary permits stale takeover.
The existing handoff protocol may replay a navigation intent after an ambiguous
acknowledgement timeout; this lock guarantee does not claim exactly-once delivery.

Linux desktop actions and Windows Start Menu shortcuts pass the flag to the same
packaged executable, preserving the default ShellDeck launch and URL handler.
Both generated install scripts retain the same behavior for their platforms;
macOS uses its existing app bundle with `open -na ShellDeck --args --agents`.
AppImage packaging includes the matching versioned browser payload and refuses
incomplete resources, unresolved helper loaders, missing dynamic NSS modules or
failed dependency deployment. Linux release builds run the native packaged CEF
fixture before compression. This feature does not by
itself publish a release, change account roles, grant browser authority or add a
second application runtime. Usage: [agents-launch.md](../agents-launch.md).

### SDUC-559 — Remote sessions in the Agents sidebar

For an authenticated Dev account, Agents lists every remote session returned by
the account's Platform directory alongside its local conversation library.
Sessions do not require a local checkout mapping, attachability or control
permission to appear. Search matches remote summaries and IDs, including stale
and observation-only entries. Loading, empty and network-error states remain
visible, with explicit refresh and the existing periodic Platform refresh while
Agents is foregrounded. Settings, signed-out and non-Dev surfaces stop polling.

Selecting a full remote resource coordinate keeps the Agents sidebar visible and
opens Fleet's retained session detail. Observation and control use the existing
explicit attach/claim actions and server-issued permissions; selecting a row does
not attach or acquire control. Hidden local sessions keep unread output until
they are selected again. Directory replacement removes vanished entries; account
reset clears the shared directory and remote selection is retired when access is
lost. Selection and drafts use the complete authority/kind/id coordinate. An
ID-only link refuses ambiguous matches, and delayed follow-up receipts preserve
newly edited text. No email-specific role override or second session store is introduced.

### SDUC-560 — Durable verified task supervision

Fleet and Agents share a task board for the exact mapped Platform v2 project and
user workspace. Users draft objectives, artifact criteria, task dependencies,
attempt/time limits and plan concurrency, then confirm the complete plan. The
Automonique daemon owns admission, execution, recovery and verification. Current
execution uses private per-attempt workspaces; it does not edit the project
checkout. Artifact existence, content and hash checks verify only the named
artifact property. Registered execution checks are not offered until supported.

The board shows queued, starting, running, pause requested, paused, verification,
verified and failure/cancellation states, dependencies, attempt counts and evidence
bound to the exact attempt and artifact revision. A provider's success claim is
not verification. Pause requests retain custody of an active attempt; Resume and
Cancel remain explicit revision-bound controls. Account, workspace or stale
revision changes invalidate actions and confirmations.

Lost mutation responses remain unknown. A private account-scoped dispatch journal
survives restart, blocks another mutation while unresolved, and never replays.
Read-only refresh followed by explicit inspection acknowledgment permits a new
operation without claiming that the earlier action succeeded. Unresolved records
are retained; only settled old history can retire from the bounded journal.
Coverage: SDTEST-2700..2706. No provider execution or deployment is required by
these deterministic client tests.

- **2026-10-29** — Refined SDUC-488/489 workspace entry: folder-first setup, inferred labels, one explicit open flow, progressive advanced options, and responsive retained-workspace layout.

- **2026-10-29** — Extended SDUC-488 with read-only SSH folder browsing and connection-scoped path selection.

- **2026-10-29** — Fixed SDUC-491 SSH Open project crash at the native/Tokio runtime boundary; added SDTEST-2721 for pending success, cancellation and worker failure outside Tokio.

- **2026-10-29** — Added safe removal of settled workspace attempts and unused projects (SDUC-488/491); stabilized imported SSH identity and bounded preparation with live progress.

- **2026-10-29** — Per user request, ordinary existing SSH folders now use standard SSH without a server-installed helper; managed subsystem support remains a separate low-level API.

- **2026-10-29** — Corrected SDUC-489 project entry to land in Agents with the saved checkout selected, without implicitly launching a terminal (SDTEST-2733).

- **2026-10-29** — Missing SSH profiles remain SSH and refuse execution; explicit Reconnect SSH repairs idle project conversations without losing folder, transcript or draft (SDUC-488/499, SDTEST-2734..2737).

- **2026-10-29** — Improved Agents composer readiness and missing-SSH navigation, removed repeated chooser names, and added empty search feedback (SDUC-499, SDTEST-2738).

- **2026-10-29** — Routed the shell sidebar toggle to the Agents session navigator, including focused launch and narrow local conversation overlays (SDUC-308/499, SDTEST-2739).

- **2026-10-29** — SDUC-558 retains the primary lock through listener lifetime, with deterministic delayed-start coverage (SDTEST-2741) and an explicit parent-controlled shutdown gate in concurrent-start fixture SDTEST-2643.

- **2026-10-29** — SDUC-499: conversation uses compact lifecycle activity and expandable run usage; local comparison diagnostics live in Changes, and SSH completion does not fabricate local snapshot failure. Single-checkout project navigation avoids duplicate labels; chat and composer share one readable width (SDTEST-2742).

- **2026-10-29** — SDUC-444 keeps absent Wayland portal guidance in Settings instead of two startup banners (SDTEST-1418); SDUC-153 protects saved account identity by refusing UI tests without an isolated profile (SDTEST-2743).

- 2026-10-29: SDUC-559 remote navigation now follows local projects, defaults collapsed with persisted choices, pages 20 records, supports attachable filtering and search across the complete directory, and separates lifecycle status from session identity. SDUC-499 project groups collapse independently; search temporarily reveals children.

- **2026-10-30** — Hardened exact remote-session selection/draft isolation and screenshot sharing after unsent context changes (SDUC-487/557/559, SDTEST-2770..2772).

- 2026-10-30: SDUC-281/283/285 updater audit serializes checks/downloads/installs, fences disabled pending operations, preserves an in-progress atomic swap, bounds network requests and cleans interrupted downloads; SDTEST-2780–2782 cover the regressions.

### UX review clarification — 2026-10-30

- SDUC-488 / SDUC-551: the Agents project picker's Add project action always
  opens project registration, not the New workspace launcher. Its destination
  rail is selected and Cancel returns to the existing Agents conversation.
  Opening a project succeeds into Agents as before; ordinary Workspaces forms
  cancel back to Workspaces.
- SDUC-067: script search uses the shared text input, with caret, selection,
  standard editing and an explicit clear control. Typing in the inline code
  editor does not edit the search query.
- SDUC-551: automatic reasoning stays implicit in the compact model trigger;
  explicit reasoning remains visible and full defaults remain in the tooltip
  and picker. New project conversations start as New session instead of
  repeating the project name.

Follow-up native review (2026-10-30): Files and Changes retain the same tab
navigation and close action; opening Changes refreshes its contents and ordinary
non-Git folders get an explanatory empty state. Recent Activity keeps short and
filtered lists at the leading edge (SDUC-409). Script draft editing exposes one
Save/Cancel toolbar and requires leaving editing before Run; Stop remains
available for an execution already in progress.

Chat latency clarification (2026-10-30, SDUC-475/499): local read-only chat
starts/completes without eager Git snapshots; Changes is available on demand.
Local write-enabled runs retain pre/post snapshots. Stream delivery uses bounded
ordered batches, with completion held behind trailing output. Background runs
do not request scrolling of another conversation. Rejected starts release run
inputs, refresh context controls and persist their failed state.

DeepSeek setup recovery (2026-10-30, SDUC-475): when Jcode refuses to reuse
OpenCode's existing DeepSeek credentials without consent, the failed turn shows
an explicit setup card, target identity, copyable `jcode repl --provider deepseek
--no-update --no-selfdev`, and Open target terminal. Opening the terminal never
runs the setup command or approves credential reuse automatically. The operator
responds to Jcode's prompt and explicitly resends the failed request. The guidance
also works for restored conversations and is scoped to the latest failed turn.

2026-10-30 — SDUC-475 Jcode chat normalization: connection/message-boundary/token
bookkeeping stays outside chat, tokens/model populate run details, tool JSON is
never answer text, and cumulative replacements/final answers update the existing
answer. Run metadata carries turn provenance; new runs/context changes reset it,
and old unproven labels are discarded on reload. Legacy Jcode bookkeeping is
hidden in presentation while retained history remains intact.

### SDUC-561 — Connect and resume a retained remote conversation

Select a remote directory entry in Agents to check it automatically; **Check connection** retries it. ShellDeck
reads its retained conversation and current command state without starting a
provider or claiming control. A supported, fresh server response exposes a draft
and **Review and resume**. Confirmation sends the exact session/revision through
the existing idempotent follow-up lane; the original server workspace and
permissions remain authoritative. History continues to poll and page independently
of live attachment. Refused/offline sessions retain guidance and a retry action.
Live Attach/Claim controls remain separate. Disconnect view stops local polling without stopping the remote session and preserves the draft. Logout clears retained state.

Automated: SDTEST-2802, SDTEST-2803, SDTEST-2804. Native fixture:
`SHELLDECK_PREVIEW_REMOTE=1 SHELLDECK_PREVIEW_CONNECT=1` on
`agent_console_preview`, with isolated XDG homes. No real remote run is started.

### SDUC-562 — Discover and reconnect native conversations over SSH

Agents offers a searchable saved-server picker and **Connect and refresh**.
Read-only SSH discovery groups recent Claude Code, Codex and Jcode conversations
by server and exact original folder, with provider icons per conversation,
timestamps, search, persisted collapse, independent folder pagination and explicit
partial-results warnings. Refresh failures retain previous rows marked stale.
Selecting a conversation shows its original server, native ID, folder and model;
**Reconnect in chat** rechecks SSH access, folder and current native metadata.
Long provider titles are retained in discovery and preview. Import creates a
UTF-8-safe display name within the local 160-byte budget with an ellipsis;
length never prevents reconnecting a valid native conversation. Reconnection
matches the exact source identity and preserves a saved user rename and draft.
No provider starts until Send. The next turn uses native resume in that exact
folder, defaults to read-only and bypasses catalog path translation. A changed
SSH destination blocks Send until reconnection. Native history is read from the original server and shown through the paged
transcript described in SDUC-563. Resume IDs are not
persisted: rediscovery/reconnection is required after app restart. Automonique
remains a separate typed Platform directory and refreshes independently.

Automated: SDTEST-2806, SDTEST-2807, SDTEST-2808, SDTEST-2809, SDTEST-2810,
SDTEST-2811, SDTEST-2812, SDTEST-2856, SDTEST-2857; SDTEST-1905 covers resume path mapping exclusion.
Native fixture: `SHELLDECK_PREVIEW_SSH=1` on `agent_console_preview`.


### SDUC-563 — Restore complete native SSH history before continuing

**Reconnect in chat** verifies the exact saved server, provider, native session ID
and original folder, then loads the latest page of the native conversation.
Claude Code JSONL, Codex rollout JSONL and Jcode JSON stores are read directly;
reading history never launches a provider, installs a helper, or writes to the
server. Exact-session lookup is independent of the recent-session inventory,
so old sessions and large Jcode stores remain readable.

The saved transcript includes user and assistant messages, tool arguments/results,
visible reasoning summaries and attachment notices. Transport bookkeeping and
encrypted reasoning payloads are not conversation text. **Load older** and
**Load newer** navigate all retained entries in bounded pages; long text is split
into labelled parts without discarding content. The initial snapshot pins a
normalized prefix: later appended turns do not invalidate paging. If earlier
stored content changes, a separate refreshed-history view reads the current
server snapshot without altering the original cutoff or local replies. Return
to the conversation to send; pagination and retries remain available in either view.
Missing files, changed identities and malformed history remain explicit errors.

Tool results and reasoning start collapsed inline; opening them never replays
the operation. Long encoded data is replaced by a size notice in messages and
technical output, with an explicit original-content toggle. Folding changes only
presentation: saved text, export, paging indices and immutable snapshots remain
exact. Technical results use literal monospace text rather than prose Markdown.

Passive history identity and the snapshot may survive application restart;
executable resume authority does not. Restoring or browsing saved history cannot
start an agent. A fresh verified reconnect restores the exact native resume
binding, while existing local messages remain intact. Changing the current chat
context does not silently retarget its retained history source.

Automated: SDTEST-2813, SDTEST-2814, SDTEST-2815, SDTEST-2816, SDTEST-2817, SDTEST-2818,
SDTEST-2842–2848, SDTEST-2852. Copy/reveal actions resolve the currently retained source;
delayed actions from another conversation, replaced snapshot or missing page are
refused without changing clipboard contents or stored history.
Native fixture: `SHELLDECK_PREVIEW_SSH=1` on `agent_console_preview`, with
isolated XDG homes. Each synthetic remote conversation returns 160 entries in
three pages, covering user/assistant text and tool results without network or
provider calls. Read-only live validation on 2026-10-30 covered all three native
formats, including a 57.8 MB Jcode file and an older page from that file. The
reader imposes a 128 MiB single-record safety limit, reported explicitly; it does
not impose that limit on a streamed conversation file.

Loaded pages with many entries share the variable-height timeline list. Paging
opens the requested page at its start, and fresh-history/back transitions retain
the original immutable source reference and unsent draft. Virtual rows resolve
copy/reveal actions against that exact current page rather than retained widgets
(SDTEST-2874).

### SDUC-564 — Complete Agents workflows remain coherent across navigation and recovery

The Projects sidebar resizes from its right edge in the full shell, focused
Agents window and narrow overlay. The drag respects UI scale and retains the
selected conversation and draft; release outside the pane ends resizing.
Width is saved across restarts, stays within 180–480 logical pixels and leaves
space for the conversation or overlay backdrop. Double-click restores the
default width. Responsive layout constrains the visible pane without replacing
the user's saved width.

Project menus expose conversation creation, copying the checkout path, renaming the saved project display name, and confirmed project removal. Renaming trims surrounding whitespace, rejects blank names, preserves checkout/session identity and drafts, and keeps the original name and editable input after a failed catalog save. Removal preserves files and archives conversations under their exact checkout and machine. Saved workspaces do not block sidebar removal: their catalog ownership and runtime remain intact, and the hidden sidebar entry stays removed after restart. Explicitly re-adding the same location restores the original project and checkout without duplicates. Running conversations and in-progress workspace creation block removal; failed saves leave the project visible and conversations unarchived. Search opens from a toolbar icon and can be cleared or dismissed with Escape, groups can be collapsed or expanded together, and remote lists can be expanded or reduced in bounded pages.

The acceptance journeys in `AGENTS_ACCEPTANCE.md` connect project entry, session
management, native discovery, context selection and queued execution. Project
search and opening respect hierarchy and archive state; saved SSH choices refresh
without redundant setup; older/large native conversations remain discoverable;
failed context, catalog or queue operations preserve recoverable user work.
Unchanged visible rows reuse measured layout and paint across unrelated notifications,
while stream, source, locale, typography and width changes stay current. Native
performance measurements use the production dependency graph, report CPU frame
budgets separately from displayed FPS and keep input-to-submit limits explicit.
Long agent prose is partitioned at complete Markdown block boundaries after full-document parsing, preserving references, code fences, tables and whole-message copy. Parsed document copies are bounded independently of source retention.
Large conversations must keep visible transcript work bounded during scrolling,
including expanded operation groups and imported pages. Stream and retention
updates preserve the reader's surviving row and offset; explicit reveal/collapse
and Jump to latest keep their respective targets reachable without losing drafts.
Each change records regression, measured render work and native-interaction evidence separately from
live provider coverage. The pinned T3 Code reference informs behavior, without
implying support for every feature in that independent product.

T3 reference follow-up: navigation order remains stable during parallel streams;
collapsed groups retain count/attention, row states distinguish approval/input
from work, and unsent drafts remain visible. Editing an imported native context
requires explicit new-conversation intent instead of silently losing continuity.
Provider-specific access labels describe the mode actually passed to the CLI.

Pinned conversations stay in one section above project folders. Catalog ownership
remains authoritative; other chats group by exact local/SSH target and folder,
including when no projects are registered. Identical folder names on different
servers remain separate, and duplicate names within a server show their paths.
Closed groups hide idle selected chats and native previews. Only the selected
conversation with live work remains visible; counts summarize every hidden chat. Search reveals matching rows without changing
saved collapse choices. Older closed catch-all preferences migrate to folder
choices on library restore (SDTEST-2859–2861).

Child conversations use plain, indented rows without decorative tree lines.
Disclosure chevrons appear on header hover or keyboard focus. Nested worktrees add another disclosure
level; closed groups draw a guide only for any retained visible conversation.

Further T3 parity: completed technical work expands inline without losing output;
live work, failures and pending decisions stay visible. Plans retain current-step
visibility with complete details on demand. Sidebar conversation actions share
the Library handlers, and archiving has a persistent undo without deleting work.
Draft restoration includes attachments, context, reasoning choice and paused
queued follow-ups; restoration must never launch a provider or replay a queue.

Rendered workflow regressions (SDTEST-2848–2854) additionally pin composer focus
after chat selection and durable reload, independent transcript scrolling,
footer retry, exact copy/disclosure, once-only queued admission, and duplicate
question/approval click prevention with correlated failure recovery. They use
production controls with provider-event fixtures and a private test clipboard.

### SDUC-565 — Set up the Inklura Chrome extension from ShellDeck

A signed-in user can install the Inklura browser assistant from Settings →
Général (« Extension Chrome Inklura ») or the palette command « Installer
l’extension Chrome Inklura ». ShellDeck downloads
`{manage}/extensions/inklura-assistant.zip`, validates and unpacks it into a
stable folder under its data directory (a failed or hostile package never
replaces a working copy), copies the `extension/` path to the clipboard and
opens `chrome://extensions` in the Chrome profile signed into the same Google account as the ShellDeck/Manage account (else the last-used profile, via `--profile-directory`); Settings names that profile and reports when the extension is loaded in it. Chrome reserves the « Load
unpacked » click for the user; the section lists that step. Updates replace the
files in place so Chrome keeps the same unpacked-extension ID, which ShellDeck
computes and shows. On macOS and Linux, « Activer les MCP Craft locaux » runs
the package's `native/install.py` with that ID and a user-chosen folder, so
the ID never has to be copied by hand. Without Chrome the section says so
instead of offering a dead button.


The SDUC-565 setup flow is also reachable from Manage and the Chrome panel through `shelldeck://extension`. It opens General settings after the existing sign-in gate; downloading and granting a Craft workspace still require the user’s setup controls.


### SDUC-566 — Inklura Desktop product identity with upgrade continuity

The application presents itself as Inklura Desktop in French and English: the
wordmark, window and Agents titles, welcome/onboarding, About, tray, notifications,
CLI version output, browser callbacks and installer display names agree. Existing
profiles, keychain entries, executable names, single-instance and URL-protocol
identities, startup registrations, release download names and update signatures
remain compatible with ShellDeck installations. macOS packaging includes
`Inklura Desktop.app` with its complete browser runtime; generated installers
accept old and new bundles and update existing bundle locations in place. Windows
keeps the existing install/uninstall registry identity while naming the app and
new shortcuts Inklura Desktop.

SDUC-566 visual identity: the blue-and-white Inklura figure replaces the
terminal mascot in app/package icons, the template tray mask, theme badges and
all six loading/mode motions. Exports come from the retained canonical SVG;
reduced-motion still uses the static Inklura mark. Existing filenames remain
loader-compatible. The NSIS fixture now compiles with the actual exported ICO.


### SDUC-567 — Simplified Dev navigation and retired server tools

Server synchronization, detected-site scans and manual port-forward management
are retired from the application navigation, Go menu and command palette.
Their dashboard/status/tray counters are removed. Legacy tunnel deep links and
activity entries explain retirement without opening a screen or starting a
tunnel. Saved sync profiles, detected sites and forwarding configurations remain
on disk, and internal SSH/browser transport capabilities remain available.

Workspaces no longer occupy a rail slot. Opening a retained workspace keeps
Agents selected; the Agents project/workspace flows remain available. The Dev
rail contains Connections, Agents, Terminals, Scripts, Recent and File Editor,
with the secondary group starting at Recent and Settings pinned separately.
Manage site context and account/profile synchronization remain available.


SDUC-567 dashboard cleanup: Dev home keeps its terminal counter, recent activity
and shortcut reference. The active-connection and running-script cards and the
dashboard Quick Connect section are removed, including their host-list copying
and event subscription. The separate Connections sidebar, global Quick Connect
command, saved hosts and script execution remain available.


SDUC-566 macOS packaging correction: the canonical exporter now commits a native
ICNS. DMG creation requires this icon before replacing a bundle, and update ZIP
creation independently refuses a missing bundle icon. Native macOS CI decodes
the actual ICNS through Apple's iconutil and checks its inclusion through ditto.
This replaces the iconutil fallback that silently shipped v0.15.1 without an icon.


### SDUC-568 — Personal Share in Inklura Desktop

In User mode, a signed-in customer can stage files, paste clipboard images or
capture and annotate a region, then explicitly send the selected batch. Desktop
uses the same personal account, gallery, quota, storage residency and retention
policies as share.inklura.fr. It copies a successful viewer link and supports
search, open, copy, confirmed deletion and a saved retention default. Files above
50 MiB use bounded multipart transfer; failures abort reservations. Temporary
service failures preserve the Manage login. Account changes cancel pending work
and discard old results, drafts and gallery data. Desktop never requests a Share
API key or receives administrative, team-management or billing permissions.
Since 2026-11-16 the page follows the owner's mock-up and scrolls as one
(virtualised) list: head with the plan, storage meter and account; the
« Un fichier à partager ? » card (four actions, drop zone, retention picker,
« Utiliser par défaut », privacy note); « Mes fichiers » with search,
Tous / Images / Documents / Archives, an order picker and grid/list views.
A card shows the picture, the name, kind · size · day shared, the expiry
(warning colour within three days, « Sans expiration » when none),
« Copier le lien » and a « … » menu (open, rename, delete). The send bar and
the transfer stay pinned below the page. A picture comes only from a preview
Share serves (`thumbnail_url`), never from the file link (`/r/…`), which counts
views. When Desktop shares a PNG itself (capture, paste, file), it keeps a
480 px thumbnail in its cache (`share-thumbs/<id>.png`) and shows it; other
files show their icon on a tile of their family's colour until Share serves
previews.

### SDUC-569 — Existing Inklura PDF application from Desktop

The Share surface launches the installed Inklura PDF app using its existing
platform identity. If it cannot launch, it opens the official download page and
reports that destination accurately. This entry point never uploads a PDF.

2026-11-06: Added SDUC-568 and SDUC-569. Inklura Desktop houses the personal
sharing workspace; existing ShareX configuration remains optional compatibility.

2026-11-06: SDUC-568 adds file review/removal/clear without uploading, per-file
transfer progress and Stop. Stop waits for the current HTTP request; already
shared files keep their links and unshared files stay selected. A cancelled
operation does not poison the next operation or clear the Inklura login.

### SDUC-570: Inklura Manage notifications in Desktop

A signed-in Desktop shows the Manage bell for every space in the account's site
directory: a titlebar bell with an unread badge opens a panel listing exports,
automation and agent alerts with their space and age. Opening an item marks it
read and opens Manage in the browser on that space and page through a two-minute,
user-bound signed switch link minted at click time. "Mark all as read" stops at
the newest item on screen. A minute-level background poll raises one OS
notification per arrival batch (opt-out: Settings → tray "Notify Inklura
activity"); the first load after launch or login is silent. Prospect names stay
masked unless the device token proves the right to read them (platform
super-admin, or an admin role inside its own tenant). The personal staff inbox
of the web bell needs a browser session and is not part of this feed. A Manage
without the endpoint answers 404 and the bell stays hidden.

2026-11-07: Added SDUC-570. Server side: `GET|POST /api/manage/shelldeck/notifications`
in the bext repository (`sites/shared/manage/src/routes/shelldeck-notifications.ts`).


### SDUC-571: Boat sandbox console

Super-admin users in Dev mode can open “Boat” from the command palette. It
opens the active site's signed Manage handoff for `/manage/infrastructure/boat`,
where lifecycle, command/task tracking, files, SSH keys and desktop access share
Company Manager's tenant/site-scoped Boat backend. An active site is required.
No Boat API key is stored in ShellDeck. Other roles have no Boat palette action;
the server independently requires super-admin access.

2026-11-08: Added SDUC-571. The server supplies the Boat area and signed switch
URL through the existing site directory; an older server without that area
refuses the handoff rather than fabricating a scope-switch URL.

SDUC-499 / SDUC-550 / SDUC-564 activity controls: the Agents footer opens a live
list of active and unread conversations. Each row opens that conversation or
stops its own run. A persisted limit from one to eight gates both collection
and runtime admission; lowering it lets existing runs finish. The settings
gear opens the existing personal preferences in a bounded, centered dialog
with category navigation, live theme previews and independent content scrolling.
Escape, close and backdrop dismiss return to the current surface without
discarding its drafts. Bottom connection/script counters open their Dev views
through the existing permission-gated navigation.

Personal Settings separates Companion preferences from Appearance, keeping app
themes and interface sizing immediately available. Existing companion entry
points open the Companion category directly.

2026-11-10: SDUC-564 sidebar hierarchy uses a single project guide, compact conversation rows and conversation-only selection. Checkout labels remain readable, duplicate creation controls are removed, and collapsed projects retain creation access (SDTEST-2932).

2026-11-10: SDUC-564 folds every single checkout into its project header regardless of label/branch. Multi-checkout rows disclose conversations, keep the selected chat visible and retain per-checkout session creation. Directory/branch details remain available from the project header and menu (SDTEST-2932–2933).

2026-11-10: SDUC-564 sidebar presentation uses plain conversation titles, hover actions, subtle selection, and activity/attention indicators. Project labels toggle disclosure; provider/status details remain in tooltips and session controls. SSH history titles use matching typography (SDTEST-2934).

2026-11-10: SDUC-564 disclosure chevrons appear on header hover or keyboard focus without moving labels. Collapsed groups hide idle selected conversations and native history previews; only selected live work remains visible. Summary counts include hidden idle selections. Search still reveals matches without changing saved collapse (SDTEST-2935; SDPATCH-129).

2026-11-10: SDUC-564 headers retain semantic folder/globe/server/cloud icons at rest and swap to disclosure chevrons on hover or keyboard focus. SSH conversations and Automonique use the same top-level icon slot and label alignment as projects (SDTEST-2936).

2026-11-10: SDUC-564 group headers use one rounded, neutral hover surface spanning their icon, label and actions. Nested header buttons keep independent behavior and keyboard focus while leaving surface painting to the row (SDPATCH-130).

2026-11-10: SDUC-434/564 floating Assistant shares the retained Agents chat for authorized accounts, preserves legacy archives/tools, and uses cached, event-driven repaint. SDTEST-2937–2940 cover real controls, pointer work, access/host custody and live stream continuity.

SDUC-434 Tasks also displays the shared Agents activity/capacity controls and exact-run stop actions alongside any contextual workflow tasks. Clippy retains its existing explicit opt-in (SDTEST-2941).

2026-11-10: SDUC-434/435 tray activation is menu-first on Linux, Windows and macOS. The full native dropdown remains available; only selecting Assistant opens or raises the Dock. Linux advertises ItemIsMenu instead of app activation, and Windows primary/secondary clicks share the same native context menu (SDTEST-2942, SDTEST-2947, SDPATCH-132). This supersedes the earlier direct-Assistant icon mapping; global keyboard toggle remains unchanged.

2026-11-10: SDUC-434/435 on Wayland require null-buffer hide to remain unmapped even with pending frame callbacks or UI updates. Show performs an empty commit, waits for a fresh configure/ack, then presents a buffer even when the retained scene is clean (SDPATCH-131, native SDTEST-2943).

2026-11-10: SDUC-152 mode navigation removes artificial 3,000/880 ms waits; menu cache and hidden-panel guards reduce frame allocations; poll reconciliation avoids redundant initial reads (SDTEST-1703, SDTEST-2944–2946).

Native Linux menu contract (2026-11-10, disposable XDG): SDTEST-2947 verifies ItemIsMenu=true and all dropdown options; menu layout read was 4.16 ms. Final UI suite: 382 passed; app suite: 106 passed. This is protocol/behavior verification, not a claim of a visual shell-dropdown walkthrough.

2026-11-10: SDUC-410 terminal welcome centers responsively with overflow-safe spacers, wrapping cards/shortcuts and static compact branding (SDTEST-2948).

Terminal release validation (2026-11-10): the full isolated workspace sweep passes, including 383 UI tests. Strict workspace Clippy (-D warnings) and cargo fmt pass. Provider-free native terminal fixtures run at 1200 × 1100 and 360 × 360 (French/light); no pixel-capture walkthrough is claimed.

2026-11-10 native terminal correction: explicit measured widths replace intrinsic flex sizing for launch cards, shortcut columns and labels. Cards have bounded heights and title/caption line boxes. SDTEST-2948 now asserts card/text heights and label widths at the reported scale; SDTEST-2949 checks native prepaint metrics at 100%/125% and enlarged French/light sizes before release.


### SDUC-572 — Discover and continue local Claude Code and Codex conversations

Agents offers explicit local CLI discovery alongside saved-server discovery. Desktop discovery reads only configured Claude/Codex session roots with Rust filesystem/JSON readers; it needs neither Python nor a provider process. It respects `CLAUDE_CONFIG_DIR` / `CODEX_HOME`, excludes subagent files and symlinks, and bounds candidate count, metadata bytes, page size and time. Source-bound keyset cursors expose older conversations, current Codex thread names come from its bounded session index, and failed refresh retains the last successful inventory. Local and SSH conversations use the same folder/search/collapse/preview/reconnect controls with distinct source identities.

Conversation rows and tabs show the agent mark separately from attention/status. Sidebar marks occupy the existing tree gutter and do not add indentation to the conversation label; icon clicks select the same conversation. Selecting local CLI metadata opens a preview; explicit reconnect validates native ID, cwd and current model, reads passive paged history and prepares the original local CLI resume with read-only access. It never starts an agent until Send. Restarts retain only the passive source/cutoff; reconnect must revalidate before sending. Local history uses 64-entry pages, UTF-8-safe 16 KiB chunks, a 128 MiB file/record budget and a 20-second read deadline. Prefix changes reject old pages; append-only growth does not duplicate new locally retained turns. Reading history never replays tools, approvals or provider events.

Opting in persists local discovery while Agents is visible; source collapse persists and Hide disables discovery without deleting native files or imported chats. Late responses and account reset cannot restore a hidden source or bind another conversation.

2026-11-10 — Added desktop-native CLI discovery and shared provider marks; SDTEST-2950–2952. Native pixel walkthrough and Windows/macOS runtime verification remain separate from the offline rendered interaction and filesystem tests.

### SDUC-573 — Full Google Chrome runs inside the sidebrowser

On Linux, the user can explicitly choose Google Chrome in the browser pane.
The app starts installed Google Chrome on an authenticated private display and
renders its complete live UI, including tabs, account sign-in and native password
prompts. The dedicated app-owned profile persists cookies and Google-managed
passwords across pane closure and app restart; the user signs in to Chrome once
for Google Password Manager sync. The regular desktop Chrome profile is never
copied or opened. A second wrapper cannot concurrently own the same profile.

The preview supports user keyboard/pointer input, Unicode text, copy/paste,
Chrome shortcuts, native popups and viewport resize. Closing the owner stops
Chrome and the private display. Missing runtime dependencies produce a local,
actionable error. Other platforms retain the existing Chromium browser.

This is a manual-browsing preview: its personal account/password UI is never
exposed through existing page-scoped agent grants or conversation screenshots.
The scoped CEF backend remains available through Built-in Chromium.

Verification separates disposable dummy-password fixtures and native GPUI input
from actual Google account sync, which needs user sign-in. See
[`browser-chrome-preview.md`](../browser-chrome-preview.md).

### SDUC-574: Session daemon owns panes and serves them to attached clients

Prototype (crate `shelldeck-sessiond`, design in
[`session-daemon.md`](../design/session-daemon.md)), opt-in for local
terminals through `general.session_daemon` (off by default, toggle
"Persistent terminal sessions" in Settings, General, for dev-capable roles
on Unix). A per-user daemon owns
one PTY per pane and keeps the authoritative screen. Clients attach over a
Unix socket (or through `shelldeck-sessiond proxy` on an SSH exec channel),
receive a binary snapshot, a ready marker and then the raw byte stream, and
parse it with their own emulator.

With the same setting, an SSH tab opened without a directory is a pane of
the daemon on that host when the host has (or, with the user's recorded
consent for that host, is given) the matching binary in
`~/.shelldeck/bin`; all panes of a host share one SSH connection, survive
the app and are offered back at the next connect. Otherwise the tab uses
the tmux attachment or a plain shell, with one notice.

Observable contract:

- A pane keeps running when every client detaches or disconnects; a later
  attach reproduces the screen, attributes, cursor and modes exactly.
- An attach during continuous output loses and duplicates no byte, also when
  the stream is cut inside an escape sequence or a multi-byte character.
- Several clients may attach to one pane. Input frames arrive whole, the
  application gets exactly one reply to a terminal query, a read-only client
  cannot write, resize or kill, and the last active client owns the size.
- A client that reads too slowly is dropped and resynced from a fresh
  snapshot; the pane and the other clients are never throttled.
- History is backfilled newest first after the snapshot; an applied resize
  the client cannot reproduce makes it resync instead of diverging.
- Pane exit is reported after the final output with the exit status; the
  dead pane stays listed until it is closed. When one client closes it,
  the others still receive its final output and are told it is gone.
- An attach may ask for no size: the pane keeps its size and its history
  width until that client sends one.
- A client dropped for reading too slowly can still type into the pane
  (for example Ctrl-C) before it reattaches.
- Over SSH the daemon is reached through one exec channel without a PTY
  running a fixed command. A host where the binary is absent, not
  executable, or where exec is refused reports a typed "unavailable" error
  so the caller can use the tmux mode; a protocol version mismatch, a proxy
  refusal and a lost connection are reported as such. Dropping the client
  releases the remote proxy and leaves the panes running.
- One daemon per run directory; the directory must be private (0700, owned,
  not a symlink), the socket is 0600 and the peer uid is checked on both
  sides. Malformed, oversize, early or stalled frames only close that
  connection.
- The tmux mode is unchanged and remains the fallback.
- With `general.session_daemon` on (Unix), a new local tab or split of the
  main terminal is a daemon pane: the app starts the daemon when needed,
  closing the tab or pane ends the shell, quitting the app does not, and
  signing out ends every pane. The setting applies to new terminals only.
  Without the daemon binary the tab is an ordinary in-process terminal.
  Workspace-scoped terminals and SSH tabs are unchanged.
- Opening such a tab never waits for the daemon: the tab appears at once
  in a "connecting" state and becomes live when the pane is attached;
  keys typed meanwhile are delivered then. A daemon that cannot be
  started is reported inside the tab.
- When the daemon connection is lost, each terminal says so and reattaches
  by itself, with growing delays, starting the daemon again when it is
  gone. A terminal whose pane did not survive says that the session
  ended; it is never left frozen without a message.
- At the next start the panes still running come back in their saved
  layout (tabs, split tree, ratios, active tab, focused pane), each with
  its screen and at the size it had (never resized to a placeholder). A
  pane without a saved slot comes back as a tab; a saved slot whose pane
  is gone is dropped.

Verified by SDTEST-2955..2980, SDTEST-2997..3003 and, for the local opt-in,
SDTEST-2992..2996, SDTEST-2998 and SDTEST-3004..3013
(backend, daemon start, reconnect, layout plan and capture; most of the
GPUI wiring is compile-checked only and the app was never launched, see
[`session-daemon-qa.md`](./session-daemon-qa.md)). Not done: Settings
toggle, layout restore, SSH use of the daemon in the app, binary packaging
and remote delivery.

### SDUC-575: Switching between the full application and focused views

For an account that holds the Dev capability, the window has four
presentations of the same session: the full application (menus, activity rail,
every destination) and three focused views that show one thing with no rail
and no menu row: Agents, Terminal and Editor.

- A segmented control at the right of the title bar shows the four and marks
  the current one. It is present in every presentation, so leaving a focused
  view for the full application can always be undone in one click. It replaces
  the former one-way "open the full application" button of the Agents window.
- `Ctrl+Shift+L` (`Cmd+Shift+L` on macOS) steps to the next view in the order
  full application, Agents, Terminal, Editor. The command palette has one row
  per view and a "next view" row; the View menu of the full application has
  one "next view" entry showing the shortcut.
- `shelldeck --terminal` and `shelldeck --editor` open their view, like
  `--agents`; `shelldeck://terminal` and `shelldeck://editor` do the same from
  a link and are handed to a running instance. The links take no argument: a
  path after the verb is refused, so a link shows a view and never runs a
  command or opens a file. An explicit flag opens the window even when the
  companion starts hidden.
- Returning to the full application from the switcher keeps the view that was
  on screen (the terminal stays in front, with the rail around it). A launch
  with `--main` keeps the Agents landing of SDUC-558.
- A focused window follows what is opened in it: Agents, Terminal and Editor
  hand over to one another and stay focused; any other destination opens the
  full Dev shell.
- The focused Terminal view uses the full window width: its panes, column
  count and tab menus are computed without the sidebar that is not drawn.
  In the full application the terminal uses the width left by the sidebar
  that is actually drawn (the rail alone for an activity without a panel).
  Before this change it kept subtracting the panel of the activity shown at
  startup: 105 columns beside a blank strip in a 1200 px window, now 136
  (142 in the focused view).
- The sidebar button of the title bar and `Ctrl+B` act on the sidebar panel
  of the full application, on the session navigator of Agents and on the
  session list of Terminal (SDUC-579). The focused Editor view has none: the
  button is not shown and the shortcut does nothing there.
- Terminals, agent conversations and open files are not restarted by a switch.
- The saved app mode (User, Support, Dev) is not changed by a focused view and
  is what the full application returns to. Signed out, a requested view waits
  behind the welcome screen. An account without the Dev capability is shown
  none of this (no switcher, palette row or menu entry) and a requested view
  falls back to its own application with a notice.
- The native window title names the view (Inklura Desktop Agents, Terminal,
  Editor).

Verified by SDTEST-3085 (links), SDTEST-3086 (flags and hand-off payloads),
SDTEST-3087..3089 (auth, saved mode, hand-over between views, cycle order),
SDTEST-3090 and SDTEST-3091 (menu and palette follow the capability) and
SDTEST-3092 (full-width terminal origin). The title bar control, the focus
hand-over and the pane geometry are GPUI wiring: checked in a native
walkthrough on 2026-11-12 (private headless desktop, throwaway profile, demo
Manage stub), not by an automated test. Checked there: the switcher in the
full application and in each focused view; `tput cols` of one terminal across
full (136), focused (142) and full again (136); `Ctrl+T` from Agents and
`Ctrl+E` from Terminal staying focused; `Ctrl+Shift+L` from Editor returning
to the full application with the editor in front; the palette rows; the View
menu entry fitting without scrolling; a cold start with `--terminal`; a
`shelldeck://editor` hand-off to the running instance; a customer account
started with `--terminal` landing on its own home with no switcher. Not
checked: macOS and Windows, the fallback notice text for an account without
Dev (the toast had gone before the capture), `--editor` as a cold start.

### SDUC-576: Programs say what they are doing, and the switcher shows who needs you

A program running in a terminal can report its status through OSC 7501, the
Program Status Protocol used by Rex, Ghostty and Herdr
(`ESC ] 7501 ; state=working:app=cargo:progress=40 ESC \`). The terminal
never guesses a status from the screen: a program that reports nothing has
none.

- States: `idle`, `working` (optional `progress` 0..100), `done`, `blocked`
  (optional `kind`: `permission`, `question`, `auth`) and `error`. Optional
  `app` (machine name), `title` and `msg` (base64 text for people) and `id`
  (several records per program, `a/b` is a child of `a`). `state=clear`
  removes a record and its children, or everything without an id.
- A program may ask `ESC ] 7501 ; ? ESC \`; the terminal answers
  `?:states=idle,working,done,blocked,error:kinds=permission,question,auth`
  with the same terminator. A local terminal, an SSH tab and a session daemon
  pane all answer.
- A report is untrusted: sizes are bounded, text must be UTF-8 without control
  characters, an unknown pair is skipped and a report that breaks a rule is
  dropped whole.
- The status leaves with the program: when the shell prompt comes back (shell
  integration, OSC 133;A), on a full reset, and when the tab closes. Without
  shell integration a program that dies without clearing leaves its last
  status on the tab.
- The tab dot shows the most urgent report among the panes of the tab: blue
  while working, amber and larger when it waits on the user, red and larger
  when it failed, blue and larger for finished work not looked at yet. The
  tab tooltip gives the program name, what it is doing and its own message.
- Finished work counts as seen once its tab has been in front in an active
  window. A blocked or failed program keeps asking until its state changes.
- The view switcher of the title bar carries a dot on the Agents and Terminal
  segments: amber when something there waits on the user (a blocked or failed
  terminal program, an agent conversation needing attention), blue when
  something finished that was not looked at (finished terminal work, unread
  agent replies). The view on screen carries no dot. The tooltip says which.

Verified by SDTEST-3093..3096 (protocol, records, bytes to grid) and
SDTEST-3097..3099 (tab attention, split tabs, switcher). The painting was
checked in a native walkthrough on 2026-11-12 (private headless desktop,
local `/bin/sh` tab, scripts printing the reports): blue dot while working;
amber dot on the Terminal segment, with its tooltip, while a program
reported `blocked` and Agents was in front; larger amber tab dot and the
tooltip "demo · Attend votre accord · Apply?" back in the Terminal view, with
the segment dot gone; blue segment dot for `done` reported while the Editor
was in front, gone after the tab had been in front. Not checked there: SSH
and session daemon tabs, split panes, `error`, the Agents segment. Not done: the status
is not part of the session daemon snapshot, so a pane reattached after a
restart has no status until its program reports again; no OS notification is
sent; the rail of the full application carries no dot.

### SDUC-577: Changing application shortcuts in the configuration file

The user can change or remove an application shortcut by adding a
`[keybindings]` table to the configuration file (`action = "keys"`, an empty
value removes the shortcut). The table is read at startup. Reference:
[`keybindings.md`](../keybindings.md).

- 26 actions can be changed (palette, views, sidebar, tabs, projects, splits, maximize
  a pane, copy and paste, search, zoom, quit...). An action that is not listed keeps its
  built-in keys; a removed one stays reachable from menus and the palette. Next
  and previous project (SDUC-584) have no built-in keys: the table gives them some.
- Menus, the command palette, tooltips, the terminal toolbar, the status bar
  and the shortcut lists show the keys in effect. A removed shortcut shows no
  keys, and its row leaves the shortcut lists.
- An entry that cannot be applied is reported in a notice at startup and the
  built-in keys stay: unknown action, keys that cannot be read, or keys
  already used by another action. Two actions never share keys; moving or
  removing the other action in the same table makes the change valid, and a
  swap is accepted.
- The application never writes the table by itself and never loses it when it
  saves the configuration.

Verified by SDTEST-3100 (built-in keys and ids are distinct on both
platforms), SDTEST-3101 and SDTEST-3102 (the table: change, removal, no-op,
unknown, invalid, conflicts, swap), SDTEST-3103 (file format). Checked in
the native walkthrough of 2026-11-12 with `next_view = "ctrl-alt-v"`,
`toggle_sidebar = ""`, `quit = "ctrl-t"` and an unknown action: the two
notices at startup, Ctrl+Alt+V switching view, "Vue suivante Ctrl+Alt+V" and
a sidebar entry without keys in the View menu, the sidebar row gone from the
shortcut list of the terminal welcome screen. Not checked: macOS. Not done: no
editor in Settings, no reload without restart, and the keys of the Agents
composer, the file editor and the embedded browser are not in the table.

### SDUC-578: Starting, typing into, reading and waiting for panes from a shell

A script or a coding agent can use the panes of the session daemon through
the `shelldeck-sessiond` binary, so it can run a program in a terminal that
outlives it and steer it. Reference: [`pane-cli.md`](../pane-cli.md).

- `run [--name NAME] [--cwd DIR] [--rows N] [--cols N] [-- ARGV...]` starts a
  pane (the login shell by default) in the caller's directory and prints its
  id. It starts the daemon when none runs; no other command does.
- `ls` lists the panes for people; `ls --json` for programs (a running pane
  has a null exit code).
- `send PANE [TEXT...]` types text and Enter (`--no-enter` to leave the line
  open; text from stdin when none is given). Several lines go in as one
  bracketed paste when the pane's program enabled it.
- `read PANE [--lines N]` prints the last lines of the pane, history
  included, ending at the last line that has text.
- `wait PANE` blocks until the program exits and exits with its status (128
  plus the signal for a killed program; at once for a pane that already
  ended). `--until STATE` returns 0 when the program reports that state
  through OSC 7501 (SDUC-576), for reports made after the command started.
  `--timeout SECONDS` gives up with status 124.
- A pane is named by its id, the start of its id (4 characters or more) or
  its name. A selector that matches several panes is refused.
- `send`, `read` and `wait` never resize a pane.
- The commands use the daemon's private socket of the current user and add
  nothing to the wire protocol. A pane started this way is restored as a tab
  by the application at its next start, like any pane without a saved slot.

Verified by SDTEST-3104 and SDTEST-3105 (selection, JSON list, exit status)
and by SDTEST-3106 and SDTEST-3107, which run the real binary against a real
daemon in a private temporary directory. Not done: `send` does not refuse a
program blocked on a permission question; a running application does not
show a pane started with `run` until it restarts. Windows has no daemon.
What SDUC-581 added: a pane knows its own id, the daemon keeps the reported
status, `split` shows a pane at once.

### SDUC-579: Terminal session list, pane headers and maximizing a pane

Managing several terminals, with or without splits (after the Rex terminal:
panes with their own header and actions, sessions listed by machine).

- **Session list.** In the Terminal view, the sidebar button of the title bar
  and `Ctrl+B` show the terminals as a list at the left, grouped by machine:
  this machine first, then each connection under its name, in the order its
  first terminal was opened. Each row has the status dot of the tab (SDUC-576)
  with its tooltip, the title, a marker when the tab is split and a close
  button; the active terminal is highlighted; a "+" opens a terminal. A click
  selects, a right click opens the tab menu at the row.
- The list replaces the tab strip while it is shown: the terminals are listed
  once. The choice is saved (`[terminal] session_list`) and applies to the
  full application and to the focused Terminal view. Without any terminal the
  welcome screen is shown alone.
- **Pane headers.** In a split tab, each pane has a header with the title
  its program set. The header of the active pane carries four buttons: split
  side by side, split top and bottom, maximize or restore, close the pane.
  Clicking a header makes its pane the active one. A tab that is not split
  has no header. How a header and the active pane look is SDUC-580.
- **Maximize.** The header button, `Ctrl+Shift+Enter` (`maximize_pane` in
  `[keybindings]`) or the Terminal menu show the active pane alone over the
  whole tab; the same brings the split back as it was. The other panes keep
  running and are not resized. Splitting or closing a pane ends the
  maximized state.
- The grid of each pane is sized for what is drawn: under its header, right
  of the list, without the row of the hidden tab strip. No row is cut and no
  blank strip is left.
- The tab menu (new, duplicate, close, close to the left or right) is drawn
  again: it was placed outside the window and never appeared.

Verified by SDTEST-3108 (grouping), SDTEST-3109 (maximized layout, header
geometry) and SDTEST-3110 (content origin and rows above the panes). Checked
in a native walkthrough on 2026-11-12 (private headless desktop, local
`/bin/sh` terminals): three panes with headers and `tput lines` matching the
rows drawn (15); maximize and restore with the content kept (32 rows
maximized); the list with three terminals, their dots (plain, working,
blocked), the split marker and 114 columns beside it in a 1200 px window; the
list in the full application beside the rail; the preference kept across a
restart; the tab menu from a tab and from a list row. Not checked: connection
(SSH) groups, which need a server; session daemon tabs; macOS and Windows.
Not done: the list cannot be resized or reordered; a pane's context menu is
still clipped at the edge of its pane.


### SDUC-580: Terminal panes as cards

How the Terminal view is drawn: panes as rounded cards on a quiet surface, a
name and a folder in each header, tabs as pills.

- **Cards.** Every pane is a rounded card with the background of the terminal
  theme, a thin border and a light shadow. The cards sit on one tinted
  surface shared with the tab strip, with the same margin on
  the four sides and the same space between two cards. A tab that is not
  split is one card. In a split, the border of the active card takes the
  accent colour: that is how the active pane is told apart.
- **Resizing.** The space between two cards is the handle: it is highlighted
  under the pointer and while it is dragged. There is no divider line.
- **Text inside a card.** The grid keeps a padding from the border on every
  side and is sized for what is left: no row or column is cut, none is drawn
  under a rounded corner.
- **Headers.** The header of a pane has no background of its own. It shows a
  terminal icon, the name in bold and, in a quieter colour, the folder: a
  title of the form `user@host: ~/folder` is split at the colon; any other
  title is the name, completed by the folder the terminal reported (OSC 7,
  home shortened to `~`) unless the title already shows it. A dot follows
  only when the program reported a status (working, blocked, error, done).
  The ink comes from the terminal theme, so a dark terminal in a light
  application stays readable.
- **Tabs.** A tab is a pill; the active one is a small card. The name and the
  folder are told apart as in a header, and the folder gives way first when
  the tab is narrow.
- **No toolbar row.** The row of buttons under the tab strip is gone: the
  tab strip is the only row above the cards, and the session list leaves
  none. A "⋯" button at the right end of the tab strip, or in the header of
  the session list, shows and hides the same actions (agents, AI, search,
  copy, paste, splits or tmux, terminal text size, scripts, clear) as a
  floating card over the top of the pane area: no pane is resized. Claude
  and Codex, when installed, also have a button each beside "+" in the tab
  strip, which opens a tab running the agent.
- **Scrollbar and context menu.** The scrollbar is drawn and grabbed at the
  right edge of the grid of the active pane, wherever that pane is. The
  context menu opens at the pointer.

Verified by SDTEST-3111 (grid inside the card) and SDTEST-3112 (name and
folder). Checked in a native walkthrough on 2026-11-13 (private headless
desktop, throwaway profile, local `bash` terminals, 1200 x 800 window; in
[`screenshots/2026-11-13-terminal-cards/`](./screenshots/2026-11-13-terminal-cards/)):
three panes in the Light and Dark terminal themes, margins measured at 8 px
on the four sides, a tab that is not split, a maximized pane, the context
menu at the pointer, a split resized by dragging the space between two
cards, the focused Terminal view and the full application, the actions
card opened and closed from its button in the tab strip, the session list
with its own button and no row above the cards. Not checked on
screen: dragging the scrollbar, a UI scale other than 100 %, macOS and
Windows.

### SDUC-581: Pane commands for agents: split, keys, status, events, skill

What the pane commands of SDUC-578 lacked for a coding agent to work beside
itself: open a pane next to its own, press keys, know what another program is
doing without having watched it, follow changes, and be taught all of it.
Reference: [`pane-cli.md`](../pane-cli.md).

- **A pane knows itself.** Every pane the daemon starts has `SHELLDECK_PANE`
  (its id) and `SHELLDECK_SESSIOND` (the binary), and a `PATH` that ends
  with the binary's directory.
- **`split [PANE] [--right|--down] [--ratio R] [-- ARGV...]`** starts a pane
  and shows it in the running application beside PANE (beside its own pane
  when none is named), at the right or below, taking the share R. The active
  tab and the keyboard focus do not change. The split is saved with the
  layout. When no application shows it (none runs, persistent sessions off,
  no tab shows that pane), the command says so and the pane runs all the
  same. A bad ratio or an unknown pane starts nothing.
- **`send-key PANE KEY...`** presses named keys (Enter, Esc, Tab, arrows,
  function keys, one character) with Ctrl, Alt and Shift. A name that is not
  a key types nothing.
- **Status.** The daemon keeps what each program last reported (OSC 7501).
  `status PANE` prints it, `ls` lists it, and `wait --until STATE` returns at
  once when it is already the status. A daemon of an older version is not
  asked: `status` says so.
- **`read --format html`** prints the lines with their colours, bold, italic,
  underline, inverse video and links, the program's text escaped.
- **`events`** prints one JSON line per pane that exists, then per change:
  started, exited, removed, title, folder, size, viewers, status.
- **`--json`** on `run`, `split`, `status` and `wait`.
- **`skill setup`** writes a skill describing these commands into the skills
  directory of Claude Code, Codex, OpenCode and Pi, for the agents set up
  for the user or those named with `--agent`.
- The wire protocol gains one request and its reply (`ListStatus`,
  `StatusList`), announced by a feature bit; nothing else changes on the
  wire. The split request does not travel on it: it is a file in the user's
  private run directory that the application takes and answers.

Verified by SDTEST-3113 (keys), SDTEST-3114 (status and events), SDTEST-3115
(skill text), SDTEST-3116 (split request), SDTEST-3117 (HTML), SDTEST-3118
and SDTEST-3119 (the real binary against a real daemon: identity, status
kept, keys, HTML, events, split with and without an application),
SDTEST-3120 (skill setup) and SDTEST-3121 (placement in the tab). Checked in
a native walkthrough on 2026-11-13 (private headless desktop, throwaway
profile, persistent sessions on, debug build): `split --right` and
`split --down --ratio 0.3` typed in a pane opened a pane at its right and
one below it, the focus stayed, both panes took input and reported their
size (32 x 67 and 7 rows), `workspace.json` held the two splits with the
ratio 0.7
([`screenshots/2026-11-13-pane-commands/`](./screenshots/2026-11-13-pane-commands/)).
Not done: a scripting language (application actions came with SDUC-582);
`events` pushed by the daemon (it polls four times a second); `split`
for a pane on an SSH server; a start hook for agents. Not checked on
screen: `split` aimed at a pane of a background tab; the skill loaded by
each of the four agents. Seen and left: the first lines a split pane
printed before the application sized it can be scrolled out of view
(fixed with SDUC-584).

### SDUC-582: Application actions from the command line, and permission prompts left alone

What SDUC-581 left out for a program that organises its own panes.
Reference: [`pane-cli.md`](../pane-cli.md).

- **`focus [PANE]`** selects the pane's tab in the running application and
  gives the pane the keyboard.
- **`rename [PANE] NAME`** names the pane's tab; the name stays like one
  typed in the application. One line, 80 characters at most; control
  characters are removed.
- **`zoom [PANE]`** shows the pane alone in its tab, **`unzoom [PANE]`**
  brings the split back. A pane alone in its tab is refused with the reason.
- Without PANE, each acts on the pane the command runs in.
- They travel like a split request: a file in the private run directory the
  application takes and answers. Exit status 1 with the reason when nothing
  was done, including when no application answers.
- **`send` and `send-key`** refuse to type into a pane whose program
  reported `blocked` with the kind `permission`; `--force` types anyway.

Verified by SDTEST-3122 (the requests and the name) and SDTEST-3123 (the
real binary against a real daemon: refusals before asking, the three
requests as the application receives them, its refusal reported, no
application, a permission prompt refused then forced). Checked in a native
walkthrough on 2026-11-13 (private headless desktop, throwaway profile,
persistent sessions on, debug build), one tab of three panes and a second
tab: `rename` gave the second tab its name, `zoom` showed the top right pane
alone and `unzoom` brought the three back, `zoom` on the pane of the second
tab was refused, `focus` moved the keyboard to the bottom right pane, then
to the second tab
([`screenshots/2026-11-13-pane-commands/02-focus-and-rename.png`](./screenshots/2026-11-13-pane-commands/02-focus-and-rename.png)).
Not automated: what the view does with a request (`act_on_daemon_pane`)
needs a daemon and a window; only the walkthrough covers it. Not done:
closing tabs or moving panes from the command line, a scripting language.

### SDUC-583: Pushed pane events, `show`, and a start hook for Claude Code

Three things SDUC-581 and SDUC-582 listed as not done. Reference:
[`pane-cli.md`](../pane-cli.md), and "Pane events" in
[`session-daemon.md`](../design/session-daemon.md).

- **`events` is pushed.** The daemon sends each change of a pane to the
  connections that subscribed: started, exited, removed, title, folder,
  size, viewers, status reported or taken back. A status that lasted an
  instant, even one set and taken back by a single write of the program,
  is two lines. The JSON lines are the ones `events` printed before, from
  the same code.
- **An older daemon keeps working.** The subscription is announced by a
  feature bit; `events` never sends it to a daemon without the bit and
  looks at that daemon four times a second, as before.
- **A subscriber never slows a pane.** Queuing an event does not wait. A
  subscriber that leaves more than 1 MiB of events unread is closed; its
  panes and the other subscribers go on.
- **`show [PANE]`** asks the running application to open a pane started
  with `run` as a new tab, named after the pane's `--name`. The tab is
  added behind the active one: the active tab, its split and zoom, the
  focused pane and the keyboard do not move. A pane already shown answers
  ok and nothing is opened twice. Exit status 1 with the reason when no
  application answers, persistent sessions are off, or the pane's program
  has ended.
- **`skill setup --with-hook`** registers, for Claude Code only, a
  `SessionStart` hook in `~/.claude/settings.json`. The entry is merged:
  every existing key and hook stays in its order, a second run adds
  nothing, and a file that is not JSON or whose `hooks` has another shape
  is left untouched with the reason on stderr. Off unless asked for.
- **`skill context`**, which the hook runs, prints nothing outside a pane.
  Inside one: the pane's id, that the `inklura-panes` skill applies, and
  the other panes with their id, name, whether they run and the status
  word they reported. No title and no status text: those are written by
  programs in other panes and would go straight into an agent's context.
- The hook command does nothing and succeeds outside a pane, whether or
  not the binary is on the `PATH`.

Verified by SDTEST-3124 (frame layout), SDTEST-3125 (a pushed change prints
the line a polled one printed), SDTEST-3126 (a subscriber that does not
read is closed, not waited for), SDTEST-3127 (a real daemon and PTY: every
kind of change, in order, a status set and taken back in one write),
SDTEST-3128 (the real binary: `events` pushed, polled on request, and a
daemon without the bit polled and never sent the request), SDTEST-3129 and
SDTEST-3130 (`show` as a request and from the binary), SDTEST-3131 (the
context text), SDTEST-3132 and SDTEST-3133 (the merge, and the real binary
on a temporary home) and SDTEST-3134 (the tab behind the active one, in the
view). The hook format was taken from the Claude Code hooks reference,
<https://code.claude.com/docs/en/hooks>, read on 2026-11-13.

Not checked on screen: `show` in the running application (the new tab in
the tab strip and the session list, the active tab and the keyboard left
alone, the tab coming back at the next start); the hook in a real Claude
Code session. Not automated: the application taking the `show` request
from the run directory and attaching to the daemon (`show_daemon_pane`
needs a daemon and a window; SDTEST-3134 covers what it does with the
session). Not done: `show` while the application has no terminal open (it
reads requests from the loop that repaints terminals, so nobody answers);
`show` and `split` for a pane on an SSH server; a hook for Codex, OpenCode
or Pi; removing the hook with a command; settings files with comments are
refused, not edited. Known limit: two status reports in one chunk are told
apart only when written with `ESC ]`, and a client that subscribes learns
what already exists from the lists, so a status that came and went before
its first line is not reported.

### SDUC-584: Projects above terminal tabs

The session list (SDUC-579) can show the terminals by project as well as by
machine. Reference for the idea: a terminal that groups work as project,
tab, pane.

- **The project of a tab** is the git repository that holds the folder the
  tab works in, else that folder. The folder is what the terminal reported
  (OSC 7, its `%XX` escapes decoded), else the path in a shell title
  (`user@host: ~/folder`; a title that does not start with `user@host` is a
  program's and is not read), else the folder the terminal was started in. The repository is the nearest folder
  going up that holds a `.git` entry (a directory in a clone, a file in a
  worktree); git is never run. The home directory, the root and a tab whose
  folder is not known have no project.
- **A tab on a server** is in the project of its folder as written: a path
  of another machine is never looked for on this disk. What reads as a home
  directory there (`~`, `/root`, `/home/name`, `/Users/name`) is no project.
  The same path on two machines is two projects.
- **Looking for a repository** reads the disk, so it is done on a background
  thread when a tab enters a folder, and again each time a tab comes back to
  it. Rendering reads the answers already found.
- **The header of the list** has a button that switches between the
  grouping by machine and by project. The choice is kept in
  `[terminal] session_grouping` of the configuration file (`machine` or
  `project`), beside `session_list`.
- **By project**, each project is a header: the folder name in bold, the
  path that holds it in a quieter colour with the home directory as `~`
  (after the machine's name for a project on a server), and the number of
  its terminals. A click folds or unfolds its terminals. Projects come in
  the order their first tab was opened; the terminals without a project are
  last.
- **Next project** and **Previous project** select, in the next or the
  previous project of that order, the terminal that was used last there.
  They are in the command palette and are the actions `next_project` and
  `previous_project` of `[keybindings]` (SDUC-577). They have no built-in
  keys: the chords still free are ones a program in a terminal may want.
  They work whatever the list groups by, and whether it is shown or not.
- **A split pane keeps its first lines** (the rough edge noted in
  SDUC-581). `shelldeck-sessiond split` starts its pane at about the size it
  will have (half of the pane beside it); the application then shows it a
  few rows smaller (the pane header, a ratio other than a half). A screen
  that lost rows moved them from its top to the history whatever they held,
  so the pane lost as many of its first lines, all of them with a small
  ratio. It now gives up the blank rows under the cursor first. The change is in the terminal grid, for every
  terminal; `EMULATOR_REV` is 3, so an application and a daemon of
  different revisions refresh from the daemon's screen at each resize, as
  designed.

Verified by SDTEST-3140 to SDTEST-3148 (the rules, without a window; 3147 on
a temporary directory), SDTEST-3149 (the view: lookups off the UI thread, no
lookup for a connection tab, next and previous project), SDTEST-3150 (the
configuration file), SDTEST-3151 (actions without built-in keys),
SDTEST-3152 (the screen that loses rows) and SDTEST-3153 (the palette
rows).

Not checked on screen, the application was not started for this change:
the look of the project headers and of the grouping button in the built-in
themes and at several font sizes, long names and paths in the 232 px list,
the tooltip of the button, folding, the two palette rows, the choice coming
back after a restart, and a real `shelldeck-sessiond split` keeping its
first lines.

Not done: a default shortcut; the folded state of a project is not kept
across restarts; a project cannot be renamed, pinned or reordered; no
"new terminal in this project" action; on Windows a folder that is not
written with `/` has no project. Limits: a remote tab has no repository
lookup, so two folders of one repository on a server are two projects; a
local tab in which `ssh` was typed by hand is seen as a local tab, and the
path its remote shell puts in the title is looked for on this disk (one
`.git` lookup per folder going up, nothing is opened); a daemon started by
an earlier version still moves the first lines of a shrunk pane to the
history until that daemon has ended.

### SDUC-585: Machines of the Tailscale network offered as SSH connections

For a user whose machines are on a Tailscale network: no host name to
type for each of them.

- **Where**: the new connection form has a **From Tailscale** button above
  its fields. The form that edits a connection does not.
- **What is read**: the output of the local `tailscale status --json`, run
  off the UI thread and stopped after three seconds. Nothing is sent
  anywhere, no network code was added, and machine names are not written to
  the log.
- **The list**: the other machines, online first then by name, each with its
  MagicDNS name, its system, **Offline** when it is, and **Tailscale SSH**
  when it offers it. On a network with MagicDNS turned off
  (`CurrentTailnet.MagicDNSEnabled`), the names do not resolve and the
  machines are shown and dialled by address. This machine, the exit nodes
  of the Mullvad add-on and the machines of people this one is shared with
  (`ShareeNode`, hidden by `tailscale status` too) are left out. A machine
  that a saved connection already reaches (by MagicDNS name, short name or
  address) is marked **Already added** and cannot be added twice.
- **Choosing a machine** saves a normal manual SSH connection: the machine's
  name, its MagicDNS name (or its address, see above) as host, the user
  name of the form (the user's own by default), port 22. It is edited and removed like any other.
- **No list**: without the `tailscale` program, when its daemon does not
  answer, when the machine is not signed in, when Tailscale is stopped, on a
  timeout or on an answer that is not a status listing, the form shows one
  sentence under the button. No dialog, and the form stays usable.

Verified by SDTEST-3156 to 3161 (the listing, written as a fixture from the
`Status` and `PeerStatus` structures of `ipn/ipnstate/ipnstate.go` in the
Tailscale source; the order, the mark, the connection), SDTEST-3162 to 3166
(looking for the program, and a stand-in script as the program: its
arguments, failures, the timeout, a listing larger than a pipe buffer; Unix
only), SDTEST-3167 to 3169 (the form: the list or the reason, a late answer
dropped, the saved connection, the sentences in both languages), SDTEST-3170
(MagicDNS turned off, sharee machines).
Not automated: the painting of the button and of the list, the click, and
the saved connection appearing in the sidebar. Not verified: the real
`tailscale` program (none on the development machine), a machine started
with `--accept-dns=false` (the listing does not say so, and the MagicDNS
name is used although it does not resolve there), and connecting to a
machine that only accepts Tailscale SSH (the badge only says the machine
offers it; the connection is an ordinary SSH one). Not done: a refresh
while the list is open (close and reopen), choosing the user name per
machine before saving, a "Tailscale" mark on the saved connection.

#### Native walkthrough of SDUC-583, SDUC-584 and SDUC-585 (2026-11-13)

Private headless desktop, throwaway profile, persistent sessions on, debug
build of the three branches merged, Linux, 100% scale, light theme.

- `run --name worker -- sh` then `show worker`: a tab named "worker" opened
  behind the active tab, which kept the keyboard; a second `show` added no
  tab. `events` running meanwhile printed the pane started, its viewer, and
  the resizes, as they happened.
- `split --down -- sh -c 'echo first-line; echo second-line; exec sh'`: both
  lines are at the top of the new pane (the rough edge of SDUC-581).
- Session list: the header button switched to grouping by project; a tab
  whose shell is in a folder with `.git` is listed under that folder's name
  with its parent path, the others under "Sans projet"; a project folds.
  Seen: a shell that reports neither its folder nor a `user@host: path`
  title stays in the project of the folder it started in.
- New connection form: "Depuis Tailscale" said Tailscale is not installed;
  with a stand-in program printing the test fixture it listed four machines,
  online first, with "Hors ligne" and "Tailscale SSH" marks; a click saved
  `build-box.tail1234.ts.net` as a connection.

Not checked on screen: next and previous project, the grouping after a
restart, `show` with a zoomed split, the Claude Code start hook with a real
agent, a real tailnet.
([`screenshots/2026-11-13-pane-commands/`](./screenshots/2026-11-13-pane-commands/), 03 and 04.)

## SDUC-586 — Dedicated Inklura Pro web workspace

A signed-in account can open a dedicated Pro browser workspace and return to its running tools. Only HTTPS or loopback origins are accepted. The browser profile is scoped by Manage origin, account and Pro origin, is never granted to agents, and is closed on account invalidation or replacement. Pro retains independent web authentication. The user-selected `https://app.inklura.fr` is the default for missing or blank saved configuration; explicit custom HTTPS and loopback origins are retained.

Selecting a native tool, presentation or mode reveals that destination while
retaining Pro. Background Agents replies remain unread while Pro covers them.
Same-account refresh keeps Pro open; central logout and shutdown dispose it.
Pro has its own site selection, so the native site chip and contextual sidebar/AI
controls are hidden while Pro is shown. On narrow windows the tool shortcuts
scroll independently of the always-visible minimize/maximize/close controls.

## SDUC-587: The street of inklura.fr in the application

The public site opens on a small town: buildings, a road, a delivery van, a sun
to click. The same drawings give three places of Inklura Desktop their playful
side (`crates/shelldeck-ui/src/ludique.rs`):

- **Welcome screen** (signed out): the sky fills the window, the town stands on
  the road at the bottom, clouds drift, a bird and a balloon cross the sky. The
  copy sits above the town with the site's label, marker and buttons. "Réalisé
  par WD29" is written on the pavement under the road.
- **User home banner** (retired 2026-11-16: the home page follows the second
  mock-up of SDUC-588 and has no street; the head of "Mes informations" keeps it):
  the copy and the "Nouvelle demande" button on the sky
  to the left; to the right the town on its stretch of road, which fades into
  the sky towards the copy, and the van that drives out of that fade (see
  SDUC-588 for the page around it).
- **Empty states** of "Mes sites" (a map pin, or the balloon when a search finds
  nothing) and of "Mes demandes" (the van and a client record).

Behaviour the user can rely on:

- The scene follows the theme: day under a light theme, night (stars, moon, lit
  windows) under a dark one. A click on the sun or the moon switches the scene
  only, never the theme, and the copy stays readable either way.
- A click on the van makes it honk ("Tut tut !") and jump; a click on the
  balloon sends it away, and it comes back nine seconds later.
- The scene plays, then rests: five crossings of the van on the welcome screen
  (two minutes), one on the home banner (22 seconds), about 13 seconds for a
  vignette. At rest the application draws no frame for it. It plays again when
  its screen comes back and when the pointer comes over it.
- With reduced motion requested by the system, nothing moves, the van is parked
  in front of the town, and only the day and night click remains.
- Terminal, editor, Agents and Support triage are unchanged.

#### Native walkthrough (2026-11-16)

Checked on a private headless desktop with the demonstration Manage stub
(`scripts/demo/manage_stub.py`), light and dark themes, French:

- Welcome screen at 1200 x 800, in a 860 x 533 window (compact layout) and
  maximized at 2600 px wide: the town repeats without a seam and stays centred.
- Day and night by theme, and by a click on the moon under the dark theme.
- Home banner, client account, both themes: the van crossed once, then the
  process went from about 95 % of a core (debug build, software rendering) to
  2 to 4 %; moving the pointer over the banner started a new crossing.
- Empty account (no site, no request): pin on "Mes sites", van on "Mes demandes".
- Welcome screen: a click on the balloon made it leave and come back; a click
  on the passing van showed "Tut tut !" above it.

Not checked on screen: reduced motion, a release build on a real GPU, macOS
and Windows, UI scales other than the default, English.
([`screenshots/2026-11-16-street/`](./screenshots/2026-11-16-street/).)

## SDUC-588: User home page redrawn from the owner's mock-up

The home page of User mode follows the second mock-up the owner shared on
2026-11-16 (`share.inklura.fr/r/80cab9ac9b2f.png`), which replaced the first
(`share.inklura.fr/r/618f376387a0.png`, banner with the street). What the user
sees:

- **Navigation**: a rail on the left (SDUC-591, third mock-up of 2026-11-16):
  Accueil, Mes sites, Partage, Mes demandes, Mes informations,
  then « Ouvrir Manage » and Aide at its foot. The account is the avatar of the
  titlebar.
- **Head**: « Vue d'ensemble » in small text, then « Bonjour <first name> » as
  the title with the name on a marker stroke (first word of the account name,
  else the local part of the e-mail address), and "Nouvelle demande" to the
  right. No street on this page any more.
- **Demandes récentes**: the three latest requests, with « N à traiter » beside
  the title when requests wait for someone. Each row: a dot coloured by status
  (warning for a request that waits, brand colour for work in progress, muted
  for a finished one), the title on up to two lines, « Statut · il y a … », a
  chevron; a click opens the request.
- **Mes sites**, beside it: « Parcourir → » opens the tab, the number of sites,
  and « Site actif », a field that opens the titlebar site switcher.
- **Partages récents**: « Capturer » and « Ajouter des fichiers » always; once
  the gallery has loaded, the four latest files as tiles (the preview Share
  serves, else the file's icon and kind; name, kind and size; « Copier le lien »; a click
  opens the file's page) and a foot with the storage meter, « used / total · N fichiers » and
  « Tout voir → ».
- **Foot**: « Actualiser ». The state of the Manage connection is the dot on
  the titlebar avatar.
- One background for every tab of User mode; panels are the lightest surface.
  Every colour comes from the palette, so the page follows the theme.

#### Native walkthrough (2026-11-16, second mock-up)

Private Xvfb display with picom, demonstration Manage stub (`--role client`),
disposable profile, French, 1200 x 800: light and Tokyo Night. Head, both cards
and the foot match the mock-up. Not checked on screen: the share list and its
foot (the stub serves no Share gallery), a window under 600 px, English, other
UI scales, macOS and Windows.

## SDUC-589: Notices (toasts) as calm cards

A notice used to be a block filled with its level colour (blue, green, orange,
red) with a "WARN" or "ERR" tag: on the light User home it was the loudest
thing on the screen. It is now a card (`crates/shelldeck-ui/src/toast.rs`):

- the lightest surface of the theme with a trace of the level colour, a thin
  outline in that colour, round corners and the usual shadow;
- on the left an icon on a tile of the level colour: information, success,
  warning, error each have their own shape, so the level does not rest on the
  colour alone; the text tags are gone;
- the message in the normal text colour, the close cross in the muted one;
- in a question (prompt), the first answer is the primary button.

Nothing else changes: position, stacking limit, reading time by length,
click to dismiss, prompts that wait for their answer (SDUC-574).

#### Native walkthrough (2026-11-16)

Warning and error notices seen at start-up of the demonstration client
account, light and dark themes. Not checked on screen: information and
success notices, a prompt with its buttons, the other themes.

## SDUC-590: "Mes informations" redrawn from the owner's mock-up

The tab follows the mock-up the owner shared on 2026-11-16
(`share.inklura.fr/r/96e9abe6abc9.png`):

- **Page head**: a short banner (140 px, 124 px in a compact window) with the
  title under the marker pen and a small town on most of its width. Same scene
  as the home banner (SDUC-587): it plays one crossing of the van, rests, and
  plays again when the tab comes back or under the pointer. Each scene has its
  own clock, so coming back to a tab replays that tab's scene.
- **Panels**, two per row on a wide window and of equal height in a row, in
  this order: "Votre compte", "Organisation et sites", "Votre session", "Vos
  accès". Each opens with a drawing of the street and three strokes of the
  marker yellow: a client record, a shop, a laptop, a shield with a tick. A dark
  theme gets the drawings with a light line.
- **Rows**: an icon tile, the label in small capitals, the value in bold, a
  rule between two rows. The device row uses the Lucide `laptop` icon.
- **Roles**: one larger pill per role.
- A subject with nothing to show has no panel (a session without device name
  or dates, an account without role), instead of an empty panel under a title.

The tab stays read-only. The values and the rules for the roles are unchanged.

#### Native walkthrough (2026-11-16)

Private headless desktop, demonstration Manage stub, client account, French,
light and dark themes at 1200 x 800. Not checked on screen: a narrow window,
English, an account with several roles or with session dates, other themes.
([`screenshots/2026-11-16-street/`](./screenshots/2026-11-16-street/), 08 and 09.)

## SDUC-591: Firefox-style menu row and the new titlebar

From the owner's mock-up of 2026-11-16 and the request « try something like
firefox file menu »: « alt show's it or click on the chevron next to logo,
also have a toujours afficher », for the whole application.

- **Titlebar**: the sidebar toggle (Dev), the Inklura mark, « Inklura » and a
  chevron; the view switcher (full app, Agents, Terminal, Editor) centred in
  the window, the current view raised as a white tile; tools, bell and the
  account avatar (two initials, Manage status dot); window controls.
- **Menu row** (Fichier, Édition, Affichage, Aller, Terminal, Aide): its own
  row under the titlebar, hidden by default. A tap on Alt alone, or the
  chevron, shows it over the content without resizing anything; it leaves when
  a menu is used or closed, when the content is clicked, on Escape or on
  another tap on Alt. Alt held with a key (Alt+F, a terminal Meta key) or with
  another modifier shows nothing.
- **Toujours afficher la barre de menus** (Affichage, `secondary-shift-m`,
  saved as `general.menu_bar_always_visible`): the row stays and takes its
  height from the content, terminals included. The chevron on a pinned row
  unpins it. The old `menu_bar_visible` is ignored, so nobody starts pinned.
- Focused views (Agents, Terminal, Editor) have neither the row nor the chevron.
- **User mode** loses its tab row for a rail on the left (see SDUC-588). The
  sidebar toggle at the top left (and Ctrl+B) hides or shows that rail without
  leaving User mode; saved as `general.user_rail_hidden`.

#### Native walkthrough (2026-11-16)

Private Xvfb display with mutter as window manager, demonstration Manage stub,
disposable profile, French, 1200 x 800, light theme. Client account: User home
with the rail, no switcher. Staff account: switcher centred; full app with the
row pinned, then the chevron (unpins, saved), the chevron again (row over the
content), a click in the content (row leaves), Alt (row shows), Alt (row
leaves), Alt then Affichage → Toujours afficher (pinned, saved). A terminal
running `seq 1 200` keeps its prompt in view with the row pinned and after
unpinning. Without a window manager the display sends no keyboard focus
events and Alt does nothing there; that is the test display, not the app.
Not checked: Wayland and macOS/Windows key handling, dark themes for the new
titlebar, a window under 1000 px (the single Menu trigger).

## SDUC-592: One frame for every User screen

Request of 2026-11-16: « uniformize the padding around screens and typography
and alignements ». Accueil, Mes sites, Partage, Mes demandes and Mes
informations share `crate::user_page`:

- the same side margins (30 px, 16 px in a window under 600 logical px), the
  same space above the head and below the last block, the same 20 px between
  blocks, so switching tabs never moves the content;
- the same head: a small eyebrow (Vue d'ensemble, Annuaire, Inklura Share,
  Suivi, Compte) over a 28 px title (24 px when compact), actions to the right
  (Nouvelle demande, the site search, Actualiser);
- card titles at 18 px semibold everywhere; the rows of Mes sites and Mes
  demandes are the same card (radius 12, 16 px inside, 14 px semibold title);
- Partage sits on the page colour of the other tabs and uses the default
  button size; Mes informations drops its street banner for the common head
  and keeps the street drawings on its panels.

Checked in the private Xvfb + mutter walkthrough of SDUC-591 (client account,
light theme, 1200 x 800), all five tabs side by side. Not checked: compact
width, dark themes, English.

## SDUC-593: Readable notifications panel

The bell's panel (Inklura Manage notifications) drew every row squashed into
its neighbours once the feed was longer than the panel: the list caps its
height and scrolls, and rows that may shrink were shrunk instead. Since
2026-11-16:

- rows keep their height and the list scrolls (`flex_shrink_0` on each row);
- a row is an icon on a tile of its kind's colour (success, warning, error,
  info), the title (semibold while unread), the text on up to two lines, then
  the space and the time; unread rows are tinted and carry a dot;
- runs of the same notification next to each other (same space, kind, title
  and text, such as an agent waiting for a validation every minute) are one
  row with « ×N »; opening it opens the newest and marks the whole run read;
- the head shows the unread count and « Tout marquer comme lu ».

Checked in the private Xvfb + mutter walkthrough with a stub feed of 18 items
(six repeats): no overlap, scrolling, ×6 run, dots. Not checked: dark themes.

## SDUC-594: Choose a site instead of a dead end

Ouvrir Manage (the User rail, the empty state, a Manage area from the palette
or the site menu) needs an active site. Without one it used to stop on a
warning (« Sélectionnez d’abord un site actif pour ouvrir Manage. »). Since
2026-11-16 it opens « Choisir un site »:

- a centred modal on the menu surface, with a search field that has focus at
  once and filters by name, address or company;
- the sites in alphabetical order, each with its initial on a tile of its brand
  colour and its address;
- a click, or Enter on the first match, makes the site active and opens Manage
  on it; Escape, the backdrop or « Annuler » close it without changing anything.

The warning remains only when there is no site to choose from.

Checked in the private Xvfb + mutter walkthrough (client account, two sites,
no active site): Light and Tokyo Night, search, Enter, Escape.

## SDUC-595: Agents cockpit from the owner's mock-up

Request of 2026-11-17: « update shelldeck UI/UX to be like » two mock-ups of
the Agents view (start screen, and a finished reply with the details panel).
Since then the Agents surface reads as follows (`agent_console_view/cockpit.rs`):

- **Layout**: the sidebar on the page colour; the conversation and its side
  panel on one inset card (radius 12) of the lightest surface.
- **Sidebar**: « Nouvelle session » (primary), a search field (the input
  appears on click), Tout / Local / SSH, « Projets » with its menu and « + »,
  project rows with a chevron, a folder and a Local or SSH badge, the selected
  conversation in blue, « Conversations importées » (local discovery, saved
  servers, Platform directory) closed by default, then « N/4 agents en
  cours », Paramètres and Aide.
- **Header**: `project / session`, the Files, Changes, Terminal and Browser
  icons, « Détails » and « … » (secondary tools and the execution context).
- **Start screen** (empty session): the robot tile, « Sur quoi travaille-t-on ? »,
  the project and machine choosers with the connection state, the composer
  (larger frame, square send button), « Entrée pour envoyer • Maj + Entrée pour
  un saut de ligne », three starting points that fill the composer (Analyser
  le projet, Corriger un problème, Créer une fonctionnalité) and « Reprendre une
  session » (three most recent conversations with messages).
- **Conversation**: the person's message as a bubble; a reply under a header
  with the agent, « Terminé • duration »; completed work as « N actions
  effectuées » with « Afficher le détail »; « N fichiers modifiés » with +/−
  counts, « Prêt à relire » and « Examiner les changements »; « Les N
  vérifications sont réussies » with « Voir les résultats ». The composer
  placeholder becomes « Demander un ajustement… ».
- **Détails de la session**: environment (machine, connection, folder,
  branch), agent (state, model, permissions, Configurer), context used, the
  last turn's checks, folded tools and system resources.

Kept from before: Files/Changes/Terminal in the header, the provider icon and
attention markers on rows, the context editor, SSH repair (the project chooser
returns above the composer only then), every existing selector used by the
interaction harness.

#### Native walkthrough (2026-11-17)

Private headless GNOME Shell (Wayland, own bus without service directories,
throwaway HOME, `GSETTINGS_BACKEND=memory`): the demo profile of
`scripts/demo` (French, Light) for the start screen, and
`agent-console-preview` with `SHELLDECK_PREVIEW_MOCKUP=1
SHELLDECK_PREVIEW_DETAILS=1 SHELLDECK_PREVIEW_FR=1
SHELLDECK_PREVIEW_PLAIN_LIGHT=1` for a finished reply with Détails, plus Dark.
Screenshots in `screenshots/2026-11-17-agents-mockup/`. Not checked on screen:
a window under 840 px, macOS and Windows, a live provider run, SSH targets.
The mock-up's title bar (session tabs, organisation chooser) is not part of
this change.

## SDUC-596: Open conversations as title-bar tabs, and « Récents »

Request of 2026-11-17, after SDUC-595: the mock-up's title bar and a recent
section. In the focused Agents view the title bar reads « Inklura ▾ » (full
app, Paramètres, Aide), « Agents ▾ » (Application complète, Agents, Terminal,
Éditeur, with their attention dots), then one tab per open conversation (name,
state dot, ×) and « + » for a new session; the account, site, mode and window
controls stay on the right. A tab is not the conversation: × closes the tab,
the neighbour is selected, the conversation stays in the sidebar; closing the
last tab opens a new session. Since 2026-11-17 the same « ▾ » dropdown is the view chooser in every view,
always on the left after the logo (icon only in a narrow title bar).

The sidebar list starts with « Récents »: the five conversations with messages
touched last, with their project and age, foldable, filtered by Tout / Local /
SSH, hidden while searching.

Native check 2026-11-17 (headless GNOME Shell, demo profile with the preview
fixture's sessions): `screenshots/2026-11-17-agents-mockup/04-titlebar-tabs.png`.

## SDUC-597: Welcome screen « Tout Inklura. Sur votre bureau. »

Request of 2026-11-17, with a mock-up, and « Par Inklura » instead of the
WD29 signature. The signed-out screen (`workspace/welcome.rs`): the yellow
« Votre lien direct avec Inklura », « Tout Inklura. / Sur votre bureau. », two
lines of lead, « Se connecter à Inklura Manage ↗ » and « Créer un compte ↗ »
(the site's chunky buttons, same actions and selectors as before), « Connexion
via votre navigateur. », the cards « Vos espaces, au même endroit. » (Espaces,
Applications, Projets) and « Vos outils, à portée de main. » (Terminal → SSH),
and a foot « Inklura Desktop · Par Inklura · Aide et documentation ↗ ». Circuit
lines, two doodles, yellow rings and crosses decorate the sides. Palette
colours throughout, so it follows the theme; it scrolls when the window is
short. The signed-out title bar: ≡ (menu row), « Inklura | Desktop », Aide,
and a moon/sun button that switches the light and dark themes.

Its content is centred vertically above the foot (the height comes from the
window, since percentages do not resolve in its scroll area); a short window
scrolls from the top. Native check 2026-11-17, empty profile, 1200 x 800 and
maximised at 1600 x 1300, Light and Dark:
`05-welcome-light.png`, `06-welcome-dark.png` (the two toasts are the headless
session's missing desktop portal, not part of the screen).

## SDUC-598: Post-login screen under the signed-out title bar

Request of 2026-11-17: redesign the « Bienvenue, … » loading screen shown
after sign-in and merge its header with the welcome screen's. The screen
(`render_post_login_splash`, `workspace/overlays.rs`) now stands under the
title bar instead of covering it; the title bar keeps its signed-out face
(≡, « Inklura | Desktop », Aide, theme) until the screen leaves, the ≡ keeping
its slot (inactive) where there is no menu row so the brand never moves. The
page is the welcome screen's (`welcome_backdrop`: gradient and circuit lines)
with its « Par Inklura » foot (`welcome_foot`); a card holds « Connexion
réussie », the animated mark, « Bienvenue, <name> », the preparation line and
the progress (label, percentage, 340 px bar). Duration, progress and fade are
unchanged.

Native check 2026-11-17: real password sign-in against the demo Manage stub
in the headless GNOME session, Light, 1200 x 800:
`screenshots/2026-11-17-agents-mockup/07-post-login.png`.

### SDUC-599 — Scheduled tasks on Manage or this computer

The Dev Automations activity and palette/Go destinations show the active Manage
site's scheduled task drafts, workflows and execution history. Starter cards
seed editable instructions; saving uses Manage's revisioned draft contract.
Publication is explicit, synchronizes the real schedule trigger and honors its
cron, time zone and one-shot setting. Existing advanced workflow graphs remain
editable in Manage. Native simple-task edits preserve graph metadata, retry
policies and unrelated tags. Task deletion requires confirmation. Test runs use
Manage's test mode. Result and template links request a fresh signed handoff.

Manage owns execution while the desktop is closed. Server-side workflow grants
bind a real authenticated CM session to the device and expire with that session
(at most seven days). Both login paths create the grant; device revocation
removes it. Workflow queries/mutations always forward that real session and an
explicit permitted site, preserving CM's current workflow permissions. Older
device tokens prompt reconnection. Account or site changes clear drafts and
invalidate outstanding requests; list polling stops while the surface is hidden.

Each new task chooses its execution target. Local tasks bind to an existing
read-only local Agent session and reuse its provider, directory, model, runtime
admission, run UUID routing and timeline. Saving is inactive; activation is
explicit. Calendar recurrence uses five-field cron with an IANA time zone and
keeps wall-clock time over DST. Missed occurrences coalesce into one run while
the desktop is open. Context or permission drift blocks dispatch; failures
pause the task. One-shot runs do not replay after restart. Run now starts an
ordinary agent turn without activating or advancing the schedule. Local
deletion retains agent history. Legacy interval tasks remain compatible and
calendar tasks return to Automations for editing.
