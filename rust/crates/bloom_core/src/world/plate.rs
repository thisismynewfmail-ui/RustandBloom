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
    "window", "signed", "help", "panel", "console", "belt", "roof", "lintel", "jamb", "bezel", "strip", "well", "inset", "cell", "stud", "cap", "cap_hot", "mkey", "mkey_hot", "mkey_on", "mkey_off", "ckey", "ckey_hot", "ckey_on", "lkey", "lkey_hot", "gkey", "gkey_hot",
    "gkey_on", "gkey_off", "akey", "akey_hot", "rkey", "rkey_hot", "card", "card_hot", "card_red", "card_amber", "bar", "bar_green", "bar_red", "bar_amber", "bar_ice", "lamp", "lamp_red",
    "lamp_green", "lamp_ice", "slab",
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

/// What a sheet gives off by itself.
#[derive(Clone, Copy)]
enum Light {
    /// along its longer side brightest in the middle: dark, glowing, white-hot
    Lamp(C3, C3, C3),
    /// a bar of light: brighter along the middle, and dimmer towards its right end
    Beam,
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
    light: Option<Light>,
}

fn sheet(edge: Vec<Vec2>, top: u32, foot: u32) -> Sheet {
    Sheet { edge, hole: vec![], top: of(top), foot: of(foot), bevel: 1.1, flat: true, hi: 0.5, lo: 0.8, rim: 0.0, line: 0.0, a: 1.0, light: None }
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
    fn light(mut self, l: Light) -> Sheet {
        self.light = Some(l);
        self
    }
    fn lamp(self, dark: u32, glow: u32, core: u32) -> Sheet {
        self.light(Light::Lamp(of(dark), of(glow), of(core)))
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
pub const FRAME: [f32; 5] = [13.0, 14.0, 54.0, 11.0, 11.0];
/// Where a window's title begins, under the key that shuts it, and how much room a sign takes.
const TITLE: f32 = 52.0;
const SIGN: f32 = 34.0;

const STEEL: u32 = 0x33353B;
const STEEL_FOOT: u32 = 0x222329;

/// The frame round a window. `t` is how far down its title reaches, and `from` where it begins.
fn window(w: f32, h: f32, t: f32, from: f32) -> Vec<Sheet> {
    let [l, up, r, dn, thin] = FRAME;
    let c = 11.0f32.min(h * 0.2);
    let (a, b) = ((w * 0.22).clamp(34.0, 118.0), (w * 0.17).clamp(r + 20.0, 92.0));
    let t = t.clamp(40.0, (h - dn - 60.0).max(40.0));
    let step = 6.0;
    // how far the foot of the title plate runs down slantwise
    let slant = (r - thin - 6.0).min(h - dn - t - 6.0).max(8.0);
    let glass = |g: f32| vec![v(l - g, up - g), v(w - r + g, up - g), v(w - r + g, t + g * 0.4), v(w - thin - 6.0 + g, t + slant + g * 0.4), v(w - thin + g, t + slant + g * 0.4), v(w - thin + g, h - dn + g), v(l - g, h - dn + g)];
    let whole = vec![v(0.0, c), v(c, 0.0), v(a, 0.0), v(a, step), v(w - b, step), v(w - b, 0.0), v(w - c, 0.0), v(w, c), v(w, h - c), v(w - c, h), v(c, h), v(0.0, h - c)];
    let side = 5.0; // the outer facet, turned away
    let lid = vec![v(side, c - side), v(c, 0.0), v(a, 0.0), v(a, step), v(w - b, step), v(w - b, 0.0), v(w - c, 0.0), v(w - side, c - side), v(w - side, h - c + side), v(w - c, h), v(c, h), v(side, h - c + side)];
    let mut o = vec![
        sheet(whole, 0x4E505C, 0x15161A).hole(glass(0.0)).bevel(1.2, 0.45, 0.6).line(1.0),
        // the outer facets are in the dark, with a line of light where they turn
        sheet(vec![v(0.8, c + 0.6), v(side - 0.8, c - side + 2.0), v(side - 0.8, h - c + side - 2.0), v(0.8, h - c - 0.6)], 0x5A5C6E, 0x101115).bevel(0.8, 0.3, 0.6),
        sheet(vec![v(w - side + 0.8, c - side + 2.0), v(w - 0.8, c + 0.6), v(w - 0.8, h - c - 0.6), v(w - side + 0.8, h - c + side - 2.0)], 0x44465A, 0x101115).bevel(0.8, 0.3, 0.6),
        sheet(lid, 0x54565F, 0x1A1B20).hole(glass(1.0)).bevel(1.6, 0.80, 0.55),
        // the left side is rounded, and lighter above
        sheet(rect(side + 1.0, up - 2.0, l - 1.6, h - dn + 2.0), 0x61636E, 0x292A30).bevel(0.9, 0.35, 0.5),
        sheet(rect(l - 1.6, up - 1.0, l, h - dn + 1.0), 0x1A1B20, 0x0A0B0D).plain(),
    ];
    // (no light gets down to the foot of the glass)
    o.push(sheet(rect(l - 0.6, h - dn - 1.2, w - thin + 0.6, h - dn + 3.6), 0x121317, 0x17181D).plain());
    // the plate the title is on, down to its slanting foot
    let x0 = w - r;
    let x1 = w - thin + 1.0;
    let plate = vec![v(x0, 6.8), v(x1, 6.8), v(x1, t + slant), v(x1 - 7.0, t + slant), v(x0, t)];
    o.push(sheet(plate, 0x8A8C9E, 0x3E4048).bevel(1.4, 0.42, 0.62));
    o.push(sheet(rect(x0 + 8.0, from, x1 - 6.0, t - 3.0), 0x2A2C36, 0x1C1D23).plain());
    o.push(sheet(rect(x0 + 9.0, from + 1.0, x1 - 6.0, t - 3.0), 0x9A9CAC, 0x565862).plain());
    o.push(sheet(rect(x0 + 9.0, from + 1.0, x1 - 7.0, t - 4.0), 0x6A6C79, 0x43454D).plain());
    // the slot for the lamp
    if let Some((s0, s1)) = lamp_slot(h, t) {
        let m = w - thin * 0.62;
        o.push(sheet(vec![v(m - 3.4, s0 + 6.0), v(m, s0 - 2.0), v(m + 3.4, s0 + 6.0), v(m + 3.4, s1 - 6.0), v(m, s1 + 2.0), v(m - 3.4, s1 - 6.0)], 0x101116, 0x0A0B0D).plain());
    }
    o
}

/// Where the lamp in a window's side is: how far down it starts and ends, or nothing if the
/// window is too low to have one.
pub fn lamp_slot(h: f32, t: f32) -> Option<(f32, f32)> {
    let [_, _, r, dn, thin] = FRAME;
    let t = t.clamp(40.0, (h - dn - 60.0).max(40.0));
    let slant = (r - thin - 6.0).min(h - dn - t - 6.0).max(8.0);
    let (s0, s1) = (t + slant - 28.0, h - dn - 13.0);
    (s1 - s0 > 34.0).then(|| { let long = (s1 - s0).min(178.0).min(h * 0.42); let mid = (s0 + s1) * 0.5 + (s1 - s0 - long) * 0.25; (mid - long * 0.5, mid + long * 0.5) })
}

/// A key with four slopes round its face, `b` wide: broad ones if it is set deep in a console.
fn deep_key(w: f32, h: f32, b: f32, slopes: [[u32; 2]; 4], face: [u32; 2]) -> Vec<Sheet> {
    let b = b.min(h * 0.17).min(w * 0.17);
    let (x1, y1) = (w - 1.0, h - 1.0);
    let side = |p: Vec<Vec2>, c: [u32; 2]| sheet(p, c[0], c[1]).plain();
    vec![
        sheet(rect(0.0, 0.0, w, h), 0x06070A, 0x050608).plain(),
        side(vec![v(1.0, 1.0), v(1.0 + b, 1.0 + b), v(1.0 + b, y1 - b), v(1.0, y1)], slopes[3]),
        side(vec![v(x1, 1.0), v(x1, y1), v(x1 - b, y1 - b), v(x1 - b, 1.0 + b)], slopes[1]),
        side(vec![v(1.0 + b, y1 - b), v(x1 - b, y1 - b), v(x1, y1), v(1.0, y1)], slopes[2]),
        side(vec![v(1.0, 1.0), v(x1, 1.0), v(x1 - b, 1.0 + b), v(1.0 + b, 1.0 + b)], slopes[0]),
        side(rect(1.0 + b, 1.0 + b, x1 - b, y1 - b), face),
    ]
}

/// A card of glass in a thin frame of light, with a dark line inside it.
fn card(w: f32, h: f32, frame: [u32; 4], face: [u32; 2]) -> Vec<Sheet> {
    let side = |p: Vec<Vec2>, c: u32| sheet(p, c, c).plain();
    let b = 2.0;
    vec![
        side(rect(0.0, 0.0, w, h), frame[2]),
        side(vec![v(0.0, 0.0), v(b, b), v(b, h - b), v(0.0, h)], frame[3]),
        side(vec![v(w, 0.0), v(w, h), v(w - b, h - b), v(w - b, b)], frame[1]),
        side(vec![v(0.0, 0.0), v(w, 0.0), v(w - b, b), v(b, b)], frame[0]),
        side(rect(b, b, w - b, h - b), dark(face[0])),
        sheet(rect(b + 1.0, b + 1.0, w - b - 1.0, h - b - 1.0), face[0], face[1]).plain(),
    ]
}
/// Half as light.
fn dark(c: u32) -> u32 {
    (c >> 1) & 0x7F7F7F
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

/// How far down a `console` its lower lid edge, its seam and the foot of its body are.
pub const CONSOLE: [f32; 3] = [14.0, 23.0, 95.5];
/// The first place of a `belt`, how large each is, and how far from one to the next.
pub const BELT: [f32; 4] = [10.0, 14.0, 50.0, 52.0];
/// The three screens of a `roof`: from and to, across and down. For one that is 681 wide.
pub const ROOF: [[f32; 4]; 3] = [[10.0, 183.0, 3.6, 37.4], [198.0, 483.0, 5.0, 34.4], [498.0, 671.0, 3.6, 37.4]];

/// How a plate is put together. `t`: how far down a window's title reaches; how wide the tab of
/// a `help` is; at which end a `console` carries its lamp (-1, 1); whether a `cell` is black (0) or
/// grey (1).
fn sheets(kind: &str, w: f32, h: f32, t: f32) -> Vec<Sheet> {
    match kind {
        "window" => window(w, h, t, TITLE),
        // the same with room for a sign above its title
        "signed" => window(w, h, t, TITLE + SIGN),
        "help" => {
            let (tab, up, m) = (t.clamp(20.0, w - 30.0), 15.0, 9.0);
            let whole = vec![v(0.0, 0.0), v(tab, 0.0), v(tab + up, up), v(w, up), v(w, h), v(0.0, h)];
            vec![
                sheet(whole.clone(), 0x4A4954, 0x33333D).round(8.0, 0.42).hole(rect(m, up + m, w - m, h - m)).line(1.0),
                sheet(rect(m, up + m, w - m, h - m), 0x0B0A15, 0x0B0B14).bevel(1.0, -0.5, -0.4),
            ]
        }
        // a flat piece of the same metal, with a bright upper edge: things are let into it
        "panel" => vec![sheet(rect(0.0, 0.0, w, h), 0x62646F, 0x292A30).bevel(1.3, 0.62, 0.55).line(1.0)],
        // the instruments at the foot of the page. A lid above and one below, notched, and a hump
        // for the lamp; between them the body everything is let into, `CONSOLE` high
        "console" => {
            let (a, b) = if t > 0.0 { (88.5, 151.0) } else { (w - 125.5, w - 63.0) };
            let [top, seam, foot] = CONSOLE;
            let c = 11.5;
            let mut up = vec![];
            if t > 0.0 {
                up.extend([v(0.0, seam), v(c, top), v(a, top), v(a, top + 7.0), v(b, top + 7.0), v(b, top), v(w - 161.0, top), v(w - 147.0, 0.0), v(w - 13.0, 0.0), v(w, 11.5), v(w, seam)]);
            } else {
                up.extend([v(0.0, seam), v(0.0, 11.5), v(12.0, 0.0), v(135.0, 0.0), v(148.5, top), v(a, top), v(a, top + 7.0), v(b, top + 7.0), v(b, top), v(w - c, top), v(w, seam)]);
            }
            let low = vec![v(0.0, foot), v(w, foot), v(w - c, h), v(b, h), v(b, h - 7.5), v(a, h - 7.5), v(a, h), v(c, h)];
            let mut whole = up.clone();
            whole.extend([v(w, foot), v(w - c, h), v(b, h), v(b, h - 7.5), v(a, h - 7.5), v(a, h), v(c, h), v(0.0, foot)]);
            let (x0, x1) = if t > 0.0 { (w - 140.0, w - 16.0) } else { (14.0, 126.5) };
            vec![
                sheet(whole, 0x08090B, 0x060709).plain().line(1.4),
                sheet(up, 0x50525D, 0x2C2D33).bevel(1.9, 0.80, 0.55),
                sheet(rect(0.6, seam + 2.0, w - 0.6, foot - 1.2), 0x3F414A, 0x25262B).bevel(1.3, 0.62, 0.30),
                sheet(low, 0x33353C, 0x1D1E23).bevel(1.1, 0.42, 0.75),
                // where the lamp is
                sheet(vec![v(x0 + 7.0, 5.4), v(x1 - 7.0, 5.4), v(x1, 14.0), v(x0, 14.0)], 0x26211F, 0x1A1512).bevel(0.8, -0.2, -0.4),
            ]
        }
        // what is carried in reach: nine places side by side
        "belt" => {
            let (c, g) = (7.0, 92.5);
            let up = vec![v(0.0, 9.0), v(c, 0.6), v(g, 0.6), v(g, 5.6), v(w - g, 5.6), v(w - g, 0.6), v(w - c, 0.6), v(w, 9.0)];
            let mut whole = up.clone();
            whole.extend([v(w, h - c), v(w - c, h), v(c, h), v(0.0, h - c)]);
            let body = vec![v(0.6, 10.6), v(w - 0.6, 10.6), v(w - 0.6, h - c - 0.2), v(w - c - 0.2, h - 1.0), v(c + 0.2, h - 1.0), v(0.6, h - c - 0.2)];
            let [x, y, px, pitch] = BELT;
            let n = 9.0;
            let mut o = vec![
                sheet(whole, 0x08090B, 0x060709).plain().line(1.4),
                sheet(up, 0x4C4E59, 0x34363D).bevel(1.7, 0.80, 0.55),
                sheet(body, 0x4A4C57, 0x1F2025).bevel(1.3, 0.62, 0.55),
                sheet(rect(x - 0.6, y - 0.6, x + pitch * n - (pitch - px) + 1.4, y + px + 1.6), 0x7E808C, 0x868894).plain(),
                sheet(rect(x - 0.6, y - 0.6, x + pitch * n - (pitch - px) + 0.2, y + px + 0.4), 0x000000, 0x000000).plain(),
            ];
            for i in 1..9 {
                let at = x + i as f32 * pitch - (pitch - px);
                o.push(sheet(rect(at, y, at + pitch - px, y + px), 0x737582, 0x5A5C67).plain());
            }
            o
        }
        // what hangs down from the upper edge of the page: the hour, the way one faces, the sky
        "roof" => {
            let whole = vec![v(0.0, -4.0), v(w, -4.0), v(w, h - 20.0), v(w - 11.6, h - 8.2), v(w - 181.0, h - 8.2), v(w - 190.4, h), v(190.4, h), v(181.0, h - 8.2), v(11.6, h - 8.2), v(0.0, h - 20.0)];
            let cell = |x0: f32, x1: f32, y0: f32, y1: f32| {
                vec![sheet(rect(x0, y0, x1 + 1.0, y1 + 1.0), 0x54565F, 0x868892).plain(), sheet(rect(x0, y0, x1, y1), 0x020504, 0x000000).plain()]
            };
            let mut o = vec![sheet(whole, 0x45474F, 0x1F2024).bevel(1.2, 0.36, 0.9).line(1.6)];
            for [x0, x1, y0, y1] in ROOF {
                o.extend(cell(x0, x1, y0, y1));
            }
            o
        }
        // a broad one for a whole row of keys, or two
        "lintel" => vec![sheet(vec![v(0.0, -4.0), v(w, -4.0), v(w, h - 17.0), v(w - 14.0, h), v(14.0, h), v(0.0, h - 17.0)], 0x474952, 0x26282D).bevel(1.6, 0.42, 0.85).line(1.6)],
        // and one that stands at the left edge of the page
        "jamb" => vec![sheet(vec![v(-4.0, 0.0), v(w - 12.0, 0.0), v(w, 12.0), v(w, h - 12.0), v(w - 12.0, h), v(-4.0, h)], 0x54565F, 0x26282D).bevel(1.6, 0.55, 0.75).line(1.4)],
        // a small screen with two of its corners cut off
        "bezel" => {
            let c = 9.0;
            let whole = |g: f32| vec![v(g, g), v(w - c - g * 0.4, g), v(w - g, c + g * 0.4), v(w - g, h - g), v(c + g * 0.4, h - g), v(g, h - c - g * 0.4)];
            let glass = |g: f32| rect(5.2 - g, 5.0 - g, w - 4.8 + g, h - 5.6 + g);
            vec![
                sheet(whole(0.0), 0x9A9CB0, 0x1C1D22).hole(glass(0.0)).bevel(1.6, 0.35, 0.72).line(1.0),
                sheet(glass(1.2), 0x1F8F72, 0x0F5A47).hole(glass(0.0)).plain(),
            ]
        }
        // a short bar with a hole for something in it
        "strip" => {
            let c = 7.0f32.min(h * 0.3);
            vec![
                sheet(cut(0.0, 0.0, w, h, [c; 4]), 0x4A4D57, STEEL_FOOT).bevel(1.3, 0.8, 0.8).line(1.2),
                sheet(cut(3.6, 3.6, w - 3.6, h - 3.6, [c - 2.0; 4]), 0x08090C, 0x050507).bevel(1.0, -0.4, -0.7),
            ]
        }
        // sunk into a tray, for a picture to lie in
        "well" => vec![sheet(rect(0.0, 0.0, w, h), 0x3C3F46, 0x26282D).bevel(1.0, 0.3, 0.5), sheet(rect(1.6, 1.6, w - 1.6, h - 1.6), 0x141519, 0x1D1F24).bevel(1.6, -0.35, -0.8)],
        // black glass for numbers
        "inset" => vec![sheet(rect(0.0, 0.0, w, h), 0x000000, 0x020202).bevel(1.0, -0.5, -0.4)],
        // the same let into a console: a line of light along its lower and its right edge
        "cell" => vec![
            sheet(rect(0.0, 0.0, w, h), 0x6A6C77, 0x868894).plain(),
            sheet(rect(0.0, 0.0, w - 1.0, h - 1.0), 0x07080A, 0x07080A).plain(),
            if t > 0.5 { sheet(rect(1.0, 1.0, w - 1.0, h - 1.0), 0x191A1E, 0x1E2024).plain() } else { sheet(rect(0.6, 0.6, w - 1.0, h - 1.0), 0x000000, 0x010101).plain() },
        ],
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
        "ckey" => deep_key(w, h, 5.0, [[0x9395A4, 0x5B5D69], [0x1C1D22, 0x111216], [0x101115, 0x0B0C0F], [0x45474F, 0x2C2D33]], [0x2F3138, 0x232429]),
        "ckey_hot" => deep_key(w, h, 5.0, [[0xBFC2D0, 0x7C7F8D], [0x2A2C33, 0x1A1B20], [0x181A1F, 0x101115], [0x62646F, 0x3E4048]], [0x41444E, 0x31333A]),
        "ckey_on" => deep_key(w, h, 5.0, [[0x8CFFE0, 0x1FC79A], [0x06523E, 0x04382B], [0x032A20, 0x021C15], [0x0E8F6D, 0x086048]], [0x0B6A51, 0x074A38]),
        "lkey" => deep_key(w, h, 2.9, [[0xC0C3D2, 0xA2A5B4], [0x74768A, 0x5E606C], [0x5C5E6A, 0x4C4E58], [0xA6A9B8, 0x7E8090]], [0x8E90A2, 0x6B6D7A]),
        "lkey_hot" => deep_key(w, h, 2.9, [[0xEEF0F8, 0xD0D3E0], [0x9A9DB0, 0x82859A], [0x7C7F92, 0x6A6D7C], [0xD2D5E2, 0xA6A9BA]], [0xB4B7C8, 0x8E91A2]),
        "gkey" => glass_key(w, h, [0x0BB98A, 0x058661, 0x00492F, 0x047553], [0x00402F, 0x00402F]),
        "gkey_hot" => glass_key(w, h, [0xA8E2F4, 0x6DB6D2, 0x3B7F98, 0x7CC4DC], [0x1B5A63, 0x134A52]),
        "gkey_on" => glass_key(w, h, [0x7CFFDF, 0x12D3A0, 0x068C68, 0x1ADDAA], [0x12B98C, 0x0C9C76]),
        "gkey_off" => glass_key(w, h, [0x0C4A3A, 0x0A3A2E, 0x05261D, 0x083428], [0x00231A, 0x00231A]),
        "akey" => glass_key(w, h, [0xFFC46A, 0xE07E14, 0x9A4A04, 0xF08C1C], [0xC4640C, 0xA85006]),
        "akey_hot" => glass_key(w, h, [0xFFE6B4, 0xFFAE48, 0xC86A10, 0xFFB450], [0xF08A20, 0xD0700E]),
        "rkey" => glass_key(w, h, [0xF0405C, 0xB00C30, 0x5A0216, 0xC41438], [0x5C0418, 0x4A0212]),
        "rkey_hot" => glass_key(w, h, [0xFF8C9C, 0xE82C50, 0x8E0A28, 0xF03C5E], [0x9A0C2C, 0x7E0622]),
        "card" => card(w, h, [0x1FA77F, 0x117E5D, 0x0C5B44, 0x178E6A], [0x00402F, 0x004432]),
        "card_hot" => card(w, h, [0xA8E2F4, 0x6DB6D2, 0x3B7F98, 0x7CC4DC], [0x005C44, 0x00664C]),
        "card_red" => card(w, h, [0xFF647C, 0xB01E44, 0x5E1228, 0xD02A50], [0x640A26, 0x54061C]),
        "card_amber" => card(w, h, [0xFFC46A, 0xB06A14, 0x6A3E0A, 0xD08420], [0x4A2A06, 0x402204]),
        "bar" => vec![sheet(rect(0.0, 0.0, w, h), 0x35373E, 0x26282D).plain(), sheet(pinch(w, h, 0.8), 0x061812, 0x04120D).bevel(1.0, -0.4, -0.8)],
        "bar_green" => vec![sheet(pinch(w, h, 0.8), 0x05C294, 0x05C294).plain().light(Light::Beam)],
        "bar_red" => vec![sheet(pinch(w, h, 0.8), 0xE20138, 0xE20138).plain().light(Light::Beam)],
        "bar_amber" => vec![sheet(pinch(w, h, 0.8), 0xF08A18, 0xF08A18).plain().light(Light::Beam)],
        "bar_ice" => vec![sheet(pinch(w, h, 0.8), 0x58B4D4, 0x58B4D4).plain().light(Light::Beam)],
        "lamp" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x3A2412, 0xFF9A1F, 0xFFF4CC)],
        "lamp_red" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x3A0A10, 0xF0143C, 0xFFD8D0)],
        "lamp_green" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x06281E, 0x06D29C, 0xD8FFF0)],
        "lamp_ice" => vec![sheet(rect(0.0, 0.0, w, h), 0, 0).plain().lamp(0x0C2230, 0x4FB4E0, 0xE4F8FF)],
        // a plain piece of the same metal
        "slab" => {
            let c = 6.0f32.min(h * 0.3);
            vec![sheet(cut(0.0, 0.0, w, h, [c, c, c, c]), 0x5C5E6B, STEEL).bevel(1.4, 0.7, 0.7).line(1.0)]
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
    match s.light {
        Some(Light::Lamp(dark, glow, core)) => {
            let (along, across) = if size.x > size.y { (u.x, u.y) } else { (u.y, u.x) };
            let k = (-((along - 0.5) / 0.27).powi(2)).exp();
            let q = 1.0 - (2.0 * across - 1.0).powi(2);
            col = mix(dark, glow, (k * 1.35).min(1.0) * (0.55 + 0.45 * q));
            col = mix(col, core, soft(0.45, 1.0, k * q));
        }
        Some(Light::Beam) => {
            let mid = 1.0 - (2.0 * u.y - 1.0).abs();
            let bright = (1.12 - 0.62 * u.x) * (0.34 + 0.66 * soft(0.0, 0.85, mid));
            col = col.map(|c| (c * bright).min(255.0));
            // the line of light along the middle
            let core = (1.0 - ((p.y - (lo.y + hi.y) * 0.5).abs() - 0.35).max(0.0) * 1.6).clamp(0.0, 1.0);
            col = mix(col, [205.0, 255.0, 238.0].map(|c: f32| c.min(col.iter().sum::<f32>() * 0.55 + 95.0)), core * 0.62);
        }
        None => {}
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
    // metal is brushed, a little, and handled: it is not everywhere equally clean
    if s.light.is_none() && s.top[0] > 30.0 && (s.top[0] - s.top[1]).abs() < 24.0 {
        let g = crate::rng::hash01(7, &[(p.y * px) as i64, (p.x * 0.05) as i64]) - 0.5;
        let grime = soft(0.55, 0.95, blotch(p * 0.045)) * (0.4 + 0.6 * soft(-7.0, 0.0, d));
        col = col.map(|c| c * (1.0 + g * 0.03 - grime * 0.07));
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
                "window" | "signed" => (600.0, 400.0),
                "help" => (220.0, 90.0),
                "console" => (495.0, 107.0),
                "belt" => (488.5, 75.0),
                "roof" | "lintel" => (681.0, 53.0),
                "jamb" => (76.0, 400.0),
                "bezel" => (200.0, 154.0),
                _ => (90.0, 30.0),
            };
            let c = draw(k, w, h, if *k == "help" { 80.0 } else { 160.0 }, 2.0);
            assert_eq!((c.w, c.h), ((w * 2.0f32).round() as i32, (h * 2.0f32).round() as i32));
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
