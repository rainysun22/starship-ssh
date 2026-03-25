use gpui::{Context, SharedString, Window, div, prelude::*, px, rgb};

use crate::ssh::connection::ConnectionState;
use crate::theme::Theme;

/// Status information displayed in the bottom bar
#[derive(Debug, Clone)]
pub struct SessionStatus {
    pub host: String,
    pub username: String,
    pub state: ConnectionState,
    pub terminal_size: (usize, usize),
    pub latency_ms: Option<u32>,
    pub transfer_speed: Option<String>,
}

impl Default for SessionStatus {
    fn default() -> Self {
        Self {
            host: String::new(),
            username: String::new(),
            state: ConnectionState::Disconnected,
            terminal_size: (80, 24),
            latency_ms: None,
            transfer_speed: None,
        }
    }
}

/// Status bar component (bottom of window)
pub struct StatusBar {
    status: SessionStatus,
    notification: Option<String>,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            status: SessionStatus::default(),
            notification: None,
        }
    }

    pub fn set_status(&mut self, status: SessionStatus) {
        self.status = status;
    }

    pub fn set_notification(&mut self, msg: String) {
        self.notification = Some(msg);
    }

    pub fn clear_notification(&mut self) {
        self.notification = None;
    }

    fn connection_status_text(&self) -> (SharedString, u32) {
        match &self.status.state {
            ConnectionState::Disconnected => ("Disconnected".into(), Theme::TEXT_MUTED),
            ConnectionState::Connecting => ("Connecting...".into(), Theme::TEXT_WARNING),
            ConnectionState::Authenticating => ("Authenticating...".into(), Theme::TEXT_WARNING),
            ConnectionState::Connected => ("Connected".into(), Theme::TEXT_SUCCESS),
            ConnectionState::Error(msg) => {
                let text: SharedString = format!("Error: {}", msg).into();
                (text, Theme::TEXT_ERROR)
            }
        }
    }
}

impl Render for StatusBar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let (status_text, status_color) = self.connection_status_text();

        let size_text: SharedString = format!(
            "{}x{}",
            self.status.terminal_size.0, self.status.terminal_size.1
        )
        .into();

        let mut bar = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(24.0))
            .px(px(12.0))
            .bg(rgb(Theme::BG_TERTIARY))
            .border_t_1()
            .border_color(rgb(Theme::BORDER));

        // Left section: connection info
        let mut left = div().flex().items_center().gap(px(12.0));

        // Connection status indicator
        left = left.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(status_color))
                        .child(SharedString::from("\u{25CF}")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(status_color))
                        .child(status_text),
                ),
        );

        // Host info
        if !self.status.host.is_empty() {
            let host_info: SharedString =
                format!("{}@{}", self.status.username, self.status.host).into();
            left = left.child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_SECONDARY))
                    .child(host_info),
            );
        }

        // Notification
        if let Some(ref notif) = self.notification {
            let notif_text: SharedString = notif.clone().into();
            left = left.child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_WARNING))
                    .child(notif_text),
            );
        }

        bar = bar.child(left);

        // Right section: terminal size, latency
        let mut right = div().flex().items_center().gap(px(12.0));

        // Latency
        if let Some(latency) = self.status.latency_ms {
            let latency_text: SharedString = format!("{}ms", latency).into();
            let latency_color = if latency < 100 {
                Theme::TEXT_SUCCESS
            } else if latency < 300 {
                Theme::TEXT_WARNING
            } else {
                Theme::TEXT_ERROR
            };
            right = right.child(
                div()
                    .text_xs()
                    .text_color(rgb(latency_color))
                    .child(latency_text),
            );
        }

        // Transfer speed
        if let Some(ref speed) = self.status.transfer_speed {
            let speed_text: SharedString = speed.clone().into();
            right = right.child(
                div()
                    .text_xs()
                    .text_color(rgb(Theme::TEXT_SECONDARY))
                    .child(speed_text),
            );
        }

        // Terminal size
        right = right.child(
            div()
                .text_xs()
                .text_color(rgb(Theme::TEXT_MUTED))
                .child(size_text),
        );

        // App name
        right = right.child(
            div()
                .text_xs()
                .text_color(rgb(Theme::TEXT_MUTED))
                .child(SharedString::from("Starship SSH")),
        );

        bar = bar.child(right);

        bar
    }
}
