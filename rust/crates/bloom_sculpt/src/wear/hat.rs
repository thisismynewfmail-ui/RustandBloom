//! Hats, and what is worn on a face. Everything here is measured on a head of the usual size ([`crate::head`]), up from the eyes, and put where the head is.

use super::stuff::*;
use crate::bones::Bones;
use crate::head::*;
use crate::math::*;
use crate::mesh::*;
use crate::paint::*;
use glam::{Quat, Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat { Cap, Beanie, WideBrim, Straw, TopHat, Helmet, Hard, Kabuto, Beret, Bonnet, HoodUp, Crown, Headset, Tricorn, Coif, Fedora, Lobes, Folded }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnHat { Wheat, Ribbon, Gauges, SunDisc, Antlers, Flowers, Plume, Tiara, Phones, Horns, Candle, Cat, Halo }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnFace { Glasses, Round, Shades, Goggles, Monocle, Patch, Mask, Visor, Bandana, Respirator }

/// How high over the eyes the edge of a hat is, and whether hair is seen above it.
pub fn brim(h: Hat) -> Option<f32> {
    match h {
        Hat::Straw | Hat::WideBrim | Hat::Fedora | Hat::TopHat => Some(7.3), Hat::Cap => Some(7.0), Hat::Beanie => Some(5.6), Hat::Beret | Hat::Tricorn => Some(7.2), Hat::Helmet | Hat::Hard => Some(6.6), Hat::Kabuto => Some(5.4), Hat::Bonnet | Hat::Coif => Some(6.4), Hat::HoodUp => Some(7.4),
        Hat::Crown | Hat::Headset | Hat::Lobes | Hat::Folded => None,
    }
}

struct On<'a> { m: &'a mut Mesh, s: &'a mut Sheet, l: &'a Lines, seat: Seat, b: &'a Bones, f: Fine }
impl On<'_> {
    fn put(&self, p: Vec3) -> Vec3 {
        self.seat.put(p)
    }
    /// A place on the head so far round (radians, their right above nought) and so high, and so far off it.
    fn at(&self, a: f32, y: f32, off: f32) -> Vec3 {
        let q = self.l.bone(a, y.min(self.l.top() - 0.05));
        q + ((q - v3(0.0, 3.2, 0.8)) * v3(1.0, if y > 4.0 { 1.0 } else { 0.25 }, 1.0)).normalize_or(Vec3::Y) * off
    }
    /// Rings round the head, one above the other: how high, half as wide and as deep as they are, and where their middle is, backwards. `wave`: how far up or down and out a place on one is.
    fn hoops(&mut self, r: &[[f32; 5]], stuff: Stuff, uv: &dyn Fn(f32, f32) -> Vec2, e: Edge, wave: &dyn Fn(f32, usize) -> Vec3) {
        let n = self.f.n(48, 24);
        let mk = self.m.make(stuff, 0.9);
        let (seat, head) = (self.seat, self.b.head);
        let all = (r.len() - 1) as f32;
        self.m.cloth(r.len(), n + 1, mk, Edge { thick: e.thick * seat.k, deep: e.deep * seat.k, ..e }, |i, j| {
            let a = lerp(PI, -PI, j as f32 / n as f32);
            let q = r[i];
            let p = v3(a.sin() * q[1], q[0], q[3] - a.cos() * q[2]) + wave(a, i);
            (seat.put(p), uv(j as f32 / n as f32, i as f32 / all), Hold::one(head), Vec3::splat(q[4]))
        });
    }
    fn plain(&mut self, c: Hue) -> Vec2 {
        self.s.plain(c)
    }
    fn block(&mut self, at: Vec3, size: Vec3, turn: Quat, round: f32, c: Hue, stuff: Stuff) {
        let uv = if stuff == Stuff::Glow { self.s.tinted(c, GLOW) } else { self.s.plain(c) };
        let mk = self.m.make(stuff, 0.7);
        let (p, h, k) = (self.put(at), self.b.head, self.seat.k);
        self.m.block(p, size * k, turn, round * k, Vec2::ONE, uv, &|_| Hold::one(h), Vec3::ONE, mk);
    }
    fn lathe(&mut self, at: Vec3, up: Vec3, prof: &[(f32, f32)], c: Hue, stuff: Stuff) {
        let uv = if stuff == Stuff::Glow { self.s.tinted(c, GLOW) } else { self.s.plain(c) };
        let mk = self.m.make(stuff, 0.7);
        let (p, h, k) = (self.put(at), self.b.head, self.seat.k);
        let q: Vec<(f32, f32)> = prof.iter().map(|(l, w)| (l * k, w * k)).collect();
        self.m.lathe(p, up, if up.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y }, &q, self.f.n(22, 10), 1.0, uv, &|_| Hold::one(h), Vec3::ONE, mk);
    }
    fn pipe(&mut self, pts: &[Vec3], r: [f32; 2], c: Hue, stuff: Stuff) {
        let path = Path::new(&pts.iter().map(|p| self.put(*p)).collect::<Vec<_>>());
        let n = self.f.n(18, 8);
        let fr = frames(&path, n + 1, Vec3::Y);
        let uv = if stuff == Stuff::Glow { self.s.tinted(c, GLOW) } else { self.s.plain(c) };
        let mk = self.m.make(stuff, 0.7);
        let (h, k, q) = (self.b.head, self.seat.k, self.f.n(10, 6));
        self.m.grid(n + 1, q + 1, mk, |i, j| { let v = i as f32 / n as f32; let a = (j % q) as f32 / q as f32 * TAU; let (x, z, _) = fr[i]; (path.at(v) + (x * a.sin() + z * a.cos()) * (lerp(r[0], r[1], v) * k), uv, Hold::one(h), Vec3::ONE) });
    }
    /// A strap or a band round the head at a height, lying so far off it.
    fn band(&mut self, y: &dyn Fn(f32) -> f32, high: f32, off: f32, thick: f32, c: Hue, stuff: Stuff, span: [f32; 2]) {
        let uv = self.s.plain(c);
        let mk = self.m.make(stuff, 0.7);
        const CUT: [(f32, f32); 6] = [(0.5, 0.0), (0.48, 0.72), (0.36, 1.0), (-0.36, 1.0), (-0.48, 0.72), (-0.5, 0.0)];
        let n = self.f.n(44, 20);
        let pts: Vec<Vec3> = CUT.iter().flat_map(|(v, o)| (0..=n).map(move |j| (*v, *o, j))).map(|(v, o, j)| { let a = lerp(span[0], span[1], j as f32 / n as f32); self.at(a, y(a) + v * high, off + o * thick) }).collect();
        let (seat, head) = (self.seat, self.b.head);
        self.m.grid(6, n + 1, mk, |i, j| (seat.put(pts[i * (n + 1) + j]), uv, Hold::one(head), Vec3::ONE));
    }
}
/// As wide as a hat is inside, for hair of so much: to the side, forwards, backwards.
fn inside(l: &Lines, y: f32, hair: f32) -> [f32; 3] {
    let (s, f, b) = (l.bone(PI * 0.5, y), l.bone(0.0, y), l.bone(PI, y));
    [s.x + hair, -f.z + hair, b.z + hair]
}

/// A hat, and what is on it. `hair`: how far what is under it stands off the skull.
#[allow(clippy::too_many_arguments)]
pub fn hat(m: &mut Mesh, s: &mut Sheet, l: &Lines, seat: &Seat, b: &Bones, f: Fine, h: Hat, c: &Cloth, metal: Hue, on: Option<OnHat>, hair: f32, instead: bool) {
    let mut o = On { m, s, l, seat: *seat, b, f };
    let c = *c;
    let trim_ = c.trim();
    let top = l.top();
    let still = |_: f32, _: usize| Vec3::ZERO;
    let edge = Edge { thick: 0.35, deep: 1.0, on: [false, true, false, false] };
    if !instead {
        let [w, fo, ba] = inside(l, 8.0, hair);
        let (d, z) = ((fo + ba) * 0.5, (ba - fo) * 0.5);
        match h {
            Hat::Straw | Hat::WideBrim | Hat::Fedora | Hat::TopHat | Hat::Tricorn => {
                let (high, out, curl, cone): (f32, f32, f32, f32) = match h { Hat::Straw => (top + hair + 1.2, 9.5, -2.2, 0.72), Hat::WideBrim => (top + hair + 2.2, 7.8, 0.6, 0.84), Hat::Fedora => (top + hair + 2.6, 5.2, 1.0, 0.80), Hat::TopHat => (top + hair + 9.5, 4.4, 1.3, 1.06), _ => (top + hair + 1.4, 7.0, 0.0, 0.78) };
                let y0 = brim(h).unwrap_or(7.3);
                let p = o.s.finer(60.0, 22.0, 0.8);
                let dd = p.dot();
                let weave = if h == Hat::Straw { Weave::Straw } else { c.weave };
                o.s.fill(&p, |x, y| { let q = Cloth { weave, ..c }.at(x, y, dd); if y > 15.5 && y < 20.0 { let q = Wash(trim_, 1.0).on(q); sewn_line(q, tone(trim_, 0.3), (y - 17.75).abs() - 1.7, x, dd) } else { tone(q, -0.25 * bell((y - 21.5) / 1.2)) } });
                let dent = move |a: f32, i: usize| if h == Hat::Fedora && i < 4 { v3(0.0, -2.0 * bell(a.sin() / 0.4) * if i < 2 { 1.0 } else { 0.3 }, 0.0) + v3(-a.sin() * 1.2 * bell((a.abs() - 0.5) / 0.3), 0.0, 0.0) } else { Vec3::ZERO };
                let t = high - y0;
                o.hoops(&[[high, 0.02, 0.02, z, 1.0], [high, w * cone * 0.62, d * cone * 0.62, z, 1.0], [high - 0.25, w * cone * 0.90, d * cone * 0.90, z, 1.0], [high - 1.1, w * cone, d * cone, z, 1.0], [y0 + t * 0.55, w * lerp(1.0, cone, 0.6), d * lerp(1.0, cone, 0.6), z, 1.0], [y0 + t * 0.2, w * 1.0, d * 1.0, z, 1.0], [y0, w * 1.02, d * 1.02, z, 1.0]], c.weave.stuff(), &|u, v| p.share(u, v * 0.99), RAW, &dent);
                let q = o.s.finer(60.0, out + 2.0, 0.8);
                let dd = q.dot();
                o.s.fill(&q, |x, y| { let k = Cloth { weave, ..c }.at(x, y, dd); sewn_line(k, against(c.base, 0.35), out + 0.8 - y, x, dd) });
                let shape = move |a: f32, r: f32| { let u = r / out; match h { Hat::Tricorn => 4.5 * u * (0.55 + 0.45 * (a * 3.0).cos()).max(0.0), Hat::Straw => curl * u, Hat::Fedora => 1.9 * u * u * (a.sin().powi(2)) - 1.0 * u * bell(a / 0.8), _ => curl * u * u * (0.4 + 0.6 * a.sin().powi(2)) } };
                let rr: Vec<[f32; 5]> = (0..=5).map(|i| { let r = out * i as f32 / 5.0; [y0 + 0.1, w * 1.01 + r, d * 1.01 + r, z, 1.0] }).collect();
                o.hoops(&rr, c.weave.stuff(), &|u, v| q.share(u, 0.02 + v * 0.95), Edge { thick: 0.4, deep: out * 0.98, on: [false, true, false, false] }, &|a, i| { let r = out * i as f32 / 5.0; let u = r / out; let pull = if h == Hat::Tricorn { -2.6 * u * (0.5 + 0.5 * (a * 3.0).cos()) } else { 0.0 }; v3(a.sin() * pull, shape(a, r), -a.cos() * pull) });
            }
            Hat::Cap | Hat::Beret | Hat::Beanie | Hat::Helmet | Hat::Hard | Hat::Kabuto => {
                let y0 = brim(h).unwrap_or(7.0);
                let [w, fo, ba] = inside(l, y0 + 0.5, hair * if h == Hat::Beanie { 0.7 } else { 1.0 } + 0.35);
                let (d, z) = ((fo + ba) * 0.5, (ba - fo) * 0.5);
                let high = top + hair + match h { Hat::Hard | Hat::Helmet => 2.2, Hat::Beanie => 1.8, Hat::Beret => 0.9, Hat::Kabuto => 2.6, _ => 1.1 };
                let p = o.s.finer(56.0, 20.0, 0.85);
                let dd = p.dot();
                let knit = h == Hat::Beanie;
                let hard = matches!(h, Hat::Helmet | Hat::Hard | Hat::Kabuto);
                let c2 = Cloth { weave: if knit { Weave::Knit } else if hard { Weave::Plain } else { c.weave }, ..c };
                let (front, t2) = (matches!(h, Hat::Cap), trim_);
                o.s.fill(&p, |x, y| { let mut q = c2.at(x, y, dd); let u = x / 56.0; if h == Hat::Cap { for i in 0..6 { q = sewn_line(q, against(c.base, 0.3), (u - i as f32 / 6.0) * 56.0 * (0.2 + 0.8 * y / 20.0), y, dd); } if front && (u - 0.5).abs() < 1.0 / 6.0 { q = Wash(t2, 0.0).on(q); } } if h == Hat::Kabuto { q = Wash(tone(c.base, -0.5), 0.8 * stroke(((u * 16.0).fract() - 0.5) * 3.5, 0.16, 0.06)).on(q); } if hard && h != Hat::Kabuto { q = Wash(tone(c.base, -0.35), stroke((u - 0.5).abs() * 56.0 - 2.0, 0.16, 0.08) * (y < 16.0) as i32 as f32).on(q); } q });
                // (a beret is pulled over to one side, and hangs down there)
                let slouch = |a: f32, i: usize| if h == Hat::Beret { let (all, rim) = (ease(8.0, 5.0, i as f32), bell((i as f32 - 4.6) / 3.0)); v3(1.3 * all + 1.5 * rim * bell((a - 1.3) / 1.3), -1.7 * rim * bell((a - 1.4) / 1.2), 0.4 * all) } else { Vec3::ZERO };
                let wide = if h == Hat::Beret { 1.28 } else { 1.0 };
                let t = high - y0;
                let dome: Vec<[f32; 5]> = (0..=8).map(|i| { let u = i as f32 / 8.0; let e = (u * PI * 0.5).sin().max(0.0).powf(0.92); [y0 + t * (u * PI * 0.5).cos().max(0.0).powf(0.95), (w * e * lerp(wide, 1.0, ease(0.72, 1.0, u))).max(0.02), (d * e * lerp(wide, 1.0, ease(0.72, 1.0, u))).max(0.02), z, 1.0] }).collect();
                o.hoops(&dome, if hard { if h == Hat::Hard { Stuff::Gloss } else { Stuff::Metal } } else { c2.weave.stuff() }, &|u, v| p.share(u, v * 0.99), edge, &slouch);
                if knit {
                    // turned up
                    let q = o.s.finer(56.0, 7.0, 0.85);
                    let dd = q.dot();
                    o.s.fill(&q, |x, y| tone(Cloth { base: tone(c.base, 0.05), ..c2 }.at(x, y, dd), 0.0));
                    o.hoops(&[[y0 + 4.6, w * 1.0, d * 1.0, z, 0.85], [y0 + 4.4, w * 1.055, d * 1.055, z, 1.0], [y0 + 2.2, w * 1.075, d * 1.075, z, 1.0], [y0 - 0.3, w * 1.05, d * 1.05, z, 1.0]], Stuff::Cloth, &|u, v| q.share(u, v), edge, &still);
                }
                if h == Hat::Cap {
                    // its peak, and a button on the top of it
                    let hue = if (lum(c.base) - lum(trim_)).abs() > 0.1 { trim_ } else { tone(c.base, -0.2) };
                    let q = o.s.finer(20.0, 9.0, 0.9);
                    let dd = q.dot();
                    o.s.fill(&q, |x, y| { let k = Cloth { base: hue, print: Print::None, ..c }.at(x, y, dd); let k = sewn_line(k, against(hue, 0.3), y - 2.5, x, dd); sewn_line(k, against(hue, 0.3), y - 5.0, x, dd) });
                    let mk = o.m.make(Stuff::Cloth, 0.9);
                    let (r, n) = (o.f.n(8, 4), o.f.n(20, 10));
                    let (seat, head) = (o.seat, o.b.head);
                    o.m.cloth(r + 1, n + 1, mk, Edge { thick: 0.45 * seat.k, deep: 7.0 * seat.k, on: [false, true, true, true] }, |i, j| { let (v, u) = (i as f32 / r as f32, 1.0 - j as f32 / n as f32 * 2.0); let a = u * 1.05; let long = 7.6 * (1.0 - u * u * 0.72).max(0.0).sqrt() * v; let p = v3(a.sin() * w * 1.0, y0 + 0.5 - 1.5 * v * v - 1.1 * u * u * v, z - a.cos() * d * 1.0 - long); (seat.put(p), q.share(j as f32 / n as f32, v), Hold::one(head), Vec3::ONE) });
                    o.lathe(v3(0.0, high - 0.1, z), Vec3::Y, &[(0.0, 0.9), (0.5, 0.8), (0.7, 0.0)], hue, Stuff::Cloth);
                }
                if h == Hat::Beret { o.band(&|_| y0 + 0.6, 1.8, hair * 0.9 + 0.3, 0.4, tone(c.base, -0.35), Stuff::Leather, [PI, -PI]); o.pipe(&[v3(1.3, high - 0.3, z + 0.4), v3(1.45, high + 0.65, z + 0.5)], [0.24, 0.17], tone(c.base, -0.2), Stuff::Cloth); }
                if hard {
                    let rim = if h == Hat::Kabuto { 2.6 } else { 2.0 };
                    let uv = o.plain(tone(c.base, -0.1));
                    o.hoops(&[[y0 + 0.9, w, d, z, 1.0], [y0 + 0.3, w + rim * 0.6, d + rim * 0.6, z, 1.0], [y0 - 0.3, w + rim, d + rim * 1.05, z, 1.0]], if h == Hat::Hard { Stuff::Gloss } else { Stuff::Metal }, &|_, _| uv, Edge { thick: 0.35, deep: rim, on: [false, true, false, false] }, &|a, i| v3(0.0, 0.0, -a.cos().max(0.0) * 1.4 * i as f32 * 0.5));
                    if h == Hat::Hard { o.lathe(v3(0.0, y0 + 3.4, z - d - 0.4), Vec3::NEG_Z, &[(0.0, 2.0), (0.9, 2.2), (1.3, 1.9), (1.1, 1.5)], metal, Stuff::Metal); o.lathe(v3(0.0, y0 + 3.4, z - d - 1.1), Vec3::NEG_Z, &[(0.0, 1.55), (0.3, 1.2), (0.45, 0.0)], hex(0xFFF0B8), Stuff::Glow); }
                    if h == Hat::Kabuto {
                        for i in 0..4 { let (y, r) = (y0 - 1.0 - i as f32 * 2.1, 1.6 + i as f32 * 1.5); let uv = o.plain(tone(c.base, if i % 2 == 0 { 0.0 } else { -0.14 })); let n = o.f.n(32, 16); let mk = o.m.make(Stuff::Metal, 0.8); let (seat, head) = (o.seat, o.b.head); o.m.cloth(3, n + 1, mk, Edge { thick: 0.3 * seat.k, deep: 0.6 * seat.k, on: [true, true, true, true] }, |q, j| { let a = crate::cloth::near_front(lerp(TAU - 1.15, 1.15, j as f32 / n as f32)); let v = q as f32 / 2.0; (seat.put(v3(a.sin() * (w + r - 1.0 + v * 1.5), y + 1.4 - v * 2.6, z - a.cos() * (d + r - 1.0 + v * 1.5))), uv, Hold::one(head), Vec3::ONE) }); }
                        for q in [1.0f32, -1.0] { o.pipe(&[v3(q * 0.8, y0 + 2.6, z - d - 0.9), v3(q * 4.2, y0 + 7.0, z - d - 2.0), v3(q * 6.4, y0 + 13.0, z - d - 0.6)], [0.8, 0.15], metal, Stuff::Metal); }
                        o.lathe(v3(0.0, y0 + 2.4, z - d - 0.3), Vec3::NEG_Z, &[(0.0, 1.9), (0.5, 1.7), (0.8, 0.0)], metal, Stuff::Metal);
                    }
                }
            }
            Hat::Bonnet | Hat::Coif | Hat::HoodUp => {
                // round the face from one cheek over the brow to the other, full behind
                let out = hair + if h == Hat::HoodUp { 1.6 } else { 0.7 };
                let p = o.s.finer(44.0, 30.0, 0.8);
                let dd = p.dot();
                let c2 = c;
                let mut folds = Folds::new(c.seed, 0.0);
                folds.falls = Some([4.0, 0.6, 2.0, 14.0]);
                o.s.fill(&p, |x, y| folded(sewn_line(c2.at(x, y, dd), against(c.base, 0.3), y - 1.4, x, dd), folds.at(x, y).1 * 0.7));
                let (r, n) = (o.f.n(18, 9), o.f.n(36, 18));
                let low = if h == Hat::HoodUp { -10.5 } else { -7.0 };
                let pts: Vec<Vec<Vec3>> = (0..=r).map(|i| (0..=n).map(|j| {
                    // (each row is an arch from under one ear over the head to under the other, the first round the face)
                    let (v, u) = (i as f32 / r as f32, lerp(-1.0, 1.0, j as f32 / n as f32));
                    let e = u * 2.18;
                    let back = lerp(if h == Hat::HoodUp { -1.25 } else { -0.72 }, 1.35, v);
                    let d = v3(-e.sin() * back.cos(), e.cos() * back.cos() * 1.02 + 0.12, back.sin());
                    let q = { let a = d.x.atan2(-d.z); let el = d.y.atan2(d.x.hypot(d.z)); let (mut lo, mut hi) = (-9.0f32, top - 0.02); for _ in 0..14 { let m = (lo + hi) * 0.5; let z = o.l.bone(a, m) - v3(0.0, 3.2, 0.8); if z.y.atan2(z.x.hypot(z.z)) < el { lo = m } else { hi = m } } o.l.bone(a, (lo + hi) * 0.5) };
                    let q = q + d.normalize() * (out + 0.9 * (1.0 - (v * 2.0 - 1.0).powi(2)) + folds.at(j as f32 / n as f32 * 44.0, v * 30.0).0 * 0.5);
                    v3(q.x, q.y.max(low), q.z - if h == Hat::HoodUp && v < 0.12 { 0.8 } else { 0.0 })
                }).collect()).collect();
                let mk = o.m.make(c.weave.stuff(), 0.9);
                let (seat, head, neck) = (o.seat, o.b.head, o.b.neck);
                o.m.cloth(r + 1, n + 1, mk, Edge { thick: 0.45 * seat.k, deep: 2.5 * seat.k, on: [true, false, true, true] }, |i, j| (seat.put(pts[i][j]), p.share(j as f32 / n as f32, i as f32 / r as f32), Hold::two(head, neck, ease(-5.0, -9.0, pts[i][j].y) * 0.4), Vec3::ONE));
                if h == Hat::Bonnet { for i in 0..26 { let u = lerp(-1.0, 1.0, i as f32 / 25.0); let q = pts[0][((u * 0.5 + 0.5) * n as f32).round() as usize]; let d = (q - v3(0.0, 3.2, 0.8)).normalize(); o.lathe(q, (d + v3(0.0, 0.0, -0.9)).normalize(), &[(0.0, 0.4), (1.1, 1.15), (1.5, 0.95), (1.5, 0.0)], tone(c.base, 0.1 + 0.1 * (i % 2) as f32), Stuff::Cloth); } }
            }
            Hat::Crown => {
                let y = 7.6;
                o.band(&|a| y - 0.8 * a.cos(), 2.0, hair + 0.25, 0.45, c.base, Stuff::Metal, [PI, -PI]);
                for (i, a) in [0.0f32, 0.42, -0.42, 0.9, -0.9].into_iter().enumerate() { let q = o.at(a, y + 1.4 - 0.8 * a.cos(), hair + 0.5); let d = v3(a.sin() * 0.25, 1.0, -a.cos() * 0.25).normalize(); o.lathe(q, d, &[(0.0, 0.7), (0.8, 0.9), (if i == 0 { 3.6 } else { 2.5 }, 0.12), (if i == 0 { 3.9 } else { 2.8 }, 0.0)], c.base, Stuff::Metal); let g = o.at(a, y - 0.8 * a.cos(), hair + 0.7); o.lathe(g, v3(a.sin(), 0.0, -a.cos()), &[(0.0, 0.72), (0.4, 0.55), (0.55, 0.0)], if i == 0 { c.second } else { tone(c.second, 0.2) }, Stuff::Gloss); }
            }
            Hat::Headset => phones(&mut o, c.base, trim_, hair),
            Hat::Lobes => for q in [1.0f32, -1.0] { o.band(&|a| 8.5 + 1.2 * (a * 9.0).sin().abs(), 3.0, hair + 0.3, 0.6, c.base, Stuff::Cloth, [1.5, -1.5]); let p_ = o.at(q * 1.35, 8.0, hair + 0.8); o.lathe(p_, v3(q, 0.5, 0.0).normalize(), &[(0.0, 2.2), (0.8, 2.4), (1.4, 1.6), (1.6, 0.0)], c.base, Stuff::Cloth); },
            Hat::Folded => { let y = 9.4; o.band(&|a| y + 1.4 * a.cos().max(0.0), 4.2, hair + 0.5, 0.5, c.base, Stuff::Cloth, [1.9, -1.9]); let q = o.at(0.0, y + 1.6, hair + 1.1); o.block(q, v3(0.9, 3.0, 0.3), Quat::IDENTITY, 0.1, hex(0xC23A3A), Stuff::Cloth); o.block(q, v3(3.0, 0.9, 0.3), Quat::IDENTITY, 0.1, hex(0xC23A3A), Stuff::Cloth); }
        }
    }
    let Some(on) = on else { return };
    let y = brim(h).unwrap_or(7.6);
    let steel = hex(0x9AA0AA);
    match on {
        OnHat::Phones => phones(&mut o, c.base, trim_, hair),
        OnHat::Cat => { phones(&mut o, c.base, trim_, hair); for q in [1.0f32, -1.0] { let p = o.at(q * 1.1, 11.0, hair + 1.6); let d = v3(q * 0.30, 1.0, -0.1).normalize(); o.lathe(p, d, &[(0.0, 2.5), (1.2, 2.1), (4.6, 0.15), (4.7, 0.0)], c.base, Stuff::Gloss); o.lathe(p + v3(0.0, 0.3, -0.9), d, &[(0.0, 1.5), (0.8, 1.3), (3.2, 0.1), (3.3, 0.0)], trim_, Stuff::Glow); } }
        OnHat::Horns | OnHat::Antlers => for q in [1.0f32, -1.0] {
            let p = o.at(q * 1.15, 10.0, hair + 0.6);
            let bone = if on == OnHat::Horns { hex(0xD8CCAE) } else { hex(0x8A6A48) };
            if on == OnHat::Horns { o.pipe(&[p, p + v3(q * 4.0, 2.0, 0.0), p + v3(q * 6.4, 6.4, -0.8), p + v3(q * 5.6, 10.0, -2.2)], [1.6, 0.15], bone, Stuff::Gloss); } else { o.pipe(&[p, p + v3(q * 2.6, 6.0, 1.0), p + v3(q * 6.4, 11.0, 1.4), p + v3(q * 6.6, 17.0, 0.0)], [0.95, 0.2], bone, Stuff::Cloth); for (b_, e) in [(v3(q * 1.6, 4.0, 0.7), v3(q * 0.4, 9.0, -2.6)), (v3(q * 3.8, 8.0, 1.2), v3(q * 8.8, 10.4, -1.6)), (v3(q * 6.2, 12.0, 1.1), v3(q * 10.0, 16.0, 1.0))] { o.pipe(&[p + b_, p + (b_ + e) * 0.5 + v3(0.0, -0.4, 0.0), p + e], [0.7, 0.12], bone, Stuff::Cloth); } }
        },
        OnHat::Flowers | OnHat::Wheat => for i in 0..9 { let a = (i as f32 / 8.0 * 2.0 - 1.0) * 1.9; let p = o.at(a, y + 1.0 + 0.5 * (i % 2) as f32, hair + 1.0); let d = v3(a.sin(), 0.35, -a.cos()).normalize(); if on == OnHat::Flowers { let hue = [0xE8809Au32, 0xF2D06A, 0xB48AE0, 0xF4F0EA][i % 4]; let (x, u) = (d.any_orthonormal_vector(), 0.0f32); let _ = u; let w = d.cross(x); for k in 0..5 { let g = k as f32 / 5.0 * TAU; o.lathe(p + (x * g.sin() + w * g.cos()) * 1.0, d, &[(0.0, 0.85), (0.35, 0.75), (0.45, 0.0)], hex(hue), Stuff::Cloth); } o.lathe(p, d, &[(0.0, 0.6), (0.6, 0.5), (0.75, 0.0)], hex(0xF0C040), Stuff::Cloth); } else { o.pipe(&[p, p + v3(a.sin() * 1.5, 2.6, -a.cos() * 1.5), p + v3(a.sin() * 2.4, 4.6, -a.cos() * 2.4)], [0.35, 0.55], hex(0xD8AE58), Stuff::Cloth); } },
        OnHat::Ribbon => { o.band(&|_| y + 1.2, 1.6, hair + 1.4, 0.3, trim_, Stuff::Silk, [PI, -PI]); for q in [1.0f32, -1.0] { let p = o.at(1.5, y + 1.0, hair + 1.9); o.block(p + v3(0.3, q * 1.3, q * 1.2), v3(0.6, 2.4, 3.0), rx(q * 40.0), 0.25, trim_, Stuff::Silk); } }
        OnHat::Gauges => { for q in [1.0f32, -1.0] { let p = o.at(q * 0.34, y + 2.6, hair + 1.6); o.lathe(p, v3(q * 0.3, 0.2, -1.0).normalize(), &[(0.0, 2.3), (1.2, 2.3), (1.5, 2.0), (1.3, 1.8)], metal, Stuff::Metal); o.lathe(p + v3(0.0, 0.0, -0.9), v3(q * 0.3, 0.2, -1.0).normalize(), &[(0.0, 1.9), (0.25, 1.5), (0.4, 0.0)], hex(0x8AC8B8), Stuff::Glass); } o.band(&|_| y + 2.2, 1.6, hair + 1.2, 0.35, hex(0x54382A), Stuff::Leather, [PI, -PI]); }
        OnHat::SunDisc | OnHat::Halo => { let p = v3(0.0, y + 9.5, if on == OnHat::Halo { 7.0 } else { -6.0 }); let hue = if on == OnHat::Halo { hex(0xBFF4E4) } else { metal }; let st = if on == OnHat::Halo { Stuff::Glow } else { Stuff::Metal }; let r = if on == OnHat::Halo { 11.0 } else { 4.2 }; let pts: Vec<Vec3> = (0..=20).map(|i| { let a = i as f32 / 20.0 * TAU; p + v3(a.sin() * r, a.cos() * r, 0.0) }).collect(); o.pipe(&pts, [0.45, 0.45], hue, st); if on == OnHat::SunDisc { o.lathe(p, Vec3::NEG_Z, &[(0.0, 3.6), (0.4, 3.4), (0.7, 0.0)], tone(metal, 0.15), Stuff::Metal); } }
        OnHat::Plume => { let p = o.at(1.7, y + 1.0, hair + 1.2); for i in 0..3 { let q = i as f32; o.pipe(&[p, p + v3(1.4 + q, 5.0, 1.5 + q), p + v3(1.0 + q * 1.5, 9.0 - q, 6.0 + q), p + v3(0.2 + q, 8.5 - q * 1.5, 10.0 + q)], [0.5, 1.5 - 0.3 * q], tone(trim_, 0.1 * q), Stuff::Fur); } }
        OnHat::Tiara => { o.band(&|a| y + 0.6 + 1.6 * bell(a / 0.35), 1.0, hair + 0.25, 0.35, metal, Stuff::Metal, [1.7, -1.7]); for (i, a) in [0.0f32, 0.3, -0.3, 0.62, -0.62].into_iter().enumerate() { let q = o.at(a, y + 1.5 + 1.8 * bell(a / 0.35), hair + 0.7); o.lathe(q, v3(a.sin(), 0.3, -a.cos()).normalize(), &[(0.0, 0.62), (0.45, 0.5), (0.6, 0.0)], if i == 0 { hex(0x4AA0E0) } else { hex(0xF2F4FA) }, Stuff::Gloss); } }
        OnHat::Candle => { let p = v3(0.0, top + hair + 2.4, 0.8); o.lathe(p, Vec3::Y, &[(0.0, 1.3), (0.3, 1.2), (4.0, 1.05), (4.2, 0.8), (4.1, 0.0)], hex(0xEFE6CE), Stuff::Cloth); o.lathe(p + v3(0.0, 4.2, 0.0), Vec3::Y, &[(0.0, 0.3), (0.7, 0.62), (1.8, 0.3), (2.6, 0.0)], hex(0xFFC860), Stuff::Glow); let _ = steel; }
    }
}
fn phones(o: &mut On, c: Hue, lit: Hue, hair: f32) {
    let top = o.l.top() + hair;
    let w = o.l.bone(PI * 0.5, 2.0).x + hair;
    let pts: Vec<Vec3> = (0..=14).map(|i| { let a = (i as f32 / 14.0 * 2.0 - 1.0) * 1.62; v3(a.sin() * (w + 1.0), 1.0 + a.cos() * (top + 0.2), 0.8) }).collect();
    o.pipe(&pts, [0.8, 0.8], c, Stuff::Gloss);
    for q in [1.0f32, -1.0] {
        let p = v3(q * (w - 0.4), -0.6, 0.8);
        o.lathe(p, v3(q, 0.0, 0.0), &[(0.0, 3.6), (0.5, 4.0), (1.6, 4.0), (2.2, 3.5), (2.4, 2.8), (2.2, 2.4)], c, Stuff::Gloss);
        o.lathe(p + v3(q * 1.9, 0.0, 0.0), v3(q, 0.0, 0.0), &[(0.0, 2.5), (0.35, 2.2), (0.5, 0.0)], tone(c, 0.3), Stuff::Metal);
        let r: Vec<Vec3> = (0..=16).map(|i| { let a = i as f32 / 16.0 * TAU; p + v3(q * 2.35, a.cos() * 2.9, a.sin() * 2.9) }).collect();
        o.pipe(&r, [0.24, 0.24], lit, Stuff::Glow);
    }
}

/// What is worn on a face.
#[allow(clippy::too_many_arguments)]
pub fn face(m: &mut Mesh, s: &mut Sheet, l: &Lines, seat: &Seat, b: &Bones, f: Fine, w: OnFace, c: &Cloth, metal: Hue, hair: f32) {
    let mut o = On { m, s, l, seat: *seat, b, f };
    let (base, second) = (c.base, c.trim());
    let front = |o: &On, x: f32, y: f32, off: f32| { let q = o.l.before(x, y); let n = o.l.looks((x / 9.0).clamp(-1.0, 1.0).asin(), y); q + v3(n.x, 0.0, n.z).normalize() * off };
    let rim = |o: &mut On, x: f32, r: [f32; 2], off: f32, thick: f32, c: Hue, square: f32| { let n = 24; let pts: Vec<Vec3> = (0..=n).map(|i| { let a = i as f32 / n as f32 * TAU; front(o, x + spow(a.sin(), square) * r[0], -0.1 + spow(a.cos(), square) * r[1], off) }).collect(); o.pipe(&pts, [thick, thick], c, Stuff::Gloss); };
    let lens = |o: &mut On, x: f32, r: [f32; 2], off: f32, c: Hue, square: f32, a_: f32| { let uv = o.s.plain(c); let _ = a_; let mk = o.m.make(Stuff::Glass, 0.0); let (q, n) = (5, 20); let pts: Vec<Vec3> = (0..=q).flat_map(|i| (0..=n).map(move |j| (i, j))).map(|(i, j)| { let (v, a) = (i as f32 / q as f32, -(j as f32) / n as f32 * TAU); front(o, x + spow(a.sin(), square) * r[0] * v, -0.1 + spow(a.cos(), square) * r[1] * v, off + 0.35 * (1.0 - v * v)) }).collect(); let (seat, head) = (o.seat, o.b.head); o.m.grid(q + 1, n + 1, mk, |i, j| (seat.put(pts[i * (n + 1) + j]), uv, Hold::one(head), Vec3::ONE)); };
    let arms = |o: &mut On, y: f32, r: f32, c: Hue| for q in [1.0f32, -1.0] { let a = front(o, q * (EYE + 2.9), y, 0.7); let e = o.l.bone(q * 1.62, 0.6) + v3(q * 0.35, 0.0, 0.0); o.pipe(&[a, a.lerp(e, 0.35) + v3(q * 0.9, 0.0, 0.0), e, e + v3(-q * 0.2, -1.6, 1.8)], [r, r], c, Stuff::Gloss); };
    match w {
        OnFace::Glasses | OnFace::Round | OnFace::Shades => {
            let (r, sq) = match w { OnFace::Round => ([2.9, 2.7], 1.0), OnFace::Shades => ([3.3, 2.1], 0.72), _ => ([3.2, 2.3], 0.70) };
            for q in [1.0f32, -1.0] { if w == OnFace::Shades { lens(&mut o, q * (EYE + 0.05), r, 1.15, tone(base, -0.2), sq, 1.0); } rim(&mut o, q * (EYE + 0.05), r, 1.2, if w == OnFace::Round { 0.13 } else { 0.22 }, if w == OnFace::Round { base } else { base }, sq); }
            let (a, d) = (front(&o, 1.5, 0.4, 1.25), front(&o, -1.5, 0.4, 1.25));
            o.pipe(&[a, (a + d) * 0.5 + v3(0.0, 0.3, -0.25), d], [0.17, 0.17], base, Stuff::Gloss);
            arms(&mut o, 0.5, 0.17, base);
        }
        OnFace::Goggles => { for q in [1.0f32, -1.0] { lens(&mut o, q * EYE, [2.9, 2.5], 1.3, hex(0xC06A2A), 0.85, 1.0); rim(&mut o, q * EYE, [3.1, 2.7], 1.3, 0.62, second, 0.85); } let (a, d) = (front(&o, 1.4, 0.0, 1.4), front(&o, -1.4, 0.0, 1.4)); o.pipe(&[a, d], [0.5, 0.5], metal, Stuff::Metal); o.band(&|_| 0.4, 2.2, hair * 0.5 + 0.2, 0.35, base, Stuff::Leather, [TAU - 1.02, 1.02]); }
        OnFace::Monocle => { rim(&mut o, EYE, [2.7, 2.7], 1.0, 0.22, metal, 1.0); let a = front(&o, EYE + 2.4, -1.4, 1.0); o.pipe(&[a, a + v3(1.2, -4.0, 0.6), a + v3(1.0, -9.0, 2.0)], [0.12, 0.12], metal, Stuff::Metal); }
        OnFace::Patch => { lens(&mut o, EYE, [2.9, 2.6], 0.9, base, 0.9, 1.0); o.band(&|a| 2.2 + 3.0 * a.sin(), 0.9, hair * 0.6 + 0.15, 0.25, base, Stuff::Leather, [PI, -PI]); }
        OnFace::Visor => { let uv = o.s.tinted(second, GLOW); let mk = o.m.make(Stuff::Glass, 0.6); let (r, n) = (4, o.f.n(28, 14)); let pts: Vec<Vec3> = (0..=r).flat_map(|i| (0..=n).map(move |j| (i, j))).map(|(i, j)| { let (v, u) = (i as f32 / r as f32, 1.0 - j as f32 / n as f32 * 2.0); let a = u * 1.35; o.at(a, 1.9 - v * 3.8 + 0.6 * u * u, 1.1 + 0.9 * (1.0 - u * u)) }).collect(); let (seat, head) = (o.seat, o.b.head); o.m.cloth(r + 1, n + 1, mk, Edge { thick: 0.3 * seat.k, deep: 0.3 * seat.k, on: [true; 4] }, |i, j| (seat.put(pts[i * (n + 1) + j]), uv, Hold::one(head), Vec3::ONE)); o.band(&|_| 1.9, 0.9, 1.3, 0.4, base, Stuff::Gloss, [1.4, -1.4]); for q in [1.0f32, -1.0] { let p = o.l.bone(q * 1.5, 0.6); o.block(p + v3(q * 0.9, 0.0, 0.0), v3(1.4, 3.4, 4.0), Quat::IDENTITY, 0.5, base, Stuff::Gloss); } }
        OnFace::Mask | OnFace::Bandana | OnFace::Respirator => {
            let (hi, lo) = if w == OnFace::Bandana { (-2.2, -11.5) } else { (-2.4, -8.9) };
            let p = o.s.finer(20.0, 10.0, 0.9);
            let dd = p.dot();
            let c2 = *c;
            o.s.fill(&p, |x, y| { let q = c2.at(x, y, dd); if w == OnFace::Mask { tone(q, -0.3 * bell(((y / 2.4).fract() - 0.03) / 0.07) * (y > 1.5 && y < 8.5) as i32 as f32) } else { q } });
            let mk = o.m.make(c.weave.stuff(), 0.85);
            let (r, n) = (o.f.n(12, 6), o.f.n(28, 14));
            let pts: Vec<Vec3> = (0..=r).flat_map(|i| (0..=n).map(move |j| (i, j))).map(|(i, j)| { let (v, u) = (i as f32 / r as f32, 1.0 - j as f32 / n as f32 * 2.0); let a = u * 1.25; let y = lerp(hi + 0.9 * u * u, if w == OnFace::Bandana { lerp(lo, -6.0, u.abs()) } else { lerp(lo, -6.2, u * u) }, v); let q = if y > -8.6 { o.l.skin(a, y) } else { let t = o.l.skin(a, -8.6); v3(t.x, y, t.z + 0.25 * (-8.6 - y)) }; let d = v3(a.sin(), 0.0, -a.cos()); q + d * (0.45 + if w == OnFace::Bandana { 0.9 * v } else { 0.35 * bell(u / 0.35) * (1.0 - v) }) }).collect();
            let (seat, head) = (o.seat, o.b.head);
            o.m.cloth(r + 1, n + 1, mk, Edge { thick: 0.22 * seat.k, deep: 0.5 * seat.k, on: [true; 4] }, |i, j| (seat.put(pts[i * (n + 1) + j]), p.share(j as f32 / n as f32, i as f32 / r as f32), Hold::one(head), Vec3::ONE));
            if w == OnFace::Respirator { for q in [1.0f32, -1.0] { let p = front(&o, q * 3.4, -5.8, 0.6); o.lathe(p, v3(q * 0.75, -0.25, -0.7).normalize(), &[(0.0, 2.0), (0.4, 2.3), (1.8, 2.3), (2.2, 1.9), (2.2, 0.0)], second, Stuff::Gloss); } let p = front(&o, 0.0, -5.4, 0.6); o.lathe(p, Vec3::NEG_Z, &[(0.0, 1.4), (1.0, 1.4), (1.3, 1.0), (1.3, 0.0)], metal, Stuff::Metal); }
            if w != OnFace::Mask { o.band(&|_| -2.6, 1.3, hair * 0.5 + 0.2, 0.3, base, Stuff::Cloth, [TAU - 1.2, 1.2]); } else { for q in [1.0f32, -1.0] { let a = front(&o, q * 6.2, -3.0, 0.4); let e = o.l.bone(q * 1.7, -1.0) + v3(q * 0.5, 0.0, 0.6); o.pipe(&[a, e], [0.12, 0.12], hex(0xF0EEE8), Stuff::Cloth); } }
        }
    }
}

/// Something small that is worn in the hair or before it.
#[derive(Clone, Copy, Debug)]
pub enum Token {
    /// a flower over one temple; and one on a pin, with what swings from it
    Flower(Hue),
    Pin(Hue, Hue),
    Leaves,
    Laurel(Hue),
    /// pushed up on the brow: goggles, and a lamp that one sees by under the ground
    Goggles(Hue, Hue),
    Lamp(Hue),
    /// something let in behind an ear, with a light on it
    Port(Hue),
}
/// How many links hang from a head already: whatever is put there next has the one after them.
fn taken(b: &Bones, w: &[crate::hair::Swing]) -> u8 {
    let (first, n) = b.links[0];
    w.iter().filter(|q| (first..first + n).contains(&q.first)).map(|q| q.links.len() as u8).sum()
}
/// `hair`: how far that stands off the skull.
#[allow(clippy::too_many_arguments)]
pub fn token(m: &mut Mesh, s: &mut Sheet, l: &Lines, seat: &Seat, b: &Bones, f: Fine, t: Token, hair: f32, swings: &mut Vec<crate::hair::Swing>) {
    let mut o = On { m, s, l, seat: *seat, b, f };
    let strap = |o: &mut On, y: f32, c: Hue| o.band(&|_| y, 1.7, hair + 0.15, 0.28, c, Stuff::Leather, [PI, -PI]);
    let bloom = |o: &mut On, p: Vec3, out: Vec3, size: f32, c: Hue| {
        let (x, y) = { let x = Vec3::Y.cross(out).normalize_or(Vec3::X); (x, out.cross(x)) };
        for i in 0..5 {
            let (sn, cs) = (i as f32 / 5.0 * TAU).sin_cos();
            let d = (x * cs + y * sn + out * 0.35).normalize();
            o.lathe(p + d * size * 0.25, d, &[(0.0, size * 0.16), (size * 0.5, size * 0.44), (size * 0.95, size * 0.34), (size * 1.2, 0.0)], tone(c, if i % 2 == 0 { 0.0 } else { 0.16 }), Stuff::Cloth);
        }
        o.lathe(p + out * size * 0.1, out, &[(0.0, size * 0.34), (size * 0.25, size * 0.30), (size * 0.36, 0.0)], hex(0xF2CC5A), Stuff::Cloth);
    };
    match t {
        Token::Flower(c) => {
            let p = o.at(-1.15, 5.6, hair + 0.7);
            let out = v3(p.x, 1.0, p.z * 0.7).normalize();
            bloom(&mut o, p, out, 1.9, c);
            for q in [-1.0f32, 1.0] { o.lathe(p - out * 0.3, v3(out.x * 0.3, -0.5, q).normalize(), &[(0.0, 0.3), (1.0, 0.75), (2.3, 0.0)], hex(0x6A9A50), Stuff::Cloth); }
        }
        Token::Pin(c, metal) => {
            let p = o.at(-1.45, 8.4, hair + 0.7);
            let out = v3(p.x, 2.0, p.z * 0.4).normalize();
            o.pipe(&[p - v3(1.2, -2.2, -3.4), p + v3(1.6, 0.4, -4.0)], [0.16, 0.12], metal, Stuff::Metal);
            bloom(&mut o, p, out, 1.7, c);
            let at = o.put(p + v3(-0.5, -1.0, 0.0));
            let d = Vec3::NEG_Y * 2.2 * o.seat.k;
            let w = crate::hair::Swing { at, links: vec![d; 2], first: b.links[0].0 + taken(b, swings), stiff: 0.05, root: 0.0, drag: 0.08, weight: 1.0, thick: 0.3, back: false, arms: true };
            if taken(b, swings) + 2 <= b.links[0].1 {
                for i in 0..4 {
                    let q = at + d * (i as f32 + 0.5) * 0.5;
                    let uv = o.plain(if i % 2 == 0 { metal } else { c });
                    let mk = o.m.make(Stuff::Metal, 0.4);
                    let h = crate::hair::follow(&w, Some(b.head), q);
                    o.m.block(q, v3(0.34, 0.9, 0.34) * o.seat.k, Quat::IDENTITY, 0.14 * o.seat.k, Vec2::ONE, uv, &|_| h, Vec3::ONE, mk);
                }
                swings.push(w);
            }
        }
        Token::Leaves => for i in 0..9 {
            let a = (i as f32 / 8.0 * 2.0 - 1.0) * 1.35;
            let p = o.at(a, 7.6 + 0.5 * (i % 2) as f32, hair + 0.5);
            let d = v3(a.cos() * if i % 2 == 0 { 0.9 } else { -0.9 }, 0.55, a.sin() * 0.9).normalize();
            o.lathe(p, d, &[(0.0, 0.22), (0.9, 0.62), (2.0, 0.44), (3.0, 0.0)], if i % 3 == 0 { hex(0x8CB054) } else { hex(0x689648) }, Stuff::Cloth);
        },
        Token::Laurel(c) => for i in 0..7 { for q in [1.0f32, -1.0] {
            let a = q * (0.30 + i as f32 * 0.26);
            let p = o.at(a, 7.2 + 0.18 * i as f32, hair + 0.45);
            let d = v3(-q * a.cos().abs(), if i % 2 == 0 { 0.75 } else { -0.15 }, -a.sin().abs() * 0.6).normalize();
            o.lathe(p, d, &[(0.0, 0.18), (0.7, 0.50), (1.5, 0.38), (2.3, 0.0)], tone(c, if i % 2 == 0 { 0.0 } else { 0.18 }), Stuff::Metal);
        } },
        Token::Goggles(metal, glass) => {
            strap(&mut o, 7.2, hex(0x54382A));
            for q in [1.0f32, -1.0] {
                let p = o.at(q * 0.36, 7.3, hair + 0.3);
                let d = v3(q * 0.30, 0.22, -1.0).normalize();
                o.lathe(p, d, &[(0.0, 2.5), (1.1, 2.5), (1.4, 2.2), (1.1, 1.95)], metal, Stuff::Metal);
                o.lathe(p + d * 0.75, d, &[(0.0, 2.0), (0.28, 1.6), (0.36, 0.0)], glass, Stuff::Glass);
            }
            let p = o.at(0.0, 7.3, hair + 0.7);
            o.block(p, v3(1.5, 0.8, 0.6), Quat::IDENTITY, 0.2, metal, Stuff::Metal);
        }
        Token::Lamp(metal) => {
            strap(&mut o, 7.4, hex(0x54382A));
            let (p, d) = (o.at(0.0, 7.5, hair + 0.3), v3(0.0, 0.12, -1.0).normalize());
            o.lathe(p, d, &[(0.0, 1.9), (1.4, 1.9), (1.9, 2.3), (1.7, 1.7)], metal, Stuff::Metal);
            o.lathe(p + d * 1.35, d, &[(0.0, 1.7), (0.2, 1.3), (0.25, 0.0)], hex(0xFFECAA), Stuff::Glow);
        }
        Token::Port(lit) => {
            for q in [1.0f32, -1.0] { let p = o.l.bone(q * 1.85, 0.8); let d = v3(q, 0.1, 0.35).normalize(); o.lathe(p, d, &[(-0.3, 1.5), (0.5, 1.45), (0.8, 1.1), (0.7, 0.8)], hex(0x24242E), Stuff::Gloss); if q < 0.0 { o.lathe(p + d * 0.6, d, &[(0.0, 0.75), (0.12, 0.6), (0.14, 0.0)], lit, Stuff::Glow); } }
        }
    }
}
/// What hangs from the lobes of both ears, and swings.
#[allow(clippy::too_many_arguments)]
pub fn drops(m: &mut Mesh, s: &mut Sheet, l: &Lines, seat: &Seat, b: &Bones, a: Hue, c: Hue, long: usize, swings: &mut Vec<crate::hair::Swing>) {
    let root = l.bone(87f32.to_radians(), -0.72);
    for q in [-1.0f32, 1.0] {
        let used = taken(b, swings);
        if used + 1 > b.links[0].1 { return; }
        let at = seat.put(v3(q * (root.x + 0.62), -2.95, root.z + 0.30));
        let w = crate::hair::Swing { at, links: vec![Vec3::NEG_Y * (1.3 + 1.1 * long as f32) * seat.k], first: b.links[0].0 + used, stiff: 0.05, root: 0.0, drag: 0.08, weight: 1.0, thick: 0.25, back: false, arms: true };
        for i in 0..=long {
            let p = at + Vec3::NEG_Y * (0.35 + 1.15 * i as f32) * seat.k;
            let uv = s.plain(if i % 2 == 0 { a } else { c });
            let mk = m.make(if i % 2 == 0 { Stuff::Metal } else { Stuff::Gloss }, 0.45);
            let h = crate::hair::follow(&w, Some(b.head), p);
            m.lathe(p + Vec3::Y * 0.5 * seat.k, Vec3::NEG_Y, Vec3::Z, &[(0.0, 0.10), (0.35, 0.36), (0.70, 0.30), (1.0, 0.0)].map(|(x, y)| (x * seat.k, y * seat.k)), 8, 1.0, uv, &|_| h, Vec3::ONE, mk);
        }
        swings.push(w);
    }
}
