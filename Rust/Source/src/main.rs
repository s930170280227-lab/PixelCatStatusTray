#![windows_subsystem = "windows"]
mod backdrop;
mod draw;
mod halo;
mod paint;
mod position;
mod skins;
use position::*;
mod usb;

use draw::*;

use serde::{Deserialize, Serialize};
use std::{
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::null_mut,
    sync::mpsc,
};
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::Threading::CreateMutexW, UI::WindowsAndMessaging::*,
};
#[derive(Clone, PartialEq, Deserialize, Serialize)]
struct Status {
    id: String,
    name: String,
    #[serde(default)]
    display_text: String,
    image_file: String,
}
impl Status {
    fn path(&self) -> Option<PathBuf> {
        let name = std::path::Path::new(&self.image_file);
        if name.file_name()? != name.as_os_str() || self.image_file.contains(':') {
            return None;
        }
        Some(PathBuf::from("status_images").join(name))
    }
}
#[derive(Clone, Deserialize, Serialize)]
struct Config {
    active_status_id: String,
    status: String,
    theme: String,
    display_mode: String,
    com_port: String,
    statuses: Vec<Status>,
    #[serde(flatten)]
    extra: serde_json::Map<String, serde_json::Value>,
}
impl Default for Config {
    fn default() -> Self {
        let statuses = [
            "工作中",
            "開會中",
            "上課中",
            "自習中",
            "外出中",
            "休息中",
            "通勤中",
            "今日休假",
            "已下班",
        ]
        .into_iter()
        .map(|name| Status {
            id: name.into(),
            name: name.into(),
            display_text: name.into(),
            image_file: format!("{name}.png"),
        })
        .collect();
        Self {
            active_status_id: "工作中".into(),
            status: "工作中".into(),
            theme: "classic".into(),
            display_mode: "images".into(),
            com_port: "AUTO".into(),
            statuses,
            extra: Default::default(),
        }
    }
}
impl Config {
    fn current(&self) -> usize {
        self.statuses
            .iter()
            .position(|s| s.id == self.active_status_id)
            .or_else(|| self.statuses.iter().position(|s| s.name == self.status))
            .unwrap_or(0)
    }
    fn sync_current(&mut self) {
        let active = &self.statuses[self.current()];
        self.active_status_id.clone_from(&active.id);
        self.status.clone_from(&active.name);
    }
    fn load() -> Result<Self, String> {
        let mut c: Self = match fs::read("settings.json") {
            Ok(b) => serde_json::from_slice(&b).map_err(|_| "設定檔格式錯誤，已保留原檔")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        if c.statuses.is_empty() {
            return Err("設定檔內沒有狀態".into());
        }
        c.sync_current();
        if !THEMES.contains(&c.theme.as_str()) {
            c.theme = "classic".into()
        }
        Ok(c)
    }
    fn save(&mut self) -> std::io::Result<()> {
        self.sync_current();
        if std::env::args().any(|arg| arg == "--smoke-test") {
            return Ok(());
        }
        fs::write("settings.json.tmp", serde_json::to_vec_pretty(self)?)?;
        fs::rename("settings.json.tmp", "settings.json")
    }
}

include!("ui.rs");
const THEMES: [&str; 9] = [
    "classic",
    "minecraft",
    "wilds",
    "pulse",
    "halo",
    "cosmos",
    "racing",
    "glass",
    "retro",
];

use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString};
use std::{cell::RefCell, rc::Rc};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
fn panel_hwnd(p: &Panel) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match p.window().window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(w) => Some(w.hwnd.get() as HWND),
        _ => None,
    }
}
fn alert(owner: Option<&Panel>, s: &str) {
    unsafe {
        MessageBoxW(
            owner.and_then(panel_hwnd).unwrap_or(null_mut()),
            wide(s).as_ptr(),
            wide("Pixel Cat Rust").as_ptr(),
            MB_ICONWARNING,
        );
    }
}
fn theme(i: usize) -> (SharedString, Style) {
    let files: [&str; THEMES.len()] = [
        include_str!("../themes/classic.json"),
        include_str!("../themes/minecraft.json"),
        include_str!("../themes/wilds.json"),
        include_str!("../themes/pulse.json"),
        include_str!("../themes/halo.json"),
        include_str!("../themes/cosmos.json"),
        include_str!("../themes/racing.json"),
        include_str!("../themes/glass.json"),
        include_str!("../themes/retro.json"),
    ];
    let v: serde_json::Value = serde_json::from_str(files[i]).unwrap();
    let col = |k: &str| {
        slint::Color::from_argb_encoded(
            0xff000000 | u32::from_str_radix(&v[k].as_str().unwrap()[1..], 16).unwrap(),
        )
    };
    (
        v["name"].as_str().unwrap().into(),
        Style {
            bg: col("background"),
            panel: col("panel"),
            edge: col("border"),
            fg: col("text"),
            muted: col("muted"),
            accent: col("accent"),
            secondary: col("secondary"),
            top: col("button"),
            active: col("selected"),
            rounding: v["radius"].as_f64().unwrap() as _,
            kind: i as i32,
        },
    )
}
fn preview(path: PathBuf) -> Option<Image> {
    let mut img = image::open(path).ok()?.thumbnail(240, 160).to_rgba8();
    let (w, h) = img.dimensions();
    let r = (w.min(h) as f32 * 0.11).min(16.);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let dx = (r - (w - 1 - x).min(x) as f32 - 0.5).max(0.);
        let dy = (r - (h - 1 - y).min(y) as f32 - 0.5).max(0.);
        let cover = (r + 0.5 - dx.hypot(dy)).clamp(0., 1.);
        p[3] = (p[3] as f32 * cover) as u8;
    }
    Some(Image::from_rgba8(
        SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&img, img.width(), img.height()),
    ))
}
fn refresh(p: &Panel, c: &Config, previous: Option<&Config>) {
    if previous.is_none_or(|old| old.statuses != c.statuses) {
        // Copies of Slint Image share their pixel data. Reuse them even when rows move.
        let old = p.get_entries();
        let cache: std::collections::HashMap<_, _> = previous
            .into_iter()
            .flat_map(|cfg| cfg.statuses.iter().enumerate())
            .filter_map(|(i, s)| old.row_data(i).map(|e| (s.image_file.as_str(), e.pic)))
            .collect();
        let entries = c
            .statuses
            .iter()
            .map(|s| Entry {
                name: s.name.as_str().into(),
                pic: cache
                    .get(s.image_file.as_str())
                    .cloned()
                    .unwrap_or_else(|| s.path().and_then(preview).unwrap_or_default()),
            })
            .collect::<Vec<_>>();
        p.set_entries(ModelRc::from(entries.as_slice()));
    }
    p.set_current(c.current() as i32);
    let style = theme(THEMES.iter().position(|&s| s == c.theme).unwrap_or(0)).1;
    p.set_frame_bg(style.bg);
    p.apply_style(style);
    p.set_compact(c.display_mode == "compact");
}
fn startup(toggle: Option<bool>) -> bool {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("C:\\Windows\\System32\\reg.exe");
    cmd.creation_flags(0x08000000).args([
        match toggle {
            None => "query",
            Some(true) => "add",
            Some(false) => "delete",
        },
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "/v",
        "PixelCatRust",
    ]);
    if toggle == Some(true) {
        cmd.args([
            "/t",
            "REG_SZ",
            "/d",
            &format!("\"{}\"", std::env::current_exe().unwrap().display()),
        ]);
    }
    if toggle.is_some() {
        cmd.arg("/f");
    }
    cmd.output().is_ok_and(|o| o.status.success())
}
fn reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || matches!(
        stem.strip_prefix("COM")
            .or_else(|| stem.strip_prefix("LPT")),
        Some("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")
    )
}
fn copy_status_image(src: &std::path::Path, target: &std::path::Path) -> std::io::Result<()> {
    let mut input = fs::File::open(src)?;
    let mut file = fs::File::create_new(target)?;
    let result = std::io::copy(&mut input, &mut file).and_then(|_| file.sync_all());
    drop(file);
    // The file can change after selection. Validate the bytes we actually saved.
    let result = result.and_then(|_| {
        image::open(target)
            .map(|_| ())
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "圖片損毀或格式錯誤"))
    });
    if result.is_err() {
        let _ = fs::remove_file(target);
    }
    result
}

struct State {
    config: Config,
    tx: mpsc::Sender<usb::Request>,
    tray: TrayIcon,
    source: Option<PathBuf>,
}
impl State {
    fn toggle_usb(&self, p: &Panel) {
        let c = &self.config;
        let req = match p.get_link() {
            LinkState::Offline => {
                p.set_link(LinkState::Connecting);
                p.set_usb("連線中…".into());
                usb::Request::Start(c.com_port.clone(), c.statuses[c.current()].clone())
            }
            LinkState::Online => {
                p.set_link(LinkState::Stopping);
                p.set_usb("中斷中…".into());
                usb::Request::Stop
            }
            LinkState::Stopping | LinkState::Connecting => return,
        };
        if self.tx.send(req).is_err() {
            p.set_link(LinkState::Offline);
            p.set_usb("USB 工作執行緒已結束".into());
        }
    }
    fn apply(&mut self, p: &Panel, mut c: Config, sync: bool) -> bool {
        if let Err(e) = c.save() {
            alert(Some(p), &format!("儲存失敗：{e}"));
            return false;
        }
        let previous = std::mem::replace(&mut self.config, c);
        let c = &self.config;
        let _ = self
            .tray
            .set_tooltip(Some(format!("Pixel Cat Rust · {}", c.status)));
        refresh(p, c, Some(&previous));
        if sync
            && matches!(p.get_link(), LinkState::Online | LinkState::Connecting)
            && previous.statuses[previous.current()] != c.statuses[c.current()]
        {
            let _ = self
                .tx
                .send(usb::Request::Update(c.statuses[c.current()].clone()));
        }
        true
    }
    fn edit(&mut self, p: &Panel, i: i32) {
        self.source = None;
        p.set_page(2);
        p.set_editing(i);
        p.set_notice("".into());
        let s = self.config.statuses.get(i as usize);
        p.set_draft(s.map_or("", |s| &s.name).into());
        p.set_caption(s.map_or("", |s| &s.display_text).into());
        p.set_preview(
            p.get_entries()
                .row_data(i as usize)
                .map(|e| e.pic)
                .unwrap_or_default(),
        );
    }
    fn commit(&mut self, p: &Panel, c: &mut Config, i: usize) -> Result<(), String> {
        let name = p.get_draft().trim().to_string();
        if reserved(&name) {
            return Err("此名稱是 Windows 保留名稱，請換一個名稱".into());
        }
        if name.chars().any(char::is_control)
            || name.is_empty()
            || name.len() > 160
            || name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|'])
            || name.ends_with('.')
            || c.statuses
                .iter()
                .enumerate()
                .any(|(k, s)| k != i && s.name.to_lowercase() == name.to_lowercase())
        {
            return Err("請輸入有效且未重複的名稱".into());
        }
        let old = c.statuses.get(i);
        let image_file = if let Some(src) = self.source.as_ref() {
            let ext = src
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            if !["gif", "png", "jpg", "jpeg"].contains(&ext.as_str()) {
                return Err("不支援的格式".into());
            }
            let dir = PathBuf::from("status_images");
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let mut filename = format!("{name}.{ext}");
            for n in 1..10000 {
                if !dir.join(&filename).exists() {
                    break;
                }
                filename = format!("{name}-{n}.{ext}")
            }
            copy_status_image(src, &dir.join(&filename)).map_err(|e| e.to_string())?;
            filename
        } else {
            old.ok_or("請先選擇圖片")?.image_file.clone()
        };
        let id = old.map(|s| s.id.clone()).unwrap_or_else(|| {
            format!(
                "cat-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            )
        });
        let s = Status {
            name,
            id,
            display_text: p.get_caption().trim().to_string(),
            image_file,
        };
        if i < c.statuses.len() {
            c.statuses[i] = s
        } else {
            c.statuses.push(s)
        }
        Ok(())
    }
    fn action(&mut self, p: &Panel, id: i32) {
        let mut c = self.config.clone();
        let i = p.get_editing() as usize;
        match id {
            2 => self.toggle_usb(p),
            3 => {
                let _ = slint::quit_event_loop();
            }
            10 | 11 => {
                c.display_mode = if id == 10 { "images" } else { "compact" }.into();
                self.apply(p, c, false);
            }
            12 => {
                if startup(Some(!p.get_startup())) {
                    p.set_startup(!p.get_startup())
                } else {
                    alert(Some(p), "無法修改登入設定")
                }
            }
            20 => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_parent(&p.window().window_handle())
                    .add_filter("圖片", &["png", "jpg", "jpeg", "gif"])
                    .pick_file()
                {
                    if let Some(pic) = preview(path.clone()) {
                        self.source = Some(path);
                        p.set_preview(pic);
                        p.set_notice("按儲存套用圖片".into());
                    } else {
                        p.set_notice("無法開啟圖片".into());
                    }
                }
            }
            21 | 22 if i < c.statuses.len() => {
                let j = if id == 21 {
                    i.saturating_sub(1)
                } else {
                    (i + 1).min(c.statuses.len() - 1)
                };
                c.statuses.swap(i, j);
                if self.apply(p, c, false) {
                    p.set_editing(j as i32)
                }
            }
            23 if i < c.statuses.len() => {
                if c.statuses.len() == 1 {
                    p.set_notice("請至少保留一個狀態".into());
                    return;
                }
                if unsafe {
                    MessageBoxW(
                        panel_hwnd(p).unwrap_or(null_mut()),
                        wide("移除此狀態？圖片檔會保留。").as_ptr(),
                        wide("Pixel Cat").as_ptr(),
                        MB_YESNO | MB_DEFBUTTON2,
                    )
                } == IDYES
                {
                    c.statuses.remove(i);
                    if self.apply(p, c, true) {
                        self.edit(p, 0)
                    }
                }
            }
            24 => {
                if let Err(e) = self.commit(p, &mut c, i) {
                    p.set_notice(e.into());
                    return;
                }
                let j = i.min(c.statuses.len() - 1);
                let imported = self.source.as_ref().and_then(|_| c.statuses[j].path());
                if self.apply(p, c, true) {
                    self.edit(p, j as i32);
                    p.set_notice("已儲存".into())
                } else if let Some(created) = imported {
                    // Only the new, create_new-protected file from this transaction.
                    let _ = fs::remove_file(created);
                }
            }
            _ => {}
        }
    }
}
thread_local! {
    // Each popup replaces its predecessor's timer, even during rapid hide/show.
    static WATCH: slint::Timer = slint::Timer::default();

}

fn outside(x: i32, y: i32, r: &RECT) -> bool {
    x < r.left || x >= r.right || y < r.top || y >= r.bottom
}

fn dismiss_outside(page: i32, pt: POINT, panel: &RECT, tray: &RECT) -> bool {
    page != 2 && outside(pt.x, pt.y, panel) && outside(pt.x, pt.y, tray)
}
fn hide_panel(panel: &Panel) {
    // Stop native updates before hiding. Reset the page only while hidden to
    // avoid resizing or repainting the outgoing window during focus changes.
    WATCH.with(|timer| timer.stop());
    if panel.hide().is_ok() {
        panel.set_choices(false);
        panel.set_page(0);
    }
}

fn watch(p: slint::Weak<Panel>, h: usize, icon: tray_icon::Rect, anchor: Option<Anchor>) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
    };
    let icon_rect = RECT {
        left: icon.position.x as _,
        top: icon.position.y as _,
        right: icon.position.x as i32 + icon.size.width as i32,
        bottom: icon.position.y as i32 + icon.size.height as i32,
    };
    // Automated tray events have no physical button state. Ignore unrelated desktop clicks during snapshots.
    let automated = std::env::args().any(|a| a == "--smoke-test");
    let pressed = move || {
        !automated
            && unsafe {
                GetAsyncKeyState(VK_LBUTTON as i32) < 0 || GetAsyncKeyState(VK_RBUTTON as i32) < 0
            }
    };
    let last = std::cell::Cell::new(pressed());
    let focused = std::cell::Cell::new(false);
    let next_clock = std::cell::Cell::new(std::time::Instant::now());
    let geometry = std::cell::Cell::new(None);
    WATCH.with(|timer| {
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(16),
            move || {
                let Some(panel) = p.upgrade().filter(|p| p.window().is_visible()) else {
                    WATCH.with(|t| t.stop());
                    return;
                };
                unsafe {
                    let hwnd = h as HWND;
                    let mut rc = zeroed();
                    if GetWindowRect(hwnd, &mut rc) == 0 {
                        WATCH.with(|t| t.stop());
                        return;
                    }
                    // Explorer can keep focus after a tray click. Only an actual new
                    // pointer press outside the panel and tray icon dismisses it.
                    let down = pressed();
                    let previous = last.replace(down);
                    let active = GetForegroundWindow() == hwnd;
                    let focus_changed = focused.replace(active) != active;
                    let lost_focus = focus_changed && !active && !automated;
                    if (down && !previous) || lost_focus {
                        let mut pt = zeroed();
                        if GetCursorPos(&mut pt) != 0
                            && dismiss_outside(panel.get_page(), pt, &rc, &icon_rect)
                        {
                            hide_panel(&panel);
                            return;
                        }
                    }
                    if std::time::Instant::now() >= next_clock.get() {
                        update_clock(&panel, automated);
                        next_clock
                            .set(std::time::Instant::now() + std::time::Duration::from_millis(200));
                    }
                    // Compact mode and the editor are the same size, but Pulse
                    // needs a different window region for each.
                    let expected = panel_size(&panel);
                    let dims = (
                        rc.right - rc.left,
                        rc.bottom - rc.top,
                        panel.get_s().kind,
                        panel.get_page() == 2,
                        expected,
                    );
                    let layout_changed = geometry.replace(Some(dims)) != Some(dims)
                        || GetWindowLongW(hwnd, GWL_STYLE) as u32 & backdrop::CAPTION_BITS != 0;
                    if layout_changed {
                        // A constraints change can resize the HWND using the monitor's
                        // scale instead of Slint's scale. Restore the physical client
                        // size before positioning the frameless panel.
                        let (w, height) = (expected.width as i32, expected.height as i32);
                        if (dims.0, dims.1) != (w, height) && IsIconic(hwnd) == 0 {
                            if automated {
                                eprintln!(
                                    "Correcting native size {}x{} to {w}x{height}",
                                    dims.0, dims.1
                                );
                            }
                            panel.window().set_size(expected);
                        }
                        if let Some(a) = anchor {
                            let (x, y) = a.target(w, height);
                            if (x, y) != (rc.left, rc.top) {
                                panel
                                    .window()
                                    .set_position(slint::PhysicalPosition::new(x, y));
                            }
                        }
                        backdrop::apply(hwnd, &panel);
                    }
                    // Repaint when Explorer takes focus, even if the size is unchanged.
                    if layout_changed || focus_changed {
                        force_full_repaint(&panel);
                        InvalidateRect(hwnd, null_mut(), 0);
                        panel.window().request_redraw();
                    }
                }
            },
        )
    });
}
fn force_full_repaint(p: &Panel) {
    let bg = p.get_s().bg;
    let blue = if p.get_frame_bg() == bg {
        bg.blue() ^ 1
    } else {
        bg.blue()
    };
    p.set_frame_bg(slint::Color::from_rgb_u8(bg.red(), bg.green(), blue));
}
fn panel_size(p: &Panel) -> slint::PhysicalSize {
    let scale = p.window().scale_factor();
    let height = p.get_panel_height();
    slint::PhysicalSize::new(
        (390. * scale).round() as u32,
        (height * scale).round() as u32,
    )
}
fn popup(p: &Panel, icon: tray_icon::Rect) {
    let anchor = Anchor::cursor();
    if let Some(a) = anchor {
        let size = panel_size(p);
        let (x, y) = a.target(size.width as i32, size.height as i32);
        p.window().set_position(slint::PhysicalPosition::new(x, y));
    }
    update_clock(p, std::env::args().any(|a| a == "--smoke-test"));
    force_full_repaint(p);
    if p.show().is_err() {
        return;
    }
    if let Some(h) = panel_hwnd(p) {
        unsafe {
            let style = GetWindowLongW(h, GWL_EXSTYLE);
            let mut desired = (style | WS_EX_TOOLWINDOW as i32) & !(WS_EX_APPWINDOW as i32);
            if std::env::args().any(|a| a == "--smoke-test") {
                desired |= WS_EX_NOACTIVATE as i32;
            }
            let mut flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE;
            if desired != style {
                SetWindowLongW(h, GWL_EXSTYLE, desired);
                flags |= SWP_FRAMECHANGED;
            }
            if IsIconic(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            }
            backdrop::apply(h, p);
            SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, flags);
            if !std::env::args().any(|a| a == "--smoke-test") {
                SetForegroundWindow(h);
            } else {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow(h, 0);
            }
            InvalidateRect(h, null_mut(), 0);
            p.window().request_redraw();
            watch(p.as_weak(), h as usize, icon, anchor);
        }
    }
}
fn main() {
    if let Err(e) = run() {
        alert(None, &e.to_string());
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    std::env::set_current_dir(std::env::current_exe()?.parent().unwrap())?;
    let test = std::env::args().any(|a| a == "--smoke-test");
    let c = if test {
        Config::default()
    } else {
        Config::load()?
    };
    if !test {
        unsafe {
            let mutex = CreateMutexW(null_mut(), 0, wide("Local\\PixelCatRust.Tray").as_ptr());
            if mutex.is_null() {
                return Err("無法建立執行個體".into());
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return Err("Pixel Cat Rust 已在系統匣執行".into());
            }
        }
    }
    std::env::set_var("SLINT_BACKEND", "winit-software");
    let p = Panel::new()?;
    p.global::<SkinArt>().on_outline(skins::feedback::outline);
    halo::prepare(&p);

    refresh(&p, &c, None);
    let names = (0..THEMES.len())
        .map(|i| {
            let (name, s) = theme(i);
            ThemeOption {
                name,
                surface: s.bg,
                tint: s.accent,
                radius: s.rounding,
            }
        })
        .collect::<Vec<_>>();
    p.set_themes(ModelRc::from(names.as_slice()));
    p.set_startup(!test && startup(None));
    let icon = image::load_from_memory(include_bytes!("../PixelCatStatus.ico"))?
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    let tray = TrayIconBuilder::new()
        .with_icon(tray_icon::Icon::from_rgba(icon.into_raw(), 32, 32)?)
        .with_tooltip(format!("Pixel Cat Rust · {}", c.status))
        .build()?;
    let (tx, rx) = mpsc::channel();
    let state = Rc::new(RefCell::new(State {
        config: c,
        tray,
        tx,
        source: None,
    }));
    let weak = p.as_weak();
    let worker = std::thread::spawn(move || {
        usb::worker(rx, |connected, s| {
            let _ = weak.upgrade_in_event_loop(move |p| {
                p.set_link(if connected {
                    LinkState::Online
                } else {
                    LinkState::Offline
                });
                p.set_usb(s.into());
            });
        })
    });
    let weak = p.as_weak();
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click {
            button_state: MouseButtonState::Up,
            button: button @ (MouseButton::Left | MouseButton::Right),
            rect,
            ..
        } = e
        {
            let _ = weak.upgrade_in_event_loop(move |p| {
                if p.window().is_visible() {
                    hide_panel(&p);
                } else if button == MouseButton::Right {
                    popup(&p, rect)
                }
            });
        }
    }));
    let weak = p.as_weak();
    p.window().on_close_requested(move || {
        hide_panel(&weak.unwrap());
        slint::CloseRequestResponse::KeepWindowShown
    });
    let st = state.clone();
    let weak = p.as_weak();
    p.on_select(move |i| {
        let mut s = st.borrow_mut();
        let mut c = s.config.clone();
        let p = weak.unwrap();
        c.active_status_id = c.statuses[i as usize].id.clone();
        s.apply(&p, c, true);
    });
    let st = state.clone();
    let weak = p.as_weak();
    p.on_switch_theme(move |i| {
        let mut s = st.borrow_mut();
        let mut c = s.config.clone();
        c.theme = THEMES[i as usize].into();
        s.apply(&weak.unwrap(), c, false);
    });
    let st = state.clone();
    let weak = p.as_weak();
    p.on_edit(move |i| st.borrow_mut().edit(&weak.unwrap(), i));
    let st = state.clone();
    let weak = p.as_weak();
    p.on_action(move |id| {
        if test {
            // A layout regression must not start USB, write the registry or
            // display a native modal dialog during synthetic clicks.
            assert!(
                matches!(id, 10 | 11 | 21 | 22 | 24),
                "unexpected test action {id}"
            );
        }
        st.borrow_mut().action(&weak.unwrap(), id)
    });
    if test {
        usb::lcd_preview(&state.borrow().config.statuses[state.borrow().config.current()])?;
        let weak = p.as_weak();
        p.set_usb("USB 未連線".into());
        // Simulate the Windows tray notification only on this thread's tray-icon window.
        unsafe extern "system" fn notify_test_tray(h: HWND, message: isize) -> i32 {
            let mut class = [0u16; 64];
            let n = GetClassNameW(h, class.as_mut_ptr(), 64);
            if String::from_utf16_lossy(&class[..n as usize]) == "tray_icon_app" {
                PostMessageW(h, 6002, 0, message);
                return 0;
            }
            1
        }
        fn tray_click(message: u32) {
            unsafe {
                EnumThreadWindows(
                    windows_sys::Win32::System::Threading::GetCurrentThreadId(),
                    Some(notify_test_tray),
                    message as isize,
                );
            }
        }
        tray_click(WM_LBUTTONUP);
        let check_hidden = std::cell::Cell::new(true);
        fn click(p: &Panel, x: f32, y: f32) {
            use slint::platform::{PointerEventButton, WindowEvent};
            let position = slint::LogicalPosition::new(x, y);
            let button = PointerEventButton::Left;
            p.window()
                .dispatch_event(WindowEvent::PointerPressed { position, button });
            p.window()
                .dispatch_event(WindowEvent::PointerReleased { position, button });
        }
        fn point(p: &Panel, x: f32, y: f32) {
            p.window()
                .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                    position: slint::LogicalPosition::new(x, y),
                });
        }
        fn scroll(p: &Panel) {
            use slint::platform::WindowEvent;
            let position = slint::LogicalPosition::new(70., 166.);
            p.window()
                .dispatch_event(WindowEvent::PointerMoved { position });
            p.window().dispatch_event(WindowEvent::PointerScrolled {
                position,
                delta_x: 0.,
                delta_y: -600.,
            });
        }
        let fixture = state.clone();
        let timer = slint::Timer::default();
        let step = std::cell::Cell::new(0);
        let pending_resize = std::cell::Cell::new(0);
        let reference = RefCell::new(None::<Vec<u8>>);
        let baseline = std::cell::Cell::new((0, 0, 0, 0));
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(480),
            move || {
                let p = weak.unwrap();
                if check_hidden.replace(false) {
                    assert!(!p.window().is_visible(), "tray panel should be hidden");
                    assert!(!WATCH.with(|timer| timer.running()));
                    assert_eq!(p.get_page(), 0);
                    assert!(!p.get_choices());
                    tray_click(WM_RBUTTONUP);
                    return;
                }
                let n = step.get();
                // Do not sample a stale software surface while Windows is
                // still delivering the size change from the previous action.
                if p.window().size() != panel_size(&p) {
                    assert!(pending_resize.get() < 4, "missing resize at step {n}");
                    pending_resize.set(pending_resize.get() + 1);
                    p.window().request_redraw();
                    return;
                }
                step.set(n + 1);
                assert!(
                    p.window().is_visible(),
                    "tray panel was not opened at step {n}"
                );
                {
                    let h = panel_hwnd(&p).expect("native panel");
                    unsafe {
                        assert!(IsWindowVisible(h) != 0 && IsIconic(h) == 0);
                        let mut r = zeroed();
                        assert!(
                            GetWindowRect(h, &mut r) != 0 && r.right > r.left && r.bottom > r.top
                        );
                        assert!(!MonitorFromWindow(h, MONITOR_DEFAULTTONULL).is_null());
                        assert_eq!(
                            GetWindowLongW(h, GWL_STYLE) as u32 & backdrop::CAPTION_BITS,
                            0,
                            "caption controls enabled at {n}"
                        );
                        let scale = p.window().scale_factor();
                        let (w, height) = (r.right - r.left, r.bottom - r.top);
                        let expected_height = if p.get_page() == 2 || p.get_compact() {
                            282.
                        } else {
                            462.
                        } + if p.get_page() == 2 {
                            0.
                        } else if p.get_s().kind == 4 {
                            70.
                        } else {
                            36.
                        };
                        assert!(
                            (w as f32 - 390. * scale).abs() < 2.
                                && (height as f32 - expected_height * scale).abs() < 2.,
                            "step {n}: unexpected size {w}x{height} at scale {scale}"
                        );
                        if (50..=55).contains(&n) || (73..=77).contains(&n) {
                            eprintln!("pulse {n}: {w}x{height}");
                            assert_eq!(p.get_compact(), !(53..=55).contains(&n));
                            let region = CreateRectRgn(0, 0, 1, 1);
                            assert!(GetWindowRgn(h, region) > 0);
                            assert_eq!(PtInRegion(region, 1, 1), 0);
                            let inset = (6. * scale).round() as i32;
                            assert_eq!(
                                PtInRegion(region, inset, inset) != 0,
                                p.get_page() == 2,
                                "Pulse corner at step {n}"
                            );
                            DeleteObject(region);
                        }
                        if n == 29 {
                            baseline.set((r.left, r.top, r.right, r.bottom));
                        }
                        if matches!(n, 31 | 33 | 35 | 37 | 39 | 41) {
                            assert_eq!(
                                baseline.get(),
                                (r.left, r.top, r.right, r.bottom),
                                "panel drift after returning at {n}"
                            );
                            eprintln!("Settings return {n} stable at {},{}", r.left, r.top);
                        }
                        if (8..=28).contains(&n) {
                            // Compare the actual Win32 client surface before Slint takes any
                            // snapshot. Slint snapshots alone bypass partial presentation.
                            let mut client = zeroed();
                            assert_ne!(GetClientRect(h, &mut client), 0);
                            let (w, height) = (client.right, client.bottom);
                            let surface = Surface::new(w, height);
                            let dc = GetDC(h);
                            let ok = BitBlt(surface.dc, 0, 0, w, height, dc, 0, 0, SRCCOPY);
                            ReleaseDC(h, dc);
                            assert_ne!(ok, 0);
                            let actual = surface.bytes();
                            if n == 8 {
                                let shot = p.window().take_snapshot().unwrap();
                                if (shot.width(), shot.height()) != (w as u32, height as u32) {
                                    assert!(pending_resize.get() < 4, "stale reference size");
                                    pending_resize.set(pending_resize.get() + 1);
                                    step.set(n);
                                    p.window().request_redraw();
                                    return;
                                }
                                *reference.borrow_mut() = Some(shot.as_bytes().to_vec());
                            }
                            let expected = reference.borrow();
                            let expected = expected.as_ref().unwrap();
                            assert_eq!(actual.len(), expected.len());
                            let good = actual
                                .chunks_exact(4)
                                .zip(expected.chunks_exact(4))
                                .filter(|(b, a)| {
                                    b[2].abs_diff(a[0]) < 6
                                        && b[1].abs_diff(a[1]) < 6
                                        && b[0].abs_diff(a[2]) < 6
                                })
                                .count();
                            let pct = good * 400 / actual.len();
                            eprintln!("Win32 frame {n}: {pct}% match");
                            assert!(pct >= 90, "incomplete Win32 frame {n}: {pct}%");
                        }
                    }
                }
                if (n > 0 && n <= 9)
                    || n == 29
                    || n == 41
                    || (50..=56).contains(&n)
                    || (63..=70).contains(&n)
                    || (73..=227).contains(&n)
                {
                    let shot = p.window().take_snapshot().unwrap();
                    // The HWND can resize before Slint receives the new buffer dimensions.
                    // Let the event loop deliver the resize before clicking the next control.
                    let expected = panel_size(&p);
                    if (shot.width(), shot.height()) != (expected.width, expected.height) {
                        assert!(pending_resize.get() < 4, "stale rendering size at step {n}");
                        pending_resize.set(pending_resize.get() + 1);
                        step.set(n);
                        p.window().request_redraw();
                        return;
                    }
                    pending_resize.set(0);
                    // The Windows software backend leaves the fourth byte unused.
                    // Export the opaque panel as RGB, never as all-transparent RGBA.
                    let rgb: Vec<u8> = shot
                        .as_bytes()
                        .chunks_exact(4)
                        .flat_map(|pixel| pixel[..3].iter().copied())
                        .collect();
                    image::save_buffer(
                        format!("test-{n}.png"),
                        &rgb,
                        shot.width(),
                        shot.height(),
                        image::ColorType::Rgb8,
                    )
                    .unwrap();
                }
                match n {
                    0..=3 => {
                        let style = theme([0, 1, 4, 2][n]).1;
                        p.set_frame_bg(style.bg);
                        p.apply_style(style);
                        p.set_compact(false)
                    }
                    4 => {
                        p.apply_style(theme(0).1);
                        p.set_frame_bg(p.get_s().bg);
                    }
                    5 => p.set_page(1),
                    6 => {
                        p.invoke_edit(2);
                        p.set_notice("已儲存".into());
                    }
                    7 => {
                        p.set_page(0);
                        p.set_compact(true);
                        p.apply_style(theme(2).1);
                        p.set_frame_bg(p.get_s().bg);
                        p.set_usb("已連線  COM3".into());
                    }
                    8..=27 => {
                        // Check real tray events, then compare the reopened Win32
                        // surface with the reference on the next visible tick.
                        let rapid = (10..20).contains(&n);
                        check_hidden.set(!rapid);
                        if n == 26 {
                            p.set_page(1);
                            p.set_choices(true);
                        }
                        tray_click(if n == 27 { WM_RBUTTONUP } else { WM_LBUTTONUP });
                        if rapid {
                            tray_click(WM_RBUTTONUP);
                        }
                    }
                    28 => {
                        p.apply_style(theme(0).1);
                        p.set_frame_bg(p.get_s().bg);
                        p.set_usb("USB 未連線".into());
                    }
                    36 => click(&p, 340., 26.),
                    29..=40 => {
                        if n % 2 == 0 {
                            p.set_page(0)
                        } else if n == 35 {
                            p.invoke_edit(2)
                        } else {
                            p.set_page(1)
                        }
                    }
                    41 => {
                        step.set(50);
                        p.apply_style(theme(3).1);
                        p.set_frame_bg(p.get_s().bg);
                    }
                    50 | 51 => click(&p, 100., 36.),
                    52 => p.set_compact(false),
                    53..=55 => {
                        let (x, y) = match n {
                            53 => (348., 40.),
                            54 => {
                                assert_eq!(p.get_page(), 1);
                                (267., 105.)
                            }
                            _ => {
                                assert!(p.get_choices());
                                (110., 145.)
                            }
                        };
                        click(&p, x, y);
                    }
                    56 => {
                        assert_eq!(p.get_s().kind, 0);
                        assert!(!p.get_choices());
                        p.set_page(0);
                        let mut st = fixture.borrow_mut();
                        let c = &mut st.config;
                        c.theme = "pulse".into();
                        c.display_mode = "compact".into();
                        // Exercise overflow even when the default nine tiles fit.
                        c.statuses.truncate(1);
                        for i in 1..12 {
                            let mut row = c.statuses[0].clone();
                            row.name = format!("Test {i}");
                            row.id = format!("test-{i}");
                            c.statuses.push(row);
                        }
                        refresh(&p, c, None);
                    }
                    57 => {
                        for (x, i) in [(184., 1), (65., 0)] {
                            click(&p, x, 139.);
                            assert_eq!(p.get_current(), i);
                            assert!(p.window().is_visible());
                        }
                        scroll(&p);
                    }
                    58 => {
                        click(&p, 65., 250.);
                        assert_eq!(p.get_current(), 9, "grid wheel");
                        p.invoke_edit(0);
                    }
                    59 => scroll(&p),
                    60 => {
                        click(&p, 70., 217.);
                        assert_eq!(p.get_editing(), 11, "list wheel");
                        eprintln!("Selection and both wheel checks passed");
                        let mut st = fixture.borrow_mut();
                        st.config = Config::default();
                        st.config.display_mode = "compact".into();
                        refresh(&p, &st.config, None);
                        p.set_page(1);
                    }
                    61 => click(&p, 240., 105.),
                    62 => {
                        assert!(p.get_choices());
                        click(&p, 110., 211.);
                    }
                    63 => {
                        assert_eq!(p.get_s().kind, 4);
                        assert!(!p.get_choices());
                        p.set_page(0);
                    }
                    64 => p.set_compact(false),
                    65 => {
                        p.invoke_edit(2);
                    }
                    66 => p.set_page(1),
                    67 => {
                        eprintln!("Halo selection passed");
                        p.set_page(0);
                        p.set_compact(true);
                        p.apply_style(theme(0).1);
                        p.set_frame_bg(p.get_s().bg);
                        p.set_current(p.get_entries().row_count() as i32 - 1);
                    }
                    68 => {
                        let mut c = Config::default();
                        c.statuses[3].name = "圖書館自習中".into();
                        c.active_status_id = c.statuses[3].id.clone();
                        c.display_mode = "compact".into();
                        refresh(&p, &c, None);
                    }
                    69 => {
                        p.apply_style(theme(3).1);
                        p.set_frame_bg(p.get_s().bg);
                    }
                    70 => {
                        p.set_page(1);
                        p.set_choices(true);
                    }
                    71 => click(&p, 10., 180.),
                    72 => {
                        assert!(!p.get_choices());
                        assert_eq!(p.get_page(), 0);
                        eprintln!("Settings outside click passed");
                        let mut st = fixture.borrow_mut();
                        let c = &mut st.config;
                        c.theme = "pulse".into();
                        c.active_status_id = c.statuses.last().unwrap().id.clone();
                        refresh(&p, c, None);
                    }
                    73 => click(&p, 60., 292.),
                    74 => {
                        assert_eq!(p.get_page(), 2);
                        let i = p.get_entries().row_count() as i32 - 1;
                        assert_eq!(p.get_editing(), i);
                        click(&p, 60., 217.);
                        assert_eq!(
                            p.get_editing(),
                            i,
                            "selected row was not scrolled into view"
                        );
                        click(&p, 205., 222.);
                        assert_eq!(p.get_editing(), i - 1);
                    }
                    75 => {
                        click(&p, 323., 222.);
                        assert_eq!(p.get_editing(), p.get_entries().row_count() as i32 - 1);
                    }
                    76 => click(&p, 334., 29.),
                    77 => {
                        assert_eq!(p.get_page(), 0);
                        assert_eq!(p.get_current(), p.get_entries().row_count() as i32 - 1);
                        eprintln!("Pulse editor position, corners and reorder passed");
                        let mut st = fixture.borrow_mut();
                        st.config = Config::default();
                        st.config.display_mode = "compact".into();
                        refresh(&p, &st.config, None);
                        drop(st);
                        p.invoke_switch_theme(1);
                    }
                    78 => click(&p, 340., 37.),
                    79 => {
                        assert_eq!(p.get_page(), 1);
                        click(&p, 212., 153.);
                    }
                    80 => {
                        assert!(!p.get_compact(), "switch to images");
                        click(&p, 321., 152.);
                    }
                    81 => {
                        assert!(p.get_compact(), "switch to text");
                        click(&p, 22., 100.);
                    }
                    82 => click(&p, 62., 289.),
                    83 => {
                        assert_eq!(p.get_page(), 2);
                        p.invoke_switch_theme(2);
                    }
                    84 => {
                        p.set_page(0);
                        p.set_link(LinkState::Offline);
                        p.set_usb("USB 未連線".into());
                    }
                    85 => click(&p, 340., 37.),
                    86 => {
                        assert_eq!(p.get_page(), 1);
                        click(&p, 243., 104.);
                    }
                    87 => {
                        assert!(p.get_choices());
                        click(&p, 110., 145.);
                    }
                    88 => {
                        assert_eq!(p.get_s().kind, 0);
                        assert_eq!(fixture.borrow().config.theme, "classic");
                        assert!(!p.get_choices());
                        click(&p, 25., 180.);
                    }
                    89 => {
                        assert_eq!(p.get_page(), 0);
                        p.invoke_edit(-1);
                    }
                    90 => {
                        click(&p, 330., 257.);
                        assert_ne!(p.get_notice(), "");
                        assert_eq!(p.get_editing(), -1);
                    }
                    91 => {
                        eprintln!("Theme, mode and empty draft checks passed");
                        p.set_page(0);
                        p.invoke_switch_theme(3);
                    }
                    92 => {
                        p.window()
                            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                                position: slint::LogicalPosition::new(194., 190.),
                            });
                    }
                    93 => {
                        p.window()
                            .dispatch_event(slint::platform::WindowEvent::PointerPressed {
                                position: slint::LogicalPosition::new(194., 190.),
                                button: slint::platform::PointerEventButton::Left,
                            });
                    }
                    94 => {
                        assert_eq!(p.get_current(), 0);
                        p.window()
                            .dispatch_event(slint::platform::WindowEvent::PointerReleased {
                                position: slint::LogicalPosition::new(194., 190.),
                                button: slint::platform::PointerEventButton::Left,
                            });
                    }
                    95 => {
                        assert_eq!(p.get_current(), 4);
                        eprintln!("Press and release passed");
                        p.set_page(1);
                    }
                    96 => click(&p, 245., 105.),
                    97 => {
                        assert!(p.get_choices());
                        click(&p, 110., 211.);
                    }
                    98 => {
                        assert_eq!(p.get_s().kind, 4);
                        assert_eq!(p.global::<HaloArt>().get_second(), 8);
                        p.set_page(0);
                    }
                    99 => click(&p, 322., 66.),
                    100 => {
                        assert_eq!(p.get_page(), 1);
                        click(&p, 210., 152.);
                        p.set_page(0);
                    }
                    101 => {
                        assert!(!p.get_compact());
                        click(&p, 59., 506.);
                    }
                    102 => {
                        assert_eq!(p.get_page(), 2);
                        check_hidden.set(true);
                        tray_click(WM_LBUTTONUP);
                    }
                    103 => {
                        assert_eq!(p.get_s().kind, 4);
                        assert_eq!(p.get_page(), 0);
                        assert!(!p.get_compact());
                        p.set_page(1);
                    }
                    104 => {
                        click(&p, 269., 102.);
                        assert!(p.get_choices());
                        eprintln!("Halo theme, settings, text, images and editor passed");
                        p.set_page(0);
                        p.set_choices(false);
                        p.invoke_switch_theme(0);
                        p.invoke_action(11);
                    }
                    105..=128 => {
                        let k = (n - 105) / 3;
                        let k = if k >= 4 { k + 1 } else { k };
                        assert_eq!(p.get_s().kind, k as i32);
                        match (n - 105) % 3 {
                            0 => {
                                assert!(p.get_compact() && p.get_page() == 0);
                                click(&p, 339., 45.);
                            }
                            1 => {
                                assert_eq!(p.get_page(), 1);
                                click(&p, 211., 151.);
                                p.set_page(0);
                            }
                            _ => {
                                assert!(!p.get_compact());
                                eprintln!("Verified skin {} in both modes", THEMES[k]);
                                if k + 1 < THEMES.len() {
                                    p.invoke_switch_theme(if k == 3 { 5 } else { (k + 1) as i32 });
                                    p.invoke_action(11);
                                } else {
                                    p.invoke_switch_theme(0);
                                    p.invoke_action(11);
                                    p.invoke_select(0);
                                    point(&p, 4., 4.);
                                }
                            }
                        }
                    }
                    129..=155 => {
                        let k = (n - 129) / 3;
                        assert_eq!(p.get_s().kind, k as i32);
                        let position =
                            slint::LogicalPosition::new(194., if k == 4 { 218. } else { 190. });
                        let button = slint::platform::PointerEventButton::Left;
                        match (n - 129) % 3 {
                            0 => p.window().dispatch_event(
                                slint::platform::WindowEvent::PointerPressed { position, button },
                            ),
                            1 => {
                                assert_eq!(p.get_current(), 0, "selection changed on press");
                                p.window().dispatch_event(
                                    slint::platform::WindowEvent::PointerReleased {
                                        position,
                                        button,
                                    },
                                );
                            }
                            _ => {
                                assert_eq!(p.get_current(), 4);
                                eprintln!("Press passed {}", THEMES[k]);
                                if k + 1 < THEMES.len() {
                                    p.invoke_select(0);
                                    p.invoke_switch_theme((k + 1) as i32);
                                } else {
                                    p.invoke_select(0);
                                    p.invoke_switch_theme(0);
                                    p.invoke_action(10);
                                }
                                point(&p, 4., 4.);
                            }
                        }
                    }
                    // Compare idle and hovered photo keys, then check the editor and picker.
                    156..=200 => {
                        let k = (n - 156) / 5;
                        assert_eq!(p.get_s().kind, k as i32);
                        match (n - 156) % 5 {
                            0 => {
                                assert!(
                                    !p.get_compact() && p.get_page() == 0 && p.get_current() == 0
                                );
                                point(&p, 68., if k == 4 { 205. } else { 170. });
                            }
                            1 => {
                                point(&p, 4., 4.);
                                p.invoke_edit(0);
                            }
                            2 => {
                                assert_eq!(p.get_page(), 2);
                                p.set_page(1);
                            }
                            3 => {
                                assert_eq!(p.get_page(), 1);
                                click(&p, 269., 102.);
                            }
                            _ => {
                                assert!(p.get_choices());
                                click(&p, 269., 102.);
                                assert!(!p.get_choices());
                                eprintln!("Photo, editor and picker passed {}", THEMES[k]);
                                p.set_page(0);
                                p.invoke_switch_theme(((k + 1) % THEMES.len()) as i32);
                                point(&p, 4., 4.);
                            }
                        }
                    }
                    // Press a photo, drag off it and release. The status must not change.
                    201..=227 => {
                        use slint::platform::{PointerEventButton, WindowEvent};
                        let k = (n - 201) / 3;
                        let position =
                            slint::LogicalPosition::new(194., if k == 4 { 205. } else { 170. });
                        let button = PointerEventButton::Left;
                        assert_eq!(p.get_s().kind, k as i32);
                        assert_eq!(p.get_current(), 0);
                        match (n - 201) % 3 {
                            0 => {
                                point(&p, position.x, position.y);
                                p.window().dispatch_event(WindowEvent::PointerPressed {
                                    position,
                                    button,
                                });
                            }
                            1 => {
                                point(&p, 4., 4.);
                                p.window().dispatch_event(WindowEvent::PointerReleased {
                                    position: slint::LogicalPosition::new(4., 4.),
                                    button,
                                });
                            }
                            _ => {
                                eprintln!("Cancel passed {}", THEMES[k]);
                                if k + 1 == THEMES.len() {
                                    slint::quit_event_loop().unwrap();
                                } else {
                                    p.invoke_switch_theme((k + 1) as i32);
                                }
                            }
                        }
                    }
                    _ => slint::quit_event_loop().unwrap(),
                }
            },
        );
        slint::run_event_loop_until_quit()?;
    } else {
        state.borrow().toggle_usb(&p);
        slint::run_event_loop_until_quit()?;
    }
    let _ = state.borrow().tx.send(usb::Request::Shutdown);
    let _ = p.hide();
    drop(p);
    drop(state);
    let _ = worker.join();
    Ok(())
}
#[test]
fn import_checks_the_saved_copy_and_never_overwrites() {
    let dir = std::env::temp_dir().join(format!(
        "pixel-cat-import-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let src = dir.join("source.png");
    let dest = dir.join("saved.png");
    fs::write(&src, b"broken").unwrap();
    assert_eq!(
        copy_status_image(&src, &dest).unwrap_err().kind(),
        std::io::ErrorKind::InvalidData
    );
    assert!(!dest.exists());
    image::RgbImage::new(2, 2).save(&src).unwrap();
    copy_status_image(&src, &dest).unwrap();
    let before = fs::read(&src).unwrap();
    fs::write(&src, b"changed").unwrap();
    assert!(copy_status_image(&src, &dest).is_err());
    assert_eq!(fs::read(&dest).unwrap(), before);
    fs::remove_file(src).unwrap();
    fs::remove_file(dest).unwrap();
    fs::remove_dir(dir).unwrap();
}
#[test]
fn public_defaults_have_matching_images() {
    let c = Config::default();
    assert_eq!(c.statuses.len(), 9);
    assert_eq!(c.statuses[c.current()].name, c.status);
    let mut ids = std::collections::HashSet::new();
    for s in c.statuses {
        assert!(ids.insert(s.id.clone()));
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(s.path().unwrap());
        let img = image::open(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        assert_eq!(img.width() * 2, img.height() * 3, "{}", path.display());
    }
}
#[test]
fn stale_status_is_reconciled_before_showing_tooltip() {
    let mut c: Config = serde_json::from_str(
        r#"{
        "active_status_id":"missing","status":"B","theme":"pulse",
        "display_mode":"images","com_port":"AUTO","statuses":[
            {"id":"a","name":"A","image_file":"a.png"},
            {"id":"b","name":"B","image_file":"b.png"}
        ]}"#,
    )
    .unwrap();
    c.sync_current();
    assert_eq!(c.active_status_id, "b");
    c.status = "old".into();
    c.sync_current();
    assert_eq!(c.status, "B");
    c.statuses.pop();
    c.sync_current();
    assert_eq!(c.active_status_id, "a");
    assert_eq!(c.status, "A");
}
#[test]
fn palettes() {
    for i in 0..THEMES.len() {
        let (name, s) = theme(i);
        assert!(!name.is_empty());
        assert_eq!(s.kind, i as i32);
    }
}
#[test]
fn isolate() {
    let s = Status {
        id: "a".into(),
        name: "a".into(),
        display_text: "a".into(),
        image_file: "../a.png".into(),
    };
    assert!(s.path().is_none());
}

#[test]
fn bounds_on_secondary_monitor() {
    let r = RECT {
        left: -800,
        top: 120,
        right: -320,
        bottom: 444,
    };
    assert!(!outside(-800, 120, &r));
    assert!(!outside(-321, 443, &r));
    assert!(outside(-320, 443, &r));
    assert!(outside(-500, 444, &r));
    assert!(outside(-801, 300, &r));
}
#[test]
fn windows_names() {
    for name in [
        "CON", "Nul.png", "aux", "PRN", "com1", "Lpt9.txt", "COM¹", "NUL .gif",
    ] {
        assert!(reserved(name));
    }
    for name in ["COM10", "工作中", "CONSOLE", "NULL", "company"] {
        assert!(!reserved(name));
    }
}
#[test]
fn outside_click_dismisses_settings() {
    let panel = RECT {
        left: 10,
        top: 10,
        right: 400,
        bottom: 292,
    };
    let tray = RECT {
        left: 350,
        top: 300,
        right: 380,
        bottom: 330,
    };
    for page in [0, 1] {
        assert!(dismiss_outside(
            page,
            POINT { x: 401, y: 80 },
            &panel,
            &tray
        ));
        assert!(!dismiss_outside(
            page,
            POINT { x: 30, y: 80 },
            &panel,
            &tray
        ));
        assert!(!dismiss_outside(
            page,
            POINT { x: 365, y: 315 },
            &panel,
            &tray
        ));
    }
    assert!(!dismiss_outside(2, POINT { x: 401, y: 80 }, &panel, &tray));
}
