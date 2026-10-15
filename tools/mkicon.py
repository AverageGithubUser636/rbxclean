# Рисует иконку rbxclean: метла поверх скруглённого квадрата. Свой оригинальный рисунок, без элементов логотипа Roblox.
import math, struct, io
from PIL import Image, ImageDraw, ImageFilter

N = 2048                      # рисуем крупно, потом уменьшаем
k = N / 1024.0
def P(x, y): return (x * k, y * k)

img = Image.new("RGBA", (N, N), (0, 0, 0, 0))

# фон: скруглённый квадрат с вертикальным градиентом
grad = Image.new("RGBA", (N, N))
gd = ImageDraw.Draw(grad)
top, bot = (28, 190, 170), (28, 88, 210)
for y in range(N):
    t = y / (N - 1)
    gd.line([(0, y), (N, y)], fill=tuple(int(top[i] + (bot[i] - top[i]) * t) for i in range(3)) + (255,))
mask = Image.new("L", (N, N), 0)
ImageDraw.Draw(mask).rounded_rectangle([P(40, 40), P(984, 984)], radius=210 * k, fill=255)
img.paste(grad, (0, 0), mask)

# лёгкий блик сверху
hl = Image.new("RGBA", (N, N), (0, 0, 0, 0))
ImageDraw.Draw(hl).rounded_rectangle([P(60, 60), P(964, 520)], radius=190 * k, fill=(255, 255, 255, 34))
hl.putalpha(Image.composite(hl.getchannel("A"), Image.new("L", (N, N), 0), mask))
img = Image.alpha_composite(img, hl)

# метла
ang = math.atan2(390, -290)             # направление «вниз-влево»
d = (math.cos(ang), math.sin(ang))
p = (-d[1], d[0])
def pt(o, a, b): return P(o[0] + d[0] * a + p[0] * b, o[1] + d[1] * a + p[1] * b)
tip = (790, 150)                         # верх рукояти
base = (tip[0] + d[0] * 440, tip[1] + d[1] * 440)   # низ рукояти

layer = Image.new("RGBA", (N, N), (0, 0, 0, 0))
ld = ImageDraw.Draw(layer)
# рукоять
ld.line([P(*tip), P(*base)], fill=(246, 204, 120, 255), width=int(54 * k))
for c in (tip, base):
    r = 27 * k
    cx, cy = c[0] * k, c[1] * k
    ld.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(246, 204, 120, 255))
# щётка: трапеция, расширяющаяся от обоймы
def quad(a0, w0, a1, w1, col):
    ld.polygon([pt(base, a0, -w0 / 2), pt(base, a0, w0 / 2), pt(base, a1, w1 / 2), pt(base, a1, -w1 / 2)], fill=col)
quad(40, 150, 310, 360, (255, 247, 220, 255))
# полоски щетины
for i in range(-4, 5):
    f = i / 4.0
    ld.line([pt(base, 120, f * 70), pt(base, 308, f * 172)], fill=(226, 196, 130, 255), width=int(9 * k))
# обойма
quad(10, 168, 62, 176, (60, 70, 96, 255))
# тень под метлой
sh = layer.filter(ImageFilter.GaussianBlur(14 * k))
sh = Image.merge("RGBA", (Image.new("L", (N, N), 0),) * 3 + (sh.getchannel("A").point(lambda v: int(v * 0.35)),))
shifted = Image.new("RGBA", (N, N), (0, 0, 0, 0))
shifted.paste(sh, (int(10 * k), int(14 * k)))
shifted.putalpha(Image.composite(shifted.getchannel("A"), Image.new("L", (N, N), 0), mask))
img = Image.alpha_composite(img, shifted)
img = Image.alpha_composite(img, layer)

# искры чистоты
def star(cx, cy, r, col):
    dd = ImageDraw.Draw(img)
    pts = []
    for i in range(8):
        a = math.pi / 4 * i - math.pi / 2
        rr = r if i % 2 == 0 else r * 0.22
        pts.append(P(cx + rr * math.cos(a), cy + rr * math.sin(a)))
    dd.polygon(pts, fill=col)
star(250, 250, 120, (255, 255, 255, 255))
star(430, 160, 56, (255, 255, 255, 230))
star(150, 440, 48, (255, 255, 255, 230))

img = img.resize((1024, 1024), Image.LANCZOS)
img.save("master.png")

sizes = [16, 32, 48, 256]
pngs = []
for s in sizes:
    im = img.resize((s, s), Image.LANCZOS)
    if s <= 32:
        im = im.filter(ImageFilter.UnsharpMask(radius=0.6, percent=60, threshold=2))
    if s >= 48:
        im = im.quantize(colors=160, method=Image.FASTOCTREE, dither=Image.NONE)
    b = io.BytesIO(); im.save(b, "PNG", optimize=True); pngs.append((s, b.getvalue()))
    im.convert("RGBA").save("p%d.png" % s)
hdr = struct.pack("<HHH", 0, 1, len(pngs))
off = 6 + 16 * len(pngs)
ent = b""; data = b""
for s, bts in pngs:
    ent += struct.pack("<BBBBHHII", 0 if s >= 256 else s, 0 if s >= 256 else s, 0, 0, 1, 32, len(bts), off + len(data))
    data += bts
open("rbxclean.ico", "wb").write(hdr + ent + data)
print("ico", len(hdr + ent + data))
