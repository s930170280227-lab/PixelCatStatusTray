use super::*;
#[derive(Clone, Copy)]
pub struct Anchor {
    x: i32,
    y: i32,
    work: RECT,
}
impl Anchor {
    pub fn target(self, w: i32, h: i32) -> (i32, i32) {
        let r = self.work;
        (
            (self.x - w / 2).min(r.right - w - 8).max(r.left),
            (self.y - 10 - h).min(r.bottom - h - 8).max(r.top),
        )
    }
    pub fn cursor() -> Option<Self> {
        unsafe {
            let mut pt = zeroed();
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as _;
            if GetCursorPos(&mut pt) == 0
                || GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi) == 0
            {
                return None;
            }
            Some(Self {
                x: pt.x,
                y: pt.y,
                work: mi.rcWork,
            })
        }
    }
}
pub fn update_clock(p: &Panel, automated: bool) {
    let mut t = unsafe { zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let value = if automated {
        "18:32:08".to_string()
    } else {
        format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
    };
    if p.get_clock() != value.as_str() {
        p.set_clock(value.into())
    }
    if automated {
        skins::tick(p, 18, 32, 8);
    } else {
        skins::tick(p, t.wHour, t.wMinute, t.wSecond);
    }
}
#[test]
fn anchored_resize() {
    let a = Anchor {
        x: 1880,
        y: 1060,
        work: RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        },
    };
    for h in [324, 450, 470, 504, 324] {
        let (x, y) = a.target(480, h);
        assert_eq!((x, y + h), (1432, 1032));
    }
    assert_eq!(Anchor { x: 8, y: 30, ..a }.target(480, 450), (0, 0));
}
