use super::*;

pub(super) const COSMOS: i32 = 5;
pub(super) const RACING: i32 = 6;
pub(super) const GLASS: i32 = 7;
pub(super) const RETRO: i32 = 8;

fn sky(x: f32, y: f32) -> Color {
    let c = mix(
        rgb24(0x070e1b),
        rgb24(0x142945),
        0.68 * glow((x - 345.).hypot(y - 60.), 208.),
    );
    mix(
        c,
        rgb24(0x25223d),
        0.58 * glow((x - 20.).hypot(y - 280.), 160.),
    )
}

// Continuous noise keeps the cloud banks coherent at high DPI.
fn haze(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let (a, b) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let row = |j| noise(i, j) * (1. - a) + noise(i + 1, j) * a;
    row(j) * (1. - b) + row(j + 1) * b
}
fn planet(x: f32, y: f32) -> Color {
    let d = (x - 302.).hypot(y - 356.) - 306.;
    let mut c = mix(rgb24(0x030a1a), rgb24(0x173869), glow(d, 39.) * 0.85);
    let dust = noise(x.floor() as i32, y.floor() as i32);
    if dust > 0.9976 {
        c = mix(c, rgb24(0xffffff), 0.32 + 0.61 * noise(x as i32, 31));
    }
    // A thin crescent in the shadow of the upper atmosphere.
    let (a, b) = (x - 166., y - 30.);
    let r = a.hypot(b);
    c = mix(c, rgb24(0x5586d3), 0.2 * glow(r, 18.));
    if r < 12. {
        let rim = (a + 3.).hypot(b + 2.) - 11.6;
        c = mix(rgb24(0x101c36), rgb24(0xc6e2ff), rim * 0.32 + 0.1);
    }
    let u = x - 247.;
    let sun = glow(u, 48.);
    if d < 0. {
        let h = (-d * 14.).sqrt();
        let n = haze(x * 0.039, h * 0.42);
        let q = haze(x * 0.14, h * 1.22 + n * 4.);
        let clouds = (0.61 * n + 0.27 * q + 0.12 * haze(x * 0.51, h * 3.3) - 0.43) * 2.7;
        c = mix(rgb24(0x040c1e), rgb24(0x3165a1), glow(d, 18.));
        c = mix(c, rgb24(0x8cb9ed), clouds * (0.17 + 0.72 * glow(d, 23.)));
        c = mix(
            c,
            rgb24(0xf99e69),
            sun * glow(d, 16.) * (0.35 + 0.64 * clouds),
        );
        if dust > 0.983 && n > 0.55 && d < -14. {
            c = mix(c, rgb24(0xffbd71), 0.65);
        }
    } else {
        c = mix(c, rgb24(0x276eed), glow(d, 13.) * 0.84);
        c = mix(c, rgb24(0xfc7669), sun * glow(d, 20.) * 0.84);
    }
    c = mix(c, mix(rgb24(0x71ccff), rgb24(0xffcb80), sun), glow(d, 3.8));
    c = mix(c, rgb24(0xfff2d6), glow(d, 0.94) * 0.88);
    let light = u.hypot(d - 1.);
    c = mix(
        c,
        rgb24(0xfff3cd),
        glow(light, 10.) + 0.5 * glow(u, 39.) * glow(d - 1., 1.2),
    );
    c = mix(
        c,
        rgb24(0xffffff),
        glow(light, 4.6) + 0.32 * glow(u, 0.65) * glow(d, 16.),
    );
    mix(rgb24(0x0a1426), c, ((x - 35.) / 105.).clamp(0., 1.))
}

fn carbon(x: f32, y: f32) -> Color {
    let stripe = (x + y * 0.65).rem_euclid(9.);
    let row = (y / 4.).floor() as i32;
    shade(
        rgb24(0x111317),
        if (stripe < 4.5) ^ (row % 2 == 0) {
            5.
        } else {
            -2.
        },
    )
}
pub(super) fn meter(second: u16) -> Image {
    let sweep = 4.72 * second as f32 / 59.;
    texture(92, 92, 2, |x, y| {
        let (x, y) = (x - 46., y - 46.);
        let r = x.hypot(y);
        let angle = x.atan2(-y) + 2.36;
        let mut c = rgb24(0x101216);
        let red = rgb24(0xff3a30);
        if r > 40. {
            c = mix(rgb24(0x393d43), rgb24(0xbbc1c3), (-x - y + 60.) / 120.);
        }
        if r > 43. {
            c = rgb24(0x26282c);
        }
        if (0.0..4.73).contains(&angle) {
            let t = angle * 40. / 4.72;
            let big = (t.round() as i32) % 5 == 0;
            if r > 34. && r < 39. && t.fract() < 0.85 {
                c = if angle < sweep {
                    if t < 30. {
                        rgb24(0xffede3)
                    } else {
                        red
                    }
                } else if t >= 30. {
                    rgb24(0xd72c25)
                } else {
                    rgb24(0x464c59)
                };
            }
            if r < 33. && r > if big { 25. } else { 30. } && (t - t.round()).abs() < 0.18 {
                c = if t > 29. { red } else { rgb24(0xf7f7ff) };
            }
        }
        let (sn, cs) = (sweep - 2.36).sin_cos();
        let t = x * sn - y * cs;
        if (-7.0..34.).contains(&t) {
            c = mix(c, red, 2.7 - 0.04 * t - (x * cs + y * sn).abs());
        }
        if r < 5. {
            c = rgb24(0x96969b);
        }
        if r < 3.5 {
            c = rgb24(0x222327);
        }
        (c, (45. - r).clamp(0., 1.))
    })
}

// Translucent layers with a cool specular edge above a dark lagoon.
fn liquid(x: f32, y: f32) -> Color {
    let mut c = mix(
        rgb24(0x031120),
        rgb24(0x165375),
        glow((x - 30.).hypot(y - 256.), 205.),
    );
    let a = y - 0.58 * x + 58. * (x / 75.).sin();
    let b = y + 0.84 * x + 32. * (x / 62.).cos();
    c = mix(c, rgb24(0x208e95), glow(a + 31., 67.) * 0.81);
    c = mix(c, rgb24(0x6c63ad), glow(b - 370., 82.) * 0.72);
    c = mix(c, rgb24(0x41cbcb), 0.64 * glow(a + 17., 13.));
    mix(c, rgb24(0x8aece8), 0.35 * glow(b - 334., 30.))
}
fn tide(x: f32, y: f32) -> Color {
    let mut c = mix(rgb24(0x0a2238), rgb24(0x1a5564), x / 370.);
    let t = (x - 128.) / 210.;
    for i in 0..4 {
        let f = i as f32;
        let a = y - 59. - 26. * (t * 5.7 + f * 0.42).cos() - 9. * f + 11. * t;
        let hue = mix(rgb24(0x61ffea), rgb24(0xabb7ff), f / 3.);
        if a > 0. {
            c = mix(c, rgb24(0x041938), 0.53);
        }
        c = mix(
            c,
            hue,
            0.36 * glow(a + 5., 13.) + 0.38 * glow(a - 5., 4.) + 0.8 * glow(a, 1.),
        );
        c = mix(c, rgb24(0xf5ffff), 0.85 * glow(a, 0.5));
    }
    mix(rgb24(0x142d43), c, ((x - 76.) / 99.).clamp(0., 1.))
}
fn console(x: f32, y: f32) -> Color {
    let case = rgb24(0x77758a);
    let dark = rgb24(0x303044);
    let mut c = mix(case, dark, y / 115.);
    if (x - 19.).hypot(y - 23.) < 4. {
        c = rgb24(0xff3f60);
    }
    if (33.0..263.).contains(&x) && (7.0..93.).contains(&y) {
        let (i, j) = ((x - 33.) as i32, (y - 7.) as i32);
        c = shade(
            rgb24(0xb2cd74),
            if i % 3 == 0 || j % 3 == 0 { -7. } else { 3. },
        );
        if i < 3 || j < 4 {
            c = rgb24(0x708747);
        }
        let (a, b) = ((i - 158) / 4, (j - 14) / 4);
        let cat = [
            "#.........#.....",
            "##.......##.....",
            "###.....###.....",
            "###########.....",
            "###########.....",
            "##.#####.##.....",
            "##.#####.##.....",
            "#####.#####.....",
            ".#########......",
            "..#######....##.",
            "..#######....##.",
            "..#######...##..",
            "..###########...",
            "..###.###.......",
        ];
        if cat
            .get(b as usize)
            .and_then(|s| s.as_bytes().get(a as usize))
            == Some(&b'#')
        {
            c = rgb24(0x263e21);
        }
    }
    let (a, b) = ((x - 294.).abs(), (y - 73.).abs());
    if a.max(b) < 17. && a.min(b) < 6. {
        c = rgb24(0x1c1b2a);
    }
    for (cx, cy) in [(329., 78.), (351., 68.)] {
        let r = (x - cx).hypot(y - cy);
        if r < 10. {
            c = if r > 8. {
                dark
            } else {
                mix(rgb24(0xf15395), rgb24(0x8b144d), (y - cy + 8.) / 16.)
            };
        }
    }
    c
}

pub(super) fn backdrop(k: i32) -> Image {
    texture(390, 318, 1, |x, y| {
        let c = match k {
            COSMOS => sky(x, y),
            RACING => carbon(x, y),
            GLASS => liquid(x, y),
            _ => shade(
                mix(rgb24(0xe5e4ec), rgb24(0xa7a5b4), y / 318.),
                noise(x as i32, y as i32) * 5.,
            ),
        };
        (c, 1.)
    })
}
pub(super) fn banner(k: i32) -> Image {
    // Local-only Webb NIRCam photograph, NASA/ESA/CSA/STScI, weic2205a.
    let photo = panorama(k);
    texture(370, 100, 2, |x, y| {
        let r = match k {
            COSMOS => 15.,
            RACING => 4.,
            GLASS => 23.,
            _ => 10.,
        };
        let d = round_distance(x, y, 370., 100., r);
        let (mut c, edge) = match k {
            COSMOS => {
                let c = if let Some(img) = &photo {
                    let px = img
                        .get_pixel((x * 2.) as u32, (y * 2.) as u32)
                        .0
                        .map(f32::from);
                    let t = ((x - 61.) / 123.).clamp(0., 1.);
                    mix(rgb24(0x061024), px, 0.18 + 0.82 * t * t * (3. - 2. * t))
                } else {
                    planet(x, y)
                };
                (c, 0x475978)
            }
            RACING => {
                let mut c = carbon(x, y);
                let a = x + 0.38 * y;
                if a > 224.
                    && a < 286.
                    && y < 42.
                    && ((a / 9.).floor() as i32 + (y / 9.) as i32) % 2 == 0
                {
                    c = shade(c, (42. - y) * 3.);
                }
                if (276.0..282.).contains(&a) || (285.0..288.).contains(&a) {
                    c = rgb24(0xf43130);
                }
                (c, 0x55575d)
            }
            GLASS => (tide(x, y), 0xa1d5e9),
            RETRO => (console(x, y), 0x454252),
            _ => unreachable!(),
        };
        c = mix(c, rgb24(edge), d + 1.4);
        (c, (0.5 - d).clamp(0., 1.))
    })
}

pub(super) fn button(k: i32, lit: bool, h: u32) -> Image {
    texture(118, h, 2, |x, y| {
        let height = h as f32;
        let v = y / height;
        let d = feedback::face(k, height, x, y);
        let (mut c, edge, alpha) = match k {
            COSMOS => {
                let c = if lit {
                    let base = mix(rgb24(0x143365), rgb24(0x544181), x / 118.);
                    let cloud = glow(y + 0.3 * x - height * 0.6, 13.);
                    let base = mix(base, rgb24(0x5077bc), cloud * 0.5);
                    if noise(x.floor() as i32, y.floor() as i32) > 0.986
                        && (y < 7. || y > height - 7.)
                    {
                        rgb24(0xffe4b5)
                    } else {
                        base
                    }
                } else {
                    mix(rgb24(0x1c2c43), rgb24(0x121e31), v)
                };
                (c, if lit { 0x9bcfff } else { 0x344761 }, 1.0)
            }
            RACING => {
                let mut c = if lit {
                    mix(rgb24(0xf53835), rgb24(0xac0b1c), v)
                } else {
                    mix(rgb24(0x35383f), rgb24(0x191a20), v)
                };
                if x < 5. && y > 10. && y < height - 6. {
                    c = rgb24(if lit { 0xffe9bc } else { 0xd73235 });
                }
                if lit && x > 80. && x < 111. && y > 2. && y < 6. && (x + y * 0.65) % 8. < 4. {
                    c = rgb24(0xffe0bb);
                }
                (c, if lit { 0xff8777 } else { 0x595c63 }, 1.)
            }
            GLASS => {
                let light = (1. - 0.57 * v - 0.43 * x / 118.).clamp(0., 1.);
                let tint = if lit {
                    mix(
                        rgb24(0x83dfe7),
                        rgb24(0xfaffff),
                        light + 0.34 * glow(x + y - 67., 10.),
                    )
                } else {
                    mix(rgb24(0x031025), rgb24(0x45738c), light.powi(2))
                };
                let shine = glow(d + 2., 1.5) * (0.14 + 0.42 * light.powi(3));
                let c = mix(tint, rgb24(0xc6ffff), shine);
                let edge = if lit || light > 0.73 {
                    0xe1ffff
                } else if light < 0.29 {
                    0x85c8d9
                } else {
                    0x658da5
                };
                (
                    c,
                    edge,
                    if lit {
                        0.96
                    } else {
                        0.56 + 0.29 * glow(d + 2., 2.5)
                    },
                )
            }
            _ => {
                let mut c = if lit {
                    shade(
                        rgb24(0xb5d576),
                        if (x as i32) % 3 == 0 || (y as i32) % 3 == 0 {
                            -9.
                        } else {
                            2.
                        },
                    )
                } else {
                    mix(rgb24(0xf6f6fc), rgb24(0xc4c2d0), v)
                };
                if y > height - 6. {
                    c = rgb24(if lit { 0x718c43 } else { 0x91909f });
                }
                (c, if lit { 0x475932 } else { 0x6d6a80 }, 1.)
            }
        };
        c = mix(c, rgb24(edge), d + 1.5);
        (
            c,
            (0.5 - d).clamp(0., 1.) * if d > -1.5 { 1. } else { alpha },
        )
    })
}
