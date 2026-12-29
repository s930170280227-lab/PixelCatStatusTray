//! Small raster surfaces for the software renderer. Static layers are built
//! only on a skin change. The clock updates only while the popup is visible.
use super::*;
use crate::paint::*;
use std::f32::consts::TAU;

mod collection;
pub mod feedback;
use collection::*;
const CLASSIC: i32 = 0;
const BLOCK: i32 = 1;
const WILDS: i32 = 2;
const PULSE: i32 = 3;
const HALO: i32 = 4;

fn rgb24(n: u32) -> Color {
    [
        ((n >> 16) & 255) as f32,
        ((n >> 8) & 255) as f32,
        (n & 255) as f32,
    ]
}
fn noise(x: i32, y: i32) -> f32 {
    let n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 255) as f32 / 255.
}
fn shade(c: Color, amount: f32) -> Color {
    c.map(|v| v + amount)
}

fn round_distance(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let a = (x - w * 0.5).abs() - w * 0.5 + r;
    let b = (y - h * 0.5).abs() - h * 0.5 + r;
    a.max(0.).hypot(b.max(0.)) + a.max(b).min(0.) - r
}

fn contours(x: f32, y: f32) -> f32 {
    let h = (x * 0.045 + (y * 0.06).sin()).sin() * 2.5
        + (y * 0.071 + x * 0.015).sin() * 1.7
        + ((x + y) * 0.06).cos() * 0.55
        + 0.7 * (y * 0.029).cos();
    glow(h - h.round(), 0.057)
}

fn wall(k: i32) -> Image {
    if k > HALO {
        return collection::backdrop(k);
    }
    texture(390, 318, 1, |x, y| {
        let n = noise(x as i32, y as i32) - 0.5;
        let c = match k {
            CLASSIC => {
                let mut c = mix(rgb24(0x132840), rgb24(0x0a1421), y / 316.);
                if x as i32 % 6 == 0 && y as i32 % 6 == 0 {
                    c = shade(c, 10.)
                }
                c
            }
            BLOCK => {
                let tile = noise((x / 6.) as i32, (y / 6.) as i32);
                shade(
                    mix(rgb24(0x433329), rgb24(0x211e1e), y / 316.),
                    (tile - 0.5) * 13.,
                )
            }
            WILDS => {
                let t = contours(x, y);
                shade(
                    mix(rgb24(0x222e29), rgb24(0x0d1b1b), x / 780. + y / 636.),
                    n * 7. + t * 10.,
                )
            }
            PULSE => {
                let a = glow((x - 42.).hypot(y + 8.), 180.);
                let b = glow((x - 361.).hypot(y - 305.), 167.);
                mix(mix(rgb24(0x090e1a), rgb24(0x0f474d), a), rgb24(0x22355f), b)
            }
            _ => unreachable!(),
        };
        (c, 1.)
    })
}

// Pixel skyline, lit windows, a crescent and a rooftop cat.
fn night(x: i32, y: i32) -> Color {
    let mut c = mix(rgb24(0x14203f), rgb24(0x5368aa), y as f32 / 48.);
    let dx = x - 103;
    let dy = y - 13;
    let r = dx * dx + dy * dy;
    c = mix(c, rgb24(0x87cdff), 0.28 * glow((r as f32).sqrt(), 14.));
    if r < 66 && (dx - 3).pow(2) + (dy + 3).pow(2) > 44 {
        c = rgb24(0xffedb4);
    }
    if y < 28 && noise(x, y) > 0.987 {
        c = rgb24(0xc5e5fe);
    }
    for (sx, sy) in [(77, 8), (123, 14), (147, 6), (90, 20)] {
        if (x - sx).abs() + (y - sy).abs() <= 1 {
            c = rgb24(0xf3f6cb)
        }
    }
    for i in 0..2 {
        let w = 6 + i * 3;
        let col = (x + i * 3) / w;
        let top = 21 + i * 8 + (noise(col, i) * 15.) as i32;
        if y >= top {
            c = rgb24(if i == 0 { 0x334770 } else { 0x192b48 });
            if (x + i * 3) % w % 3 == 1 && (y - top) % 4 == 2 && noise(x, y) > 0.55 {
                c = rgb24(if noise(x + 7, y) < 0.65 {
                    0xffcb80
                } else {
                    0x79c7eb
                });
            }
        }
    }
    if y >= 42 && x >= 111 && x < 148 {
        c = rgb24(if y == 42 {
            0x8295c8
        } else if y == 43 {
            0x304267
        } else {
            0x111d35
        });
    }
    // Each character is a two-pixel square in the original 370px banner.
    const CAT: [&[u8]; 17] = [
        b".#.......#.........",
        b".##.....##.........",
        b".###...###.........",
        b".#########.........",
        b"###########........",
        b"###########........",
        b"##*####*###........",
        b"###########........",
        b".#########.........",
        b"..++++++##.........",
        b"...#######......##.",
        b"..#########......##",
        b"..##########.....##",
        b"..##########.....##",
        b"..##########....##.",
        b".#############.##..",
        b".################..",
    ];
    if let Some(&tile) = CAT
        .get((y - 25) as usize)
        .and_then(|row| row.get((x - 117) as usize))
    {
        match tile {
            b'#' => c = rgb24(0x0b1225),
            b'*' => c = rgb24(0xffdf83),
            b'+' => c = rgb24(0x8ff8cf),
            _ => {}
        }
    }
    mix(rgb24(0x0d1d2d), c, ((x as f32 - 43.) / 42.).clamp(0., 1.))
}

// Original stepped landscape with several parallax-like depth layers.
fn valley(x: i32, y: i32) -> Color {
    let mut c = mix(rgb24(0x6665a4), rgb24(0xffaa64), y as f32 / 28.);
    if (x - 111).abs() < 6 && (y - 15).abs() < 6 {
        c = rgb24(0xfff2b8);
    }
    if ((y == 8 || y == 9) && (70..94).contains(&x))
        || (y == 7 && (77..85).contains(&x))
        || (y == 14 && (120..140).contains(&x))
        || (y == 13 && (130..136).contains(&x))
    {
        c = rgb24(0xffccac);
    }
    for (px, py) in [(81, 15), (97, 24), (133, 16), (157, 22)] {
        let slope = (x - px).abs() * 2 / 3;
        if y >= py + slope {
            c = rgb24(if x < px { 0xa36b72 } else { 0x704e69 });
        }
    }
    let ground = 31 + (noise(x / 10, 1) * 5.) as i32;
    if y >= ground {
        c = rgb24(0x3b4c46);
    }
    for (px, base, h) in [
        (73, 40, 20),
        (84, 38, 13),
        (99, 40, 11),
        (124, 40, 17),
        (136, 40, 25),
        (148, 41, 17),
        (155, 42, 11),
    ] {
        let d = (x - px).abs();
        let t = y - base + h;
        if d <= 1 && (0..h).contains(&t) {
            c = rgb24(0x462c28);
        }
        if (0..h - 3).contains(&t) && d <= 1 + t / 5 + (t % 5) / 2 {
            c = rgb24(if x <= px {
                if t % 5 == 0 {
                    0x83aa51
                } else {
                    0x477643
                }
            } else {
                0x23483b
            });
        }
    }
    if y >= 39 {
        c = if y < 41 + (noise(x / 2, 0) * 2.) as i32 {
            shade(rgb24(0x7cb541), noise(x / 3, y) * 30.)
        } else {
            shade(rgb24(0x624130), noise(x / 3, y / 2) * 31. - 16.)
        };
    }
    mix(rgb24(0x1c2225), c, ((x as f32 - 41.) / 39.).clamp(0., 1.))
}

// A personal panorama can live beside the executable. Keep the original
// landscape as a fallback and never look in the USB status image directory.
fn panorama(kind: i32) -> Option<image::RgbImage> {
    // Keep the village horizon at the top. Frame the monster between the
    // clock and the settings button at twice the logical resolution.
    let (file, width, height) = match kind {
        BLOCK => ("minecraft.jpg", 370, 100),
        WILDS => ("wilds.jpg", 500, 200),
        COSMOS => ("cosmos.jpg", 740, 200),
        _ => return None,
    };
    let mut reader = image::ImageReader::open(file).ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let w = img.width().min(img.height() * width / height);
    let h = (w * height / width).max(1);
    let y = if kind == COSMOS {
        (img.height() - h) / 5
    } else if kind == WILDS {
        (img.height() - h) / 3
    } else {
        0
    };
    let crop = img.crop_imm((img.width() - w) / 2, y, w, h);
    Some(
        crop.resize_exact(width, height, image::imageops::FilterType::Lanczos3)
            .to_rgb8(),
    )
}

fn hero(k: i32) -> Image {
    if k > HALO {
        return collection::banner(k);
    }
    let panorama = panorama(k);
    let scale = if k <= BLOCK { 1 } else { 2 };
    texture(370, 100, scale, |x, y| {
        let d = round_distance(x, y, 370., 100., [12., 0., 8., 32.][k as usize]);
        let grain = noise(x as i32, y as i32) - 0.5;
        let u = x / 370.;
        let mut c = match k {
            CLASSIC => night((x / 2.) as i32, (y / 2.) as i32),
            BLOCK => match panorama.as_ref() {
                Some(img) => {
                    let color = img.get_pixel(x as u32, y as u32).0.map(f32::from);
                    let t = ((x - 72.) / 108.).clamp(0., 1.);
                    mix(rgb24(0x101819), color, 0.13 + 0.87 * t * t * (3. - 2. * t))
                }
                None => valley((x / 2.) as i32, (y / 2.) as i32),
            },
            WILDS => {
                let c = mix(rgb24(0x15292a), rgb24(0x4a4935), u * u);
                let mut c = shade(c, grain * 10. + contours(x, y) * 16.);
                if let Some(img) = panorama.as_ref().filter(|_| x >= 120.) {
                    let pixel = img.get_pixel(((x - 120.) * 2.) as u32, (y * 2.) as u32);
                    let photo = pixel.0.map(f32::from);
                    // Fade under the clock, leaving the face and horns clear.
                    let t = ((x - 160.) / 68.).clamp(0., 1.);
                    let edge_fade =
                        (1. - 0.48 * glow(x - 370., 35.)) * (1. - 0.38 * glow(y - 100., 16.));
                    c = mix(c, photo, t * t * (3. - 2. * t) * edge_fade);
                }
                if (d + 4.).abs() < 0.53 || (d + 7.).abs() < 0.4 && (x < 19. || x > 351.) {
                    c = rgb24(0x9d8354);
                }
                for px in [10., 360.] {
                    for py in [10., 90.] {
                        if (x - px).abs() + (y - py).abs() < 3. {
                            c = rgb24(0xf4c577);
                        }
                    }
                }
                c
            }
            PULSE => mix(rgb24(0x020912), rgb24(0x101727), u),
            _ => unreachable!(),
        };
        let edge = rgb24([0x425d7a, 0x151c1e, 0xbd9a63, 0x294353][k as usize]);
        c = mix(c, edge, d + 1.5);
        (c, (0.5 - d).clamp(0., 1.))
    })
}

// The main keys keep their regular 3-column hit areas in every skin.
fn key(k: i32, lit: bool, h: u32) -> Image {
    if k > HALO {
        return collection::button(k, lit, h);
    }
    texture(118, h, 2, |x, y| {
        let v = y / h as f32;
        let d = feedback::face(k, h as f32, x, y);
        let light = (1. - x / 118.) * 0.35 + (1. - v) * 0.65;
        let c = match k {
            CLASSIC => {
                let base = if lit { 0xb4f788 } else { 0x23374c };
                let mut c = shade(rgb24(base), 14. * (0.5 - v));
                if !lit && y > h as f32 - 4. {
                    c = rgb24(0x142839);
                }
                if lit
                    && (x - 59.).abs() < 10.
                    && (2.5..5.).contains(&y)
                    && (x / 5.).floor() as i32 % 2 == 0
                {
                    c = rgb24(0x568e45);
                }
                mix(c, rgb24(if lit { 0xe0ffbb } else { 0x43607a }), d + 1.25)
            }
            BLOCK => {
                let mut c = shade(
                    rgb24(if lit { 0x496d34 } else { 0x45474a }),
                    (noise((x / 6.) as i32, (y / 6.) as i32) - 0.5) * 10. + 12. * (0.5 - v),
                );
                if x < 4. || y < 4. {
                    c = shade(c, 37.);
                }
                if x > 114. || y > h as f32 - 5. {
                    c = shade(c, -32.);
                }
                if lit && y < 4. + (noise((x / 5.) as i32, 3) * 3.) {
                    c = rgb24(0x8fcf45);
                }
                if d > -1. {
                    c = rgb24(if lit { 0xd2ff87 } else { 0x111416 });
                }
                c
            }
            WILDS => {
                let grain = noise(x as i32, y as i32) - 0.5;
                let mut c = shade(
                    rgb24(if lit { 0x0a574c } else { 0x273633 }),
                    grain * 6. + (light - 0.5) * 14.,
                );
                let side = x.min(118. - x);
                let end = y.min(h as f32 - y);
                if lit && ((d + 3.2).abs() < 0.55 || ((x - 59.).abs() + (end - 4.).abs() < 3.2)) {
                    c = rgb24(0xfad78b);
                }
                if side + end < 13. && (side + end > 10. || side + end < 7.) {
                    c = rgb24(0xe2b979);
                }
                mix(c, rgb24(if lit { 0xf5cf86 } else { 0x967b50 }), d + 1.45)
            }
            PULSE => {
                let base = if lit {
                    mix(rgb24(0x62f5bd), rgb24(0x70dcfd), x / 118.)
                } else {
                    mix(rgb24(0x132030), rgb24(0x2b3c51), light)
                };
                let base = if lit
                    && (x - 59.).abs() < 12.
                    && (y - 4.).abs() < 1.3 + 0.82 * ((x - 59.) * 0.8).cos()
                    && (x / 2.5).floor() as i32 % 2 == 0
                {
                    rgb24(0x11807e)
                } else {
                    base
                };
                mix(base, rgb24(if lit { 0xd5fffd } else { 0x53637c }), d + 1.1)
            }
            _ => unreachable!(),
        };
        (c, (0.5 - d).clamp(0., 1.))
    })
}

fn compass(s: u16) -> Image {
    let seconds = s as f32 * TAU / 60.;
    texture(92, 92, 2, |x, y| {
        let (x, y) = (x - 46., y - 46.);
        let r = x.hypot(y);
        let angle = x.atan2(-y);
        let light = (0.5 - (x + y) / 114.).clamp(0., 1.);
        let gold = mix(rgb24(0x95673a), rgb24(0xffe1a0), light);
        let mut c = mix(rgb24(0x091a18), rgb24(0x274640), light);
        let n = angle * 48. / TAU;
        let major = n.round() as i32 % 6 == 0;
        if r >= 33. && r <= 37. && (n - n.round()).abs() < 0.095 {
            c = gold;
        }
        if (r - 38.).abs() < 1. || (r - 30.).abs() < 0.55 || (r - 25.).abs() < 0.4 {
            c = gold;
        }
        if major && r > 35. && r < 43. && (n - n.round()).abs() < (1. - (r - 38.).abs() / 5.) * 0.5
        {
            c = gold;
        }
        let blade = (angle * 8. / TAU).round();
        let a = angle - blade * TAU / 8.;
        let len = if blade as i32 % 2 == 0 { 29. } else { 19. };
        if (a.sin() * r).abs() < 6. * (1. - r / len) {
            c = if a < 0. { gold } else { rgb24(0x906a44) };
        }
        let (sin, cos) = seconds.sin_cos();
        let along = x * sin - y * cos;
        if (x * cos + y * sin).abs() < 3.6 * (1. - along.abs() / 32.) {
            c = rgb24(if along > 0. { 0x76f3d1 } else { 0xce6848 });
        }
        if r < 5. {
            c = gold;
        }
        if r < 3. {
            c = rgb24(0x19322c);
        }
        (c, if r < 39. || c == gold { 1. } else { 0. })
    })
}

fn waveform(second: u16) -> Image {
    let phase = second as f32 * TAU / 60.;
    texture(280, 44, 1, |x, y| {
        let t = x / 280.;
        let env = (t * TAU / 2.).sin().powi(2);
        let mut c = [0.; 3];
        let mut alpha: f32 = 0.;
        for i in 0..5 {
            let f = i as f32;
            let curve = 22.
                + env
                    * (13. * (t * 14. + phase + f * 0.54).sin()
                        + 6. * (t * 25. - phase * 2. + f * 0.7).cos());
            let d = (curve - y).abs();
            let tint = mix(rgb24(0x4df6b1), rgb24(0x7586ff), t + f * 0.06);
            let a = env.sqrt() * (0.22 * glow(d, 4.) + 0.9 * glow(d, 0.92));
            alpha = alpha.max(a);
            c = mix(c, tint, a * 1.9);
        }
        (c, alpha.min(1.))
    })
}

impl Panel {
    pub fn apply_style(&self, style: Style) {
        let k = style.kind;
        let art = self.global::<SkinArt>();
        if art.get_kind() != k {
            art.set_kind(k);
            art.set_pick_inset(feedback::inset(k, 198, 37, style.rounding.min(15.)));
            art.set_option_inset(feedback::inset(k, 168, 32, style.rounding.min(12.)));
            if k == HALO {
                art.set_gear_inset(feedback::inset(k, 44, 44, 22.));
            }
            art.set_raised(feedback::relief(k, 43, false));
            art.set_sunken(feedback::relief(k, 43, true));
            art.set_raised_photo(feedback::relief(k, 103, false));
            art.set_sunken_photo(feedback::relief(k, 103, true));
            if k != HALO {
                art.set_wall(wall(k));
                art.set_hero(hero(k));
                art.set_button(key(k, false, 43));
                art.set_lit(key(k, true, 43));
                art.set_photo(key(k, false, 103));
                art.set_active_photo(key(k, true, 103));
                art.set_last_tick(-1);
            }
        }
        self.set_s(style);
        position::update_clock(self, std::env::args().any(|a| a == "--smoke-test"));
    }
}
pub fn tick(p: &Panel, h: u16, m: u16, s: u16) {
    let k = p.get_s().kind;
    if k == HALO {
        super::halo::clock(p, s);
        return;
    }
    let art = p.global::<SkinArt>();
    let tick = (h as i32 * 60 + m as i32) * 60 + s as i32;
    if art.get_last_tick() == tick {
        return;
    }
    art.set_last_tick(tick);
    art.set_second(s as i32);
    match k {
        RACING => art.set_motion(meter(s)),
        WILDS => art.set_motion(compass(s)),
        PULSE => art.set_motion(waveform(s)),
        _ => art.set_motion(Image::default()),
    }
}
