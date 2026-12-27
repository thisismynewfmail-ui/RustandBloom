//! The chart: contour lines, coasts, rivers and roads as light on black glass.
//!
//! It is worked out afresh for whatever part of the world is looked at, for every pixel of the
//! glass, and so its lines are equally fine from the whole continent down to one street. Where
//! there is nothing to show it lets through what lies behind it (`plate::circuit`).

use super::map::{mi, Biome, Map, CELL, SEA};
use crate::color::Canvas;
use glam::Vec2;

/// What part of the world, and how much of it to a pixel.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub x: f32,
    pub z: f32,
    pub step: f32,
    pub w: i32,
    pub h: i32,
}

const COAST: [f32; 3] = [64.0, 230.0, 214.0];
const WATER: [f32; 3] = [88.0, 196.0, 232.0];
const ROAD: [f32; 3] = [255.0, 164.0, 46.0];

/// Lay a colour over a pixel.
fn over(p: &mut [u8; 4], c: [f32; 3], a: f32) {
    let a = a.clamp(0.0, 1.0);
    let under = p[3] as f32 / 255.0;
    let all = a + under * (1.0 - a);
    if all > 0.0 {
        for i in 0..3 {
            p[i] = ((c[i] * a + p[i] as f32 * under * (1.0 - a)) / all) as u8;
        }
        p[3] = (all * 255.0) as u8;
    }
}

/// How much of each pixel some lines cover: laid on all at once, so that they do not shine twice
/// where they meet.
struct Lines {
    w: i32,
    h: i32,
    on: Vec<f32>,
}

/// A line from one point to another, so many pixels wide.
fn line(c: &mut Lines, a: Vec2, b: Vec2, wide: f32) {
    let r = wide * 0.5 + 0.6;
    // only what can be seen of it
    let (lo, hi) = (a.min(b) - Vec2::splat(r), a.max(b) + Vec2::splat(r));
    if hi.x < 0.0 || hi.y < 0.0 || lo.x > c.w as f32 || lo.y > c.h as f32 {
        return;
    }
    let d = b - a;
    let l2 = d.length_squared().max(1e-4);
    let steep = d.y.abs() > d.x.abs();
    let (from, to, end) = if steep { (lo.y, hi.y, c.h) } else { (lo.x, hi.x, c.w) };
    let (m0, m1) = if steep { (a.y, d.y) } else { (a.x, d.x) };
    let (n0, n1) = if steep { (a.x, d.x) } else { (a.y, d.y) };
    let reach = (r * 1.5).ceil() as i32 + 1;
    for i in (from.floor() as i32).max(0)..(to.ceil() as i32 + 1).min(end) {
        let t = ((i as f32 + 0.5 - m0) / if m1.abs() < 1e-4 { 1e-4 } else { m1 }).clamp(0.0, 1.0);
        let mid = (n0 + n1 * t).floor() as i32;
        for j in mid - reach..=mid + reach {
            let (x, y) = if steep { (j, i) } else { (i, j) };
            if x < 0 || y < 0 || x >= c.w || y >= c.h {
                continue;
            }
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let t = ((p - a).dot(d) / l2).clamp(0.0, 1.0);
            let k = (wide * 0.5 + 0.5 - (p - a - d * t).length()).clamp(0.0, 1.0);
            let on = &mut c.on[(y * c.w + x) as usize];
            *on = on.max(k);
        }
    }
}

/// How bright a line is that lies `d` pixels away.
fn near(d: f32, wide: f32) -> f32 {
    (wide * 0.5 + 0.5 - d.abs()).clamp(0.0, 1.0)
}

/// `roads`: from where to where, in metres.
pub fn draw(map: &Map, v: &View, roads: &[([f32; 2], [f32; 2])]) -> Canvas {
    let (w, h) = (v.w.max(1), v.h.max(1));
    let row = (w + 1) as usize;
    let at = |i: i32, j: i32| (v.x + (i as f32 + 0.5) * v.step, v.z + (j as f32 + 0.5) * v.step);
    // seen from very far the hills between two pixels do not matter
    let smooth = v.step < CELL * 0.6;
    let mut tall = vec![0.0f32; row * (h + 1) as usize];
    let share = (h as usize + 1).div_ceil(4);
    std::thread::scope(|s| {
        for (k, part) in tall.chunks_mut(share * row).enumerate() {
            s.spawn(move || {
                for (n, out) in part.iter_mut().enumerate() {
                    let (x, z) = at((n % row) as i32, (k * share + n / row) as i32);
                    *out = if smooth { map.sample(&map.h, x, z) } else { map.linear(&map.h, x, z) };
                }
            });
        }
    });
    let mut c = Canvas::new(w, h);
    let every = if v.step < 2.0 { 6.0 } else if v.step < 6.0 { 12.0 } else { 24.0 };
    let share = (h as usize).div_ceil(4);
    let tall = &tall;
    std::thread::scope(|s| {
        for (k, part) in c.px.chunks_mut(share * w as usize).enumerate() {
            s.spawn(move || {
                for (n, p) in part.iter_mut().enumerate() {
                    let (i, j) = ((n as i32) % w, (k * share) as i32 + n as i32 / w);
                    let o = j as usize * row + i as usize;
                    let (a, b, d) = (tall[o], tall[o + 1], tall[o + row]);
                    let slope = (b - a).hypot(d - a).max(1e-4);
                    let (x, z) = at(i, j);
                    let cell = mi((x / CELL) as i32, (z / CELL) as i32);
                    let shore = (a - SEA) / slope;
                    if a <= SEA {
                        // the sea: darkness, a glow along the coast, and lines for how deep it is
                        over(p, [0.0, 12.0, 18.0], 0.55);
                        over(p, COAST, 0.26 * (shore / 9.0).exp());
                        let l = (SEA - a) / 14.0;
                        over(p, WATER, 0.13 * near((l - l.round()) * 14.0 / slope, 0.8) * (l > 0.5) as i32 as f32);
                    } else {
                        let up = ((a - SEA) / 150.0).clamp(0.0, 1.0);
                        let lit = ((2.0 * a - b - d) / v.step * 0.9).clamp(-1.0, 1.0);
                        // one kind of country runs into the next
                        let (u, q) = (x / CELL - 0.5, z / CELL - 0.5);
                        let (iu, iq) = (u.floor(), q.floor());
                        let edge = |t: f32| ((t - 0.5) * 2.4 + 0.5).clamp(0.0, 1.0);
                        let (fu, fq) = (edge(u - iu), edge(q - iq));
                        let near4 = |a: i32, b: i32| mi(iu as i32 + a, iq as i32 + b);
                        let mut tone = [0.0f32; 3];
                        let mut lake = 0.0f32;
                        for (a, b, k) in [(0, 0, (1.0 - fu) * (1.0 - fq)), (1, 0, fu * (1.0 - fq)), (0, 1, (1.0 - fu) * fq), (1, 1, fu * fq)] {
                            let i = near4(a, b);
                            let t = tint(Biome::from_u8(map.biome[i]));
                            (0..3).for_each(|n| tone[n] += t[n] * k);
                            lake = lake.max(map.lake[i]);
                        }
                        let k = (0.85 + 1.3 * up) * (1.0 + 0.45 * lit);
                        over(p, tone.map(|t| t * k), 0.80);
                        // woods are stippled
                        if matches!(Biome::from_u8(map.biome[cell]), Biome::Oakwood | Biome::Birchwood | Biome::Darkwood | Biome::Taiga | Biome::SnowTaiga | Biome::MapleWood | Biome::CherryGrove) && (i + j * 3) % 7 == 0 && (i / 2 + j) % 3 == 0 {
                            over(p, [40.0, 190.0, 130.0], 0.26);
                        }
                        let l = (a - SEA) / every;
                        let n = l.round();
                        // (where they would run into one another they are left out)
                        let room = (1.0 - slope / every * 2.6).clamp(0.0, 1.0);
                        if n > 0.0 {
                            let main = n as i32 % 5 == 0;
                            over(p, COAST, near((l - n) * every / slope, 0.7) * if main { 0.42 } else { 0.17 } * room);
                        }
                        if lake > 0.0 {
                            // standing water, up to where the ground rises out of it
                            let deep = (lake - a) / slope;
                            if deep > 0.0 {
                                over(p, WATER, 0.30);
                            }
                            over(p, WATER, 0.8 * near(deep, 1.2));
                        }
                    }
                    over(p, COAST, near(shore, 1.8));
                }
            });
        }
    });
    let to = |q: [f32; 2]| Vec2::new((q[0] - v.x) / v.step, (q[1] - v.z) / v.step);
    let none = || Lines { w, h, on: vec![0.0; (w * h) as usize] };
    let (mut water, mut road) = (none(), none());
    for r in &map.reaches {
        line(&mut water, to(r.a), to(r.b), ((r.wa + r.wb) * 0.5 / v.step).clamp(0.7, 80.0));
    }
    for (a, b) in roads {
        line(&mut road, to(*a), to(*b), (5.0 / v.step).clamp(1.3, 9.0));
    }
    for (p, (a, b)) in c.px.iter_mut().zip(water.on.iter().zip(&road.on)) {
        if *a > 0.0 {
            over(p, WATER, a * 0.60);
        }
        if *b > 0.0 {
            over(p, ROAD, b * 0.74);
        }
    }
    c
}

/// A house on a ground plan: its corner and how wide and deep it is, where its door is, and
/// whether it is one that anybody may walk into.
#[derive(Clone, Copy, Debug)]
pub struct House {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub door: [f32; 2],
    pub open: bool,
}

/// The ground plan of a town, laid on a chart: streets a little lighter than the ground, houses
/// as dark rooms with bright walls, doors in orange. `streets`: from where to where, and how wide.
pub fn plan(c: &mut Canvas, v: &View, streets: &[([f32; 2], [f32; 2], f32)], houses: &[House]) {
    let (w, h) = (c.w, c.h);
    let to = |q: [f32; 2]| Vec2::new((q[0] - v.x) / v.step, (q[1] - v.z) / v.step);
    let mut ways = Lines { w, h, on: vec![0.0; (w * h) as usize] };
    for (a, b, wide) in streets {
        line(&mut ways, to(*a), to(*b), (wide / v.step).clamp(1.0, 60.0));
    }
    for (p, k) in c.px.iter_mut().zip(&ways.on).filter(|x| *x.1 > 0.0) {
        over(p, [2.0, 74.0, 60.0], k * 0.62);
    }
    for q in houses {
        let (a, b) = (to(q.at), to([q.at[0] + q.size[0], q.at[1] + q.size[1]]));
        let (x0, y0, x1, y1) = (a.x.round() as i32, a.y.round() as i32, b.x.round() as i32 - 1, b.y.round() as i32 - 1);
        if x1 < 0 || y1 < 0 || x0 >= w || y0 >= h {
            continue;
        }
        let wall = if q.open { [120.0, 246.0, 208.0] } else { [34.0, 132.0, 106.0] };
        for y in y0.max(0)..=y1.min(h - 1) {
            for x in x0.max(0)..=x1.min(w - 1) {
                let edge = x == x0 || x == x1 || y == y0 || y == y1;
                let p = &mut c.px[(y * w + x) as usize];
                over(p, if edge { wall } else if q.open { [0.0, 34.0, 28.0] } else { [0.0, 12.0, 11.0] }, if edge { 1.0 } else { 0.9 });
            }
        }
        // the door is in whichever wall is nearest to the step in front of it
        let d = to(q.door);
        let (dx, dy) = ((d.x.floor() as i32).clamp(x0, x1), (d.y.floor() as i32).clamp(y0, y1));
        let (l, r, u, n) = (dx - x0, x1 - dx, dy - y0, y1 - dy);
        let m = l.min(r).min(u).min(n);
        let (dx, dy, across) = if m == u { (dx, y0, true) } else if m == n { (dx, y1, true) } else if m == l { (x0, dy, false) } else { (x1, dy, false) };
        let half = ((0.7 / v.step) as i32).max(1);
        for k in -half..=half {
            let (x, y) = if across { (dx + k, dy) } else { (dx, dy + k) };
            if x >= 0 && y >= 0 && x < w && y < h {
                over(&mut c.px[(y * w + x) as usize], ROAD, 1.0);
            }
        }
    }
}

fn tint(b: Biome) -> [f32; 3] {
    match b {
        Biome::Blight => [58.0, 10.0, 18.0],
        Biome::Desert | Biome::Badlands | Biome::Steppe | Biome::Beach | Biome::PalmCoast => [34.0, 34.0, 18.0],
        Biome::Tundra | Biome::SnowTaiga | Biome::Peaks | Biome::Alpine => [18.0, 42.0, 52.0],
        Biome::CherryGrove | Biome::MapleWood | Biome::Lavender => [30.0, 24.0, 34.0],
        Biome::Marsh => [6.0, 30.0, 34.0],
        _ => [2.0, 34.0, 27.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Walls where the walls are, a door in one of them, and nothing outside the picture.
    #[test]
    fn a_town_has_walls_and_doors() {
        let v = View { x: 100.0, z: 200.0, step: 0.5, w: 120, h: 80 };
        let mut c = Canvas::filled(120, 80, crate::color::Rgb(0, 20, 16));
        let house = |x: f32, z: f32, open| House { at: [x, z], size: [12.0, 10.0], door: [x + 6.0, z + 11.5], open };
        plan(&mut c, &v, &[([90.0, 236.0], [170.0, 236.0], 4.0)], &[house(110.0, 210.0, true), house(150.0, 225.0, false), house(400.0, 10.0, true)]);
        assert!(c.get(20, 30)[1] > 200, "no wall: {:?}", c.get(20, 30));
        assert!(c.get(30, 30)[1] < 60, "it is dark inside");
        assert!(c.get(32, 39)[0] > 200 && c.get(32, 39)[2] < 110, "no door: {:?}", c.get(32, 39));
        assert!(c.get(10, 72)[1] > c.get(10, 60)[1] + 15, "no street");
        assert!(c.get(105, 50)[1] < 160, "a private house is not as bright");
    }

    #[test]
    fn a_chart_shows_land_and_lets_the_sea_through() {
        let m = Map::generate(42);
        let side = super::super::map::MAP as f32 * CELL;
        let t = std::time::Instant::now();
        let v = View { x: 0.0, z: 0.0, step: side / 512.0, w: 512, h: 512 };
        let c = draw(&m, &v, &[([4000.0, 4000.0], [9000.0, 7000.0])]);
        eprintln!("the world in {:?}", t.elapsed());
        assert!(c.get(2, 2)[3] < 200, "the sea at its edge hides what is behind it");
        let shining = c.px.iter().filter(|p| p[1] > 150).count();
        assert!((3_000..90_000).contains(&shining), "{shining} bright points");
        assert!(c.px.iter().any(|p| p[0] > 180 && p[2] < 110), "no road");
        // close to, there is as much to see
        let r = m.reaches.iter().max_by(|a, b| a.wa.total_cmp(&b.wa)).expect("a river");
        let t = std::time::Instant::now();
        let near = draw(&m, &View { x: r.a[0] - 300.0, z: r.a[1] - 200.0, step: 0.75, w: 800, h: 560 }, &[]);
        eprintln!("close to in {:?}", t.elapsed());
        assert!(near.px.iter().filter(|p| p[2] > 120).count() > 400, "a wide river, seen from close by, is not there");
    }
}
