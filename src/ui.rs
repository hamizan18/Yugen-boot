use core::fmt::{self, Write};

use crate::animation::{ease_in, ease_out, lerp, smoothstep};
use crate::font::Font;
use crate::graphics::{Color, Graphics};
use crate::icons::{self, Icon};
use crate::input::Action;

const DARK: Color = Color::new(16, 19, 16);
const PANEL: Color = Color::new(27, 36, 29);
const BORDER: Color = Color::new(52, 66, 52);
const SAGE: Color = Color::new(154, 175, 146);
const LIGHT: Color = Color::new(225, 231, 220);
const MUTED: Color = Color::new(132, 150, 128);

pub const TIMEOUT_SECONDS: u32 = 10;
const INTRO_DURATION: f32 = 2.4;
const TRANSITION_DURATION: f32 = 0.55;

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Intro,
    Menu,
    ToLoading,
    Loading,
    ToMenu,
}

pub struct UiState {
    phase: Phase,
    phase_time: f32,
    selected: usize,
    remaining: f32,
    paused: bool,
    highlights: [f32; ENTRIES.len()],
    selection_position: f32,
    confirm_quiet: f32,
    spinner_time: f32,
}

impl UiState {
    pub fn new() -> Self {
        Self {
            phase: Phase::Intro,
            phase_time: 0.0,
            selected: 0,
            remaining: TIMEOUT_SECONDS as f32,
            paused: false,
            highlights: [1.0, 0.0, 0.0],
            spinner_time: 0.0,
            confirm_quiet: 1.0,
            selection_position: 0.0,
        }
    }

    /// Returns true only when the caller should exit the application.
    pub fn handle(&mut self, action: Action) -> bool {
        if action == Action::Exit {
            return true;
        }
        // Basic UEFI input reports key events, not releases. Require a short
        // quiet period between confirmations to discard queued repeats.
        if action == Action::Confirm {
            let ready = self.confirm_quiet >= 0.25;
            self.confirm_quiet = 0.0;
            if !ready {
                return false;
            }
        }
        match self.phase {
            Phase::Intro => {
                // Consume the skip key; in particular Enter must not select.
                self.phase = Phase::Menu;
                self.phase_time = 0.0;
            }
            Phase::Menu => match action {
                Action::Up => {
                    self.selected = (self.selected + ENTRIES.len() - 1) % ENTRIES.len();
                    self.paused = true;
                }
                Action::Down => {
                    self.selected = (self.selected + 1) % ENTRIES.len();
                    self.paused = true;
                }
                Action::Confirm => self.select(),
                Action::Exit => {}
            },
            Phase::Loading => {
                if action == Action::Confirm {
                    self.phase = Phase::ToMenu;
                    self.phase_time = 0.0;
                    self.paused = true;
                }
            }
            Phase::ToLoading | Phase::ToMenu => {}
        }
        false
    }

    fn select(&mut self) {
        self.paused = true;
        self.phase = Phase::ToLoading;
        self.phase_time = 0.0;
    }

    /// Advances by elapsed wall-clock seconds. Negative and non-finite deltas are ignored.
    pub fn update(&mut self, delta_seconds: f32) {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return;
        }
        self.confirm_quiet = (self.confirm_quiet + delta_seconds).min(1.0);
        self.spinner_time = (self.spinner_time + delta_seconds % 1.0) % 1.0;
        // A slow frame must not turn a smooth selection into an instant jump.
        let blend = delta_seconds / (0.2 + delta_seconds);
        self.selection_position = lerp(self.selection_position, self.selected as f32, blend);
        for (index, value) in self.highlights.iter_mut().enumerate() {
            let target = if index == self.selected { 1.0 } else { 0.0 };
            *value = lerp(*value, target, blend);
        }

        let mut left = delta_seconds;
        while left > 0.0 {
            match self.phase {
                Phase::Intro | Phase::ToLoading | Phase::ToMenu => {
                    let duration = if self.phase == Phase::Intro {
                        INTRO_DURATION
                    } else {
                        TRANSITION_DURATION
                    };
                    let step = left.min((duration - self.phase_time).max(0.0));
                    self.phase_time += step;
                    left -= step;
                    if self.phase_time >= duration {
                        self.phase = match self.phase {
                            Phase::Intro | Phase::ToMenu => Phase::Menu,
                            Phase::ToLoading => Phase::Loading,
                            _ => unreachable!(),
                        };
                        self.phase_time = 0.0;
                    } else {
                        break;
                    }
                }
                Phase::Menu if !self.paused => {
                    if left >= self.remaining {
                        left -= self.remaining;
                        self.remaining = 0.0;
                        self.select();
                    } else {
                        self.remaining -= left;
                        break;
                    }
                }
                Phase::Menu | Phase::Loading => break,
            }
        }
    }

    /// Scene reveal in the range 0..=1, independent of menu transitions.
    pub fn ambient_reveal(&self) -> f32 {
        if self.phase == Phase::Intro {
            ease((self.phase_time - 0.4) / 0.5)
        } else {
            1.0
        }
    }

    /// Black overlay opacity: intro landscape reveal, then a selection pulse.
    pub fn scene_dim(&self) -> u8 {
        match self.phase {
            Phase::Intro => (255.0 * (1.0 - smoothstep(self.phase_time / 0.6))) as u8,
            Phase::ToLoading => {
                let t = self.phase_time / TRANSITION_DURATION;
                (100.0 * smoothstep(if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 })) as u8
            }
            _ => 0,
        }
    }
}

fn ease(t: f32) -> f32 {
    smoothstep(t)
}

fn reveal(time: f32, start: f32, duration: f32) -> f32 {
    ease((time - start) / duration)
}

fn faded(color: Color, amount: f32) -> Color {
    DARK.lerp(color, amount.clamp(0.0, 1.0))
}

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
        Self {
            scale,
            offset_x: ((w - 640.0 * scale) / 2.0) as i32,
            offset_y: ((h - 360.0 * scale) / 2.0) as i32,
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

/// Draws the interface over the scene already rendered by the caller.
pub fn render(gfx: &mut Graphics, font: &Font, state: &UiState) {
    let layout = Layout::new(gfx);
    let (header, title, menu, footer, loading) = match state.phase {
        Phase::Intro => (
            reveal(state.phase_time, 0.9, 0.3),
            reveal(state.phase_time, 1.2, 0.35),
            reveal(state.phase_time, 1.45, 0.75),
            reveal(state.phase_time, 2.05, 0.35),
            0.0,
        ),
        Phase::Menu => (1.0, 1.0, 1.0, 1.0, 0.0),
        Phase::ToLoading => {
            let t = state.phase_time / TRANSITION_DURATION;
            let menu = 1.0 - ease_in(t * 2.0);
            let loading = ease_out((t - 0.5) * 2.0);
            (1.0, menu, menu, menu, loading)
        }
        Phase::Loading => (1.0, 0.0, 0.0, 0.0, 1.0),
        Phase::ToMenu => {
            let t = state.phase_time / TRANSITION_DURATION;
            let loading = 1.0 - ease_in(t * 2.0);
            let menu = ease_out((t - 0.5) * 2.0);
            (1.0, menu, menu, menu, loading)
        }
    };
    if header > 0.0 {
        draw_header(gfx, font, &layout, header);
    }
    if title > 0.0 {
        draw_title(gfx, font, &layout, title);
    }
    if menu > 0.0 {
        draw_menu(gfx, font, state, &layout, menu);
    }
    if footer > 0.0 {
        draw_countdown(gfx, font, state, &layout, footer);
        draw_footer(gfx, font, &layout, footer);
    }
    if loading > 0.0 {
        draw_loading(gfx, font, state, &layout, loading);
    }
}

fn draw_header(gfx: &mut Graphics, font: &Font, l: &Layout, alpha: f32) {
    let size = l.px(10).max(1);
    font.draw_text(
        gfx,
        "YŪGEN / BOOT SYSTEM",
        l.x(28),
        l.y(18),
        size,
        faded(SAGE, alpha),
    );
    let size = l.px(12).max(1);
    font.draw_text(
        gfx,
        "幽玄",
        l.x(612) - font.measure_text("幽玄", size),
        l.y(17),
        size,
        faded(SAGE, alpha),
    );
}

fn draw_title(gfx: &mut Graphics, font: &Font, l: &Layout, alpha: f32) {
    let shift = ((1.0 - alpha) * 12.0) as i32;
    font.draw_centered(
        gfx,
        "起動",
        l.x(320),
        l.y(45 + shift),
        l.px(34).max(1),
        faded(LIGHT, alpha),
    );
    font.draw_centered(
        gfx,
        "SELECT YOUR WORLD",
        l.x(320),
        l.y(98 + shift),
        l.px(10).max(1),
        faded(SAGE, alpha),
    );
}

fn draw_menu(gfx: &mut Graphics, font: &Font, state: &UiState, l: &Layout, alpha: f32) {
    let x = l.x(175);
    let width = l.px(290);
    let height = l.px(40);
    let border = l.px(1).max(1);
    // Draw all panels first so the selection bar can travel between rows.
    for index in 0..ENTRIES.len() {
        let item_alpha = if state.phase == Phase::Intro {
            reveal(state.phase_time, 1.45 + index as f32 * 0.12, 0.45)
        } else {
            alpha
        };
        if item_alpha <= 0.0 {
            continue;
        }
        let y = l.y(129 + index as i32 * 48);
        gfx.draw_rect(x, y, width, height, faded(BORDER, item_alpha));
        gfx.draw_rect(
            x + border,
            y + border,
            width - border * 2,
            height - border * 2,
            faded(PANEL, item_alpha),
        );
    }

    let bar_alpha = if state.phase == Phase::Intro {
        reveal(state.phase_time, 1.45, 0.45)
    } else {
        alpha
    };
    if bar_alpha > 0.0 {
        let y = l.y(129) + (l.px(48) as f32 * state.selection_position) as i32;
        gfx.draw_rect(x, y, width, height, faded(LIGHT, bar_alpha));
        gfx.draw_rect(
            x + border,
            y + border,
            width - border * 2,
            height - border * 2,
            faded(SAGE, bar_alpha),
        );
        let size = l.px(14).max(1);
        font.draw_text(
            gfx,
            ">",
            x + width - l.px(20),
            y + (height - font.line_height(size)) / 2,
            size,
            faded(DARK, bar_alpha),
        );
    }

    for (index, entry) in ENTRIES.iter().enumerate() {
        let item_alpha = if state.phase == Phase::Intro {
            reveal(state.phase_time, 1.45 + index as f32 * 0.12, 0.45)
        } else {
            alpha
        };
        if item_alpha <= 0.0 {
            continue;
        }
        let highlight = ease(state.highlights[index]);
        let y = l.y(129 + index as i32 * 48);
        let foreground = faded(LIGHT.lerp(DARK, highlight), item_alpha);
        let background = faded(PANEL.lerp(SAGE, highlight), item_alpha);
        let icon_size = l.px(18).max(6);
        icons::draw(
            gfx,
            entry.icon,
            x + l.px(16),
            y + (height - icon_size) / 2,
            icon_size,
            foreground,
            background,
        );
        let size = l.px(14).max(1);
        let text_y = y + (height - font.line_height(size)) / 2;
        font.draw_text(gfx, entry.name, x + l.px(50), text_y, size, foreground);
    }
}

// Small stack-backed formatter avoids allocating strings on every frame.
struct TextBuffer {
    bytes: [u8; 64],
    len: usize,
}

impl TextBuffer {
    fn new() -> Self {
        Self {
            bytes: [0; 64],
            len: 0,
        }
    }
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl Write for TextBuffer {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if text.len() > self.bytes.len() - self.len {
            return Err(fmt::Error);
        }
        self.bytes[self.len..self.len + text.len()].copy_from_slice(text.as_bytes());
        self.len += text.len();
        Ok(())
    }
}

fn draw_countdown(gfx: &mut Graphics, font: &Font, state: &UiState, l: &Layout, alpha: f32) {
    let x = l.x(230);
    let y = l.y(296);
    let width = l.px(180);
    let height = l.px(3).max(1);
    gfx.draw_rect(x, y, width, height, faded(BORDER, alpha));
    gfx.draw_rect(
        x,
        y,
        (width as f32 * (state.remaining / TIMEOUT_SECONDS as f32).clamp(0.0, 1.0)) as i32,
        height,
        faded(SAGE, alpha),
    );
    let mut text = TextBuffer::new();
    if state.paused {
        let _ = text.write_str("AWAITING SELECTION");
    } else {
        let seconds =
            state.remaining as u32 + u32::from(state.remaining > state.remaining as u32 as f32);
        let _ = write!(text, "AUTO BOOT IN {:02} SEC", seconds);
    }
    font.draw_centered(
        gfx,
        text.as_str(),
        l.x(320),
        l.y(304),
        l.px(10).max(1),
        faded(MUTED, alpha),
    );
}

fn draw_footer(gfx: &mut Graphics, font: &Font, l: &Layout, alpha: f32) {
    font.draw_centered(
        gfx,
        "↑ ↓ Navigate  ·  Enter Select  ·  Esc Exit",
        l.x(320),
        l.y(336),
        l.px(9).max(1),
        faded(MUTED, alpha),
    );
}

fn draw_loading(gfx: &mut Graphics, font: &Font, state: &UiState, l: &Layout, alpha: f32) {
    let entry = &ENTRIES[state.selected];
    let size = l.px(40).max(6);
    icons::draw(
        gfx,
        entry.icon,
        l.x(320) - size / 2,
        l.y(75),
        size,
        faded(SAGE, alpha),
        DARK,
    );
    font.draw_centered(
        gfx,
        "接続",
        l.x(320),
        l.y(130),
        l.px(30).max(1),
        faded(LIGHT, alpha),
    );
    // Eight discrete positions keep the spinner independent of floating-point trig.
    const DOTS: [(i32, i32); 8] = [
        (0, -12),
        (8, -8),
        (12, 0),
        (8, 8),
        (0, 12),
        (-8, 8),
        (-12, 0),
        (-8, -8),
    ];
    let head = (state.spinner_time * 8.0) as usize % DOTS.len();
    for (i, &(x, y)) in DOTS.iter().enumerate() {
        let age = (head + DOTS.len() - i) % DOTS.len();
        let brightness = (8 - age) as f32 / 8.0;
        gfx.draw_circle(
            l.x(320 + x),
            l.y(190 + y),
            l.px(2).max(1),
            faded(SAGE, alpha * brightness),
        );
    }
    let mut text = TextBuffer::new();
    let _ = write!(text, "SELECTED: {}", entry.name);
    font.draw_centered(
        gfx,
        text.as_str(),
        l.x(320),
        l.y(218),
        l.px(15).max(1),
        faded(SAGE, alpha),
    );
    font.draw_centered(
        gfx,
        "DEMO MODE - NO OS LOADED",
        l.x(320),
        l.y(250),
        l.px(10).max(1),
        faded(MUTED, alpha),
    );
    font.draw_centered(
        gfx,
        "Enter to return  ·  Esc Exit",
        l.x(320),
        l.y(310),
        l.px(10).max(1),
        faded(MUTED, alpha),
    );
}
