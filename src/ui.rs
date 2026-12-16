use alloc::vec;
use alloc::vec::Vec;

use core::fmt::{self, Write};

use crate::animation::{ease_in, ease_out, lerp, smoothstep};
use crate::config::Config;
use crate::discovery::{BootEntry, EntryKind};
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

const VISIBLE_ROWS: usize = 3;
const INTRO_DURATION: f32 = 2.4;
const TRANSITION_DURATION: f32 = 0.55;

fn entry_icon(kind: EntryKind) -> Icon {
    match kind {
        EntryKind::Windows => Icon::Windows,
        EntryKind::Linux => Icon::Linux,
        EntryKind::Generic | EntryKind::FirmwareSettings | EntryKind::ReturnToFirmware => {
            Icon::Firmware
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Intro,
    Menu,
    ToLoading,
    Loading,
    ToMenu,
}

pub struct UiState {
    entries: Vec<BootEntry>,
    phase: Phase,
    phase_time: f32,
    selected: usize,
    scroll: usize,
    remaining: f32,
    timeout: f32,
    paused: bool,
    animations: bool,
    highlights: Vec<f32>,
    selection_position: f32,
    confirm_quiet: f32,
    spinner_time: f32,
    request_pending: bool,
    boot_status: Option<(uefi::Status, bool)>,
    discovery_error: Option<uefi::Status>,
}

impl UiState {
    pub fn new(entries: Vec<BootEntry>, config: &Config) -> Self {
        let explicit = config.default_entry.as_ref().and_then(|id| {
            entries
                .iter()
                .position(|entry| entry.id == *id && entry.valid)
        });
        let selected = explicit
            .or_else(|| {
                entries.iter().position(|entry| {
                    entry.valid && matches!(entry.kind, EntryKind::Windows | EntryKind::Linux)
                })
            })
            .unwrap_or(0);
        let auto_allowed = entries.get(selected).is_some_and(|entry| {
            (config.default_entry.is_none() || explicit.is_some())
                && entry.valid
                && (matches!(entry.kind, EntryKind::Windows | EntryKind::Linux)
                    || (entry.kind == EntryKind::Generic && explicit == Some(selected)))
        });
        let scroll = selected.saturating_sub(VISIBLE_ROWS - 1);
        let mut highlights = vec![0.0; entries.len()];
        if let Some(value) = highlights.get_mut(selected) {
            *value = 1.0;
        }
        Self {
            entries,
            phase: if config.animations {
                Phase::Intro
            } else {
                Phase::Menu
            },
            phase_time: 0.0,
            selected,
            scroll,
            remaining: config.timeout_seconds as f32,
            timeout: config.timeout_seconds as f32,
            paused: !config.countdown_enabled || !auto_allowed,
            animations: config.animations,
            highlights,
            selection_position: (selected - scroll) as f32,
            confirm_quiet: 1.0,
            spinner_time: 0.0,
            request_pending: false,
            boot_status: None,
            discovery_error: None,
        }
    }

    /// Whether the caller should animate the background scene.
    pub fn animations_enabled(&self) -> bool {
        self.animations
    }

    /// Returns true only when the caller should exit to firmware.
    pub fn handle(&mut self, action: Action) -> bool {
        if action == Action::Exit {
            return true;
        }
        // UEFI reports key presses rather than releases; discard queued repeats.
        if action == Action::Confirm {
            let ready = self.confirm_quiet >= 0.25;
            self.confirm_quiet = 0.0;
            if !ready {
                return false;
            }
        }
        match self.phase {
            Phase::Intro => {
                self.phase = Phase::Menu;
                self.phase_time = 0.0;
            }
            Phase::Menu => match action {
                Action::Up | Action::Down if !self.entries.is_empty() => {
                    self.selected = if action == Action::Up {
                        (self.selected + self.entries.len() - 1) % self.entries.len()
                    } else {
                        (self.selected + 1) % self.entries.len()
                    };
                    self.paused = true;
                    let old_scroll = self.scroll;
                    if self.selected < self.scroll {
                        self.scroll = self.selected;
                    } else if self.selected >= self.scroll + VISIBLE_ROWS {
                        self.scroll = self.selected + 1 - VISIBLE_ROWS;
                    }
                    if old_scroll != self.scroll || !self.animations {
                        self.selection_position = (self.selected - self.scroll) as f32;
                    }
                    if !self.animations {
                        for (index, value) in self.highlights.iter_mut().enumerate() {
                            *value = if index == self.selected { 1.0 } else { 0.0 };
                        }
                    }
                }
                Action::Confirm => {
                    if let Some(entry) = self.entries.get(self.selected) {
                        if entry.valid && entry.kind == EntryKind::ReturnToFirmware {
                            return true;
                        }
                        if entry.valid {
                            self.select();
                        }
                    }
                }
                _ => {}
            },
            Phase::Loading if self.boot_status.is_some() && action == Action::Confirm => {
                self.phase = if self.animations {
                    Phase::ToMenu
                } else {
                    Phase::Menu
                };
                self.phase_time = 0.0;
                self.paused = true;
                self.boot_status = None;
            }
            _ => {}
        }
        false
    }

    fn select(&mut self) {
        self.paused = true;
        self.boot_status = None;
        self.phase = if self.animations {
            Phase::ToLoading
        } else {
            Phase::Loading
        };
        self.phase_time = 0.0;
        self.request_pending = !self.animations;
    }

    /// The target is frozen from selection until the result is dismissed.
    pub fn take_boot_request(&mut self) -> Option<BootEntry> {
        if self.phase == Phase::Loading && self.request_pending {
            self.request_pending = false;
            self.entries.get(self.selected).cloned()
        } else {
            None
        }
    }

    /// A returned image is not an indication that an operating system booted.
    pub fn boot_result(&mut self, status: uefi::Status, started: bool) {
        if self.phase == Phase::Loading && !self.request_pending {
            self.boot_status = Some((status, started));
            self.paused = true;
        }
    }

    pub fn set_discovery_error(&mut self, status: uefi::Status) {
        self.discovery_error = Some(status);
    }

    /// Advances by elapsed wall-clock seconds. Negative and non-finite deltas are ignored.
    pub fn update(&mut self, delta_seconds: f32) {
        if !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return;
        }
        self.confirm_quiet = (self.confirm_quiet + delta_seconds).min(1.0);
        if self.animations {
            self.spinner_time = (self.spinner_time + delta_seconds % 1.0) % 1.0;
        }
        let blend = if self.animations {
            delta_seconds / (0.2 + delta_seconds)
        } else {
            1.0
        };
        self.selection_position = lerp(
            self.selection_position,
            (self.selected - self.scroll) as f32,
            blend,
        );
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
                            Phase::ToLoading => {
                                self.request_pending = true;
                                Phase::Loading
                            }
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

    pub fn ambient_reveal(&self) -> f32 {
        if self.phase == Phase::Intro {
            ease((self.phase_time - 0.4) / 0.5)
        } else {
            1.0
        }
    }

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
    if let Some(status) = state.discovery_error {
        let mut text = TextBuffer::new();
        let _ = write!(text, "DISCOVERY FAILED: {:?}", status);
        font.draw_centered(
            gfx,
            text.as_str(),
            l.x(320),
            l.y(112),
            l.px(9).max(1),
            faded(MUTED, alpha),
        );
    } else if !state.entries.iter().any(|entry| {
        entry.valid
            && matches!(
                entry.kind,
                EntryKind::Windows | EntryKind::Linux | EntryKind::Generic
            )
    }) {
        font.draw_centered(
            gfx,
            "NO BOOTABLE ENTRIES FOUND",
            l.x(320),
            l.y(112),
            l.px(9).max(1),
            faded(MUTED, alpha),
        );
    }
    if state.entries.is_empty() {
        font.draw_centered(
            gfx,
            "NO BOOT TARGETS FOUND",
            l.x(320),
            l.y(175),
            l.px(12).max(1),
            faded(MUTED, alpha),
        );
        return;
    }
    // Draw all panels first so the selection bar can travel between rows.
    for index in 0..state
        .entries
        .len()
        .saturating_sub(state.scroll)
        .min(VISIBLE_ROWS)
    {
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

    for (row, entry) in state
        .entries
        .iter()
        .skip(state.scroll)
        .take(VISIBLE_ROWS)
        .enumerate()
    {
        let index = state.scroll + row;
        let item_alpha = if state.phase == Phase::Intro {
            reveal(state.phase_time, 1.45 + row as f32 * 0.12, 0.45)
        } else {
            alpha
        };
        if item_alpha <= 0.0 {
            continue;
        }
        let highlight = ease(state.highlights[index]);
        let y = l.y(129 + row as i32 * 48);
        let foreground = faded(
            (if entry.valid { LIGHT } else { MUTED }).lerp(DARK, highlight),
            item_alpha,
        );
        let background = faded(PANEL.lerp(SAGE, highlight), item_alpha);
        let icon_size = l.px(18).max(6);
        icons::draw(
            gfx,
            entry_icon(entry.kind),
            x + l.px(16),
            y + (height - icon_size) / 2,
            icon_size,
            foreground,
            background,
        );
        let size = l.px(14).max(1);
        let text_y = y + (height - font.line_height(size)) / 2;
        draw_truncated(
            gfx,
            font,
            &entry.name,
            (x + l.px(50), text_y),
            size,
            width - l.px(78),
            foreground,
        );
    }
    let size = l.px(10).max(1);
    if state.scroll > 0 {
        font.draw_text(
            gfx,
            "^",
            x + width + l.px(8),
            l.y(129),
            size,
            faded(SAGE, alpha),
        );
    }
    if state.scroll + VISIBLE_ROWS < state.entries.len() {
        font.draw_text(
            gfx,
            "v",
            x + width + l.px(8),
            l.y(257),
            size,
            faded(SAGE, alpha),
        );
    }
    if let Some(entry) = state.entries.get(state.selected)
        && matches!(
            entry.kind,
            EntryKind::Windows | EntryKind::Linux | EntryKind::Generic
        )
    {
        let mut text = TextBuffer::new();
        let _ = write!(text, "ID: {}", entry.id);
        font.draw_centered(
            gfx,
            text.as_str(),
            l.x(320),
            l.y(279),
            l.px(8).max(1),
            faded(MUTED, alpha),
        );
    }
}

// Truncate at UTF-8 character boundaries using the actual rendered width.
fn draw_truncated(
    gfx: &mut Graphics,
    font: &Font,
    text: &str,
    (x, y): (i32, i32),
    size: i32,
    width: i32,
    color: Color,
) {
    if font.measure_text(text, size) <= width {
        font.draw_text(gfx, text, x, y, size, color);
        return;
    }
    let suffix = "...";
    let available = width - font.measure_text(suffix, size);
    if available < 0 {
        return;
    }
    let mut end = 0;
    let mut used = 0;
    for (offset, ch) in text.char_indices() {
        let mut encoded = [0; 4];
        let next_width = font.measure_text(ch.encode_utf8(&mut encoded), size);
        if used + next_width > available {
            break;
        }
        used += next_width;
        end = offset + ch.len_utf8();
    }
    let prefix = &text[..end];
    font.draw_text(gfx, prefix, x, y, size, color);
    font.draw_text(gfx, suffix, x + used, y, size, color);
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
        (width as f32
            * if state.timeout > 0.0 {
                (state.remaining / state.timeout).clamp(0.0, 1.0)
            } else {
                0.0
            }) as i32,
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
    let Some(entry) = state.entries.get(state.selected) else {
        return;
    };
    let size = l.px(40).max(6);
    icons::draw(
        gfx,
        entry_icon(entry.kind),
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
    let size = l.px(15).max(1);
    let max_width = l.px(400);
    let shown_width = font.measure_text(&entry.name, size).min(max_width);
    draw_truncated(
        gfx,
        font,
        &entry.name,
        (l.x(320) - shown_width / 2, l.y(218)),
        size,
        max_width,
        faded(SAGE, alpha),
    );
    let mut text = TextBuffer::new();
    if let Some((status, started)) = state.boot_status {
        if entry.kind == EntryKind::FirmwareSettings {
            let _ = write!(text, "FIRMWARE ACTION FAILED: {:?}", status);
        } else if started && status == uefi::Status::SUCCESS {
            let _ = write!(text, "BOOTLOADER RETURNED: {:?}", status);
        } else if started {
            let _ = write!(text, "START FAILED OR RETURNED: {:?}", status);
        } else {
            let _ = write!(text, "EFI IMAGE NOT LOADED: {:?}", status);
        }
    } else if state.phase == Phase::ToLoading {
        let _ = text.write_str("PREPARING BOOT TARGET");
    } else if entry.kind == EntryKind::FirmwareSettings {
        let _ = text.write_str("REQUESTING FIRMWARE SETTINGS");
    } else {
        let _ = text.write_str("LOADING EFI IMAGE");
    }
    font.draw_centered(
        gfx,
        text.as_str(),
        l.x(320),
        l.y(250),
        l.px(10).max(1),
        faded(MUTED, alpha),
    );
    if state.boot_status.is_some() {
        font.draw_centered(
            gfx,
            "Enter to return  ·  Esc Exit",
            l.x(320),
            l.y(310),
            l.px(10).max(1),
            faded(MUTED, alpha),
        );
    }
}
