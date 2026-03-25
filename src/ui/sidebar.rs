use gpui::{Context, ElementId, SharedString, Window, div, prelude::*, px, rgb};

use crate::ssh::config::{ConnectionProfile, ProfileStore};
use crate::theme::Theme;

/// Action to open a new connection dialog
pub struct OpenNewConnection;

/// Action when a connection profile is selected
pub struct SelectProfile {
    pub profile_id: String,
}

/// Connection sidebar showing saved profiles grouped by category
pub struct Sidebar {
    profiles: ProfileStore,
    selected_profile: Option<String>,
    search_query: String,
    collapsed_groups: Vec<String>,
    width: f32,
}

impl Sidebar {
    pub fn new(profiles: ProfileStore) -> Self {
        Self {
            profiles,
            selected_profile: None,
            search_query: String::new(),
            collapsed_groups: Vec::new(),
            width: 260.0,
        }
    }

    pub fn set_profiles(&mut self, profiles: ProfileStore) {
        self.profiles = profiles;
    }

    pub fn selected_profile_id(&self) -> Option<&str> {
        self.selected_profile.as_deref()
    }

    pub fn select_profile(&mut self, id: String) {
        self.selected_profile = Some(id);
    }

    fn filtered_profiles(&self) -> Vec<&ConnectionProfile> {
        let query = self.search_query.to_lowercase();
        self.profiles
            .profiles
            .iter()
            .filter(|p| {
                if query.is_empty() {
                    return true;
                }
                p.name.to_lowercase().contains(&query)
                    || p.host.to_lowercase().contains(&query)
                    || p.username.to_lowercase().contains(&query)
                    || p.tags.iter().any(|t| t.to_lowercase().contains(&query))
            })
            .collect()
    }

    fn render_profile_item(&self, profile: &ConnectionProfile) -> impl IntoElement {
        let is_selected = self
            .selected_profile
            .as_ref()
            .is_some_and(|id| id == &profile.id);

        let bg = if is_selected {
            Theme::BG_ACTIVE
        } else {
            Theme::BG_SECONDARY
        };

        let name: SharedString = profile.name.clone().into();
        let host_info: SharedString =
            format!("{}@{}:{}", profile.username, profile.host, profile.port).into();

        div()
            .px(px(12.0))
            .py(px(6.0))
            .bg(rgb(bg))
            .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
            .rounded(px(4.0))
            .mx(px(4.0))
            .my(px(1.0))
            .cursor_pointer()
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(Theme::TEXT_PRIMARY))
                    .child(name),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_MUTED))
                    .child(host_info),
            )
    }

    fn render_group_header(&self, group_name: &str) -> impl IntoElement {
        let is_collapsed = self.collapsed_groups.contains(&group_name.to_string());
        let arrow: SharedString = if is_collapsed { ">".into() } else { "v".into() };
        let label: SharedString = group_name.to_string().into();

        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .px(px(8.0))
            .py(px(4.0))
            .cursor_pointer()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_MUTED))
                    .w(px(12.0))
                    .child(arrow),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(Theme::TEXT_SECONDARY))
                    .child(label),
            )
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let filtered = self.filtered_profiles();
        let groups = {
            let mut groups: std::collections::HashMap<&str, Vec<&ConnectionProfile>> =
                std::collections::HashMap::new();
            for profile in &filtered {
                let group = profile.group.as_deref().unwrap_or("Default");
                groups.entry(group).or_default().push(profile);
            }
            let mut result: Vec<(&str, Vec<&ConnectionProfile>)> = groups.into_iter().collect();
            result.sort_by_key(|(name, _)| *name);
            result
        };

        let mut sidebar = div()
            .flex()
            .flex_col()
            .w(px(self.width))
            .h_full()
            .bg(rgb(Theme::BG_SECONDARY))
            .border_r_1()
            .border_color(rgb(Theme::BORDER));

        // Header
        sidebar = sidebar.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(12.0))
                .py(px(8.0))
                .border_b_1()
                .border_color(rgb(Theme::BORDER))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child("CONNECTIONS"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(Theme::TEXT_ACCENT))
                        .cursor_pointer()
                        .hover(|s| s.text_color(rgb(Theme::TEXT_PRIMARY)))
                        .child("+"),
                ),
        );

        // Search box
        sidebar = sidebar.child(
            div()
                .px(px(8.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(rgb(Theme::BORDER))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(4.0))
                        .bg(rgb(Theme::BG_PRIMARY))
                        .rounded(px(4.0))
                        .text_sm()
                        .text_color(rgb(Theme::TEXT_MUTED))
                        .child("Search connections..."),
                ),
        );

        // Connection groups
        let mut list = div()
            .id(ElementId::Name("sidebar-list".into()))
            .flex()
            .flex_col()
            .flex_grow()
            .overflow_y_scroll();

        for (group_name, profiles) in &groups {
            list = list.child(self.render_group_header(group_name));

            if !self.collapsed_groups.contains(&group_name.to_string()) {
                for profile in profiles {
                    list = list.child(self.render_profile_item(profile));
                }
            }
        }

        if filtered.is_empty() {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .py(px(40.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(Theme::TEXT_MUTED))
                            .child("No connections"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(Theme::TEXT_MUTED))
                            .mt(px(4.0))
                            .child("Click + to add one"),
                    ),
            );
        }

        sidebar = sidebar.child(list);

        sidebar
    }
}
