use gpui::rgb;

/// Zed-style dark theme colors
pub struct Theme;

impl Theme {
    // Background colors
    pub const BG_PRIMARY: u32 = 0x1e1e2e; // Main editor background
    pub const BG_SECONDARY: u32 = 0x181825; // Sidebar background
    pub const BG_TERTIARY: u32 = 0x11111b; // Title bar / status bar
    pub const BG_SURFACE: u32 = 0x313244; // Cards, dialogs
    pub const BG_HOVER: u32 = 0x45475a; // Hover states
    pub const BG_ACTIVE: u32 = 0x585b70; // Active/selected states
    pub const BG_TERMINAL: u32 = 0x0d0d14; // Terminal background

    // Text colors
    pub const TEXT_PRIMARY: u32 = 0xcdd6f4; // Primary text
    pub const TEXT_SECONDARY: u32 = 0xa6adc8; // Secondary text
    pub const TEXT_MUTED: u32 = 0x6c7086; // Muted text
    pub const TEXT_ACCENT: u32 = 0x89b4fa; // Links, accents
    pub const TEXT_SUCCESS: u32 = 0xa6e3a1; // Success states
    pub const TEXT_WARNING: u32 = 0xf9e2af; // Warning states
    pub const TEXT_ERROR: u32 = 0xf38ba8; // Error states

    // Border colors
    pub const BORDER: u32 = 0x313244;
    pub const BORDER_FOCUSED: u32 = 0x89b4fa;

    // Terminal ANSI colors
    pub const TERM_BLACK: u32 = 0x45475a;
    pub const TERM_RED: u32 = 0xf38ba8;
    pub const TERM_GREEN: u32 = 0xa6e3a1;
    pub const TERM_YELLOW: u32 = 0xf9e2af;
    pub const TERM_BLUE: u32 = 0x89b4fa;
    pub const TERM_MAGENTA: u32 = 0xf5c2e7;
    pub const TERM_CYAN: u32 = 0x94e2d5;
    pub const TERM_WHITE: u32 = 0xbac2de;
    pub const TERM_BRIGHT_BLACK: u32 = 0x585b70;
    pub const TERM_BRIGHT_RED: u32 = 0xf38ba8;
    pub const TERM_BRIGHT_GREEN: u32 = 0xa6e3a1;
    pub const TERM_BRIGHT_YELLOW: u32 = 0xf9e2af;
    pub const TERM_BRIGHT_BLUE: u32 = 0x89b4fa;
    pub const TERM_BRIGHT_MAGENTA: u32 = 0xf5c2e7;
    pub const TERM_BRIGHT_CYAN: u32 = 0x94e2d5;
    pub const TERM_BRIGHT_WHITE: u32 = 0xa6adc8;

    /// Get the ANSI color palette as an array
    pub fn ansi_colors() -> [u32; 16] {
        [
            Self::TERM_BLACK,
            Self::TERM_RED,
            Self::TERM_GREEN,
            Self::TERM_YELLOW,
            Self::TERM_BLUE,
            Self::TERM_MAGENTA,
            Self::TERM_CYAN,
            Self::TERM_WHITE,
            Self::TERM_BRIGHT_BLACK,
            Self::TERM_BRIGHT_RED,
            Self::TERM_BRIGHT_GREEN,
            Self::TERM_BRIGHT_YELLOW,
            Self::TERM_BRIGHT_BLUE,
            Self::TERM_BRIGHT_MAGENTA,
            Self::TERM_BRIGHT_CYAN,
            Self::TERM_BRIGHT_WHITE,
        ]
    }
}

/// Helper to create gpui Hsla from hex
pub fn color(hex: u32) -> gpui::Hsla {
    rgb(hex).into()
}
