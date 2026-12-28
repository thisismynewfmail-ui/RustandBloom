//! The face painter.
//!
//! A face is repainted from parameters whenever it changes: sclera, iris, lids,
//! lashes, brows, mouth, then whatever life has done to it. The canvas is 52x52,
//! four texels to the body's one, so eyes can move smoothly while the skin keeps
//! the chunky grain of the rest of the body.

use super::tone;
use crate::color::{Canvas, Ramp, Rgb};
use crate::rng::hash01;
use serde::{Deserialize, Serialize};

pub const FACE: i32 = 52;

/// Fixed features: bone structure, colouring, make-up, marks.
#[derive(Clone, Debug)]
pub struct FaceLook {
    pub skin: Rgb,
    pub hair: Rgb,
    pub iris: [Rgb; 2],
    pub male: bool,
    pub age: f32,
    /// eye size multipliers and placement, in canvas texels
    pub eye_w: f32,
    pub eye_h: f32,
    pub eye_gap: f32,
    pub tilt: f32,
    pub lash: f32,
    pub brow: f32,
    pub arch: f32,
    pub nose: f32,
    pub lip: f32,
    pub freckle: f32,
    /// 0 none .. 1 heavy
    pub liner: f32,
    pub shadow: Option<Rgb>,
    pub lipstick: Option<Rgb>,
    pub stubble: f32,
    pub mole: Option<(i32, i32)>,
    /// wounds and scars on the front of the head
    pub marks: Vec<super::build::Mark>,
    pub seed: u64,
    /// a face that was made: then all the rest of this is somebody else's business (`droid::visage`)
    pub mask: Option<Box<crate::droid::visage::Mask>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glint {
    Normal,
    Heart,
    /// Dazed, concussed.
    Swirl,
    /// Dead or dissociated: no light in there.
    None,
}

/// Everything about a face that can change from one frame to the next.
/// Index 0 is the person's right eye (left on the canvas).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FaceState {
    /// -1..1, positive x is toward the viewer's right, positive y up
    pub gaze: [[f32; 2]; 2],
    /// upper lid: 0 shut, 1 relaxed, 1.25 wide
    pub lid: [f32; 2],
    /// lower lid raise: 0 .. 1
    pub squint: [f32; 2],
    /// brow raise, -1 .. 1
    pub brow: [f32; 2],
    /// brow inner end: -1 worried (inner up) .. 1 angry (inner down)
    pub furrow: [f32; 2],
    pub pupil: [f32; 2],
    /// -1 frown .. 1 smile
    pub smile: f32,
    pub open: f32,
    /// 0 .. 1 wide mouth
    pub wide: f32,
    /// clenched or bared
    pub teeth: f32,
    pub smirk: f32,
    pub blush: f32,
    pub tears: f32,
    pub sweat: f32,
    pub pallor: f32,
    /// Blue lips: blood oxygen is failing.
    pub cyanosis: f32,
    pub jaundice: f32,
    pub tired: f32,
    pub dirt: f32,
    /// Periorbital bruising
    pub bruise: [f32; 2],
    /// 1 when the eye itself is destroyed: lid shut, sunken, bloody
    pub ruined: [f32; 2],
    pub nosebleed: f32,
    pub mouth_blood: f32,
    pub glint: Glint,
    /// Drives tear and sweat drops.
    pub clock: f32,
    /// how far there is any current behind it, for whoever runs on that: 0 dark .. 1, and 2 is a good deal more than there ought to
    /// be. Everybody else is always 1
    #[serde(default = "lit")]
    pub power: f32,
}
fn lit() -> f32 {
    1.0
}

impl Default for FaceState {
    fn default() -> Self {
        FaceState {
            gaze: [[0.0; 2]; 2],
            lid: [1.0; 2],
            squint: [0.0; 2],
            brow: [0.0; 2],
            furrow: [0.0; 2],
            pupil: [0.5; 2],
            smile: 0.12,
            open: 0.0,
            wide: 0.3,
            teeth: 0.0,
            smirk: 0.0,
            blush: 0.0,
            tears: 0.0,
            sweat: 0.0,
            pallor: 0.0,
            cyanosis: 0.0,
            jaundice: 0.0,
            tired: 0.0,
            dirt: 0.0,
            bruise: [0.0; 2],
            ruined: [0.0; 2],
            nosebleed: 0.0,
            mouth_blood: 0.0,
            glint: Glint::Normal,
            clock: 0.0,
            power: 1.0,
        }
    }
}

impl FaceState {
    /// Quantised so that invisible changes do not trigger a repaint.
    pub fn key(&self) -> u64 {
        let mut h = 0u64;
        let mut f = |v: f32, q: f32| h = crate::rng::splitmix(h ^ ((v * q).round() as i64 as u64));
        for i in 0..2 {
            f(self.gaze[i][0], 9.0);
            f(self.gaze[i][1], 7.0);
            f(self.lid[i], 11.0);
            f(self.squint[i], 6.0);
            f(self.brow[i], 5.0);
            f(self.furrow[i], 5.0);
            f(self.pupil[i], 5.0);
            f(self.bruise[i], 5.0);
            f(self.ruined[i], 3.0);
        }
        for v in [
            self.smile, self.open, self.wide, self.teeth, self.smirk, self.blush, self.pallor, self.cyanosis,
            self.jaundice, self.tired, self.dirt, self.nosebleed, self.mouth_blood,
        ] {
            f(v, 7.0);
        }
        f(self.glint as u8 as f32, 1.0);
        if self.tears > 0.05 || self.sweat > 0.05 {
            f(self.clock, 8.0);
            f(self.tears, 5.0);
            f(self.sweat, 5.0);
        }
        if self.power < 0.995 || self.power > 1.005 {
            f(self.power, 9.0);
        }
        h
    }
}

/// Whatever is lit on a face goes down with the current, and what is only painted there stays as it is.
fn dimmed(mut c: Canvas, power: f32) -> Canvas {
    for p in &mut c.px {
        // (what shines by itself is marked in alpha, and so is what is only lit from behind: `person.gdshader`)
        if (210..252).contains(&p[3]) {
            let k = 0.10 + 0.90 * power;
            *p = [(p[0] as f32 * k) as u8, (p[1] as f32 * k) as u8, (p[2] as f32 * k) as u8, if power < 0.12 { 255 } else { p[3] }];
        }
    }
    c
}
/// And when there is more of it than it was wired for, whatever is lit on it is white. There is no colour in it any more, nor anybody
/// looking out: only the lamp. `k` 0..1.
fn burnt(mut c: Canvas, k: f32) -> Canvas {
    let k = k.clamp(0.0, 1.0);
    for p in &mut c.px {
        if (210..252).contains(&p[3]) {
            let to = |v: u8, w: f32| (v as f32 + (w - v as f32) * (k * 1.25).min(1.0)) as u8;
            *p = [to(p[0], 250.0), to(p[1], 253.0), to(p[2], 255.0), if k > 0.2 { super::paint::GLOW } else { p[3] }];
        }
    }
    c
}

/// Broad tonal blocks, an eighth of the head each, the way a good hand-made skin is
/// shaded: warm in the hair's shadow, rosy at the cheeks, never speckled.
fn skin_block(look: &FaceLook, sk: &Ramp, bx: i32, by: i32) -> Rgb {
    let side = (bx * 2 - 7).abs(); // 1 centre .. 7 edge
    let mut c = sk.at(3);
    let rosy = sk.at(3).mix(Rgb::hex(0xE08A7E), 0.16);
    if by <= 1 {
        c = sk.at(3).mix(sk.at(2), 0.55);
    } else if by == 2 {
        c = sk.at(3).mix(sk.at(2), 0.22);
    } else if by >= 6 && side >= 5 {
        c = rosy;
    } else if by == 7 {
        c = sk.at(3).mix(sk.at(2), 0.32);
    } else if by >= 3 && side <= 1 {
        c = sk.at(3).mix(sk.at(4), 0.35);
    }
    if side == 7 && by < 6 {
        c = c.mix(sk.at(2), 0.25);
    }
    let n = hash01(look.seed, &[bx as i64, by as i64, 3]) - 0.5;
    c.mix(if n > 0.0 { sk.at(4) } else { sk.at(2) }, n.abs() * 0.16)
}

pub fn paint(look: &FaceLook, st: &FaceState) -> Canvas {
    if let Some(m) = &look.mask {
        let c = crate::droid::visage::paint(m, st);
        return if st.power < 0.995 { dimmed(c, st.power) } else if st.power > 1.005 { burnt(c, st.power - 1.0) } else { c };
    }
    let mut c = Canvas::new(FACE, FACE);
    let mut base = look.skin;
    base = base.mix(Rgb::hex(0xDCD6CF), st.pallor * 0.55);
    base = base.mix(Rgb::hex(0xB9BBD0), st.cyanosis * 0.35);
    base = base.mix(Rgb::hex(0xE0C36A), st.jaundice * 0.35);
    let sk = tone::skin_ramp(base);
    let old = ((look.age - 45.0) / 35.0).clamp(0.0, 1.0);

    // (eight blocks by eight, each of them mixed once)
    let blocks: [[Rgb; 8]; 8] = std::array::from_fn(|y| std::array::from_fn(|x| skin_block(look, &sk, x as i32, y as i32)));
    for y in 0..FACE {
        for x in 0..FACE {
            c.set(x, y, blocks[(y * 8 / FACE) as usize][(x * 8 / FACE) as usize]);
        }
    }
    cheeks(&mut c, look, st);
    // (under the eyes and the mouth, not over them)
    for m in &look.marks {
        super::build::on_face(&mut c, m);
    }

    // a whisper of a nose
    let na = 0.30 + 0.16 * look.nose.clamp(-1.0, 2.0) + if look.male { 0.12 } else { 0.0 };
    for x in 25..27 {
        c.over(x, 41, sk.at(1), na);
    }

    for i in 0..2 {
        eye(&mut c, look, st, i, &sk, old);
    }
    mouth(&mut c, look, st, &sk, old);
    if look.stubble > 0.05 {
        // follows the jaw: high at the edges, a soft curve under the mouth
        for y in 38..FACE {
            for x in 0..FACE {
                let u = (x as f32 + 0.5 - 26.0).abs() / 26.0;
                let line = 49.5 - 9.5 * u.powf(1.7);
                let d = ((y as f32 - line) / 2.5).clamp(0.0, 1.0);
                let lip = ((x as f32 - 25.5) / 7.5).powi(2) + ((y as f32 - 47.0) / 3.2).powi(2) < 1.0;
                if d > 0.0 && !lip {
                    c.over(x, y, look.hair.scale(0.8), (0.06 + 0.30 * look.stubble) * d);
                }
            }
        }
    }
    if let Some((x, y)) = look.mole {
        c.set(x, y, Rgb::hex(0x5A3228));
    }
    grime(&mut c, look, st);
    c
}

fn cheeks(c: &mut Canvas, look: &FaceLook, st: &FaceState) {
    let warm = if look.male { 0.04 } else { 0.13 };
    let a = warm + 0.62 * st.blush;
    for side in 0..2 {
        // soft lozenge built from 2x1 texel steps
        for (row, (x0, x1, k)) in [(3, 9, 0.6f32), (1, 11, 1.0), (1, 11, 1.0), (3, 9, 0.6)].into_iter().enumerate() {
            for x in x0..x1 {
                let px = if side == 0 { x + 2 } else { FACE - 1 - x - 2 };
                c.over(px, 43 + row as i32, Rgb::hex(0xEE7568), a * k);
            }
        }
        if st.blush > 0.55 {
            for i in 0..3 {
                for k in 0..2 {
                    let x = 5 + i * 3 - k;
                    let px = if side == 0 { x + 2 } else { FACE - 1 - x - 2 };
                    c.over(px, 44 + k, Rgb::hex(0xC9443F), 0.6);
                }
            }
        }
    }
    if look.freckle > 0.15 {
        let n = (2.0 + look.freckle * 7.0) as i64;
        for side in 0..2 {
            for i in 0..n {
                let x = (4.0 + 15.0 * hash01(look.seed, &[i, 51])) as i32;
                let y = (42.0 + 4.0 * hash01(look.seed, &[i, 52])) as i32;
                let px = if side == 0 { x } else { FACE - 1 - x };
                c.over(px, y, Rgb::hex(0xB06A44), 0.6);
            }
        }
    }
}

/// Eye geometry in canvas texels, shared by every layer of the eye.
struct EyeBox {
    /// innermost column and outward direction
    x_in: i32,
    s: i32,
    /// columns, inner to outer
    w: i32,
    y_top: i32,
    y_bot: i32,
}
impl EyeBox {
    fn x(&self, k: i32) -> i32 {
        self.x_in + self.s * k
    }
}

fn eye(c: &mut Canvas, look: &FaceLook, st: &FaceState, i: usize, sk: &Ramp, old: f32) {
    let s = if i == 0 { -1 } else { 1 };
    let gap = look.eye_gap.round() as i32;
    let w = (13.0 * look.eye_w).round().clamp(10.0, 15.0) as i32;
    let h = (10.4 * look.eye_h).round().clamp(7.0, 12.0) as i32;
    let y_bot = 43;
    let e = EyeBox { x_in: if s < 0 { 18 - gap } else { 33 + gap }, s, w, y_top: y_bot - h, y_bot };

    let ruined = st.ruined[i];
    let swell = (st.bruise[i] * 0.7).min(0.75);
    let gy = st.gaze[i][1].clamp(-1.0, 1.0);
    // lids travel with the gaze: looking down half-closes the eye
    let follow = if gy < 0.0 { 1.0 + gy * 0.22 } else { 1.0 };
    let lid = (st.lid[i] * (1.0 - swell) * follow).clamp(0.0, 1.3) * if ruined > 0.3 { 0.0 } else { 1.0 };
    let squint = st.squint[i].clamp(0.0, 1.0);

    let shut_row = y_bot - 3;
    let top_row = if lid >= 1.0 {
        e.y_top as f32 - (lid - 1.0) * 7.0
    } else {
        shut_row as f32 + (e.y_top - shut_row) as f32 * lid
    };
    let closed = lid < 0.14;
    // Stepped slope of the lash bar: genes tilt it, moods tilt it further.
    let slope = -look.tilt * 0.9 - st.furrow[i].max(0.0) * 4.6 - st.furrow[i].min(0.0) * 3.8;
    let bend = if closed { if st.smile > 0.3 { -2.6 } else { 1.1 } } else { 0.0 };
    let col_off = |k: i32| -> i32 {
        let u = (k as f32 + 0.5) / w as f32;
        let arc = 1.0 - (2.0 * u - 1.0).powi(2);
        (slope * (u - 0.45) + bend * arc).round() as i32
    };
    let top = |k: i32| (top_row.round() as i32 + col_off(k)).min(y_bot);
    let bot = |k: i32| {
        let u = (k as f32 + 0.5) / w as f32;
        let arc = 1.0 - (2.0 * u - 1.0).powi(2);
        y_bot - (squint * (1.6 + 1.8 * arc)).round() as i32
    };

    bruise(c, look, st, i, &e);

    let lash_c = Rgb::hex(0x211718).mix(look.hair, 0.12);
    let ir = look.iris[i];
    // gradient: deep and cool under the lash, bright and warm at the bottom
    let deep = ir.mix(Rgb::hex(0x14303A), 0.56);
    let mid = ir;
    let lit = ir.shift(0.10, 1.05, 0.0).mix(Rgb::hex(0xD8D27A), 0.20);
    let sc_hi = Rgb::hex(0xE9F1F4).mix(Rgb::hex(0xF0DC86), st.jaundice * 0.7);
    let sc_lo = Rgb::hex(0xA9C6D2).mix(Rgb::hex(0xCFB46A), st.jaundice * 0.6);
    let pink = (st.tears * 0.30 + st.tired * 0.22).min(0.4);

    // iris placement: at rest it sits toward the nose with sclera showing outside
    let iw = (6.9 * look.eye_w.min(1.05)).round() as i32;
    let ih = h + 1;
    let reach = (w - iw) as f32 * 0.5 + 0.9;
    let rest = (w - iw) as f32 * 0.36;
    let gx = st.gaze[i][0].clamp(-1.0, 1.0) * s as f32;
    let k0 = (rest + gx * reach).round() as i32;
    let iy0 = e.y_top + (-gy * 2.6).round() as i32 - if lid > 1.05 { 0 } else { 1 };
    // the iris block in canvas space, left edge
    let ix0 = if s > 0 { e.x(k0) } else { e.x(k0 + iw - 1) };

    if !closed && ruined <= 0.3 {
        for k in 0..w {
            let x = e.x(k);
            let (t, b) = (top(k), bot(k));
            for y in t..b {
                let v = ((y - e.y_top) as f32 / h as f32).clamp(0.0, 1.0);
                let mut col = sc_lo.lerp(sc_hi, (v * 1.35).min(1.0)).lerp(Rgb::hex(0xEDB5AE), pink);
                let (dx, dy) = (x - ix0, y - iy0);
                if (0..iw).contains(&dx) && (0..ih).contains(&dy) {
                    let corner = (dx == 0 || dx == iw - 1) && dy == ih - 1;
                    if !corner {
                        let g = dy as f32 / (ih - 1) as f32;
                        col = if g < 0.5 { deep.lerp(mid, g * 2.0) } else { mid.lerp(lit, g * 2.0 - 1.0) };
                        // pupil: a soft darker core, wide in fear or the dark
                        let pw = 0.8 + st.pupil[i].clamp(0.0, 1.0) * 2.1;
                        let (px, py) = (dx as f32 + 0.5 - iw as f32 * 0.5, dy as f32 + 0.5 - ih as f32 * 0.44);
                        if px.abs() <= pw && py.abs() <= pw * 1.35 {
                            col = col.lerp(Rgb::hex(0x10161A), 0.62);
                        }
                    }
                }
                if y == t {
                    col = col.scale(0.74);
                } else if y == t + 1 {
                    col = col.scale(0.90);
                }
                c.set(x, y, col);
            }
        }
        // light in the eye
        let wht = Rgb::hex(0xF7FFFB);
        let inside = |x: i32, y: i32| {
            let k = (x - e.x_in) * s;
            (0..w).contains(&k) && y > top(k) && y < bot(k)
        };
        let mut dot = |x: i32, y: i32, col: Rgb, a: f32| {
            if inside(x, y) {
                c.over(x, y, col, a);
            }
        };
        let (gx0, gy0) = (ix0 + 1, iy0 + 2);
        match st.glint {
            Glint::Normal => {
                for (dx, dy) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2)] {
                    dot(gx0 + dx, gy0 + dy, wht, 0.97);
                }
                for (dx, dy) in [(3, 5), (4, 5), (4, 4)] {
                    dot(gx0 + dx, gy0 + dy, lit.mix(Rgb::WHITE, 0.55), 0.85);
                }
            }
            Glint::Heart => {
                const H: [&[u8; 5]; 4] = [b"11011", b"11111", b"01110", b"00100"];
                for (dy, r) in H.iter().enumerate() {
                    for (dx, v) in r.iter().enumerate() {
                        if *v == b'1' {
                            dot(gx0 + dx as i32, gy0 + dy as i32, wht, 0.97);
                        }
                    }
                }
            }
            Glint::Swirl => {
                for k in 0..11 {
                    let a = k as f32 * 0.85 + st.clock * 3.0;
                    let r = 0.3 + k as f32 * 0.30;
                    let (cx, cy) = (ix0 as f32 + iw as f32 * 0.5, iy0 as f32 + ih as f32 * 0.5);
                    dot((cx + a.cos() * r) as i32, (cy + a.sin() * r) as i32, wht, 0.9);
                }
            }
            Glint::None => {}
        }
    }

    // lid skin where the eye has narrowed, and a soft edge along the lower lid
    if ruined <= 0.3 {
        let lid_c = {
            let b = sk.at(3).mix(sk.at(2), 0.7);
            look.shadow.map_or(b, |m| b.mix(m, 0.5))
        };
        for k in 0..w {
            for y in (e.y_top - 1)..top(k) {
                c.set(e.x(k), y, lid_c);
            }
            if !closed && k > 0 && k < w - 1 {
                c.over(e.x(k), bot(k), sk.at(1), 0.42 + 0.3 * squint);
            }
        }
    }

    // the lash bar
    let thick = if look.male { 2 } else { 3 } + (look.liner > 0.6) as i32;
    let bar = if closed { (thick - 1).max(2) } else { thick };
    for k in -1..=w {
        let t = top(k.clamp(0, w - 1));
        for j in 0..bar {
            // taper the inner end by a texel
            if k == -1 && j != 0 {
                continue;
            }
            c.set(e.x(k), t - 1 - j, lash_c);
        }
    }
    if !look.male && ruined <= 0.3 {
        let t = top(w - 1);
        let long = (1.0 + look.lash).clamp(0.0, 2.6).round() as i32;
        // outer flick steps down and away
        for j in 0..=long {
            c.set(e.x(w + 1), t - 1 + j - 1, lash_c);
        }
        if long > 1 {
            c.set(e.x(w + 2), t + long - 1, lash_c);
            c.set(e.x(w + 2), t + long, lash_c);
        }
        if !closed {
            // the little nub on top of the bar
            let n = w * 2 / 5;
            for k in n..n + 2 {
                c.set(e.x(k), top(k) - 1 - bar, lash_c);
            }
        } else {
            for k in [w / 3, w * 2 / 3, w - 1] {
                c.over(e.x(k), top(k), lash_c, 0.75);
            }
        }
    }
    if let Some(sh) = look.shadow {
        for k in 0..w {
            c.over(e.x(k), top(k) - 1 - bar, sh, 0.45);
            c.over(e.x(k), top(k) - 2 - bar, sh, 0.22);
        }
    }
    // tiredness and age pool under the eye
    let bag = (st.tired * 0.6 + old * 0.42).min(0.8);
    if bag > 0.08 {
        for k in 2..w - 1 {
            c.over(e.x(k), y_bot + 1, Rgb::hex(0x9A5F6E), 0.55 * bag);
        }
    }
    if old > 0.15 {
        for j in 0..(1 + (old * 2.5) as i32) {
            c.over(e.x(w + 1 + j), y_bot - 3 + j, sk.at(1), 0.6 * old + 0.1);
            c.over(e.x(w + 1 + j), y_bot - 7 - j, sk.at(1), 0.4 * old);
        }
    }

    brow(c, look, st, i, &e);
    if ruined > 0.05 {
        wreck(c, look, &e, ruined);
    } else if st.tears > 0.05 {
        weep(c, st, i, &e, bot(w / 2));
    }
}

fn brow(c: &mut Canvas, look: &FaceLook, st: &FaceState, i: usize, e: &EyeBox) {
    let bc = look.hair.mix(Rgb::hex(0x2A1A18), 0.42);
    let wide = (st.lid[i] - 1.0).max(0.0) * 6.0;
    let raise = st.brow[i] * 3.0 + wide;
    let th = (if look.male { 2.6 } else { 1.7 } + 0.4 * look.brow).round().clamp(1.0, 4.0) as i32;
    let (a, b) = (1, e.w - 2);
    let base = e.y_top as f32 - 8.0 - raise;
    for k in a..=b {
        let u = (k - a) as f32 / (b - a) as f32;
        let arch = (1.0 - (u * 2.0 - 1.1).powi(2)).max(0.0) * (0.9 + 0.5 * look.arch).max(0.0);
        let f = st.furrow[i];
        let ang = if f > 0.0 { f * (1.0 - u) * 4.2 - f * 0.6 } else { f * (1.0 - u) * 3.4 - f * 1.2 };
        let y = (base - arch + ang).round() as i32;
        let t = if k == b { (th - 1).max(1) } else { th };
        for j in 0..t {
            c.over(e.x(k), y + j, bc, 0.88);
        }
    }
}

fn mouth(c: &mut Canvas, look: &FaceLook, st: &FaceState, sk: &Ramp, old: f32) {
    let cy = 48;
    let lipc = {
        let nat = sk.at(3).mix(Rgb::hex(0xD0605C), if look.male { 0.24 } else { 0.42 });
        look.lipstick
            .map_or(nat, |l| nat.mix(l, 0.82))
            .mix(Rgb::hex(0x7C82A8), st.cyanosis * 0.8)
            .mix(Rgb::hex(0xC9B0A8), st.pallor * 0.6)
    };
    let line = lipc.mix(Rgb::hex(0x5A2226), 0.66);
    let open = (st.open.clamp(0.0, 1.0) * 6.0).round() as i32;
    let teeth = st.teeth > 0.45;
    let mut hw = (2.4 + st.wide * 2.6 + st.smile.abs() * 0.9).round() as i32;
    if open > 1 && st.wide < 0.25 {
        hw = 2; // a small round "o"
    }
    let hw = hw.clamp(2, 7);
    // rows the corner sits above (negative) or below the middle
    let corner = |j: i32, side: i32| -> i32 {
        let u = j as f32 / (hw - 1).max(1) as f32;
        let k = st.smile + st.smirk * side as f32;
        (-k * 2.4 * u * u).round() as i32
    };
    for side in [-1, 1] {
        for j in 0..hw {
            let x = if side < 0 { 25 - j } else { 26 + j };
            let y = cy + corner(j, side);
            let edge = j == hw - 1;
            if open >= 2 {
                let inset = if edge { 1 } else { 0 };
                let (a, b) = (y - open / 2 + inset, y + (open + 1) / 2 - inset);
                for py in a..=b {
                    let mut col = Rgb::hex(0x6B1C26);
                    if py >= b - (open / 3) && !edge {
                        col = Rgb::hex(0xE07C80);
                    }
                    if (py == a + 1 || (teeth && py == b - 1)) && st.wide > 0.25 && !edge {
                        col = Rgb::hex(0xFBF5EC);
                    }
                    c.set(x, py, col);
                }
                c.set(x, a - 1, line);
                c.over(x, b + 1, line, 0.75);
                if !look.male && j < hw - 1 {
                    c.over(x, b + 2, lipc, 0.6);
                }
            } else if teeth {
                for py in y - 1..=y + 1 {
                    let gapc = if j % 2 == 1 { Rgb::hex(0xDCD0C4) } else { Rgb::hex(0xF7F0E6) };
                    c.set(x, py, if py == y { gapc.scale(0.86) } else { gapc });
                }
                c.set(x, y - 2, line);
                c.set(x, y + 2, line);
                if edge {
                    let ex = x + side;
                    for py in y - 1..=y + 1 {
                        c.set(ex, py, line);
                    }
                }
            } else {
                c.set(x, y, line);
                let full = look.lip > 0.4 || look.lipstick.is_some();
                if !look.male && j <= hw / 2 {
                    c.over(x, y + 1, lipc, if full { 0.95 } else { 0.55 });
                }
                if look.lipstick.is_some() && j <= hw / 2 {
                    c.over(x, y - 1, lipc, 0.85);
                }
            }
        }
        if old > 0.25 {
            let x = if side < 0 { 25 - hw - 2 } else { 26 + hw + 2 };
            for k in 0..3 {
                c.over(x, 43 + k, sk.at(1), 0.55 * old);
            }
        }
        if st.smile > 0.45 {
            // dimple
            let x = if side < 0 { 25 - hw - 1 } else { 26 + hw + 1 };
            c.over(x, cy + corner(hw - 1, side), sk.at(1), 0.6);
        }
    }
    if st.mouth_blood > 0.05 {
        let n = (st.mouth_blood * 7.0) as i32;
        for y in 0..n {
            for x in 0..2 {
                c.set(26 + hw - 3 + x, cy + 1 + y, Rgb::hex(0x8A141B));
            }
        }
    }
}

fn bruise(c: &mut Canvas, look: &FaceLook, st: &FaceState, i: usize, e: &EyeBox) {
    let k = st.bruise[i].max(st.ruined[i] * 0.8);
    if k < 0.05 {
        return;
    }
    for y in e.y_top - 5..=e.y_bot + 4 {
        for j in -3..=e.w + 2 {
            let dx = (j as f32 + 0.5 - e.w as f32 * 0.5) / (e.w as f32 * 0.5 + 3.0);
            let dy = (y as f32 + 0.5 - (e.y_top + e.y_bot) as f32 * 0.5) / ((e.y_bot - e.y_top) as f32 * 0.5 + 5.0);
            let d = dx.abs().powf(2.4) + dy.abs().powf(2.4);
            if d < 1.0 {
                let core = d < 0.62;
                let n = hash01(look.seed, &[(j / 2) as i64, (y / 2) as i64, 17]);
                let col = if core { Rgb::hex(0x75406A) } else { Rgb::hex(0xA8784E) };
                c.over(e.x(j), y, col, k * (if core { 0.62 } else { 0.38 } + 0.12 * n));
            }
        }
    }
}

/// A destroyed eye: lid shut over nothing, clotted, still running.
fn wreck(c: &mut Canvas, look: &FaceLook, e: &EyeBox, k: f32) {
    let (gore, clot, wet) = (Rgb::hex(0x7A1219), Rgb::hex(0x35090D), Rgb::hex(0xB02B2C));
    for y in e.y_top + 2..=e.y_bot {
        for j in 0..e.w {
            let dx = (j as f32 + 0.5 - e.w as f32 * 0.5) / (e.w as f32 * 0.5);
            let dy = (y as f32 + 0.5 - (e.y_top + e.y_bot + 2) as f32 * 0.5) / ((e.y_bot - e.y_top) as f32 * 0.42);
            let n = hash01(look.seed, &[(j / 2) as i64, (y / 2) as i64, 91]);
            let d = dx * dx + dy * dy;
            if d < 0.55 + n * 0.5 {
                let col = if d < 0.22 { clot } else if n > 0.78 { wet } else { gore };
                c.over(e.x(j), y, col, k);
            }
        }
    }
    for r in 0..3i64 {
        let j = 2 + r as i32 * 4;
        let len = ((3.0 + 9.0 * hash01(look.seed, &[r, 92])) * k) as i32;
        for y in 0..len {
            c.set(e.x(j), e.y_bot + y, gore);
            if y < len - 2 {
                c.set(e.x(j + 1), e.y_bot + y, gore.lerp(clot, 0.4));
            }
        }
    }
}

fn weep(c: &mut Canvas, st: &FaceState, i: usize, e: &EyeBox, floor: i32) {
    let water = Rgb::hex(0xDDF3FF);
    for k in 1..e.w - 1 {
        c.over(e.x(k), floor - 1, water, 0.85 * (st.tears * 2.0).min(1.0));
    }
    if st.tears > 0.3 {
        let x = e.x(e.w - 4);
        for y in e.y_bot..FACE {
            c.over(x, y, water, 0.55);
            c.over(x + 1, y, water, 0.35);
        }
        let f = (st.clock * 0.6 + i as f32 * 0.43).fract();
        let y = e.y_bot + (f * f * 9.0) as i32;
        for (dx, dy) in [(0, 0), (0, 1), (1, 1), (-1, 2), (0, 2), (1, 2), (2, 2), (0, 3), (1, 3)] {
            c.over(x + dx, y + dy, Rgb::hex(0xF4FCFF), 0.95);
        }
    }
}

fn grime(c: &mut Canvas, look: &FaceLook, st: &FaceState) {
    if st.nosebleed > 0.05 {
        let n = (st.nosebleed * 5.0).ceil() as i32;
        for y in 0..n {
            c.set(25, 42 + y, Rgb::hex(0x9A1720));
            if y < n - 1 {
                c.set(26, 42 + y, Rgb::hex(0x7E1119));
            }
        }
    }
    if st.sweat > 0.12 {
        let n = 1 + (st.sweat * 2.6) as i64;
        for k in 0..n {
            let x = if k % 2 == 0 { 47 - k as i32 } else { 4 + k as i32 };
            let f = (st.clock * 0.16 + k as f32 * 0.37).fract();
            let y = 22 + k as i32 * 3 + (f * 9.0) as i32;
            for (dx, dy, col) in [
                (0, -1, 0xF4FBFF), (0, 0, 0xF4FBFF), (-1, 1, 0xCDE7F6), (0, 1, 0xF4FBFF), (1, 1, 0xCDE7F6),
                (-1, 2, 0xCDE7F6), (0, 2, 0xCDE7F6), (1, 2, 0xA9CFE6),
            ] {
                c.over(x + dx, y + dy, Rgb::hex(col), 0.92);
            }
        }
    }
    if st.dirt > 0.05 {
        // smudges, not static: a few soft strokes
        let n = (st.dirt * 7.0).ceil() as i64;
        for k in 0..n {
            let (x, y) = ((3.0 + 42.0 * hash01(look.seed, &[k, 81])) as i32, (20.0 + 28.0 * hash01(look.seed, &[k, 82])) as i32);
            let len = 3 + (4.0 * hash01(look.seed, &[k, 83])) as i32;
            for j in 0..len {
                c.over(x + j, y - j / 3, Rgb::hex(0x5A4636), 0.34);
                c.over(x + j, y + 1 - j / 3, Rgb::hex(0x5A4636), 0.22);
            }
        }
    }
}
