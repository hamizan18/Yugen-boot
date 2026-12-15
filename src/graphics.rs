use alloc::vec;
use alloc::vec::Vec;

use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};

// ======================================
// COLOR SYSTEM
// ======================================

#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_pixel(self) -> BltPixel {
        BltPixel::new(self.r, self.g, self.b)
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);

        Self::new(
            (self.r as f32 + (other.r as f32 - self.r as f32) * t) as u8,
            (self.g as f32 + (other.g as f32 - self.g as f32) * t) as u8,
            (self.b as f32 + (other.b as f32 - self.b as f32) * t) as u8,
        )
    }
}

// ======================================
// SOFTWARE GRAPHICS ENGINE
// ======================================

pub struct Graphics {
    width: usize,
    height: usize,
    buffer: Vec<BltPixel>,
}

impl Graphics {
    // Create a new software back buffer
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0);
        assert!(width <= i32::MAX as usize);
        assert!(height <= i32::MAX as usize);

        let pixel_count = width
            .checked_mul(height)
            .expect("Invalid framebuffer dimensions");

        Self {
            width,
            height,
            buffer: vec![BltPixel::new(0, 0, 0); pixel_count],
        }
    }

    pub fn blend_pixel(&mut self, x: i32, y: i32, color: Color, alpha: u8) {
        if alpha == 0 || x < 0 || y < 0 {
            return;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return;
        }

        let index = y * self.width + x;

        let dst = self.buffer[index];

        let a = u32::from(alpha);
        let inv = 255 - a;

        let blend = |src: u8, background: u8| -> u8 {
            ((u32::from(src) * a + u32::from(background) * inv + 127) / 255) as u8
        };

        self.buffer[index] = BltPixel::new(
            blend(color.r, dst.red),
            blend(color.g, dst.green),
            blend(color.b, dst.blue),
        );
    }
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    // Clear the entire back buffer
    pub fn clear(&mut self, color: Color) {
        self.buffer.fill(color.to_pixel());
    }

    // Draw a single pixel
    pub fn draw_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 {
            return;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return;
        }

        let index = y * self.width + x;

        self.buffer[index] = color.to_pixel();
    }

    // Draw a filled rectangle with clipping
    pub fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        if width <= 0 || height <= 0 {
            return;
        }

        let x0 = x.clamp(0, self.width as i32) as usize;
        let y0 = y.clamp(0, self.height as i32) as usize;

        let x1 = x.saturating_add(width).clamp(0, self.width as i32) as usize;

        let y1 = y.saturating_add(height).clamp(0, self.height as i32) as usize;

        let pixel = color.to_pixel();

        for py in y0..y1 {
            let start = py * self.width + x0;
            let end = py * self.width + x1;

            self.buffer[start..end].fill(pixel);
        }
    }

    // Draw a line using Bresenham's algorithm
    pub fn draw_line(&mut self, start: (i32, i32), end: (i32, i32), color: Color) {
        let (mut x0, mut y0) = start;
        let (x1, y1) = end;

        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();

        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };

        let mut error = dx + dy;

        loop {
            self.draw_pixel(x0, y0, color);

            if x0 == x1 && y0 == y1 {
                break;
            }

            let e2 = error * 2;

            if e2 >= dy {
                error += dy;
                x0 += sx;
            }

            if e2 <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    // Draw a filled circle
    pub fn draw_circle(&mut self, cx: i32, cy: i32, radius: i32, color: Color) {
        if radius < 0 {
            return;
        }

        let r2 = i64::from(radius) * i64::from(radius);

        for y in -radius..=radius {
            for x in -radius..=radius {
                let distance = i64::from(x) * i64::from(x) + i64::from(y) * i64::from(y);

                if distance <= r2 {
                    self.draw_pixel(cx + x, cy + y, color);
                }
            }
        }
    }

    // Edge function for triangle rendering
    fn edge(a: (i32, i32), b: (i32, i32), p: (i32, i32)) -> i64 {
        (i64::from(b.0) - i64::from(a.0)) * (i64::from(p.1) - i64::from(a.1))
            - (i64::from(b.1) - i64::from(a.1)) * (i64::from(p.0) - i64::from(a.0))
    }

    // Draw a filled triangle
    pub fn draw_triangle(&mut self, a: (i32, i32), b: (i32, i32), c: (i32, i32), color: Color) {
        if Self::edge(a, b, c) == 0 {
            return;
        }

        let min_x = a.0.min(b.0).min(c.0).max(0);
        let min_y = a.1.min(b.1).min(c.1).max(0);

        let max_x = a.0.max(b.0).max(c.0).min(self.width as i32 - 1);

        let max_y = a.1.max(b.1).max(c.1).min(self.height as i32 - 1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = (x, y);

                let e0 = Self::edge(a, b, p);
                let e1 = Self::edge(b, c, p);
                let e2 = Self::edge(c, a, p);

                let positive = e0 >= 0 && e1 >= 0 && e2 >= 0;

                let negative = e0 <= 0 && e1 <= 0 && e2 <= 0;

                if positive || negative {
                    self.draw_pixel(x, y, color);
                }
            }
        }
    }

    // Draw a full-screen vertical gradient
    pub fn vertical_gradient(&mut self, top: Color, bottom: Color) {
        let denominator = self.height.saturating_sub(1).max(1) as f32;

        for y in 0..self.height {
            let t = y as f32 / denominator;
            let color = top.lerp(bottom, t).to_pixel();

            let start = y * self.width;
            let end = start + self.width;

            self.buffer[start..end].fill(color);
        }
    }

    // Copy the completed frame to the display
    pub fn present(&self, gop: &mut GraphicsOutput) -> uefi::Result {
        gop.blt(BltOp::BufferToVideo {
            buffer: &self.buffer,
            src: BltRegion::Full,
            dest: (0, 0),
            dims: (self.width, self.height),
        })
    }
}
