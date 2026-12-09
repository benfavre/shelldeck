//! The application menu bar (Fichier / Édition / Affichage / Aller / …).
//!
//! Embedded in the titlebar in **every** app mode —
//! User, Support and Dev — plus the pre-login welcome screen, where it is
//! reduced to the handful of commands that work without a session.
//!
//! The row itself is adabraka's [`MenuBar`](adabraka_ui::prelude::MenuBar)
//! (see SDPATCH-025, which taught it to actually render its dropdown). This
//! module owns only the *contents*: [`menu_bar_spec`] is a pure function from
//! application state to a menu description, and the workspace turns that
//! description into live adabraka items with real click handlers.
//!
//! Splitting it this way keeps the interesting part — *which commands appear
//! for which account in which mode* — testable without a GPUI context, per
//! `.agents/testing.md`.

use crate::shortcut_reference::BindableAction;
use shelldeck_core::config::cloud_account::AppMode;

/// Height of the menu triggers, in logical px before UI scaling.
/// Embedded in the titlebar, so this does not reserve a separate content row.
pub const MENU_BAR_HEIGHT: f32 = 28.0;

/// A command a menu entry can fire.
///
/// Most variants map 1:1 onto an existing `actions!` entry and are routed
/// through `Workspace::execute_palette_action`, so the menu bar, the command
/// palette and the keyboard shortcuts all go through one code path. The
/// remainder call a workspace method directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    // — Fichier —
    QuickConnect,
    NewTerminal,
    NewScript,
    NewRequest,
    SyncNow,
    OpenCompanionSettings,
    OpenSettings,
    Quit,
    // — Édition —
    Copy,
    Paste,
    Find,
    CommandPalette,
    // — Affichage —
    ToggleSidebar,
    ToggleMenuBar,
    UiZoomIn,
    UiZoomOut,
    UiZoomReset,
    TerminalZoomIn,
    TerminalZoomOut,
    TerminalZoomReset,
    /// Step to the next view (full app, Agents, Terminal, Editor).
    NextPresentation,
    // — Aller —
    GoAgents,
    GoTerminal,
    GoScripts,
    GoAutomations,
    GoRecent,
    GoFileEditor,
    GoMonique,
    GoFleet,
    GoBextCloud,
    GoSupportRequests,
    // — Terminal —
    CloseTab,
    NextTab,
    PrevTab,
    ClearTerminal,
    SplitHorizontal,
    SplitVertical,
    MaximizePane,
    // — Compte / Aide —
    SignIn,
    SignOut,
    OpenAiAssistant,
    OpenAiDock,
    Documentation,
    CheckForUpdates,
    About,
}

/// One row inside a dropdown.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuEntry {
    Separator,
    Section {
        id: &'static str,
        label: String,
    },
    Command {
        id: &'static str,
        label: String,
        command: MenuCommand,
        /// Rendered right-aligned in muted text. Already platform-resolved.
        shortcut: Option<String>,
        /// Lucide slug, must exist in the bundled subset (see `.agents/icons.md`).
        icon: Option<&'static str>,
        /// Renders a checkmark column. `None` = not a toggle.
        checked: Option<bool>,
    },
}

impl MenuEntry {
    fn command(id: &'static str, label: impl Into<String>, command: MenuCommand) -> Self {
        MenuEntry::Command {
            id,
            label: label.into(),
            command,
            shortcut: None,
            icon: None,
            checked: None,
        }
    }

    /// Show the keys the action is bound to. Nothing when the user unbound it.
    fn shortcut(mut self, action: BindableAction) -> Self {
        if let MenuEntry::Command { shortcut, .. } = &mut self {
            *shortcut = crate::shortcut_reference::label(action);
        }
        self
    }

    fn icon(mut self, slug: &'static str) -> Self {
        if let MenuEntry::Command { icon, .. } = &mut self {
            *icon = Some(slug);
        }
        self
    }

    fn checked(mut self, value: bool) -> Self {
        if let MenuEntry::Command { checked, .. } = &mut self {
            *checked = Some(value);
        }
        self
    }
}

/// One top-level title plus its dropdown.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuSpec {
    pub id: &'static str,
    pub label: String,
    pub entries: Vec<MenuEntry>,
}

/// Everything [`menu_bar_spec`] needs to decide what to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuBarContext {
    pub signed_in: bool,
    /// The mode actually being rendered (already clamped by capability).
    pub mode: AppMode,
    /// Whether this account may reach Dev mode at all. Gates the Dev-only
    /// menus even while the user is temporarily in User mode.
    pub dev_capable: bool,
    pub sidebar_visible: bool,
    pub menu_bar_always_visible: bool,
    pub has_monique: bool,
    pub has_fleet: bool,
    pub ai_configured: bool,
    /// The external AI Dock can be shown (Dev capability or AI ready).
    pub ai_dock: bool,
    /// Current destination in the Dev « Aller » menu. Marking it selected
    /// lets the bounded dropdown reveal it automatically when it opens.
    pub active_go: Option<MenuCommand>,
}

/// Collapse the menu titles before they compete with account/window controls.
/// Width is logical, so enlarged interface text gets the same reachable menu.
pub(crate) fn compact_menu_bar(logical_width: f32) -> bool {
    logical_width < 1000.0
}

/// Both presentations use the same authorized command inventory and dispatcher.
/// The shared Menu widget provides bounded scrolling for the compact form.
pub(crate) fn menu_bar_presentation(ctx: MenuBarContext, compact: bool) -> Vec<MenuSpec> {
    present_menu_specs(menu_bar_spec(ctx), compact)
}

fn present_menu_specs(menus: Vec<MenuSpec>, compact: bool) -> Vec<MenuSpec> {
    if !compact {
        return menus;
    }
    let mut entries = Vec::new();
    for menu in menus {
        if !entries.is_empty() {
            entries.push(MenuEntry::Separator);
        }
        entries.push(MenuEntry::Section {
            id: menu.id,
            label: menu.label,
        });
        entries.extend(menu.entries);
    }
    vec![MenuSpec {
        id: "menu-compact",
        label: crate::t!("menu.title.compact").to_string(),
        entries,
    }]
}

/// Build the menu bar for the given application state.
///
/// Pure: no GPUI, no I/O. The workspace attaches behaviour afterwards.
pub fn menu_bar_spec(ctx: MenuBarContext) -> Vec<MenuSpec> {
    use crate::t;

    let dev = ctx.mode == AppMode::Dev;

    // ── Fichier ────────────────────────────────────────────────────────
    let mut file = Vec::new();
    if ctx.signed_in {
        if dev {
            file.push(
                MenuEntry::command(
                    "file-quick-connect",
                    t!("menu.file.quick_connect").to_string(),
                    MenuCommand::QuickConnect,
                )
                .shortcut(BindableAction::QuickConnect)
                .icon("zap"),
            );
            file.push(
                MenuEntry::command(
                    "file-new-terminal",
                    t!("menu.file.new_terminal").to_string(),
                    MenuCommand::NewTerminal,
                )
                .shortcut(BindableAction::NewTerminal)
                .icon("terminal"),
            );
            file.push(
                MenuEntry::command(
                    "file-new-script",
                    t!("menu.file.new_script").to_string(),
                    MenuCommand::NewScript,
                )
                .icon("scroll-text"),
            );
            file.push(MenuEntry::Separator);
        }
        file.push(
            MenuEntry::command(
                "file-new-request",
                t!("menu.file.new_request").to_string(),
                MenuCommand::NewRequest,
            )
            .icon("plus"),
        );
        file.push(
            MenuEntry::command(
                "file-sync",
                t!("menu.file.sync_now").to_string(),
                MenuCommand::SyncNow,
            )
            .icon("refresh-cw"),
        );
        file.push(MenuEntry::Separator);
        file.push(
            MenuEntry::command(
                "file-characters",
                t!("menu.file.characters").to_string(),
                MenuCommand::OpenCompanionSettings,
            )
            .icon("bot"),
        );
        file.push(
            MenuEntry::command(
                "file-settings",
                t!("menu.file.settings").to_string(),
                MenuCommand::OpenSettings,
            )
            .shortcut(BindableAction::Settings)
            .icon("settings"),
        );
        file.push(MenuEntry::Separator);
    } else {
        file.push(
            MenuEntry::command(
                "file-sign-in",
                t!("menu.account.sign_in").to_string(),
                MenuCommand::SignIn,
            )
            .icon("user-check"),
        );
        file.push(MenuEntry::Separator);
    }
    file.push(
        MenuEntry::command(
            "file-quit",
            t!("menu.file.quit").to_string(),
            MenuCommand::Quit,
        )
        .shortcut(BindableAction::Quit)
        .icon("x"),
    );

    // ── Édition ────────────────────────────────────────────────────────
    let mut edit = Vec::new();
    if ctx.signed_in {
        edit.extend([
            MenuEntry::command(
                "edit-copy",
                t!("menu.edit.copy").to_string(),
                MenuCommand::Copy,
            )
            .shortcut(BindableAction::Copy)
            .icon("copy"),
            MenuEntry::command(
                "edit-paste",
                t!("menu.edit.paste").to_string(),
                MenuCommand::Paste,
            )
            .shortcut(BindableAction::Paste)
            .icon("clipboard-paste"),
            MenuEntry::Separator,
        ]);
    }
    if dev {
        edit.push(
            MenuEntry::command(
                "edit-find",
                t!("menu.edit.find").to_string(),
                MenuCommand::Find,
            )
            .shortcut(BindableAction::Search)
            .icon("search"),
        );
    }
    edit.push(
        MenuEntry::command(
            "edit-palette",
            t!("menu.edit.command_palette").to_string(),
            MenuCommand::CommandPalette,
        )
        .shortcut(BindableAction::CommandPalette)
        .icon("keyboard"),
    );

    // ── Affichage ──────────────────────────────────────────────────────
    let mut view = Vec::new();
    if dev {
        view.push(
            MenuEntry::command(
                "view-sidebar",
                t!("menu.view.sidebar").to_string(),
                MenuCommand::ToggleSidebar,
            )
            .shortcut(BindableAction::ToggleSidebar)
            .checked(ctx.sidebar_visible),
        );
    }
    view.push(
        MenuEntry::command(
            "view-menu-bar",
            t!("menu.view.menu_bar").to_string(),
            MenuCommand::ToggleMenuBar,
        )
        .shortcut(BindableAction::ToggleMenuBar)
        .checked(ctx.menu_bar_always_visible),
    );
    view.push(MenuEntry::Separator);
    view.push(
        MenuEntry::command(
            "view-ui-zoom-in",
            t!("menu.view.ui_zoom_in").to_string(),
            MenuCommand::UiZoomIn,
        )
        .icon("maximize-2"),
    );
    view.push(
        MenuEntry::command(
            "view-ui-zoom-out",
            t!("menu.view.ui_zoom_out").to_string(),
            MenuCommand::UiZoomOut,
        )
        .icon("minimize-2"),
    );
    view.push(MenuEntry::command(
        "view-ui-zoom-reset",
        t!("menu.view.ui_zoom_reset").to_string(),
        MenuCommand::UiZoomReset,
    ));
    if dev {
        view.push(MenuEntry::Separator);
        view.push(
            MenuEntry::command(
                "view-term-zoom-in",
                t!("menu.view.terminal_zoom_in").to_string(),
                MenuCommand::TerminalZoomIn,
            )
            .shortcut(BindableAction::ZoomIn),
        );
        view.push(
            MenuEntry::command(
                "view-term-zoom-out",
                t!("menu.view.terminal_zoom_out").to_string(),
                MenuCommand::TerminalZoomOut,
            )
            .shortcut(BindableAction::ZoomOut),
        );
        view.push(
            MenuEntry::command(
                "view-term-zoom-reset",
                t!("menu.view.terminal_zoom_reset").to_string(),
                MenuCommand::TerminalZoomReset,
            )
            .shortcut(BindableAction::ZoomReset),
        );
    }

    // The titlebar switcher picks a view directly; the menu carries the
    // shortcut. One row, because this dropdown is at its height limit and a
    // longer list would scroll its last entries out of sight. It follows the
    // Dev capability, not the Dev mode: a focused view is reachable from the
    // User and Support surfaces of an account that holds it.
    if ctx.signed_in && ctx.dev_capable {
        view.push(MenuEntry::Separator);
        view.push(
            MenuEntry::command(
                "view-next-presentation",
                t!("presentation.next").to_string(),
                MenuCommand::NextPresentation,
            )
            .shortcut(BindableAction::NextView)
            .icon("layout-dashboard"),
        );
    }

    let mut menus = vec![
        MenuSpec {
            id: "menu-file",
            label: t!("menu.title.file").to_string(),
            entries: file,
        },
        MenuSpec {
            id: "menu-edit",
            label: t!("menu.title.edit").to_string(),
            entries: edit,
        },
        MenuSpec {
            id: "menu-view",
            label: t!("menu.title.view").to_string(),
            entries: view,
        },
    ];

    // ── Aller ──────────────────────────────────────────────────────────
    // Only meaningful once there is a session to navigate.
    if ctx.signed_in {
        let mut go = Vec::new();
        if dev {
            go.push(
                MenuEntry::command(
                    "go-agents",
                    t!("menu.go.agents").to_string(),
                    MenuCommand::GoAgents,
                )
                .icon("bot")
                .checked(ctx.active_go == Some(MenuCommand::GoAgents)),
            );
            go.push(
                MenuEntry::command(
                    "go-terminal",
                    t!("menu.go.terminal").to_string(),
                    MenuCommand::GoTerminal,
                )
                .icon("terminal")
                .checked(ctx.active_go == Some(MenuCommand::GoTerminal)),
            );
            go.push(
                MenuEntry::command(
                    "go-scripts",
                    t!("menu.go.scripts").to_string(),
                    MenuCommand::GoScripts,
                )
                .icon("scroll-text")
                .checked(ctx.active_go == Some(MenuCommand::GoScripts)),
            );
            go.push(
                MenuEntry::command(
                    "go-automations",
                    t!("automations.title").to_string(),
                    MenuCommand::GoAutomations,
                )
                .icon("calendar")
                .checked(ctx.active_go == Some(MenuCommand::GoAutomations)),
            );
            go.push(
                MenuEntry::command(
                    "go-recent",
                    t!("menu.go.recent").to_string(),
                    MenuCommand::GoRecent,
                )
                .icon("clock")
                .checked(ctx.active_go == Some(MenuCommand::GoRecent)),
            );
            go.push(
                MenuEntry::command(
                    "go-editor",
                    t!("menu.go.file_editor").to_string(),
                    MenuCommand::GoFileEditor,
                )
                .shortcut(BindableAction::FileEditor)
                .icon("pencil")
                .checked(ctx.active_go == Some(MenuCommand::GoFileEditor)),
            );
        }
        go.push(
            MenuEntry::command(
                "go-requests",
                t!("menu.go.requests").to_string(),
                MenuCommand::GoSupportRequests,
            )
            .icon("inbox")
            .checked(ctx.active_go == Some(MenuCommand::GoSupportRequests)),
        );
        // Staff-only consoles. Gated on capability, not on the current mode,
        // so a super-admin sitting in User mode still sees them — but a
        // regular account never does, per `.agents/roles.md`.
        if ctx.dev_capable && dev {
            if ctx.has_monique {
                go.push(
                    MenuEntry::command(
                        "go-monique",
                        t!("menu.go.monique").to_string(),
                        MenuCommand::GoMonique,
                    )
                    .icon("bot")
                    .checked(ctx.active_go == Some(MenuCommand::GoMonique)),
                );
            }
            if ctx.has_fleet {
                go.push(
                    MenuEntry::command(
                        "go-fleet",
                        t!("menu.go.fleet").to_string(),
                        MenuCommand::GoFleet,
                    )
                    .icon("server")
                    .checked(ctx.active_go == Some(MenuCommand::GoFleet)),
                );
            }
            go.push(
                MenuEntry::command(
                    "go-bext",
                    t!("menu.go.bext_cloud").to_string(),
                    MenuCommand::GoBextCloud,
                )
                .icon("cloud")
                .checked(ctx.active_go == Some(MenuCommand::GoBextCloud)),
            );
        }
        // The external Dock is its own window, reached here (and from the
        // tray / global shortcut) rather than from a titlebar button.
        if ctx.ai_dock {
            go.push(MenuEntry::Separator);
            go.push(
                MenuEntry::command(
                    "go-ai-dock",
                    t!("menu.go.ai_dock").to_string(),
                    MenuCommand::OpenAiDock,
                )
                .icon("panel-right-open"),
            );
        }
        menus.push(MenuSpec {
            id: "menu-go",
            label: t!("menu.title.go").to_string(),
            entries: go,
        });
    }

    // ── Terminal (Dev only) ────────────────────────────────────────────
    if dev {
        menus.push(MenuSpec {
            id: "menu-terminal",
            label: t!("menu.title.terminal").to_string(),
            entries: vec![
                MenuEntry::command(
                    "term-new",
                    t!("menu.file.new_terminal").to_string(),
                    MenuCommand::NewTerminal,
                )
                .shortcut(BindableAction::NewTerminal),
                MenuEntry::command(
                    "term-close",
                    t!("menu.terminal.close_tab").to_string(),
                    MenuCommand::CloseTab,
                )
                .shortcut(BindableAction::CloseTab),
                MenuEntry::Separator,
                MenuEntry::command(
                    "term-next",
                    t!("menu.terminal.next_tab").to_string(),
                    MenuCommand::NextTab,
                )
                .shortcut(BindableAction::NextTab),
                MenuEntry::command(
                    "term-prev",
                    t!("menu.terminal.prev_tab").to_string(),
                    MenuCommand::PrevTab,
                )
                .shortcut(BindableAction::PrevTab),
                MenuEntry::Separator,
                MenuEntry::command(
                    "term-split-h",
                    t!("menu.terminal.split_horizontal").to_string(),
                    MenuCommand::SplitHorizontal,
                ),
                MenuEntry::command(
                    "term-split-v",
                    t!("menu.terminal.split_vertical").to_string(),
                    MenuCommand::SplitVertical,
                ),
                MenuEntry::command(
                    "term-maximize-pane",
                    t!("terminal.pane.maximize").to_string(),
                    MenuCommand::MaximizePane,
                )
                .shortcut(BindableAction::MaximizePane),
                MenuEntry::Separator,
                MenuEntry::command(
                    "term-clear",
                    t!("menu.terminal.clear").to_string(),
                    MenuCommand::ClearTerminal,
                )
                .shortcut(BindableAction::ClearTerminal),
            ],
        });
    }

    // ── Aide ───────────────────────────────────────────────────────────
    let mut help = Vec::new();
    if ctx.ai_configured && ctx.signed_in {
        help.push(
            MenuEntry::command(
                "help-ai",
                t!("menu.help.ai_assistant").to_string(),
                MenuCommand::OpenAiAssistant,
            )
            .shortcut(BindableAction::AiAssistant)
            .icon("sparkles"),
        );
        help.push(MenuEntry::Separator);
    }
    help.push(
        MenuEntry::command(
            "help-docs",
            t!("menu.help.documentation").to_string(),
            MenuCommand::Documentation,
        )
        .icon("circle-help"),
    );
    if ctx.signed_in {
        help.push(
            MenuEntry::command(
                "help-check-updates",
                t!("menu.help.check_for_updates").to_string(),
                MenuCommand::CheckForUpdates,
            )
            .icon("download"),
        );
        help.push(
            MenuEntry::command(
                "help-about",
                t!("menu.help.about").to_string(),
                MenuCommand::About,
            )
            .icon("info"),
        );
    }
    if ctx.signed_in {
        help.push(MenuEntry::Separator);
        help.push(
            MenuEntry::command(
                "help-sign-out",
                t!("menu.account.sign_out").to_string(),
                MenuCommand::SignOut,
            )
            .icon("user-x"),
        );
    }
    menus.push(MenuSpec {
        id: "menu-help",
        label: t!("menu.title.help").to_string(),
        entries: help,
    });

    menus
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(mode: AppMode, signed_in: bool) -> MenuBarContext {
        MenuBarContext {
            signed_in,
            mode,
            dev_capable: mode == AppMode::Dev,
            sidebar_visible: true,
            menu_bar_always_visible: true,
            has_monique: false,
            has_fleet: false,
            ai_configured: false,
            ai_dock: false,
            active_go: None,
        }
    }

    fn commands(menus: &[MenuSpec]) -> Vec<MenuCommand> {
        menus
            .iter()
            .flat_map(|m| &m.entries)
            .filter_map(|e| match e {
                MenuEntry::Command { command, .. } => Some(*command),
                MenuEntry::Separator | MenuEntry::Section { .. } => None,
            })
            .collect()
    }

    fn titles(menus: &[MenuSpec]) -> Vec<&'static str> {
        menus.iter().map(|m| m.id).collect()
    }

    // SDTEST-1200 — logged out, the bar must not offer any command that needs
    // a session. This is the welcome-screen contract from `.agents/roles.md`:
    // no guest mode, so nothing beyond sign-in / quit / zoom, palette,
    // documentation and menu recovery.
    #[test]
    fn logged_out_bar_exposes_no_session_commands() {
        let menus = menu_bar_spec(ctx(AppMode::User, false));
        let cmds = commands(&menus);

        assert!(cmds.contains(&MenuCommand::SignIn));
        assert!(cmds.contains(&MenuCommand::Quit));
        // Nothing that would hit the network or a connection store.
        for forbidden in [
            MenuCommand::QuickConnect,
            MenuCommand::NewTerminal,
            MenuCommand::NewRequest,
            MenuCommand::SyncNow,
            MenuCommand::OpenSettings,
            MenuCommand::Copy,
            MenuCommand::Paste,
            MenuCommand::About,
            MenuCommand::SignOut,
            MenuCommand::GoSupportRequests,
        ] {
            assert!(
                !cmds.contains(&forbidden),
                "{forbidden:?} must not appear while logged out"
            );
        }
        // "Aller" is a navigation menu with nothing to navigate to.
        assert!(!titles(&menus).contains(&"menu-go"));
    }

    // SDTEST-1201 — User mode is the customer surface: no terminal, no SSH,
    // no staff consoles, even though the same function serves Dev.
    #[test]
    fn user_mode_hides_every_dev_only_command() {
        let menus = menu_bar_spec(ctx(AppMode::User, true));
        let cmds = commands(&menus);

        assert!(cmds.contains(&MenuCommand::NewRequest));
        assert!(cmds.contains(&MenuCommand::GoSupportRequests));
        for forbidden in [
            MenuCommand::QuickConnect,
            MenuCommand::NewTerminal,
            MenuCommand::NewScript,
            MenuCommand::GoTerminal,
            MenuCommand::GoFileEditor,
            MenuCommand::ToggleSidebar,
            MenuCommand::SplitHorizontal,
            MenuCommand::TerminalZoomIn,
        ] {
            assert!(
                !cmds.contains(&forbidden),
                "{forbidden:?} must not appear in User mode"
            );
        }
        assert!(!titles(&menus).contains(&"menu-terminal"));
    }

    // SDTEST-3090 / SDUC-575. Switching view follows the Dev capability: in
    // every mode of an account that holds it (it is how such an account
    // reaches Agents or a terminal from User mode), never for a customer or
    // a Support-only account, never signed out.
    #[test]
    fn next_view_follows_the_dev_capability_not_the_mode() {
        let offered =
            |context| commands(&menu_bar_spec(context)).contains(&MenuCommand::NextPresentation);
        for mode in [AppMode::User, AppMode::Support, AppMode::Dev] {
            let mut capable = ctx(mode, true);
            capable.dev_capable = true;
            assert!(offered(capable), "{mode:?}");
            let mut customer = ctx(mode, true);
            customer.dev_capable = false;
            assert!(!offered(customer), "{mode:?}");
        }
        let mut signed_out = ctx(AppMode::Dev, false);
        signed_out.dev_capable = true;
        assert!(!offered(signed_out));
    }

    // SDTEST-1202 — the staff consoles are gated on *availability*, not just
    // on Dev mode: a super-admin with no Monique config must not get a dead
    // console entry ("never display a mode the caller can't reach").
    #[test]
    fn staff_consoles_follow_availability_flags() {
        let mut c = ctx(AppMode::Dev, true);
        c.dev_capable = true;
        c.has_monique = false;
        c.has_fleet = false;
        let cmds = commands(&menu_bar_spec(c));
        assert!(!cmds.contains(&MenuCommand::GoMonique));
        assert!(!cmds.contains(&MenuCommand::GoFleet));
        // bext Cloud has no availability flag — it is Dev-capable-gated only.
        assert!(cmds.contains(&MenuCommand::GoBextCloud));

        c.has_monique = true;
        c.has_fleet = true;
        let cmds = commands(&menu_bar_spec(c));
        assert!(cmds.contains(&MenuCommand::GoMonique));
        assert!(cmds.contains(&MenuCommand::GoFleet));
    }

    // SDTEST-1203 — the two view toggles must report live state, otherwise the
    // checkmark lies about what is on screen.
    #[test]
    fn view_toggles_reflect_current_state() {
        let mut c = ctx(AppMode::Dev, true);
        c.dev_capable = true;
        c.sidebar_visible = false;
        c.menu_bar_always_visible = true;

        let menus = menu_bar_spec(c);
        let view = menus.iter().find(|m| m.id == "menu-view").unwrap();

        let checked_of = |cmd: MenuCommand| {
            view.entries.iter().find_map(|e| match e {
                MenuEntry::Command {
                    command, checked, ..
                } if *command == cmd => Some(*checked),
                _ => None,
            })
        };

        assert_eq!(checked_of(MenuCommand::ToggleSidebar), Some(Some(false)));
        assert_eq!(checked_of(MenuCommand::ToggleMenuBar), Some(Some(true)));
    }

    // SDTEST-1204 — entry ids are used as GPUI ElementIds; a duplicate makes
    // two rows share hover/click state. Guard the whole bar, in every mode.
    #[test]
    fn entry_ids_are_unique_across_the_whole_bar() {
        for (mode, signed_in) in [
            (AppMode::User, false),
            (AppMode::User, true),
            (AppMode::Support, true),
            (AppMode::Dev, true),
        ] {
            let mut c = ctx(mode, signed_in);
            c.dev_capable = true;
            c.has_monique = true;
            c.has_fleet = true;
            c.ai_configured = true;

            let menus = menu_bar_spec(c);
            let mut seen = std::collections::HashSet::new();
            for menu in &menus {
                assert!(seen.insert(menu.id), "duplicate menu id {}", menu.id);
                for entry in &menu.entries {
                    if let MenuEntry::Command { id, .. } = entry {
                        assert!(
                            !["go-dashboard", "go-forwards", "go-server-sync", "go-sites"]
                                .contains(id),
                            "retired tool is still offered in {mode:?}: {id}"
                        );
                        assert!(
                            seen.insert(id),
                            "duplicate entry id {id} in {mode:?}/{signed_in}"
                        );
                    }
                }
            }
        }
    }

    // SDTEST-3187 — the Dock left the titlebar; the Go menu carries it,
    // and only when the Dock can actually open.
    #[test]
    fn sdtest_3187_go_menu_offers_the_dock_only_when_available() {
        let go_ids = |c: MenuBarContext| -> Vec<&'static str> {
            menu_bar_spec(c)
                .into_iter()
                .find(|m| m.id == "menu-go")
                .map(|m| {
                    m.entries
                        .iter()
                        .filter_map(|e| match e {
                            MenuEntry::Command { id, .. } => Some(*id),
                            _ => None,
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut c = ctx(AppMode::Dev, true);
        assert!(!go_ids(c).contains(&"go-ai-dock"));
        c.ai_dock = true;
        assert_eq!(go_ids(c).last(), Some(&"go-ai-dock"));
        let mut user = ctx(AppMode::User, true);
        user.ai_dock = true;
        assert_eq!(go_ids(user).last(), Some(&"go-ai-dock"));
    }

    // SDTEST-1920 — the checked row is the anchor the bounded Menu scrolls
    // into view on open. Exactly the current Dev destination may be marked;
    // otherwise a bottom destination such as Bext Cloud remains off-screen.
    #[test]
    fn dev_go_marks_only_the_current_destination() {
        let mut c = ctx(AppMode::Dev, true);
        c.dev_capable = true;
        c.has_monique = true;
        c.has_fleet = true;
        c.active_go = Some(MenuCommand::GoBextCloud);

        let menus = menu_bar_spec(c);
        let go = menus.iter().find(|menu| menu.id == "menu-go").unwrap();
        let checked: Vec<_> = go
            .entries
            .iter()
            .filter_map(|entry| match entry {
                MenuEntry::Command {
                    command,
                    checked: Some(true),
                    ..
                } => Some(*command),
                _ => None,
            })
            .collect();

        assert_eq!(checked, vec![MenuCommand::GoBextCloud]);
    }

    // SDTEST-2785 — responsive menu preserves every authorized command and its metadata.
    #[test]
    fn compact_menu_preserves_commands_shortcuts_and_capability_gates() {
        assert!(compact_menu_bar(620.0));
        assert!(!compact_menu_bar(1000.0));
        // A 1240px viewport at 2x text scale has the same logical budget.
        assert!(compact_menu_bar(1240.0 / 2.0));
        for mode in [AppMode::User, AppMode::Support, AppMode::Dev] {
            for signed_in in [false, true] {
                let mut context = ctx(mode, signed_in);
                context.dev_capable = signed_in && mode == AppMode::Dev;
                context.has_monique = true;
                context.has_fleet = true;
                context.ai_configured = true;
                context.active_go = Some(MenuCommand::GoFleet);
                // Build labels once: other tests may change the global locale.
                // Compare the actual presentation transform on identical input.
                let full = menu_bar_spec(context);
                let compact = present_menu_specs(full.clone(), true);
                assert_eq!(compact.len(), 1);
                let only_commands = |menus: &[MenuSpec]| {
                    menus
                        .iter()
                        .flat_map(|menu| menu.entries.iter())
                        .filter(|entry| matches!(entry, MenuEntry::Command { .. }))
                        .cloned()
                        .collect::<Vec<_>>()
                };
                assert_eq!(only_commands(&compact), only_commands(&full));
                assert_eq!(
                    compact[0]
                        .entries
                        .iter()
                        .filter(|entry| matches!(entry, MenuEntry::Section { .. }))
                        .count(),
                    full.len()
                );
                assert_eq!(commands(&compact).contains(&MenuCommand::About), signed_in);
                assert!(commands(&compact).contains(&MenuCommand::Documentation));
            }
        }
    }

    // SDTEST-1205 — `accel` renders bindings the way the platform spells
    // them, from the same `secondary-…` vocabulary `actions.rs` binds with.
    #[test]
    fn accel_renders_platform_modifiers() {
        let secondary = if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        };
        assert_eq!(
            crate::shortcut_reference::display_accelerator("secondary-k"),
            format!("{secondary}+K")
        );
        assert_eq!(
            crate::shortcut_reference::display_accelerator("secondary-shift-p"),
            format!("{secondary}+Shift+P")
        );
        assert_eq!(
            crate::shortcut_reference::display_accelerator("ctrl-shift-tab"),
            "Ctrl+Shift+Tab"
        );
    }
}
