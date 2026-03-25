use std::collections::VecDeque;

/// Represents a single character cell in the terminal grid
#[derive(Debug, Clone)]
pub struct Cell {
    pub ch: char,
    pub fg: CellColor,
    pub bg: CellColor,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: CellColor::Default,
            bg: CellColor::Default,
            bold: false,
            italic: false,
            underline: false,
            inverse: false,
        }
    }
}

/// Terminal cell color
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellColor {
    Default,
    Ansi(u8),        // 0-15 standard ANSI colors
    Palette(u8),     // 0-255 extended palette
    Rgb(u8, u8, u8), // True color
}

/// Cursor style
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorStyle {
    Block,
    Underline,
    Bar,
}

/// Terminal cursor state
#[derive(Debug, Clone)]
pub struct Cursor {
    pub row: usize,
    pub col: usize,
    pub style: CursorStyle,
    pub visible: bool,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            style: CursorStyle::Block,
            visible: true,
        }
    }
}

/// ANSI escape sequence parser state machine
#[derive(Debug, Clone, PartialEq, Eq)]
enum ParseState {
    Normal,
    Escape,
    Csi,
    Osc,
    OscString,
}

/// VT100/ANSI terminal emulator
///
/// Implements a subset of the VT100/xterm terminal protocol including:
/// - Cursor movement (CUU, CUD, CUF, CUB, CUP, etc.)
/// - Screen clearing (ED, EL)
/// - Text attributes (SGR - colors, bold, italic, underline)
/// - Scrolling regions
/// - Line wrapping
/// - Scrollback buffer
pub struct TerminalEmulator {
    cols: usize,
    rows: usize,
    grid: Vec<Vec<Cell>>,
    cursor: Cursor,
    saved_cursor: Option<Cursor>,
    scroll_top: usize,
    scroll_bottom: usize,
    scrollback: VecDeque<Vec<Cell>>,
    scrollback_limit: usize,
    parse_state: ParseState,
    csi_params: Vec<u16>,
    csi_intermediate: Vec<u8>,
    osc_string: String,
    current_attr: Cell,
    alternate_screen: Option<(Vec<Vec<Cell>>, Cursor)>,
    wrap_next: bool,
    origin_mode: bool,
    auto_wrap: bool,
    bracketed_paste: bool,
    title: String,
}

impl TerminalEmulator {
    /// Create a new terminal emulator with the given dimensions
    pub fn new(cols: usize, rows: usize) -> Self {
        let grid = vec![vec![Cell::default(); cols]; rows];
        Self {
            cols,
            rows,
            grid,
            cursor: Cursor::default(),
            saved_cursor: None,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            scrollback: VecDeque::new(),
            scrollback_limit: 10000,
            parse_state: ParseState::Normal,
            csi_params: Vec::new(),
            csi_intermediate: Vec::new(),
            osc_string: String::new(),
            current_attr: Cell::default(),
            alternate_screen: None,
            wrap_next: false,
            origin_mode: false,
            auto_wrap: true,
            bracketed_paste: false,
            title: String::new(),
        }
    }

    /// Process incoming data bytes from the SSH channel
    pub fn process(&mut self, data: &[u8]) {
        for &byte in data {
            match self.parse_state {
                ParseState::Normal => self.process_normal(byte),
                ParseState::Escape => self.process_escape(byte),
                ParseState::Csi => self.process_csi(byte),
                ParseState::Osc => self.process_osc(byte),
                ParseState::OscString => self.process_osc_string(byte),
            }
        }
    }

    fn process_normal(&mut self, byte: u8) {
        match byte {
            0x00..=0x06 | 0x0e..=0x1a | 0x1c..=0x1f => {
                // Ignored control characters
            }
            0x07 => {
                // BEL - bell
            }
            0x08 => {
                // BS - backspace
                if self.cursor.col > 0 {
                    self.cursor.col -= 1;
                    self.wrap_next = false;
                }
            }
            0x09 => {
                // HT - horizontal tab
                let next_tab = ((self.cursor.col / 8) + 1) * 8;
                self.cursor.col = next_tab.min(self.cols - 1);
            }
            0x0a..=0x0c => {
                // LF, VT, FF - line feed
                self.linefeed();
            }
            0x0d => {
                // CR - carriage return
                self.cursor.col = 0;
                self.wrap_next = false;
            }
            0x1b => {
                // ESC - start escape sequence
                self.parse_state = ParseState::Escape;
            }
            _ => {
                // Printable character
                self.put_char(byte as char);
            }
        }
    }

    fn process_escape(&mut self, byte: u8) {
        match byte {
            b'[' => {
                self.parse_state = ParseState::Csi;
                self.csi_params.clear();
                self.csi_intermediate.clear();
            }
            b']' => {
                self.parse_state = ParseState::Osc;
                self.osc_string.clear();
            }
            b'7' => {
                // Save cursor
                self.saved_cursor = Some(self.cursor.clone());
                self.parse_state = ParseState::Normal;
            }
            b'8' => {
                // Restore cursor
                if let Some(saved) = self.saved_cursor.clone() {
                    self.cursor = saved;
                }
                self.parse_state = ParseState::Normal;
            }
            b'D' => {
                // Index - move cursor down, scroll if needed
                self.linefeed();
                self.parse_state = ParseState::Normal;
            }
            b'M' => {
                // Reverse index - move cursor up, scroll if needed
                if self.cursor.row == self.scroll_top {
                    self.scroll_down();
                } else if self.cursor.row > 0 {
                    self.cursor.row -= 1;
                }
                self.parse_state = ParseState::Normal;
            }
            b'c' => {
                // Reset
                self.reset();
                self.parse_state = ParseState::Normal;
            }
            _ => {
                self.parse_state = ParseState::Normal;
            }
        }
    }

    fn process_csi(&mut self, byte: u8) {
        match byte {
            b'0'..=b'9' => {
                if self.csi_params.is_empty() {
                    self.csi_params.push(0);
                }
                let last = self.csi_params.last_mut().unwrap();
                *last = last.saturating_mul(10).saturating_add((byte - b'0') as u16);
            }
            b';' => {
                if self.csi_params.is_empty() {
                    self.csi_params.push(0);
                }
                self.csi_params.push(0);
            }
            b' '..=b'/' => {
                self.csi_intermediate.push(byte);
            }
            b'@'..=b'~' => {
                self.execute_csi(byte);
                self.parse_state = ParseState::Normal;
            }
            _ => {
                self.parse_state = ParseState::Normal;
            }
        }
    }

    fn process_osc(&mut self, byte: u8) {
        match byte {
            b'0'..=b'9' | b';' => {
                self.osc_string.push(byte as char);
                self.parse_state = ParseState::OscString;
            }
            0x07 => {
                self.parse_state = ParseState::Normal;
            }
            _ => {
                self.osc_string.push(byte as char);
                self.parse_state = ParseState::OscString;
            }
        }
    }

    fn process_osc_string(&mut self, byte: u8) {
        match byte {
            0x07 => {
                // BEL - end of OSC
                self.execute_osc();
                self.parse_state = ParseState::Normal;
            }
            0x1b => {
                // Could be ST (\x1b\\)
                self.execute_osc();
                self.parse_state = ParseState::Normal;
            }
            _ => {
                self.osc_string.push(byte as char);
            }
        }
    }

    fn execute_osc(&mut self) {
        if let Some(semi_pos) = self.osc_string.find(';') {
            let cmd = &self.osc_string[..semi_pos];
            let data = &self.osc_string[semi_pos + 1..];
            match cmd {
                "0" | "2" => {
                    self.title = data.to_string();
                }
                _ => {}
            }
        }
    }

    fn execute_csi(&mut self, cmd: u8) {
        let params = self.csi_params.clone();
        let param =
            |i: usize, default: u16| -> u16 { params.get(i).copied().unwrap_or(default).max(1) };
        let param0 = |i: usize, default: u16| -> u16 { params.get(i).copied().unwrap_or(default) };

        match cmd {
            b'A' => {
                // CUU - Cursor Up
                let n = param(0, 1) as usize;
                self.cursor.row = self.cursor.row.saturating_sub(n);
                self.wrap_next = false;
            }
            b'B' => {
                // CUD - Cursor Down
                let n = param(0, 1) as usize;
                self.cursor.row = (self.cursor.row + n).min(self.rows - 1);
                self.wrap_next = false;
            }
            b'C' => {
                // CUF - Cursor Forward
                let n = param(0, 1) as usize;
                self.cursor.col = (self.cursor.col + n).min(self.cols - 1);
                self.wrap_next = false;
            }
            b'D' => {
                // CUB - Cursor Backward
                let n = param(0, 1) as usize;
                self.cursor.col = self.cursor.col.saturating_sub(n);
                self.wrap_next = false;
            }
            b'E' => {
                // CNL - Cursor Next Line
                let n = param(0, 1) as usize;
                self.cursor.row = (self.cursor.row + n).min(self.rows - 1);
                self.cursor.col = 0;
                self.wrap_next = false;
            }
            b'F' => {
                // CPL - Cursor Previous Line
                let n = param(0, 1) as usize;
                self.cursor.row = self.cursor.row.saturating_sub(n);
                self.cursor.col = 0;
                self.wrap_next = false;
            }
            b'G' => {
                // CHA - Cursor Horizontal Absolute
                let n = param(0, 1) as usize;
                self.cursor.col = (n - 1).min(self.cols - 1);
                self.wrap_next = false;
            }
            b'H' | b'f' => {
                // CUP - Cursor Position
                let row = param(0, 1) as usize;
                let col = param(1, 1) as usize;
                self.cursor.row = (row - 1).min(self.rows - 1);
                self.cursor.col = (col - 1).min(self.cols - 1);
                self.wrap_next = false;
            }
            b'J' => {
                // ED - Erase in Display
                let mode = param0(0, 0);
                match mode {
                    0 => {
                        // Clear from cursor to end
                        self.clear_row_from(self.cursor.row, self.cursor.col);
                        for row in (self.cursor.row + 1)..self.rows {
                            self.clear_row(row);
                        }
                    }
                    1 => {
                        // Clear from start to cursor
                        for row in 0..self.cursor.row {
                            self.clear_row(row);
                        }
                        self.clear_row_to(self.cursor.row, self.cursor.col);
                    }
                    2 | 3 => {
                        // Clear entire screen
                        for row in 0..self.rows {
                            self.clear_row(row);
                        }
                    }
                    _ => {}
                }
            }
            b'K' => {
                // EL - Erase in Line
                let mode = param0(0, 0);
                match mode {
                    0 => self.clear_row_from(self.cursor.row, self.cursor.col),
                    1 => self.clear_row_to(self.cursor.row, self.cursor.col),
                    2 => self.clear_row(self.cursor.row),
                    _ => {}
                }
            }
            b'L' => {
                // IL - Insert Lines
                let n = param(0, 1) as usize;
                for _ in 0..n {
                    if self.cursor.row <= self.scroll_bottom {
                        self.grid.remove(self.scroll_bottom);
                        self.grid
                            .insert(self.cursor.row, vec![Cell::default(); self.cols]);
                    }
                }
            }
            b'M' => {
                // DL - Delete Lines
                let n = param(0, 1) as usize;
                for _ in 0..n {
                    if self.cursor.row <= self.scroll_bottom {
                        self.grid.remove(self.cursor.row);
                        self.grid
                            .insert(self.scroll_bottom, vec![Cell::default(); self.cols]);
                    }
                }
            }
            b'P' => {
                // DCH - Delete Characters
                let n = param(0, 1) as usize;
                let row = self.cursor.row;
                let col = self.cursor.col;
                for _ in 0..n {
                    if col < self.cols {
                        self.grid[row].remove(col);
                        self.grid[row].push(Cell::default());
                    }
                }
            }
            b'S' => {
                // SU - Scroll Up
                let n = param(0, 1) as usize;
                for _ in 0..n {
                    self.scroll_up();
                }
            }
            b'T' => {
                // SD - Scroll Down
                let n = param(0, 1) as usize;
                for _ in 0..n {
                    self.scroll_down();
                }
            }
            b'X' => {
                // ECH - Erase Characters
                let n = param(0, 1) as usize;
                let row = self.cursor.row;
                for i in 0..n {
                    let col = self.cursor.col + i;
                    if col < self.cols {
                        self.grid[row][col] = Cell::default();
                    }
                }
            }
            b'd' => {
                // VPA - Line Position Absolute
                let n = param(0, 1) as usize;
                self.cursor.row = (n - 1).min(self.rows - 1);
                self.wrap_next = false;
            }
            b'h' => {
                // SM - Set Mode (with ? prefix in intermediate)
                if self.csi_intermediate.first() == Some(&b'?') {
                    for p in &params {
                        match p {
                            1 => {} // DECCKM - Application Cursor Keys
                            25 => self.cursor.visible = true,
                            47 | 1047 => self.enter_alternate_screen(),
                            1049 => {
                                self.saved_cursor = Some(self.cursor.clone());
                                self.enter_alternate_screen();
                            }
                            2004 => self.bracketed_paste = true,
                            _ => {}
                        }
                    }
                }
            }
            b'l' => {
                // RM - Reset Mode
                if self.csi_intermediate.first() == Some(&b'?') {
                    for p in &params {
                        match p {
                            1 => {} // DECCKM
                            25 => self.cursor.visible = false,
                            47 | 1047 => self.leave_alternate_screen(),
                            1049 => {
                                self.leave_alternate_screen();
                                if let Some(saved) = self.saved_cursor.clone() {
                                    self.cursor = saved;
                                }
                            }
                            2004 => self.bracketed_paste = false,
                            _ => {}
                        }
                    }
                }
            }
            b'm' => {
                // SGR - Select Graphic Rendition
                self.execute_sgr();
            }
            b'r' => {
                // DECSTBM - Set Top and Bottom Margins
                let top = param(0, 1) as usize;
                let bottom = params.get(1).copied().unwrap_or(self.rows as u16) as usize;
                self.scroll_top = (top - 1).min(self.rows - 1);
                self.scroll_bottom = (bottom - 1).min(self.rows - 1);
                self.cursor.row = 0;
                self.cursor.col = 0;
                self.wrap_next = false;
            }
            b'@' => {
                // ICH - Insert Characters
                let n = param(0, 1) as usize;
                let row = self.cursor.row;
                let col = self.cursor.col;
                for _ in 0..n {
                    if col < self.cols {
                        self.grid[row].insert(col, Cell::default());
                        self.grid[row].truncate(self.cols);
                    }
                }
            }
            b'n' => {
                // DSR - Device Status Report (we don't respond but parse it)
            }
            b'c' => {
                // DA - Device Attributes (we don't respond but parse it)
            }
            _ => {
                // Unknown CSI sequence
            }
        }
    }

    fn execute_sgr(&mut self) {
        let params = self.csi_params.clone();
        if params.is_empty() {
            self.current_attr = Cell::default();
            return;
        }

        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => self.current_attr = Cell::default(),
                1 => self.current_attr.bold = true,
                3 => self.current_attr.italic = true,
                4 => self.current_attr.underline = true,
                7 => self.current_attr.inverse = true,
                22 => self.current_attr.bold = false,
                23 => self.current_attr.italic = false,
                24 => self.current_attr.underline = false,
                27 => self.current_attr.inverse = false,
                30..=37 => {
                    self.current_attr.fg = CellColor::Ansi((params[i] - 30) as u8);
                }
                38 => {
                    if i + 1 < params.len() {
                        match params[i + 1] {
                            5 => {
                                // 256 color
                                if i + 2 < params.len() {
                                    self.current_attr.fg = CellColor::Palette(params[i + 2] as u8);
                                    i += 2;
                                }
                            }
                            2 => {
                                // RGB
                                if i + 4 < params.len() {
                                    self.current_attr.fg = CellColor::Rgb(
                                        params[i + 2] as u8,
                                        params[i + 3] as u8,
                                        params[i + 4] as u8,
                                    );
                                    i += 4;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                39 => self.current_attr.fg = CellColor::Default,
                40..=47 => {
                    self.current_attr.bg = CellColor::Ansi((params[i] - 40) as u8);
                }
                48 => {
                    if i + 1 < params.len() {
                        match params[i + 1] {
                            5 => {
                                if i + 2 < params.len() {
                                    self.current_attr.bg = CellColor::Palette(params[i + 2] as u8);
                                    i += 2;
                                }
                            }
                            2 => {
                                if i + 4 < params.len() {
                                    self.current_attr.bg = CellColor::Rgb(
                                        params[i + 2] as u8,
                                        params[i + 3] as u8,
                                        params[i + 4] as u8,
                                    );
                                    i += 4;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                49 => self.current_attr.bg = CellColor::Default,
                90..=97 => {
                    self.current_attr.fg = CellColor::Ansi((params[i] - 90 + 8) as u8);
                }
                100..=107 => {
                    self.current_attr.bg = CellColor::Ansi((params[i] - 100 + 8) as u8);
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn put_char(&mut self, ch: char) {
        if self.wrap_next && self.auto_wrap {
            self.cursor.col = 0;
            self.linefeed();
            self.wrap_next = false;
        }

        if self.cursor.col < self.cols && self.cursor.row < self.rows {
            self.grid[self.cursor.row][self.cursor.col] = Cell {
                ch,
                fg: self.current_attr.fg,
                bg: self.current_attr.bg,
                bold: self.current_attr.bold,
                italic: self.current_attr.italic,
                underline: self.current_attr.underline,
                inverse: self.current_attr.inverse,
            };

            if self.cursor.col + 1 >= self.cols {
                self.wrap_next = true;
            } else {
                self.cursor.col += 1;
            }
        }
    }

    fn linefeed(&mut self) {
        if self.cursor.row == self.scroll_bottom {
            self.scroll_up();
        } else if self.cursor.row < self.rows - 1 {
            self.cursor.row += 1;
        }
        self.wrap_next = false;
    }

    fn scroll_up(&mut self) {
        // Move the top line into scrollback
        if self.scroll_top == 0 {
            let line = self.grid[self.scroll_top].clone();
            self.scrollback.push_back(line);
            if self.scrollback.len() > self.scrollback_limit {
                self.scrollback.pop_front();
            }
        }

        self.grid.remove(self.scroll_top);
        self.grid
            .insert(self.scroll_bottom, vec![Cell::default(); self.cols]);
    }

    fn scroll_down(&mut self) {
        self.grid.remove(self.scroll_bottom);
        self.grid
            .insert(self.scroll_top, vec![Cell::default(); self.cols]);
    }

    fn clear_row(&mut self, row: usize) {
        if row < self.rows {
            self.grid[row] = vec![Cell::default(); self.cols];
        }
    }

    fn clear_row_from(&mut self, row: usize, col: usize) {
        if row < self.rows {
            for c in col..self.cols {
                self.grid[row][c] = Cell::default();
            }
        }
    }

    fn clear_row_to(&mut self, row: usize, col: usize) {
        if row < self.rows {
            for c in 0..=col.min(self.cols - 1) {
                self.grid[row][c] = Cell::default();
            }
        }
    }

    fn enter_alternate_screen(&mut self) {
        let saved_grid = self.grid.clone();
        let saved_cursor = self.cursor.clone();
        self.alternate_screen = Some((saved_grid, saved_cursor));
        self.grid = vec![vec![Cell::default(); self.cols]; self.rows];
        self.cursor = Cursor::default();
    }

    fn leave_alternate_screen(&mut self) {
        if let Some((grid, cursor)) = self.alternate_screen.take() {
            self.grid = grid;
            self.cursor = cursor;
        }
    }

    fn reset(&mut self) {
        self.grid = vec![vec![Cell::default(); self.cols]; self.rows];
        self.cursor = Cursor::default();
        self.current_attr = Cell::default();
        self.scroll_top = 0;
        self.scroll_bottom = self.rows - 1;
        self.wrap_next = false;
        self.origin_mode = false;
        self.auto_wrap = true;
        self.bracketed_paste = false;
    }

    /// Resize the terminal
    pub fn resize(&mut self, new_cols: usize, new_rows: usize) {
        let mut new_grid = vec![vec![Cell::default(); new_cols]; new_rows];

        let copy_rows = self.rows.min(new_rows);
        let copy_cols = self.cols.min(new_cols);

        for row in 0..copy_rows {
            for col in 0..copy_cols {
                new_grid[row][col] = self.grid[row][col].clone();
            }
        }

        self.grid = new_grid;
        self.cols = new_cols;
        self.rows = new_rows;
        self.scroll_bottom = new_rows - 1;

        // Ensure cursor is within bounds
        self.cursor.row = self.cursor.row.min(new_rows - 1);
        self.cursor.col = self.cursor.col.min(new_cols - 1);
    }

    /// Get the current grid for rendering
    pub fn grid(&self) -> &Vec<Vec<Cell>> {
        &self.grid
    }

    /// Get the cursor state
    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    /// Get the terminal dimensions
    pub fn size(&self) -> (usize, usize) {
        (self.cols, self.rows)
    }

    /// Get the scrollback buffer
    pub fn scrollback(&self) -> &VecDeque<Vec<Cell>> {
        &self.scrollback
    }

    /// Get the terminal title
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Check if bracketed paste mode is enabled
    pub fn bracketed_paste_enabled(&self) -> bool {
        self.bracketed_paste
    }
}
