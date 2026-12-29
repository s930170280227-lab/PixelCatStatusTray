"""Pixel Cat Status — stationary/animated desktop status controller & Turing Smart Screen bridge."""

import os
import ui
import themes
from tkinter import ttk
import queue
import sys
import threading
from datetime import datetime
from pathlib import Path
import tkinter as tk
from tkinter import messagebox
from PIL import Image, ImageDraw, ImageTk

from config_store import BASE_DIR, ConfigStore
from dirty_rects import changed_rectangles
from image_processor import (
    CLOCK_FORMAT,
    H,
    W,
    Engine,
    render_usb_display,
)
from status_manager import StatusManagerDialog
from popup import show_popup, cursor_position
from win_utils import (
    APP_NAME,
    acquire_single_instance,
    enable_dpi_awareness,
    is_startup_enabled,
    release_single_instance,
    set_windows_app_id,
    set_startup,
)

APP_ICON = BASE_DIR / 'PixelCatStatus.ico'
# Ignore low-amplitude GIF palette/background jitter on the physical LCD only.
ANIMATION_TOLERANCE = 24


def load_app_icon(size: int) -> Image.Image:
    """Read the requested resolution from the bundled multi-size ICO."""
    with Image.open(APP_ICON) as icon:
        if (size, size) in icon.ico.sizes():
            return icon.ico.getimage((size, size)).convert('RGBA')
        return icon.convert('RGBA').resize((size, size), Image.Resampling.LANCZOS)


def set_window_icon(root):
    """Set the running window icon, independent of the executable resource."""
    if sys.platform == 'win32' and APP_ICON.is_file():
        try:
            root.iconbitmap(default=str(APP_ICON))
            root.iconbitmap(str(APP_ICON))
            return
        except tk.TclError:
            pass
    try:
        root._app_icon_images = [
            ImageTk.PhotoImage(load_app_icon(size), master=root) for size in (16, 32, 48, 64, 128, 256)
        ]
        root.iconphoto(True, *root._app_icon_images)
    except Exception as exc:
        print('Custom window icon unavailable:', exc)


class ScreenWorker(threading.Thread):
    """Only the worker thread touches the LCD; newest-frame queue prevents backlog."""

    def __init__(self, notify_queue: queue.Queue, com_port: str = 'AUTO'):
        super().__init__(daemon=True)
        self.requested_port = com_port or 'AUTO'
        self.notifications = notify_queue
        self.images: queue.Queue = queue.Queue(maxsize=1)
        self._stop_event = threading.Event()
        self._state_lock = threading.Lock()
        self._connected_port: str | None = None
        self._has_previous = False
        self.screen = None
        self.previous = None
        self.previous_render_key = None
        self.previous_clock = None

    @property
    def running(self) -> bool:
        return not self._stop_event.is_set()

    @property
    def connected_port(self) -> str | None:
        with self._state_lock:
            return self._connected_port

    @property
    def needs_full_frame(self) -> bool:
        with self._state_lock:
            return not self._has_previous

    def notify(self, kind: str, message: str, port: str | None = None):
        self.notifications.put((kind, message, port))

    def _find_target_port(self, comports):
        ports = list(comports())
        if self.requested_port.upper() == 'AUTO':
            for port in ports:
                if port.serial_number == 'USB35INCHIPSV2' or (port.vid == 0x1A86 and port.pid == 0x5722):
                    return port
            raise RuntimeError('找不到 USB 螢幕裝置，請確認已連接 USB35INCHIPSV2')

        devices = [port for port in ports if port.device.upper() == self.requested_port.upper()]
        if not devices:
            raise RuntimeError(f'找不到 {self.requested_port}，請確認 USB 螢幕已連線')
        port = devices[0]
        if not (port.vid == 0x1A86 and port.pid == 0x5722) and port.serial_number != 'USB35INCHIPSV2':
            raise RuntimeError(f'{port.device} 不是預期的 USB35INCHIPSV2 裝置，為安全起見未傳送資料')
        return port

    def run(self):
        try:
            from serial.tools.list_ports import comports
            from library.lcd.lcd_comm_rev_a import LcdCommRevA, Orientation

            port = self._find_target_port(comports)
            port_name = port.device
            self.screen = LcdCommRevA(com_port=port_name, display_width=320, display_height=480)
            self.screen.InitializeComm()
            # Hardware is mounted upside-down relative to the driver's default landscape.
            self.screen.SetOrientation(orientation=Orientation.REVERSE_LANDSCAPE)
            self.screen.SetBrightness(level=60)
            with self._state_lock:
                self._connected_port = port_name
            self.notify('connected', f'{port_name} 已連線（480×320）', port_name)

            while self.running:
                try:
                    img, render_key, clock_key, animated = self.images.get(timeout=0.2)
                except queue.Empty:
                    continue
                if not self.running:
                    break
                if img.size != (W, H):
                    img = img.resize((W, H))
                if img.mode != 'RGB':
                    img = img.convert('RGB')
                try:
                    if self.previous is None or render_key != self.previous_render_key:
                        self.screen.DisplayPILImage(img)
                        self.previous = img.copy()
                        with self._state_lock:
                            self._has_previous = True
                    else:
                        tolerance = ANIMATION_TOLERANCE if animated else 0
                        boxes = changed_rectangles(
                            self.previous,
                            img,
                            tolerance=tolerance,
                            exact_top=46 if clock_key != self.previous_clock else 0,
                        )
                        for x0, y0, x1, y1 in boxes:
                            patch = img.crop((x0, y0, x1, y1))
                            self.screen.DisplayPILImage(patch, x=x0, y=y0)
                            self.previous.paste(patch, (x0, y0))
                    self.previous_render_key = render_key
                    self.previous_clock = clock_key
                except Exception as exc:
                    self.notify('error', '螢幕傳輸失敗：' + str(exc)[:120], port_name)
                    break
        except BaseException as exc:
            if self.running:
                self.notify('error', 'USB 連線失敗：' + str(exc)[:120], None)
        finally:
            self._stop_event.set()
            with self._state_lock:
                self._connected_port = None
                self._has_previous = False
            if self.screen:
                try:
                    self.screen.closeSerial()
                except Exception:
                    pass
                self.screen = None

    def send(self, img: Image.Image, render_key, clock_key: str, animated: bool):
        payload = (img, render_key, clock_key, animated)
        if not self.running:
            return
        try:
            self.images.put_nowait(payload)
        except queue.Full:
            try:
                self.images.get_nowait()
            except queue.Empty:
                pass
            try:
                self.images.put_nowait(payload)
            except queue.Full:
                pass

    def stop(self):
        self._stop_event.set()


class App:
    BG, BORDER, ACCENT, MUTED = ui.BG, ui.BORDER, ui.AQUA, ui.MUTED

    def __init__(
        self,
        root,
        config_dir: Path | None = None,
        auto_connect: bool = True,
        enable_tray: bool = True,
    ):
        self.root = root
        root.withdraw()
        root.title('Pixel Cat Status Tray')
        set_window_icon(root)
        root.configure(bg=self.BG)

        self.store = ConfigStore(config_dir=config_dir)
        self.config = self.store.load()
        self.statuses: list[dict] = self.config['statuses']
        self.active_status_id: str = self.config['active_status_id']

        active_entry = self.current_status_entry()
        self.engine = Engine(
            active_entry,
            self.store.resolve_image_path,
            stabilize_background=self.config.get('stable_background', True),
        )

        self.worker: ScreenWorker | None = None
        self.usb_notifications: queue.Queue = queue.Queue()
        self.last_image_key = None
        self._last_sent_image_key = None
        self._initial_sent = False
        self._connected_port: str | None = None

        self.theme_dir = self.store.config_dir / 'themes'
        self.skins, self.bad_skins = themes.load(self.theme_dir)
        self.settings_open = False
        self.anchor = None
        self._set_theme()
        self.buttons = []

        self.device_message = tk.StringVar(value='尚未連線')
        self.usb_text = tk.StringVar(value='USB 未連線')
        self.notice_text = tk.StringVar(value=self.store.last_warning or '')

        self._tick_after_id = None
        self._connect_after_id = None
        self._notice_after_id = None
        self.manager_dialog: StatusManagerDialog | None = None

        self._build_ui()
        self.rebuild_status_buttons()
        self._fit_window_geometry()

        self.tray = None
        self.tray_commands: queue.Queue = queue.Queue()
        self.is_exiting = False
        self.tray_available = False
        if enable_tray:
            self.start_tray()
        if self.tray_available:
            root.overrideredirect(True)
            root.attributes('-topmost', True)
            root.configure(highlightthickness=1, highlightbackground=self.BORDER)
            root.bind('<FocusOut>', self._focus_out)
        else:
            root.deiconify()
            self.set_notice('系統匣暫時無法使用，已開啟控制視窗。')

        root.protocol('WM_DELETE_WINDOW', self.on_window_close)
        self._tray_after_id = self.root.after(50, self._poll_tray)
        self._tick_after_id = self.root.after(40, self.tick)
        if auto_connect:
            self._connect_after_id = self.root.after(550, self.connect)

    @property
    def state(self) -> str:
        """Backward-compatible active status name property."""
        return self.current_status_entry()['name']

    def current_status_entry(self) -> dict:
        for item in self.statuses:
            if item['id'] == self.active_status_id:
                return item
        if self.statuses:
            self.active_status_id = self.statuses[0]['id']
            return self.statuses[0]
        return {'id': 'default', 'name': '工作中', 'display_text': '工作中', 'image_file': '工作中.png'}

    def _set_theme(self):
        if self.config.get('theme') not in self.skins:
            self.config['theme'] = 'soft' if 'soft' in self.skins else 'classic'
        ui.set_theme(self.skins[self.config['theme']])
        self.BG, self.BORDER, self.ACCENT, self.MUTED = ui.BG, ui.BORDER, ui.AQUA, ui.MUTED
        self.root.configure(bg=ui.BG, highlightbackground=ui.BORDER)
        ui.setup(self.root)

    def _toggle_settings(self):
        self.settings_open = not self.settings_open
        if self.settings_open:
            self.settings_row.pack(fill='x', before=self.summary, pady=(0, 4))
        else:
            self.settings_row.pack_forget()
        self.settings_btn.set_state('active', self.settings_open)
        self.rebuild_status_buttons()
        self._resize_panel()

    def _resize_panel(self):
        self._fit_window_geometry()
        if self.tray_available and self.root.winfo_viewable():
            show_popup(self.root, self.anchor or cursor_position(), self.popup_size)

    def _choose(self, key, value, force=False):
        if not force and self.config.get(key) == value:
            return
        updated = {**self.config, key: value}
        try:
            self.store.save(updated)
        except Exception as exc:
            self.set_notice(f'儲存設定失敗：{exc}')
            return
        self.config = updated
        if key == 'theme':
            self.device_message.trace_remove('write', self.device_trace)
            self.notice_text.trace_remove('write', self.notice_trace)
            self.footer.destroy()
            self.content.destroy()
            self._set_theme()
            self._build_ui()
            ui.chrome(self.root)
            ui.fade(self.root, 0.985)
        else:
            for (field, option), btn in self.choices.items():
                if field == key:
                    btn.set_state('active', option == value)
        self.rebuild_status_buttons()
        self._resize_panel()

    def _open_themes(self):
        try:
            self.theme_dir.mkdir(exist_ok=True)
            os.startfile(self.theme_dir)
        except OSError as exc:
            self.set_notice(str(exc))

    def _reload_themes(self):
        self.skins, self.bad_skins = themes.load(self.theme_dir)
        key = self.config['theme']
        self._choose('theme', key if key in self.skins else 'classic', force=True)
        if self.bad_skins:
            self.set_notice('無法載入：' + '、'.join(self.bad_skins)[:48])
        else:
            self.set_notice(f'已載入 {len(self.skins)} 款造型', 2200)

    def _theme_selected(self, event):
        index = self.theme_box.current()
        if index >= 0:
            key = list(self.skins)[index]
            self.root.after_idle(self._choose, 'theme', key)

    def _settings_controls(self):
        self.settings_row = self._band(self.SETTINGS_HEIGHT - 4)

        def settings_row(title):
            band = tk.Frame(self.settings_row, bg=ui.BG, height=36)
            band.pack(fill='x')
            band.pack_propagate(False)
            caption = tk.Frame(band, bg=ui.BG, width=96)
            caption.pack(side='left', fill='y')
            caption.pack_propagate(False)
            ui.label(caption, title, 13, ui.MUTED, True).pack(side='left', padx=5)
            controls = tk.Frame(band, bg=ui.BG)
            controls.pack(side='left', fill='both', expand=True, padx=(0, 2))
            return controls

        row = settings_row('介面造型')
        style = ttk.Style(self.root)
        picker_style = ui.theme_picker_style(self.root, style)
        style.configure(
            picker_style,
            padding=4,
            background=ui.PANEL,
            arrowcolor=ui.AQUA,
            bordercolor=ui.BORDER,
            lightcolor=ui.BORDER,
            darkcolor=ui.BORDER,
        )
        style.map(
            picker_style,
            background=[('pressed', ui.BORDER), ('active', ui.BORDER), ('readonly', ui.PANEL)],
            fieldbackground=[('readonly', ui.PANEL)],
            selectbackground=[('readonly', ui.PANEL)],
            selectforeground=[('readonly', ui.AQUA)],
            foreground=[('readonly', ui.AQUA)],
        )
        for key, color in [
            ('background', ui.PANEL),
            ('foreground', ui.TEXT),
            ('selectBackground', ui.AQUA),
            ('selectForeground', ui.INK),
        ]:
            self.root.option_add('*TCombobox*Listbox.' + key, color)
        self.theme_box = ttk.Combobox(
            row,
            state='readonly',
            style=picker_style,
            font=(ui.FONT, -14, 'bold'),
            width=9,
            height=min(12, len(self.skins)),
            values=[v['name'] for v in self.skins.values()],
        )
        self.theme_box.set(ui.STYLE['name'])
        self.theme_box.pack(side='left', fill='x', expand=True, padx=(0, 4))
        self.theme_box.bind('<<ComboboxSelected>>', self._theme_selected)
        ui.Button(row, '資料夾', self._open_themes, 66, 36).pack(side='left')
        ui.Button(row, '重載', self._reload_themes, 54, 36).pack(side='left')
        row = settings_row('顯示模式')
        self.choices = {}
        for side, (mode, title) in enumerate((('images', '圖片'), ('compact', '文字'))):
            button = ui.Segment(row, title, lambda m=mode: self._choose('display_mode', m), side)
            button.set_state('active', self.config['display_mode'] == mode)
            self.choices['display_mode', mode] = button

        row = settings_row('開機自動啟動')
        self.startup_choices = {}
        for enabled, title in ((False, '關閉'), (True, '開啟')):
            self.startup_choices[enabled] = ui.Segment(
                row, title, lambda on=enabled: self._set_startup(on), int(enabled)
            )
        self._sync_startup_choices()
        if self.settings_open:
            self.settings_row.pack(fill='x', pady=(0, 4))

    # Shared popup geometry. Skins paint the controls but never size them.
    WIDTH, HEADER, SUMMARY, FOOTER, SETTINGS_HEIGHT = 404, 36, 40, 44, 112
    TOP, GAP = 10, 8

    def _band(self, height):
        band = tk.Frame(self.content, bg=ui.BG, height=height)
        band.pack_propagate(False)
        return band

    def _build_ui(self):
        self.root.resizable(False, False)
        ui.clear_scene(self.root)
        self.content = tk.Frame(self.root, bg=ui.BG)
        self.content.pack(padx=12, pady=(self.TOP, self.GAP), fill='both', expand=True)
        header = self._band(self.HEADER)
        header.pack(fill='x', padx=3)
        blocks = ui.STYLE['ornament'] == 'blocks'
        logo = ui.materials.block_title(ui.BG) if blocks else load_app_icon(26)
        self.logo = ImageTk.PhotoImage(logo, master=self.root)
        ui.label(header, image=self.logo).pack(side='left')
        island = ui.STYLE['ornament'] == 'island'
        if island:
            self.island = ui.Island(header)
        elif not blocks:
            ui.label(
                header,
                'P I X E L   C A T' if ui.STYLE['ornament'] == 'lofi' else 'Pixel Cat',
                14 if ui.STYLE['ornament'] == 'lofi' else 17,
                bold=ui.STYLE['ornament'] != 'lofi',
            ).pack(side='left', padx=7)
        self.settings_btn = ui.Button(header, '設定', self._toggle_settings, 74, 35, icon='\ue713')
        self.settings_btn.pack(side='right', padx=(10, 0))
        self.settings_btn.set_state('active', self.settings_open)
        line = self.summary = self._band(self.SUMMARY)
        host = header
        usb = ui.label(host, textvariable=self.usb_text, size=13, color=ui.MUTED, cursor='hand2')
        usb.pack(side='right')
        self.usb_led = tk.Canvas(
            host, bg=ui.BG, width=17, height=14, highlightthickness=0, cursor='hand2'
        )
        self.usb_dot = self.usb_led.create_oval(1, 3, 9, 11, outline='')
        self.usb_led.pack(side='right')
        if island:
            self.island.pack(side='left', expand=True, fill='x', padx=4)
        self.usb_widgets = (usb, self.usb_led)
        self.usb_bindings = {}
        self.device_trace = self.device_message.trace_add('write', self.refresh_usb_indicator)
        self.refresh_usb_indicator()
        self._settings_controls()
        line.pack(fill='x', padx=5)
        if island:
            self.weekday = ui.label(line, size=11, color=ui.TEXT, bold=True)
            self.weekday.pack(side='left')
            self.clock = ui.label(line, size=12, color=ui.MUTED)
            self.clock.pack(side='right')
        else:
            ui.label(line, '目前狀態', 12, ui.MUTED).pack(side='left', padx=(0, 9))
            self.current_label = ui.label(line, size=17, color=ui.AQUA, bold=True)
            self.current_label.pack(side='left')
            self.clock = ui.label(line, size=13, color=ui.MUTED)
            self.clock.pack(side='right')
        self._update_time(datetime.now())
        self.notice_label = ui.label(
            line, textvariable=self.notice_text, size=13, color=ui.TEXT, wraplength=366
        )
        self.notice_trace = self.notice_text.trace_add('write', self._update_notice_banner)
        self._update_notice_banner()
        self.grid_host = self._band(1)
        self.grid_host.pack(fill='x')
        self.grid_host.grid_propagate(False)
        # Keep app commands separate from the three-column status grid.
        self.footer = row = tk.Frame(
            self.root, name='toolbar', bg=ui.blend(ui.BG, ui.TEXT, 0.075), height=self.FOOTER
        )
        row.pack(side='bottom', fill='x', before=self.content)
        row.pack_propagate(False)
        rule = ui.blend(ui.BG, ui.TEXT, 0.19)
        self.seconds_bar = tk.Canvas(row, height=6, highlightthickness=0, bg=row['bg'])
        self.seconds_bar.pack(fill='x')
        self.seconds_bar.bind('<Configure>', self._build_seconds_bar)
        self.seconds_bar.bind('<Map>', self._build_seconds_bar)
        for index, (title, command, icon) in enumerate(
            (
                ('管理狀態', self.open_manager, '\ue70f'),
                ('連接 USB', self.connect, '\ue88e'),
                ('結束程式', self.close, '\ue7e8'),
            )
        ):
            if index:
                tk.Frame(row, bg=rule, width=1, height=18).pack(side='left')
            button = ui.Button(row, title, command, 1, self.FOOTER - 1, 'toolbar', icon)
            button.pack(side='left', fill='both', expand=True)
        self.exit_btn = button
        self.root.bind('<Escape>', lambda e: self.on_window_close())

    def _build_seconds_bar(self, event):
        bar = event.widget
        if bar.winfo_width() < 60:
            return
        bar.delete('all')
        bar.track = ui.materials.seconds_track(
            bar.winfo_width(), ui.STYLE['ornament'], bar['bg'], ui.AQUA
        )
        bar.frame = bar.create_image(0, 0, anchor='nw')
        self._draw_seconds(datetime.now().second)

    def _draw_seconds(self, second):
        bar = self.seconds_bar
        if not hasattr(bar, 'track'):
            return
        image = ui.materials.seconds_frame(bar.track, second, ui.STYLE['ornament'])
        bar.photo = ImageTk.PhotoImage(image, master=bar)
        bar.itemconfigure(bar.frame, image=bar.photo)

    def _update_time(self, now):
        if (
            hasattr(self, 'seconds_bar')
            and self.seconds_bar.winfo_exists()
            and self.seconds_bar.winfo_viewable()
        ):
            self._draw_seconds(now.second)
        stamp = now.strftime('%m/%d   %H:%M:%S')
        if ui.STYLE['ornament'] == 'island':
            days = ('Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday')
            self.weekday.configure(text=' '.join(days[now.weekday()].upper()))
        self.clock.configure(text=stamp)

    def _sync_startup_choices(self):
        current = is_startup_enabled(APP_NAME)
        for enabled, button in self.startup_choices.items():
            button.set_state('active', enabled == current)

    def _update_notice_banner(self, *_):
        if self.notice_text.get().strip():
            self.notice_label.place(x=0, y=0, relwidth=1, relheight=1)
            self.notice_label.lift()
        else:
            self.notice_label.place_forget()

    def set_notice(self, message: str, duration_ms: int = 5000):
        if self._notice_after_id is not None:
            try:
                self.root.after_cancel(self._notice_after_id)
            except Exception:
                pass
            self._notice_after_id = None
        self.notice_text.set(message)
        if message and duration_ms > 0:
            self._notice_after_id = self.root.after(duration_ms, lambda: self.notice_text.set(''))

    def rebuild_status_buttons(self):
        for child in self.grid_host.winfo_children():
            child.destroy()
        self.buttons.clear()
        count = len(self.statuses)
        rows = (count + 2) // 3
        compact = self.config['display_mode'] == 'compact'
        row_height = 42 if compact else 106
        fixed = 2 + self.TOP + self.HEADER + self.SUMMARY + self.GAP + self.FOOTER
        if self.settings_open:
            fixed += self.SETTINGS_HEIGHT
        available = self.root.winfo_screenheight() - fixed - 96
        n = min(4, rows, max(1, available // row_height))
        self.popup_size = (self.WIDTH, fixed + n * row_height)
        self.grid_host.configure(height=n * row_height)
        host = self.grid_host
        scroll = None
        if rows > n:
            scroll = tk.Canvas(host, bg=self.BG, height=n * row_height, width=1, highlightthickness=0)
            bar = ttk.Scrollbar(host, command=scroll.yview)
            bar.pack(side='right', fill='y')
            scroll.pack(fill='x', expand=True)
            scroll.configure(yscrollcommand=bar.set, yscrollincrement=row_height)
            host = tk.Frame(scroll, bg=self.BG)
            win = scroll.create_window(0, 0, anchor='nw', window=host)
            host.bind('<Configure>', lambda e: scroll.configure(scrollregion=scroll.bbox('all')))
            scroll.bind('<Configure>', lambda e: scroll.itemconfigure(win, width=e.width))
        for i in range(3):
            host.columnconfigure(i, weight=1, uniform='col')
        for i, item in enumerate(self.statuses):
            sid = item['id']

            def choose(key=sid):
                self.select(key)

            if compact:
                btn = ui.Button(host, item['name'], choose, 1, row_height)
            else:
                btn = ui.StatusTile(
                    host, item['name'], choose, self.store.resolve_image_path(item), row_height
                )
            btn.etching = (i + i // 3) % 3
            btn.grid(row=i // 3, column=i % 3, sticky='ew', padx=1)
            if scroll:
                btn.bind('<MouseWheel>', lambda e: scroll.yview_scroll(-1 if e.delta > 0 else 1, 'units'))
                btn.bind('<FocusIn>', lambda e, r=i // 3: scroll.yview_moveto(r / rows), add='+')
            self.buttons.append((sid, btn))
        self.paint_buttons()

    def _fit_window_geometry(self):
        width, height = self.popup_size
        self.root.geometry(f'{width}x{height}')
        self.root.update_idletasks()
        if ui.STYLE['ornament'] in ('lofi', 'island') and self.root.winfo_viewable():
            ui.paint_scene(self.root, width, height, self.settings_open)

    def refresh_usb_indicator(self, *_):
        message = self.device_message.get()
        connected = False
        if '失敗' in message or '找不到' in message or '不是預期' in message:
            text, color = 'USB 連線異常', '#ff8d88'
        elif '正在連接' in message:
            text, color = 'USB 連接中…', '#f3cf78'
        elif '已連線' in message:
            connected = True
            port_label = self._connected_port or 'COM'
            text, color = f'USB 已連線 · {port_label}', self.ACCENT
        else:
            text, color = 'USB 未連線', self.MUTED
        for widget in self.usb_widgets:
            if connected and widget in self.usb_bindings:
                widget.unbind('<Button-1>', self.usb_bindings.pop(widget))
            elif not connected and widget not in self.usb_bindings:
                self.usb_bindings[widget] = widget.bind('<Button-1>', self.show_usb_details)
            widget.configure(cursor='' if connected else 'hand2')
        self.usb_text.set(text)
        self.usb_led.itemconfigure(self.usb_dot, fill=color)

    def show_usb_details(self, _event=None):
        details = [f'USB 狀態：{self.device_message.get()}']
        details.append(f'目前狀態：{self.state}')
        if self.engine.last_error:
            details.append(f'圖片警告：{self.engine.last_error}')
        details.append(f'設定檔位置：{self.store.prefs_path}')
        messagebox.showinfo('Pixel Cat Status', '\n'.join(details), parent=self.root)

    def paint_buttons(self):
        for sid, btn in self.buttons:
            btn.set_state('active', sid == self.active_status_id)
        font = ui.Font(self.root, family=ui.FONT, size=-17, weight='bold')
        if ui.STYLE['ornament'] == 'island':
            self.island.show(self.state)
        else:
            self.current_label.configure(text=ui.fit_label(self.current_label, self.state, 190, font))

    def select(self, status_id_or_name: str):
        target = next(
            (s for s in self.statuses if s['id'] == status_id_or_name or s['name'] == status_id_or_name),
            None,
        )
        if not target:
            return
        self.active_status_id = target['id']
        self.config['active_status_id'] = self.active_status_id
        self.config['status'] = target['name']
        self.engine.change(target)
        self.last_image_key = None
        self.paint_buttons()
        self.save_prefs()
        self._refresh_tray_title()

    def save_prefs(self):
        try:
            self.store.save(self.config)
        except Exception as exc:
            self.set_notice(f'儲存設定失敗：{exc}')

    def open_manager(self):
        if self.manager_dialog and self.manager_dialog.winfo_exists():
            self.manager_dialog.lift()
            self.manager_dialog.focus_force()
            return
        if self.tray_available:
            self.root.withdraw()
        self.manager_dialog = StatusManagerDialog(
            self.root,
            self.store,
            self.config,
            on_apply=self.apply_updated_config,
            icon_setter=set_window_icon,
        )
        self.manager_dialog.lift()
        self.manager_dialog.focus_force()

    def apply_updated_config(self, new_config: dict):
        self.config = new_config
        self.statuses = self.config['statuses']
        self.active_status_id = self.config['active_status_id']
        active_entry = self.current_status_entry()
        self.engine.stabilize_background = self.config.get('stable_background', True)
        self.engine.close()
        self.engine.change(active_entry)
        self.last_image_key = None
        self._last_sent_image_key = None
        self.rebuild_status_buttons()
        self._fit_window_geometry()
        self._refresh_tray_title()
        self.set_notice('已套用最新狀態與圖片設定', duration_ms=3500)

    def connect(self):
        if self.worker and self.worker.is_alive():
            return
        port = self.config.get('com_port', 'AUTO') or 'AUTO'
        self._connected_port = None
        self.device_message.set(f'正在連接 {port}…')
        self.worker = ScreenWorker(self.usb_notifications, port)
        self.worker.start()
        self._last_sent_image_key = None
        self._initial_sent = False

    def _tray_title(self):
        # NOTIFYICONDATAW.szTip holds 128 UTF-16 units including the terminator.
        tip = f'Pixel Cat Status Tray · {self.state}'
        return tip.encode('utf-16-le')[:254].decode('utf-16-le', errors='ignore')

    def _refresh_tray_title(self):
        if self.tray and self.tray_available:
            self.tray.title = self._tray_title()

    def start_tray(self):
        try:
            import pystray

            try:
                icon_img = load_app_icon(64)
            except Exception:
                icon_img = Image.new('RGB', (64, 64), '#233b44')
                icon_d = ImageDraw.Draw(icon_img)
                icon_d.polygon(
                    [
                        (11, 26),
                        (13, 9),
                        (26, 19),
                        (38, 19),
                        (51, 9),
                        (53, 26),
                        (52, 48),
                        (40, 55),
                        (23, 55),
                        (11, 46),
                    ],
                    fill='#e7a45e',
                )
                icon_d.ellipse((23, 32, 29, 38), fill='#273447')
                icon_d.ellipse((39, 32, 45, 38), fill='#273447')
                icon_d.polygon([(32, 41), (29, 44), (35, 44)], fill='#c26f73')
            from pystray._util import win32

            commands = self.tray_commands

            class StatusIcon(pystray.Icon):
                # pystray normally opens its menu on right-click. Dispatch
                # directly to Tk instead, without touching Tk on this thread.
                def _on_notify(icon, wparam, lparam):
                    if lparam == win32.WM_RBUTTONUP:
                        win32.SetForegroundWindow(icon._hwnd)
                        commands.put(('show', cursor_position()))
                    return 0

            self.tray = StatusIcon('PixelCatStatusTray', icon_img, self._tray_title())
            self.tray.run_detached(setup=self._setup_status_icon)
            self.tray_available = True
            self.root.after(4000, self._check_tray)
        except Exception as exc:
            print('System tray unavailable:', exc)
            self.tray_available = False

    def _setup_status_icon(self, icon):
        try:
            icon.visible = True
        except Exception:
            self.tray_commands.put(('tray_error', None))

    def _check_tray(self):
        if not self.is_exiting and self.tray_available and not self.tray.visible:
            self.tray_available = False
            self.root.overrideredirect(False)
            self.root.attributes('-topmost', False)
            self.root.deiconify()
            self.set_notice('系統匣無法使用，請從此視窗操作。')

    def _set_startup(self, enabled):
        if self.startup_choices[enabled].active:
            return
        ok, msg = set_startup(enabled, APP_NAME)
        self._sync_startup_choices()
        if not ok:
            self.set_notice(msg)

    def _focus_out(self, event):
        # A focus transfer between child buttons must not dismiss the popup.
        if event.widget is self.root and self.tray_available:
            self.root.after_idle(self._dismiss_if_inactive)

    def _dismiss_if_inactive(self):
        if self.is_exiting or not self.root.winfo_viewable():
            return
        # The native ttk dropdown has a Tcl-only window and holds its own grab.
        if self.root.tk.call('winfo', 'ismapped', self.theme_box._w) and self.theme_box.instate(
            ['pressed']
        ):
            return
        if not self.root.tk.call('focus', '-displayof', self.root._w):
            self.root.withdraw()

    def show_window(self, point=None):
        if self.manager_dialog and self.manager_dialog.winfo_exists():
            self.manager_dialog.deiconify()
            self.manager_dialog.lift()
            self.manager_dialog.focus_force()
            return
        self._sync_startup_choices()
        self._fit_window_geometry()
        ui.chrome(self.root)
        ui.fade(self.root, 0.985)
        self.anchor = point or cursor_position()
        show_popup(self.root, self.anchor, self.popup_size)
        if ui.STYLE['ornament'] in ('lofi', 'island'):
            ui.paint_scene(self.root, *self.popup_size, self.settings_open)
            # Windows can finish moving the popup after the first layout pass.
            self.root.after(50, self._refresh_sky)

    def _refresh_sky(self):
        if self.root.winfo_viewable() and ui.STYLE['ornament'] in ('lofi', 'island'):
            ui.paint_scene(self.root, *self.popup_size, self.settings_open)

    def on_window_close(self):
        if self.tray_available:
            self.root.withdraw()
        else:
            self.close()

    def _poll_tray(self):
        if self.is_exiting:
            return
        # Some focus changes skip Tk FocusOut on an override-redirect window.
        if self.tray_available and self.root.winfo_viewable():
            self._dismiss_if_inactive()
        try:
            while True:
                cmd, arg = self.tray_commands.get_nowait()
                if cmd == 'show':
                    self.show_window(arg)
                elif cmd == 'tray_error':
                    self._check_tray()
        except queue.Empty:
            pass

        self._tray_after_id = self.root.after(50, self._poll_tray)

    def tick(self):
        if self._tick_after_id is not None:
            try:
                self.root.after_cancel(self._tick_after_id)
            except Exception:
                pass
            self._tick_after_id = None
        if self.is_exiting:
            return
        try:
            while True:
                kind, msg, port = self.usb_notifications.get_nowait()
                if kind == 'connected':
                    self._connected_port = port
                elif kind == 'error':
                    self._connected_port = None
                self.device_message.set(msg)
        except queue.Empty:
            pass

        background = self.engine.render()
        active_entry = self.current_status_entry()
        display_text = active_entry.get('display_text') or active_entry.get('name', '')

        now = datetime.now()
        clock_key = now.strftime(CLOCK_FORMAT)
        if getattr(self, '_last_clock', None) != clock_key:
            self._update_time(now)
            self._last_clock = clock_key
        render_key = (active_entry['id'], display_text, active_entry.get('image_file'))
        image_key = (render_key, self.engine._cache_key, clock_key)
        if image_key != self.last_image_key:
            self.last_image_key = image_key

        if self.worker and self.worker.is_alive():
            if image_key != self._last_sent_image_key or (
                self.worker.needs_full_frame and not self._initial_sent
            ):
                self.worker.send(
                    render_usb_display(background, display_text, now),
                    render_key,
                    clock_key,
                    len(self.engine._frames) > 1,
                )
                self._last_sent_image_key = image_key
                self._initial_sent = True

        interval = 40 if len(self.engine._frames) > 1 else 200
        self._tick_after_id = self.root.after(interval, self.tick)

    def close(self):
        if self.is_exiting:
            return
        self.is_exiting = True
        for after_id in (
            self._tray_after_id,
            self._tick_after_id,
            self._connect_after_id,
            self._notice_after_id,
        ):
            if after_id is not None:
                try:
                    self.root.after_cancel(after_id)
                except Exception:
                    pass
        self._tick_after_id = self._connect_after_id = self._notice_after_id = None

        if self.manager_dialog and self.manager_dialog.winfo_exists():
            try:
                self.manager_dialog._clear_preview_resources()
                self.manager_dialog.destroy()
            except Exception:
                pass

        if self.worker:
            self.worker.stop()
            try:
                self.worker.join(timeout=0.8)
            except Exception:
                pass
            self.worker = None

        self.engine.close()

        if self.tray:
            try:
                self.tray.stop()
            except Exception:
                pass
            self.tray = None

        try:
            self.root.destroy()
        except Exception:
            pass


def main():
    if sys.argv[1:] == ['--check-images']:
        # Validate portable assets without starting the GUI or connecting to USB.
        try:
            ConfigStore()._config_from_images()
        except (OSError, ValueError):
            sys.exit(1)
        sys.exit(0)
    enable_dpi_awareness()
    set_windows_app_id('PixelCatStatus.Tray')
    mutex_handle = None
    if os.environ.get('PIXELCAT_MULTI_INSTANCE') != '1':
        mutex_handle = acquire_single_instance()
        if mutex_handle is None:
            root = tk.Tk()
            root.withdraw()
            set_window_icon(root)
            messagebox.showinfo(
                'Pixel Cat Status', 'PixelCatStatus 已在執行中，請從右下角系統匣圖示開啟控制視窗。'
            )
            root.destroy()
            return
    try:
        root = tk.Tk()
        try:
            App(root)
        except (OSError, ValueError) as exc:
            root.withdraw()
            messagebox.showerror('啟動失敗', str(exc), parent=root)
            root.destroy()
            return
        root.mainloop()
    finally:
        release_single_instance(mutex_handle)


if __name__ == '__main__':
    main()
