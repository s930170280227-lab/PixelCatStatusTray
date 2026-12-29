"""Windows GUI regression suite. Run with python -B test_tray.py from Source."""

import tempfile
import shutil
import json
import time
import traceback
import tkinter as tk
from pathlib import Path
from unittest.mock import patch
from PIL import Image
from pystray._util import win32

import app
import popup
from dirty_rects import changed_rectangles


def run(capture=None):
    app.enable_dpi_awareness()
    root = tk.Tk()
    errors = []

    def error(*args):
        traceback.print_exception(*args)
        errors.append(args)

    root.report_callback_exception = error

    def pump(seconds=0.23):
        until = time.monotonic() + seconds
        while time.monotonic() < until:
            root.update()
            time.sleep(0.01)
        assert not errors

    with tempfile.TemporaryDirectory() as d, patch(
        'tkinter.messagebox.askyesno', return_value=True
    ), patch('tkinter.messagebox.showerror', side_effect=AssertionError), patch(
        'tkinter.messagebox.showwarning', side_effect=AssertionError
    ):
        d = Path(d)
        shutil.copytree(Path(__file__).parent / 'status_images', d / 'status_images')
        c = app.App(root, d, auto_connect=False)
        try:
            pump(0.5)
            assert c.worker is None and c.tray.visible and root.state() == 'withdrawn'

            def click(code):
                win32.PostMessage(c.tray._hwnd, win32.WM_NOTIFY, 0, code)
                pump()

            click(win32.WM_LBUTTONUP)
            assert root.state() == 'withdrawn'
            click(win32.WM_RBUTTONUP)
            assert root.winfo_viewable()
            if capture:
                capture(root, 'panel')
            shutil.copytree(Path(__file__).parent / 'themes', d / 'themes')
            c.settings_btn.invoke()
            pump()
            assert c.settings_open
            import themes

            for key in ('classic',):
                file = d / 'themes' / (key + '.json')
                original = file.read_bytes()
                file.write_text(json.dumps({'base': key, 'name': 'Test', 'accent': '#AABBCC'}))
                assert themes.load(d / 'themes')[0][key]['accent'] == '#AABBCC'
                file.write_text('{}')
                assert themes.load(d / 'themes')[0][key] == themes.BUILTINS[key]
                file.write_bytes(original)
            (d / 'themes' / 'broken.json').write_text('{"name":"bad","background":"bad"}')
            c._reload_themes()
            pump()
            assert 'minecraft' in c.skins and 'broken.json' in c.bad_skins
            c.set_notice('')
            pump()
            box = c.theme_box
            box.focus_force()
            box.event_generate('<Button-1>', x=10, y=10)
            pump()
            assert box.instate(['pressed']) and root.winfo_viewable()
            if capture:
                capture(root, 'dropdown')
            menu = root.tk.call('ttk::combobox::PopdownWindow', str(box))
            lb = str(menu) + '.f.l'
            x, y, w, h = root.tk.call(lb, 'bbox', list(c.skins).index('minecraft'))
            for event in ('<Motion>', '<ButtonPress-1>', '<ButtonRelease-1>'):
                root.tk.call('event', 'generate', lb, event, '-x', x + 3, '-y', y + 3)
            pump()
            assert c.config['theme'] == 'minecraft' and root.winfo_viewable(), c.config['theme']
            assert app.ConfigStore(d).load()['theme'] == 'minecraft'
            print('PASS native dropdown, JSON theme, invalid file handling')
            if capture:
                capture(root, 'settings')
            assert c.skins['samsung_dark']['ornament'] == 'oneui_dark'
            assert 'glass' not in c.skins and {'soft', 'island'} <= c.skins.keys() and 'lofi' not in c.skins
            sizes = {}
            for theme, mode in [(t, m) for t in c.skins for m in ('compact', 'images')]:
                c.theme_box.current(list(c.skins).index(theme))
                c.theme_box.event_generate('<<ComboboxSelected>>')
                pump()
                c.choices['display_mode', mode].invoke()
                pump()
                assert c.root.winfo_viewable() and c.settings_open
                assert c.seconds_bar.winfo_viewable() and c.seconds_bar.winfo_height() == 6
                saved = app.ConfigStore(d).load()
                assert saved['theme'] == theme and saved['display_mode'] == mode
                assert isinstance(c.buttons[0][1], app.ui.StatusTile) == (mode == 'images')
                if theme == 'island':
                    button = c.buttons[1][1]
                    def label_position():
                        items = button.find_all()
                        label = next(item for item in items if button.type(item) == 'text')
                        x, y = button.coords(label)
                        return x, y - button.coords(items[0])[1]

                    origin = label_position()
                    button.event_generate('<ButtonPress-1>', x=12, y=12)
                    pump(0.32)
                    assert button.travel > 0.9 and button.content_offset() >= 2
                    assert label_position() == origin
                    button.event_generate('<ButtonRelease-1>', x=12, y=12)
                    pump(0.42)
                    assert abs(button.travel) < 0.05 and button.selection > 0.95
                    assert label_position() == origin
                    button.event_generate('<Leave>')
                    button.event_generate('<FocusOut>')
                    pump(0.3)
                    assert button.content_offset() == 0 and label_position() == origin
                c.buttons[0][1].invoke()
                pump()
                for opened in (False, True):
                    c.settings_btn.invoke()
                    pump(0.09)
                    assert c.settings_open == opened
                    assert c.exit_btn.winfo_viewable()
                    size = (root.winfo_width(), root.winfo_height())
                    assert size == c.popup_size == sizes.setdefault((mode, opened), size)
                    assert c.buttons[0][1].winfo_width() > 90
                    if not opened and capture:
                        capture(root, theme + '_' + mode + '_home')
                if theme == 'samsung_dark':
                    assert root.attributes('-alpha') == 1.0
                    assert str(c.theme_box.cget('style')) == 'Frost.TCombobox'
                    box = c.theme_box
                    box.focus_force()
                    box.event_generate('<Button-1>', x=box.winfo_width() - 18, y=15)
                    pump()
                    assert box.instate(['pressed'])
                    root.tk.call('ttk::combobox::Unpost', box._w)
                    root.focus_force()
                    pump()
                assert c.exit_btn.winfo_viewable() and c.exit_btn.command == c.close
                if capture and theme in ('nvidia', 'amd', 'samsung', 'samsung_dark', 'wilds'):
                    capture(root, theme + '_' + mode)
                if capture and theme == 'classic' and mode == 'compact':
                    capture(root, 'classic')
            c.settings_btn.invoke()
            pump()
            assert not c.settings_open
            print('PASS fixed sizes and settings persistence', len(c.skins), sizes)
            for sid, btn in c.buttons[:4]:
                btn.focus_force()
                btn.event_generate('<Enter>')
                btn.event_generate('<ButtonPress-1>', x=14, y=12)
                pump(0.04)
                btn.event_generate('<ButtonRelease-1>', x=14, y=12)
                btn.event_generate('<Leave>')
                pump()
                assert root.winfo_viewable() and c.active_status_id == sid and btn.active
                assert sum(b.active for _, b in c.buttons) == 1
                assert c.state in c.tray.title
                assert (
                    json.loads((d / 'settings.json').read_text(encoding='utf8'))['active_status_id']
                    == sid
                )
            print('PASS right/left click, hover, 4 selections, tray tooltip, persistence')
            root.event_generate('<Escape>')
            pump()
            assert not root.winfo_viewable()
            c.show_window((800, 750))
            pump()
            other = tk.Tk()
            other.update()
            other.focus_force()
            pump()
            assert not root.winfo_viewable()
            other.destroy()
            for x, y in [(-5, 0), (-1900, 1000)]:
                a, b = popup.placement((x, y), c.popup_size, (-1920, 0, 0, 1040))
                assert -1920 <= a <= -c.popup_size[0] and 0 <= b <= 1040 - c.popup_size[1]
            for msg in ('正在連接 AUTO', 'COM5 已連線', 'USB 連線失敗'):
                c.device_message.set(msg)
                assert c.usb_text.get() != 'USB 未連線'
            print('PASS Escape, focus dismissal, alternate monitor bounds, USB notifications')
            c._choose('theme', 'samsung_dark')
            settings = d / 'settings.json'
            saved = settings.read_bytes()
            c.show_window((800, 750))
            pump()
            c.open_manager()
            m = c.manager_dialog
            pump()
            assert m.winfo_viewable() and not root.winfo_viewable()
            m.listbox.selection_set('2')
            pump()
            assert m._selected_index == 2
            if capture:
                capture(m, 'editor')
            m.geometry('800x456')
            pump()
            assert m.save_button.winfo_viewable() and m.editor_canvas.yview()[1] < 1
            m._add_status()
            m.var_name.set('TestCancel')
            m._on_cancel()
            pump()
            assert saved == settings.read_bytes()
            print('PASS manager, selection transition, compact layout, cancel')
            c.open_manager()
            m = c.manager_dialog
            pump()
            m._add_status()
            m.var_name.set('TestLoop')
            assert m.var_display.get() == 'TestLoop'
            m.var_sync_display.set(False)
            m._on_sync_toggle()
            m.var_display.set('Hello')
            for ext in ('png', 'jpg'):
                f = d / ('test.' + ext)
                Image.new('RGB', (40, 60), 'teal').save(f)
                m._on_files_dropped([str(f)])
                pump()
                assert len(m._preview_frames) == 1
            f = d / 'loop.gif'
            Image.new('RGB', (60, 40), 'red').save(
                f, save_all=True, append_images=[Image.new('RGB', (60, 40), 'blue')], duration=120, loop=0
            )
            m._on_files_dropped([str(f)])
            pump()
            assert len(m._preview_frames) == 2 and m._preview_after_id
            m.var_overlay_preview.set(False)
            m._refresh_preview_frame_only()
            m._move_status(-1)
            pump()
            assert m._current_item()['name'] == 'TestLoop'
            for _ in range(4):
                m._add_status()
            pump()
            m._delete_status()
            pump()
            assert len(m.working_statuses) == 13
            m.save_button.invoke()
            pump()
            assert len(c.buttons) == 13
            c.show_window((700, 750))
            pump()
            assert root.winfo_viewable()
            tile = next(b for _, b in c.buttons if b.text == 'TestLoop')
            previous = c.active_status_id
            tile.event_generate('<Enter>')
            pump(0.16)
            assert c.active_status_id == previous
            if app.ui.ANIMATE:
                assert tile.gif and tile.frame_job
            tile.event_generate('<Leave>')
            pump()
            assert tile.gif is None and tile.frame_job is None
            tile.invoke()
            pump()
            assert c.current_status_entry()['display_text'] == 'Hello'
            assert len(c.engine._frames) == 2
            assert (d / 'status_images' / 'TestLoop.gif').is_file()
            print(
                'PASS PNG/JPG/GIF drop handlers, preview, add, rename, reorder, delete, save, scrolling, GIF engine'
            )
            if not c.settings_open:
                c.settings_btn.invoke()
            with patch('app.set_startup', return_value=(True, 'test')) as save_startup, patch(
                'app.is_startup_enabled', return_value=False
            ) as current:
                c._sync_startup_choices()
                c.startup_choices[False].invoke()
                save_startup.assert_not_called()
                current.return_value = True
                c.startup_choices[True].invoke()
                c.startup_choices[True].invoke()
                save_startup.assert_called_once_with(True, 'PixelCatStatus')
                pump()
                assert c.startup_choices[True].active and not c.startup_choices[False].active
                assert c.settings_open and root.winfo_viewable()
            assert c.worker is None
            assert not errors
        finally:
            c.close()
        frame = Image.new('RGB', (480, 320), 'black')
        assert not changed_rectangles(frame, frame)
        changed = frame.copy()
        changed.putpixel((21, 25), (255, 255, 255))
        assert changed_rectangles(frame, changed)
        assert app.ConfigStore(d).load()['active_status_id'] == c.active_status_id
        print('PASS startup mock, LCD dirty regions, reload')


if __name__ == '__main__':
    run()
