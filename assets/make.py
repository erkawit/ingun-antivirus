#!/usr/bin/env python3
"""Makes the icons for every system from logo.png. Needs Pillow. Run it after the logo changes."""
import io
import pathlib
import struct

from PIL import Image, ImageDraw

HERE = pathlib.Path(__file__).resolve().parent
RES = HERE.parent / "android/app/src/main/res"


def main():
    logo = Image.open(HERE / "logo.png").convert("RGBA")
    # The mascot without the name under it.
    mark = logo.crop((0, 0, logo.width, 975))
    mark = mark.crop(mark.getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox())
    side = max(mark.size)
    square = Image.new("RGBA", (side, side))
    square.paste(mark, ((side - mark.width) // 2, (side - mark.height) // 2))

    def icon(size, fill=1.0):
        inner = round(size * fill)
        out = Image.new("RGBA", (size, size))
        out.alpha_composite(square.resize((inner, inner), Image.LANCZOS), ((size - inner) // 2,) * 2)
        return out

    icon(256).save(HERE / "icon-256.png")
    icon(256).save(HERE / "icon.ico", sizes=[(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
    parts = b""
    for tag, size in ((b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024)):
        data = io.BytesIO()
        icon(size, 0.86).save(data, "PNG")
        parts += tag + struct.pack(">I", len(data.getvalue()) + 8) + data.getvalue()
    (HERE / "icon.icns").write_bytes(b"icns" + struct.pack(">I", len(parts) + 8) + parts)
    icon(224).save(HERE.parent / "desktop/ui/logo.png")

    # The pictures of the Windows setup program, which knows no transparency.
    for name, size, part in (("wizard", (328, 628), 250), ("wizard-small", (110, 110), 96)):
        picture = Image.new("RGBA", size, "#fff5f3" if part > 100 else "#ffffff")
        picture.alpha_composite(icon(part), ((size[0] - part) // 2, (size[1] - part) // 2))
        picture.convert("RGB").save(HERE / f"{name}.bmp")

    for name, scale in (("mdpi", 1), ("hdpi", 1.5), ("xhdpi", 2), ("xxhdpi", 3), ("xxxhdpi", 4)):
        folder = RES / f"mipmap-{name}"
        folder.mkdir(parents=True, exist_ok=True)
        icon(round(108 * scale), 0.56).save(folder / "ic_launcher_fg.png")
    folder = RES / "drawable-nodpi"
    folder.mkdir(parents=True, exist_ok=True)
    icon(384).save(folder / "logo.png")


if __name__ == "__main__":
    main()
