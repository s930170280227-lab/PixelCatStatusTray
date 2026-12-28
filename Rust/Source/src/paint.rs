use super::*;
pub(super) type Color = [f32; 3];

pub(super) fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0., 1.))
}

pub(super) fn glow(d: f32, spread: f32) -> f32 {
    (-(d / spread).powi(2)).exp()
}

pub(super) fn texture(
    w: u32,
    h: u32,
    scale: u32,
    paint: impl Fn(f32, f32) -> (Color, f32),
) -> Image {
    let mut pixels = SharedPixelBuffer::<Rgba8Pixel>::new(w * scale, h * scale);
    for (i, pixel) in pixels.make_mut_slice().iter_mut().enumerate() {
        let nx = (i as u32 % (w * scale)) as f32;
        let ny = (i as u32 / (w * scale)) as f32;
        let ([r, g, b], alpha) = paint((nx + 0.5) / scale as f32, (ny + 0.5) / scale as f32);
        *pixel = Rgba8Pixel {
            r: r as u8,
            g: g as u8,
            b: b as u8,
            a: (alpha * 255.) as u8,
        };
    }
    Image::from_rgba8(pixels)
}
