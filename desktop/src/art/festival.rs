//! Lanterns and fireworks above the city at Luoxia Ford.
use super::{Image, mix, round};

const INK: u32 = 0x191932;

fn burst(c: &mut Image, x: i32, y: i32, r: i32, color: u32, accent: u32) {
    for dy in -r..=r {
        for dx in -r..=r {
            let d = dx * dx + dy * dy;
            let glow = 82 * (r * r - d).max(0) / (r * r);
            let bg = c.sample(x + dx, y + dy);
            c.rect(x + dx, y + dy, 1, 1, mix(bg, color, glow));
        }
    }
    // Alternate longer, falling embers with a smaller inner ring.
    for i in 0..r + 6 {
        let a = std::f32::consts::TAU * i as f32 / (r + 6) as f32 + x as f32;
        let len = r * (10 - i % 2 * 4 - i * 7 % 3) / 10;
        let hue = if i % 2 == 0 { color } else { accent };
        for t in 2..=len {
            if t != len && (t + i) % 5 < 2 {
                continue;
            }
            let u = x + round(a.cos() * t as f32);
            let v = y + round(a.sin() * t as f32) + t * t / (r * 4);
            let light = mix(c.sample(u, v), hue, 75 + 180 * t / len);
            c.rect(u, v, 1, 1, light);
            if t == len && i % 4 == 0 {
                c.rect(u - 1, v, 3, 1, hue);
                c.rect(u, v - 1, 1, 3, hue);
                c.rect(u, v, 1, 1, 0xfff7d6);
            }
        }
    }
    c.rect(x - 2, y, 5, 1, color);
    c.rect(x, y - 2, 1, 5, color);
    c.rect(x, y, 1, 1, 0xffffeb);
}

fn tower(c: &mut Image, x: i32, base: i32, floors: i32) {
    let top = base - floors * 10;
    c.rect(x, top - 8, 1, 8, INK);
    c.rect(x, top - 8, 1, 1, 0xffd791);
    c.rect(x - 8, base, 17, 100 - base, INK);
    for i in 0..floors {
        let w = 14 - 2 * i;
        let y = base - 10 * i;
        c.rect(x - w + 5, y - 7, 2 * w - 9, 8, INK);
        for j in -(w - 6) / 3..=(w - 6) / 3 {
            c.rect(x + 3 * j - 1, y - 4, 2, 4, 0xc05c48);
            c.rect(x + 3 * j, y - 4, 1, 3, 0xffcd72);
        }
        for d in [-1, 1] {
            let tip = x + d * w;
            c.line(tip - d * 4, y - 6, tip, y - 8, 1, INK);
            c.rect(tip, y - 9, 1, 2, INK);
            c.rect(tip - d * 3, y - 5, 1, 4, 0xa14449);
            c.rect(tip - d * 3 - 1, y - 4, 3, 1, 0xff9c57);
        }
        for j in 0..5 {
            let a = w - 1 - 2 * j;
            c.rect(x - a, y - 6 - j, a * 2 + 1, 1, INK);
            c.rect(x + a, y - 6 - j, 2, 1, 0xa15b69);
        }
        c.rect(x - w + 3, y - 5, 2 * w - 5, 1, 0x9a4651);
    }
}

pub(super) fn sky() -> Image {
    let mut c = Image::blank(480, 100);
    for y in 0..100 {
        let night = mix(0x151531, 0x413b7b, y * y / 10);
        let dusk = mix(night, 0xec7a89, (y - 46) * 7);
        c.rect(0, y, 480, 1, dusk);
    }
    for i in 0..150 {
        let x = (i * 173 + i * i * 7) % 480;
        let y = 4 + (i * 41 + i * i * 3) % 63;
        c.rect(x, y, 1, 1, mix(c.sample(x, y), 0xffe9bc, y * 3));
    }
    for i in 0..32 {
        let x = (i * 107) % 480;
        let y = 59 + (i * 13) % 18;
        c.rect(x, y, 9 + i % 15, 1, mix(c.sample(x, y), 0xffc597, 52));
    }
    burst(&mut c, 59, 37, 9, 0x80c9ff, 0xffb5da);
    burst(&mut c, 419, 39, 10, 0xff9b97, 0xffda81);
    burst(&mut c, 28, 47, 21, 0xffcf72, 0xff91a7);
    burst(&mut c, 452, 47, 21, 0x89ddff, 0xffde87);
    for x in 0..480 {
        let a = x as f32;
        let crest = round(5. * (a * 0.09).sin() + 3. * (a * 0.22).sin());
        let near = round(4. * (a * 0.16).cos() + (a * 0.65).sin());
        c.rect(x, 76 + crest, 1, 32, 0x694274);
        c.rect(x, 83 + near, 1, 24, 0x422f60);
        c.rect(x, 89 + (x * 17 % 29) / 5, 1, 12, 0x2a2447);
        c.rect(x, 95, 1, 5, INK);
    }
    for side in 0..2 {
        c.location(480 * side as i32, 0, side, 5);
        tower(&mut c, 53, 95, 2);
        tower(&mut c, 12, 92, 3);
        for x in (0..80).step_by(5) {
            c.rect(x, 93, 3, 2, INK);
            c.rect(x + 1, 95, 1, 2, 0xd77955);
        }
    }
    c.reset();
    c
}
