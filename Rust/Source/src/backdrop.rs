//! Windows frame and corner styling.
use super::*;
#[link(name = "dwmapi", kind = "raw-dylib")]
extern "system" {
    fn DwmSetWindowAttribute(h: HWND, key: u32, value: *const i32, len: u32) -> i32;
}
unsafe fn attribute(h: HWND, key: u32, value: i32) -> bool {
    DwmSetWindowAttribute(h, key, &value, 4) >= 0
}
pub const CAPTION_BITS: u32 = WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
pub unsafe fn apply(h: HWND, p: &Panel) {
    // Suppress non-client painting on activation changes, including the title strip.
    let style = GetWindowLongW(h, GWL_STYLE) as u32;
    if style & CAPTION_BITS != 0 {
        if std::env::args().any(|a| a == "--smoke-test") {
            eprintln!("Removing native caption bits {:#x}", style & CAPTION_BITS);
        }
        SetWindowLongW(h, GWL_STYLE, (style & !CAPTION_BITS) as i32);
        SetWindowPos(
            h,
            null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
    const CORNER_PREFERENCE: u32 = 33;
    attribute(h, CORNER_PREFERENCE, if p.get_s().kind == 4 { 2 } else { 1 });
    // Clip the actual HWND so the corners outside the capsule pass clicks through.
    let region = if p.get_s().kind == 3 {
        let mut r = zeroed();
        GetWindowRect(h, &mut r);
        let (w, height) = (r.right - r.left, r.bottom - r.top);
        let d = (if p.get_page() == 2 { 32. } else { 64. } * p.window().scale_factor()) as i32;
        CreateRoundRectRgn(0, 0, w + 1, height + 1, d, d)
    } else {
        null_mut()
    };
    if SetWindowRgn(h, region, 1) == 0 && !region.is_null() {
        DeleteObject(region);
    }
}
