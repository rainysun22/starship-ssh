use gpui::{Context, SharedString, Window, div, prelude::*, px, rgb};

use crate::terminal::emulator::{Cell, CellColor, CursorStyle, TerminalEmulator};
use crate::theme::Theme;

/// Terminal view component that renders the terminal emulator output
pub struct TerminalView {
    emulator: TerminalEmulator,
    font_size: f32,
    cell_width: f32,
    cell_height: f32,
    scroll_offset: i32,
    selection_start: Option<(usize, usize)>,
    selection_end: Option<(usize, usize)>,
}

impl TerminalView {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self {
            emulator: TerminalEmulator::new(cols, rows),
            font_size: 14.0,
            cell_width: 8.4,
            cell_height: 18.0,
            scroll_offset: 0,
            selection_start: None,
            selection_end: None,
        }
    }

    /// Process incoming data from SSH
    pub fn process_data(&mut self, data: &[u8]) {
        self.emulator.process(data);
    }

    /// Resize the terminal
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.emulator.resize(cols, rows);
    }

    /// Get the emulator reference
    pub fn emulator(&self) -> &TerminalEmulator {
        &self.emulator
    }

    /// Get a mutable emulator reference
    pub fn emulator_mut(&mut self) -> &mut TerminalEmulator {
        &mut self.emulator
    }

    /// Resolve a CellColor to a theme hex color
    fn resolve_color(color: &CellColor, is_fg: bool) -> u32 {
        let ansi = Theme::ansi_colors();
        match color {
            CellColor::Default => {
                if is_fg {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::BG_TERMINAL
                }
            }
            CellColor::Ansi(idx) => {
                let idx = *idx as usize;
                if idx < 16 {
                    ansi[idx]
                } else if is_fg {
                    Theme::TEXT_PRIMARY
                } else {
                    Theme::BG_TERMINAL
                }
            }
            CellColor::Palette(idx) => {
                // Map 256-color palette to approximate hex
                let idx = *idx as usize;
                if idx < 16 {
                    ansi[idx]
                } else if idx < 232 {
                    // 6x6x6 color cube
                    let idx = idx - 16;
                    let r = (idx / 36) * 51;
                    let g = ((idx % 36) / 6) * 51;
                    let b = (idx % 6) * 51;
                    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
                } else {
                    // Grayscale ramp
                    let v = ((idx - 232) * 10 + 8) as u32;
                    (v << 16) | (v << 8) | v
                }
            }
            CellColor::Rgb(r, g, b) => ((*r as u32) << 16) | ((*g as u32) << 8) | (*b as u32),
        }
    }

    /// Render a single terminal cell
    fn render_cell(&self, cell: &Cell, row: usize, col: usize) -> impl IntoElement {
        let cursor = self.emulator.cursor();
        let is_cursor = cursor.visible && cursor.row == row && cursor.col == col;

        let (fg_color, bg_color) = if cell.inverse ^ is_cursor {
            (
                Self::resolve_color(&cell.bg, false),
                Self::resolve_color(&cell.fg, true),
            )
        } else {
            (
                Self::resolve_color(&cell.fg, true),
                Self::resolve_color(&cell.bg, false),
            )
        };

        let ch_str: SharedString = cell.ch.to_string().into();

        let mut cell_div = div()
            .w(px(self.cell_width))
            .h(px(self.cell_height))
            .bg(rgb(bg_color))
            .text_color(rgb(fg_color))
            .text_size(px(self.font_size))
            .line_height(px(self.cell_height))
            .child(ch_str);

        if cell.bold {
            cell_div = cell_div.font_weight(gpui::FontWeight::BOLD);
        }

        if is_cursor && cursor.style == CursorStyle::Underline {
            cell_div = cell_div.border_b_2().border_color(rgb(Theme::TEXT_ACCENT));
        }

        cell_div
    }

    /// Render a single row of the terminal
    fn render_row(&self, row_idx: usize, cells: &[Cell]) -> impl IntoElement {
        let mut row = div().flex().h(px(self.cell_height));

        for (col_idx, cell) in cells.iter().enumerate() {
            row = row.child(self.render_cell(cell, row_idx, col_idx));
        }

        row
    }
}

impl Render for TerminalView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let grid = self.emulator.grid();

        let mut terminal = div()
            .flex()
            .flex_col()
            .flex_grow()
            .bg(rgb(Theme::BG_TERMINAL))
            .overflow_hidden()
            .p(px(4.0));

        for (row_idx, row_cells) in grid.iter().enumerate() {
            terminal = terminal.child(self.render_row(row_idx, row_cells));
        }

        terminal
    }
}
