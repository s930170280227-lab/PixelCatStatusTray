//! Opaque clock face, edge lighting and soft relief for the software renderer.
use super::*;
use std::f32::consts::TAU;

use super::paint::*;

// Signed distance to a rounded card, with inset and raised bevels using the
// same light direction. All shadow pixels stay within the button hit box.
pub(super) fn plate(w: u32, h: u32, radius: f32, lit: bool) -> Image {
    texture(w, h, 2, |x, y| {
        let (u, v) = (x / w as f32, y / h as f32);
        let (cx, cy) = (w as f32 * 0.5, h as f32 * 0.5);
        let sdf = |x: f32, y: f32| {
            let dx = (x - cx).abs() - cx + radius + 3.;
            let dy = (y - cy).abs() - cy + radius + 3.;
            dx.max(0.).hypot(dy.max(0.)) + dx.max(dy).min(0.) - radius
        };
        let d = sdf(x, y);
        let light = (sdf(x - 0.5, y - 0.65) - d).clamp(-1., 1.);
        let halo = if light > 0. {
            [127., 136., 167.]
        } else {
            [3., 4., 10.]
        };
        let strength = if light > 0. { 0.13 } else { 0.62 };
        let shadow = glow(d.max(0.), 1.95) * strength;
        if d >= 0.8 {
            return (halo, shadow);
        }
        let t = 0.25 * u + 0.75 * v;
        let mut c = if lit {
            mix([112., 79., 186.], [52., 40., 92.], t + 0.1 * light)
        } else {
            mix([48., 51., 65.], [25., 27., 36.], t)
        };
        c = mix(c, [125., 129., 155.], 0.13 * glow(d, 5.) * light);
        let edge = if lit {
            mix([117., 81., 196.], [222., 203., 255.], light + 0.17)
        } else {
            mix([14., 15., 22.], [98., 102., 126.], 0.37 + light * 0.56)
        };
        let face = mix(c, edge, glow(d + 0.55, if lit { 1.25 } else { 0.70 }));
        let coverage = (0.5 - d / 1.6).clamp(0., 1.);
        let alpha = coverage + (1. - coverage) * shadow;
        (mix(halo, face, coverage / alpha), alpha)
    })
}

pub fn prepare(panel: &Panel) {
    let art = panel.global::<HaloArt>();
    art.set_wall(texture(390, 352, 1, |x, y| {
        let violet = glow((x + 8.).hypot((y - 44.) * 0.79), 163.);
        let blue = glow((390. - x).hypot(354. - y), 142.);
        let c = mix([17., 18., 25.], [66., 49., 128.], violet);
        (mix(c, [23., 63., 83.], blue), 1.)
    }));
    art.set_hero(plate(370, 134, 20., false));
    art.set_round(plate(50, 50, 22., false));
    art.set_key(plate(118, 43, 12., false));
    art.set_lit(plate(118, 43, 12., true));
    art.set_photo(plate(118, 103, 15., false));
    art.set_selected_photo(plate(118, 103, 15., true));
    art.set_dialog(plate(306, 161, 17., false));
    art.set_menu(plate(
        358,
        63 + 33 * THEMES.len().div_ceil(2) as u32,
        17.,
        false,
    ));
}

pub fn clock(panel: &Panel, seconds: u16) {
    let art = panel.global::<HaloArt>();
    if art.get_second() == seconds as i32 {
        return;
    }
    art.set_second(seconds as i32);
    let end = seconds as f32 * TAU / 60.;
    let (sin, cos) = end.sin_cos();
    art.set_dial(texture(128, 128, 2, |x, y| {
        let (x, y) = (x - 64., y - 64.);
        let r = x.hypot(y);
        let a = x.atan2(-y).rem_euclid(TAU);
        let light = (0.5 - (x + y) / 148.).clamp(0., 1.);
        let mut c = mix([8., 9., 15.], [41., 44., 56.], 1. - light);
        if r < 49. {
            c = mix([16., 17., 24.], [53., 55., 73.], light * light);
            let tick = a * 60. / TAU;
            let major = tick.round() % 5. == 0.;
            if r > (if major { 42. } else { 44.5 }) && r < 47.5 {
                let d = (tick - tick.round()).abs() * r * TAU / 60.;
                c = mix(
                    c,
                    if major {
                        [217., 204., 255.]
                    } else {
                        [133., 136., 161.]
                    },
                    1. - d,
                );
            }
        }
        if r < 40. {
            c = mix([20., 21., 29.], [52., 55., 72.], light);
            c = mix(c, [162., 150., 212.], 0.60 * glow(r - 39., 0.75) * light);
        }
        let knob = (x - sin * 54.).hypot(y + cos * 54.);
        let arc = if a <= end {
            (r - 54.).abs()
        } else {
            knob.min(x.hypot(y + 54.))
        };
        c = mix(c, [87., 84., 115.], 0.54 * glow(r - 54., 1.2));
        c = mix(c, [111., 56., 250.], 0.72 * glow(arc, 6.));
        c = mix(
            c,
            mix([241., 234., 255.], [148., 103., 255.], a / end.max(0.01)),
            1.9 - arc,
        );
        c = mix(c, [164., 114., 255.], 0.54 * glow(knob, 8.));
        c = mix(c, [252., 249., 255.], 5.6 - knob);
        c = mix(c, [136., 90., 241.], 3.9 - knob);
        (c, ((64. - r) / 4.).clamp(0., 1.))
    }));
}
