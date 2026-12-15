use alloc::vec::Vec;

use crate::graphics::{Color, Graphics};

// Embed the generated font into the EFI executable.
const FONT_DATA: &[u8] = include_bytes!("../assets/fonts/ui-font.bin");

// ======================================
// GLYPH DATA
// ======================================

struct Glyph {
    codepoint: u32,
    width: u16,
    height: u16,
    offset_x: i16,
    offset_y: i16,
    advance: u16,
    bitmap: &'static [u8],
}

// ======================================
// FONT
// ======================================

pub struct Font {
    base_size: u16,
    line_height: u16,
    glyphs: Vec<Glyph>,
}

impl Font {
    // Load the embedded binary font.
    pub fn load() -> Self {
        let mut reader = Reader {
            data: FONT_DATA,
            position: 0,
        };

        assert_eq!(reader.take(4), b"YGF1");

        let base_size = reader.u16();
        let line_height = reader.u16();
        let glyph_count = reader.u16();

        assert!(base_size > 0);
        assert!(line_height > 0);

        let mut glyphs = Vec::with_capacity(glyph_count as usize);

        for _ in 0..glyph_count {
            let codepoint = reader.u32();

            let width = reader.u16();
            let height = reader.u16();

            let offset_x = reader.i16();
            let offset_y = reader.i16();

            let advance = reader.u16();

            let bitmap = reader.take(width as usize * height as usize);

            glyphs.push(Glyph {
                codepoint,
                width,
                height,
                offset_x,
                offset_y,
                advance,
                bitmap,
            });
        }

        Self {
            base_size,
            line_height,
            glyphs,
        }
    }

    // Find a character in the font.
    fn find_glyph(&self, character: char) -> Option<&Glyph> {
        let codepoint = character as u32;

        self.glyphs
            .iter()
            .find(|glyph| glyph.codepoint == codepoint)
            .or_else(|| {
                self.glyphs
                    .iter()
                    .find(|glyph| glyph.codepoint == '?' as u32)
            })
    }

    // Convert a font coordinate to the requested size.
    fn scale(&self, value: i32, size: i32) -> i32 {
        value * size / i32::from(self.base_size)
    }

    // Calculate text width before drawing.
    pub fn measure_text(&self, text: &str, size: i32) -> i32 {
        if size <= 0 {
            return 0;
        }

        let mut width = 0;

        for character in text.chars() {
            if let Some(glyph) = self.find_glyph(character) {
                width += self.scale(i32::from(glyph.advance), size).max(1);
            }
        }

        width
    }

    // Calculate the scaled line height.
    pub fn line_height(&self, size: i32) -> i32 {
        self.scale(i32::from(self.line_height), size)
    }

    // Draw a string using the bitmap glyphs.
    pub fn draw_text(
        &self,
        gfx: &mut Graphics,
        text: &str,
        x: i32,
        y: i32,
        size: i32,
        color: Color,
    ) {
        if size <= 0 {
            return;
        }

        let mut cursor_x = x;

        for character in text.chars() {
            let Some(glyph) = self.find_glyph(character) else {
                continue;
            };

            let width = self.scale(i32::from(glyph.width), size);

            let height = self.scale(i32::from(glyph.height), size);

            let offset_x = self.scale(i32::from(glyph.offset_x), size);

            let offset_y = self.scale(i32::from(glyph.offset_y), size);

            if width > 0 && height > 0 {
                for py in 0..height {
                    for px in 0..width {
                        let source_x = px as usize * glyph.width as usize / width as usize;

                        let source_y = py as usize * glyph.height as usize / height as usize;

                        let index = source_y * glyph.width as usize + source_x;

                        let alpha = glyph.bitmap[index];

                        gfx.blend_pixel(cursor_x + offset_x + px, y + offset_y + py, color, alpha);
                    }
                }
            }

            cursor_x += self.scale(i32::from(glyph.advance), size).max(1);
        }
    }

    // Draw horizontally centered text.
    pub fn draw_centered(
        &self,
        gfx: &mut Graphics,
        text: &str,
        center_x: i32,
        y: i32,
        size: i32,
        color: Color,
    ) {
        let width = self.measure_text(text, size);

        self.draw_text(gfx, text, center_x - width / 2, y, size, color);
    }
}

// ======================================
// BINARY FONT READER
// ======================================

struct Reader {
    data: &'static [u8],
    position: usize,
}

impl Reader {
    fn take(&mut self, count: usize) -> &'static [u8] {
        let start = self.position;

        let end = start.checked_add(count).expect("Font data overflow");

        assert!(end <= self.data.len());

        self.position = end;

        &self.data[start..end]
    }

    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap())
    }

    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.take(2).try_into().unwrap())
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
}
