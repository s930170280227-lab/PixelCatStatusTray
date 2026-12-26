use super::*;
use windows_sys::Win32::Graphics::Gdi::*;
pub type Box4 = (i32, i32, i32, i32);
pub fn rgb(hex: &str) -> u32 {
    let c = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    c.swap_bytes() >> 8
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub struct Surface {
    pub dc: HDC,
    pub w: i32,
    pub h: i32,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
}
impl Surface {
    pub fn new(w: i32, h: i32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let info = info(w, h);
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bits.is_null());
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as _);
            Self {
                dc,
                w,
                h,
                bitmap,
                old,
                bits: bits.cast(),
            }
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize).to_vec()
        }
    }
    pub fn rect(&self, (x, y, w, h): Box4, c: u32, r: i32) {
        unsafe {
            let b = CreateSolidBrush(c);
            let old = SelectObject(self.dc, b);
            let p = SelectObject(self.dc, GetStockObject(NULL_PEN));
            RoundRect(self.dc, x, y, x + w + 1, y + h + 1, r * 2, r * 2);
            SelectObject(self.dc, p);
            SelectObject(self.dc, old);
            DeleteObject(b);
        }
    }
    pub fn label(&self, (x, y, w, h): Box4, s: &str, c: u32, size: i32, center: bool) {
        unsafe {
            let font = CreateFontW(
                -size,
                0,
                0,
                0,
                if size >= 15 { 650 } else { 500 },
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                wide("Microsoft JhengHei UI").as_ptr(),
            );
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, c);
            let mut rc = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            DrawTextW(
                self.dc,
                wide(s).as_ptr(),
                -1,
                &mut rc,
                DT_SINGLELINE
                    | DT_VCENTER
                    | DT_END_ELLIPSIS
                    | DT_NOPREFIX
                    | if center { DT_CENTER } else { 0 },
            );
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }
    pub fn photo(&self, (x, y, w, h): Box4, img: &image::RgbaImage) {
        let (iw, ih) = img.dimensions();
        let mut buf = img.clone();
        for p in buf.pixels_mut() {
            p.0.swap(0, 2);
        }
        unsafe {
            StretchDIBits(
                self.dc,
                x,
                y,
                w,
                h,
                0,
                0,
                iw as _,
                ih as _,
                buf.as_ptr().cast(),
                &info(iw as _, ih as _),
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    }
}
fn info(w: i32, h: i32) -> BITMAPINFO {
    let mut b: BITMAPINFO = unsafe { zeroed() };
    b.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
    b.bmiHeader.biWidth = w;
    b.bmiHeader.biHeight = -h;
    b.bmiHeader.biPlanes = 1;
    b.bmiHeader.biBitCount = 32;
    b
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
pub fn fit(img: &image::DynamicImage, w: u32, h: u32) -> image::RgbaImage {
    // Stretch both axes for the LCD only. Source files are never resized on disk.
    let resized = img
        .resize_exact(w, h, image::imageops::FilterType::Triangle)
        .into_rgba8();
    if resized.pixels().all(|p| p[3] == 255) {
        return resized;
    }
    let mut out = image::RgbaImage::from_pixel(w, h, image::Rgba([255; 4]));
    image::imageops::overlay(&mut out, &resized, 0, 0);
    out
}
#[test]
fn native_lcd_size_fills_frame() {
    let src = image::RgbaImage::from_pixel(480, 320, image::Rgba([12, 18, 72, 255]));
    let frame = fit(&image::DynamicImage::ImageRgba8(src.clone()), 480, 320);
    assert_eq!(src, frame);
}
#[test]
fn stretch_to_lcd_keeps_edges_without_padding() {
    for (w, h) in [(480, 360), (360, 480), (720, 240), (480, 320)] {
        let input = image::RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([
                if x < w / 2 { 30 } else { 70 },
                if y < 10 {
                    120
                } else if y >= h - 10 {
                    180
                } else {
                    80
                },
                10,
                255,
            ])
        });
        let frame = fit(&image::DynamicImage::ImageRgba8(input), 480, 320);
        assert_eq!(frame.dimensions(), (480, 320));
        assert_eq!(frame.get_pixel(0, 0).0, [30, 120, 10, 255]);
        assert_eq!(frame.get_pixel(479, 319).0, [70, 180, 10, 255]);
        assert!(frame
            .rows()
            .all(|mut row| row.next().unwrap()[0] == 30 && row.last().unwrap()[0] == 70));
    }
}
