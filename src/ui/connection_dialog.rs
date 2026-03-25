use gpui::{Context, ElementId, SharedString, Window, div, prelude::*, px, rgb};

use crate::ssh::config::{AuthMethod, ConnectionProfile};
use crate::theme::Theme;

/// Authentication type selection for the dialog
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthType {
    Password,
    PublicKey,
    Agent,
}

/// New connection dialog
pub struct ConnectionDialog {
    visible: bool,
    name: String,
    host: String,
    port: String,
    username: String,
    password: String,
    key_path: String,
    passphrase: String,
    group: String,
    auth_type: AuthType,
    startup_command: String,
    error_message: Option<String>,
    editing_profile_id: Option<String>,
}

impl ConnectionDialog {
    pub fn new() -> Self {
        Self {
            visible: false,
            name: String::new(),
            host: String::new(),
            port: "22".to_string(),
            username: "root".to_string(),
            password: String::new(),
            key_path: String::new(),
            passphrase: String::new(),
            group: "Default".to_string(),
            auth_type: AuthType::Password,
            startup_command: String::new(),
            error_message: None,
            editing_profile_id: None,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
        self.clear();
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_error(&mut self, msg: String) {
        self.error_message = Some(msg);
    }

    /// Load a profile for editing
    pub fn edit_profile(&mut self, profile: &ConnectionProfile) {
        self.visible = true;
        self.editing_profile_id = Some(profile.id.clone());
        self.name = profile.name.clone();
        self.host = profile.host.clone();
        self.port = profile.port.to_string();
        self.username = profile.username.clone();
        self.group = profile
            .group
            .clone()
            .unwrap_or_else(|| "Default".to_string());
        self.startup_command = profile.startup_command.clone().unwrap_or_default();

        match &profile.auth {
            AuthMethod::Password { password } => {
                self.auth_type = AuthType::Password;
                self.password = password.clone();
            }
            AuthMethod::PublicKey {
                key_path,
                passphrase,
            } => {
                self.auth_type = AuthType::PublicKey;
                self.key_path = key_path.to_string_lossy().to_string();
                self.passphrase = passphrase.clone().unwrap_or_default();
            }
            AuthMethod::Agent => {
                self.auth_type = AuthType::Agent;
            }
        }
    }

    /// Build a ConnectionProfile from the current dialog state
    pub fn build_profile(&self) -> Result<ConnectionProfile, String> {
        if self.host.is_empty() {
            return Err("Host is required".to_string());
        }

        let port: u16 = self
            .port
            .parse()
            .map_err(|_| "Invalid port number".to_string())?;

        let name = if self.name.is_empty() {
            format!("{}@{}", self.username, self.host)
        } else {
            self.name.clone()
        };

        let auth = match self.auth_type {
            AuthType::Password => AuthMethod::Password {
                password: self.password.clone(),
            },
            AuthType::PublicKey => AuthMethod::PublicKey {
                key_path: self.key_path.clone().into(),
                passphrase: if self.passphrase.is_empty() {
                    None
                } else {
                    Some(self.passphrase.clone())
                },
            },
            AuthType::Agent => AuthMethod::Agent,
        };

        let mut profile = ConnectionProfile {
            name,
            host: self.host.clone(),
            port,
            username: self.username.clone(),
            auth,
            group: Some(self.group.clone()),
            startup_command: if self.startup_command.is_empty() {
                None
            } else {
                Some(self.startup_command.clone())
            },
            ..Default::default()
        };

        if let Some(ref id) = self.editing_profile_id {
            profile.id = id.clone();
        }

        Ok(profile)
    }

    fn clear(&mut self) {
        self.name.clear();
        self.host.clear();
        self.port = "22".to_string();
        self.username = "root".to_string();
        self.password.clear();
        self.key_path.clear();
        self.passphrase.clear();
        self.group = "Default".to_string();
        self.auth_type = AuthType::Password;
        self.startup_command.clear();
        self.error_message = None;
        self.editing_profile_id = None;
    }

    fn render_field(label: &str, value: &str, placeholder: &str) -> impl IntoElement {
        let label_str: SharedString = label.to_string().into();
        let value_display: SharedString = if value.is_empty() {
            placeholder.to_string().into()
        } else {
            value.to_string().into()
        };
        let text_color = if value.is_empty() {
            Theme::TEXT_MUTED
        } else {
            Theme::TEXT_PRIMARY
        };

        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .mb(px(12.0))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(Theme::TEXT_SECONDARY))
                    .child(label_str),
            )
            .child(
                div()
                    .px(px(10.0))
                    .py(px(6.0))
                    .bg(rgb(Theme::BG_PRIMARY))
                    .border_1()
                    .border_color(rgb(Theme::BORDER))
                    .rounded(px(4.0))
                    .text_sm()
                    .text_color(rgb(text_color))
                    .child(value_display),
            )
    }

    fn render_auth_tab(label: &str, is_active: bool) -> impl IntoElement {
        let label_str: SharedString = label.to_string().into();
        let bg = if is_active {
            Theme::BG_PRIMARY
        } else {
            Theme::BG_SURFACE
        };
        let text_color = if is_active {
            Theme::TEXT_ACCENT
        } else {
            Theme::TEXT_MUTED
        };

        let mut tab = div()
            .px(px(12.0))
            .py(px(6.0))
            .bg(rgb(bg))
            .rounded(px(4.0))
            .cursor_pointer()
            .text_sm()
            .text_color(rgb(text_color))
            .child(label_str);

        if is_active {
            tab = tab.border_1().border_color(rgb(Theme::TEXT_ACCENT));
        }

        tab
    }
}

impl Render for ConnectionDialog {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if !self.visible {
            return div();
        }

        let title: SharedString = if self.editing_profile_id.is_some() {
            "Edit Connection".into()
        } else {
            "New Connection".into()
        };

        // Backdrop
        div()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w_full()
            .h_full()
            .bg(gpui::rgba(0x00000088))
            .flex()
            .items_center()
            .justify_center()
            .child(
                // Dialog box
                div()
                    .id(ElementId::Name("connection-dialog".into()))
                    .w(px(480.0))
                    .max_h(px(600.0))
                    .bg(rgb(Theme::BG_SURFACE))
                    .border_1()
                    .border_color(rgb(Theme::BORDER))
                    .rounded(px(8.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    // Title bar
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(20.0))
                            .py(px(12.0))
                            .border_b_1()
                            .border_color(rgb(Theme::BORDER))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(Theme::TEXT_PRIMARY))
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(Theme::TEXT_MUTED))
                                    .cursor_pointer()
                                    .hover(|s| s.text_color(rgb(Theme::TEXT_ERROR)))
                                    .child(SharedString::from("x")),
                            ),
                    )
                    // Form body
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .px(px(20.0))
                            .py(px(16.0))
                            // Connection name
                            .child(Self::render_field("Name", &self.name, "My Server"))
                            // Host & Port row
                            .child(
                                div()
                                    .flex()
                                    .gap(px(12.0))
                                    .child(div().flex_grow().child(Self::render_field(
                                        "Host",
                                        &self.host,
                                        "192.168.1.100",
                                    )))
                                    .child(
                                        div()
                                            .w(px(80.0))
                                            .child(Self::render_field("Port", &self.port, "22")),
                                    ),
                            )
                            // Username
                            .child(Self::render_field("Username", &self.username, "root"))
                            // Group
                            .child(Self::render_field("Group", &self.group, "Default"))
                            // Auth type selector
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .mb(px(12.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(rgb(Theme::TEXT_SECONDARY))
                                            .child("Authentication"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(8.0))
                                            .child(Self::render_auth_tab(
                                                "Password",
                                                self.auth_type == AuthType::Password,
                                            ))
                                            .child(Self::render_auth_tab(
                                                "Key",
                                                self.auth_type == AuthType::PublicKey,
                                            ))
                                            .child(Self::render_auth_tab(
                                                "Agent",
                                                self.auth_type == AuthType::Agent,
                                            )),
                                    ),
                            )
                            // Auth-specific fields
                            .child(match self.auth_type {
                                AuthType::Password => div().child(Self::render_field(
                                    "Password",
                                    &self.password,
                                    "Enter password",
                                )),
                                AuthType::PublicKey => div()
                                    .child(Self::render_field(
                                        "Key Path",
                                        &self.key_path,
                                        "~/.ssh/id_rsa",
                                    ))
                                    .child(Self::render_field(
                                        "Passphrase",
                                        &self.passphrase,
                                        "Optional",
                                    )),
                                AuthType::Agent => div().child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(Theme::TEXT_MUTED))
                                        .child("Will use SSH agent for authentication"),
                                ),
                            })
                            // Startup command
                            .child(Self::render_field(
                                "Startup Command",
                                &self.startup_command,
                                "Optional command to run on connect",
                            ))
                            // Error message
                            .children(self.error_message.as_ref().map(|msg| {
                                let msg_text: SharedString = msg.clone().into();
                                div()
                                    .px(px(10.0))
                                    .py(px(6.0))
                                    .bg(rgb(0x45171a))
                                    .rounded(px(4.0))
                                    .text_sm()
                                    .text_color(rgb(Theme::TEXT_ERROR))
                                    .mb(px(12.0))
                                    .child(msg_text)
                            })),
                    )
                    // Footer with buttons
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .px(px(20.0))
                            .py(px(12.0))
                            .border_t_1()
                            .border_color(rgb(Theme::BORDER))
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .bg(rgb(Theme::BG_HOVER))
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .text_sm()
                                    .text_color(rgb(Theme::TEXT_SECONDARY))
                                    .hover(|s| s.bg(rgb(Theme::BG_ACTIVE)))
                                    .child("Cancel"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .bg(rgb(Theme::TEXT_ACCENT))
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .text_sm()
                                    .text_color(rgb(Theme::BG_TERTIARY))
                                    .hover(|s| s.bg(rgb(0x7aa2f7)))
                                    .child("Connect"),
                            ),
                    ),
            )
    }
}
