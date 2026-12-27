// Integer pixel art. The same day and genome always draw the same frame.
use crate::world::{Duck, World};
use anyhow::Result;
use gif::{Encoder, Frame, Repeat};
use std::borrow::Cow;
const W: i32 = 480;
const H: i32 = 192;
const INK: u32 = 0x101b34;
const LIGHT: u32 = 0xffedb3;
const WATER: i32 = 107;
type Color = u32;
struct Canvas(Vec<Color>);
fn mix(a: Color, b: Color, n: i32, d: i32) -> Color {
    let mut c = 0;
    for s in [0, 8, 16] {
        let x = ((a >> s) & 255) as i32;
        let y = ((b >> s) & 255) as i32;
        c |= ((x + (y - x) * n.clamp(0, d) / d) as u32) << s;
    }
    c
}
fn noise(x: i32, y: i32) -> i32 {
    let v = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x48ab17bd);
    ((v ^ (v >> 16)).wrapping_mul(0x85ebca6b) >> 10) as i32
}
impl Canvas {
    fn p(&mut self, x: i32, y: i32, c: Color) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.0[(y * W + x) as usize] = c
        }
    }
    fn get(&self, x: i32, y: i32) -> Color {
        self.0[(y.clamp(0, H - 1) * W + x.clamp(0, W - 1)) as usize]
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in y..y + h {
            for i in x..x + w {
                self.p(i, j, c)
            }
        }
    }
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in -h..=h {
            for i in -w..=w {
                if i * i * h * h + j * j * w * w <= w * w * h * h {
                    self.p(x + i, y + j, c)
                }
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, u: i32, v: i32, c: Color) {
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.p(x + (u - x) * i / n, y + (v - y) * i / n, c)
        }
    }
    fn pine(&mut self, x: i32, y: i32, h: i32, c: Color, edge: Color) {
        self.rect(x - h / 50, y - h, (h / 25).max(1), h, c);
        for i in 1..h * 9 / 10 {
            let j = y - h + i;
            let w = (i * 2 / 9) * (4 + (i % (h / 10 + 2)) * 6 / (h / 10 + 2)) / 10;
            for s in [-1, 1] {
                let k = w + noise(j, x + s) % (h / 17 + 1);
                self.line(x, j, x + s * k, j + k / 3, c);
                if i % 4 == 0 {
                    self.line(x + s * k / 2, j + k / 6, x + s * (k + 1), j + k / 3, edge)
                }
            }
        }
    }
    fn title(&mut self) {
        let letters = [
            [14, 17, 17, 17, 17, 17, 14],
            [17, 25, 25, 21, 19, 19, 17],
            [0; 7],
            [31, 4, 4, 4, 4, 4, 4],
            [17, 17, 17, 31, 17, 17, 17],
            [31, 16, 16, 30, 16, 16, 31],
            [0; 7],
            [30, 17, 17, 30, 16, 16, 16],
            [14, 17, 17, 17, 17, 17, 14],
            [17, 25, 25, 21, 19, 19, 17],
            [30, 17, 17, 17, 17, 17, 30],
        ];
        for (dx, dy, c) in [(2, 3, INK), (0, 2, 0x9c4850), (0, 0, 0xfff0c3)] {
            let mut x = 50;
            for l in letters {
                for (y, bits) in l.iter().enumerate() {
                    for k in 0..5 {
                        if bits & (16 >> k) != 0 {
                            self.rect(x + dx + k * 3, 26 + dy + y as i32 * 3, 3, 3, c)
                        }
                    }
                }
                x += if l == [0; 7] { 10 } else { 18 }
            }
        }
    }
    fn scenery(&mut self, season: usize) {
        let sky = [0x323568, 0x253663, 0x402b54, 0x233d64][season];
        let horizon = [0xffae8d, 0xff9867, 0xff864c, 0xf7acac][season];
        for y in 0..WATER {
            let c = if y < 65 {
                mix(sky, 0xd37487, y / 2, 33)
            } else {
                mix(0xd37487, horizon, (y - 65) / 2, 13)
            };
            self.rect(0, y, W, 1, c)
        }
        for i in 0..75 {
            let x = noise(i, 0) % W;
            let y = noise(i, 1) % 44;
            self.p(x, y, 0xffd6b0);
            if i % 13 == 0 {
                self.rect(x - 1, y, 3, 1, LIGHT);
                self.rect(x, y - 1, 1, 3, LIGHT)
            }
        }
        self.oval(271, 77, 26, 26, 0xffb66c);
        self.oval(271, 77, 22, 22, 0xffdf83);
        self.oval(271, 77, 19, 19, 0xffefaa);
        for i in 0..31 {
            let x = noise(i, 7) % W;
            let y = 53 + noise(i, 8) % 34;
            for k in 0..8 {
                let u = x + noise(k, i) % 46;
                let v = y + noise(i, k) % 6;
                self.rect(
                    u,
                    v,
                    noise(k, 3) % 22 + 5,
                    1 + noise(i, 5) % 2,
                    if k < 5 { 0xec8b7d } else { 0xffb882 },
                )
            }
        }
        // Snowfields and split ridges of a stratovolcano.
        let peak = 361;
        for x in 231..W {
            let d = (x - peak).abs();
            let mut y = 27 + (d.min(38) * 8 / 10) + (d - 38).max(0) * 4 / 10 + noise(x / 3, 4) % 3;
            if x > peak + 10 && x < peak + 22 {
                y -= 4
            }
            let side = if x < peak { 1 } else { -1 };
            for v in y..WATER {
                let ridge = (x + side * (v - y) / 2 + noise(x / 4, v / 4) % 4).rem_euclid(16);
                let snow = v - y < (27 - d / 3).max(0) + ridge / 2;
                let shade = x > peak - (v - 27) / 5 || ridge < 4;
                let c = match (snow, shade) {
                    (true, false) => 0xffe6c5,
                    (true, true) => 0xc694aa,
                    (false, false) => 0x996083,
                    _ => 0x584977,
                };
                self.p(x, v, c)
            }
        }
        for (i, (base, col)) in [(91, 0x805076), (99, 0x493e67), (107, 0x233653)]
            .into_iter()
            .enumerate()
        {
            for x in 0..W {
                let a = (x - 266).abs();
                let v = base - a / (9 + i as i32 * 2)
                    + ((x as f64 * 0.043 + i as f64 * 3.).sin() * 4.) as i32
                    - noise(x / 4, base) % 3;
                self.rect(x, v, 1, WATER - v, col);
                if i > 0 && x % 3 == 0 {
                    self.pine(x, v + 4, 6 + noise(x, base) % 7, col, col)
                }
            }
        }
        for i in 0..85 {
            let x = noise(i, 12) % W;
            let h = (x - 268).abs() / 8 + noise(i, 11) % 15 - 4;
            if h > 8 {
                self.pine(x, 107, h, 0x132e45, 0x254458)
            }
        }
        self.rect(0, 105, W, 2, 0x142b42);
        for i in 0..5 {
            let x = 257 + i * 10;
            let y = 37 + noise(i, 87) % 10;
            self.line(x - 3, y, x, y + 2, INK);
            self.line(x, y + 2, x + 3, y - 1, INK)
        }
        self.title();
    }
    fn water(&mut self, frame: i32) {
        for y in WATER..H {
            let depth = y - WATER;
            for x in 0..W {
                let wave = noise(x / 9, y);
                let shift = ((wave + frame / 2) % 8 - 4) * (1 + depth / 20);
                let reflection = self.get(x + shift, WATER - 1 - depth * 2 / 3);
                let blue = mix(0x43748b, 0x122e49, depth / 3, 27);
                let mut c = mix(blue, reflection, if wave % 5 == 0 { 4 } else { 6 }, 10);
                if (x - 271 + shift).abs() < 10 + depth / 5 && wave % 5 < 3 {
                    c = if wave % 2 == 0 { 0xffc069 } else { 0xef8462 }
                }
                self.p(x, y, c)
            }
        }
        for i in 0..500 {
            let x = noise(i, 9) % W;
            let y = 109 + noise(i, 15) % 80;
            let c = if (x - 271).abs() < 35 {
                LIGHT
            } else {
                0x8bb8ba
            };
            if (frame / 2 + i) % 8 < 5 {
                self.rect(x, y, noise(i, 12) % 9 + 1, 1, mix(self.get(x, y), c, 5, 9))
            }
        }
    }
    fn activity(&mut self, a: &crate::activity::Activity, salt: i32, f: i32) {
        use crate::activity::Kind::*;
        if a.events.is_empty() {
            return;
        }
        // A single seed ties every visible pattern to the complete event set.
        for i in 0..(1 + a.count(&[Push, Delete, Other]).min(16) as i32) {
            let x = 20 + noise(i, salt) % 440;
            let y = 114 + noise(salt, i) % 71;
            let phase = (f + 3 * i) % 16;
            let color = mix(0xffdd9f, self.get(x, y), phase, 16);
            self.rect(x - phase, y, 3 + phase / 3, 1, color);
            self.rect(x + phase, y, 3 + phase / 3, 1, color);
            self.rect(x - phase / 2, y + 2, phase, 1, color);
        }
        for i in 0..a.count(&[Star, Public]).min(10) as i32 * 3 {
            let x = 24 + noise(salt, i + 20) % 432;
            let y = 73 + noise(i + 20, salt) % 33 + ((f + i * 3) % 16 - 8).abs() / 3;
            let glow = ((f + i * 5) % 16 - 8).abs();
            if glow < 6 {
                self.oval(x, y, 3, 3, mix(self.get(x, y), 0xfcc95a, 3, 12));
                self.oval(x, y, 1, 1, 0xffdd74);
                self.p(x, y, 0xffffd4);
            }
        }
        for i in 0..a.count(&[Issue, Comment, Discussion]).min(6) as i32 * 26 {
            let x = (noise(i + 50, salt) + W - f) % W;
            let y = (noise(salt, i + 50) + f * 12) % H;
            if y < 52 && x < 255 {
                continue;
            }
            let c = mix(self.get(x, y), 0xbee6fa, 4, 10);
            self.line(x, y, x - 1, y + 4, c);
        }
        for i in 0..a.cover() as i32 * 2 {
            let x = 45 + noise(i + 100, salt) % 390;
            let y = 176 + noise(salt, i + 100) % 14;
            self.oval(x, y, 8, 2, 0x154347);
            self.rect(x - 5, y - 1, 10, 1, 0x83b366);
            self.rect(x - 2, y - 4, 5, 3, 0xff9b97);
            self.rect(x - 1, y - 5, 3, 3, LIGHT);
        }
        if a.bonus() > 0 && f < 10 {
            let x = 304 + salt % 98 - 6 * f;
            let y = 4 + 3 * f;
            for i in 0..12 {
                self.line(
                    x + i * 2,
                    y - i,
                    x + i * 2 + 1,
                    y - i,
                    mix(LIGHT, self.get(x + i * 2, y - i), i, 12),
                )
            }
            self.rect(x - 1, y - 1, 3, 3, LIGHT);
        }
    }
    fn shore(&mut self, season: usize) {
        let leaf = [0x689652, 0x4a885a, 0xcc6436, 0x9aaebe][season];
        for (x, h) in [
            (3, 128),
            (19, 89),
            (35, 45),
            (477, 122),
            (455, 77),
            (431, 45),
        ] {
            self.pine(x, 116, h, INK, 0x23505a);
        }
        for side in [0, 1] {
            for i in 0..96 {
                let x = if side == 0 { i } else { W - 1 - i };
                let y = H - 20 + i / 4 + noise(i, 9) % 4;
                self.rect(x, y, 1, H - y, INK);
                if i < 55 || i % 3 == 0 {
                    let h = noise(i, 73) % ((66 - i).max(9)) + 6;
                    let tip = x + noise(i, 3) % 13 - 6;
                    self.line(x, y, tip, y - h, if i % 3 == 0 { leaf } else { 0x154347 });
                    if i % 7 == 0 {
                        self.rect(tip - 1, y - h - 6, 3, 8, 0xa95031);
                        self.rect(tip, y - h - 6, 1, 5, 0xffb958)
                    }
                }
            }
        }
        for i in 0..26 {
            let x = noise(i, 3) % W;
            let y = 174 + noise(i, 23) % 18;
            self.oval(x, y, 3 + noise(i, 19) % 7, 2, 0x12383c);
            self.rect(x - 3, y - 1, 6, 1, leaf);
            if i % 5 == 0 {
                self.rect(x - 1, y - 4, 3, 3, 0xffa7a3);
                self.rect(x - 2, y - 2, 5, 1, LIGHT)
            }
        }
    }
    fn duck(&mut self, d: &Duck, day: u32, x: i32, y: i32, f: i32, dir: i32) {
        let genes = d.birth.genes;
        let plumage = [
            0x168164, 0xda5031, 0x7064bd, 0x8aa83f, 0x2787c2, 0xbc458a, 0xffb932, 0x93c7be,
        ][genes[0] as usize % 8];
        let wing = [0x9d6748, 0x537f91, 0xedb05c, 0x74548b][genes[2] as usize % 4];
        let phase = (f + d.birth.id as i32) % 16;
        let bob = i32::from(phase < 6);
        let stage = d.stage(day);
        self.oval(x, y + 1, 13, 2, 0x17293f);
        self.rect(x - 14, y + 2, 7 + phase % 3, 1, 0x95c8c5);
        self.rect(x + 6, y + 2, 8, 1, 0x95c8c5);
        if stage == "Egg" {
            self.oval(x, y - 3 + bob, 5, 7, INK);
            self.oval(x, y - 3 + bob, 4, 6, LIGHT);
            self.rect(x, y - 6 + bob, 2, 2, plumage);
            self.rect(x - 3, y - 3 + bob, 2, 2, plumage);
            self.rect(x - 8, y - 1, 17, 3, 0x874e33);
            self.rect(x - 6, y - 1, 12, 1, 0xedb05c);
            return;
        }
        let small = stage == "Duckling";
        let (w, h, r) = if small { (7, 4, 4) } else { (11, 6, 6) };
        let v = y - h + 1 + bob;
        let u = x + dir * (w - 3);
        let t = v - r - 1;
        self.line(x - dir * (w + 2), v - 3, x - dir * (w - 2), v + 2, INK);
        self.oval(x, v, w, h, INK);
        self.oval(x, v, w - 1, h - 1, if small { 0xfbc55e } else { 0xffe6bb });
        self.oval(x - dir * 2, v, w - 4, h - 2, wing);
        self.rect(x - dir * 2 - 2, v - 2, 5, 1, 0xfedea0);
        if !small {
            self.rect(x - dir * 2 - 4, v + 2, 9, 1, mix(wing, INK, 1, 2));
            for i in 0..3 {
                self.line(x - dir * (2 * i), v, x - dir * (2 * i + 1), v + 1, 0xffd592);
            }
        }
        self.oval(u, t, r + 1, r + 1, INK);
        self.oval(u, t, r, r, plumage);
        self.rect(u - r + 2, t - r + 1, r, 1, mix(plumage, LIGHT, 1, 2));
        let crest = genes[1] % 4;
        for k in 0..crest as i32 {
            self.line(
                u - dir * k,
                t - r + 1,
                u - dir * (k + 2),
                t - r - 2 - k % 2,
                INK,
            );
            self.p(u - dir * (k + 2), t - r - 2 - k % 2, LIGHT)
        }
        for i in -r + 1..r {
            let edge = (r * r - i * i) as f64;
            let h = edge.sqrt() as i32;
            if h > 1 {
                self.p(u + i, t + h, mix(plumage, INK, 2, 5));
                self.p(u + i, t - h, mix(plumage, LIGHT, 1, 3));
            }
        }
        self.rect(u - dir * 3 - 1, t + 1, 3, 1, 0xf9b77b);
        let eye = u + dir * (r - 4);
        self.rect(eye - 1, t - 2, 3, if phase == 12 { 1 } else { 3 }, INK);
        if phase != 12 {
            self.p(eye, t - 2, 0xffffff)
        }
        let bill = if dir == 1 { u + r - 1 } else { u - r - 4 };
        self.rect(bill - 1, t + 1, 7, 4, INK);
        self.rect(bill, t + 1, 5, 2, 0xffa32e);
        self.rect(bill, t + 1, 4, 1, 0xffd655);
        self.rect(x - w + 1, y + 1, 2 * w - 2, 1, 0x437695);
        for z in 0..4 {
            let a = x - 5 + noise(z, phase / 4) % 5;
            self.rect(
                a,
                y + 3 + 2 * z,
                9 - z,
                1,
                mix(self.get(a, y + 3 + 2 * z), plumage, 4, 10),
            )
        }
    }
}
pub fn gif(w: &World) -> Result<Vec<u8>> {
    let season = (w.day() / 12 % 4) as usize;
    let mut bg = Canvas(vec![0; (W * H) as usize]);
    bg.scenery(season);
    let mut bytes = Vec::new();
    let mut colors = std::collections::BTreeMap::new();
    let mut palette = Vec::new();
    // A shared palette keeps colors stable as the water moves.
    let mut frames = vec![];
    let mut residents: Vec<_> = w.living.iter().copied().collect();
    residents.sort_by_key(|&i| {
        (
            i != 0,
            w.ducks[i].born != w.day(),
            noise(i as i32, w.day() as i32),
        )
    });
    residents.truncate(11);
    residents.sort_by_key(|&i| w.ducks[i].habitat(w.day()));
    let slots = [
        (67, 123),
        (153, 120),
        (215, 126),
        (320, 120),
        (399, 126),
        (105, 144),
        (183, 148),
        (276, 142),
        (364, 148),
        (74, 168),
        (138, 172),
        (232, 169),
        (324, 175),
        (389, 168),
    ];
    let activity = w.days.last().and_then(|day| day.activity.as_ref());
    let salt = activity.map_or(0, |a| (a.seed() % 1000000) as i32);
    for f in 0..16 {
        let mut c = Canvas(bg.0.clone());
        c.water(f);
        if let Some(a) = activity {
            c.activity(a, salt, f);
        }
        for (j, &id) in residents.iter().enumerate() {
            let slot = if residents.len() == 1 {
                7
            } else {
                j * 13 / (residents.len() - 1)
            };
            let (x, y) = slots[slot];
            let shift = 4 - ((f + j as i32 * 3) % 16 - 8).abs();
            c.duck(
                &w.ducks[id],
                w.day(),
                x + shift,
                y,
                f,
                if (j + id) % 3 == 0 { -1 } else { 1 },
            );
        }
        c.shore(season);
        frames.push(c.0)
    }
    // Preserve rare sprite details before quantizing the reflected sky.
    let mut counts = std::collections::BTreeMap::<u32, usize>::new();
    for &rgb in &frames[0] {
        *counts.entry(rgb).or_default() += 1;
    }
    for c in [
        0xffffff, 0xf9b77b, 0xffa32e, 0xffd655, 0xffd592, 0xfedea0, 0xffe6bb, 0xedb05c, 0x874e33,
        0x168164, 0xda5031, 0x7064bd, 0x8aa83f, 0x2787c2, 0xbc458a, 0xffb932, 0x93c7be,
    ] {
        for shade in [c, mix(c, INK, 2, 5), mix(c, LIGHT, 1, 3)] {
            counts.insert(shade, 10000);
        }
    }
    let mut common: Vec<_> = counts.into_iter().collect();
    common.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    for (i, (rgb, _)) in common.iter().take(255).enumerate() {
        colors.insert(*rgb, i as u8);
        palette.extend_from_slice(&rgb.to_be_bytes()[1..]);
    }
    palette.resize(768, 0);
    let mut previous: Vec<u8> = Vec::new();
    {
        let mut enc = Encoder::new(&mut bytes, (W * 2) as u16, (H * 2) as u16, &palette)?;
        enc.set_repeat(Repeat::Infinite)?;
        for pixels in frames {
            let mut buf = Vec::with_capacity((W * H * 4) as usize);
            for row in pixels.chunks(W as usize) {
                let start = buf.len();
                for &rgb in row {
                    let idx = *colors.entry(rgb).or_insert_with(|| {
                        common
                            .iter()
                            .take(255)
                            .enumerate()
                            .min_by_key(|&(_, &(c, _))| {
                                [0, 8, 16]
                                    .iter()
                                    .map(|&s| {
                                        (((rgb >> s) & 255) as i32 - ((c >> s) & 255) as i32).pow(2)
                                    })
                                    .sum::<i32>()
                            })
                            .unwrap()
                            .0 as u8
                    });
                    buf.extend_from_slice(&[idx, idx]);
                }
                buf.extend_from_within(start..);
            }
            // Delta frames leave unchanged pixels transparent.
            let delta = !previous.is_empty();
            let next = buf.clone();
            for (pixel, old) in buf.iter_mut().zip(previous.iter()) {
                if pixel == old {
                    *pixel = 255;
                }
            }
            previous = next;
            enc.write_frame(&Frame {
                dispose: gif::DisposalMethod::Keep,
                transparent: delta.then_some(255),
                width: (W * 2) as u16,
                height: (H * 2) as u16,
                delay: 15,
                buffer: Cow::Owned(buf),
                ..Frame::default()
            })?;
        }
    }
    Ok(bytes)
}
