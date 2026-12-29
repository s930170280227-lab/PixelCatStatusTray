//! Shared silhouette for static key faces and hover or keyboard focus outlines.
use super::*;

pub(super) fn face(k: i32, h: f32, x: f32, y: f32) -> f32 {
    let r = match k {
        CLASSIC => 9.,
        BLOCK => 0.,
        WILDS => 5.,
        PULSE if h < 60. => 20.,
        HALO if h < 60. => 12.,
        COSMOS => 12.,
        RACING => 3.,
        GLASS => 17.,
        RETRO => 7.,
        _ => 15.,
    };
    let pad = if k == HALO { 3. } else { 1. };
    let d = round_distance(x - pad, y - pad, 118. - 2. * pad, h - 2. * pad, r);
    if k == RACING {
        d.max(9. - x - y).max(x + y - 118. - h + 9.)
    } else {
        d
    }
}

// The same silhouette clips both lighting directions. Cache the two surfaces
// when switching themes so pressing a key only swaps an image.
pub(super) fn relief(k: i32, h: u32, down: bool) -> Image {
    bevel(k, 118, h, down, |x, y| face(k, h as f32, x, y))
}

// Slint's software renderer can draw gradient brushes past rounded corners.
// Use the exact control geometry and keep its one-pixel border uncovered.
pub(super) fn inset(k: i32, w: u32, h: u32, r: f32) -> Image {
    bevel(k, w, h, true, |x, y| {
        round_distance(x, y, w as f32, h as f32, r) + 1.
    })
}

fn bevel(k: i32, w: u32, h: u32, down: bool, dist: impl Fn(f32, f32) -> f32) -> Image {
    let (shadow, highlight) = match k {
        BLOCK => (0x0a1009, 0xfff9d0),
        WILDS => (0x02120f, 0xffdd99),
        PULSE => (0x041b29, 0xbafff5),
        HALO => (0x060414, 0xd6caff),
        COSMOS => (0x01061b, 0xc7dfff),
        RACING => (0x0d0509, 0xffdfd3),
        GLASS => (0x042032, 0xddffff),
        RETRO => (0x252337, 0xfffff7),
        _ => (0x031121, 0xe0f5ff),
    };
    texture(w, h, 2, |x, y| {
        let d = dist(x, y);
        if d >= 0. {
            return ([0.; 3], 0.);
        }
        // Offset an inner contour toward the lower right to follow the
        // curved rims as well as the two clipped corners on the racing keys.
        let nw = dist(x - 1.25, y - 2.75) - d;
        let se = dist(x + 1.25, y + 2.75) - d;
        let top = (nw / 2.75).clamp(0., 1.);
        let bottom = (se / 2.75).clamp(0., 1.);
        let z = -d;
        let (dark, light) = if k == BLOCK {
            if down {
                (
                    if z < 5. { 0.25 + 0.58 * top } else { 0.06 },
                    if z < 3. { 0.52 * bottom } else { 0. },
                )
            } else {
                (
                    if z < 4. { 0.42 * bottom } else { 0. },
                    if z < 2. { 0.27 * top } else { 0. },
                )
            }
        } else if down {
            // A short contact shadow and a softer falloff inside the well.
            let shade = (0.28 + 0.49 * top) * (1. - 0.95 * bottom);
            let inner = 0.33 * glow(z, 1.6) + 0.67 * glow(z, 4.3 + 2.8 * top);
            let lip = (0.13 + 0.55 * bottom) * glow(z - 0.9, 0.88) * (1. - top);
            (shade * inner + 0.045, lip + 0.09 * bottom * glow(z, 5.))
        } else {
            let bevel = 0.26 * glow(z - 1.15, 1.1) + 0.09 * glow(z, 6.);
            let foot = 0.42 * glow(z - 0.9, 2.3) + 0.16 * glow(z, 4.);
            (foot * bottom, bevel * top)
        };
        let value = light - dark;
        (
            rgb24(if value > 0. { highlight } else { shadow }),
            value.abs() * z.min(1.),
        )
    })
}

fn outline_alpha(d: f32, focus: bool) -> f32 {
    let width = if focus { 2.0 } else { 1.0 };
    let coverage = (width * 0.5 + 0.5 - (d + 1.6 + width * 0.5).abs()).clamp(0., 1.);
    coverage * if focus { 1. } else { 0.65 }
}
pub fn outline(k: i32, photos: bool, focus: bool) -> Image {
    let h = if photos { 103 } else { 43 };
    texture(118, h, 2, |x, y| {
        let d = face(k, h as f32, x, y);
        (
            rgb24(if focus { 0xffce72 } else { 0xc7f4ff }),
            outline_alpha(d, focus),
        )
    })
}

#[test]
fn inset_controls_keep_their_rounded_corners() {
    for (w, h, r) in [(44, 44, 22.), (168, 32, 12.), (198, 37, 15.)] {
        let img = inset(HALO, w, h, r).to_rgba8().unwrap();
        for (i, px) in img.as_slice().iter().enumerate() {
            let x = (i % (w * 2) as usize) as f32 * 0.5 + 0.25;
            let y = (i / (w * 2) as usize) as f32 * 0.5 + 0.25;
            if round_distance(x, y, w as f32, h as f32, r) >= -1. {
                assert_eq!(px.a, 0);
            }
        }
    }
}

#[test]
fn pressed_keys_reverse_the_bevel_without_changing_bounds() {
    for k in 0..THEMES.len() as i32 {
        for h in [43, 103] {
            let [raised, sunken] = [false, true].map(|down| relief(k, h, down).to_rgba8().unwrap());
            for (i, (a, b)) in raised.as_slice().iter().zip(sunken.as_slice()).enumerate() {
                let x = (i % 236) as f32 * 0.5 + 0.25;
                let y = (i / 236) as f32 * 0.5 + 0.25;
                if face(k, h as f32, x, y) >= 0. {
                    assert_eq!((a.a, b.a), (0, 0), "outside key {k}");
                }
            }
            let top = if k == HALO { 8 } else { 4 };
            let bottom = 2 * h as usize - 1 - top;
            let sample =
                |img: &SharedPixelBuffer<Rgba8Pixel>, y: usize| img.as_slice()[y * 236 + 118];
            for (img, down) in [(&raised, false), (&sunken, true)] {
                let (a, b) = (sample(img, top), sample(img, bottom));
                assert!(a.a > 30 && b.a > 30, "missing bevel for {k}");
                assert_eq!(a.r < b.r, down, "lighting for {k}");
            }
        }
    }
}

#[test]
fn outlines_stay_inside_keys() {
    for k in 0..THEMES.len() as i32 {
        for h in [43, 103] {
            let faces = [false, true].map(|lit| {
                if k == HALO {
                    crate::halo::plate(118, h, if h == 43 { 12. } else { 15. }, lit)
                } else {
                    key(k, lit, h)
                }
                .to_rgba8()
                .unwrap()
            });
            for focus in [false, true] {
                let ring = outline(k, h == 103, focus).to_rgba8().unwrap();
                let mut count = 0;
                for (i, px) in ring.as_slice().iter().enumerate() {
                    let x = (i % 236) as f32 * 0.5 + 0.25;
                    let y = (i / 236) as f32 * 0.5 + 0.25;
                    let d = face(k, h as f32, x, y);
                    let [idle, active] = faces.each_ref().map(|img| img.as_slice()[i]);
                    if d >= 1.0 && (idle.a > 0 || active.a > 0) {
                        assert_eq!(idle, active, "skin {k} selection leaks at ({x}, {y})");
                    }
                    if px.a > 0 {
                        assert!(
                            d < -1. && idle.a > 0 && active.a > 0,
                            "skin {k} outline leaks at ({x}, {y})"
                        );
                        count += 1;
                    }
                }
                assert!(count > 100);
            }
        }
    }
}
