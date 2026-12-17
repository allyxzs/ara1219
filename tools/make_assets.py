#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real indigo simulator board: stat pills on top, scenario
ranking cards on the left, stacked cost breakdown on the right. Totals
are computed here from the same fictional demo assumptions as the code.
"""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#6366f1"; ACCENT2 = "#8b5cf6"
# name, distanceKm, weightKg, ratePerKm, fuelPrice, consumption, tolls, other
SCEN = [
    ("Capital to Port", 420, 12000, 3.80, 6.10, 3.2, 185, 240),
    ("Capital to Inland Hub", 780, 15000, 3.40, 5.95, 3.5, 310, 380),
    ("Regional Short Haul", 180, 4000, 4.60, 6.25, 4.1, 64, 120),
    ("Long Haul North", 1450, 18000, 3.05, 5.80, 3.0, 420, 650),
    ("Backhaul Opportunity", 640, 9000, 2.90, 6.00, 3.6, 150, 200),
]
def costed(s):
    name, d, w, rate, fuel, cons, tolls, other = s
    freight = d * rate; liters = d / cons; fuel_cost = liters * fuel
    total = freight + fuel_cost + tolls + other
    return dict(name=name, d=d, w=w, freight=freight, liters=liters,
                fuel=fuel_cost, tolls=tolls, other=other, total=total,
                perkg=total / w, perkm=total / d, delta=fuel_cost * 0.10)
from decimal import Decimal, ROUND_HALF_UP
def f2(v): return str(Decimal(repr(v)).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP))
def f4(v): return str(Decimal(repr(v)).quantize(Decimal("0.0001"), rounding=ROUND_HALF_UP))
RANK = sorted((costed(s) for s in SCEN), key=lambda c: c["total"])
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 8, 26)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(7 + 8 * y / H), int(8 + 8 * y / H), int(26 + 22 * y / H)))
    d.ellipse([-200, -240, 420, 300], fill=hx("#312e81") + (120,))
    d.ellipse([820, 420, 1380, 920], fill=hx("#1e1b4b") + (130,))
    # top bar pills
    d.rounded_rectangle([48, 32, 600, 88], 28, fill=(129, 140, 248, 26), outline=(165, 180, 252, 80))
    d.text((72, 46), "ARA 1219 · Logistics Simulator", font=font(25, True), fill=(238, 242, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 32, x + 60, 88], 28, fill=hx(ACCENT) if i == 0 else (129, 140, 248, 30))
        d.text((x + 14, 48), lab, font=font(20, True), fill=(255, 255, 255) if i == 0 else (199, 210, 254))
    d.text((52, 108), "Freight scenarios, cheapest first", font=font(32, True), fill=(238, 242, 255))
    # stat pills
    mean = sum(c["total"] for c in RANK) / len(RANK)
    stats = [("CHEAPEST TOTAL", f"{f2(RANK[0]['total'])}"), ("MEAN TOTAL", f"{f2(mean)}"),
             ("SPREAD", f"{f2(RANK[-1]['total'] - RANK[0]['total'])}")]
    for i, (lab, val) in enumerate(stats):
        x = 48 + i * 372
        d.rounded_rectangle([x, 162, x + 348, 252], 24, fill=(99, 102, 241, 34), outline=(165, 180, 252, 80))
        d.text((x + 24, 178), lab, font=font(17, True), fill=hx("#a5b4fc"))
        d.text((x + 24, 202), val, font=font(36, True), fill=(255, 255, 255))
    # ranking cards (left)
    for i, c in enumerate(RANK):
        y = 282 + i * 88
        sel = i == 0
        d.rounded_rectangle([48, y, 640, y + 76], 20, fill=(99, 102, 241, 40 if sel else 22),
                            outline=hx("#818cf8") + (255,) if sel else (165, 180, 252, 60), width=2 if sel else 1)
        d.text((72, y + 12), c["name"] + ("  #1" if sel else ""), font=font(21, True), fill=(238, 242, 255))
        d.text((72, y + 42), f"{c['d']} km · {c['w']} kg · per kg {f4(c['perkg'])}", font=font(17), fill=hx("#a5b4fc"))
        val = f"{f2(c['total'])}"
        d.text((616 - d.textlength(val, font=font(28, True)), y + 20), val, font=font(28, True), fill=(255, 255, 255))
    # breakdown panel (right): stacked bar animates with t
    c = RANK[0]
    d.rounded_rectangle([672, 282, 1152, 722], 26, fill=(255, 255, 255, 14), outline=(165, 180, 252, 70))
    d.text((700, 304), "Cost breakdown", font=font(24, True), fill=(238, 242, 255))
    d.text((700, 338), c["name"], font=font(19), fill=hx("#a5b4fc"))
    parts = [("Freight", c["freight"], "#818cf8"), ("Fuel", c["fuel"], "#6366f1"),
             ("Tolls", c["tolls"], "#a78bfa"), ("Other", c["other"], "#c7d2fe")]
    x = 700.0; width = 424 * (0.25 + 0.75 * t)
    for lab, v, col in parts:
        w = width * v / c["total"]
        d.rectangle([x, 380, x + w, 422], fill=hx(col))
        x += w
    for i, (lab, v, col) in enumerate(parts):
        y = 442 + i * 34
        d.rounded_rectangle([700, y, 720, y + 20], 5, fill=hx(col))
        d.text((730, y), f"{lab}  {f2(v)}", font=font(19), fill=(224, 231, 255))
    big = [("TOTAL", f"{f2(c['total'])}"), ("PER KG", f"{f4(c['perkg'])}"),
           ("PER KM", f"{f4(c['perkm'])}"), ("FUEL L", f"{f2(c['liters'])}")]
    for i, (lab, val) in enumerate(big):
        x = 700 + (i % 2) * 218; y = 584 + (i // 2) * 66
        d.text((x, y), lab, font=font(15, True), fill=hx("#a5b4fc"))
        d.text((x, y + 20), val, font=font(27, True), fill=(255, 255, 255))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.85).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
