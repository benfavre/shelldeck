# Inklura Desktop

<p align="center">
  <img src="crates/shelldeck/assets/images/shelldeck-icon.png" alt="Inklura Desktop logo" width="120" height="120" />
</p>

A GPU-accelerated native desktop SSH, terminal, and operations companion built
with Rust. Inklura Desktop brings infrastructure work, Inklura Manage sites, support
requests, and automation into one role-aware control plane.

## Preview

<p align="center">
  <img src="docs/screenshots/03-support-request-detail.png" alt="Inklura Desktop support request detail view" width="100%" />
</p>

<table>
  <tr>
    <td align="center"><strong>Support overview</strong></td>
    <td align="center"><strong>App and terminal themes</strong></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/02-support-home.png" alt="Inklura Desktop support dashboard" /></td>
    <td><img src="docs/screenshots/04-appearance-themes.png" alt="Inklura Desktop appearance and terminal theme settings" /></td>
  </tr>
</table>

<details>
  <summary>Dark theme preview</summary>
  <br />
  <img src="docs/screenshots/05-support-request-dark.png" alt="Inklura Desktop support request detail view in the dark theme" width="100%" />
</details>

## Features

- **GPU-Accelerated Rendering** -- Native performance via [GPUI](https://gpui.rs) framework
- **SSH Connection Manager** -- Auto-imports from `~/.ssh/config`, supports jump hosts, key auth, and password auth via OS keychain
- **Terminal Emulator** -- Full VTE escape sequence support (SGR, CSI, OSC), scrollback, alt screen buffer, BCE
- **Persistent Server Panes** -- tmux-backed splits, focus, layout cycling and pane zoom on managed SSH tabs; pane layouts survive reconnects. Local terminals retain native split layouts.
- **Port Forwarding** -- Local, remote, and SOCKS proxy tunnels with visual status
- **Script Editor** -- Write, save, and execute scripts on remote hosts with variable templating
- **Server Sync** -- Side-by-side file browser, nginx/database discovery, rsync/mysqldump/pg_dump sync wizard
- **Command Palette** -- Fuzzy-filtered command search (`Ctrl+Shift+P`)
- **Session Persistence** -- Restore workspace layout and sessions across restarts
- **Search** -- In-terminal text search with match highlighting
- **URL Detection** -- Ctrl-click terminal links (Cmd-click on macOS), including wrapped login URLs inside tmux
- **Themes** -- 13 built-in app themes (Dracula, Nord, Tokyo Night, Gruvbox, Catppuccin, …) plus terminal color themes, with live preview via the titlebar switcher and command palette
- **Cloud Sync** -- Pull SSH connection profiles from the [Inklura Manage](https://manage.inklura.fr) portal into your connection store
- **Scheduled Tasks & Workflows** -- Choose Manage or a local agent session per task, with recurring schedules, editable starters and execution history ([guide](docs/automations.md))
- **Role-Aware Workspaces** -- Dedicated User, Support, and Dev surfaces gated by the signed-in Manage account
- **Support & Requests** -- Triage support tickets and manage tenant/site requests with comments, attachments, GitHub sync, and AI Operations dispatch
- **Agent Workspace** -- Retained conversations, native local/SSH file editor, Git review, and an embedded Chromium browser with scoped computer-use tools ([browser architecture](docs/native-browser.md))
- **Contextual AI** -- Detachable AI assistant window, monitor/edge docking where desktop placement is supported, plus Monique and the shared platform cockpit
- **Auto-Update** -- Checks for and installs new releases automatically
- **Context Menu** -- Right-click for copy, paste, search, and URL actions
- **Git Integration** -- Branch indicator and status in the UI

## Install

Download the latest release from **[shelldeck.bext.dev](https://shelldeck.bext.dev/telecharger)** (Linux AppImage/tarball, macOS DMG, Windows installer), or use the install script:

```bash
# Linux / macOS
curl -fsSL https://shelldeck.bext.dev/install.sh | bash
```

```powershell
# Windows
powershell -c "irm https://shelldeck.bext.dev/install.ps1 | iex"
```

Inklura Desktop auto-updates itself once installed. To build from source instead, see below.

Formerly ShellDeck, the app keeps its existing `shelldeck` command, profile
directories, keychain entries, `shelldeck://` links and update download names.
Upgrading keeps your settings, connections and sign-in. New macOS installs use
`Inklura Desktop.app`; existing bundles can continue updating in place.

### Open Agents directly

```bash
shelldeck --agents
```

This opens the Agents interface in the production application, using the same
account and conversation library. Existing login and Dev access checks remain
in force. Linux desktop launchers offer **Open Agents**, and Windows installers
add **Inklura Desktop Agents** to the Start Menu. On macOS use
`open -na "Inklura Desktop" --args --agents`. Launch Inklura Desktop normally to return to the
full interface. See [launching Agents](docs/agents-launch.md) for single-instance
behavior, AppImage usage and development commands.

### Switch between the full app and a focused view

Inklura Desktop can show the full application or one focused view with nothing
around it: **Agents**, **Terminal** or **Editor**. The segmented control at the
right of the title bar switches between the four and is always there, so leaving
a focused view and coming back to it is one click each way. `Ctrl+Shift+L`
(`Cmd+Shift+L` on macOS) steps to the next view, the command palette has a
"View: ..." row for each, and the View menu has a "Next view" entry.

```bash
shelldeck --terminal   # focused Terminal view
shelldeck --editor     # focused Editor view
shelldeck --main       # full application
```

Terminals, agent conversations and open files keep running when the view
changes: a view is a way of looking at the same session, not a second one.

### Terminals: session list and split panes

In the Terminal view, `Ctrl+B` (or the sidebar button of the title bar) shows
the terminals as a list grouped by machine, each with its status, in place of
the tab strip. In a split tab every pane has a header with what runs there;
the header of the active pane is highlighted and carries buttons to split
again, maximize the pane (`Ctrl+Shift+Enter`) or close it.

### Use panes from a script or an agent

`shelldeck-sessiond` can start a program in a terminal that outlives the
caller, type into it, read it and wait for it: `run`, `send`, `read`, `wait`,
`ls`. See [pane commands](docs/pane-cli.md).

### Change keyboard shortcuts

Add a `[keybindings]` table to the configuration file to change or remove an
application shortcut, for example `toggle_sidebar = ""` to leave `Ctrl+B` to
tmux. See [changing keyboard shortcuts](docs/keybindings.md) for the action
names and the key syntax.

## Requirements

- **Rust nightly**, pinned in `rust-toolchain.toml` (do not change to floating `nightly` — it breaks the macOS build; see `CLAUDE.md`)
- **Linux**: OpenSSL, Wayland/X11, Vulkan, D-Bus, GTK 3, and AppIndicator development packages (see the command below)
- **macOS**: Xcode Command Line Tools, OpenSSL, and pkg-config (`brew install openssl pkg-config`)
- **Windows**: Visual Studio Build Tools with the Desktop development with C++ workload

Companion shortcuts invoked from another application require the macOS
permissions described in
[`docs/macos-permissions.md`](docs/macos-permissions.md).

### Install system dependencies (Ubuntu/Debian)

```bash
sudo apt install \
  libssl-dev pkg-config libxkbcommon-dev libwayland-dev libvulkan-dev \
  libfontconfig1-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb1-dev \
  libxkbcommon-x11-dev libdbus-1-dev libxdo-dev
```

## Build & Run

```bash
# Clone
git clone https://github.com/benfavre/shelldeck.git
cd shelldeck

# Build
cargo build

# Run
cargo run

# Open the production Agents interface directly
cargo run -p shelldeck -- --agents

# Run in release mode
cargo run --release
```

On Linux you may need to set `PKG_CONFIG_PATH` if OpenSSL isn't found:

```bash
PKG_CONFIG_PATH=/usr/lib/x86_64-linux-gnu/pkgconfig cargo build
```

## Project Structure

```
shelldeck/
├── crates/
│   ├── shelldeck/            # Binary crate -- app entry point, keybindings
│   ├── shelldeck-core/       # Models, config, SSH config parser, keychain
│   ├── shelldeck-ssh/        # SSH client, sessions, tunnels, remote exec
│   ├── shelldeck-terminal/   # PTY, VTE parser, terminal grid
│   ├── shelldeck-ui/         # GPUI views, sidebar, dashboard, forms
│   └── shelldeck-update/     # Signed update checks and installation
├── patches/
│   └── adabraka-gpui/        # Patched GPUI fork
├── Cargo.toml                # Workspace manifest
└── rust-toolchain.toml       # Nightly toolchain
```

## Configuration

Inklura Desktop stores its state in the platform configuration directory returned by
the operating system. On Linux this is `$XDG_CONFIG_HOME/shelldeck/`, or
`~/.config/shelldeck/` when `XDG_CONFIG_HOME` is not set.

| File | Purpose |
|------|---------|
| `config.toml` | App settings, account, integrations, theme, and keybindings |
| `connections.json` | Saved connections, scripts, port forwards |
| `workspace.json` | Window layout and session state |

SSH credentials are stored securely in your OS keychain -- never in config files.

## Cloud Sync (Inklura Manage)

Inklura Desktop can pull SSH connection profiles from the [Inklura Manage](https://manage.inklura.fr) portal so a team's server inventory stays in sync across machines. Synced connections show up alongside your `~/.ssh/config` and manual entries, tagged as **cloud**-sourced; they are refreshed on every sync and removed automatically when they disappear from the portal. Your local **manual** and **SSH-config** connections are never modified by sync.

### Sign in from the titlebar

The quickest way to connect is the **account chip in the titlebar** (top-right, next to the theme switcher). Click **Se connecter** and either:

- enter your Inklura Manage **email + password**, or
- use **single sign-on** — *SSO 1clic.pro*, *Google*, or *GitHub*. This opens your system browser to authorize the device, then hands a token back to Inklura Desktop automatically.
- or **Via le navigateur (mot de passe)** — opens the browser to the Manage password login page (handy when you already have a Manage session or a browser password manager), then authorizes and returns.

On success Inklura Desktop stores an account-bound sync token, enables Cloud Sync, and pulls your profiles. The chip then shows your name and a status dot (green = connected, gray = offline/unchecked, red = token rejected — sign in again). Use the chip's dropdown to **Synchroniser** on demand or **Se déconnecter** (which revokes the token server-side).

### Sites & Manage areas

Once signed in, a **site chip** appears in the titlebar (next to the account chip). It shows the active site — or **Tous les sites** — and its dropdown lets you:

- **Switch the active site**: the list pins the active site and sites that have connections to the top. Selecting one scopes the sidebar to that site's connections (plus your unbound manual/SSH entries); **Tous les sites** clears the filter. Connections bound to a site show a small site badge. The choice is remembered across restarts.
- **Open a Manage area** for the active site: each area (Dashboard, CMS, Helpdesk, E-commerce, Settings, …) opens in your browser, already scoped to that site.

The command palette (`Ctrl+Shift+P`) also has a **Switch Active Site** entry and, when a site is active, one **Site actif (…) : \<area\>** entry per area.

### Manual configuration

You can also configure Cloud Sync by hand — add a `[cloud_sync]` section to
`config.toml` in Inklura Desktop's platform configuration directory:

```toml
[cloud_sync]
enabled = true
base_url = "https://manage.inklura.fr"
sync_on_startup = true     # pull profiles automatically at launch
```

- **Sign in** from Inklura Desktop to bind the account token; its durable value lives
  in the operating-system keychain, never in `config.toml`.
- With `sync_on_startup = true`, Inklura Desktop syncs at launch (bounded by a 4s connect / 10s total timeout, so a portal outage never blocks startup).
- Trigger a sync anytime via the command palette (**Cloud Sync Now**) or the **Sync now** button under Settings → General → Cloud Sync.
- The Settings screen only ever shows a masked account hint.

## App modes (User / Support / Dev)

The surfaces available in the titlebar mode switcher depend on the signed-in
Inklura Manage account:

- **User** — available to every authenticated account. It provides dedicated **Accueil**, **Mes sites**, **Mes demandes**, and **Mes informations** tabs with one-click Manage links and account-scoped data.
- **Support** — a native two-pane helpdesk console for support.inklura.fr: view filters (Tous / Non attribués / Les miens / Ouverts / En attente / SLA / Résolus) with live counts, the ticket list, and a conversation pane with a reply/note composer and an action bar (status, priority, assign, resolve). The list refreshes every ~30s while open.
- **Dev** — the full Inklura Desktop workspace: terminals, SSH, port forwards, scripts, server sync, sites, the shared platform cockpit, and bext Cloud.

Regular and customer-admin accounts are restricted to User mode. Accounts with
the dedicated `inklura_support` role can switch between User and Support.
Super-admins can access all three modes. The switcher and command palette only
show modes the account can reach.

Switching modes never closes running terminal sessions — Dev surfaces are
hidden, not destroyed. The selected mode is remembered across restarts. When
no account is signed in, Inklura Desktop displays its mandatory welcome and login
screen; Dev mode is never used as a logged-out fallback.

## Monique / Automonique

Inklura Desktop includes a native staff console for Monique, the production Automonique runtime. It reads typed health, generation, queue, reconciliation and process state, shares Monique's durable dashboard conversation, and presents any state-changing Manage action for an explicit approve/reject decision.

The console is available only to super-admins with a complete configuration, sourced with this precedence:

1. A local `[monique]` section in `config.toml` (wins — useful for a local tunnel):
   ```toml
   [monique]
   url = "https://monique.1clic.pro"
   user = "ops"
   pass = "…"
   ```
2. Otherwise the config delivered by the server in the sites feed (super-admin tokens only).

Basic credentials are sent only to the configured canonical URL; redirects are refused. Inklura Desktop has no alternate bot transport or fallback.

### Platform cockpit

In Dev mode, the **Platform** entry opens a native cockpit backed by the shared
Automonique platform contract. It presents federated resources, capabilities,
models, receipts, and every attachable session. Operators may attach or detach
observation and explicitly claim or release a short control lease.

Inklura Desktop is always a client. It contains no provider executor, job claim loop,
runtime switch, or duplicate platform wire types. The signed-in AI Operations
bearer is validated by the platform gateway; Basic credentials remain scoped
to the dashboard's browser-style APIs.

## Requests (hosted issue management)

Inklura Desktop has a built-in **request tracker** — per tenant/site issues that are synced to GitHub and can be dispatched through AI Operations.

- **User mode** — a dedicated **Mes demandes** tab: file a **Nouvelle demande** (title + details + priority), see your tenant's requests with their status and GitHub number, and open any one to read its body/comments and add your own. The quick **Ask Monique** card stages one-off operational asks through the same reviewed conversation workflow.
- **Support mode** — a **Demandes** tab in the console: the request queue for your scope (all tenants for staff). Open a request to see its thread and comment; staff get a triage action bar — set status, cycle priority, assign to me, dispatch through AI Operations, and **Créer sur GitHub** / refresh from GitHub. Any support ticket can be **Convertir[i] en demande** to become a tracked request.

Staff-only actions are gated server-side; the action bar only appears for staff tokens. Palette: **Nouvelle demande**, **Demandes (support)**.

## bext Cloud

A **bext Cloud** view in Dev mode integrates the hosted control plane at [cloud.bext.dev](https://cloud.bext.dev) and lets you manage a single bext instance directly. Open it from the Go menu or command palette. It has two tabs:

- **Cloud** — **Se connecter** signs in through your browser (the cloud CLI OIDC flow via auth.1clic.pro; the token is stored in `[bext_cloud]` of `config.toml`). Once connected: your identity (with a super-admin badge), a **dashboard** stat strip, and a **Sites** panel — the one-click WordPress sites with status and primary domain (open-in-browser), a **Nouveau site WordPress** form, and per-site **Mettre en ligne / Config / Détruire** (destroy asks to confirm). Super-admins also see the **bext instances** the cloud knows about with health/status. The list polls every ~15s while open.
- **Instance** — manage the sites on one bext box directly through its loopback site SDK (`/__bext/sdk/site/*`): set a target base URL + app-id, list/create sites, and go-live/destroy them.

Each SSH connection has a **bext** hover action that opens the Instance tab for that box. (v1 targets the local loopback `http://127.0.0.1` — managing a remote box over an SSH tunnel is the next step.) Palette: **bext Cloud : se connecter / ouvrir**.

## Use Codex or Claude Code with a subscription

In **Settings → AI**, choose **Codex CLI (ChatGPT subscription)** or
**Claude Code CLI (subscription)**. These backends reuse the provider CLI's
local login and do not require a Inklura Desktop API key.

Install the CLI and sign in on the computer where it will run:

```sh
# Codex: sign in with your eligible ChatGPT account
codex login
codex login status

# Claude Code: sign in with your eligible Claude subscription
claude auth login --claudeai
claude auth status
```

Settings shows the matching setup command, a copy button, the official sign-in
guide, and an explicit connection test. The **Agents** empty state shows the same
setup for its selected provider. For an SSH target, install and sign in on that
host; Inklura Desktop does not forward this computer's provider credentials.

The CLI determines authentication and billing. Existing API credentials in its
configuration or environment can select API usage instead of the subscription;
check the active login and remove that configuration when using your plan.
Subscription limits still apply. The separate **OpenAI API** and **Anthropic
API** backends continue to use OS-keychain API keys.
See [Codex authentication](https://developers.openai.com/codex/auth) and
[Claude Code authentication](https://code.claude.com/docs/en/authentication).

## Keyboard Shortcuts

Use `Ctrl` on Linux/Windows and `Cmd` on macOS unless noted otherwise.

| Shortcut | Action |
|----------|--------|
| `Ctrl/Cmd+Shift+P` | Command palette |
| `Ctrl/Cmd+K` | Quick connect |
| `Ctrl/Cmd+Shift+K` | Contextual AI assistant |
| `Ctrl/Cmd+T` | New terminal |
| `Ctrl/Cmd+W` | Close tab |
| `Ctrl/Cmd+B` | Toggle the sidebar panel |
| `Ctrl/Cmd+,` | Settings |
| `Ctrl/Cmd+E` | File editor |
| `Ctrl/Cmd+F` | Search in terminal |
| `Ctrl/Cmd+L` | Clear terminal |
| `Ctrl/Cmd+=`, `Ctrl/Cmd+-`, `Ctrl/Cmd+0` | Zoom in, out, or reset |
| `Ctrl+Tab`, `Ctrl+Shift+Tab` | Next or previous tab |
| `Ctrl+Shift+C/V` (Linux/Windows), `Cmd+C/V` (macOS) | Copy or paste |
| `Ctrl+Shift+D` (Linux/Windows), `Cmd+D` (macOS) | Split horizontally |
| `Ctrl+Shift+Alt+D` (Linux/Windows), `Cmd+Shift+D` (macOS) | Split vertically |
| `Alt+[` | Move focus between split panes |
| `Ctrl/Cmd+Q` | Quit |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

[MIT](LICENSE)
