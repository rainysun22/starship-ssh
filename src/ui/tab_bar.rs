use gpui::{Context, ElementId, SharedString, Window, div, prelude::*, px, rgb};

use crate::theme::Theme;

/// Represents a single tab in the tab bar
#[derive(Debug, Clone)]
pub struct Tab {
    pub id: String,
    pub title: String,
    pub is_connected: bool,
    pub is_modified: bool,
}

/// Tab bar component showing open sessions
pub struct TabBar {
    tabs: Vec<Tab>,
    active_tab: Option<String>,
}

impl TabBar {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab: None,
        }
    }

    pub fn add_tab(&mut self, tab: Tab) {
        let id = tab.id.clone();
        self.tabs.push(tab);
        self.active_tab = Some(id);
    }

    pub fn remove_tab(&mut self, id: &str) {
        self.tabs.retain(|t| t.id != id);
        if self.active_tab.as_deref() == Some(id) {
            self.active_tab = self.tabs.last().map(|t| t.id.clone());
        }
    }

    pub fn set_active(&mut self, id: String) {
        self.active_tab = Some(id);
    }

    pub fn active_tab_id(&self) -> Option<&str> {
        self.active_tab.as_deref()
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn update_tab_title(&mut self, id: &str, title: String) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.title = title;
        }
    }

    pub fn update_tab_connection_state(&mut self, id: &str, connected: bool) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.is_connected = connected;
        }
    }

    fn render_tab(&self, tab: &Tab) -> impl IntoElement {
        let is_active = self.active_tab.as_ref().is_some_and(|id| id == &tab.id);

        let bg = if is_active {
            Theme::BG_PRIMARY
        } else {
            Theme::BG_TERTIARY
        };

        let text_color = if is_active {
            Theme::TEXT_PRIMARY
        } else {
            Theme::TEXT_SECONDARY
        };

        let status_color = if tab.is_connected {
            Theme::TEXT_SUCCESS
        } else {
            Theme::TEXT_MUTED
        };

        let title: SharedString = tab.title.clone().into();
        let dot: SharedString = "\u{25CF} ".into();

        let mut tab_div = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .px(px(12.0))
            .py(px(6.0))
            .bg(rgb(bg))
            .cursor_pointer()
            .hover(|s| s.bg(rgb(Theme::BG_HOVER)));

        if is_active {
            tab_div = tab_div.border_b_2().border_color(rgb(Theme::TEXT_ACCENT));
        }

        tab_div = tab_div
            .child(div().text_xs().text_color(rgb(status_color)).child(dot))
            .child(div().text_sm().text_color(rgb(text_color)).child(title))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_MUTED))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(Theme::TEXT_ERROR)))
                    .ml(px(8.0))
                    .child(SharedString::from("x")),
            );

        tab_div
    }
}

impl Render for TabBar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut bar = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .bg(rgb(Theme::BG_TERTIARY))
            .border_b_1()
            .border_color(rgb(Theme::BORDER));

        // Render tabs
        let mut tabs_container = div()
            .id(ElementId::Name("tabs-container".into()))
            .flex()
            .items_center()
            .flex_grow()
            .overflow_x_scroll();

        for tab in &self.tabs {
            tabs_container = tabs_container.child(self.render_tab(tab));
        }

        bar = bar.child(tabs_container);

        // Add new tab button
        bar = bar.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(36.0))
                .h(px(36.0))
                .cursor_pointer()
                .text_color(rgb(Theme::TEXT_MUTED))
                .hover(|s| {
                    s.text_color(rgb(Theme::TEXT_PRIMARY))
                        .bg(rgb(Theme::BG_HOVER))
                })
                .child(SharedString::from("+")),
        );

        bar
    }
}
