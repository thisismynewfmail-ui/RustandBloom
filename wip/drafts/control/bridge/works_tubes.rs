//! The glasses in the cabin of a great works: the great tube of the master desk, the six small ones beside it, a lamp in every hole of its two boards, and what she has typed last on the paper.
//!
//! It is one flat picture for all of them, drawn here with lines and points eight times a second as long as somebody is near enough to see it, and cut into ten panes that lie before the glasses of the machine
//! (`bloom_mill::station::control::pane`): one heap, one call, and no second camera. It is drawn from what the picture has been told of the house already ([`Look`](bloom_core::life::mill::look::Look)); nobody is asked anything for it.
//!
//! On the great tube is the same drawing as on the page of the desk (`life/mill/board.rs`). In the small ones one sees out of six of the machines, one after the other, as far as there is somebody in them who is awake: they look into the
//! lens, and so they look at whoever stands before the desk.

use crate::conv;
use crate::great::{self, Great};
use crate::works::{Here, Moment};
use bloom_core::droid::basic_face::glyph;
use bloom_core::life::mill::board::{drawing, spot, HUB, RIM};
use bloom_core::life::mill::control::in_the_wall;
use bloom_core::life::mill::look::{Seen, Station};
use bloom_mill::station::control::{pane, BOARDS, PANES, PORTS, TUBE};
use glam::{Affine3A, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Image, ImageTexture, MeshInstance3D, ShaderMaterial};
use godot::prelude::*;

/// So wide and so high is the picture.
const W: usize = 1024;
const H: usize = 512;
/// From so far away nobody reads it any more, metres; and so often it is drawn anew, seconds.
const FAR: f32 = 15.0;
const OFTEN: f32 = 0.12;
/// Which part of the drawing of the desk the great tube has room for: from its left edge, from so far down, so wide and so high.
const CUT: [f32; 4] = [0.0, 100.0, 700.0, 517.0];
/// So many lines of the paper there is room for.
const LINES: usize = 9;

/// Where a pane lies in the picture: its corner, and how wide and high it is.
fn part(n: usize) -> [usize; 4] {
    match n {
        TUBE => [0, 0, 512, 378],
        PORTS..=6 => { let k = n - PORTS; [516 + k % 3 * 128, 4 + k / 3 * 128, 120, 120] }
        BOARDS | 8 => [512 + (n - BOARDS) * 256, 260, 252, 112],
        _ => [0, 380, 256, 130],
    }
}
/// The picture itself: a byte for each point, how brightly it burns.
struct Sheet(Vec<u8>);
impl Sheet {
    fn put(&mut self, x: i32, y: i32, v: u8) {
        if x >= 0 && y >= 0 && (x as usize) < W && (y as usize) < H { let q = &mut self.0[y as usize * W + x as usize]; *q = (*q).max(v); }
    }
    fn fill(&mut self, [x, y, w, h]: [usize; 4], v: u8) {
        for j in y..(y + h).min(H) { self.0[j * W + x..j * W + (x + w).min(W)].fill(v); }
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, v: f32) {
        let n = r.ceil() as i32 + 1;
        let (cx, cy) = (x.floor() as i32, y.floor() as i32);
        for j in -n..=n { for i in -n..=n {
            let d = ((cx + i) as f32 + 0.5 - x).hypot((cy + j) as f32 + 0.5 - y);
            let k = (r + 0.5 - d).clamp(0.0, 1.0);
            if k > 0.0 { self.put(cx + i, cy + j, (v * k * 255.0) as u8); }
        } }
    }
    /// A hole in what is there.
    fn hole(&mut self, x: f32, y: f32, r: f32) {
        let n = r.ceil() as i32;
        for j in -n..=n { for i in -n..=n { if ((i * i + j * j) as f32) <= r * r { let (q, k) = (x as i32 + i, y as i32 + j); if q >= 0 && k >= 0 && (q as usize) < W && (k as usize) < H { self.0[k as usize * W + q as usize] = 0; } } } }
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], v: f32) {
        let n = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).ceil().max(1.0) as i32;
        for i in 0..=n { let k = i as f32 / n as f32; self.put((a[0] + (b[0] - a[0]) * k) as i32, (a[1] + (b[1] - a[1]) * k) as i32, (v * 255.0) as u8); }
    }
    fn frame(&mut self, [x, y, w, h]: [f32; 4], v: f32) {
        for (a, b) in [([x, y], [x + w, y]), ([x + w, y], [x + w, y + h]), ([x + w, y + h], [x, y + h]), ([x, y + h], [x, y])] { self.line(a, b, v); }
    }
    /// Letters of three by five, `k` points to each of their own.
    fn word(&mut self, x: i32, y: i32, s: &str, k: i32, v: f32) {
        for (i, c) in s.chars().enumerate() {
            let g = glyph(c);
            for (j, row) in g.iter().enumerate() { for q in 0..3 { if row >> (2 - q) & 1 == 1 { for a in 0..k { for b in 0..k { self.put(x + (i as i32 * 4 + q) * k + a, y + j as i32 * k + b, (v * 255.0) as u8); } } } } }
        }
    }
}
/// From the drawing of the desk on to the great tube.
fn on(p: [f32; 2]) -> [f32; 2] {
    let [x, y, w, h] = part(TUBE).map(|v| v as f32);
    [x + (p[0] - CUT[0]) / CUT[2] * w, y + (p[1] - CUT[1]) / CUT[3] * h]
}
fn is_on(p: [f32; 2]) -> bool {
    p[1] > CUT[1] + 2.0 && p[1] < CUT[1] + CUT[3] - 2.0
}
/// What never moves on it.
fn ground(house: u8) -> Vec<u8> {
    let mut s = Sheet(vec![0; W * H]);
    let d = drawing(house);
    for l in &d.lines {
        let v = match l.kind.as_str() { "rail" => 0.34, "cups" => 0.24, _ => 0.15 };
        for b in &l.bits { for w in b.windows(2) { if is_on(w[0]) && is_on(w[1]) { s.line(on(w[0]), on(w[1]), v); } } }
    }
    for b in d.boxes.iter().filter(|b| b.works && is_on([b.at[0], b.at[1]])) {
        let (a, c) = (on([b.at[0], b.at[1]]), on([b.at[0] + b.at[2], b.at[1] + b.at[3]]));
        s.frame([a[0], a[1], c[0] - a[0], c[1] - a[1]], 0.45);
    }
    let hub = on(HUB);
    for r in RIM { for i in 0..220 { let a = i as f32 / 220.0 * std::f32::consts::TAU; let p = on([HUB[0] + r * a.cos(), HUB[1] + r * a.sin()]); s.put(p[0] as i32, p[1] as i32, 90); } }
    s.dot(hub[0], hub[1], 4.0, 0.3);
    s.word(on([148.0, 0.0])[0] as i32 - 38, 6, "RIGHT WALL", 2, 0.75);
    s.word(on([552.0, 0.0])[0] as i32 - 34, 6, "LEFT WALL", 2, 0.75);
    s.0
}
/// How a station stands, for a lamp: how bright, and does it blink?
fn burns(s: &Station, t: f32) -> f32 {
    let on = |every: f32| ((t / every).fract() < 0.55) as u8 as f32;
    if s.stuck { 0.15 + 0.85 * on(0.5) } else if s.dark { 0.0 } else if s.halt || s.still { 0.25 + 0.55 * on(1.6) } else if s.doing.is_some() { 0.9 } else { 0.16 }
}

#[derive(Default)]
pub struct Tubes {
    node: Option<(Gd<MeshInstance3D>, Gd<ShaderMaterial>, Gd<Image>, Gd<ImageTexture>)>,
    ground: Vec<u8>,
    sheet: Vec<u8>,
    wait: f32,
    /// who is looked at in each of the small ones: at which station, and since when
    ports: [(u16, f32); 6],
    next: usize,
}
impl Drop for Tubes {
    fn drop(&mut self) {
        if let Some((n, ..)) = self.node.as_mut().filter(|n| n.0.is_instance_valid()) { n.queue_free(); }
    }
}
impl Tubes {
    /// Once in every picture, of a great house.
    pub fn show(&mut self, h: &Here, g: &Great, m: &mut Moment) {
        let Some(st) = g.plan.machines.iter().position(|q| q.id == "control") else { return };
        let room = h.room * g.plan.machines[st].at;
        let far = room.transform_point3(Vec3::new(0.0, 2.0, 2.0)).distance(m.eye);
        if far > FAR { if let Some((n, ..)) = &mut self.node { n.set_visible(false); } self.wait = 0.0; return; }
        let there = h.look.stations.iter().find(|s| s.st as usize == st);
        let lit = there.is_none_or(|s| !s.dark && !s.still);
        if self.node.is_none() { self.is_hung_up(h, &room, m.on); }
        self.wait -= m.dt;
        if self.wait <= 0.0 {
            self.wait = OFTEN;
            crate::laps::lap("works: tubes", || self.draws(h, g, m.clock));
            if let Some((_, _, img, tex)) = &mut self.node {
                img.set_data(W as i32, H as i32, false, Format::L8, &PackedByteArray::from(self.sheet.as_slice()));
                tex.update(&*img);
            }
        }
        if let Some((n, mat, ..)) = &mut self.node {
            n.set_visible(true);
            mat.set_shader_parameter("lit", &(lit as u8 as f32).to_variant());
        }
    }
    /// The ten of them, in one piece: where each lies in the room of the machine, which part of the picture is on it, and what sort of glass it is.
    fn is_hung_up(&mut self, h: &Here, room: &Affine3A, on: &mut Gd<Node3D>) {
        let (mut p, mut uv, mut own, mut sort) = (PackedVector3Array::new(), PackedVector2Array::new(), PackedVector2Array::new(), PackedColorArray::new());
        let mut idx = PackedInt32Array::new();
        for n in 0..PANES {
            let q = pane(n);
            let [x, y, w, k] = part(n).map(|v| v as f32);
            // (0 a tube, 0.5 lamps in a board, 1 ink on paper; and is it round)
            let kind = Color::from_rgb(if n < BOARDS { 0.0 } else if n < BOARDS + 2 { 0.5 } else { 1.0 }, q.round as u8 as f32, 0.0);
            let first = p.len() as i32;
            for (a, b) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                // (whoever looks at it has its own +x on their left)
                p.push(conv::v3(q.at.transform_point3(Vec3::new((0.5 - a) * 2.0 * q.half[0], (0.5 - b) * 2.0 * q.half[1], -0.010))));
                uv.push(Vector2::new((x + a * w) / W as f32, (y + b * k) / H as f32));
                own.push(Vector2::new(a, b));
                sort.push(kind);
            }
            for i in [0, 1, 2, 0, 2, 3] { idx.push(first + i); }
        }
        let mut all = VarArray::new();
        all.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        all.set(ArrayType::VERTEX.ord() as usize, &p.to_variant());
        all.set(ArrayType::TEX_UV.ord() as usize, &uv.to_variant());
        all.set(ArrayType::TEX_UV2.ord() as usize, &own.to_variant());
        all.set(ArrayType::COLOR.ord() as usize, &sort.to_variant());
        all.set(ArrayType::INDEX.ord() as usize, &idx.to_variant());
        let mut mesh = ArrayMesh::new_gd();
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &all.upcast_any_array());
        self.ground = ground(h.house);
        self.sheet = self.ground.clone();
        let Some(img) = Image::create_from_data(W as i32, H as i32, false, Format::L8, &PackedByteArray::from(self.sheet.as_slice())) else { return };
        let Some(tex) = ImageTexture::create_from_image(&img) else { return };
        let mut mat = crate::world::shader("res://shaders/works_panes.gdshader");
        mat.set_shader_parameter("sheet", &tex.to_variant());
        let glow = if great::black(h.house) == 1 { Vector3::new(1.0, 0.27, 0.16) } else { Vector3::new(0.34, 1.0, 0.56) };
        mat.set_shader_parameter("glow", &glow.to_variant());
        let mut n = MeshInstance3D::new_alloc();
        n.set_mesh(&mesh);
        n.set_material_override(&mat);
        n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        n.set_as_top_level(true);
        n.set_transform(conv::xf(room, 1.0));
        on.add_child(&n);
        self.node = Some((n, mat, img, tex));
    }
    fn draws(&mut self, h: &Here, g: &Great, t: f32) {
        let mut s = Sheet(std::mem::take(&mut self.sheet));
        s.0.copy_from_slice(&self.ground);
        let d = drawing(h.house);
        // ---- the boxes on the great tube, and the lamp of each in its hole
        for q in &h.look.stations {
            let v = burns(q, t);
            let Some(b) = d.boxes.get(q.st as usize).filter(|b| b.works) else { continue };
            if v > 0.3 && is_on([b.at[0], b.at[1]]) {
                let (a, c) = (on([b.at[0], b.at[1]]), on([b.at[0] + b.at[2], b.at[1] + b.at[3]]));
                for y in (a[1] as i32 + 2)..(a[1] as i32 + 7) { for x in (a[0] as i32 + 2)..(c[0] as i32 - 1) { s.put(x, y, (v * 190.0) as u8); } }
            }
            let Some((w, r, c)) = in_the_wall(q.id) else { continue };
            let [x, y, wide, high] = part(BOARDS + w).map(|v| v as f32);
            // (on both boards column A is by the middle of the desk)
            let u = (c as f32 + 0.5) / 7.0;
            s.dot(x + wide * if w == 0 { u } else { 1.0 - u }, y + high * (r as f32 + 0.5) / 8.0, 3.6, v);
        }
        // ---- everybody who goes, rides or lies anywhere
        for w in &h.look.ways {
            let way = g.net.way(w.tr);
            let wheel = if w.id.starts_with("great.p") || w.id.starts_with("great.up") || w.id.starts_with("great.dn") { Some(0) } else if w.id.starts_with("small.") && !w.id.ends_with("rise") { Some(1) } else { None };
            for (at, q) in &w.on {
                let (r, v) = match &q.is { Seen::Empty => continue, Seen::Soul(_) | Seen::Pair(..) => (1.7, 1.0), Seen::Part(_) => (0.9, 0.55), _ => (1.0, 0.6) };
                let p = spot(h.house, way.at(*at).0, wheel).1;
                if is_on(p) { let p = on(p); s.dot(p[0], p[1], r, v); }
            }
        }
        // ---- the hand of the beat
        let beat = crate::great_shade::beat(h).fract() as f32 * std::f32::consts::TAU;
        let hub = on(HUB);
        s.line(hub, [hub[0] + 13.0 * beat.sin(), hub[1] - 13.0 * beat.cos()], 0.9);
        self.looks_in(&mut s, h, t);
        // ---- and the paper
        if let Some(desk) = &h.look.desk {
            let [x, y, ..] = part(PANES - 1).map(|v| v as i32);
            let n = desk.lines.len().saturating_sub(LINES);
            for (i, l) in desk.lines[n..].iter().enumerate() { s.word(x + 6, y + 8 + i as i32 * 13, &l.chars().take(60).collect::<String>(), 1, 0.95); }
        }
        self.sheet = s.0;
    }
    /// The six small ones: out of whichever machine has somebody in it who is awake. They look into the lens; now and then they shut their eyes; and after a while it is somebody else.
    fn looks_in(&mut self, s: &mut Sheet, h: &Here, t: f32) {
        let who = |q: &Station| q.doing.as_ref().filter(|d| d.job.awake).and_then(|d| d.who.iter().flatten().find(|p| matches!(p.is, Seen::Soul(_)))).map(|p| p.plate.lot);
        let all: Vec<(u16, u32)> = h.look.stations.iter().filter_map(|q| Some((q.st, who(q)?))).collect();
        for k in 0..6 {
            let [x, y, w, _] = part(PORTS + k).map(|v| v as f32);
            let (st, since) = self.ports[k];
            let now = all.iter().find(|q| q.0 == st).copied();
            if now.is_none() || t - since > 7.0 + 1.3 * k as f32 {
                let taken: Vec<u16> = self.ports.iter().map(|p| p.0).collect();
                let n = all.len().max(1);
                let new = (0..all.len()).map(|i| all[(self.next + i) % n]).find(|q| !taken.contains(&q.0));
                if let Some(q) = new { self.ports[k] = (q.0, t); self.next = (self.next + 1) % n; } else if now.is_none() { self.ports[k] = (u16::MAX, t); }
            }
            let (st, since) = self.ports[k];
            let c = [x + w * 0.5, y + w * 0.5];
            // (it blinks as it goes from one to the other)
            let open = ((t - since) / 0.35).clamp(0.0, 1.0);
            let Some((_, lot)) = all.iter().find(|q| q.0 == st).copied() else {
                for i in 0..26 { let r = bloom_core::rng::hash01(k as u64, &[(t * 9.0) as i64, i]); let q = bloom_core::rng::hash01(k as u64 + 9, &[(t * 9.0) as i64, i]); s.dot(x + w * (0.15 + 0.7 * r), y + w * (0.15 + 0.7 * q), 0.8, 0.22); }
                continue;
            };
            let d = |i: i64| bloom_core::rng::hash01(lot as u64, &[i, 0x7B]);
            // ---- head and shoulders, as they stand out against a lamp: each a little different
            let (hw, hh) = (22.0 + 5.0 * d(1), 27.0 + 4.0 * d(2));
            let sway = (t * (0.5 + 0.4 * d(3)) + 6.0 * d(4)).sin() * 2.5;
            let q = [c[0] + sway, c[1] - 2.0];
            for i in 0..90 {
                let a = i as f32 / 90.0 * std::f32::consts::TAU;
                let (e, f) = (a.cos(), a.sin());
                s.dot(q[0] + hw * e.signum() * e.abs().powf(0.75), q[1] + hh * f.signum() * f.abs().powf(0.75), 1.0, 0.55 * open);
            }
            for m in [-1.0f32, 1.0] {
                s.line([q[0] + m * 7.0, q[1] + hh], [q[0] + m * 8.0, q[1] + hh + 8.0], 0.45 * open);
                s.line([q[0] + m * 8.0, q[1] + hh + 8.0], [q[0] + m * 34.0, q[1] + hh + 16.0], 0.45 * open);
                // (what somebody has at their ears, or on their head)
                if d(5) > 0.5 { s.line([q[0] + m * hw * 0.8, q[1] - hh * 0.7], [q[0] + m * (hw * 1.1 + 6.0 * d(6)), q[1] - hh * (1.1 + 0.3 * d(7))], 0.5 * open); }
                // ---- the eyes
                let every = 3.1 + 3.0 * d(8);
                let shut = (t / every + d(9)).fract() * every < 0.16;
                let e = [q[0] + m * 9.5, q[1] - 2.0 + 3.0 * d(10)];
                if shut { s.line([e[0] - 5.0, e[1]], [e[0] + 5.0, e[1]], 0.9 * open); } else { s.dot(e[0], e[1], 5.2 * open.max(0.2), open); s.hole(e[0], e[1], 1.6); }
            }
            let name = format!("{lot}");
            s.word(c[0] as i32 - name.len() as i32 * 4, (y + w - 22.0) as i32, &name, 2, 0.7 * open);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No pane lies on another in the picture, and each is as wide for its height as the glass that it lies before.
    #[test]
    fn every_glass_has_its_own_part_of_the_picture() {
        for n in 0..PANES {
            let [x, y, w, h] = part(n);
            assert!(x + w <= W && y + h <= H, "{n} hangs out of it");
            let q = pane(n);
            let (is, wants) = (w as f32 / h as f32, q.half[0] / q.half[1]);
            assert!((is / wants - 1.0).abs() < 0.04, "{n}: {is:.2} and {wants:.2}");
            for k in 0..n { let [a, b, c, d] = part(k); assert!(x + w <= a || a + c <= x || y + h <= b || b + d <= y, "{n} lies on {k}"); }
        }
    }
    /// What is drawn of a house once and for all is there, in both of them, and is not one white sheet.
    #[test]
    fn there_is_something_to_be_seen_on_the_tube() {
        for house in [2u8, 3] {
            let v = ground(house);
            let [x, y, w, h] = part(TUBE);
            let lit = (y..y + h).flat_map(|j| v[j * W + x..j * W + x + w].iter()).filter(|p| **p > 20).count();
            assert!(lit > w * h / 40 && lit < w * h / 3, "house {house}: {lit}");
            assert_eq!(v.iter().enumerate().filter(|(i, p)| **p > 0 && (i % W >= w || i / W >= h)).count(), 0, "something is drawn beside it");
        }
    }
}
