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


def sunset_glass(scene, plate, rim, radius, travel, hover, selected, focused):
    """Keep the sky stationary while the light shifts from outside to inside."""
    w, h = scene.size
    face, light, shadow, upper, lower = relief_masks(w, h, radius)
    press = min(1, max(0, travel))
    depth = press + (1 - press) * 0.68 * selected
    glow = selected + (1 - selected) * hover * 0.75
    box = (0, 0, w, h)
    scene.paste('#030214', box, shadow.point(lambda v: v * 0.95 * (1 - depth)))
    scene.paste(rim, box, light.point(lambda v: v * (0.22 + 0.68 * glow) * (1 - press)))
    scene.paste(plate, box, face)
    scene.paste('#100721', box, face.point(lambda v: v * press * 0.28))
    for mask, strength in ((upper, 1 - depth), (lower, depth)):
        scene.paste('#060315', box, mask.point(lambda v: v * (1 - strength) * 0.95))
        scene.paste(rim, box, mask.point(lambda v: v * strength * (0.36 + 0.5 * glow)))
    if glow or focused:
        edge = Image.new('L', scene.size)
        ImageDraw.Draw(edge).rounded_rectangle(
            (4, 3, w - 5, h - 5), radius, fill=None, outline=255 if focused else round(235 * glow)
        )
        scene.paste('#FFF7EF' if focused else rim, box, edge)
    return scene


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
    for x0, color in ((0, '#773BD4'), (w, '#FF644B')):
        glow = Image.new('L', sky.size)
        rings = ImageDraw.Draw(glow)
        for r in range(194, 0, -3):
            rings.ellipse((x0 - r, h - 66 - r, x0 + r, h - 66 + r), fill=int(80 * (1 - r / 194)**2))
        sky.paste(color, (0, 0, w, h), glow)
    # Violet twilight, with the sun just right of the cat's silhouette.
    bands = Image.new('RGB', (1, 7))
    bands.putdata([ImageColor.getrgb(c) for c in (
        '#080B18', '#21184E', '#613181', '#BC417E', '#FF7857', '#FFBF69', '#FF8360'
    )])
    scene = bands.resize((240, 48), Image.Resampling.BICUBIC)
    d = ImageDraw.Draw(scene, 'RGBA')
    for r in range(42, 0, -1):
        d.ellipse((150 - r, 30 - r, 150 + r, 30 + r), fill=(255, 173, 80, 9))
    for _ in range(90):
        d.point((rng.randrange(240), rng.randrange(16)), fill=(210, 212, 255, rng.randrange(45, 195)))
    for dy in range(-11, 12):
        if dy in (2, 5, 8):
            continue
        dx = round(math.sqrt(121 - dy * dy))
        d.line((150 - dx, 30 + dy, 150 + dx, 30 + dy), fill=(255, 233 - 2 * dy, 157 - 6 * dy))
    for _ in range(46):
        x, y = rng.randrange(240), rng.randrange(16, 40)
        for i in range(rng.randrange(3, 10)):
            a = x + 3 * i
            b = y - i * 0.6 + rng.random() * 1.5
            d.ellipse(
                (a, b, a + 9, b + rng.random() * 2),
                fill=rng.choice([(90, 23, 86, 48), (255, 173, 114, 65)]),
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


def block_title(bg):
    # Original bitmap lettering and a small grass-topped cube.
    im = Image.new('RGB', (70, 16), bg)
    d = ImageDraw.Draw(im)
    rng = random.Random(91)
    for x in range(14):
        y0 = abs(6 - x) // 2 + 1
        for y in range(y0, 16 - y0):
            grass = y < 8 - y0 + rng.randrange(2)
            color = rng.choice(
                ('#82BE45', '#72A639', '#A3D74D') if grass else ('#7D5036', '#986342', '#B17B51')
            )
            if x > 6 and y >= 7 - y0:
                color = tuple(int(v * 0.71) for v in ImageColor.getrgb(color))
            d.point((x, y), fill=color)
    letters = {
        'P': [30, 17, 17, 30, 16, 16, 16],
        'I': [31, 4, 4, 4, 4, 4, 31],
        'X': [17, 17, 10, 4, 10, 17, 17],
        'E': [31, 16, 16, 30, 16, 16, 31],
        'L': [16, 16, 16, 16, 16, 16, 31],
        'C': [15, 16, 16, 16, 16, 16, 15],
        'A': [14, 17, 17, 31, 17, 17, 17],
        'T': [31, 4, 4, 4, 4, 4, 4],
    }
    for i, ch in enumerate('PIXELCAT'):
        x = 17 + 6 * i + 3 * (i >= 5)
        for y, bits in enumerate(letters[ch]):
            for j in range(5):
                if bits & (16 >> j):
                    d.point((x + j, y + 6), fill='#635F57')
                    d.point((x + j, y + 4), fill='#FCF9EB' if y < 4 else '#D5D0C4')
    return im.resize((140, 32), Image.Resampling.NEAREST)


@lru_cache(24)
def stone_grain(w, h, seed):
    rng = random.Random(84 + seed)
    texture = Image.new('L', (w // 4, h // 4))
    texture.putdata([rng.choice((0, 0, 0, 9, 13, 21)) for _ in range(texture.width * texture.height)])
    return texture.resize((w, h), Image.Resampling.NEAREST)


@lru_cache(24)
def seconds_track(w, kind, bg, accent):
    # Paint the unlit and lit strips once. The clock reveals one sixtieth at a time.
    layers = []
    for on in (False, True):
        img = Image.new('RGB', (w, 6), bg)
        d = ImageDraw.Draw(img)
        if kind in ('blocks', 'none', 'lofi'):
            if kind == 'blocks':
                d.rectangle((0, 0, w, 5), fill='#100F0E')
            for i in range(60):
                x = round(i * w / 60)
                end = round((i + 1) * w / 60) - 1
                if kind == 'lofi':
                    top = (2, 0, 1, 3, 1, 0, 2)[i % 7]
                    d.rectangle((x, top, end, 5), fill='#14152A')
                    for y in range(top + 1, 6, 3):
                        for j in (1, 4):
                            if (i + j + y) % 4:
                                d.line(
                                    (x + j, y, x + j + 1, y),
                                    fill=('#FFCA83' if i % 3 else '#FF9079') if on else '#41405B',
                                )
                elif kind == 'blocks':
                    d.rectangle((x + 2, 1, end, 4), fill='#75BB2D' if on else '#423B31')
                    if on:
                        d.line((x + 2, 1, end, 1), fill='#D1FF72')
                else:
                    d.rectangle((x, 0, end - 1, 5), fill=accent if on else '#3D4B60')
                    d.rectangle((x + 1, 1, end - 1, 5), fill='#38A953' if on else '#121B29')
        elif kind == 'slash':
            for x in range(-5, w, 10):
                d.polygon(
                    [(x, 5), (x + 5, 0), (x + 11, 0), (x + 6, 5)],
                    fill=('#FF883E' if x % 40 == 35 else '#FE4833') if on else '#502C2A',
                )
        elif kind == 'circuit':
            color = accent if on else '#384629'
            for x in range(0, w, 36):
                d.line(
                    [(x, 3), (x + 9, 3), (x + 12, 0), (x + 24, 0), (x + 27, 3), (x + 36, 3)], fill=color
                )
                d.line((x + 10, 5, x + 25, 5), fill=color)
                d.rectangle((x + 2, 2, x + 5, 4), fill=color)
        elif kind in ('rog', 'island'):
            palette = (
                ['#FA175F', '#FF783E', '#FFE75B', '#36EAC1', '#4779FF', '#C040FF', '#FA175F']
                if kind == 'rog'
                else ['#925CFF', '#F472B8', '#FF9C65']
            )
            colors = list(map(ImageColor.getrgb, palette))
            for x in range(w):
                k, t = divmod(x * (len(colors) - 1) / w, 1)
                a, b = colors[int(k) : int(k) + 2]
                rgb = tuple(round(i + (j - i) * t) for i, j in zip(a, b))
                d.line((x, 2, x, 3), fill=rgb if on else '#383044')
                if on:
                    d.point((x, 4), fill=tuple(i // 2 for i in rgb))
        elif kind == 'wilds':
            d.rectangle((0, 0, w, 5), fill='#9B8053')
            d.rectangle((0, 1, w, 4), fill='#EABD54' if on else '#362F21')
            d.line((0, 1, w, 1), fill='#FFE999' if on else '#17180E')
            for x in range(0, w, 40):
                d.polygon([(x - 3, 0), (x, 3), (x + 3, 0)], fill='#72552E')
                d.point((x, 1), fill='#FCE09F')
        elif kind == 'soft':
            light = sum(ImageColor.getrgb(bg)) > 400
            d.rounded_rectangle((6, 0, w - 7, 5), 3, fill='#FFFFFF' if light else '#616A9C')
            d.rounded_rectangle((6, 0, w - 7, 4), 2, fill='#A5B1BE' if light else '#202548')
            d.rounded_rectangle(
                (7, 1, w - 8, 4), 2, fill=accent if on else ('#D1D9E2' if light else '#32385D')
            )
        else:
            dark = kind == 'oneui_dark'
            color = '#D7CDBF' if dark else '#6BAFFF' if kind == 'oneui' else accent
            d.rounded_rectangle(
                (6, 1, w - 7, 4), 2, fill=color if on else ('#494747' if dark else '#CED9E8')
            )
        layers.append(img)
    return tuple(layers)


def seconds_frame(track, second, kind):
    off, on = track
    img = off.copy()
    inset = 6 if kind in ('oneui', 'oneui_dark', 'soft') else 0
    x = inset + round(second * (img.width - 2 * inset) / 60)
    if second:
        img.paste(on.crop((0, 0, x, 6)), (0, 0))
        d = ImageDraw.Draw(img)
        if kind == 'island':
            d.line((x - 5, 2, x + 4, 2), fill='#FFD2BD')
            d.polygon([(x, 0), (x + 2, 3), (x, 5), (x - 2, 3)], fill='#FFF6EB')
        elif kind in ('oneui', 'oneui_dark', 'soft'):
            d.ellipse((x - 2, 1, x + 1, 4), fill=on.getpixel((x - 1, 2)))
        elif kind == 'rog':
            d.line((x - 3, 5, x + 2, 0), fill='#FFFFFF', width=2)
    return img
