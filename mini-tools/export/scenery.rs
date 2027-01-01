// The classroom shows two opposing armies. For a single hero on a phone,
// keep the original pixels around the ford and open up the sky above them.
pub fn sunset() -> Vec<u8> {
    landscape::sunset().rgba
}

fn sky_lantern(c: &mut Image, x: i32, y: i32, r: i32) {
    c.light((x, y), 6 * r, 0xff7942, 0.56);
    c.rect(x - r, y - r, 2 * r + 1, 2 * r, 0xe45141);
    c.rect(x - r + 1, y - r - 1, 2 * r - 1, 2 * r + 2, 0xff935a);
    c.rect(x - r + 1, y, 2 * r - 1, r, 0xffce68);
    c.rect(x - r + 1, y + r, 2 * r - 1, 1, 0x8f3255);
    c.rect(x, y + r - 1, 1, 1, 0xffffac);
    c.rect(x, y + r + 2, 1, 1, 0xffce68);
}

fn maple(c: &mut Image, rng: &mut landscape::Noise, side: usize) {
    let colors = if side == 0 {
        [0x391f42, 0x71284e, 0xab3351, 0xe84643, 0xfe654d, 0xffaa64]
    } else {
        [0x2c2146, 0x512956, 0x78386a, 0xc14c68, 0xfa6867, 0xffac66]
    };
    c.location(
        if side == 0 { 0 } else { 240 },
        if side == 0 { 0 } else { -12 },
        side,
        5,
    );
    for (x, y, tx, ty, w) in [
        (-10, 114, 2, 87, 10),
        (2, 90, -7, 56, 9),
        (-2, 88, 16, 68, 6),
        (14, 71, 30, 69, 3),
        (17, 68, 24, 57, 3),
        (23, 58, 39, 51, 2),
        (26, 69, 39, 63, 2),
        (24, 57, 20, 43, 2),
        (0, 66, 13, 49, 4),
    ] {
        c.line(x, y, tx, ty, w, 0x2c1d38);
        c.line(x + w - 1, y, tx + w - 1, ty, 1, 0x8d4155);
    }
    for (cx, cy, n) in [
        (0, 79, 12),
        (4, 40, 20),
        (18, 51, 19),
        (36, 49, 9),
        (37, 65, 5),
    ] {
        for _ in 0..n {
            let x = cx - 12 + rng.pick(23);
            let y = cy - 6 + rng.pick(13);
            let width = 3 + rng.pick(7);
            let height = 2 + rng.pick(5);
            c.oval(x, y, width, height, colors[0]);
            c.oval(x + 1, y, width - 1, height - 1, colors[1]);
            c.oval(x + width / 3, y - 1, width * 2 / 3, height / 2, colors[2]);
            for _ in 0..14 {
                let px = x + rng.pick(width * 2) - width + 2;
                let py = y + rng.pick(height + 3) - height;
                c.rect(
                    px,
                    py,
                    rng.pick(4) + 1,
                    rng.pick(2) + 1,
                    colors[2 + rng.pick(3) as usize],
                );
            }
            c.rect(x + width, y - 2, 2, 1, colors[5]);
        }
    }
    for _ in 0..28 {
        let x = rng.pick(64);
        let y = 48 + rng.pick(89);
        c.rect(x, y, 2, 1, colors[3]);
        c.rect(x + 1, y - 1, 2, 1, colors[5]);
    }
    c.reset();
}

pub fn portrait() -> Vec<u8> {
    let mut c = Image::blank(240, 184);
    let scene = landscape::sunset();
    for y in 0..52 {
        c.rect(0, y, 240, 1, mix(0x171639, 0x474886, y * 5));
    }
    for (dst, src) in c.rgba[52 * 240 * 4..]
        .chunks_exact_mut(240 * 4)
        .zip(scene.rgba.chunks_exact(480 * 4))
    {
        dst.copy_from_slice(&src[108 * 4..348 * 4]);
    }
    let mut rng = landscape::Noise(1987);
    for _ in 0..114 {
        let (x, y) = (rng.pick(240), rng.pick(71));
        let star = mix(c.sample(x, y), 0xffe9c3, 30 + rng.pick(145));
        c.rect(x, y, 1, 1, star);
    }
    for (x, y) in [(34, 25), (64, 16), (89, 57), (147, 9), (181, 40), (205, 18)] {
        c.light((x, y), 7, 0xffae6e, 0.42);
        c.rect(x, y - 2, 1, 5, 0xffac89);
        c.rect(x - 1, y, 3, 1, 0xffe39a);
        c.rect(x, y, 1, 1, 0xfff9e2);
    }
    for (x, y, r) in [
        (19, 12, 2),
        (58, 43, 3),
        (74, 64, 1),
        (157, 55, 1),
        (191, 67, 2),
        (219, 21, 3),
    ] {
        sky_lantern(&mut c, x, y, r);
    }
    maple(&mut c, &mut rng, 0);
    maple(&mut c, &mut rng, 1);
    c.rgba
}
