#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic, fictional demo values)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BG = (7, 11, 18); PANEL = (16, 24, 38); LINE = (38, 52, 74)
ACCENT = (129, 140, 248); TEXT = (232, 238, 247); MUTED = (143, 163, 188)
TITLE = "ARA 1815 · Jet Lag Planner"
BIG = "12"; BIGLABEL = "time zones crossed"
BARS = [('Pre-trip shift', 0.25, '3'), ('Adjustment days', 1.0, '12'), ('Zones', 1.0, '12')]
KIND = "arc"

def font(size, bold=False):
    names = ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
             "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"]
    for n in names:
        if Path(n).exists():
            return ImageFont.truetype(n, size)
    return ImageFont.load_default()

def hero(d, frac):
    # distinct hero shape per agent metaphor
    if KIND == "envelopes":
        for i in range(5):
            x = 70 + i * 170
            d.rounded_rectangle([x, 300, x + 140, 560], 14, fill=PANEL, outline=LINE, width=2)
            d.polygon([(x, 300), (x + 140, 300), (x + 70, 365)], fill=(24, 40, 30), outline=ACCENT)
            h = int(190 * frac * (0.35 + 0.13 * i))
            d.rounded_rectangle([x + 10, 550 - h, x + 130, 550], 8, fill=ACCENT)
    elif KIND == "dial":
        d.ellipse([330, 280, 630, 580], fill=PANEL, outline=ACCENT, width=5)
        import math
        ang = math.radians(-210 + 240 * frac)
        d.line([480, 430, 480 + 125 * math.cos(ang), 430 + 125 * math.sin(ang)], fill=ACCENT, width=8)
        d.ellipse([464, 414, 496, 446], fill=ACCENT)
        for i in range(9):
            a2 = math.radians(-210 + i * 30)
            d.line([480 + 132 * math.cos(a2), 430 + 132 * math.sin(a2), 480 + 146 * math.cos(a2), 430 + 146 * math.sin(a2)], fill=MUTED, width=3)
    elif KIND == "arc":
        d.arc([90, 250, 870, 640], 180, 360, fill=ACCENT, width=12)
        import math
        for i in range(8):
            f = i / 7 * frac
            ang = math.pi * (1 - f)
            x, y = 480 + 380 * math.cos(ang), 445 - 190 * math.sin(ang)
            d.ellipse([x - 13, y - 13, x + 13, y + 13], fill=ACCENT, outline=BG, width=3)
        d.ellipse([445, 400, 515, 470], fill=(251, 191, 36))
    elif KIND == "bands":
        for i in range(4):
            y = 320 + i * 62
            d.rounded_rectangle([70, y, 890, y + 34], 17, fill=(18, 38, 66), outline=LINE)
            x = 90 + int(760 * frac * (0.25 + 0.18 * i))
            d.rounded_rectangle([x, y - 5, x + 8, y + 39], 4, fill=ACCENT)
            d.text((80, y - 26), BARS[i % len(BARS)][0], font=font(19, True), fill=TEXT)
    else:  # folder
        d.rounded_rectangle([90, 300, 870, 580], 22, fill=(30, 22, 10), outline=(120, 92, 30), width=3)
        d.rounded_rectangle([120, 278, 360, 312], 12, fill=(52, 40, 14), outline=(120, 92, 30), width=2)
        for i in range(6):
            x = 130 + (i % 3) * 240; y = 340 + (i // 3) * 115
            on = i < round(5 * frac)
            d.rounded_rectangle([x, y, x + 205, y + 88], 14, outline=ACCENT if on else LINE, width=3)
            d.text((x + 16, y + 28), "OK" if on else "...", font=font(30, True), fill=ACCENT if on else MUTED)

def frame(frac):
    img = Image.new("RGB", (960, 640), BG)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([36, 30, 924, 610], 26, fill=(10, 16, 28), outline=LINE, width=2)
    d.text((64, 56), TITLE, font=font(34, True), fill=TEXT)
    d.rounded_rectangle([64, 108, 330, 142], 17, outline=ACCENT, width=2)
    d.text((80, 114), "127.0.0.1:18150 · local only", font=font(18, True), fill=ACCENT)
    d.text((64, 162), BIG, font=font(76, True), fill=ACCENT)
    d.text((68, 248), BIGLABEL, font=font(21), fill=MUTED)
    hero(d, frac)
    y = 588
    for name, f, val in BARS[:3]:
        d.text((64, y - 4), name, font=font(16), fill=MUTED)
    return img

def main():
    ASSETS.mkdir(exist_ok=True)
    frame(1.0).save(ASSETS / "print.png")
    frames = [frame(f / 11) for f in range(12)]
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets written:", ASSETS / "print.png", ASSETS / "demo.gif")

if __name__ == "__main__":
    main()
