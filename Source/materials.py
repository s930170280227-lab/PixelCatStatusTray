"""Cached button relief, etched brand patterns and a dusk skyline for the tray."""

from functools import lru_cache
import math
import random
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageChops, ImageColor


@lru_cache(48)
def relief_masks(w, h, r):
    # Light enters at the upper left. Reverse shadow and highlight inside a recess.
    r = min(r, (h - 8) // 2, (w - 8) // 2)
    base = Image.new('L', (w * 3, h * 3))
    ImageDraw.Draw(base).rounded_rectangle((12, 10, w * 3 - 13, h * 3 - 14), r * 3, fill=255)
    face = base.resize((w, h), Image.Resampling.LANCZOS)

    def offset(dx, dy):
        out = Image.new('L', (w, h))
        out.paste(face, (dx, dy))
        return out.filter(ImageFilter.GaussianBlur(2.1))

    bright, shade = offset(-2, -2), offset(2, 2)
    return (face, bright, shade, ImageChops.subtract(face, shade), ImageChops.subtract(face, bright))


def relief(size, bg, paint, r, depth, focus):
    w, h = size
    face, light, shadow, inner, glint = relief_masks(w, h, r)
    # Match the shadow to the surface so dark relief never has white halos.
    dark = sum(ImageColor.getrgb(bg)) < 384
    shade, highlight, groove = (
        ('#101636', '#5964A0', '#0F1336') if dark else ('#9FABBB', 'white', '#899AAE')
    )
    up = Image.new('RGB', size, bg)
    up.paste(shade, (0, 0), shadow)
    up.paste(highlight, (0, 0), light)
    up.paste(paint, (0, 0), face)
    down = Image.new('RGB', size, bg)
    down.paste(paint, (0, 0), face)
    down.paste(groove, (0, 0), inner)
    down.paste(highlight, (0, 0), glint)
    img = Image.blend(up, down, min(1, max(0, depth)))
    if focus:
        ImageDraw.Draw(img).rounded_rectangle(
            (4, 3, w - 5, h - 5), r, outline='#92AAEF' if dark else '#52818E'
        )
    return img


BRANDS = {'oneui': 'samsung', 'oneui_dark': 'samsung', 'rog': 'rog', 'slash': 'amd', 'circuit': 'nvidia'}


@lru_cache(12)
def _emblem(brand, width):
    """Get the monochrome silhouette for the button embossing, never a standalone badge."""
    try:
        with Image.open(Path(__file__).resolve().parent / 'marks' / (brand + '.png')) as source:
            alpha = source.getchannel('A')
            alpha = alpha.crop(alpha.getbbox())
            alpha.thumbnail((width, 17), Image.Resampling.LANCZOS)
            return alpha
    except OSError:
        return None


@lru_cache(96)
def _etching(brand, w, h, variant):
    # Draw a different segment of the same motif on neighboring keys.
    k = 3
    plate = Image.new('L', (w * k, h * k))
    pen = ImageDraw.Draw(plate)

    def path(points, value=200, width=1):
        pen.line(
            [(round(x * k), round(y * k)) for x, y in points],
            fill=value,
            width=max(1, round(width * k)),
            joint='curve',
        )

    def polygon(points, value):
        pen.polygon([(round(x * k), round(y * k)) for x, y in points], fill=value)

    def dot(x, y, r, value=255):
        pen.ellipse(((x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k), fill=value)

    if brand == 'nvidia':
        for j in range(3):
            x = w - 7 - 5 * j
            y = h - 10 - j * 5
            end = x - 9 - ((j + variant) % 3) * 4
            path([(x, y - 13 - variant * 4), (x, y - 4), (x - 4, y), (end, y)], 205, 0.95)
            dot(end, y, 1.55)
        for j in range(2):
            y = h - 28 + variant * 3 + 4 * j
            path([(1, y), (10, y), (16, y - 6), (26, y - 6)], 150, 0.8)
            dot(26, y - 6, 1.2, 190)
    elif brand == 'amd':
        # Offset corner facets, derived from the angled outline of the arrow.
        for i in range(3):
            x = w - 3 - i * 7
            y = h - 35 + variant * 3 + i * 4
            polygon(
                [(x - 18, y), (x, y), (x, y + 18), (x - 5, y + 13), (x - 5, y + 5), (x - 13, y + 5)],
                245 - i * 64,
            )
        for j in range(2):
            x = 3 + j * 5
            y = h - 6 - j * 4
            path([(x, y - 13), (x, y), (x + 13, y)], 152 - j * 54, 2)
    elif brand == 'rog':
        for i in range(3):
            x = 1 + i * 6 - variant * 2
            polygon([(x, h - 5), (x + 4, h - 5), (x + 20, h - 30 + i * 4)], 215 - i * 50)
        for row in range(6):
            for col in range(7):
                x = w - 6 - col * 4
                y = h - 10 - row * 4
                if col + row > 5 + variant:
                    continue
                v = max(50, 238 - 25 * (col + row))
                path([(x - 1.3, y), (x + 0.6, y - 2)], v, 1.45)
    else:
        # A little constellation with orbit lines, rather than repeating a wordmark.
        x, y = w - 18, h - 19 + variant * 2
        for i in range(2):
            pts = []
            for angle in range(360):
                t = angle * math.pi / 180
                u = (23 + i * 7) * math.cos(t)
                v = (6 + i * 2) * math.sin(t)
                pts.append((x + u * 0.83 + v * 0.55, y + v * 0.83 - u * 0.55))
            path(pts, 152 - 40 * i, 0.8)
        for dx, dy, r in [(0, 0, 3.6), (-7, -6, 1.9), (6, -5, 1.5)]:
            cx, cy = x + dx, y + dy
            polygon(
                [
                    (cx, cy - r),
                    (cx + r * 0.32, cy - r * 0.32),
                    (cx + r, cy),
                    (cx + r * 0.32, cy + r * 0.32),
                    (cx, cy + r),
                    (cx - r * 0.32, cy + r * 0.32),
                    (cx - r, cy),
                    (cx - r * 0.32, cy - r * 0.32),
                ],
                255,
            )
        dot(13, h - 17 - variant * 2, 1.4, 185)
        dot(19, h - 12 - variant * 2, 1, 143)
    return plate.resize((w, h), Image.Resampling.LANCZOS)


@lru_cache(96)
def _edges(w, h, r):
    # Protect long labels, clipped corners, selection indicators and preview artwork.
    boundary = Image.new('L', (w, h))
    ImageDraw.Draw(boundary).rounded_rectangle((4, 3, w - 5, h - 8), radius=r, fill=255)
    falloff = Image.new('L', (w, 1))
    falloff.putdata(
        [int(255 * max(0, min(1, (abs(x - w * 0.5) - w * 0.15) / (w * 0.21)))) for x in range(w)]
    )
    return ImageChops.multiply(boundary, falloff.resize((w, h)))


def emboss(img, kind, color, variant, radius, hover, selection, primary):
    w, h = img.size
    if w < 90:
        return img
    brand = BRANDS[kind]
    detail = _etching(brand, w, h, variant)
    strength = 0.215 + 0.19 * hover + 0.18 * selection
    if primary:
        strength = 0.18 + 0.13 * hover
    if brand == 'samsung' and not primary:
        strength += 0.045
    relief = detail.point(lambda n: n * strength)
    # A glint moves along the engraved edge on hover, driven by the existing tween.
    if 0 < hover < 1:
        x0 = w - 3 - hover * 35
        glint = Image.new('L', (w, 1))
        glint.putdata([int(120 * max(0, 1 - abs(x - x0) / 7)) for x in range(w)])
        relief = ImageChops.add(relief, ImageChops.multiply(detail, glint.resize((w, h))))
    if not primary and brand in ('nvidia', 'rog') and selection + hover > 0:
        mark = _emblem(brand, 25)
        if mark is not None:
            factor = max(selection, hover)
            emblem = Image.new('L', (w, h))
            x = w - mark.width - 6
            y = h - 19 - mark.height // 2
            emblem.paste(mark, (x, y))
            relief.paste(0, (w // 2, 0, w, h), Image.new('L', (w - w // 2, h), round(240 * factor)))
            relief = ImageChops.lighter(relief, emblem.point(lambda n: n * factor * 0.55))
    relief = ImageChops.multiply(relief, _edges(w, h, radius))
    result = img.copy()
    result.paste(color, (0, 0), relief)
    return result


@lru_cache(3)
def dusk(w, h, settings):
    rng = random.Random(214)
    sky = Image.new('RGB', (w, h))
    d = ImageDraw.Draw(sky)
    offset = 112 if settings else 0
    horizon = offset + int((h - offset) * 0.66)
    stops = [
        (0, '#191D32'),
        (41, '#191D32'),
        (offset + int((h - offset) * 0.35), '#484466'),
        (offset + int((h - offset) * 0.52), '#96637C'),
        (horizon, '#FFAF86'),
        (h, '#181B31'),
    ]
    for (y1, c1), (y2, c2) in zip(stops, stops[1:]):
        for y in range(y1, y2):
            t = (y - y1) / (y2 - y1)
            c = tuple(
                round(a + (b - a) * t) for a, b in zip(ImageColor.getrgb(c1), ImageColor.getrgb(c2))
            )
            d.line((0, y, w, y), fill=c)
    d = ImageDraw.Draw(sky, 'RGBA')
    for _ in range(115):
        x, y = rng.randrange(w), rng.randint(41, int(h * 0.50))
        d.point((x, y), (255, 237, 200, rng.randint(40, 210)))
    x, y = round(w * 0.51), 61 + offset
    for r in range(30, 8, -2):
        d.ellipse((x - r, y - r, x + r, y + r), fill=(255, 194, 140, 5))
    d.ellipse((x - 9, y - 9, x + 9, y + 9), fill='#FFE2B8')
    for _ in range(38):
        x, y = rng.randrange(w), rng.randint(offset + int((h - offset) * 0.36), horizon)
        d.ellipse((x - 44, y, x + rng.randint(12, 64), y + rng.randint(1, 5)), fill=(247, 183, 176, 38))
    for j, col in enumerate(('#74536B', '#51405D', '#35304D')):
        ridge = [
            (
                x,
                horizon
                + j * 15
                + 12 * math.sin(x / 44 + j)
                + 9 * math.cos(x / 21 + j)
                + rng.randint(-3, 3),
            )
            for x in range(0, w + 6, 5)
        ]
        d.polygon(ridge + [(w, h), (0, h)], fill=col)
    for j, col in enumerate(('#332E49', '#23223B', '#15192B')):
        x = -3
        while x < w:
            bw = rng.randint(10, 30) + j * 5
            top = min(h - 1, horizon + int((h - offset) * 0.094 * j) + rng.randint(-25, 35))
            d.rectangle((x, top, x + bw, h), fill=col)
            d.rectangle((x + 4, top - 4, x + 10, top), fill=col)
            if rng.random() < 0.3:
                d.line((x + 6, top - 18, x + 6, top), fill=col)
            for wx in range(x + 3, x + bw - 3, 6):
                for wy in range(top + 4, h - 10, 9):
                    if rng.random() < 0.26:
                        d.rectangle((wx, wy, wx + 2, wy + 3), fill=(255, 197, 127, rng.randint(50, 192)))
            x += bw + 2
    for delta in (0, 5):
        d.line(
            [
                (
                    x,
                    round(
                        offset + (h - offset) * 0.36 + delta + 32 * math.sin(x / w * math.pi) - x * 0.075
                    ),
                )
                for x in range(w)
            ],
            fill=(18, 18, 39, 170),
        )
    for y in range(h - 62, h):
        d.line((0, y, w, y), fill=(17, 20, 38, (y - h + 62) * 3))
    return sky, sky.filter(ImageFilter.GaussianBlur(4))


@lru_cache(4)
def horizon(w, h, settings):
    # Align the window sill with the bottom of the clock row.
    y0 = 86 + 112 * settings
    sky = Image.new('RGB', (w, h), '#080B18')
    rng = random.Random(19)
    d = ImageDraw.Draw(sky, 'RGBA')
    for _ in range(h):
        x, y = rng.randrange(w), rng.randrange(46, h)
        d.point((x, y), fill=(186, 192, 255, rng.randrange(30, 148)))
    # Diffuse reflections of the sunset under the tiles.
    for x0 in (0, w):
        for r in range(194, 0, -3):
            d.ellipse((x0 - r, h - 66 - r, x0 + r, h - 66 + r), fill=(122, 60, 67, 3))
    scene = Image.new('RGB', (240, 48), '#080B18')
    d = ImageDraw.Draw(scene, 'RGBA')
    for r in range(145, 0, -1):
        t = 1 - r / 145
        ry = r * 0.29
        d.ellipse(
            (120 - r, 37 - ry, 120 + r, 37 + ry),
            fill=(int(9 + 246 * min(1, t**1.6 * 1.55)), int(12 + 201 * t**2), int(29 + 86 * t)),
        )
    for _ in range(90):
        d.point((rng.randrange(240), rng.randrange(22)), fill=(210, 212, 255, rng.randrange(45, 195)))
    for _ in range(46):
        x, y = rng.randrange(240), rng.randrange(16, 40)
        for i in range(rng.randrange(3, 10)):
            a = x + 3 * i
            b = y - i * 0.6 + rng.random() * 1.5
            d.ellipse(
                (a, b, a + 9, b + rng.random() * 2),
                fill=rng.choice([(42, 18, 41, 85), (255, 141, 78, 73)]),
            )
    for x in range(0, 240, 7):
        top = 40 - rng.randrange(7) + int(4 * math.sin(x / 240 * math.pi))
        d.rectangle((x, top, x + 7, 47), fill='#100F1C')
        for y in range(top + 2, 46, 3):
            for j in (1, 3, 5):
                if rng.random() < 0.24:
                    d.point((x + j, y), fill='#F6AB64')
    scene = scene.resize((720, 144), Image.Resampling.BICUBIC)
    d = ImageDraw.Draw(scene)
    for x, y in ((178, 24), (224, 34)):
        d.line((x, 0, x, y), fill='#555173', width=2)
        d.ellipse((x - 17, y - 15, x + 17, y + 15), fill='#15162C', outline='#999AC7', width=2)
        d.arc((x - 15, y - 13, x + 15, y + 13), 192, 245, fill='#E6E3FF', width=3)
        d.line((x, y + 6, x, y + 28), fill='#D98469', width=2)
        d.polygon([(x - 5, y + 25), (x + 6, y + 25), (x + 11, y + 55), (x + 1, y + 57)], fill='#CD5134')
        d.ellipse((x - 3, y - 3, x + 3, y + 3), fill='#FFAF72')
    ink = '#080710'
    d.rectangle((314, 124, 407, 135), fill='#443139')
    d.rectangle((318, 120, 412, 127), fill='#A0735B')
    d.ellipse((340, 77, 380, 122), fill=ink)
    d.polygon([(340, 101), (346, 63), (374, 63), (380, 101)], fill=ink)
    d.ellipse((343, 48, 377, 79), fill=ink)
    d.polygon([(344, 64), (342, 40), (358, 53), (363, 53), (378, 40), (376, 64)], fill=ink)
    d.arc((317, 100, 366, 137), 28, 171, fill=ink, width=7)
    scene = scene.resize((240, 48), Image.Resampling.LANCZOS)
    fade = Image.new('L', scene.size)
    for x in range(240):
        for y in range(48):
            fade.putpixel((x, y), int(255 * min(1, x / 40, (239 - x) / 40, y / 10, (47 - y) / 3)))
    sky.paste(scene, (w // 2 - 120, y0 - 48), fade)
    return sky, sky.filter(ImageFilter.GaussianBlur(4))
