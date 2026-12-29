"""Puts the text on the pages that `cargo test ui::tests::pictures` draws.

    python tools/ui-preview.py widths /tmp/ui 1.5     # before the test
    OUT=/tmp/ui SCALE=1.5 cargo test --release ui::tests::pictures -- --ignored
    python tools/ui-preview.py join /tmp/ui 1.5       # makes the .png files

Windows sets the text in Segoe UI. Pass another folder of fonts with
BODY=Regular.ttf and STRONG=Semibold.ttf where that isn't installed.
"""

import glob
import os
import sys

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROUND = os.path.join(HERE, "..", "assets", "fonts", "Fredoka-SemiBold.ttf")
BODY = os.environ.get("BODY", "segoeui.ttf")
STRONG = os.environ.get("STRONG", "seguisb.ttf")
SIZES = {"Title": 25, "Number": 21, "Name": 15, "Strong": 13.5, "Body": 13.5, "Small": 12}


def fonts(scale):
    files = {"Title": ROUND, "Number": ROUND, "Name": ROUND, "Strong": STRONG, "Body": BODY, "Small": BODY}
    return {n: ImageFont.truetype(files[n], round(SIZES[n] * scale)) for n in SIZES}


def widths(out, scale):
    chars = [chr(c) for c in range(32, 127)] + list("éüñ·…’“”–")
    with open(os.path.join(out, "widths.tsv"), "w") as f:
        for name, font in fonts(scale).items():
            for c in chars:
                f.write(f"{name}\t{c}\t{font.getlength(c) / scale:.3f}\n")


def lines_of(text, font, width):
    lines, line = [], ""
    for word in text.split():
        longer = f"{line} {word}".strip()
        if line and font.getlength(longer) > width:
            lines.append(line)
            line = word
        else:
            line = longer
    return lines + [line]


def join(out, scale):
    all_fonts = fonts(scale)
    for ppm in sorted(glob.glob(os.path.join(out, "*.ppm"))):
        img = Image.open(ppm).convert("RGB")
        with open(ppm[:-4] + ".txt", encoding="utf-8") as f:
            rows = [r.rstrip("\n").split("\t", 9) for r in f if r.strip()]
        for font, align, l, t, r, b, colour, top, bottom, text in rows:
            l, t, r, b, top, bottom = map(int, (l, t, r, b, top, bottom))
            font = all_fonts[font]
            high = sum(font.getmetrics())
            layer = Image.new("L", img.size)
            d = ImageDraw.Draw(layer)
            if align.startswith("Wrap"):
                for n, line in enumerate(lines_of(text, font, r - l)):
                    x = l if align == "Wrap" else l + (r - l - font.getlength(line)) / 2
                    d.text((x, t + n * high), line, font=font, fill=255)
            else:
                w = font.getlength(text)
                x = {"Left": l, "Centre": l + (r - l - w) / 2, "Right": r - w}[align]
                d.text((x, t + (b - t - high) / 2), text, font=font, fill=255)
                if w > r - l + 1:
                    print(f"{os.path.basename(ppm)}: too long by {w - r + l:.0f} px: {text}")
            box = (max(l - 4, 0), max(t if align.startswith("Wrap") else t - 6, top, 0), min(r + 4, img.width), min(b + 6, bottom, img.height))
            if box[0] >= box[2] or box[1] >= box[3]:
                continue
            img.paste(Image.new("RGB", (box[2] - box[0], box[3] - box[1]), "#" + colour), box[:2], layer.crop(box))
        img.save(ppm[:-4] + ".png")
        os.remove(ppm)


if __name__ == "__main__":
    job, folder, scale = sys.argv[1], sys.argv[2], float(sys.argv[3])
    os.makedirs(folder, exist_ok=True)
    {"widths": widths, "join": join}[job](folder, scale)
