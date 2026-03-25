use gpui::{Context, ElementId, SharedString, Window, div, prelude::*, px, rgb};

use crate::ssh::sftp::RemoteFileEntry;
use crate::theme::Theme;

/// SFTP file browser panel
pub struct SftpBrowser {
    visible: bool,
    current_path: String,
    entries: Vec<RemoteFileEntry>,
    selected_index: Option<usize>,
    is_loading: bool,
    error_message: Option<String>,
    transfer_progress: Option<TransferProgress>,
    width: f32,
}

/// File transfer progress
#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub filename: String,
    pub bytes_transferred: u64,
    pub total_bytes: u64,
    pub is_upload: bool,
}

impl TransferProgress {
    pub fn percentage(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.bytes_transferred as f32 / self.total_bytes as f32) * 100.0
        }
    }
}

impl SftpBrowser {
    pub fn new() -> Self {
        Self {
            visible: false,
            current_path: "/".to_string(),
            entries: Vec::new(),
            selected_index: None,
            is_loading: false,
            error_message: None,
            transfer_progress: None,
            width: 300.0,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_entries(&mut self, path: String, entries: Vec<RemoteFileEntry>) {
        self.current_path = path;
        self.entries = entries;
        self.is_loading = false;
        self.selected_index = None;
    }

    pub fn set_loading(&mut self, loading: bool) {
        self.is_loading = loading;
    }

    pub fn set_error(&mut self, msg: String) {
        self.error_message = Some(msg);
        self.is_loading = false;
    }

    pub fn set_transfer_progress(&mut self, progress: Option<TransferProgress>) {
        self.transfer_progress = progress;
    }

    pub fn select_index(&mut self, index: usize) {
        if index < self.entries.len() {
            self.selected_index = Some(index);
        }
    }

    fn format_size(bytes: u64) -> String {
        if bytes < 1024 {
            format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            format!("{:.1} KB", bytes as f64 / 1024.0)
        } else if bytes < 1024 * 1024 * 1024 {
            format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }

    fn file_icon(entry: &RemoteFileEntry) -> &'static str {
        if entry.is_dir {
            "\u{1F4C1}" // folder icon
        } else {
            let ext = entry.name.rsplit('.').next().unwrap_or("").to_lowercase();
            match ext.as_str() {
                "rs" | "py" | "js" | "ts" | "go" | "c" | "cpp" | "h" | "java" => "\u{1F4C4}",
                "txt" | "md" | "log" | "csv" => "\u{1F4DD}",
                "png" | "jpg" | "gif" | "svg" | "bmp" => "\u{1F5BC}",
                "zip" | "tar" | "gz" | "bz2" | "xz" => "\u{1F4E6}",
                "sh" | "bash" | "zsh" => "\u{2699}",
                _ => "\u{1F4C4}",
            }
        }
    }

    fn render_file_entry(&self, entry: &RemoteFileEntry, index: usize) -> impl IntoElement {
        let is_selected = self.selected_index == Some(index);
        let bg = if is_selected {
            Theme::BG_ACTIVE
        } else {
            Theme::BG_SECONDARY
        };

        let icon: SharedString = Self::file_icon(entry).into();
        let name: SharedString = entry.name.clone().into();
        let size: SharedString = if entry.is_dir {
            "--".to_string().into()
        } else {
            Self::format_size(entry.size).into()
        };

        let name_color = if entry.is_dir {
            Theme::TEXT_ACCENT
        } else {
            Theme::TEXT_PRIMARY
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(8.0))
            .py(px(3.0))
            .bg(rgb(bg))
            .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
            .cursor_pointer()
            .rounded(px(2.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(div().text_xs().child(icon))
                    .child(div().text_sm().text_color(rgb(name_color)).child(name)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_MUTED))
                    .child(size),
            )
    }

    fn render_breadcrumb(&self) -> impl IntoElement {
        let parts: Vec<&str> = self
            .current_path
            .split('/')
            .filter(|s| !s.is_empty())
            .collect();

        let mut breadcrumb = div()
            .id(ElementId::Name("sftp-breadcrumb".into()))
            .flex()
            .items_center()
            .gap(px(2.0))
            .px(px(8.0))
            .py(px(6.0))
            .overflow_x_scroll();

        // Root
        breadcrumb = breadcrumb.child(
            div()
                .text_xs()
                .text_color(rgb(Theme::TEXT_ACCENT))
                .cursor_pointer()
                .hover(|s| s.text_color(rgb(Theme::TEXT_PRIMARY)))
                .child(SharedString::from("/")),
        );

        for part in &parts {
            breadcrumb = breadcrumb
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_MUTED))
                        .child(SharedString::from(">")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_ACCENT))
                        .cursor_pointer()
                        .hover(|s| s.text_color(rgb(Theme::TEXT_PRIMARY)))
                        .child(SharedString::from(part.to_string())),
                );
        }

        breadcrumb
    }
}

impl Render for SftpBrowser {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if !self.visible {
            return div();
        }

        let mut panel = div()
            .flex()
            .flex_col()
            .w(px(self.width))
            .h_full()
            .bg(rgb(Theme::BG_SECONDARY))
            .border_l_1()
            .border_color(rgb(Theme::BORDER));

        // Header
        panel = panel.child(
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
                        .child("SFTP BROWSER"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(Theme::TEXT_MUTED))
                                .cursor_pointer()
                                .hover(|s| s.text_color(rgb(Theme::TEXT_PRIMARY)))
                                .child(SharedString::from("\u{21BB}")), // refresh icon
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(Theme::TEXT_MUTED))
                                .cursor_pointer()
                                .hover(|s| s.text_color(rgb(Theme::TEXT_ERROR)))
                                .child(SharedString::from("x")),
                        ),
                ),
        );

        // Breadcrumb navigation
        panel = panel.child(
            div()
                .border_b_1()
                .border_color(rgb(Theme::BORDER))
                .child(self.render_breadcrumb()),
        );

        // Toolbar
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .px(px(8.0))
                .py(px(4.0))
                .border_b_1()
                .border_color(rgb(Theme::BORDER))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_ACCENT))
                        .cursor_pointer()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(2.0))
                        .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
                        .child(SharedString::from("\u{2191} Upload")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_ACCENT))
                        .cursor_pointer()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(2.0))
                        .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
                        .child(SharedString::from("\u{2193} Download")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_ACCENT))
                        .cursor_pointer()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(2.0))
                        .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
                        .child(SharedString::from("+ New")),
                ),
        );

        // File list
        let mut file_list = div()
            .id(ElementId::Name("sftp-file-list".into()))
            .flex()
            .flex_col()
            .flex_grow()
            .overflow_y_scroll()
            .p(px(4.0));

        if self.is_loading {
            file_list = file_list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(20.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(Theme::TEXT_MUTED))
                            .child("Loading..."),
                    ),
            );
        } else if let Some(ref error) = self.error_message {
            let error_text: SharedString = error.clone().into();
            file_list = file_list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(20.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(Theme::TEXT_ERROR))
                            .child(error_text),
                    ),
            );
        } else {
            // Parent directory entry
            if self.current_path != "/" {
                file_list = file_list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px(px(8.0))
                        .py(px(3.0))
                        .hover(|s| s.bg(rgb(Theme::BG_HOVER)))
                        .cursor_pointer()
                        .rounded(px(2.0))
                        .child(div().text_xs().child(SharedString::from("\u{1F4C1}")))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(Theme::TEXT_ACCENT))
                                .child(SharedString::from("..")),
                        ),
                );
            }

            for (index, entry) in self.entries.iter().enumerate() {
                file_list = file_list.child(self.render_file_entry(entry, index));
            }
        }

        panel = panel.child(file_list);

        // Transfer progress
        if let Some(ref progress) = self.transfer_progress {
            let direction = if progress.is_upload {
                "Uploading"
            } else {
                "Downloading"
            };
            let progress_text: SharedString = format!(
                "{}: {} ({:.0}%)",
                direction,
                progress.filename,
                progress.percentage()
            )
            .into();

            panel = panel.child(
                div()
                    .px(px(8.0))
                    .py(px(6.0))
                    .border_t_1()
                    .border_color(rgb(Theme::BORDER))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(Theme::TEXT_WARNING))
                            .child(progress_text),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .h(px(3.0))
                            .bg(rgb(Theme::BG_PRIMARY))
                            .rounded(px(2.0))
                            .child(
                                div()
                                    .h_full()
                                    .w(px(self.width * progress.percentage() / 100.0))
                                    .bg(rgb(Theme::TEXT_ACCENT))
                                    .rounded(px(2.0)),
                            ),
                    ),
            );
        }

        // Status line
        let count_text: SharedString = format!("{} items", self.entries.len()).into();
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(8.0))
                .py(px(4.0))
                .border_t_1()
                .border_color(rgb(Theme::BORDER))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_MUTED))
                        .child(count_text),
                ),
        );

        panel
    }
}
