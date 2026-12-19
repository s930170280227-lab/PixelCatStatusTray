"""Shared Tk/ttk surfaces. Rasterize only when a control changes size or state."""

import ctypes
from functools import lru_cache
import tkinter as tk
from tkinter import ttk
from tkinter.font import Font
from PIL import Image, ImageTk, ImageDraw, ImageOps, ImageColor, ImageFilter

import themes

FONT = 'Microsoft JhengHei UI'
STYLE = themes.GLASS
CLASSIC = False


def set_theme(skin):
    global STYLE, CLASSIC, BG, PANEL, BORDER, TEXT, MUTED, AQUA, LILAC, INK
    STYLE = skin
    CLASSIC = skin['base'] == 'classic'
    BG, PANEL, BORDER, TEXT, MUTED, AQUA, LILAC, INK = (
        skin[k] for k in ('background', 'panel', 'border', 'text', 'muted', 'accent', 'secondary', 'ink')
    )
    surface.cache_clear()


def blend(a, b, t):
    return '#%02x%02x%02x' % tuple(
        round(i + (j - i) * t) for i, j in zip(ImageColor.getrgb(a), ImageColor.getrgb(b))
    )


@lru_cache(96)
def mask(w, h, r):
    m = Image.new('L', (3 * w, 3 * h))
    ImageDraw.Draw(m).rounded_rectangle((0, 0, 3 * w - 1, 3 * h - 1), radius=3 * r, fill=255)
    return m.resize((w, h), Image.Resampling.LANCZOS)


def gradient(w, h, a, b):
    strip = Image.new('RGB', (2, 2))
    strip.putdata([ImageColor.getrgb(x) for x in (a, blend(a, b, 0.78), blend(a, b, 0.22), b)])
    return strip.resize((w, h), Image.Resampling.BILINEAR)


@lru_cache(100)
def surface(w, h, bg, a, b, line, r):
    img = Image.new('RGB', (w, h), bg)
    if CLASSIC:
        if line != bg or a != bg:
            pen = ImageDraw.Draw(img)
            pen.rectangle((2, 4, w - 3, h - 2), fill='#080d14')
            pen.rectangle((2, 1, w - 3, h - 5), fill=a, outline=line)
        return img
    r = min(STYLE['radius'], (h - 8) // 2, (w - 6) // 2)
    shape = mask(w - 4, h - 6, r)
    if a == b == line == bg:
        return img
    if STYLE['ornament'] == 'oneui':
        r = min(22, (h - 6) // 2, (w - 4) // 2)
        edge = mask(w - 4, h - 6, r)
        img.paste(blend(bg, '#7188ac', 0.17), (2, 3), edge)
        img.paste(gradient(w - 4, h - 6, a, b), (2, 1), edge)
        if line == TEXT:
            img.paste(TEXT, (2, 1), edge)
            img.paste(gradient(w - 8, h - 10, a, b), (4, 3), mask(w - 8, h - 10, r - 2))
        return img
    if STYLE['ornament'] == 'wilds':
        # Cut brass corners, recessed edges and a small woven border.
        iw, ih = w - 6, h - 8
        plate = gradient(iw, ih, a, b)
        pen = ImageDraw.Draw(plate)
        for side in (0, 1):
            x = iw - 1 if side else 0
            sign = -1 if side else 1
            for y in range(3, ih - 2, 7):
                pen.line([(x, y - 3), (x + sign * 4, y), (x, y + 3)], fill=blend(a, line, 0.55))
            for y, dy in ((0, 1), (ih - 1, -1)):
                pen.line(
                    [
                        (x + sign * 3, y + dy * 9),
                        (x + sign * 10, y + dy * 2),
                        (x + sign * 20, y + dy * 2),
                    ],
                    fill=blend(a, line, 0.75),
                )
        img.paste(line, (2, 1), shape)
        img.paste(plate, (3, 2), mask(iw, ih, max(0, r - 1)))
        return img
    if STYLE['ornament'] in ('slash', 'circuit'):
        img.paste(gradient(w - 4, h - 6, a, b), (2, 1), shape)
        if line == TEXT:
            ImageDraw.Draw(img).rounded_rectangle((2, 1, w - 3, h - 6), r, outline=TEXT, width=2)
        elif line != BORDER and a.lower() != STYLE['gradient_start'].lower():
            pen = ImageDraw.Draw(img)
            if STYLE['ornament'] == 'circuit':
                pen.rectangle((2, 2, 4, h - 7), fill=line)
            else:
                pen.rectangle((7, h - 8, w - 8, h - 6), fill=line)
        return img
    glow = Image.new('L', (w, h))
    glow.paste(shape, (2, 4))
    img.paste(
        blend(bg, line, 0.30) if line == AQUA else '#080a15',
        (0, 0),
        glow.filter(ImageFilter.GaussianBlur(2)),
    )
    img.paste(line, (2, 1), shape)
    img.paste(gradient(w - 6, h - 8, a, b), (3, 2), mask(w - 6, h - 8, max(0, r - 1)))
    return img


def divider(parent):
    if STYLE['ornament'] == 'oneui':
        return tk.Frame(parent, bg=BG, height=1)
    if STYLE['ornament'] == 'none':
        return tk.Frame(parent, bg=BORDER, height=1)
    bar = tk.Canvas(parent, bg=BG, height=15, width=1, bd=0, highlightthickness=0)

    def paint(e):
        bar.delete('all')
        mid = e.width // 2
        ornament = STYLE['ornament']
        if ornament == 'orbit':
            for i in range(5):
                x = mid + (i - 2) * 13
                r = 3 - abs(i - 2)
                bar.create_oval(x - r, 7 - r, x + r, 7 + r, fill=AQUA if i == 2 else LILAC, outline='')
            return
        if ornament == 'slash':
            for x in range(mid - 15, mid + 16, 8):
                bar.create_polygon(x - 5, 12, x + 2, 2, x + 6, 2, x - 1, 12, fill=LILAC)
            bar.create_line(0, 7, mid - 27, 7, fill=BORDER)
            bar.create_line(mid + 27, 7, e.width, 7, fill=BORDER)
            return
        if ornament == 'circuit':
            for s in (-1, 1):
                bar.create_line(
                    mid + s * 8, 4, mid + s * 50, 4, mid + s * 57, 10, mid + s * mid, 10, fill=BORDER
                )
                bar.create_rectangle(mid + s * 8 - 2, 2, mid + s * 8 + 2, 6, fill=AQUA, outline='')
            return
        for sign in (-1, 1):
            bar.create_line(mid + sign * 37, 7, mid + sign * mid, 7, fill=BORDER)
            for offset in (13, 23, 33):
                x = mid + sign * offset
                bar.create_polygon(x - 6, 7, x, 4, x + 6, 7, x, 10, outline=LILAC, fill=BG)
        bar.create_polygon(mid - 7, 7, mid, 0, mid + 7, 7, mid, 14, outline=LILAC, fill=BG)
        bar.create_polygon(mid - 4, 7, mid, 3, mid + 4, 7, mid, 11, fill=AQUA)

    bar.bind('<Configure>', paint)
    return bar


set_theme(themes.GLASS)


def photo(path, size):
    try:
        with Image.open(path) as im:
            return ImageOps.fit(
                im.convert('RGB'), size, method=Image.Resampling.LANCZOS, centering=(0.55, 0.52)
            )
    except (OSError, ValueError):
        return gradient(*size, '#433458', '#243650')


def fit_label(widget, text, limit, font):
    if font.measure(text) <= limit:
        return text
    lo, hi = 0, len(text)
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if font.measure(text[:mid] + '…') <= limit:
            lo = mid
        else:
            hi = mid - 1
    return text[:lo] + '…'


def motion():
    enabled = ctypes.c_int(1)
    ctypes.windll.user32.SystemParametersInfoW(0x1042, 0, ctypes.byref(enabled), 0)
    return bool(enabled.value)


ANIMATE = motion()


def fade(window, target=0.98):
    target = STYLE['opacity'] if target == 0.985 else max(target, STYLE['opacity'])
    if getattr(window, 'fade_job', None):
        window.after_cancel(window.fade_job)
        window.fade_job = None
    if not ANIMATE:
        window.attributes('-alpha', target)
        return

    def frame(n):
        window.attributes('-alpha', target - 0.23 * (1 - n / 7) ** 3)
        if n < 7:
            window.fade_job = window.after(16, frame, n + 1)
        else:
            window.fade_job = None

    frame(0)


def chrome(window):
    # Rounded Windows 11 corners and a dark title bar, with a plain Tk fallback.
    try:
        u = ctypes.windll.user32
        get = u.GetAncestor
        get.restype = ctypes.c_void_p
        hwnd = ctypes.c_void_p(get(ctypes.c_void_p(window.winfo_id()), 2))
        for key, value in ((20, int(sum(ImageColor.getrgb(BG)) < 384)), (33, 1 if CLASSIC else 2)):
            ctypes.windll.dwmapi.DwmSetWindowAttribute(hwnd, key, ctypes.byref(ctypes.c_int(value)), 4)
    except (AttributeError, OSError):
        pass


def setup(root):
    style = ttk.Style(root)
    style.theme_use('clam')
    style.configure(
        'Vertical.TScrollbar',
        gripcount=0,
        arrowsize=10,
        background='#455174',
        troughcolor=PANEL,
        arrowcolor=MUTED,
        bordercolor=PANEL,
        lightcolor=PANEL,
        darkcolor=PANEL,
    )
    style.map('Vertical.TScrollbar', background=[('active', '#657499')])
    style.configure(
        'Treeview',
        rowheight=42,
        background=PANEL,
        fieldbackground=PANEL,
        foreground=TEXT,
        borderwidth=0,
        font=(FONT, -14),
        indent=4,
    )
    style.layout('Treeview', [('Treeview.treearea', {'sticky': 'nswe'})])
    style.map(
        'Treeview',
        background=[('selected', STYLE['selected'] if not CLASSIC else '#304957')],
        foreground=[('selected', INK if STYLE['ornament'] == 'oneui' else AQUA)],
    )
    # Keep native checkbutton semantics, keyboard navigation and variable traces.
    icons = []
    for active in (False, True):
        img = Image.new('RGBA', (90, 54))
        pen = ImageDraw.Draw(img)
        pen.rounded_rectangle((0, 0, 89, 53), 26, fill=AQUA if active else '#505b7b')
        x = 43 if active else 8
        pen.ellipse((x, 8, x + 37, 45), fill=INK if active else TEXT)
        icons.append(ImageTk.PhotoImage(img.resize((30, 18), Image.Resampling.LANCZOS), master=root))
    if hasattr(root, 'switch_icons'):
        for old, new in zip(root.switch_icons, icons):
            root.tk.call(str(old), 'copy', str(new))
    else:
        root.switch_icons = icons
    if 'Glass.indicator' not in style.element_names():
        style.element_create(
            'Glass.indicator', 'image', icons[0], ('selected', icons[1]), width=37, sticky='w'
        )
    style.layout(
        'TCheckbutton',
        [
            (
                'Checkbutton.padding',
                {
                    'sticky': 'nswe',
                    'children': [
                        ('Glass.indicator', {'side': 'left'}),
                        (
                            'Checkbutton.focus',
                            {'side': 'left', 'children': [('Checkbutton.label', {'sticky': 'nswe'})]},
                        ),
                    ],
                },
            )
        ],
    )
    style.configure('TCheckbutton', background=PANEL, foreground=MUTED, font=(FONT, -13))
    style.map(
        'TCheckbutton',
        background=[('active', PANEL)],
        foreground=[('active', TEXT)],
        indicatorbackground=[
            ('selected', INK if STYLE['ornament'] == 'oneui' else AQUA),
            ('!selected', BG),
        ],
    )


def label(parent, text='', size=14, color=None, bold=False, **kw):
    return tk.Label(
        parent,
        text=text,
        bg=parent['bg'],
        fg=color or TEXT,
        bd=0,
        padx=0,
        pady=0,
        font=(FONT, -size, 'bold' if bold else 'normal'),
        **kw
    )


class Card(tk.Canvas):
    def __init__(self, parent):
        super().__init__(parent, width=1, height=1, bg=parent['bg'], highlightthickness=0, bd=0)
        self.layer = self.create_image(0, 0, anchor='nw')
        self.body = tk.Frame(self, bg=PANEL)
        self.body.place(x=16, y=14, relwidth=1, relheight=1, width=-32, height=-31)
        self.bind('<Configure>', self.resize)

    def resize(self, e):
        if min(e.width, e.height) < 20:
            return
        self.img = ImageTk.PhotoImage(
            surface(e.width, e.height, self['bg'], PANEL, PANEL, BORDER, 18), master=self
        )
        self.itemconfigure(self.layer, image=self.img)


class Button(tk.Canvas):
    def __init__(self, parent, text, command, width=112, height=44, kind='normal', icon=''):
        super().__init__(
            parent,
            bg=parent['bg'],
            bd=0,
            width=width,
            height=height,
            highlightthickness=0,
            takefocus=True,
            cursor='hand2',
        )
        self.command = command
        self.text = text
        self.kind = kind
        self.icon = icon
        self.active = self.hover = self.pressed = self.focused = False
        self.level = self.selection = 0.0
        self.job = None
        self.font = Font(self, family=FONT, size=-13 if height <= 42 else -14, weight='bold')
        self.bind('<Configure>', lambda e: self.draw())
        self.bind('<Enter>', lambda e: self.set_state('hover', True))
        self.bind('<Leave>', lambda e: self.set_state('hover', False))
        self.bind('<FocusIn>', lambda e: self.set_state('focused', True))
        self.bind('<FocusOut>', lambda e: self.set_state('focused', False))
        self.bind('<ButtonPress-1>', lambda e: self.set_state('pressed', True))
        self.bind('<ButtonRelease-1>', self.release)
        for key in ('<space>', '<Return>'):
            self.bind(key, lambda e: self.invoke())

    def invoke(self):
        self.command()

    def release(self, event):
        fire = self.pressed and 0 <= event.x < self.winfo_width() and 0 <= event.y < self.winfo_height()
        self.set_state('pressed', False)
        if fire:
            self.invoke()

    def set_state(self, name, value):
        if getattr(self, name) == value:
            return
        setattr(self, name, value)
        if self.job is None:
            self.animate()

    def animate(self):
        self.job = None
        pending = False
        for attr, target in [
            ('level', float(self.hover or self.focused)),
            ('selection', float(self.active)),
        ]:
            diff = target - getattr(self, attr)
            if ANIMATE and self.winfo_viewable() and abs(diff) > 0.035:
                target -= diff * 0.60
                pending = True
            setattr(self, attr, target)
        self.draw()
        if pending:
            self.job = self.after(16, self.animate)

    def draw(self):
        w, h = self.winfo_width(), self.winfo_height()
        if min(w, h) < 15:
            return
        a, b, edge, fg = STYLE['button'], STYLE['button_end'], BORDER, TEXT
        if self.kind == 'primary':
            a, b, edge, fg = STYLE['gradient_start'], STYLE['gradient_end'], AQUA, INK
        elif self.kind == 'danger':
            fg = '#bc243a' if sum(ImageColor.getrgb(BG)) >= 384 else '#ffacb9'
        elif self.kind == 'quiet':
            a, b, edge, fg = self['bg'], self['bg'], self['bg'], MUTED
        if CLASSIC and self.kind != 'quiet':
            a = b = STYLE['button']
            edge = BORDER
            if self.kind == 'primary':
                a = b = AQUA
                edge = LILAC
                fg = INK
        a = blend(a, STYLE['selected'], self.selection)
        b = blend(b, STYLE['selected_end'], self.selection)
        edge = blend(edge, AQUA, self.selection)
        fg = blend(fg, INK if CLASSIC or STYLE['ornament'] == 'oneui' else AQUA, self.selection)
        t = self.level
        a, b = blend(a, '#ffffff', t * 0.11), blend(b, LILAC, t * 0.16)
        edge = blend(edge, LILAC, t * 0.7)
        if STYLE['ornament'] == 'oneui':
            a = blend(a, LILAC, t * 0.18)
            b = blend(b, AQUA, t * 0.10)
        if self.focused:
            edge = TEXT
        if self.pressed:
            a, b = blend(a, BG, 0.26), blend(b, BG, 0.26)
        y = 2 if self.pressed else -round(t)
        icon = self.icon or ('\ue73e' if STYLE['ornament'] == 'oneui' and self.active else '')
        img = surface(w, h, self['bg'], a, b, edge, 13)
        self.image = ImageTk.PhotoImage(img, master=self)
        self.delete('all')
        self.create_image(0, y, image=self.image, anchor='nw')
        limit = w - (46 if icon else 16)
        txt = fit_label(self, self.text, limit, self.font)
        cx = (w - self.font.measure(txt) + (23 if icon else 0)) // 2
        cy = h // 2 - 2 + y
        if icon:
            self.create_text(cx - 16, cy, text=icon, font=('Segoe MDL2 Assets', -15), fill=fg)
        self.create_text(cx, cy, text=txt, font=self.font, anchor='w', fill=fg)


class StatusTile(Button):
    """Show the entire image, keeping its caption outside the artwork."""

    def __init__(self, parent, text, command, path, height):
        super().__init__(parent, text, command, 1, height)
        self.path = path
        self.frame_job = None
        self.gif = None
        self.art = self._poster()
        self.poster = self.art
        if path.suffix.lower() == '.gif' and ANIMATE:
            self.bind('<Enter>', self._start, add='+')
            for event in ('<Leave>', '<Unmap>', '<Destroy>'):
                self.bind(event, self._stop, add='+')

    def _poster(self):
        try:
            with Image.open(self.path) as img:
                return self._fit(img)
        except (OSError, ValueError):
            return gradient(282, 188, '#433458', '#243650')

    @staticmethod
    def _fit(img):
        return ImageOps.pad(img.convert('RGB'), (282, 188), color=BG, method=Image.Resampling.LANCZOS)

    def _start(self, event):
        if self.gif is None:
            try:
                self.gif = Image.open(self.path)
                self._next()
            except (OSError, ValueError):
                self._stop()

    def _next(self):
        self.frame_job = None
        if not self.hover or not self.winfo_viewable():
            self._stop()
            return
        try:
            try:
                self.gif.seek(self.gif.tell() + 1)
            except EOFError:
                self.gif.seek(0)
            self.art = self._fit(self.gif)
            self.draw()
            self.frame_job = self.after(max(50, self.gif.info.get('duration', 100)), self._next)
        except (OSError, ValueError):
            self._stop()

    def _stop(self, event=None):
        if self.frame_job:
            self.after_cancel(self.frame_job)
            self.frame_job = None
        if self.gif:
            self.gif.close()
            self.gif = None
        self.art = self.poster
        if self.winfo_exists() and self.winfo_viewable():
            self.draw()

    def draw(self):
        w, h = self.winfo_width(), self.winfo_height()
        if w < 30 or h < 60:
            return
        t = self.level
        edge = blend(blend(BORDER, LILAC, t), AQUA, self.selection)
        if self.focused:
            edge = TEXT
        bg = (
            blend(STYLE['button'], AQUA, self.selection)
            if CLASSIC
            else blend(STYLE['button_end'], STYLE['selected'], self.selection)
        )
        img = surface(w, h, BG, blend(bg, LILAC, t * 0.25), bg, edge, 14).copy()
        iw, ih = w - 10, h - 32
        art = ImageOps.pad(self.art, (iw, ih), color=BG, method=Image.Resampling.LANCZOS)
        if self.pressed:
            art = Image.blend(art, Image.new('RGB', art.size, BG), 0.20)
        img.paste(art, (5, 4), mask(iw, ih, 0 if CLASSIC else max(0, STYLE['radius'] - 2)))
        self.image = ImageTk.PhotoImage(img, master=self)
        self.delete('all')
        y = 2 if self.pressed else -round(t)
        self.create_image(0, y, image=self.image, anchor='nw')
        self.create_text(
            w // 2,
            h - 17 + y,
            text=fit_label(self, self.text, w - 16, self.font),
            fill=blend(TEXT, INK if CLASSIC or STYLE['ornament'] == 'oneui' else AQUA, self.selection),
            font=self.font,
        )
        if self.active:
            x = w - 20
            mark = STYLE['selected'] if STYLE['ornament'] == 'oneui' else AQUA
            self.create_oval(x - 10, y + 8, x + 10, y + 28, fill=mark, outline=INK)
            self.create_line(x - 5, y + 18, x - 1, y + 22, x + 5, y + 14, fill=INK, width=2)
