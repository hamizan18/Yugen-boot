use alloc::format;

use crate::font::Font;
use crate::graphics::{Color, Graphics};
use crate::icons::{self, Icon};
use crate::scene;

// ======================================
// COLOR PALETTE
// ======================================

const DARK: Color = Color::new(16, 19, 16);
const PANEL: Color = Color::new(27, 36, 29);
const BORDER: Color = Color::new(52, 66, 52);

const SAGE: Color = Color::new(154, 175, 146);
const LIGHT: Color = Color::new(225, 231, 220);
const MUTED: Color = Color::new(132, 150, 128);

pub const TIMEOUT_SECONDS: u32 = 10;

// ======================================
// MENU DATA
// ======================================

pub struct MenuEntry {
    pub name: &'static str,
    pub icon: Icon,
}

pub const ENTRIES: [MenuEntry; 3] = [
    MenuEntry {
        name: "Windows 11",
        icon: Icon::Windows,
    },
    MenuEntry {
        name: "Kali GNU/Linux",
        icon: Icon::Linux,
    },
    MenuEntry {
        name: "UEFI Settings",
        icon: Icon::Firmware,
    },
];

// ======================================
// UI STATE
// ======================================

pub struct UiState {
    pub selected: usize,
    pub remaining_ms: u32,
    pub paused: bool,
    pub confirmed: bool,
}

impl UiState {
    pub fn new() -> Self {
        Self {
            selected: 0,
            remaining_ms: TIMEOUT_SECONDS * 1000,
            paused: false,
            confirmed: false,
        }
    }

    pub fn move_up(&mut self) {
        self.selected = (self.selected + ENTRIES.len() - 1) % ENTRIES.len();

        self.paused = true;
    }

    pub fn move_down(&mut self) {
        self.selected = (self.selected + 1) % ENTRIES.len();

        self.paused = true;
    }

    pub fn selected_entry(&self) -> &MenuEntry {
        &ENTRIES[self.selected]
    }

    pub fn tick(&mut self, elapsed_ms: u32) {
        if !self.paused && !self.confirmed {
            self.remaining_ms = self.remaining_ms.saturating_sub(elapsed_ms);

            if self.remaining_ms == 0 {
                self.confirmed = true;
            }
        }
    }

    pub fn seconds_left(&self) -> u32 {
        self.remaining_ms.div_ceil(1000)
    }

    pub fn confirm(&mut self) {
        self.confirmed = true;
        self.paused = true;
    }

    pub fn return_to_menu(&mut self) {
        self.confirmed = false;
        self.paused = true;
    }
}

// ======================================
// RESPONSIVE LAYOUT
// ======================================

struct Layout {
    scale: f32,
    offset_x: i32,
    offset_y: i32,
}

impl Layout {
    fn new(gfx: &Graphics) -> Self {
        let w = gfx.width() as f32;
        let h = gfx.height() as f32;

        let scale = (w / 640.0).min(h / 360.0);

        let design_width = 640.0 * scale;
        let design_height = 360.0 * scale;

        Self {
            scale,
            offset_x: ((w - design_width) / 2.0) as i32,
            offset_y: ((h - design_height) / 2.0) as i32,
        }
    }

    fn px(&self, value: i32) -> i32 {
        (value as f32 * self.scale) as i32
    }

    fn x(&self, value: i32) -> i32 {
        self.offset_x + self.px(value)
    }

    fn y(&self, value: i32) -> i32 {
        self.offset_y + self.px(value)
    }
}

// ======================================
// MAIN UI RENDERER
// ======================================

pub fn render(gfx: &mut Graphics, font: &Font, state: &UiState) {
    let layout = Layout::new(gfx);

    // Background layer from Milestone 2.
    scene::render_background(gfx);

    // Draw persistent header.
    draw_header(gfx, font, &layout);

    if state.confirmed {
        draw_confirmation(gfx, font, state, &layout);
    } else {
        draw_title(gfx, font, &layout);

        draw_menu(gfx, font, state, &layout);

        draw_countdown(gfx, font, state, &layout);

        draw_footer(gfx, font, &layout);
    }
}

// ======================================
// HEADER
// ======================================

fn draw_header(gfx: &mut Graphics, font: &Font, layout: &Layout) {
    let size = layout.px(10).max(1);

    font.draw_text(
        gfx,
        "YŪGEN / BOOT SYSTEM",
        layout.x(28),
        layout.y(18),
        size,
        SAGE,
    );

    let jp = "幽玄";
    let jp_size = layout.px(12).max(1);

    let width = font.measure_text(jp, jp_size);

    font.draw_text(gfx, jp, layout.x(612) - width, layout.y(17), jp_size, SAGE);
}

// ======================================
// TITLE
// ======================================

fn draw_title(gfx: &mut Graphics, font: &Font, layout: &Layout) {
    font.draw_centered(
        gfx,
        "起動",
        layout.x(320),
        layout.y(45),
        layout.px(34).max(1),
        LIGHT,
    );

    font.draw_centered(
        gfx,
        "SELECT YOUR WORLD",
        layout.x(320),
        layout.y(98),
        layout.px(10).max(1),
        SAGE,
    );
}

// ======================================
// MENU
// ======================================

fn draw_menu(gfx: &mut Graphics, font: &Font, state: &UiState, layout: &Layout) {
    for (index, entry) in ENTRIES.iter().enumerate() {
        draw_menu_item(gfx, font, layout, entry, index, index == state.selected);
    }
}

fn draw_menu_item(
    gfx: &mut Graphics,
    font: &Font,
    layout: &Layout,
    entry: &MenuEntry,
    index: usize,
    selected: bool,
) {
    let x = layout.x(175);
    let y = layout.y(129 + index as i32 * 48);

    let width = layout.px(290);
    let height = layout.px(40);

    let border = layout.px(1).max(1);

    let background = if selected { SAGE } else { PANEL };

    let foreground = if selected { DARK } else { LIGHT };

    let border_color = if selected { LIGHT } else { BORDER };

    // Outer rectangle (border)
    gfx.draw_rect(x, y, width, height, border_color);

    // Inner rectangle
    gfx.draw_rect(
        x + border,
        y + border,
        width - border * 2,
        height - border * 2,
        background,
    );

    // OS icon
    let icon_size = layout.px(18).max(6);

    icons::draw(
        gfx,
        entry.icon,
        x + layout.px(16),
        y + (height - icon_size) / 2,
        icon_size,
        foreground,
        background,
    );

    // OS label
    let font_size = layout.px(14).max(1);
    let text_height = font.line_height(font_size);

    font.draw_text(
        gfx,
        entry.name,
        x + layout.px(50),
        y + (height - text_height) / 2,
        font_size,
        foreground,
    );

    if selected {
        font.draw_text(
            gfx,
            ">",
            x + width - layout.px(20),
            y + (height - text_height) / 2,
            font_size,
            DARK,
        );
    }
}

// ======================================
// COUNTDOWN
// ======================================

fn draw_countdown(gfx: &mut Graphics, font: &Font, state: &UiState, layout: &Layout) {
    let x = layout.x(230);
    let y = layout.y(296);

    let width = layout.px(180);
    let height = layout.px(3).max(1);

    gfx.draw_rect(x, y, width, height, BORDER);

    let ratio = state.remaining_ms as f32 / (TIMEOUT_SECONDS * 1000) as f32;

    let fill_width = (width as f32 * ratio.clamp(0.0, 1.0)) as i32;

    gfx.draw_rect(x, y, fill_width, height, SAGE);

    if state.paused {
        font.draw_centered(
            gfx,
            "AWAITING SELECTION",
            layout.x(320),
            layout.y(304),
            layout.px(10).max(1),
            MUTED,
        );
    } else {
        let message = format!("AUTO BOOT IN {:02} SEC", state.seconds_left());

        font.draw_centered(
            gfx,
            &message,
            layout.x(320),
            layout.y(304),
            layout.px(10).max(1),
            MUTED,
        );
    }
}

// ======================================
// FOOTER
// ======================================

fn draw_footer(gfx: &mut Graphics, font: &Font, layout: &Layout) {
    font.draw_centered(
        gfx,
        "↑ ↓ Navigate  ·  Enter Select  ·  Esc Exit",
        layout.x(320),
        layout.y(336),
        layout.px(9).max(1),
        MUTED,
    );
}

// ======================================
// SELECTION CONFIRMATION
// ======================================

fn draw_confirmation(gfx: &mut Graphics, font: &Font, state: &UiState, layout: &Layout) {
    let entry = state.selected_entry();

    let size = layout.px(40).max(6);

    icons::draw(
        gfx,
        entry.icon,
        layout.x(320) - size / 2,
        layout.y(92),
        size,
        SAGE,
        DARK,
    );

    font.draw_centered(
        gfx,
        "接続",
        layout.x(320),
        layout.y(144),
        layout.px(30).max(1),
        LIGHT,
    );

    let message = format!("SELECTED: {}", entry.name);

    font.draw_centered(
        gfx,
        &message,
        layout.x(320),
        layout.y(205),
        layout.px(15).max(1),
        SAGE,
    );

    font.draw_centered(
        gfx,
        "DEMO MODE - NO OS LOADED",
        layout.x(320),
        layout.y(236),
        layout.px(10).max(1),
        MUTED,
    );

    font.draw_centered(
        gfx,
        "Enter to return  ·  Esc Exit",
        layout.x(320),
        layout.y(310),
        layout.px(10).max(1),
        MUTED,
    );
}
