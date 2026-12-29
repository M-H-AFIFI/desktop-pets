"""Renders the README previews and the app icon from the .pet files.

    python tools/previews.py

Needs Pillow. Writes docs/pets/<id>.gif, docs/banner.png, assets/app.ico, assets/app.png
and the Microsoft Store logos in installer/msix/Assets.
The app itself never runs this; it's only for keeping the pictures in step
with the sprites.
"""
import math
import os
import re
import sys

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PETS = ["mochi", "pip", "nori", "biscuit", "ember", "moss", "bolt", "clover", "bao", "fig", "pebble", "bramble", "sesame", "olive", "lumi", "kai", "rio", "gummy", "toast", "nimbus", "blip", "pom", "onyx", "bizzy", "puddle", "lazlo", "praline", "comet", "squiggle", "mallow", "yuzu", "taro", "pickle", "fudge", "sunny", "winkle", "saffron", "glim", "pesto", "juno", "cobble", "puck"]

BG = (246, 244, 241, 255)
BAR = (43, 37, 48, 255)


def load(name):
    meta, pal, anims, cur, frame = {}, {}, {}, None, []

    def flush():
        nonlocal frame
        if frame and cur:
            anims[cur][1].append(frame)
        frame = []

    for raw in open(os.path.join(ROOT, "pets", name + ".pet"), encoding="utf-8"):
        s = raw.strip()
        if s.startswith("#"):
            continue
        if not s:
            flush()
            continue
        if s.startswith("@"):
            flush()
            parts = s[1:].split()
            cur = parts[0]
            anims[cur] = (int(parts[1]) if len(parts) > 1 and parts[1].isdigit() else 0, [])
            continue
        m = re.match(r"^color\s+(\S)\s+([0-9a-fA-F]{6})", s)
        if m:
            c = m.group(2)
            pal[m.group(1)] = (int(c[0:2], 16), int(c[2:4], 16), int(c[4:6], 16), 255)
            continue
        if "=" in s and cur is None:
            k, v = s.split("=", 1)
            meta[k.strip()] = v.strip()
            continue
        frame.append(s)
    flush()
    return meta, pal, anims


def sprite(rows, pal, scale, flip=False):
    w, h = len(rows[0]), len(rows)
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = im.load()
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch in pal:
                px[(w - 1 - x) if flip else x, y] = pal[ch]
    return im.resize((w * scale, h * scale), Image.NEAREST)


def stage(w, h):
    im = Image.new("RGBA", (w, h), BG)
    ImageDraw.Draw(im).rectangle([0, h - 14, w, h], fill=BAR)
    return im


def shadow(im, cx, floor, width):
    dark = Image.new("RGBA", im.size, (0, 0, 0, 0))
    ImageDraw.Draw(dark).ellipse([cx - width // 2, floor - 5, cx + width // 2, floor + 3], fill=(0, 0, 0, 40))
    im.alpha_composite(dark)


def pet_gif(name, scale=5):
    meta, pal, anims = load(name)
    flies = any(meta.get(k) == "true" for k in ("flies", "flutters", "swims"))
    fw, fh = len(anims["idle"][1][0][0]), len(anims["idle"][1][0])
    W, H = 64 * scale, (fh + 6 + (6 if flies else 0)) * scale + 14
    floor = H - 14
    frames, durations = [], []

    def add(rows, x, ms, flip=False, up=0):
        im = stage(W, H)
        spr = sprite(rows, pal, scale, flip)
        shadow(im, int(x), floor, fw * scale * 2 // 3 - up * scale // 2)
        im.alpha_composite(spr, (int(x - spr.width / 2), floor - spr.height - up * scale))
        frames.append(im.convert("RGB"))
        durations.append(max(20, ms // 10 * 10))

    def lift(anim, i):
        # fliers hover and bob, and only come down to sleep
        if not flies or anim == "sleep":
            return 0
        return 5 + (i % 2)

    def play(anim, x, loops=1, flip=False):
        ms, fr = anims[anim]
        for n in range(loops):
            for i, rows in enumerate(fr):
                add(rows, x, ms, flip, lift(anim, n * len(fr) + i))

    left, right = W * 0.3, W * 0.7
    play("idle", left, 2)
    play("blink", left)
    ms, walk = anims["walk"]
    steps = 16
    for i in range(steps):
        add(walk[i % len(walk)], left + (right - left) * i / (steps - 1), ms, True, lift("walk", i))
    play("happy", right, 2)
    # its party piece, for as long as the pet file says
    ms, own = anims["own"]
    for i in range(min(len(own) * 2, max(len(own), 3000 // ms))):
        add(own[i % len(own)], right, ms, False, lift("own", i))
    ms, walk = anims["walk"]
    for i in range(steps):
        add(walk[i % len(walk)], right - (right - W / 2) * i / (steps - 1), ms, False, lift("walk", i))
    play("sleep", W / 2, 2)

    out = os.path.join(ROOT, "docs", "pets", name + ".gif")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=durations, loop=0, optimize=True, disposal=1)
    return out


# morning, afternoon and evening: the sky from the top down, then the hills
SKIES = [
    ["8fc1ea", "a9d2ef", "c6e2f2", "e2eff0", "a8cfa4", "7fb98a"],
    ["6f8fd0", "8fa3d8", "b5b2d9", "dcc0cf", "7fa58c", "57866f"],
    ["2b2d55", "383a6b", "4a4a80", "665b90", "3b4a63", "2d3a50"],
]


def sky(im, box, colours, scale, seed):
    """Bands of sky with two rows of hills in front, in fat pixels."""
    x0, y0, x1, y1 = box
    rgb = [tuple(int(c[i : i + 2], 16) for i in (0, 2, 4)) for c in colours]
    d, cell = ImageDraw.Draw(im), scale * 2
    rows = -(-(y1 - y0) // cell)
    for n in range((x1 - x0) // cell + 1):
        far = 0.62 + 0.10 * math.sin(n / 13 + seed) + 0.05 * math.sin(n / 5 + seed * 2)
        near = 0.80 + 0.07 * math.sin(n / 9 + seed * 3) + 0.03 * math.sin(n / 4)
        for m in range(rows):
            h = m / rows
            c = rgb[5] if h > near else rgb[4] if h > far else rgb[min(3, int(h * 5.5 + 0.35 * ((n + m) % 2)))]
            d.rectangle([x0 + n * cell, y0 + m * cell, x0 + n * cell + cell - 1, min(y0 + m * cell + cell, y1) - 1], fill=c + (255,))


def banner(scale=3, across=14):
    """Everybody, on as many taskbars as it takes."""
    loaded = [load(n) for n in PETS]
    cw, ch = 30 * scale, 36 * scale
    bar = 5 * scale
    rows = [loaded[i : i + across] for i in range(0, len(loaded), across)]
    W, H = cw * across + 4 * scale, (ch + bar) * len(rows)
    im = Image.new("RGBA", (W, H), BG)
    d = ImageDraw.Draw(im)
    for r, row in enumerate(rows):
        floor = (ch + bar) * r + ch
        sky(im, (0, floor - ch, W, floor), SKIES[r % len(SKIES)], scale, r + 1)
        d.rectangle([0, floor, W, floor + bar - 1], fill=BAR)
        for i, (meta, pal, anims) in enumerate(row):
            x = 2 * scale + cw * i + cw // 2
            up = 6 if any(meta.get(k) == "true" for k in ("flies", "flutters", "swims")) else 0
            spr = sprite(anims["idle"][1][0], pal, scale, flip=x < W // 2)
            shadow(im, x, floor, 18 * scale - up * scale)
            im.alpha_composite(spr, (x - spr.width // 2, floor - spr.height - up * scale))
    out = os.path.join(ROOT, "docs", "banner.png")
    im.convert("RGB").save(out, optimize=True)
    return out


def icon_pixels():
    """Mochi's first idle frame, one pixel per sprite pixel, on a square."""
    _, pal, anims = load("mochi")
    rows = anims["idle"][1][0]
    # crop to the drawn pixels, then centre on a square
    w, h = len(rows[0]), len(rows)
    xs = [x for row in rows for x, ch in enumerate(row) if ch in pal]
    ys = [y for y, row in enumerate(rows) if any(ch in pal for ch in row)]
    small = sprite(rows, pal, 1).crop((min(xs), min(ys), max(xs) + 1, max(ys) + 1))
    side = max(small.size) + 2
    square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    square.alpha_composite(small, ((side - small.width) // 2, (side - small.height) // 2))
    return square


def icon():
    square = icon_pixels()
    side = square.width
    big = square.resize((side * 12, side * 12), Image.NEAREST).resize((256, 256), Image.NEAREST)
    out = os.path.join(ROOT, "assets", "app.ico")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    big.save(out, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    # Linux and macOS take a plain picture
    big.save(os.path.join(ROOT, "assets", "app.png"))
    return out


def store_logos():
    """The logos the MSIX package needs. Pixel art only scales cleanly by whole
    numbers, so each picture gets the biggest whole step that leaves a margin,
    centred on a clear background. The small taskbar sizes come from app.ico,
    which already has them."""
    square = icon_pixels()
    side = square.width
    out_dir = os.path.join(ROOT, "installer", "msix", "Assets")
    os.makedirs(out_dir, exist_ok=True)

    def logo(w, h, fill):
        step = max(1, int(min(w, h) * fill) // side)
        art = square.resize((side * step, side * step), Image.NEAREST)
        im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        im.alpha_composite(art, ((w - art.width) // 2, (h - art.height) // 2))
        return im

    # name: (width, height, how much of the shorter side the pet fills)
    plates = {
        "Square44x44Logo": (44, 44, 0.92),
        "Square150x150Logo": (150, 150, 0.66),
        "Wide310x150Logo": (310, 150, 0.66),
        "StoreLogo": (50, 50, 0.92),
    }
    written = []
    for name, (w, h, fill) in plates.items():
        for scale, suffix in ((1, ""), (2, ".scale-200")):
            path = os.path.join(out_dir, f"{name}{suffix}.png")
            logo(w * scale, h * scale, fill).save(path, optimize=True)
            written.append(path)
    ico = Image.open(os.path.join(ROOT, "assets", "app.ico"))
    for size in (16, 24, 32, 48, 256):
        if size in (16, 24, 32, 48):
            ico.size = (size, size)
            ico.load()
            im = ico.convert("RGBA")
        else:
            im = logo(size, size, 0.94)
        for form in ("", "_altform-unplated"):
            path = os.path.join(out_dir, f"Square44x44Logo.targetsize-{size}{form}.png")
            im.save(path, optimize=True)
            written.append(path)
    return written


if __name__ == "__main__":
    for name in PETS:
        print(pet_gif(name))
    print(banner())
    print(icon())
    for path in store_logos():
        print(path)
    sys.exit(0)
