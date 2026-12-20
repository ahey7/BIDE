"""Generates the redesigned BIDE icon set (flat, rounded, orange/teal accent)."""
from PIL import Image, ImageDraw
import math, os

S = 4            # supersample
N = 48           # final size
W = N * S
OUT = "assets/icons"
ORANGE = (249, 137, 9, 255)
TEAL = (38, 198, 218, 255)
LIGHT = (236, 240, 244, 255)
SLATE = (96, 112, 128, 255)
GREEN = (102, 217, 124, 255)
RED = (255, 99, 99, 255)
YELLOW = (255, 202, 58, 255)

def canvas():
    im = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)

def u(v): return int(v * S)
def save(im, name):
    im.resize((N, N), Image.LANCZOS).save(f"{OUT}/{name}.png")

def rr(d, box, r, fill=None, outline=None, width=0):
    d.rounded_rectangle([u(x) for x in box], radius=u(r), fill=fill, outline=outline, width=u(width))

def poly(d, pts, fill): d.polygon([(u(x), u(y)) for x, y in pts], fill=fill)
def line(d, pts, fill, w):
    d.line([(u(x), u(y)) for x, y in pts], fill=fill, width=u(w), joint="curve")
    for x, y in (pts[0], pts[-1]):
        d.ellipse([u(x - w/2), u(y - w/2), u(x + w/2), u(y + w/2)], fill=fill)

def doc(d, fill=LIGHT, fold=SLATE, box=(11, 6, 37, 42)):
    x0, y0, x1, y1 = box
    poly(d, [(x0, y0 + 4), (x0 + 4, y0), (x1 - 9, y0), (x1, y0 + 9), (x1, y1 - 4), (x1 - 4, y1), (x0 + 4, y1), (x0, y1 - 4)], fill)
    poly(d, [(x1 - 9, y0), (x1 - 9, y0 + 9), (x1, y0 + 9)], fold)

def new():
    im, d = canvas(); doc(d)
    d.ellipse([u(28), u(28), u(46), u(46)], fill=ORANGE)
    line(d, [(37, 32), (37, 42)], "white", 2.6); line(d, [(32, 37), (42, 37)], "white", 2.6)
    save(im, "new")

def open_():
    im, d = canvas()
    rr(d, (5, 12, 22, 20), 3, fill=SLATE)
    rr(d, (5, 16, 43, 40), 4, fill=ORANGE)
    poly(d, [(11, 24), (46, 24), (40, 40), (5, 40)], (255, 176, 66, 255))
    save(im, "open")

def save_():
    im, d = canvas()
    rr(d, (6, 6, 42, 42), 5, fill=TEAL)
    rr(d, (14, 6, 34, 18), 2, fill=LIGHT)
    rr(d, (28, 8, 32, 15), 1, fill=SLATE)
    rr(d, (12, 25, 36, 42), 3, fill=(20, 60, 70, 255))
    line(d, [(17, 31), (31, 31)], LIGHT, 2); line(d, [(17, 36), (27, 36)], LIGHT, 2)
    save(im, "save")

def print_():
    im, d = canvas()
    rr(d, (14, 5, 34, 18), 2, fill=LIGHT)
    rr(d, (5, 16, 43, 34), 5, fill=SLATE)
    rr(d, (13, 28, 35, 43), 2, fill=LIGHT)
    line(d, [(17, 34), (31, 34)], ORANGE, 2); line(d, [(17, 38.5), (27, 38.5)], ORANGE, 2)
    d.ellipse([u(34), u(20), u(38), u(24)], fill=GREEN)
    save(im, "print")

def cut():
    im, d = canvas()
    line(d, [(15, 6), (31, 31)], LIGHT, 3.4); line(d, [(33, 6), (17, 31)], LIGHT, 3.4)
    for cx in (14, 34):
        d.ellipse([u(cx - 7), u(30), u(cx + 7), u(44)], outline=ORANGE, width=u(3.6))
    save(im, "cut")

def copy():
    im, d = canvas()
    rr(d, (7, 5, 30, 32), 4, outline=SLATE, width=3)
    rr(d, (17, 15, 41, 43), 4, fill=TEAL)
    line(d, [(23, 24), (35, 24)], "white", 2.4); line(d, [(23, 30), (35, 30)], "white", 2.4); line(d, [(23, 36), (30, 36)], "white", 2.4)
    save(im, "copy")

def paste():
    im, d = canvas()
    rr(d, (7, 8, 41, 44), 5, fill=SLATE)
    rr(d, (16, 4, 32, 14), 3, fill=ORANGE)
    rr(d, (12, 17, 36, 40), 3, fill=LIGHT)
    for y in (23, 29, 35): line(d, [(17, y), (31 if y != 35 else 25, y)], SLATE, 2)
    save(im, "paste")

def arrow(flip):
    im, d = canvas()
    pts = [(14, 20), (30, 20), (38, 26), (38, 36)]
    if flip: pts = [(48 - x, y) for x, y in pts]
    line(d, [(pts[0][0], pts[0][1]), (pts[1][0], pts[1][1])], TEAL, 5)
    line(d, [(pts[1][0], pts[1][1]), (pts[2][0], pts[2][1]), (pts[3][0], pts[3][1])], TEAL, 5)
    hx = 14 if not flip else 34
    s = 1 if not flip else -1
    poly(d, [(hx - 8*s, 20), (hx + 3*s, 11), (hx + 3*s, 29)], TEAL)
    save(im, "redo" if flip else "undo")

def run():
    im, d = canvas()
    d.ellipse([u(4), u(4), u(44), u(44)], fill=GREEN)
    poly(d, [(18, 13), (36, 24), (18, 35)], (14, 60, 30, 255))
    save(im, "run")

def cmd():
    im, d = canvas()
    rr(d, (4, 7, 44, 41), 6, fill=(18, 18, 18, 255)); rr(d, (4, 7, 44, 15), 6, fill=SLATE); d.rectangle([u(4), u(11), u(44), u(15)], fill=SLATE)
    line(d, [(12, 22), (19, 28), (12, 34)], ORANGE, 3); line(d, [(23, 34), (34, 34)], LIGHT, 3)
    save(im, "cmd")

def find():
    im, d = canvas()
    d.ellipse([u(6), u(6), u(32), u(32)], outline=TEAL, width=u(5))
    d.ellipse([u(11), u(11), u(27), u(27)], fill=(38, 198, 218, 60))
    line(d, [(29, 29), (42, 42)], ORANGE, 6)
    save(im, "find")

def replace():
    im, d = canvas()
    for (a, b, c) in (((10, 18), (38, 18), TEAL), ((38, 30), (10, 30), ORANGE)):
        line(d, [a, b], c, 4)
    poly(d, [(38, 10), (46, 18), (38, 26)], TEAL)
    poly(d, [(10, 22), (2, 30), (10, 38)], ORANGE)
    save(im, "replace")

def clear_all():
    im, d = canvas()
    rr(d, (9, 14, 39, 43), 4, fill=SLATE)
    rr(d, (6, 9, 42, 14), 2, fill=LIGHT); rr(d, (18, 5, 30, 10), 2, fill=LIGHT)
    for x in (17, 24, 31): line(d, [(x, 20), (x, 37)], RED, 2.4)
    save(im, "clear_all")

def zoom(plus):
    im, d = canvas()
    d.ellipse([u(5), u(5), u(31), u(31)], outline=TEAL, width=u(5))
    line(d, [(28, 28), (42, 42)], ORANGE, 6)
    line(d, [(12, 18), (24, 18)], LIGHT, 3)
    if plus: line(d, [(18, 12), (18, 24)], LIGHT, 3)
    save(im, "zoom_in" if plus else "zoom_out")

def about():
    im, d = canvas()
    d.ellipse([u(4), u(4), u(44), u(44)], fill=TEAL)
    d.ellipse([u(21), u(11), u(27), u(17)], fill="white"); rr(d, (21, 21, 27, 37), 3, fill="white")
    save(im, "about")

def theme(dark):
    im, d = canvas()
    if dark:
        d.ellipse([u(8), u(6), u(42), u(40)], fill=YELLOW)
        d.ellipse([u(18), u(2), u(52), u(36)], fill=(0, 0, 0, 0))
        im2 = Image.new("RGBA", (W, W), (0, 0, 0, 0)); d2 = ImageDraw.Draw(im2)
        d2.ellipse([u(10), u(8), u(40), u(38)], fill=(160, 176, 230, 255))
        mask = Image.new("L", (W, W), 0); ImageDraw.Draw(mask).ellipse([u(20), u(4), u(50), u(34)], fill=255)
        im2.paste((0, 0, 0, 0), (0, 0), mask); im = im2
    else:
        d.ellipse([u(14), u(14), u(34), u(34)], fill=YELLOW)
        for i in range(8):
            a = i * math.pi / 4
            line(d, [(24 + 14*math.cos(a), 24 + 14*math.sin(a)), (24 + 20*math.cos(a), 24 + 20*math.sin(a))], YELLOW, 3)
    save(im, "theme_dark" if dark else "theme_light")

def app_icon():
    """Main BIDE app icon: dark squircle, orange caret + batch chevron."""
    big = 512; sc = big / 48
    im = Image.new("RGBA", (big, big), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    v = lambda x: int(x * sc)
    d.rounded_rectangle([v(2), v(2), v(46), v(46)], radius=v(11), fill=(18, 18, 18, 255))
    d.rounded_rectangle([v(2), v(2), v(46), v(46)], radius=v(11), outline=ORANGE, width=v(1.6))
    d.line([(v(13), v(15)), (v(23), v(24)), (v(13), v(33))], fill=ORANGE, width=v(4.2), joint="curve")
    for p in ((13, 15), (13, 33)): d.ellipse([v(p[0]-2.1), v(p[1]-2.1), v(p[0]+2.1), v(p[1]+2.1)], fill=ORANGE)
    d.rounded_rectangle([v(26), v(31), v(37), v(35)], radius=v(2), fill=TEAL)
    im.save("assets/BIDE.png")
    im.save("assets/BIDE.ico", sizes=[(256,256),(128,128),(64,64),(48,48),(32,32),(16,16)])

os.makedirs(OUT, exist_ok=True)
for f in (new, open_, save_, print_, cut, copy, paste, run, cmd, find, replace, clear_all, about, app_icon):
    f()
arrow(False); arrow(True); zoom(True); zoom(False); theme(True); theme(False)
print(sorted(os.listdir(OUT)))
