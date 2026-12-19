"""GUI dialog for managing statuses, images, animations and ordering."""

import copy
import ui
from tkinter import ttk
import tempfile
from datetime import datetime
from pathlib import Path
import tkinter as tk
from tkinter import filedialog, messagebox
from PIL import Image, ImageTk

from config_store import (
    IMAGE_EXTENSIONS,
    ConfigStore,
)
from image_processor import (
    H,
    W,
    load_fitted_frames,
    make_error_image,
    render_usb_display,
)
from win_utils import enable_file_drop


class StatusManagerDialog(tk.Toplevel):
    BG, PANEL, TEXT, ACCENT, MUTED = ui.BG, ui.PANEL, ui.TEXT, ui.AQUA, ui.MUTED
    PREVIEW_W, PREVIEW_H = 432, 288

    def __init__(self, parent, store: ConfigStore, current_config: dict, on_apply, icon_setter=None):
        super().__init__(parent)
        # A transient of a withdrawn popup would remain hidden on Windows.
        if parent.winfo_viewable():
            self.transient(parent)
        self.grab_set()
        self.title('管理自訂狀態與圖片')
        self.configure(bg=ui.BG)
        self.resizable(True, True)
        if icon_setter:
            icon_setter(self)

        self.store = store
        self._edit_temp = tempfile.TemporaryDirectory(prefix="pixelcat-edit-")
        self._edit_dir = Path(self._edit_temp.name)
        self.original_config = copy.deepcopy(current_config)
        self.working_statuses = copy.deepcopy(current_config.get('statuses', []))
        self.active_status_id = current_config.get('active_status_id')
        self.on_apply = on_apply

        self._selected_index = 0
        self._loading_fields = False
        self._syncing_text = True
        self._preview_frames: list[Image.Image] = []
        self._preview_durations: list[int] = []
        self._preview_photo: ImageTk.PhotoImage | None = None
        self._preview_index = 0
        self._preview_after_id = None
        self._preview_meta_text = ''
        self._dirty = False

        self.var_name = tk.StringVar()
        self.var_display = tk.StringVar()
        self.var_sync_display = tk.BooleanVar(value=True)
        self.var_overlay_preview = tk.BooleanVar(value=True)
        self.var_meta = tk.StringVar(value='')
        self.var_dirty = tk.StringVar(value='選取左側狀態即可編輯')

        self._build_ui()
        self._bind_vars()
        self._select_initial_status()

        self.update_idletasks()
        self.geometry(f'{min(908,self.winfo_screenwidth()-36)}x{min(728,self.winfo_screenheight()-84)}')
        self.minsize(798, 430)
        ui.chrome(self)
        ui.fade(self, 0.995)

        # Register native Windows drag-and-drop on dialog and preview canvas.
        enable_file_drop(self, self._on_files_dropped)
        enable_file_drop(self.preview_canvas, self._on_files_dropped)

        self.protocol('WM_DELETE_WINDOW', self._on_cancel)
        self.bind('<Escape>', lambda _e: self._on_cancel())
        self.bind('<Destroy>', self._on_destroy)

    def _build_ui(self):
        header = tk.Frame(self, bg=ui.BG)
        header.pack(fill='x', padx=24, pady=(18, 13))
        ui.label(header, '管理狀態', 23, bold=True).pack(side='left')
        ui.label(
            header,
            'PIXEL CAT   /   ' + ui.STYLE['name'],
            12,
            ui.LILAC,
            True,
        ).pack(side='right')

        footer = tk.Frame(self, bg=ui.BG)
        footer.pack(side='bottom', fill='x', padx=20, pady=(8, 14))
        self.save_button = ui.Button(footer, '儲存並套用', self._on_save, 156, 50, 'primary', '\ue73e')
        self.save_button.pack(side='right')
        ui.Button(footer, '取消', self._on_cancel, 92, 50).pack(side='right', padx=8)
        ui.label(footer, textvariable=self.var_dirty, size=13, color=ui.MUTED).pack(side='left', padx=5)
        body = tk.Frame(self, bg=ui.BG)
        body.pack(fill='both', expand=True, padx=16)
        body.columnconfigure(0, minsize=260)
        body.columnconfigure(1, weight=1)
        body.rowconfigure(0, weight=1)
        library = ui.Card(body)
        library.grid(row=0, column=0, sticky='nsew', padx=(0, 9))
        left = library.body
        hdr = tk.Frame(left, bg=ui.PANEL)
        hdr.pack(fill='x', pady=(4, 10), padx=4)
        ui.label(hdr, '狀態清單', 16, bold=True).pack(side='left')
        self.total = ui.label(hdr, size=13, color=ui.AQUA)
        self.total.pack(side='right')
        for pair in (
            (
                ('新增', self._add_status, 'primary', '\ue710'),
                ('刪除', self._delete_status, 'danger', '\ue74d'),
            ),
            (
                ('上移', lambda: self._move_status(-1), 'normal', '\ue74a'),
                ('下移', lambda: self._move_status(1), 'normal', '\ue74b'),
            ),
        ):
            row = tk.Frame(left, bg=ui.PANEL)
            row.pack(fill='x', side='bottom')
            for title, call, kind, icon in pair:
                ui.Button(row, title, call, 100, 43, kind, icon).pack(side='left', fill='x', expand=True)
        self.listbox = ttk.Treeview(left, show='tree', selectmode='browse', height=4)
        self.listbox.column('#0', width=140, minwidth=70)
        sb = ttk.Scrollbar(left, command=self.listbox.yview)
        self.listbox.configure(yscrollcommand=sb.set)
        sb.pack(side='right', fill='y', pady=(0, 9))
        self.listbox.pack(side='left', fill='both', expand=True, pady=(0, 9))
        self.listbox.bind('<<TreeviewSelect>>', self._on_list_select)
        self.thumbnails = {}

        detail = ui.Card(body)
        detail.grid(row=0, column=1, sticky='nsew')
        canvas = self.editor_canvas = tk.Canvas(
            detail.body, width=1, height=1, bg=ui.PANEL, bd=0, highlightthickness=0
        )
        bar = ttk.Scrollbar(detail.body, command=canvas.yview)

        def update_bar(a, b):
            bar.set(a, b)
            if float(b) - float(a) < 0.999:
                if not bar.winfo_manager():
                    bar.pack(side='right', fill='y', before=canvas)
            else:
                bar.pack_forget()

        canvas.pack(fill='both', expand=True)
        canvas.configure(yscrollcommand=update_bar)
        editor = tk.Frame(canvas, bg=ui.PANEL, padx=6)
        cid = canvas.create_window(0, 0, window=editor, anchor='nw')
        editor.bind('<Configure>', lambda e: canvas.configure(scrollregion=canvas.bbox('all')))
        canvas.bind('<Configure>', lambda e: canvas.itemconfigure(cid, width=e.width))
        form = tk.Frame(editor, bg=ui.PANEL)
        form.pack(fill='x', pady=(4, 16))
        for i, (title, var) in enumerate(
            [('狀態名稱', self.var_name), ('螢幕顯示文字', self.var_display)]
        ):
            form.columnconfigure(i, weight=1, uniform='form')
            cell = tk.Frame(form, bg=ui.PANEL)
            cell.grid(row=0, column=i, sticky='ew', padx=(0, 7) if not i else (7, 0))
            head = tk.Frame(cell, bg=ui.PANEL, height=27)
            head.pack(fill='x', pady=(0, 6))
            head.pack_propagate(False)
            ui.label(head, title, 14, bold=True).pack(side='left')
            if i:
                ttk.Checkbutton(
                    head, text='同步名稱', variable=self.var_sync_display, command=self._on_sync_toggle
                ).pack(side='right')
            field = tk.Frame(
                cell, bg=ui.BG, padx=10, pady=8, highlightthickness=1, highlightbackground=ui.BORDER
            )
            field.pack(fill='x')
            entry = tk.Entry(
                field,
                textvariable=var,
                bg=ui.BG,
                fg=ui.TEXT,
                insertbackground=ui.AQUA,
                width=10,
                disabledbackground=ui.BG,
                disabledforeground=ui.MUTED,
                relief='flat',
                bd=0,
                selectbackground='#365871',
                font=(ui.FONT, -15),
            )
            entry.pack(fill='x')
            if ui.STYLE['ornament'] in ('frosted', 'oneui_dark'):
                entry.configure(selectbackground=ui.AQUA, selectforeground=ui.INK)
            entry.bind('<FocusIn>', lambda e, f=field: f.configure(highlightbackground=ui.AQUA))
            entry.bind('<FocusOut>', lambda e, f=field: f.configure(highlightbackground=ui.BORDER))
            if i:
                self.entry_display = entry
            else:
                self.entry_name = entry
        tk.Frame(editor, bg=ui.BORDER, height=1).pack(fill='x')
        line = tk.Frame(editor, bg=ui.PANEL)
        line.pack(fill='x', pady=(14, 12))
        ui.label(line, '即時預覽', 16, bold=True).pack(side='left')
        ttk.Checkbutton(
            line,
            text='疊加標籤與時鐘',
            variable=self.var_overlay_preview,
            command=self._refresh_preview_frame_only,
        ).pack(side='right')
        wrap = tk.Frame(editor, bg=ui.BG, padx=5, pady=5)
        wrap.pack()
        self.preview_canvas = tk.Canvas(
            wrap, width=self.PREVIEW_W, height=self.PREVIEW_H, bg=ui.BG, bd=0, highlightthickness=0
        )
        self.preview_canvas.pack()
        ui.label(editor, textvariable=self.var_meta, size=13, color=ui.MUTED, wraplength=425).pack(
            pady=(8, 10)
        )
        actions = tk.Frame(editor, bg=ui.PANEL)
        actions.pack(fill='x', pady=(0, 4))
        ui.Button(actions, '選擇圖片或動畫', self._browse_image, 180, 48, icon='\ue8b9').pack(side='left')
        ui.label(actions, '可拖入 PNG、JPG 或 GIF', 13, ui.MUTED).pack(side='right', padx=6)

        def wheel(event):
            if canvas.yview() != (0.0, 1.0):
                canvas.yview_scroll(-3 if event.delta > 0 else 3, 'units')

        def bind_all_children(widget):
            widget.bind('<MouseWheel>', wheel, add='+')
            for child in widget.winfo_children():
                bind_all_children(child)

        bind_all_children(canvas)

    def _bind_vars(self):
        self.var_name.trace_add('write', self._on_field_edited)
        self.var_display.trace_add('write', self._on_display_edited)

    def _select_initial_status(self):
        self._refresh_listbox()
        idx = 0
        for i, item in enumerate(self.working_statuses):
            if item['id'] == self.active_status_id:
                idx = i
                break
        self._select_index(idx)

    def _refresh_listbox(self):
        self.listbox.delete(*self.listbox.get_children())
        self.thumbnails.clear()
        self.total.configure(text=f'{len(self.working_statuses)} 個')
        for idx in range(len(self.working_statuses)):
            self.listbox.insert('', 'end', iid=str(idx))
            self._update_row(idx)

    def _update_row(self, idx):
        item = self.working_statuses[idx]
        path = self.store.resolve_image_path(item)
        name = item['name'] if path.is_file() else item['name'] + ' [缺圖]'
        cached = self.thumbnails.get(idx)
        if not cached or cached[0] != path:
            art = ui.photo(path, (36, 28))
            art.putalpha(ui.mask(36, 28, 6))
            self.thumbnails[idx] = (path, ImageTk.PhotoImage(art, master=self))
        self.listbox.item(str(idx), text='   ' + name, image=self.thumbnails[idx][1])

    def _select_index(self, idx: int):
        if not self.working_statuses:
            return
        idx = max(0, min(idx, len(self.working_statuses) - 1))
        self._selected_index = idx
        self.listbox.selection_set(str(idx))
        self.listbox.focus(str(idx))
        self.listbox.see(str(idx))
        self._load_selected_into_fields()

    def _current_item(self) -> dict | None:
        if 0 <= self._selected_index < len(self.working_statuses):
            return self.working_statuses[self._selected_index]
        return None

    def _load_selected_into_fields(self):
        item = self._current_item()
        if not item:
            return
        self._loading_fields = True
        try:
            name = item.get('name', '')
            disp = item.get('display_text', name)
            sync = disp == name
            self.var_name.set(name)
            self.var_sync_display.set(sync)
            self.var_display.set(disp)
            self.entry_display.configure(state='disabled' if sync else 'normal')
        finally:
            self._loading_fields = False
        self._reload_preview()
        self.editor_canvas.yview_moveto(0)

    def _mark_dirty(self):
        self._dirty = True
        self.var_dirty.set('有未儲存的變更')

    def _on_list_select(self, _event=None):
        sel = self.listbox.selection()
        if not sel:
            return
        idx = int(sel[0])
        if idx != self._selected_index:
            self._selected_index = idx
            self._load_selected_into_fields()

    def _on_sync_toggle(self):
        item = self._current_item()
        if not item:
            return
        sync = self.var_sync_display.get()
        self.entry_display.configure(state='disabled' if sync else 'normal')
        if sync:
            self._loading_fields = True
            self.var_display.set(self.var_name.get())
            self._loading_fields = False
            item['display_text'] = self.var_name.get()
            self._mark_dirty()
            self._refresh_preview_frame_only()

    def _on_field_edited(self, *_):
        if self._loading_fields:
            return
        item = self._current_item()
        if not item:
            return
        name = self.var_name.get()
        item['name'] = name
        if self.var_sync_display.get():
            self._loading_fields = True
            self.var_display.set(name)
            self._loading_fields = False
            item['display_text'] = name
        self._mark_dirty()
        self._refresh_listbox_row(self._selected_index)
        if self.var_overlay_preview.get():
            self._refresh_preview_frame_only()

    def _on_display_edited(self, *_):
        if self._loading_fields:
            return
        item = self._current_item()
        if not item:
            return
        item['display_text'] = self.var_display.get()
        self._mark_dirty()
        if self.var_overlay_preview.get():
            self._refresh_preview_frame_only()

    def _refresh_listbox_row(self, idx: int):
        if not (0 <= idx < len(self.working_statuses)):
            return
        self._update_row(idx)

    def _add_status(self):
        new_id = self.store.new_status_id()
        base_name = '新狀態'
        existing_names = {s['name'] for s in self.working_statuses}
        name = base_name
        num = 1
        while name in existing_names:
            num += 1
            name = f'{base_name} {num}'
        # New status owns its own copied image, even if the user never imports one.
        current = self._current_item()
        try:
            source = self.store.resolve_image_path(current) if current else None
            if source is not None and source.is_file():
                staged = self.store.stage_image(source, self._edit_dir)
            else:
                raise ValueError('目前狀態的圖片不存在，請先更換圖片。')
        except (OSError, ValueError) as exc:
            messagebox.showerror('新增狀態失敗', str(exc), parent=self)
            return
        entry = {
            'id': new_id,
            'name': name,
            'display_text': name,
            'image_file': str(staged),
        }
        insert_at = min(self._selected_index + 1, len(self.working_statuses))
        self.working_statuses.insert(insert_at, entry)
        self._mark_dirty()
        self._refresh_listbox()
        self._select_index(insert_at)
        self.entry_name.focus_set()
        self.entry_name.selection_range(0, 'end')

    def _delete_status(self):
        if len(self.working_statuses) <= 1:
            messagebox.showwarning('無法刪除', '至少須保留一個狀態。', parent=self)
            return
        item = self._current_item()
        if not item:
            return
        if not messagebox.askyesno('確認刪除', f'確定要刪除狀態「{item["name"]}」嗎？', parent=self):
            return
        self.working_statuses.pop(self._selected_index)
        self._mark_dirty()
        self._refresh_listbox()
        self._select_index(min(self._selected_index, len(self.working_statuses) - 1))

    def _move_status(self, delta: int):
        idx = self._selected_index
        target = idx + delta
        if not (0 <= target < len(self.working_statuses)):
            return
        self.working_statuses[idx], self.working_statuses[target] = (
            self.working_statuses[target],
            self.working_statuses[idx],
        )
        self._mark_dirty()
        self._refresh_listbox()
        self._select_index(target)

    def _browse_image(self):
        path = filedialog.askopenfilename(
            parent=self,
            title='選擇狀態圖片或 GIF 動畫',
            filetypes=[
                ('支援的圖片/動畫', '*.png;*.jpg;*.jpeg;*.gif'),
                ('PNG 圖片', '*.png'),
                ('JPG 圖片', '*.jpg;*.jpeg'),
                ('GIF 動畫', '*.gif'),
            ],
        )
        if path:
            self._import_image_path(Path(path))

    def _on_files_dropped(self, paths: list[str]):
        if not paths:
            return
        for raw in paths:
            p = Path(raw)
            if p.suffix.lower() in IMAGE_EXTENSIONS:
                self._import_image_path(p)
                return
        messagebox.showwarning(
            '不支援的檔案格式',
            '請拖曳 PNG、JPG 或 GIF 圖片檔案。',
            parent=self,
        )

    def _import_image_path(self, source_path: Path):
        item = self._current_item()
        if not item:
            return
        try:
            stored_name = str(self.store.stage_image(source_path, self._edit_dir))
        except Exception as exc:
            messagebox.showerror('圖片匯入失敗', str(exc), parent=self)
            return
        item['image_file'] = stored_name
        self._mark_dirty()
        self._refresh_listbox_row(self._selected_index)
        self._reload_preview()

    def _stop_preview_timer(self):
        if self._preview_after_id is not None:
            try:
                self.after_cancel(self._preview_after_id)
            except Exception:
                pass
            self._preview_after_id = None

    def _clear_preview_resources(self):
        self._stop_preview_timer()
        for frame in self._preview_frames:
            try:
                frame.close()
            except Exception:
                pass
        self._preview_frames = []
        self._preview_durations = []
        self._preview_photo = None
        self._preview_index = 0

    def _reload_preview(self):
        self._clear_preview_resources()
        item = self._current_item()
        if not item:
            return
        path = self.store.resolve_image_path(item)
        try:
            frames, durations, meta = load_fitted_frames(
                path,
                W,
                H,
                stabilize_background=self.original_config.get('stable_background', True),
            )
            self._preview_frames = frames
            self._preview_durations = durations
            sw, sh = meta['source_size']
            self.var_meta.set(f"{meta['format']}    ·    {sw} × {sh} px    ·    {meta['frame_count']} 幀")
        except Exception as exc:
            label = item.get('display_text') or item.get('name', '')
            self._preview_frames = [make_error_image(label, str(exc))]
            self._preview_durations = [500]
            self.var_meta.set(f'圖片錯誤：{exc}')
        self._show_preview_frame(0, transition=True)

    def _refresh_preview_frame_only(self):
        if not self._preview_frames:
            return
        self._stop_preview_timer()
        self._show_preview_frame(self._preview_index % len(self._preview_frames))

    def _show_preview_frame(self, idx: int, transition=False):
        self._stop_preview_timer()
        if not self._preview_frames or not self.winfo_exists():
            return
        item = self._current_item()
        if not item:
            return
        idx = idx % len(self._preview_frames)
        self._preview_index = idx
        frame = self._preview_frames[idx]
        if self.var_overlay_preview.get():
            disp = (item.get('display_text') or item.get('name') or '').strip()
            frame = render_usb_display(frame, disp, datetime.now())
        thumb = frame.resize((self.PREVIEW_W, self.PREVIEW_H), Image.Resampling.NEAREST)
        old = getattr(self, '_last_thumb', None)
        self._last_thumb = thumb
        if transition and old and ui.ANIMATE and self.winfo_viewable():

            def dissolve(n):
                self._draw_frame(Image.blend(old, thumb, n / 6))
                if n < 6:
                    self._preview_after_id = self.after(18, lambda: dissolve(n + 1))
                else:
                    self._show_preview_frame(0)

            dissolve(1)
            return
        self._draw_frame(thumb)
        if len(self._preview_frames) == 1 and self.var_overlay_preview.get():
            self._preview_after_id = self.after(1000, lambda: self._show_preview_frame(0))

        if len(self._preview_frames) > 1:
            dur = self._preview_durations[idx] if idx < len(self._preview_durations) else 100
            self._preview_after_id = self.after(dur, lambda: self._show_preview_frame(idx + 1))

    def _draw_frame(self, frame):
        self._preview_photo = ImageTk.PhotoImage(frame, master=self.preview_canvas)
        self.preview_canvas.delete('all')
        self.preview_canvas.create_image(0, 0, anchor='nw', image=self._preview_photo)

    def _on_save(self):
        if not self.working_statuses:
            messagebox.showwarning('無法儲存', '至少需要一個狀態。', parent=self)
            return

        seen_names = set()
        for idx, item in enumerate(self.working_statuses):
            name = str(item.get('name') or '').strip()
            if not name:
                messagebox.showwarning(
                    '欄位不可為空', f'第 {idx + 1} 個狀態的「狀態名稱」不能為空。', parent=self
                )
                self._select_index(idx)
                self.entry_name.focus_set()
                return
            try:
                self.store.validate_status_name(name)
                key = self.store.filename_key(name)
                if key in seen_names:
                    raise ValueError(f'狀態名稱重複：「{name}」')
                seen_names.add(key)
            except ValueError as exc:
                messagebox.showwarning('狀態名稱無效', str(exc), parent=self)
                self._select_index(idx)
                self.entry_name.focus_set()
                return
            item['name'] = name
            disp = str(item.get('display_text') or '').strip()
            item['display_text'] = disp or name

        new_cfg = copy.deepcopy(self.original_config)
        new_cfg['statuses'] = copy.deepcopy(self.working_statuses)
        valid_ids = {s['id'] for s in new_cfg['statuses']}
        if self.active_status_id in valid_ids:
            new_cfg['active_status_id'] = self.active_status_id
        else:
            # Prefer currently selected item if active was deleted
            cur = self._current_item()
            new_cfg['active_status_id'] = cur['id'] if cur else new_cfg['statuses'][0]['id']

        try:
            new_cfg = self.store.commit_statuses(new_cfg, self.original_config)
        except Exception as exc:
            messagebox.showerror('儲存失敗', f'無法寫入設定檔：{exc}', parent=self)
            return

        self._clear_preview_resources()
        self.destroy()
        self.on_apply(new_cfg)

    def _on_cancel(self):
        if self._dirty:
            if not messagebox.askyesno('放棄變更', '有尚未儲存的變更，確定要關閉嗎？', parent=self):
                return
        # Cancel discards only temporary editing copies; live images remain unchanged.
        self._clear_preview_resources()
        self.destroy()

    def _on_destroy(self, event):
        if event.widget is self:
            self._clear_preview_resources()
            self._edit_temp.cleanup()
