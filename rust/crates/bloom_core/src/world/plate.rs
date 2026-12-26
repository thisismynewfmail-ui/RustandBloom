//! Metalwork: the frames, keys, trays and dials the whole interface is built from.
//!
//! A plate is a stack of `Sheet`s, each an outline with straight edges and cut-off corners. Light
//! falls from the upper left: an edge that faces it is bright, one that does not is dark, and
//! metal goes darker from the top of a plate to its foot. Nothing here is a picture; every plate
//! is worked out for the size it is wanted at, in as many pixels as it will be looked at with.
//!
//! To make a new sort of plate, write how its sheets lie in `sheets` and add its name to `KINDS`.

use crate::color::{Canvas, Rgb};
use glam::Vec2;

/// Everything `sheets` knows how to build. `w` and `h` are in units of the page. `t` means
/// something different to each: see there.
pub const KINDS: &[&str] = &[
    "window", "help", "tray", "belt", "strip", "dial", "scope", "well", "inset", "stud", "cap", "cap_hot", "mkey", "mkey_hot", "mkey_on", "mkey_off", "lkey", "lkey_hot", "gkey", "gkey_hot", "gkey_on", "gkey_off", "akey", "akey_hot",
    "rkey", "rkey_hot", "tab", "tab_hot", "tab_on", "bar", "bar_green", "bar_red", "bar_amber", "bar_ice", "lamp", "lamp_red", "lamp_green", "lamp_ice", "slab", "tube", "clock", "dash",
];

/// Where the light is.
const SUN: Vec2 = Vec2::new(-0.42, -0.9075);

type C3 = [f32; 3];
fn of(h: u32) -> C3 {
    let c = Rgb::hex(h);
    [c.0 as f32, c.1 as f32, c.2 as f32]
}
fn mix(a: C3, b: C3, t: f32) -> C3 {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// What a sheet gives off by itself: along its longer side brightest in the middle.
#[derive(Clone, Copy)]
struct Lamp {
    dark: C3,
    glow: C3,
    core: C3,
}

struct Sheet {
    /// clockwise, starting anywhere
    edge: Vec<Vec2>,
    /// cut out of it, clockwise too
    hole: Vec<Vec2>,
    top: C3,
    foot: C3,
    /// how wide the slope at its edges is; `flat` slopes are one tone, others fade inwards
    bevel: f32,
    flat: bool,
    /// how bright and how dark its edges are. Negative: it is sunk and not raised
    hi: f32,
    lo: f32,
    /// light on every edge alike, as on something rounded
    rim: f32,
    /// a dark line round the outside, so wide
    line: f32,
    a: f32,
    lamp: Option<Lamp>,
    /// a bar of light: brighter along the middle, and dimmer towards its right end
    beam: bool,
}

fn sheet(edge: Vec<Vec2>, top: u32, foot: u32) -> Sheet {
    Sheet { edge, hole: vec![], top: of(top), foot: of(foot), bevel: 1.1, flat: true, hi: 0.5, lo: 0.8, rim: 0.0, line: 0.0, a: 1.0, lamp: None, beam: false }
}
impl Sheet {
    fn hole(mut self, h: Vec<Vec2>) -> Sheet {
        self.hole = h;
        self
    }
    fn bevel(mut self, wide: f32, hi: f32, lo: f32) -> Sheet {
        (self.bevel, self.hi, self.lo) = (wide, hi, lo);
        self
    }
    fn plain(mut self) -> Sheet {
        self.bevel = 0.0;
        self
    }
    fn round(mut self, wide: f32, rim: f32) -> Sheet {
        (self.bevel, self.rim, self.flat) = (wide, rim, false);
        self
    }
    fn line(mut self, w: f32) -> Sheet {
        self.line = w;
        self
    }
    fn lamp(mut self, dark: u32, glow: u32, core: u32) -> Sheet {
        self.lamp = Some(Lamp { dark: of(dark), glow: of(glow), core: of(core) });
        self
    }
    fn beam(mut self) -> Sheet {
        self.beam = true;
        self
    }
}

/// A rectangle from one corner to the other with `c` cut off each corner: upper left, upper
/// right, lower right, lower left.
fn cut(x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]) -> Vec<Vec2> {
    let mut o = Vec::with_capacity(8);
    let mut put = |a: Vec2, b: Vec2, c: f32| {
        o.push(a);
        if c > 0.0 {
            o.push(b);
        }
    };
    put(v(x0, y0 + c[0]), v(x0 + c[0], y0), c[0]);
    put(v(x1 - c[1], y0), v(x1, y0 + c[1]), c[1]);
    put(v(x1, y1 - c[2]), v(x1 - c[2], y1), c[2]);
    put(v(x0 + c[3], y1), v(x0, y1 - c[3]), c[3]);
    o
}
fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Vec2> {
    cut(x0, y0, x1, y1, [0.0; 4])
}
/// A figure with `n` equal sides round a point, one of them (or a corner) at the top.
fn ring(c: Vec2, r: f32, n: usize, turn: f32) -> Vec<Vec2> {
    (0..n).map(|i| { let a = (i as f32 + turn) / n as f32 * std::f32::consts::TAU; c + v(a.sin(), -a.cos()) * r }).collect()
}

/// The parts of a window's frame, for whoever draws in it: how thick it is at the left, above, at
/// the right beside the title, at the foot, and at the right below the title.
pub const FRAME: [f32; 5] = [20.0, 16.0, 44.0, 14.0, 20.0];

const RAIL: u32 = 0x787787;
const RAIL_FOOT: u32 = 0x36383E;
const GROOVE: u32 = 0x15171D;
const STEEL: u32 = 0x33353B;
const STEEL_FOOT: u32 = 0x222329;

/// Dark ends of the frame round a window. `t` is how far down the title reaches.
fn window(w: f32, h: f32, t: f32) -> Vec<Sheet> {
    let [l, up, r, dn, thin] = FRAME;
    let c = 13.0f32.min(h * 0.2);
    let (a, b) = ((w * 0.22).clamp(34.0, 96.0), (w * 0.26).clamp(r + 8.0, 112.0));
    let t = t.clamp(40.0, (h - dn - thin - 12.0).max(40.0));
    let step = 5.0;
    let glass = |g: f32| vec![v(l - g, up - g), v(w - r + g, up - g), v(w - r + g, t + g * 0.4), v(w - thin + g, t + (r - thin) + g * 0.4), v(w - thin + g, h - dn + g), v(l - g, h - dn + g)];
    let whole = vec![v(0.0, c), v(c, 0.0), v(a, 0.0), v(a, step), v(w - b, step), v(w - b, 0.0), v(w - c, 0.0), v(w, c), v(w, h - c), v(w - c, h), v(c, h), v(0.0, h - c)];
    let e = 0.7;
    let side = 8.8;
    let inner = vec![
        v(side, c - side + e * 1.4), v(c + e * 0.4, e), v(a - e, e), v(a - e, step + e), v(w - b + e, step + e), v(w - b + e, e), v(w - c - e * 0.4, e), v(w - side, c - side + e * 1.4),
        v(w - side, h - c + side - e * 1.4), v(w - c - e * 0.4, h - e), v(c + e * 0.4, h - e), v(side, h - c + side - e * 1.4),
    ];
    let mut o = vec![
        sheet(whole, GROOVE, 0x0B0C10).hole(glass(0.0)).plain(),
        sheet(vec![v(e, c + e * 0.4), v(side - 1.8, c - side + 1.8 + e * 1.4), v(side - 1.8, h - c + side - 1.8 - e * 1.4), v(e, h - c - e * 0.4)], RAIL, RAIL_FOOT).bevel(1.2, 0.32, 0.4),
        sheet(vec![v(w - side + 1.8, c - side + 1.8 + e * 1.4), v(w - e, c + e * 0.4), v(w - e, h - c - e * 0.4), v(w - side + 1.8, h - c + side - 1.8 - e * 1.4)], RAIL, RAIL_FOOT).bevel(1.2, 0.32, 0.4),
        sheet(inner, 0x73758A, 0x34363C).hole(glass(1.6)).bevel(1.3, 0.62, 0.5),
        // the inner lip of the left side, rounded
        sheet(rect(l - 4.6, up + 4.0, l - 1.9, h - dn - 2.0), 0x9A9FAC, 0x54565B).plain(),
    ];
    // where the title goes
    o.push(sheet(rect(w - r + 6.0, 53.0, w - side - 5.0, t - 5.0), 0x23252F, 0x16171C).bevel(1.0, -0.35, -0.5));
    o.push(sheet(rect(w - r + 7.6, 54.6, w - side - 6.6, t - 6.6), 0x6E7084, 0x50525E).bevel(0.9, 0.25, 0.25));
    // a hinge, and the slot for the lamp
    let (s0, s1) = (t + r - thin + 26.0, h - dn - 34.0);
    if s1 - s0 > 50.0 {
        let s0 = s0.max(s1 - 170.0);
        o.push(sheet(cut(w - side - 7.6, s0 - 13.0, w - 2.0, s0 - 5.0, [0.0, 3.0, 0.0, 0.0]), 0x5C5F6C, 0x3A3C44).bevel(1.2, 0.5, 0.7).line(1.0));
        o.push(sheet(rect(w - 7.0, s0 - 5.0, w - 0.6, s1 + 5.0), 0x101116, 0x0A0B0D).bevel(1.0, -0.3, -0.6));
        o.push(sheet(cut(w - side - 7.6, s1 + 5.0, w - 2.0, s1 + 13.0, [0.0, 0.0, 3.0, 0.0]), 0x4A4C56, 0x33353C).bevel(1.2, 0.5, 0.7).line(1.0));
    }
    o
}

/// Where the lamp in a window's side is: how far down it starts and ends, or nothing if the
/// window is too low to have one.
pub fn lamp_slot(h: f32, t: f32) -> Option<(f32, f32)> {
    let [_, _, r, dn, thin] = FRAME;
    let t = t.clamp(40.0, (h - dn - thin - 12.0).max(40.0));
    let (s0, s1) = (t + r - thin + 26.0, h - dn - 34.0);
    (s1 - s0 > 50.0).then(|| (s0.max(s1 - 170.0), s1))
}

fn key(w: f32, h: f32, top: u32, foot: u32, b: f32, hi: f32, lo: f32) -> Vec<Sheet> {
    vec![sheet(rect(0.0, 0.0, w, h), 0x0A0B0E, 0x07080A).plain(), sheet(rect(0.8, 0.8, w - 0.8, h - 0.8), top, foot).bevel(b, hi, lo)]
}

/// A key of green glass in a sloping frame: the frame's four sides, the glass, and how much of
/// the light it lets through.
fn glass_key(w: f32, h: f32, frame: [u32; 4], face: [u32; 2]) -> Vec<Sheet> {
    let b = 5.0f32.min(h * 0.16).min(w * 0.16).max(2.0);
    let (x1, y1) = (w - 0.5, h - 0.5);
    let side = |p: Vec<Vec2>, c: u32| sheet(p, c, c).plain();
    vec![
        sheet(rect(0.0, 0.0, w, h), 0x001B13, 0x00100B).plain(),
        side(vec![v(0.5, 0.5), v(x1, 0.5), v(x1 - b, 0.5 + b), v(0.5 + b, 0.5 + b)], frame[0]),
        side(vec![v(x1, 0.5), v(x1, y1), v(x1 - b, y1 - b), v(x1 - b, 0.5 + b)], frame[1]),
        side(vec![v(0.5 + b, y1 - b), v(x1 - b, y1 - b), v(x1, y1), v(0.5, y1)], frame[2]),
        side(vec![v(0.5, 0.5), v(0.5 + b, 0.5 + b), v(0.5 + b, y1 - b), v(0.5, y1)], frame[3]),
        // the edge of the glass is in shadow
        sheet(rect(0.5 + b, 0.5 + b, x1 - b, y1 - b), face[0], face[1]).round((h * 0.22).clamp(2.0, 7.0), -0.55).line(0.6),
    ]
}

/// The bar of a gauge, narrower in one place, where the metal holds it.
fn pinch(w: f32, h: f32, g: f32) -> Vec<Vec2> {
    let (a, b, n) = (w * 0.62, w * 0.81, h * 0.24);
    vec![v(g, g), v(a, g), v(a, n + g), v(b, n + g), v(b, g), v(w - g, g), v(w - g, h - g), v(b, h - g), v(b, h - n - g), v(a, h - n - g), v(a, h - g), v(g, h - g)]
}

/// Where the ten slots of a `dial` are: how far out, half as long and half as wide, for a dial of
/// radius 1.
pub const DIAL: [f32; 3] = [0.755, 0.185, 0.052];
/// The screen of a `scope`, half as wide and half as high; and its two slots: how far to the side,
/// half as wide, half as high. For one that is 2 wide.
pub const SCOPE: [f32; 5] = [0.53, 0.76, 0.74, 0.075, 0.42];
/// The glass of a `clock`, for one of radius 1.
pub const CLOCK: f32 = 0.86;

/// How a plate is put together. `t`: how far down a window's title reaches; how wide the tab of
/// a `help` is; on which side a `tray` carries its lamp (-1, 0, 1); how much of the middle of a
/// `dash` is left free on either side.
fn sheets(kind: &str, w: f32, h: f32, t: f32) -> Vec<Sheet> {
    match kind {
        "window" => window(w, h, t),
        "help" => {
            let (tab, up, m) = (t.clamp(20.0, w - 30.0), 15.0, 9.0);
            let whole = vec![v(0.0, 0.0), v(tab, 0.0), v(tab + up, up), v(w, up), v(w, h), v(0.0, h)];
            vec![
                sheet(whole.clone(), 0x4A4954, 0x33333D).round(8.0, 0.42).hole(rect(m, up + m, w - m, h - m)).line(1.0),
                sheet(rect(m, up + m, w - m, h - m), 0x0B0A15, 0x0B0B14).bevel(1.0, -0.5, -0.4),
            ]
        }
        "tray" => {
            // the long bars at the foot of the page
            let c = 8.0f32.min(h * 0.25);
            let (n0, n1) = (w * 0.20, w * 0.32);
            let s = 4.0;
            let hump = 9.0;
            let top = hump;
            let mut up = vec![v(0.0, top + c), v(c, top)];
            let (hx0, hx1) = if t < 0.0 { (c, (w * 0.30).clamp(60.0, 130.0)) } else { (w - (w * 0.30).clamp(60.0, 130.0), w - c) };
            if t < 0.0 {
                up = vec![v(0.0, top + c), v(0.0, top), v(hump, 0.0), v(hx1 - hump, 0.0), v(hx1, top)];
            } else {
                up.extend([v(n0, top), v(n0, top + s), v(n1, top + s), v(n1, top)]);
            }
            if t > 0.0 {
                up.extend([v(hx0, top), v(hx0 + hump, 0.0), v(w - hump, 0.0), v(w, top)]);
            } else {
                if t < 0.0 {
                    up.extend([v(w - n1, top), v(w - n1, top + s), v(w - n0, top + s), v(w - n0, top)]);
                }
                up.push(v(w - c, top));
            }
            up.push(v(w, top + c));
            let mut whole = up;
            whole.extend([v(w, h - c), v(w - c, h), v(w * 0.68, h), v(w * 0.68, h - s), v(w * 0.56, h - s), v(w * 0.56, h), v(c, h), v(0.0, h - c)]);
            let mut o = vec![
                sheet(whole, 0x3A3C43, STEEL_FOOT).bevel(1.4, 0.75, 0.8).line(1.2),
                sheet(rect(3.0, top + 9.5, w - 3.0, h - 8.5), GROOVE, 0x0C0D11).plain(),
                sheet(rect(4.2, top + 11.0, w - 4.2, h - 10.0), 0x2B2D33, STEEL_FOOT).bevel(1.0, 0.35, 0.6),
            ];
            if t != 0.0 {
                o.push(sheet(cut(hx0 + if t < 0.0 { 6.0 } else { hump + 2.0 }, 3.4, hx1 - if t < 0.0 { hump + 2.0 } else { 2.0 }, 7.4, [2.0, 2.0, 0.0, 0.0]), 0x121215, 0x0C0C0E).bevel(0.9, -0.3, -0.5));
            }
            o
        }
        // what is carried in reach: a rack with a lamp at either end
        "belt" => {
            let (c, up, g) = (9.0, 10.0, 122.0f32.min(w * 0.3));
            let whole = vec![
                v(0.0, up + c), v(c, up), v(c + 3.0, up), v(c + 3.0 + up * 0.8, 1.0), v(g - 6.0, 1.0), v(g + up * 0.6, up), v(w - g - up * 0.6, up), v(w - g + 6.0, 1.0), v(w - c - 3.0 - up * 0.8, 1.0), v(w - c - 3.0, up), v(w - c, up), v(w, up + c),
                v(w, h - c), v(w - c, h), v(w * 0.62, h), v(w * 0.62 - 4.0, h - 4.0), v(w * 0.38 + 4.0, h - 4.0), v(w * 0.38, h), v(c, h), v(0.0, h - c),
            ];
            let mut o = vec![
                sheet(whole, 0x5E606D, 0x26282D).bevel(1.4, 0.75, 0.8).line(1.2),
                sheet(cut(5.0, up + 5.0, w - 5.0, h - 7.0, [5.0; 4]), GROOVE, 0x0B0C10).plain(),
                sheet(cut(6.4, up + 6.6, w - 6.4, h - 8.4, [4.4; 4]), 0x34363D, STEEL_FOOT).bevel(1.0, 0.35, 0.6),
            ];
            for x in [18.0, w - 106.0] {
                o.push(sheet(rect(x, 3.0, x + 88.0, 8.8), 0x101013, 0x0A0A0C).bevel(0.9, -0.3, -0.5));
            }
            o
        }
        // a short bar with a hole for something in it
        "strip" => {
            let c = 7.0f32.min(h * 0.3);
            vec![
                sheet(cut(0.0, 0.0, w, h, [c; 4]), 0x4A4D57, STEEL_FOOT).bevel(1.3, 0.8, 0.8).line(1.2),
                sheet(cut(3.6, 3.6, w - 3.6, h - 3.6, [c - 2.0; 4]), 0x08090C, 0x050507).bevel(1.0, -0.4, -0.7),
            ]
        }
        // where the needs are read: ten sides, each with its own slot, and a round of glass in the
        // middle. (`DIAL` says where the slots are)
        "dial" => {
            let c = v(w * 0.5, h * 0.5);
            let r = w * 0.5;
            let deca = |r: f32| ring(c, r, 10, 0.0);
            let mut o = vec![
                sheet(deca(r), 0x7B7D8E, 0x2E3036).hole(ring(c, r * 0.60, 40, 0.5)).bevel(1.6, 0.8, 0.8).line(1.4),
                sheet(deca(r - 5.0), GROOVE, 0x0B0C10).hole(deca(r - 6.8)).plain(),
                sheet(deca(r - 6.8), 0x5C5E6B, 0x2B2D33).hole(ring(c, r * 0.635, 40, 0.5)).bevel(1.2, 0.45, 0.6),
                sheet(ring(c, r * 0.635, 40, 0.5), 0x17181E, 0x0C0D11).hole(ring(c, r * 0.615, 40, 0.5)).plain(),
                sheet(ring(c, r * 0.615, 40, 0.5), 0x8E90A0, 0x4C4E58).hole(ring(c, r * 0.585, 40, 0.5)).bevel(0.9, 0.5, 0.6),
            ];
            let [at, half, thick] = DIAL.map(|q| q * r);
            for i in 0..10 {
                let a = (i as f32 + 0.5) / 10.0 * std::f32::consts::TAU;
                let (out, along) = (v(a.sin(), -a.cos()), v(a.cos(), a.sin()));
                let m = c + out * at;
                let quad = |g: f32| vec![m + out * (thick + g) - along * (half + g), m + out * (thick + g) + along * (half + g), m - out * (thick + g) + along * (half + g), m - out * (thick + g) - along * (half + g)];
                o.push(sheet(quad(1.4), 0x3E4048, 0x24262B).bevel(1.0, 0.4, 0.6));
                o.push(sheet(quad(0.0), 0x050608, 0x030304).plain());
            }
            o
        }
        // eight sides round a tall screen, with a slot to the left of it and one to the right
        "scope" => {
            let c = v(w * 0.5, h * 0.5);
            let r = w * 0.5 / (std::f32::consts::PI / 8.0).cos();
            let oct = |r: f32| ring(c, r, 8, 0.5);
            let [sx, sy, gx, gw, gy] = SCOPE.map(|q| q * w * 0.5);
            let screen = |g: f32| cut(c.x - sx - g, c.y - sy - g, c.x + sx + g, c.y + sy + g, [9.0 + g * 0.6; 4]);
            let mut o = vec![
                sheet(oct(r), 0x7B7D8E, 0x2E3036).hole(screen(0.0)).bevel(1.6, 0.8, 0.8).line(1.4),
                sheet(oct(r - 5.0), GROOVE, 0x0B0C10).hole(oct(r - 6.8)).plain(),
                sheet(oct(r - 6.8), 0x5C5E6B, 0x2B2D33).hole(screen(3.4)).bevel(1.2, 0.45, 0.6),
                sheet(screen(3.4), 0x15161B, 0x0B0C10).hole(screen(1.8)).plain(),
            ];
            for m in [-1.0f32, 1.0] {
                let x = c.x + gx * m;
                o.push(sheet(rect(x - gw - 1.6, c.y - gy - 1.6, x + gw + 1.6, c.y + gy + 1.6), 0x3E4048, 0x24262B).bevel(1.0, 0.4, 0.6));
                o.push(sheet(rect(x - gw, c.y - gy, x + gw, c.y + gy), 0x050608, 0x030304).plain());
            }
            o
        }
        // a round of glass in a ring of metal, held by six screws: for a hand that goes round
        "clock" => {
            let c = v(w * 0.5, h * 0.5);
            let r = w * 0.5;
            let round = |k: f32| ring(c, r * k, 56, 0.5);
            let mut o = vec![
                sheet(ring(c, r, 56, 0.5), 0x7B7D8E, 0x2E3036).hole(round(CLOCK + 0.02)).bevel(1.6, 0.8, 0.8).line(1.4),
                sheet(ring(c, r - 4.0, 56, 0.5), GROOVE, 0x0B0C10).hole(ring(c, r - 5.4, 56, 0.5)).plain(),
                sheet(ring(c, r - 5.4, 56, 0.5), 0x5C5E6B, 0x2B2D33).hole(round(CLOCK + 0.035)).bevel(1.2, 0.45, 0.6),
                sheet(round(CLOCK + 0.035), 0x17181E, 0x0C0D11).hole(round(CLOCK + 0.02)).plain(),
                sheet(round(CLOCK + 0.02), 0x8E90A0, 0x4C4E58).hole(round(CLOCK)).bevel(0.9, 0.5, 0.6),
            ];
            for i in 0..6 {
                let d = Vec2::from_angle((i as f32 + 0.5) / 6.0 * std::f32::consts::TAU) * (r * (1.0 + CLOCK) * 0.5 - 0.6);
                o.push(sheet(ring(c + d, 2.6, 12, 0.5), 0x17181D, 0x101115).plain());
                o.push(sheet(ring(c + d, 1.9, 12, 0.5), 0x8C8F9E, 0x565862).bevel(0.7, 0.5, 0.6));
            }
            o
        }
        // what it is let into: long, low, cut off at the upper corners, with a pane of glass either side
        "dash" => {
            let c = 16.0f32.min(h * 0.3);
            let e = 9.0;
            let pane = |x0: f32, x1: f32, g: f32| cut(x0 - g, e - g, x1 + g, h - e + g, [5.0 + g * 0.6; 4]);
            let (a, b) = (e + 5.0, w * 0.5 - t);
            let mut o = vec![
                sheet(cut(0.0, 0.0, w, h, [c, c, 5.0, 5.0]), 0x7B7D8E, 0x2E3036).bevel(1.6, 0.8, 0.8).line(1.4),
                sheet(cut(3.6, 3.6, w - 3.6, h - 3.6, [c - 1.6, c - 1.6, 4.0, 4.0]), 0x4C4E59, 0x2A2C32).bevel(1.1, 0.4, 0.6),
            ];
            for (x0, x1) in [(a, b), (w - b, w - a)] {
                o.push(sheet(pane(x0, x1, 2.4), 0x17181E, 0x0C0D11).plain());
                o.push(sheet(pane(x0, x1, 1.2), 0x8E90A0, 0x4C4E58).bevel(0.9, 0.5, 0.6));
                o.push(sheet(pane(x0, x1, 0.0), 0x000000, 0x010203).bevel(1.0, -0.5, -0.4));
            }
            o
        }
        // sunk into a tray, for a picture to lie in
        "well" => vec![sheet(rect(0.0, 0.0, w, h), 0x3C3F46, 0x26282D).bevel(1.0, 0.3, 0.5), sheet(rect(1.6, 1.6, w - 1.6, h - 1.6), 0x141519, 0x1D1F24).bevel(1.6, -0.35, -0.8)],
        // black glass for numbers
        "inset" => vec![sheet(rect(0.0, 0.0, w, h), 0x000000, 0x020202).bevel(1.0, -0.5, -0.4)],
        // a place that is not to be had: a disc turned shut
        "stud" => {
            let (c, r) = (v(w * 0.5, h * 0.5), w.min(h) * 0.41);
            let d = Vec2::from_angle(-0.85);
            let n = v(-d.y, d.x) * (r * 0.09);
            vec![
                sheet(rect(0.0, 0.0, w, h), 0x43454E, 0x2E3036).bevel(1.0, 0.4, 0.6),
                sheet(rect(0.0, h * 0.5 - 0.7, w, h * 0.5 + 0.7), 0x24262C, 0x24262C).plain(),
                sheet(ring(c, r + 1.2, 28, 0.5), 0x16171B, 0x101114).plain(),
                sheet(ring(c, r, 28, 0.5), 0x34363D, 0x25272C).bevel(1.4, 0.4, 0.7),
                sheet(vec![c - d * r * 0.86 - n, c + d * r * 0.86 - n, c + d * r * 0.86 + n, c - d * r * 0.86 + n], 0x15161A, 0x1D1F23).plain(),
            ]
        }
        "cap" => key(w, h, 0x5A5D69, 0x44464F, 2.0, 0.7, 0.9),
        "cap_hot" => key(w, h, 0x7D8190, 0x5E616E, 2.0, 0.8, 0.8),
        "mkey" => key(w, h, 0x2A2D34, 0x212329, 4.5f32.min(h * 0.16), 0.46, 1.0),
        "mkey_hot" => key(w, h, 0x3E424C, 0x30333A, 4.5f32.min(h * 0.16), 0.62, 0.95),
        "mkey_on" => key(w, h, 0x0F4A3A, 0x0A3529, 4.5f32.min(h * 0.16), 0.40, 1.0),
        "mkey_off" => key(w, h, 0x1C1E23, 0x17191D, 4.5f32.min(h * 0.16), 0.16, 0.8),
        "lkey" => key(w, h, 0x7C7E8E, 0x62646F, 2.6, 0.75, 0.75),
        "lkey_hot" => key(w, h, 0xA0A3B4, 0x82859A, 2.6, 0.9, 0.7),
        "gkey" => glass_key(w, h, [0x0BB98A, 0x058661, 0x00492F, 0x047553], [0x00402F, 0x00402F]),
        "gkey_hot" => glass_key(w, h, [0xA8E2F4, 0x6DB6D2, 0x3B7F98, 0x7CC4DC], [0x1B5A63, 0x134A52]),
        "gkey_on" => glass_key(w, h, [0x7CFFDF, 0x12D3A0, 0x068C68, 0x1ADDAA], [0x12B98C, 0x0C9C76]),
        "gkey_off" => glass_key(w, h, [0x0C4A3A, 0x0A3A2E, 0x05261D, 0x083428], [0x00231A, 0x00231A]),
        "akey" => glass_key(w, h, [0xFFC46A, 0xE07E14, 0x9A4A04, 0xF08C1C], [0xC4640C, 0xA85006]),
        "akey_hot" => glass_key(w, h, [0xFFE6B4, 0xFFAE48, 0xC86A10, 0xFFB450], [0xF08A20, 0xD0700E]),
        "rkey" => glass_key(w, h, [0xF0405C, 0xB00C30, 0x5A0216, 0xC41438], [0x5C0418, 0x4A0212]),
        "rkey_hot" => glass_key(w, h, [0xFF8C9C, 0xE82C50, 0x8E0A28, 0xF03C5E], [0x9A0C2C, 0x7E0622]),
        // pages of a window
        "tab" | "tab_hot" | "tab_on" => {
            let c = 8.0f32.min(h * 0.35);
            let (top, foot, hi) = match kind {
                "tab" => (0x2A2D34, 0x1F2127, 0.42),
                "tab_hot" => (0x464A55, 0x33363E, 0.6),
                _ => (0x006247, 0x00412F, 0.55),
            };
            vec![sheet(cut(0.0, 0.0, w, h, [0.0, c, 0.0, 0.0]), 0x08090B, 0x06070A).plain(), sheet(cut(0.8, 0.8, w - 0.8, h, [0.0, c - 0.4, 0.0, 0.0]), top, foot).bevel(1.6, hi, 0.8)]
        }
        "bar" => vec![sheet(rect(0.0, 0.0, w, h), 0x35373E, 0x26282D).plain(), sheet(pinch(w, h, 0.8), 0x061812, 0x04120D).bevel(1.0, -0.4, -0.8)],
        "bar_green" => vec![sheet(pinch(w, h, 0.8), 0x05C294, 0x05C294).plain().beam()],
        "bar_red" => vec![sheet(pinch(w, h, 0.8), 0xE20138, 0xE20138).plain().beam()],
        "bar_amber" => vec![sheet(pinch(w, h, 0.8), 0xF08A18, 0xF08A18).plain().beam()],
        "bar_ice" => vec![sheet(pinch(w, h, 0.8), 0x58B4D4, 0x58B4D4).plain().beam()],
        "lamp" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x3A2412, 0xFF9A1F, 0xFFF4CC)],
        "lamp_red" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x3A0A10, 0xF0143C, 0xFFD8D0)],
        "lamp_green" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x06281E, 0x06D29C, 0xD8FFF0)],
        "lamp_ice" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x0C2230, 0x4FB4E0, 0xE4F8FF)],
        // a plain piece of the same metal
        "slab" => {
            let c = 6.0f32.min(h * 0.3);
            vec![sheet(cut(0.0, 0.0, w, h, [c, c, c, c]), 0x5C5E6B, STEEL).bevel(1.4, 0.7, 0.7).line(1.0)]
        }
        // a glass cylinder between two caps, standing up
        "tube" => {
            let q = 7.0f32.min(h * 0.14);
            vec![
                sheet(rect(2.0, q * 0.6, w - 2.0, h - q * 0.6), 0x0A1512, 0x06100D).round(w * 0.36, 0.22),
                sheet(cut(0.0, 0.0, w, q, [2.0, 2.0, 0.0, 0.0]), 0x80828F, 0x50525C).bevel(1.2, 0.7, 0.7).line(0.8),
                sheet(cut(0.0, h - q, w, h, [0.0, 0.0, 2.0, 2.0]), 0x5A5C66, 0x34363C).bevel(1.2, 0.6, 0.8).line(0.8),
            ]
        }
        _ => vec![sheet(rect(0.0, 0.0, w, h), 0xFF00FF, 0xFF00FF).plain()],
    }
}

/// How far a point is outside an outline (inside: less than nought), and which way is out there.
fn near(q: &[Vec2], p: Vec2) -> (f32, Vec2) {
    let (mut best, mut n, mut inside) = (f32::MAX, Vec2::ZERO, false);
    let mut a = q[q.len() - 1];
    for &b in q {
        let e = b - a;
        let l2 = e.length_squared();
        if l2 > 1e-6 {
            let w = p - a;
            let t = (w.dot(e) / l2).clamp(0.0, 1.0);
            let d = (w - e * t).length_squared();
            if d < best - 1e-4 {
                best = d;
                n = v(e.y, -e.x) / l2.sqrt();
            }
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        a = b;
    }
    (if inside { -best.sqrt() } else { best.sqrt() }, n)
}

/// Soft patches, 0..1.
fn blotch(p: Vec2) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let at = |x: f32, y: f32| crate::rng::hash01(31, &[(i.x + x) as i64, (i.y + y) as i64]);
    let (a, b) = (at(0.0, 0.0) + (at(1.0, 0.0) - at(0.0, 0.0)) * f.x, at(0.0, 1.0) + (at(1.0, 1.0) - at(0.0, 1.0)) * f.x);
    a + (b - a) * f.y
}

/// Lay one sheet on what is there.
fn lay(s: &Sheet, bounds: (Vec2, Vec2), p: Vec2, px: f32, under: &mut (C3, f32)) {
    let (mut d, mut n) = near(&s.edge, p);
    if !s.hole.is_empty() {
        let (e, m) = near(&s.hole, p);
        if -e > d {
            (d, n) = (-e, -m);
        }
    }
    let cover = (0.5 - d * px).clamp(0.0, 1.0) * s.a;
    if s.line > 0.0 && cover < 1.0 && d < s.line {
        // the shadow at its foot
        let k = (1.0 - (d / s.line).max(0.0)) * 0.85;
        let a = under.1 + (1.0 - under.1) * k;
        under.0 = mix([4.0; 3], under.0, under.1 * (1.0 - k) / a.max(1e-3));
        under.1 = a;
    }
    if cover <= 0.0 {
        return;
    }
    let (lo, hi) = bounds;
    let size = (hi - lo).max(Vec2::splat(0.1));
    let u = (p - lo) / size;
    let down = 1.0 - (1.0 - u.y.clamp(0.0, 1.0)).powi(2);
    let mut col = mix(s.top, s.foot, down);
    if let Some(l) = s.lamp {
        let (along, across) = if size.x > size.y { (u.x, u.y) } else { (u.y, u.x) };
        let k = (-((along - 0.5) / 0.27).powi(2)).exp();
        let q = 1.0 - (2.0 * across - 1.0).powi(2);
        col = mix(l.dark, l.glow, (k * 1.35).min(1.0) * (0.55 + 0.45 * q));
        col = mix(col, l.core, soft(0.45, 1.0, k * q));
    } else if s.beam {
        let mid = 1.0 - (2.0 * u.y - 1.0).abs();
        let bright = (1.12 - 0.62 * u.x) * (0.34 + 0.66 * soft(0.0, 0.85, mid));
        col = col.map(|c| (c * bright).min(255.0));
        // the line of light along the middle
        let core = (1.0 - ((p.y - (lo.y + hi.y) * 0.5).abs() - 0.35).max(0.0) * 1.6).clamp(0.0, 1.0);
        col = mix(col, [205.0, 255.0, 238.0].map(|c: f32| c.min(col.iter().sum::<f32>() * 0.55 + 95.0)), core * 0.62);
    }
    if s.bevel > 0.0 {
        let t = (1.0 + d / s.bevel).clamp(0.0, 1.0);
        let t = if s.flat { ((t * s.bevel) * px * 2.0).clamp(0.0, 1.0) } else { t * t };
        let lit = n.dot(SUN) * if s.hi < 0.0 || s.lo < 0.0 { -1.0 } else { 1.0 };
        let (hi, lo) = (s.hi.abs(), s.lo.abs());
        if !s.flat {
            col = if s.rim >= 0.0 { mix(col, [214.0, 214.0, 224.0], s.rim * t * (0.55 + 0.45 * lit)) } else { mix(col, [0.0, 8.0, 5.0], -s.rim * t) };
        } else if lit > 0.0 {
            col = mix(col, [222.0, 223.0, 233.0], lit * hi * t);
        } else {
            col = mix(col, [3.0, 4.0, 6.0], -lit * lo * t);
        }
    }
    // metal is brushed, a little, and old: rust has got into it here and there
    if s.lamp.is_none() && !s.beam && s.top[0] > 30.0 && (s.top[0] - s.top[1]).abs() < 24.0 {
        let g = crate::rng::hash01(7, &[(p.y * px) as i64, (p.x * 0.05) as i64]) - 0.5;
        col = col.map(|c| c * (1.0 + g * 0.03));
        let r = soft(0.60, 0.95, blotch(p * 0.045)) * (0.35 + 0.65 * soft(-7.0, 0.0, d)) * 0.30;
        col = mix(col, [col[0] * 0.95 + 16.0, col[1] * 0.62, col[2] * 0.42], r);
    }
    let a = cover + under.1 * (1.0 - cover);
    under.0 = mix(under.0, col, cover / a.max(1e-3));
    under.1 = a;
}

/// A part of a plate, `x` and `y` in from its corner and so much of it, at `px` pixels to the
/// unit. There is nothing outside the plate but the shadow at its foot.
#[allow(clippy::too_many_arguments)]
pub fn part(kind: &str, w: f32, h: f32, t: f32, x: f32, y: f32, pw: f32, ph: f32, px: f32) -> Canvas {
    let made: Vec<(Sheet, (Vec2, Vec2))> = sheets(kind, w, h, t)
        .into_iter()
        .map(|s| {
            let b = s.edge.iter().fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(*p), b.1.max(*p)));
            (s, b)
        })
        .collect();
    let (cw, ch) = ((pw * px).round().max(1.0) as i32, (ph * px).round().max(1.0) as i32);
    let mut c = Canvas::new(cw, ch);
    let one = 1.0 / px;
    let paint = |from: usize, rows: &mut [[u8; 4]]| {
        for (i, line) in rows.chunks_mut(cw as usize).enumerate() {
            let py = y + ((from + i) as f32 + 0.5) * one;
            for (ix, out) in line.iter_mut().enumerate() {
                let p = v(x + (ix as f32 + 0.5) * one, py);
                let mut here = ([0.0; 3], 0.0f32);
                for (s, b) in &made {
                    let m = s.line + one;
                    if p.x > b.0.x - m && p.y > b.0.y - m && p.x < b.1.x + m && p.y < b.1.y + m {
                        lay(s, *b, p, px, &mut here);
                    }
                }
                *out = [here.0[0] as u8, here.0[1] as u8, here.0[2] as u8, (here.1 * 255.0) as u8];
            }
        }
    };
    if cw * ch < 30_000 {
        paint(0, &mut c.px);
    } else {
        // a big one is shared out
        let rows = (ch as usize).div_ceil(4);
        std::thread::scope(|s| {
            for (i, chunk) in c.px.chunks_mut(rows * cw as usize).enumerate() {
                let paint = &paint;
                s.spawn(move || paint(i * rows, chunk));
            }
        });
    }
    c
}

/// All of a plate.
pub fn draw(kind: &str, w: f32, h: f32, t: f32, px: f32) -> Canvas {
    part(kind, w, h, t, 0.0, 0.0, w, h, px)
}

/// What lies under a chart: the ghost of a circuit board, the same on every side so that it can
/// be laid again and again.
pub fn circuit(size: i32) -> Canvas {
    let mut c = Canvas::filled(size, size, Rgb(4, 5, 6));
    let n = size / 8;
    let mut r = crate::rng::Rng::new(77);
    let mut dot = |x: i32, y: i32, k: f32| {
        let (x, y) = (x.rem_euclid(size), y.rem_euclid(size));
        let o = c.get(x, y);
        let to = [58.0, 50.0, 42.0];
        c.put(x, y, [0, 1, 2, 3].map(|i| if i == 3 { 255 } else { (o[i] as f32 + (to[i] - o[i] as f32) * k) as u8 }));
    };
    for _ in 0..(n * n / 9) {
        let (mut x, mut y) = (r.below(n as usize) as i32 * 8, r.below(n as usize) as i32 * 8);
        let k = 0.18 + 0.5 * r.f32() * r.f32();
        for i in -1..=1 {
            for j in -1..=1 {
                dot(x + i, y + j, k * 1.3);
            }
        }
        let mut way = r.below(4) as i32;
        for _ in 0..(2 + r.below(5)) {
            let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][way as usize];
            for _ in 0..(1 + r.below(6)) * 8 {
                x += dx;
                y += dy;
                dot(x, y, k);
            }
            way = (way + if r.below(2) == 0 { 1 } else { 3 }) % 4;
        }
        if r.below(3) == 0 {
            // a chip at the end of it
            let (w, h) = (8 + r.below(3) as i32 * 8, 8 + r.below(2) as i32 * 8);
            for i in 0..=w {
                dot(x + i, y, k);
                dot(x + i, y + h, k);
            }
            for j in 0..=h {
                dot(x, y + j, k);
                dot(x + w, y + j, k);
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sum(p: [u8; 4]) -> i32 {
        p[0] as i32 + p[1] as i32 + p[2] as i32
    }

    #[test]
    fn every_plate_is_made() {
        for k in KINDS {
            let (w, h) = match *k {
                "window" => (600.0, 400.0),
                "help" => (220.0, 90.0),
                "dial" | "scope" | "clock" => (200.0, 200.0),
                "dash" => (440.0, 76.0),
                "tray" => (300.0, 72.0),
                "belt" => (600.0, 92.0),
                _ => (90.0, 30.0),
            };
            let c = draw(k, w, h, if *k == "help" { 80.0 } else if *k == "tray" { 1.0 } else { 160.0 }, 2.0);
            assert_eq!((c.w, c.h), ((w * 2.0) as i32, (h * 2.0) as i32));
            assert!(c.px.iter().any(|p| p[3] == 255), "{k} is not there");
            assert!(!c.px.iter().any(|p| p[0] == 255 && p[1] == 0 && p[2] == 255), "nobody has said how {k} is built");
        }
    }

    /// Lit from above and from the left, and nothing drawn over the glass of a window.
    #[test]
    fn light_falls_from_the_upper_left() {
        let c = draw("mkey", 60.0, 40.0, 0.0, 2.0);
        let (top, foot) = (sum(c.get(60, 5)), sum(c.get(60, 74)));
        let (left, right) = (sum(c.get(5, 40)), sum(c.get(114, 40)));
        assert!(top > left && left > right && right > foot, "{top} {left} {right} {foot}");
        let t = std::time::Instant::now();
        let c = draw("window", 700.0, 500.0, 200.0, 1.0);
        eprintln!("a window in {:?}", t.elapsed());
        assert_eq!(c.get(300, 250)[3], 0, "the glass is left open");
        assert!(c.get(2, 250)[3] == 255 && c.get(697, 250)[3] == 255 && c.get(690, 120)[3] == 255);
        assert_eq!(c.get(0, 0)[3], 0, "its corners are cut off");
        // the strips it is really drawn in are the same picture
        let s = part("window", 700.0, 500.0, 200.0, 0.0, 0.0, 700.0, 16.0, 1.0);
        for x in (0..700).step_by(7) {
            assert_eq!(s.get(x, 6), c.get(x, 6));
        }
    }

    #[test]
    fn a_circuit_can_be_laid_side_by_side() {
        let c = circuit(256);
        assert!(c.px.iter().all(|p| p[3] == 255));
        assert!(c.px.iter().filter(|p| p[0] > 14).count() > 4000);
    }
}
