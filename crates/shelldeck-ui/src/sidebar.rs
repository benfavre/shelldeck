use crate::scale::px;
use gpui::prelude::*;
use gpui::*;

use adabraka_ui::components::input::{Input, InputSize, InputState};

use adabraka_ui::prelude::*;
use shelldeck_core::models::connection::{Connection, ConnectionStatus};
use std::collections::HashMap;
use uuid::Uuid;

use crate::command_palette::fuzzy_match;
use crate::icons::lucide_icon;
use crate::t;
use crate::theme::ShellDeckColors;

struct SidebarTooltip {
    label: SharedString,
}

impl Render for SidebarTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let font_family = use_theme().tokens.font_family.clone();
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(ShellDeckColors::border())
            .bg(ShellDeckColors::bg_surface())
            .shadow_md()
            .text_size(px(11.0))
            .font_family(font_family)
            .text_color(ShellDeckColors::text_primary())
            .whitespace_nowrap()
            .child(self.label.clone())
    }
}

/// Pure helper: whether a connection passes the sidebar's active-site
/// filter. Extracted from `SidebarView::conn_matches_site` so unit tests
/// don't need a GPUI `Context` to exercise the contract.
///
/// - `None` filter: everything passes.
/// - `Some(active)` filter: the connection passes iff it is bound to
///   `active` OR it is unbound (`conn_site_id.is_none()`) — the "manual /
///   ssh-config / cloud-without-site connections always show" rule from
///   AGENTS.md § 7.
fn conn_matches_site_filter(site_filter: Option<Uuid>, conn_site_id: Option<Uuid>) -> bool {
    match site_filter {
        None => true,
        Some(active) => conn_site_id == Some(active) || conn_site_id.is_none(),
    }
}

fn connection_matches_search(conn: &Connection, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let q = query.to_lowercase();
    fuzzy_match(conn.display_name(), &q)
        || fuzzy_match(&conn.hostname, &q)
        || fuzzy_match(&conn.user, &q)
        || conn.group.as_deref().is_some_and(|g| fuzzy_match(g, &q))
        || conn.tags.iter().any(|tag| fuzzy_match(tag, &q))
}

/// Returns indices of matched characters in haystack for a fuzzy needle.
fn fuzzy_match_indices(haystack: &str, needle: &str) -> Option<Vec<usize>> {
    let haystack_lower: Vec<char> = haystack.to_lowercase().chars().collect();
    let needle_lower: Vec<char> = needle.to_lowercase().chars().collect();
    let mut indices = Vec::with_capacity(needle_lower.len());
    let mut hi = 0;
    for &nc in &needle_lower {
        loop {
            if hi >= haystack_lower.len() {
                return None;
            }
            if haystack_lower[hi] == nc {
                indices.push(hi);
                hi += 1;
                break;
            }
            hi += 1;
        }
    }
    Some(indices)
}

/// Render text with highlighted character indices.
fn render_highlighted_text(
    text: &str,
    matched_indices: &[usize],
    base_size: f32,
    base_color: Hsla,
    highlight_color: Hsla,
) -> Div {
    let chars: Vec<char> = text.chars().collect();
    let mut container = div()
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap();
    let mut i = 0;
    while i < chars.len() {
        let is_match = matched_indices.contains(&i);
        // Batch consecutive chars of the same highlight state
        let start = i;
        while i < chars.len() && matched_indices.contains(&i) == is_match {
            i += 1;
        }
        let segment: String = chars[start..i].iter().collect();
        if is_match {
            container = container.child(
                div()
                    .text_color(highlight_color)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(base_size))
                    .child(segment),
            );
        } else {
            container = container.child(
                div()
                    .text_color(base_color)
                    .text_size(px(base_size))
                    .child(segment),
            );
        }
    }
    container
}

/// Width of the VS Code style activity rail, in **real** pixels.
///
/// Deliberately absolute, like the panel width right below it: the terminal
/// grid is sized against the sidebar's total width, so a rail that grew with
/// the UI scale would need that scale threaded through every consumer. The
/// icons inside it are pinned to real pixels for the same reason — a rem-sized
/// glyph would outgrow a fixed 48px rail at 2× and collide with its edges
/// (`.agents/spacing.md`).
pub const RAIL_WIDTH: f32 = 48.0;

/// Pure helper: total horizontal space the sidebar occupies.
///
/// Extracted from [`SidebarView::total_width`] so the arithmetic the terminal
/// grid depends on can be tested without a GPUI `Context` — same reasoning as
/// `conn_matches_site_filter` above.
///
/// - `panel_collapsed`: the panel is hidden (Cmd/Ctrl+B).
/// - `section_has_panel`: the selected activity has contextual rows at all.
///   An activity without one hides the panel even when it is not collapsed,
///   so the terminal must be offset by the rail alone.
fn sidebar_total_width(panel_collapsed: bool, section_has_panel: bool, panel_width: f32) -> f32 {
    // The rail is unconditional — there is no state in which the Dev sidebar
    // has no navigation surface.
    let rail = RAIL_WIDTH;
    let panel = if panel_collapsed || !section_has_panel {
        0.0
    } else {
        panel_width
    };
    rail + panel
}

/// One row in the contextual panel below a rail activity.
///
/// Every non-Connections activity feeds the panel through this shape rather
/// than growing its own renderer: the panel is a *list of things you can jump
/// to*, and that is the same widget whatever the activity. Connections keeps
/// its bespoke renderer (groups, pins, per-row hover actions, site badges).
#[derive(Debug, Clone, PartialEq)]
pub struct PanelItem {
    pub id: Uuid,
    pub label: String,
    /// Secondary line — host, path, port pair, timestamp. Optional.
    pub detail: Option<String>,
    /// Lucide slug from the bundled subset (`.agents/icons.md`).
    pub icon: &'static str,
    /// Currently selected / open — renders like the active rail item.
    pub is_active: bool,
    /// Live: connected session, running forward, unsaved buffer. Renders a
    /// success-tinted dot.
    pub is_live: bool,
}

/// Navigation sections in the sidebar
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarSection {
    Connections,
    Workspaces,
    Terminals,
    Agents,
    Scripts,
    PortForwards,
    ServerSync,
    Sites,
    Recent,
    FileEditor,
    MoniqueConsole,
    Fleet,
    BextCloud,
    Automations,
    /// Inklura support tickets, shown in Dev with the Support console.
    Support,
    /// Inklura requests (« Demandes »), same console on its Requests tab.
    Requests,
    Settings,
}

impl SidebarSection {
    /// The activities that earn a slot in the rail, in order.
    ///
    /// Deliberately *not* every section: an activity bar lists places with a
    /// contextual panel behind them. Monique, Fleet and bext Cloud are
    /// destinations, not activities — they are reached from the Aller menu and
    /// the command palette. `Settings` is excluded here because the rail pins
    /// it separately at the bottom.
    pub fn rail_activities() -> &'static [SidebarSection] {
        &[
            SidebarSection::Agents,
            SidebarSection::Terminals,
            SidebarSection::Scripts,
            SidebarSection::Automations,
            SidebarSection::Recent,
            SidebarSection::FileEditor,
        ]
    }

    /// Legacy identifiers remain accepted internally, but these tools are retired
    /// from the product. Keep this separate from account/role authorization.
    pub fn is_retired(&self) -> bool {
        matches!(
            self,
            Self::Connections | Self::PortForwards | Self::ServerSync | Self::Sites
        )
    }

    /// The staff group of the rail (Support console tickets and requests),
    /// shown below the activities only to accounts that may use Support.
    pub fn rail_support_activities() -> &'static [SidebarSection] {
        &[SidebarSection::Support, SidebarSection::Requests]
    }

    /// Starts the secondary/tool group in the compact activity rail.
    pub fn starts_rail_tool_group(&self) -> bool {
        matches!(self, SidebarSection::Recent)
    }

    /// Whether this activity backs its rail icon with a contextual panel.
    ///
    /// `false` means selecting it switches the main view and collapses the
    /// panel, so the view gets the full width instead of sitting next to a
    /// list that has nothing to say.
    ///
    /// **Le critère est unique : le panneau montre-t-il quelque chose que sa
    /// propre vue ne montre pas ?** Sinon il coûte 250 px de navigation
    /// dupliquée avant le premier pixel de contenu. La première version du rail
    /// donnait un panneau à sept activités sur huit, et cinq d'entre eux
    /// répétaient la liste que la vue affichait déjà juste à côté — Scripts en
    /// donnait le cas d'école, six lignes identiques côte à côte.
    pub fn has_panel(&self) -> bool {
        match self {
            // Aucune vue principale ne liste les hôtes : le panneau est la
            // seule navigation vers eux, groupes et épingles compris.
            SidebarSection::Connections => true,
            SidebarSection::Workspaces => false,
            // Le panneau listait les sites du locataire Manage pendant que la
            // vue annonçait « Aucun site détecté » : deux collections
            // différentes sous un seul mot, côte à côte. L'activité porte sur
            // les sites *détectés* par un scan de serveurs ; les sites Manage
            // ont déjà leur propre sélecteur dans la barre de titre et leur
            // entrée « Changer de site actif » dans la palette.
            SidebarSection::Sites => false,
            // La vue porte déjà sa propre barre d'onglets, avec les mêmes
            // sessions et le même état actif.
            SidebarSection::Terminals => false,
            // L'éditeur de scripts a sa colonne de liste, avec recherche et
            // filtres par catégorie que le panneau n'a pas.
            SidebarSection::Scripts => false,
            // La vue a le tableau complet et la carte des tunnels.
            SidebarSection::PortForwards => false,
            // La vue a la recherche et onze pastilles de filtre sur les mêmes
            // entrées.
            SidebarSection::Recent => false,
            // La vue a la barre d'onglets des tampons ouverts *et* l'arbre de
            // fichiers ; le panneau ajoutait une troisième colonne.
            SidebarSection::FileEditor => false,
            // Écran plein cadre, sans liste.
            SidebarSection::ServerSync => false,
            // Console plein cadre : la cible, le fournisseur et l'accès sont
            // choisis dans ses propres sélecteurs, pas dans une liste.
            SidebarSection::Agents => false,
            _ => false,
        }
    }

    /// Localized empty-state line for an activity whose panel has no rows yet.
    pub fn empty_hint(&self) -> String {
        match self {
            SidebarSection::Terminals => t!("sidebar.empty.terminals"),
            SidebarSection::Scripts => t!("sidebar.empty.scripts"),
            SidebarSection::PortForwards => t!("sidebar.empty.port_forwards"),
            SidebarSection::Sites => t!("sidebar.empty.sites"),
            SidebarSection::Recent => t!("sidebar.empty.recent"),
            SidebarSection::FileEditor => t!("sidebar.empty.editor"),
            _ => t!("sidebar.empty.generic"),
        }
        .to_string()
    }

    /// Lucide slug for the Dev sidebar nav row (see `icons/lucide/` inventory).
    pub fn lucide_icon(&self) -> &'static str {
        match self {
            SidebarSection::Connections => "server",
            SidebarSection::Workspaces => "layout-dashboard",
            SidebarSection::Terminals => "terminal",
            SidebarSection::Agents => "bot",
            SidebarSection::Scripts => "scroll-text",
            SidebarSection::PortForwards => "arrow-left-right",
            SidebarSection::ServerSync => "refresh-cw",
            SidebarSection::Sites => "globe",
            SidebarSection::Recent => "clock",
            SidebarSection::FileEditor => "pencil",
            SidebarSection::MoniqueConsole => "cpu",
            SidebarSection::Fleet => "box",
            SidebarSection::BextCloud => "cloud",
            SidebarSection::Automations => "calendar",
            SidebarSection::Support => "life-buoy",
            SidebarSection::Requests => "tag",
            SidebarSection::Settings => "settings",
        }
    }

    pub fn label(&self) -> String {
        match self {
            SidebarSection::Connections => t!("sidebar.nav.connections"),
            SidebarSection::Workspaces => t!("sidebar.nav.workspaces"),
            SidebarSection::Terminals => t!("sidebar.nav.terminals"),
            SidebarSection::Agents => t!("sidebar.nav.agents"),
            SidebarSection::Scripts => t!("sidebar.nav.scripts"),
            SidebarSection::PortForwards => t!("sidebar.nav.port_forwards"),
            SidebarSection::ServerSync => t!("sidebar.nav.server_sync"),
            SidebarSection::Sites => t!("sidebar.nav.sites"),
            SidebarSection::Recent => t!("sidebar.nav.recent"),
            SidebarSection::FileEditor => t!("sidebar.nav.editor"),
            SidebarSection::MoniqueConsole => t!("sidebar.nav.monique"),
            SidebarSection::Fleet => t!("sidebar.nav.fleet"),
            SidebarSection::BextCloud => t!("sidebar.nav.bext"),
            SidebarSection::Automations => t!("automations.title"),
            SidebarSection::Support => t!("sidebar.nav.support"),
            SidebarSection::Requests => t!("sidebar.nav.requests"),
            SidebarSection::Settings => t!("sidebar.nav.settings"),
        }
        .to_string()
    }
}

/// Direct-child index used by the rail's [`ScrollHandle`]. The tool-group
/// divider participates in layout, so sections after it are shifted by one.
fn rail_scroll_child_index(section: SidebarSection) -> Option<usize> {
    let mut child_index = 0;
    for &candidate in SidebarSection::rail_activities() {
        if candidate.starts_rail_tool_group() {
            child_index += 1;
        }
        if candidate == section {
            return Some(child_index);
        }
        child_index += 1;
    }
    None
}

/// Events emitted by the sidebar
#[derive(Debug, Clone)]
pub enum SidebarEvent {
    ConnectionSelected(Uuid),
    ConnectionConnect(Uuid),
    ConnectionEdit(Uuid),
    ConnectionDelete(Uuid),
    ConnectionPinToggled(Uuid),
    /// Manage the bext instance behind this connection (loopback site SDK).
    ConnectionManageBext(Uuid),
    /// Open the row's kebab (⋮) action menu at the given window position.
    OpenConnectionMenu {
        conn_id: Uuid,
        position: Point<Pixels>,
    },
    AddConnection,
    SectionChanged(SidebarSection),
    QuickConnect,
    WidthChanged(f32),
    /// A row in a contextual panel was clicked. The workspace decides what
    /// "select" means per activity (focus a terminal tab, open a script, jump
    /// to a forward, …) — the sidebar only reports which row in which
    /// activity.
    PanelItemSelected {
        section: SidebarSection,
        id: Uuid,
    },
}

pub struct SidebarView {
    connections: Vec<Connection>,
    pinned_connections: Vec<Uuid>,
    selected_connection: Option<Uuid>,
    active_section: SidebarSection,
    collapsed: bool,
    width: f32,
    /// Whether the user is currently dragging the resize handle.
    resizing: bool,
    /// Number of open terminal tabs (shown as badge)
    terminal_tab_count: usize,
    /// The signed-in account may use the Support console: the rail shows
    /// its Support and Requests group.
    support_rail: bool,
    /// Host search query
    search_state: Entity<InputState>,
    /// Cached snapshot of the current input value (used by `conn_matches_search`
    /// and highlight helpers). Kept in sync with `search_state` via the Input
    /// widget's `on_change` callback.
    search_query: String,
    /// Active Inklura Manage site filter. `Some(id)` hides connections bound to
    /// a *different* site (unbound connections always show); `None` = all sites.
    site_filter: Option<Uuid>,
    /// Whether the Monique console nav entry should be shown (config present).
    monique_available: bool,
    /// Whether the Monique fleet nav entry should be shown (Dev + signed in).
    fleet_available: bool,
    /// Contextual panel rows per activity, pushed by the workspace. Keyed by
    /// section so the panel can render whichever activity is selected without
    /// the workspace having to re-push on every switch.
    panel_items: HashMap<SidebarSection, Vec<PanelItem>>,
    /// Scroll state for the activity group only. The brand and Settings live
    /// outside this viewport so both remain reachable at minimum height.
    rail_scroll: ScrollHandle,
    focus_handle: FocusHandle,
}

impl SidebarView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            connections: Vec::new(),
            pinned_connections: Vec::new(),
            selected_connection: None,
            active_section: SidebarSection::Agents,
            collapsed: false,
            width: 260.0,
            resizing: false,
            terminal_tab_count: 0,
            support_rail: false,
            search_state: cx.new(InputState::new),
            search_query: String::new(),
            site_filter: None,
            monique_available: false,
            fleet_available: false,
            panel_items: HashMap::new(),
            rail_scroll: ScrollHandle::new(),
            focus_handle: cx.focus_handle(),
        }
    }

    /// Whether the current activity actually renders its contextual rows.
    pub fn has_visible_panel(&self) -> bool {
        !self.collapsed && self.active_section.has_panel()
    }

    /// Replace the contextual panel rows for one activity.
    pub fn set_panel_items(&mut self, section: SidebarSection, items: Vec<PanelItem>) {
        self.panel_items.insert(section, items);
    }

    /// Rows currently held for an activity.
    pub fn panel_items(&self, section: SidebarSection) -> &[PanelItem] {
        self.panel_items
            .get(&section)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Show/hide the Monique console nav entry (Dev mode + config present).
    pub fn set_monique_available(&mut self, available: bool) {
        self.monique_available = available;
    }

    /// Show/hide the Monique fleet nav entry (Dev mode + signed in).
    pub fn set_fleet_available(&mut self, available: bool) {
        self.fleet_available = available;
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    /// Total horizontal space the sidebar occupies: the activity rail (unless
    /// hidden) plus the panel (unless collapsed).
    ///
    /// This — not [`Self::width`], which is the panel alone — is what the
    /// terminal grid must be offset by. Kept as one function so the rail and
    /// panel can never disagree about the total.
    pub fn total_width(&self) -> f32 {
        sidebar_total_width(self.collapsed, self.active_section.has_panel(), self.width)
    }

    /// Width of the rail alone (0 when hidden). Used by the resize drag to
    /// convert a window-space mouse X into a panel width.
    pub fn rail_offset(&self) -> f32 {
        RAIL_WIDTH
    }

    pub fn is_resizing(&self) -> bool {
        self.resizing
    }

    pub fn set_width(&mut self, width: f32) {
        self.width = width.clamp(180.0, 400.0);
    }

    pub fn stop_resizing(&mut self) {
        self.resizing = false;
    }

    pub fn set_connections(&mut self, connections: Vec<Connection>) {
        self.connections = connections;
    }

    pub fn set_pinned_connections(&mut self, pinned_connections: Vec<Uuid>) {
        self.pinned_connections = pinned_connections;
    }

    /// Highlight a connection in the Connections section without opening an
    /// SSH session. Used by the `shelldeck://open/connection/<uuid>` deep
    /// link so a link can point the user at a connection without connecting.
    pub fn focus_connection(&mut self, id: Uuid) {
        self.selected_connection = Some(id);
    }

    /// Set the active-site filter. `Some(id)` scopes the list to that site
    /// (plus unbound connections); `None` shows every site.
    pub fn set_site_filter(&mut self, site_filter: Option<Uuid>) {
        self.site_filter = site_filter;
    }

    /// Whether `conn` passes the active-site filter: no filter, an exact site
    /// match, or an unbound connection (manual / ssh / cloud-without-site).
    fn conn_matches_site(&self, conn: &Connection) -> bool {
        conn_matches_site_filter(self.site_filter, conn.site_id)
    }

    /// Show or hide the Support/Requests group of the rail.
    pub fn set_support_rail(&mut self, visible: bool) {
        self.support_rail = visible;
    }

    pub fn support_rail(&self) -> bool {
        self.support_rail
    }

    pub fn set_terminal_tab_count(&mut self, count: usize) {
        self.terminal_tab_count = count;
    }

    pub fn set_active_section(&mut self, section: SidebarSection) {
        if section.is_retired() {
            return;
        }
        let section = if section == SidebarSection::Workspaces {
            SidebarSection::Agents
        } else {
            section
        };
        self.active_section = section;
        if let Some(index) = rail_scroll_child_index(section) {
            self.rail_scroll.scroll_to_item(index);
        }
    }

    pub fn toggle_collapsed(&mut self) {
        self.collapsed = !self.collapsed;
    }

    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    /// One icon button in the activity rail. Shows the section label as a
    /// hover tooltip, since the rail has no room for text.
    fn render_rail_item(
        &self,
        section: SidebarSection,
        count: Option<usize>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_active = self.active_section == section;
        let icon = section.lucide_icon();
        let label: SharedString = section.label().into();
        let icon_color = if is_active {
            ShellDeckColors::primary()
        } else {
            ShellDeckColors::text_muted()
        };

        // Real pixels throughout: see RAIL_WIDTH. The 32px hit target inside a
        // 48px rail leaves 8px of breathing room on each side.
        let mut item = div()
            .id(ElementId::from(SharedString::from(format!(
                "rail-{section:?}"
            ))))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .size(gpui::px(32.0))
            .rounded(gpui::px(8.0))
            .cursor_pointer()
            .tooltip(move |_, cx| {
                cx.new(|_| SidebarTooltip {
                    label: label.clone(),
                })
                .into()
            })
            .on_click(cx.listener(move |this, _event: &ClickEvent, _window, cx| {
                this.active_section = section;
                if let Some(index) = rail_scroll_child_index(section) {
                    this.rail_scroll.scroll_to_item(index);
                }
                cx.emit(SidebarEvent::SectionChanged(section));
                cx.notify();
            }))
            .child(lucide_icon(icon, 18.0, icon_color));

        if is_active {
            item = item
                .bg(ShellDeckColors::primary().opacity(0.20))
                .border_1()
                .border_color(ShellDeckColors::primary().opacity(0.32));
            // Active marker on the left edge, VS Code style. Inset vertically
            // so it reads as a marker rather than a full-height divider.
            item = item.child(
                div()
                    .absolute()
                    .left(gpui::px(-8.0))
                    .top(gpui::px(6.0))
                    .bottom(gpui::px(6.0))
                    .w(gpui::px(3.0))
                    .rounded(gpui::px(1.5))
                    .bg(ShellDeckColors::primary()),
            );
        } else {
            item = item.hover(|el| el.bg(ShellDeckColors::hover_bg()));
        }

        // Count badge, VS Code style. Carries the connected-host and open-tab
        // counts the in-panel nav rows used to show, so collapsing to the rail
        // is not an information loss.
        if let Some(count) = count.filter(|c| *c > 0) {
            let label = if count > 99 {
                "99+".to_string()
            } else {
                count.to_string()
            };
            item = item.child(
                div()
                    .absolute()
                    .top(gpui::px(-2.0))
                    .right(gpui::px(-2.0))
                    .min_w(gpui::px(15.0))
                    .h(gpui::px(15.0))
                    .px(gpui::px(3.0))
                    .rounded(gpui::px(7.5))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(ShellDeckColors::primary())
                    .text_size(gpui::px(9.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(ShellDeckColors::bg_primary())
                    .child(label),
            );
        }
        item
    }

    /// The always-on activity rail: every nav section as an icon, with
    /// Settings pinned to the bottom.
    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let connected_count = self
            .connections
            .iter()
            .filter(|c| matches!(c.status, ConnectionStatus::Connected))
            .count();

        let mut activities = div()
            .id("sidebar-rail-activities")
            .flex()
            .flex_col()
            .flex_grow()
            .min_h(gpui::px(0.0))
            .w_full()
            .items_center()
            .gap(gpui::px(4.0))
            .overflow_y_scroll()
            .track_scroll(&self.rail_scroll);
        for &section in SidebarSection::rail_activities() {
            if section.starts_rail_tool_group() {
                activities = activities.child(
                    div()
                        .w(gpui::px(20.0))
                        .h(gpui::px(1.0))
                        .my(gpui::px(3.0))
                        .bg(ShellDeckColors::border()),
                );
            }
            // Badges come from the activity's own data, so a section with
            // nothing to count simply has none.
            let count = match section {
                SidebarSection::Connections => Some(connected_count),
                SidebarSection::Terminals => Some(self.terminal_tab_count),
                _ => None,
            };
            activities = activities.child(self.render_rail_item(section, count, cx));
        }
        if self.support_rail {
            activities = activities.child(
                div()
                    .w(gpui::px(20.0))
                    .h(gpui::px(1.0))
                    .my(gpui::px(3.0))
                    .bg(ShellDeckColors::border()),
            );
            for &section in SidebarSection::rail_support_activities() {
                activities = activities.child(self.render_rail_item(section, None, cx));
            }
        }

        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .w(gpui::px(RAIL_WIDTH))
            .h_full()
            .py(gpui::px(8.0))
            .bg(ShellDeckColors::bg_sidebar())
            .border_r_1()
            .border_color(ShellDeckColors::border())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_grow()
                    .items_center()
                    .gap(gpui::px(8.0))
                    .min_h(gpui::px(0.0))
                    .w_full()
                    .overflow_hidden()
                    .child(
                        div()
                            .flex_shrink_0()
                            .child(crate::brand::brand_mark_abs(18.0, 18.0)),
                    )
                    .child(activities),
            )
            .child(self.render_rail_item(SidebarSection::Settings, None, cx))
    }

    /// One row of a contextual panel. Deliberately shaped like a connection
    /// row (same paddings, same icon-then-label-then-status order) so the
    /// panel does not visually re-invent itself per activity —
    /// `.agents/ui-components.md` § Harmonization.
    fn render_panel_item(
        &self,
        section: SidebarSection,
        item: &PanelItem,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let id = item.id;
        let icon_color = if item.is_active {
            ShellDeckColors::primary()
        } else {
            ShellDeckColors::text_muted()
        };

        let mut row = div()
            .id(ElementId::from(SharedString::from(format!(
                "panel-{section:?}-{id}"
            ))))
            .flex()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .min_w(px(0.0))
            .overflow_hidden()
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .on_click(cx.listener(move |_this, _event: &ClickEvent, _window, cx| {
                cx.emit(SidebarEvent::PanelItemSelected { section, id });
                cx.notify();
            }))
            .child(lucide_icon(item.icon, 14.0, icon_color));

        if item.is_active {
            row = row
                .bg(ShellDeckColors::primary().opacity(0.15))
                .text_color(ShellDeckColors::primary());
        } else {
            row = row
                .text_color(ShellDeckColors::text_primary())
                .hover(|el| el.bg(ShellDeckColors::hover_bg()));
        }

        // Label + optional detail share one shrinking column; only this column
        // shrinks, so long paths never push the status dot off the row
        // (`.agents/overflow.md`).
        let mut text_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .child(
                div()
                    .text_size(px(12.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(item.label.clone()),
            );
        if let Some(detail) = &item.detail {
            text_col = text_col.child(
                div()
                    .text_size(px(10.0))
                    .text_color(ShellDeckColors::text_muted())
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(detail.clone()),
            );
        }
        row = row.child(text_col);

        if item.is_live {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .size(px(6.0))
                    .rounded_full()
                    .bg(ShellDeckColors::success()),
            );
        }
        row
    }

    /// The contextual panel body for the selected activity: the bespoke
    /// connection list for Connections, a generic `PanelItem` list otherwise.
    fn render_panel_body(&self, cx: &mut Context<Self>) -> Div {
        let section = self.active_section;
        let items = self.panel_items(section);

        let mut list = div().flex().flex_col().gap(px(1.0)).px(px(4.0)).py(px(4.0));

        if items.is_empty() {
            return list.child(
                div()
                    .px(px(10.0))
                    .py(px(12.0))
                    .text_size(px(11.0))
                    .text_color(ShellDeckColors::text_muted())
                    .child(section.empty_hint()),
            );
        }
        for item in items {
            list = list.child(self.render_panel_item(section, item, cx));
        }
        list
    }

    fn render_section_header(label: &str) -> impl IntoElement {
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .w_full()
            .overflow_hidden()
            .px(px(12.0))
            .py(px(4.0))
            .mt(px(8.0))
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(ShellDeckColors::text_muted())
                    .font_weight(FontWeight::BOLD)
                    .whitespace_nowrap()
                    .child(label.to_uppercase()),
            )
    }

    fn conn_matches_search(&self, conn: &Connection) -> bool {
        connection_matches_search(conn, &self.search_query)
    }

    fn render_search_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // Real adabraka `Input` — cursor, selection, Ctrl+C/V/X, built-in
        // clear button. The magnifying-glass prefix keeps the affordance we
        // had with the fake-input version.
        let input = Input::new(&self.search_state)
            .size(InputSize::Sm)
            .placeholder(t!("sidebar.filter_placeholder").to_string())
            .clearable(true)
            .prefix(
                svg()
                    .path("icons/lucide/search.svg")
                    .size(px(12.0))
                    .flex_shrink_0()
                    .text_color(ShellDeckColors::text_muted()),
            )
            .on_change({
                let entity = cx.entity();
                move |value, cx| {
                    entity.update(cx, |this, cx| {
                        this.search_query = value.to_string();
                        cx.notify();
                    });
                }
            });

        div().flex_shrink_0().px(px(8.0)).py(px(6.0)).child(input)
    }

    fn render_connection_item_highlighted(
        &self,
        connection: &Connection,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_selected = self.selected_connection == Some(connection.id);
        let conn_id = connection.id;
        let is_pinned = self.pinned_connections.contains(&conn_id);
        let status_color = match &connection.status {
            ConnectionStatus::Connected => ShellDeckColors::status_connected(),
            ConnectionStatus::Connecting => ShellDeckColors::warning(),
            ConnectionStatus::Disconnected => ShellDeckColors::status_disconnected(),
            ConnectionStatus::Error(_) => ShellDeckColors::status_error(),
        };

        let group_name = SharedString::from(format!("conn-group-{}", conn_id));

        // Compute highlight indices
        let name = connection.display_name().to_string();
        let conn_str = connection.connection_string();
        let name_indices = if !self.search_query.is_empty() {
            fuzzy_match_indices(&name, &self.search_query).unwrap_or_default()
        } else {
            vec![]
        };
        let conn_str_indices = if !self.search_query.is_empty() {
            fuzzy_match_indices(&conn_str, &self.search_query).unwrap_or_default()
        } else {
            vec![]
        };

        // Kebab button — faint hint always visible so the affordance is
        // discoverable, brightens on row hover. Click opens a dropdown at the
        // click position with SSH/Edit/bext/Delete.
        let pin_tooltip = if is_pinned {
            t!("sidebar.unpin_connection").to_string()
        } else {
            t!("sidebar.pin_connection").to_string()
        };
        let pin_button = div()
            .id(ElementId::from(SharedString::from(format!(
                "conn-pin-{conn_id}"
            ))))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .w(px(22.0))
            .h(px(22.0))
            .rounded(px(4.0))
            .text_color(if is_pinned {
                ShellDeckColors::primary()
            } else {
                ShellDeckColors::text_muted()
            })
            .opacity(if is_pinned { 1.0 } else { 0.0 })
            .group_hover(group_name.clone(), |el| el.opacity(1.0))
            .cursor_pointer()
            .hover(|el| el.bg(ShellDeckColors::hover_bg()))
            .tooltip(move |_, cx| {
                cx.new(|_| SidebarTooltip {
                    label: pin_tooltip.clone().into(),
                })
                .into()
            })
            .on_click(cx.listener(move |_this, _event: &ClickEvent, _window, cx| {
                cx.stop_propagation();
                cx.emit(SidebarEvent::ConnectionPinToggled(conn_id));
            }))
            .child(
                svg()
                    .path("icons/lucide/pin.svg")
                    .size(px(13.0))
                    .text_color(if is_pinned {
                        ShellDeckColors::primary()
                    } else {
                        ShellDeckColors::text_muted()
                    }),
            );

        let action_buttons = div()
            .id(ElementId::from(SharedString::from(format!(
                "conn-kebab-{}",
                conn_id
            ))))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .w(px(22.0))
            .h(px(22.0))
            .mr(px(4.0))
            .rounded(px(4.0))
            .text_size(px(16.0))
            .font_weight(FontWeight::BOLD)
            .text_color(ShellDeckColors::text_muted())
            .opacity(0.35)
            .group_hover(group_name.clone(), |el| el.opacity(1.0))
            .cursor_pointer()
            .hover(|el| {
                el.bg(ShellDeckColors::hover_bg())
                    .text_color(ShellDeckColors::text_primary())
            })
            .on_click(cx.listener(move |_this, event: &ClickEvent, _window, cx| {
                cx.stop_propagation();
                cx.emit(SidebarEvent::OpenConnectionMenu {
                    conn_id,
                    position: event.position(),
                });
            }))
            .child(
                svg()
                    .path("icons/lucide/ellipsis-vertical.svg")
                    .size(px(14.0))
                    .text_color(ShellDeckColors::text_muted()),
            );

        let mut row = div()
            .group(group_name)
            .flex()
            .flex_shrink_0()
            .items_center()
            .w_full()
            .overflow_hidden()
            .rounded(px(4.0))
            .when(is_selected, |el| el.bg(ShellDeckColors::selected_bg()))
            .hover(|el| el.bg(ShellDeckColors::hover_bg()));

        // Name/conn string with highlighting
        let name_el = if !name_indices.is_empty() {
            render_highlighted_text(
                &name,
                &name_indices,
                13.0,
                ShellDeckColors::text_primary(),
                ShellDeckColors::primary(),
            )
            .font_weight(FontWeight::MEDIUM)
        } else {
            div()
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(13.0))
                .text_color(ShellDeckColors::text_primary())
                .font_weight(FontWeight::MEDIUM)
                .child(name)
        };

        let conn_str_el = if !conn_str_indices.is_empty() {
            render_highlighted_text(
                &conn_str,
                &conn_str_indices,
                11.0,
                ShellDeckColors::text_muted(),
                ShellDeckColors::primary(),
            )
        } else {
            div()
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(px(11.0))
                .text_color(ShellDeckColors::text_muted())
                .child(conn_str)
        };

        // Name line: the name plus an optional Manage-site badge.
        let mut name_row = div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .min_w(px(0.0))
            .overflow_hidden()
            .child(name_el);
        if let Some(label) = connection
            .site_label
            .as_ref()
            .filter(|l| !l.trim().is_empty())
        {
            name_row = name_row.child(
                div()
                    .flex_shrink_0()
                    .px(px(4.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .bg(ShellDeckColors::badge_bg())
                    .text_size(px(9.0))
                    .text_color(ShellDeckColors::text_muted())
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .max_w(px(88.0))
                    .child(label.clone()),
            );
        }

        let content = div()
            .id(ElementId::from(SharedString::from(format!(
                "conn-{}",
                conn_id
            ))))
            .flex()
            .items_center()
            .gap(px(8.0))
            .flex_grow()
            .min_w(px(0.0))
            .overflow_hidden()
            .px(px(12.0))
            .py(px(5.0))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _event: &ClickEvent, _window, cx| {
                this.selected_connection = Some(conn_id);
                cx.emit(SidebarEvent::ConnectionSelected(conn_id));
                cx.notify();
            }))
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded_full()
                    .bg(status_color)
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .flex_grow()
                    .child(name_row)
                    .child(conn_str_el),
            );

        row = row.child(content);
        row = row.child(pin_button);
        row = row.child(action_buttons);
        row
    }
}

impl EventEmitter<SidebarEvent> for SidebarView {}

impl Render for SidebarView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // VS Code layout: an always-on activity rail plus a panel that
        // collapses independently (Cmd/Ctrl+B). There is exactly one
        // navigation surface — the rail — and no way to swap it for another.
        // An activity with no contextual list (Server Sync, and the
        // destinations reachable only from the menu) hides the panel entirely
        // so its main view gets the full width, rather than parking an empty
        // column next to it.
        let panel_visible = self.has_visible_panel();
        let on_connections = self.active_section == SidebarSection::Connections;

        if !panel_visible {
            return div()
                .flex()
                .flex_shrink_0()
                .h_full()
                .id("sidebar-rail-only")
                .child(self.render_rail(cx));
        }

        // Filter connections by search query and the active-site filter.
        let filtered: Vec<&Connection> = self
            .connections
            .iter()
            .filter(|c| self.conn_matches_site(c) && self.conn_matches_search(c))
            .collect();

        // Group filtered connections by group
        let mut grouped: std::collections::BTreeMap<String, Vec<&Connection>> =
            std::collections::BTreeMap::new();
        let mut ungrouped: Vec<&Connection> = Vec::new();

        for conn in &filtered {
            if self.pinned_connections.contains(&conn.id) {
                continue;
            }
            if let Some(ref group) = conn.group {
                grouped.entry(group.clone()).or_default().push(conn);
            } else {
                ungrouped.push(conn);
            }
        }

        // Panel header. With the rail on screen the brand mark already lives
        // there, so the header names the section the panel is showing (VS Code
        // style). With the rail hidden it falls back to the full brand lockup,
        // because that is then the only place it appears.
        //
        // The rail toggle lives here, right-aligned, because it is *sidebar*
        // chrome. It previously sat as a full-width bordered strip immediately
        // above the hosts list, which read as that list's own collapse control
        // — and once the panel became contextual it appeared above every
        // activity, offering to "hide the navigation" from the middle of a
        // list of scripts.
        let header_left = div()
            .flex()
            .flex_1()
            .min_w(px(0.0))
            .items_center()
            .gap(px(10.0))
            .overflow_hidden()
            .child(
                div()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(ShellDeckColors::text_muted())
                    .child(self.active_section.label().to_uppercase()),
            );

        let logo = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .overflow_hidden()
            .px(px(12.0))
            .py(px(10.0))
            .border_b_1()
            .border_color(ShellDeckColors::border())
            .child(header_left);

        // Scrollable host list (fills remaining space, wrapped in scrollable_vertical below).
        // No "HÔTES" header: the panel header already names the active
        // activity, and stacking CONNEXIONS above HÔTES labelled the same list
        // twice.
        let mut host_list = div()
            .flex()
            .flex_col()
            .id("sidebar-host-list")
            .child(self.render_search_bar(cx));

        let pinned: Vec<&Connection> = self
            .pinned_connections
            .iter()
            .filter_map(|id| filtered.iter().copied().find(|conn| conn.id == *id))
            .collect();
        if !pinned.is_empty() {
            host_list = host_list.child(Self::render_section_header(t!("sidebar.pinned").as_ref()));
            for conn in pinned {
                host_list = host_list.child(self.render_connection_item_highlighted(conn, cx));
            }
            if !ungrouped.is_empty() || !grouped.is_empty() {
                host_list = host_list.child(Self::render_section_header(
                    t!("sidebar.other_hosts").as_ref(),
                ));
            }
        }

        // Ungrouped connections (with highlights)
        for conn in &ungrouped {
            host_list = host_list.child(self.render_connection_item_highlighted(conn, cx));
        }

        // Grouped connections (with highlights)
        for (group_name, conns) in &grouped {
            host_list = host_list.child(Self::render_section_header(group_name));
            for conn in conns {
                host_list = host_list.child(self.render_connection_item_highlighted(conn, cx));
            }
        }

        // "No matches" message when filtering yields nothing
        if !self.search_query.is_empty() && filtered.is_empty() {
            host_list = host_list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(16.0))
                    .text_size(px(12.0))
                    .text_color(ShellDeckColors::text_muted())
                    .child(t!("sidebar.no_matches").to_string()),
            );
        }

        // Add connection button (pinned at bottom)
        let add_button = div()
            .id("add-connection-btn")
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w_full()
            .overflow_hidden()
            .px(px(12.0))
            .py(px(8.0))
            .border_t_1()
            .border_color(ShellDeckColors::border())
            .on_click(cx.listener(|_this, _event: &ClickEvent, _window, cx| {
                cx.emit(SidebarEvent::AddConnection);
            }))
            .child(
                Button::new("add-connection", t!("sidebar.add_connection").to_string())
                    .variant(ButtonVariant::Ghost),
            );

        // Invisible resize hit-area overlapping the right border.
        let resize_handle = div()
            .id("sidebar-resize-handle")
            .absolute()
            .right(px(-3.0))
            .top_0()
            .w(px(6.0))
            .h_full()
            .cursor_col_resize()
            .hover(|el| el.bg(ShellDeckColors::primary().opacity(0.4)))
            .when(self.resizing, |el| {
                el.bg(ShellDeckColors::primary().opacity(0.6))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _event: &MouseDownEvent, _window, cx| {
                    this.resizing = true;
                    cx.notify();
                }),
            );

        let root = div()
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            // Real pixels: the terminal's grid_x_offset depends on this exact
            // width, so it must not rem-scale with the rest of the sidebar.
            .w(gpui::px(self.width))
            .h_full()
            .overflow_hidden()
            .bg(ShellDeckColors::bg_sidebar())
            .border_r_1()
            .border_color(ShellDeckColors::border())
            .id("sidebar")
            .track_focus(&self.focus_handle)
            .child(logo);
        // The panel body follows the selected activity. Connections keeps its
        // bespoke list (groups, pins, per-row actions, site badges); every
        // other activity renders its `PanelItem` rows. Without this the panel
        // showed the host list under whatever header was selected — a list
        // that flatly contradicted its own title.
        let body = if on_connections {
            scrollable_vertical(host_list).into_any_element()
        } else {
            scrollable_vertical(self.render_panel_body(cx)).into_any_element()
        };

        let mut panel = root.child(
            // Explicit flex-grow + min_h(0) around the scrollable so the
            // scroll container computes its viewport height correctly and
            // stops clipping the last row above the "+ Add Connection"
            // footer.
            div()
                .flex()
                .flex_col()
                .flex_grow()
                .min_h(px(0.0))
                .overflow_hidden()
                .child(body),
        );
        // "+ Ajouter une connexion" belongs to the Connections activity only.
        if on_connections {
            panel = panel.child(add_button);
        }
        let panel = panel.child(resize_handle);

        div()
            .flex()
            .flex_shrink_0()
            .h_full()
            .id("sidebar-shell")
            .child(self.render_rail(cx))
            .child(panel)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        conn_matches_site_filter, connection_matches_search, fuzzy_match_indices,
        rail_scroll_child_index, sidebar_total_width, RAIL_WIDTH,
    };
    use uuid::Uuid;

    // SDTEST-1025 — search admission must agree with case-insensitive highlights
    // and must consult every advertised connection field.
    #[test]
    fn connection_search_matches_all_fields_case_insensitively() {
        let mut conn = shelldeck_core::models::Connection::new_manual(
            "QA isolated SSH".into(),
            "build.exemple.test".into(),
            "Déploiement".into(),
        );
        conn.group = Some("Production".into());
        conn.tags = vec!["Critical".into()];
        for query in ["QA isolated", "QISS", "BUILD", "DÉP", "PROD", "CRIT", ""] {
            assert!(
                connection_matches_search(&conn, query),
                "missing match: {query}"
            );
        }
        for query in ["missing", "SSHQ", "dèp"] {
            assert!(
                !connection_matches_search(&conn, query),
                "unexpected match: {query}"
            );
        }
        conn.alias.clear();
        assert!(connection_matches_search(&conn, "BUILD"));
    }

    // ── sidebar_total_width ────────────────────────────────────────────

    // SDTEST-1210 — the terminal grid is sized against this number. An error
    // here silently mis-sizes every terminal (wrong cols, wrong wrapping)
    // rather than showing up as a visible layout break.
    #[test]
    fn total_width_is_rail_plus_panel() {
        // Default Dev layout.
        assert_eq!(sidebar_total_width(false, true, 260.0), RAIL_WIDTH + 260.0);
        // Panel collapsed (Cmd+B): the rail stays, which is the whole point of
        // the VS Code layout — a plain 0.0 would put the terminal underneath
        // the rail.
        assert_eq!(sidebar_total_width(true, true, 260.0), RAIL_WIDTH);
    }

    // SDTEST-1211 — a collapsed panel must not leak its width back in, at
    // either end of the resize clamp.
    #[test]
    fn collapsed_panel_width_is_ignored_at_any_size() {
        for width in [180.0, 260.0, 400.0] {
            assert_eq!(sidebar_total_width(true, true, width), RAIL_WIDTH);
        }
    }

    // SDTEST-1213 — an activity with no contextual list hides the panel even
    // when the panel is not collapsed. If the width still counted the panel,
    // the terminal would be offset past a column that is not on screen and
    // every grid would be sized short by the panel width.
    #[test]
    fn activity_without_a_panel_contributes_no_panel_width() {
        assert_eq!(sidebar_total_width(false, false, 260.0), RAIL_WIDTH);
        // Still just the rail when also collapsed — the two reasons to hide
        // the panel must not compound into a negative or a double subtraction.
        assert_eq!(sidebar_total_width(true, false, 260.0), RAIL_WIDTH);
    }

    // SDTEST-1216 — the rail is unconditional: there is no state in which the
    // Dev sidebar renders without a navigation surface. The hide/show-nav
    // toggle was retired in v0.6.3 because hiding the rail swapped in a second
    // navigation UI that had already drifted out of sync with it.
    #[test]
    fn total_width_always_reserves_the_rail() {
        for panel_collapsed in [true, false] {
            for has_panel in [true, false] {
                assert!(
                    sidebar_total_width(panel_collapsed, has_panel, 260.0) >= RAIL_WIDTH,
                    "rail must always be reserved (collapsed={panel_collapsed}, has_panel={has_panel})"
                );
            }
        }
    }

    // SDTEST-1214 — the rail lists activities that have a panel behind them,
    // plus Agents and its supporting tools as main-view-only entries. The
    // destinations reached from the Aller menu must never take a rail slot,
    // and Settings is pinned separately rather than living in the list.
    #[test]
    fn rail_lists_activities_not_destinations() {
        let rail = super::SidebarSection::rail_activities();
        for excluded in [
            super::SidebarSection::Connections,
            super::SidebarSection::Workspaces,
            super::SidebarSection::ServerSync,
            super::SidebarSection::Sites,
            super::SidebarSection::PortForwards,
            super::SidebarSection::MoniqueConsole,
            super::SidebarSection::Fleet,
            super::SidebarSection::BextCloud,
            super::SidebarSection::Settings,
        ] {
            assert!(
                !rail.contains(&excluded),
                "{excluded:?} is a destination, not a rail activity"
            );
        }
        // SDTEST-1702 — un panneau ne se justifie que s'il montre ce que sa
        // propre vue ne montre pas. Cinq activités affichaient la liste que la
        // vue rendait déjà juste à côté ; la liste ci-dessous est donc close et
        // toute addition doit être argumentée dans `has_panel`.
        let with_panel: Vec<_> = rail
            .iter()
            .filter(|section| section.has_panel())
            .copied()
            .collect();
        assert_eq!(
            with_panel,
            Vec::<super::SidebarSection>::new(),
            "seules les activités dont le panneau apporte une information \
             absente de leur vue en gardent un"
        );
    }

    // SDTEST-3074: staff accounts get Support and Requests in the Dev rail,
    // as their own group after the activities: no contextual panel, not
    // retired, icons that ship with the app; hidden until the workspace
    // says the account may use Support.
    #[test]
    fn staff_rail_group_holds_support_and_requests() {
        use super::{SidebarSection, SidebarView};
        use gpui::{AppContext, TestAppContext};
        let group = SidebarSection::rail_support_activities();
        assert_eq!(group, &[SidebarSection::Support, SidebarSection::Requests]);
        let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../shelldeck/assets/icons/lucide");
        for section in group {
            assert!(!SidebarSection::rail_activities().contains(section));
            assert!(!section.has_panel() && !section.is_retired(), "{section:?}");
            assert!(
                icons
                    .join(format!("{}.svg", section.lucide_icon()))
                    .exists(),
                "{section:?} icon missing"
            );
            assert!(!section.label().is_empty());
        }
        let mut cx = TestAppContext::single();
        let sidebar = cx.update(|cx| cx.new(SidebarView::new));
        sidebar.update(&mut cx, |sidebar, _| {
            assert!(!sidebar.support_rail());
            sidebar.set_support_rail(true);
            assert!(sidebar.support_rail());
            sidebar.set_active_section(SidebarSection::Requests);
            assert_eq!(sidebar.active_section, SidebarSection::Requests);
        });
    }

    // SDTEST-2910 : Dev opens on Agents. The Connections activity and its
    // Dashboard view are retired, so the rail starts with Agents, a fresh
    // sidebar selects it and no activity keeps a contextual panel.
    #[test]
    fn dev_rail_opens_on_agents_without_connections() {
        use super::{SidebarSection, SidebarView};
        use gpui::{AppContext, TestAppContext};
        assert!(SidebarSection::Connections.is_retired());
        assert_eq!(
            SidebarSection::rail_activities().first(),
            Some(&SidebarSection::Agents)
        );
        let mut cx = TestAppContext::single();
        let sidebar = cx.update(|cx| cx.new(SidebarView::new));
        sidebar.update(&mut cx, |sidebar, _| {
            assert_eq!(sidebar.active_section, SidebarSection::Agents);
            assert_eq!(
                sidebar.total_width(),
                sidebar_total_width(false, false, sidebar.width)
            );
        });
    }

    // SDTEST-2884 — workspace navigation remains in the Agents activity, and
    // stale navigation requests cannot select a retired tool.
    #[test]
    fn workspace_and_retired_navigation_keep_the_agents_activity() {
        use super::{SidebarSection, SidebarView};
        use gpui::{AppContext, TestAppContext};
        let mut cx = TestAppContext::single();
        let sidebar = cx.update(|cx| cx.new(SidebarView::new));
        sidebar.update(&mut cx, |sidebar, _| {
            sidebar.set_active_section(SidebarSection::Workspaces);
            assert_eq!(sidebar.active_section, SidebarSection::Agents);
            for retired in [
                SidebarSection::Connections,
                SidebarSection::PortForwards,
                SidebarSection::ServerSync,
                SidebarSection::Sites,
            ] {
                sidebar.set_active_section(retired);
                assert_eq!(sidebar.active_section, SidebarSection::Agents);
            }
            sidebar.set_active_section(SidebarSection::Scripts);
            assert_eq!(sidebar.active_section, SidebarSection::Scripts);
        });
    }

    // SDTEST-1721 — the compact rail relies on icon semantics and one stable
    // group break because labels only appear in tooltips. Keep recent activity
    // aligned with the clock used by the Aller menu and isolate the secondary
    // tools after the primary work activities.
    #[test]
    fn rail_landmarks_keep_clear_icons_and_one_tool_group() {
        use super::SidebarSection;

        assert_eq!(SidebarSection::Recent.lucide_icon(), "clock");
        assert_eq!(SidebarSection::Automations.lucide_icon(), "calendar");

        let group_starts: Vec<_> = SidebarSection::rail_activities()
            .iter()
            .copied()
            .filter(SidebarSection::starts_rail_tool_group)
            .collect();
        assert_eq!(group_starts, vec![SidebarSection::Recent]);
        let tools_index = SidebarSection::rail_activities()
            .iter()
            .position(|section| *section == SidebarSection::Recent)
            .unwrap();
        assert_eq!(
            SidebarSection::rail_activities()[tools_index - 1],
            SidebarSection::Automations
        );
    }

    // SDTEST-1919 — ScrollHandle indexes direct children, including the
    // divider before the tool group. A stale index would leave the last Dev
    // activities clipped when activated from Aller at minimum window height.
    #[test]
    fn rail_scroll_index_accounts_for_tool_group_divider() {
        use super::SidebarSection;

        assert_eq!(rail_scroll_child_index(SidebarSection::Agents), Some(0));
        assert_eq!(
            rail_scroll_child_index(SidebarSection::Automations),
            Some(3)
        );
        assert_eq!(rail_scroll_child_index(SidebarSection::Recent), Some(5));
        assert_eq!(rail_scroll_child_index(SidebarSection::FileEditor), Some(6));
        for removed in [
            SidebarSection::Connections,
            SidebarSection::Workspaces,
            SidebarSection::PortForwards,
            SidebarSection::ServerSync,
            SidebarSection::Sites,
        ] {
            assert_eq!(rail_scroll_child_index(removed), None);
        }
        assert_eq!(rail_scroll_child_index(SidebarSection::Settings), None);
    }

    // ── fuzzy_match_indices ────────────────────────────────────────────

    // SDTEST-1020 — empty needle: Some(vec![]) means "matches, no highlights".
    // Distinct from None (no match).
    #[test]
    fn empty_needle_returns_empty_indices() {
        assert_eq!(fuzzy_match_indices("anything", ""), Some(vec![]));
        assert_eq!(fuzzy_match_indices("", ""), Some(vec![]));
    }

    // SDTEST-1021 — returned indices are CHAR positions in the lowercased
    // haystack (not byte positions). The highlighter walks a `Vec<char>` at
    // the same char index, so this is the contract the renderer relies on.
    // A byte-index return would misalign accented labels ("Créer" — 'é' is 2
    // bytes, so byte-index 2 = middle of the accent, not the third char).
    #[test]
    fn returns_char_positions_not_bytes() {
        assert_eq!(fuzzy_match_indices("abcdef", "ace"), Some(vec![0, 2, 4]));
        // 'é' is 2 bytes but 1 char: pos 3 (char) vs 4 (byte).
        // Needle "cé" matches at chars [0, 2] in "créer".
        assert_eq!(fuzzy_match_indices("créer", "cé"), Some(vec![0, 2]));
    }

    // SDTEST-1022 — no match returns None (distinct from empty Some).
    #[test]
    fn no_match_returns_none() {
        assert_eq!(fuzzy_match_indices("abc", "d"), None);
        assert_eq!(fuzzy_match_indices("abc", "abcd"), None);
        // Case sensitivity: both sides lowercased, so uppercase in needle
        // is fine (unlike command_palette::fuzzy_match).
        assert_eq!(fuzzy_match_indices("abc", "ABC"), Some(vec![0, 1, 2]));
    }

    // ── conn_matches_site_filter ───────────────────────────────────────

    // SDTEST-1023 — no active site filter shows everything.
    #[test]
    fn no_filter_matches_every_connection() {
        let bound = Some(Uuid::new_v4());
        assert!(conn_matches_site_filter(None, bound));
        assert!(conn_matches_site_filter(None, None));
    }

    // SDTEST-1024 — filter set: matches the exact site AND every unbound
    // connection (manual / ssh-config / cloud-without-site). Contract per
    // AGENTS.md § 7.
    #[test]
    fn filter_matches_bound_site_and_all_unbound_connections() {
        let active = Uuid::new_v4();
        let other = Uuid::new_v4();
        // exact site match
        assert!(conn_matches_site_filter(Some(active), Some(active)));
        // unbound connection (no site_id) is always visible
        assert!(conn_matches_site_filter(Some(active), None));
        // different site is filtered out
        assert!(!conn_matches_site_filter(Some(active), Some(other)));
    }
}
