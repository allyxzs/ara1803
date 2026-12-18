#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#4ade80"; ACCENT2 = "#2dd4bf"; HERO = "rail"
TITLE = "ARA 1803 · Train Journey Planner"; SUB = "Rail timeline"; CARDS = [('TOTAL', '5h55'), ('MIN BUFFER', '12 min'), ('DISTANCE', '540 km')]
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (7, 11, 20)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(7+int(8*y/H), 11+int(12*y/H), 20+int(18*y/H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT)+(52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2)+(42,))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), TITLE, font=font(25, True), fill=(238,246,255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(10,14,22) if i == 0 else (220,232,245))
    d.text((52, 118), SUB, font=font(29, True), fill=(240,248,255))
    d.rounded_rectangle([48, 180, 700, 690], 32, fill=(255,255,255,16), outline=(255,255,255,50), width=2)
    if HERO == "ribbon":
        pts = [(100, 520), (240, 400), (380, 460), (520, 330), (640, 380)]
        d.line(pts, fill=hx(ACCENT), width=26, joint="curve")
        d.line([(240, 400), (300, 270), (470, 250)], fill=hx(ACCENT2), width=12, joint="curve")
        for i, (x, y) in enumerate(pts):
            r = 20 if i in (0, 4) else 15
            d.ellipse([x-r, y-r, x+r, y+r], fill=(255,255,255), outline=hx(ACCENT2), width=5)
        bx = 100 + int(540*t); by = 520 - int(140*t) + int(28*math.sin(t*9))
        d.rounded_rectangle([bx-34, by-78, bx+34, by-34], 12, fill=hx(ACCENT))
        d.rectangle([bx-26, by-70, bx+26, by-52], fill=(10,16,26))
        d.text((92, 580), "Praca Central", font=font(21, True), fill=(235,242,250))
        d.text((520, 430), "Universidade", font=font(21, True), fill=(235,242,250))
        d.text((96, 250), "101", font=font(44, True), fill=hx(ACCENT))
    elif HERO == "flap":
        rows = [("101", "CENTRO", "07:50"), ("204", "UNIVERSIDADE", "07:45"), ("310", "RODOVIARIA", "07:48"), ("412", "BAIRRO ALTO", "08:00"), ("518", "CAMPUS", "07:40")]
        for i, (ln, dst, tm) in enumerate(rows):
            y = 222 + i*88; flip = int(10*math.sin(t*6.28 + i)) if i == int(t*5) % 5 else 0
            d.rounded_rectangle([84, y, 664, y+68], 12, fill=(8,14,26,235), outline=hx(ACCENT)+(160,), width=2)
            d.line([(84, y+34+flip), (664, y+34+flip)], fill=(255,255,255,40), width=2)
            d.text((104, y+16), ln, font=font(32, True), fill=hx(ACCENT))
            d.text((196, y+20), dst, font=font(25, True), fill=(238,246,255))
            d.text((540, y+16), tm, font=font(32, True), fill=hx(ACCENT2))
    elif HERO == "metro":
        d.line([(110, 600), (300, 410), (640, 410)], fill=hx(ACCENT), width=18, joint="curve")
        d.line([(300, 640), (300, 410), (520, 250)], fill=hx(ACCENT2), width=14, joint="curve")
        d.line([(110, 270), (430, 270), (640, 470)], fill=(74,222,128), width=12, joint="curve")
        for (x, y) in [(110,600),(300,410),(640,410),(300,640),(520,250),(110,270),(430,270),(640,470)]:
            d.ellipse([x-14, y-14, x+14, y+14], fill=(255,255,255), outline=(10,16,26), width=4)
        d.ellipse([300-24, 410-24, 300+24, 410+24], outline=(255,255,255), width=6)
        px = 110 + int(530*t); py = 600 - int(190*min(1, t*1.6)) if t < 0.62 else 410
        d.ellipse([px-18, py-18, px+18, py+18], fill=hx(ACCENT), outline=(255,255,255), width=4)
        d.text((84, 628), "Porto", font=font(21, True), fill=(235,242,250))
        d.text((560, 438), "Campus", font=font(21, True), fill=(235,242,250))
    else:
        d.line([(210, 220), (210, 660)], fill=hx(ACCENT), width=9)
        d.line([(290, 220), (290, 660)], fill=hx(ACCENT), width=9)
        for y in range(240, 661, 42):
            d.line([(178, y), (322, y)], fill=hx(ACCENT2), width=10)
        stops = [(250, "Alvorada 07:10"), (400, "Vale Verde 09:05"), (520, "Porto Alto 11:20"), (640, "Serra Clara 13:05")]
        for y, lab in stops:
            d.ellipse([250-17, y-17, 250+17, y+17], fill=(255,255,255), outline=hx(ACCENT2), width=5)
            d.text((350, y-16), lab, font=font(25, True), fill=(238,246,255))
        ty = 250 + int(390*t)
        d.rounded_rectangle([216, ty-26, 284, ty+26], 14, fill=hx(ACCENT))
        d.rectangle([228, ty-16, 272, ty+2], fill=(10,16,26))
    for i, (lab, val) in enumerate(CARDS):
        y = 180 + i*132
        d.rounded_rectangle([732, y, 1152, y+112], 28, fill=(255,255,255,18), outline=(255,255,255,45))
        d.text((762, y+18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y+48), val, font=font(38, True), fill=(255,255,255))
    d.rounded_rectangle([732, 576, 1152, 690], 28, fill=hx(ACCENT)+(230,))
    d.text((762, 606), "127.0.0.1 · offline", font=font(26, True), fill=(10,14,22))
    d.text((762, 642), "EN / PT / ES", font=font(22, True), fill=(10,14,22))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
