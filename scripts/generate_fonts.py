from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import struct

ROOT = Path(__file__).resolve().parent.parent

FONT_PATH = ROOT / "assets/fonts/NotoSansJP.ttf"
OUTPUT_PATH = ROOT / "assets/fonts/ui-font.bin"

FONT_SIZE = 48

# Printable ASCII + Japanese characters
characters = (
    "".join(chr(i) for i in range(32, 127))
    + "幽玄起動接続Ūū↑↓·"
)

characters = sorted(set(characters), key=ord)

font = ImageFont.truetype(
    str(FONT_PATH),
    FONT_SIZE
)

font.set_variation_by_axes([400])

ascent, descent = font.getmetrics()
line_height = ascent + descent

with OUTPUT_PATH.open("wb") as output:

    # File header
    output.write(
        struct.pack(
            "<4sHHH",
            b"YGF1",
            FONT_SIZE,
            line_height,
            len(characters)
        )
    )

    for char in characters:

        advance = max(
            1, round(font.getlength(char))
        )

        left, top, right, bottom = font.getbbox(
            char,
            anchor="ls"
        )

        width = max(0, right - left)
        height = max(0, bottom - top)

        bitmap = b""

        if width > 0 and height > 0:

            image = Image.new(
                "L",
                (width, height),
                0
            )

            draw = ImageDraw.Draw(image)

            draw.text(
                (-left, -top),
                char,
                font=font,
                fill=255,
                anchor="ls"
            )

            bitmap = image.tobytes()

        # Glyph metadata
        output.write(
            struct.pack(
                "<IHHhhH",
                ord(char),
                width,
                height,
                left,
                top + ascent,
                advance
            )
        )

        # Alpha bitmap
        output.write(bitmap)

print("Yugen Boot font generated!")
print(f"Glyph count: {len(characters)}")
print(f"Base font size: {FONT_SIZE}px")
print(f"Line height: {line_height}px")
print(f"Output: {OUTPUT_PATH}")
print(f"File size: {OUTPUT_PATH.stat().st_size} bytes")