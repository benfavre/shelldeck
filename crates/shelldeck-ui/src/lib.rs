pub mod agent_console_view;
mod ai_action_dialog;
pub mod ai_assistant;
pub mod ai_companion;
pub mod ai_dock;
pub mod ai_workflow;
pub mod attachment_annotator;
pub mod bext_cloud_view;
pub mod brand;
mod cli_subscription_setup;
pub mod command_palette;
pub mod command_palette_window;
pub mod connection_combobox;
pub mod connection_form;
pub mod dashboard;
pub mod editor_buffer;
pub(crate) mod external_content;
pub mod file_editor;
pub mod fleet_view;
pub(crate) mod follow_scroll;
pub mod glyph_cache;
pub mod i18n;
pub mod icons;
pub mod issue_attachments;
#[cfg(target_os = "linux")]
pub mod linux_capture;
pub mod login_form;
pub(crate) mod ludique;
pub(crate) mod markdown;
pub mod menu_bar;
pub mod monique_view;
pub(crate) mod monolith;
pub(crate) mod motion;
pub mod native_browser;
pub mod onboarding_view;
pub mod overlay;
pub mod port_forward_form;
pub mod port_forward_view;
pub mod recent_view;
pub mod scale;
pub mod script_editor;
pub mod script_form;
pub mod server_sync_view;
pub(crate) mod sessiond_files;
pub mod settings;
pub mod share_view;
pub mod shortcut_reference;
pub mod sidebar;
pub mod sites_view;
pub mod status_bar;
pub mod support_view;
pub mod syntax;
pub mod template_browser;
pub mod terminal_view;
pub mod theme;
pub mod toast;
pub mod user_page;
pub mod variable_prompt;
pub mod view_attention;
pub mod voice;
mod window_chrome;
pub mod workspace;

rust_i18n::i18n!("../shelldeck-core/locales", fallback = "fr");

/// UI string lookup — keys in `shelldeck-core/locales/{fr,en}.toml`.
#[macro_export]
macro_rules! t {
    ($($all:tt)*) => {
        $crate::_rust_i18n_t!($($all)*)
    };
}

pub use ai_companion::{AiCompanionController, AiCompanionEvent};
pub use ai_dock::{AiDockView, AiDockVisibilityHandler};
pub use command_palette_window::CommandPaletteWindowView;
pub use i18n::{apply_ui_language, rel_time};
pub use workspace::{
    PlatformAttentionNotification, TrayCounters, TrayNotification, Workspace, WorkspaceAiBindings,
    WorkspacePresentation,
};
pub mod automations_view;
