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
