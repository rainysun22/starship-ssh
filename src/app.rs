use gpui::{Context, Entity, SharedString, Window, div, prelude::*, px, rgb};

use crate::ssh::config::ProfileStore;
use crate::theme::Theme;
use crate::ui::connection_dialog::ConnectionDialog;
use crate::ui::sftp_browser::SftpBrowser;
use crate::ui::sidebar::Sidebar;
use crate::ui::status_bar::StatusBar;
use crate::ui::tab_bar::TabBar;
use crate::ui::terminal_view::TerminalView;

/// Split pane orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

/// A pane in the split view containing a terminal session
#[derive(Debug, Clone)]
pub struct Pane {
    pub id: String,
    pub session_id: Option<String>,
}

/// Main application state
pub struct StarshipApp {
    sidebar: Entity<Sidebar>,
    tab_bar: Entity<TabBar>,
    status_bar: Entity<StatusBar>,
    terminal_views: Vec<Entity<TerminalView>>,
    connection_dialog: Entity<ConnectionDialog>,
    sftp_browser: Entity<SftpBrowser>,
    sidebar_visible: bool,
    active_session_id: Option<String>,
    split_direction: Option<SplitDirection>,
}

impl StarshipApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let profiles = ProfileStore::load().unwrap_or_default();

        let sidebar = cx.new(|_cx| Sidebar::new(profiles));
        let tab_bar = cx.new(|_cx| TabBar::new());
        let status_bar = cx.new(|_cx| StatusBar::new());
        let connection_dialog = cx.new(|_cx| ConnectionDialog::new());
        let sftp_browser = cx.new(|_cx| SftpBrowser::new());

        // Create a default terminal view
        let terminal = cx.new(|_cx| TerminalView::new(80, 24));

        Self {
            sidebar,
            tab_bar,
            status_bar,
            terminal_views: vec![terminal],
            connection_dialog,
            sftp_browser,
            sidebar_visible: true,
            active_session_id: None,
            split_direction: None,
        }
    }

    fn render_welcome_screen(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .flex_grow()
            .bg(rgb(Theme::BG_PRIMARY))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(16.0))
                    // Logo / Title
                    .child(
                        div()
                            .text_color(rgb(Theme::TEXT_ACCENT))
                            .text_size(px(48.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child(SharedString::from("\u{1F680}")),
                    )
                    .child(
                        div()
                            .text_size(px(28.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(Theme::TEXT_PRIMARY))
                            .child("Starship SSH"),
                    )
                    .child(
                        div()
                            .text_base()
                            .text_color(rgb(Theme::TEXT_SECONDARY))
                            .child("High-Performance SSH Client"),
                    )
                    // Quick actions
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .mt(px(32.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.0))
                                    .px(px(20.0))
                                    .py(px(10.0))
                                    .bg(rgb(Theme::BG_SURFACE))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
                                    .w(px(300.0))
                                    .child(
                                        div()
                                            .text_color(rgb(Theme::TEXT_ACCENT))
                                            .child(SharedString::from("+")),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(rgb(Theme::TEXT_PRIMARY))
                                                    .child("New Connection"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(Theme::TEXT_MUTED))
                                                    .child("Create a new SSH connection"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(12.0))
                                    .px(px(20.0))
                                    .py(px(10.0))
                                    .bg(rgb(Theme::BG_SURFACE))
                                    .rounded(px(6.0))
                                    .cursor_pointer()
                                    .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
                                    .w(px(300.0))
                                    .child(
                                        div()
                                            .text_color(rgb(Theme::TEXT_ACCENT))
                                            .child(SharedString::from("\u{2699}")),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(rgb(Theme::TEXT_PRIMARY))
                                                    .child("Import Config"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(Theme::TEXT_MUTED))
                                                    .child("Import from SSH config or Terminus"),
                                            ),
                                    ),
                            ),
                    )
                    // Keyboard shortcuts hint
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(4.0))
                            .mt(px(24.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(Theme::TEXT_MUTED))
                                    .child("Ctrl+N  New Connection"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(Theme::TEXT_MUTED))
                                    .child("Ctrl+T  New Tab"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(Theme::TEXT_MUTED))
                                    .child("Ctrl+B  Toggle Sidebar"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(Theme::TEXT_MUTED))
                                    .child("Ctrl+Shift+E  SFTP Browser"),
                            ),
                    ),
            )
    }

    fn render_terminal_area(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        if self.terminal_views.is_empty() {
            return div().flex_grow().child(self.render_welcome_screen());
        }

        let mut container = div().flex().flex_grow();

        match self.split_direction {
            None => {
                // Single pane
                if let Some(terminal) = self.terminal_views.first() {
                    container = container.child(terminal.clone());
                }
            }
            Some(SplitDirection::Horizontal) => {
                // Side by side
                for (i, terminal) in self.terminal_views.iter().enumerate() {
                    if i > 0 {
                        container =
                            container.child(div().w(px(1.0)).h_full().bg(rgb(Theme::BORDER)));
                    }
                    container = container.child(div().flex_grow().child(terminal.clone()));
                }
            }
            Some(SplitDirection::Vertical) => {
                // Stacked
                let mut col = div().flex().flex_col().flex_grow();
                for (i, terminal) in self.terminal_views.iter().enumerate() {
                    if i > 0 {
                        col = col.child(div().w_full().h(px(1.0)).bg(rgb(Theme::BORDER)));
                    }
                    col = col.child(div().flex_grow().child(terminal.clone()));
                }
                container = container.child(col);
            }
        }

        container
    }
}

impl Render for StarshipApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(Theme::BG_PRIMARY))
            .text_color(rgb(Theme::TEXT_PRIMARY))
            .font_family("monospace");

        // Tab bar
        root = root.child(self.tab_bar.clone());

        // Main content area
        let mut main_area = div().flex().flex_grow().overflow_hidden();

        // Sidebar
        if self.sidebar_visible {
            main_area = main_area.child(self.sidebar.clone());
        }

        // Terminal area
        main_area = main_area.child(self.render_terminal_area(cx));

        // SFTP browser (right side)
        main_area = main_area.child(self.sftp_browser.clone());

        root = root.child(main_area);

        // Status bar
        root = root.child(self.status_bar.clone());

        // Connection dialog overlay
        root = root.child(self.connection_dialog.clone());

        root
    }
}
