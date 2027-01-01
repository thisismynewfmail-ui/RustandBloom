//! Rooms in something that is larger than a house.
//!
//! A palace, a hospital, a station is made of parts: a wing with rooms to both sides of a corridor, a hall as high as the house, a tower. Between every two
//! of them that touch there is a wall, and in the wall on every floor a door, where the corridor of the one arrives; so that one can go round the whole of it without
//! once going out into the rain. Every wing has a stair of its own. A hall has windows in its side walls through which whoever
//! works upstairs can look down into it.

use super::*;
use crate::civ::shell::Wing;

/// A way from one part into another: on which storey, where in the wall between them, which way one goes through (`E`: from left to right), which parts.
#[derive(Clone, Copy, Debug)]
struct Pass {
    f: i32,
    x: i32,
    z: i32,
    dir: usize,
    a: usize,
    b: usize,
    /// how many cells wide, and whether there is a door in it
    wide: i32,
    leaf: bool,
}

/// How the corridor of a wing lies: from left to right or not, its first line, how wide it is, and how deep the rooms are on either side of it.
#[derive(Clone, Copy, Debug)]
struct Spine {
    along_x: bool,
    c0: i32,
    wide: i32,
    /// rooms on the far side as well
    both: bool,
}
fn inner(w: &Wing) -> Rect {
    Rect { x0: w.x0 + 1, z0: w.z0 + 1, x1: w.x1 - 1, z1: w.z1 - 1 }
}
fn spine(w: &Wing) -> Spine {
    let q = inner(w);
    let along_x = q.w() >= q.d();
    let (short, s0) = if along_x { (q.d(), q.z0) } else { (q.w(), q.x0) };
    let wide = match short { ..=10 => 1, 11..=17 => 2, _ => 3 };
    let side = (short - wide - 2) / 2;
    if side >= 3 { Spine { along_x, c0: s0 + side + 1, wide, both: true } } else { Spine { along_x, c0: s0 + short - wide, wide, both: false } }
}
fn plan_of<'a>(w: &Wing, f: i32) -> &'a str {
    if f == w.from || w.what.1.is_empty() { w.what.0 } else { w.what.1 }
}
/// Does it have a corridor on that storey, or is it one room, or a few that open into one another?
fn galleried(w: &Wing, f: i32) -> bool {
    !w.open && plan_of(w, f).starts_with("hall:")
}

/// What stands on it, and on that, and so on: a tower that gets thinner is several wings one over the other, with one stair through all of them.
fn stack(sh: &Shell, i: usize) -> Vec<usize> {
    let mut v = vec![i];
    loop {
        let w = &sh.wings[v[v.len() - 1]];
        let Some(j) = (0..sh.wings.len()).find(|j| { let o = &sh.wings[*j]; !v.contains(j) && !o.open && !w.open && o.from == w.to && o.x0 >= w.x0 && o.x1 <= w.x1 && o.z0 >= w.z0 && o.z1 <= w.z1 }) else { return v };
        v.push(j);
    }
}

/// Every wall between two parts, as the cells of it, and which way one would go through it.
fn shared(sh: &Shell, f: i32) -> Vec<(usize, usize, Vec<(i32, i32)>, usize)> {
    let here: Vec<usize> = (0..sh.wings.len()).filter(|i| { let w = &sh.wings[*i]; w.from <= f && f < w.to }).collect();
    let mut v = vec![];
    for (n, &i) in here.iter().enumerate() {
        for &j in &here[n + 1..] {
            let (a, b) = (&sh.wings[i], &sh.wings[j]);
            let (l, r) = if a.x1 == b.x0 { (i, j) } else if b.x1 == a.x0 { (j, i) } else { (usize::MAX, 0) };
            if l != usize::MAX {
                let (z0, z1) = (a.z0.max(b.z0) + 1, a.z1.min(b.z1) - 1);
                if z1 - z0 >= 1 { v.push((l, r, (z0..=z1).map(|z| (sh.wings[l].x1, z)).collect(), E)); }
                continue;
            }
            let (t, u) = if a.z1 == b.z0 { (i, j) } else if b.z1 == a.z0 { (j, i) } else { continue };
            let (x0, x1) = (a.x0.max(b.x0) + 1, a.x1.min(b.x1) - 1);
            if x1 - x0 >= 1 { v.push((t, u, (x0..=x1).map(|x| (x, sh.wings[t].z1)).collect(), S)); }
        }
    }
    v
}

fn passes(sh: &Shell) -> Vec<Pass> {
    let mut v = vec![];
    for f in 0..sh.storeys() {
        for (i, j, line, dir) in shared(sh, f) {
            let (a, b) = (&sh.wings[i], &sh.wings[j]);
            // (from upstairs one looks into a hall, and does not walk into it)
            if a.open && f > a.from || b.open && f > b.from { continue }
            // where the corridor of either of them arrives at it, or in the middle
            let at = [a, b].iter().filter(|w| galleried(w, f)).map(|w| spine(w)).find(|s| s.along_x == (dir == E)).map(|s| s.c0 + (s.wide - 1) / 2);
            let n = line.len() as i32;
            let along = |k: i32| line[k.clamp(0, n - 1) as usize];
            let lo = if dir == E { line[0].1 } else { line[0].0 };
            let k = at.map_or(n / 2, |p| (p - lo).clamp(1.min(n - 1), (n - 2).max(0)));
            let (x, z) = along(k);
            // between two halls one goes through an arch
            let wide = if a.open && b.open { 3.min(n - 1).max(1) } else { 1 };
            v.push(Pass { f, x, z, dir, a: i, b: j, wide, leaf: wide == 1 });
            // (a long wall has a second and a third)
            if n > 44 && !galleried(a, f) && !galleried(b, f) { for k in [n / 5, n - n / 5] { let (x, z) = along(k); v.push(Pass { f, x, z, dir, a: i, b: j, wide, leaf: wide == 1 }); } }
        }
    }
    v
}

/// A stair in a wing: along the outer wall on the near or the far side of its corridor, not where one comes in and not where another wing
/// begins.
fn stair(sh: &Shell, i: usize, ps: &[Pass], late: i32) -> Option<Well> {
    let all = stack(sh, i);
    // (it has to fit into the thinnest of them)
    let (foot, w) = (&sh.wings[i], &sh.wings[all[all.len() - 1]]);
    let (lo, hi) = (foot.from, w.to - 1);
    if hi <= lo || w.open { return None }
    let steps = (lo..hi).map(|f| sh.ys[f as usize + 1] - sh.ys[f as usize]).max().unwrap_or(4);
    let q = inner(w);
    let s = spine(w);
    let long = steps + 2;
    let (l0, l1, a0, a1) = if s.along_x { (q.x0, q.x1, q.z0, q.z1) } else { (q.z0, q.z1, q.x0, q.x1) };
    if l1 - l0 + 1 < long || a1 - a0 + 1 < 4 { return None }
    // (and at the foot of it the stair hall is as deep as the foot is)
    let fq = inner(foot);
    let (e0, e1) = if s.along_x { (fq.z0, fq.z1) } else { (fq.x0, fq.x1) };
    let mut best: Option<(i32, Well)> = None;
    for far in [false, true] {
        if far && !s.both { continue }
        for l in (l0..=l1 - long + 1).step_by(1) {
            let a = if far { a1 - 1 } else { a0 };
            let rect = if s.along_x { Rect { x0: l, z0: a, x1: l + long - 1, z1: a + 1 } } else { Rect { x0: a, z0: l, x1: a + 1, z1: l + long - 1 } };
            // the whole depth between the corridor and the wall is the stair hall: nobody comes in through there
            let hall = if s.along_x { Rect { x0: l - 1, z0: if far { s.c0 + s.wide } else { e0 - 1 }, x1: l + long, z1: if far { e1 + 1 } else { s.c0 - 1 } } } else { Rect { x0: if far { s.c0 + s.wide } else { e0 - 1 }, z0: l - 1, x1: if far { e1 + 1 } else { s.c0 - 1 }, z1: l + long } };
            let clash = ps.iter().filter(|p| all.contains(&p.a) || all.contains(&p.b)).any(|p| hall.has(p.x, p.z)) || sh.doors.iter().any(|d| (-1..=1).any(|k| hall.has(d.0 + k * DIR[d.2].1.abs(), d.1 + k * DIR[d.2].0.abs())));
            if clash { continue }
            let t = (l - l0) * 100 / (l1 - l0 - long + 2).max(1);
            // (a quarter of the way along, or three quarters; and at the back rather than at the front)
            let v = 100 - ((t - if late % 2 == 0 { 22 } else { 78 }).abs()) + if far { 12 } else { 0 } + if l == l0 || l == l1 - long + 1 { 9 } else { 0 };
            if best.as_ref().is_none_or(|b| v > b.0) {
                best = Some((v, Well { rect, along_z: !s.along_x, low: !far, steps, from: lo, to: hi, ladder: None }));
            }
        }
    }
    best.map(|b| b.1)
}

/// Fit out the whole of it.
pub fn furnish(c: &mut Canvas, sh: &Shell, home: bool, r: &mut Rng) {
    let n = sh.storeys();
    let ps = passes(sh);
    // ---- stairs: one to every wing that is large enough to want one, or that nobody would get to the top of otherwise
    let mut wells: Vec<(usize, Well)> = vec![];
    let mut order: Vec<usize> = (0..sh.wings.len()).collect();
    order.sort_by_key(|i| { let w = &sh.wings[*i]; let (a, b) = w.size(); (std::cmp::Reverse(w.to - w.from), std::cmp::Reverse(a * b)) });
    // (whatever stands on something else goes by the stair of that)
    let mut foot: Vec<usize> = (0..sh.wings.len()).collect();
    for i in 0..sh.wings.len() { if foot[i] == i { for j in stack(sh, i).into_iter().skip(1) { foot[j] = i; } } }
    for _ in 0..8 { for i in 0..foot.len() { foot[i] = foot[foot[i]]; } }
    for i in order {
        let w = &sh.wings[i];
        if foot[i] != i { continue }
        let (a, b) = w.size();
        // (whoever lives next door has one, as far up as this goes)
        let beside = ps.iter().any(|p| (p.a == i || p.b == i) && p.f == w.to - 1 && { let o = if p.a == i { p.b } else { p.a }; wells.iter().any(|q| q.0 == o && q.1.to >= w.to - 1 && q.1.from <= w.from.max(0)) });
        if a * b < 260 && beside && stack(sh, i).len() == 1 { continue }
        if let Some(q) = stair(sh, i, &ps, i as i32) { wells.push((i, q)); }
        if a.max(b) > 70 { if let Some(q) = stair(sh, i, &ps, i as i32 + 1).filter(|q| !wells.iter().any(|w| w.1.rect.hits(&q.rect))) { wells.push((i, q)); } }
    }
    for f in 0..n {
        let (y, top) = (sh.ys[f as usize] + 1, sh.ys[f as usize + 1]);
        let mut occ = vec![OUT; (c.w * c.d) as usize];
        for z in 0..c.d {
            for x in 0..c.w {
                if sh.mask(f, x, z) && !sh.boundary(f, x, z) && !sh.hollow(f, x, z) { occ[(z * c.w + x) as usize] = FREE; }
            }
        }
        if !occ.contains(&FREE) { continue }
        let mut fl = Floor { c, st: &sh.st, occ, y, top, unit: f as u16, tops: vec![], hung: vec![], used: vec![], dye: 0, bare: vec![], abed: false, mend: sh.mend };
        // ---- the walls between the parts
        for (i, j, line, dir) in shared(sh, f) {
            let (a, b) = (&sh.wings[i], &sh.wings[j]);
            let below = a.open && f > a.from || b.open && f > b.from;
            // what is beside a hall is as solid as the outside of it
            let m = if a.open || b.open { sh.mend.unwrap_or(sh.st.inner) } else { sh.st.inner };
            // (the corners of it belong to it)
            let (first, last) = (line[0], line[line.len() - 1]);
            let ends = if dir == E { [(first.0, first.1 - 1), (last.0, last.1 + 1)] } else { [(first.0 - 1, first.1), (last.0 + 1, last.1)] };
            for (k, (x, z)) in line.iter().copied().chain(ends).enumerate() {
                if fl.i(x, z).is_none_or(|i| fl.occ[i] == OUT) && sh.boundary(f, x, z) { continue }
                // upstairs there are windows in it, if there is a hall on one side and a corridor or a room on the other
                let both = a.open && f >= a.to || b.open && f >= b.to;
                let pane = below && !both && !(a.open && b.open) && k % 4 != 0 && k + 2 < line.len() && k > 0;
                for h in y..top {
                    let s = if pane && h > y && h < top - 1 { st_of(GLASS_SHOP, if dir == E { shape::PANEL + E as u16 } else { shape::PANEL + S as u16 }) } else { m };
                    fl.c.put(x, h, z, s);
                }
                fl.set(x, z, OUT);
            }
        }
        for p in ps.iter().filter(|p| p.f == f) {
            let (dx, dz) = DIR[p.dir];
            for k in 0..p.wide {
                let o = k - p.wide / 2;
                let (x, z) = (p.x + dz.abs() * o, p.z + dx.abs() * o);
                let high = if p.leaf { 2 } else { (top - y - 1).clamp(2, 5) };
                for h in 0..high { fl.c.put(x, y + h, z, AIR); }
                if p.leaf {
                    fl.c.put(x, y, z, st_of(sh.st.door, p.dir as u16));
                    fl.c.put(x, y + 1, z, st_of(sh.st.door, p.dir as u16 | 8));
                }
                fl.set(x, z, LANE);
                for q in [-2, -1, 1, 2] { if fl.at(x + dx * q, z + dz * q) == FREE { fl.set(x + dx * q, z + dz * q, LANE); } }
            }
        }
        // ---- doors to the street, to the courts and to the roofs
        if f == 0 {
            for (x, z, d) in &sh.doors { fl.keep_door(*x, *z, *d); }
        } else {
            for z in 1..fl.c.d - 1 {
                for x in 1..fl.c.w - 1 {
                    if sh.boundary(f, x, z) && fast()[id(fl.c.get(x, y, z)) as usize].kind == Kind::Door {
                        let d = (meta(fl.c.get(x, y, z)) & 3) as usize;
                        fl.keep_door(x, z, d);
                    }
                }
            }
        }
        let here: Vec<Well> = wells.iter().map(|w| w.1).filter(|w| w.from <= f && f <= w.to).collect();
        for w in &here { fl.stairs(w, f, sh); }
        // ---- and the rooms of every part
        let parts: Vec<usize> = (0..sh.wings.len()).filter(|i| { let w = &sh.wings[*i]; w.from <= f && f < w.to && !(w.open && f > w.from) }).collect();
        for i in parts {
            let w = &sh.wings[i];
            let mut q = r.fork(&format!("part {i} storey {f}"));
            let mine: Vec<Rect> = wells.iter().filter(|w| w.0 == foot[i] && w.1.from <= f && f <= w.1.to).map(|w| w.1.rect).collect();
            let mut ins: Vec<(i32, i32, usize)> = ps.iter().filter(|p| p.f == f && (p.a == i || p.b == i)).map(|p| (p.x, p.z, if p.b == i { p.dir } else { (p.dir + 2) % 4 })).collect();
            let rect = inner(w);
            for z in w.z0..=w.z1 { for x in w.x0..=w.x1 { if (x == w.x0 || x == w.x1 || z == w.z0 || z == w.z1) && sh.boundary(f, x, z) && fast()[id(fl.c.get(x, y, z)) as usize].kind == Kind::Door { ins.push((x, z, if x == w.x0 { E } else if x == w.x1 { W } else if z == w.z0 { S } else { N })); } } }
            fl.part(w, rect, plan_of(w, f), f, &ins, &mine, sh, &mut q);
            fl.unit = f as u16;
        }
        fl.reach(sh, f, &here);
        if home {
            let floor = fl.occ.iter().filter(|o| **o != OUT).count();
            if f > 0 { fl.more_beds((floor / 40).clamp(1, 60), &mut r.fork(&format!("sleepers {f}"))); fl.reach(sh, f, &here); }
        }
    }
}

/// How much of a corridor a room takes.
fn needs(k: &str) -> i32 {
    match k { "pod" | "monkcell" | "cells" => 3, "bath" | "toilets" => 4, "office" | "garret" | "guestroom" | "store" | "study" | "interrogation" => 5, "bedroom" | "nursery" | "kitchen" => 6, "flat" | "living" | "workshop" => 8, "classroom" | "ward" | "lab" | "dorm" | "barracks" | "surgery" => 9, "offices" | "sorting" | "lounge" | "gallery" => 11, "library" | "messhall" | "dining" | "lecture" | "restaurant" | "department" | "factory" | "weaving" => 15, _ => 8 }
}

impl Floor<'_> {
    #[allow(clippy::too_many_arguments)]
    fn part(&mut self, w: &Wing, q: Rect, plan: &str, f: i32, ins: &[(i32, i32, usize)], well: &[Rect], sh: &Shell, r: &mut Rng) {
        let Some((how, rest)) = plan.split_once(':') else { return };
        match how {
            "one" => {
                if w.open {
                    // a way down the middle of a hall stays a way
                    for (x, z, d) in ins { let (dx, dz) = DIR[*d]; for k in 1..=3 { if self.at(x + dx * k, z + dz * k) == FREE { self.set(x + dx * k, z + dz * k, LANE); } } }
                }
                self.room(room_name(rest), q, r);
            }
            "hall" => {
                let (a, b) = rest.split_once(';').unwrap_or(("hall", rest));
                let of: Vec<&'static str> = b.split('+').map(room_name).collect();
                self.gallery(w, q, room_name(a), &of, f, ins, well, sh, r);
            }
            _ => {
                let list: Vec<(&'static str, f32)> = rest.split(',').filter_map(|t| { let (n, w) = t.split_once('/')?; Some((room_name(n), w.parse().ok()?)) }).collect();
                let mut leaves = vec![];
                self.split(q, &list, well, sh, f, r, &mut leaves);
                for (k, q) in leaves { self.room(k, q, r); }
            }
        }
    }

    /// A corridor from one end to the other, rooms to both sides, each as wide as such a room has to be. Where somebody comes in from the side there is a passage.
    #[allow(clippy::too_many_arguments)]
    fn gallery(&mut self, w: &Wing, q: Rect, hall: &'static str, of: &[&'static str], f: i32, ins: &[(i32, i32, usize)], well: &[Rect], sh: &Shell, r: &mut Rng) {
        let s = spine(w);
        let (l0, l1, a0, a1) = if s.along_x { (q.x0, q.x1, q.z0, q.z1) } else { (q.z0, q.z1, q.x0, q.x1) };
        let put = |l: i32, a: i32| if s.along_x { (l, a) } else { (a, l) };
        for l in l0..=l1 { for k in 0..s.wide { let (x, z) = put(l, s.c0 + k); if self.at(x, z) == FREE { self.set(x, z, LANE); } } }
        let sides: Vec<(i32, i32)> = if s.both { vec![(a0, s.c0 - 2), (s.c0 + s.wide + 1, a1)] } else { vec![(a0, s.c0 - 2)] };
        // the way in from the street has a hall before it
        let front = sh.doors.iter().find(|d| f == 0 && d.2 == N && d.1 == w.z0 && (w.x0..=w.x1).contains(&d.0)).map(|d| (d.0, d.1)).filter(|_| sh.doors.first().is_some_and(|d| d.2 == N && d.1 == w.z0));
        let mut rooms: Vec<(&'static str, Rect)> = vec![];
        let mut next = r.below(of.len().max(1));
        for (k, (s1, s2)) in sides.iter().copied().enumerate() {
            let wall = if k == 0 { s2 + 1 } else { s1 - 1 };
            let face = if s.along_x { if k == 0 { S } else { N } } else if k == 0 { E } else { W };
            // the outer wall of this side, for knowing who comes in through it
            let edge = if k == 0 { a0 - 1 } else { a1 + 1 };
            let comes = |p: &(i32, i32, usize)| { let (l, a) = if s.along_x { (p.0, p.1) } else { (p.1, p.0) }; (a == edge).then_some(l) };
            let gaps: Vec<i32> = ins.iter().filter_map(comes).collect();
            let lobby = front.filter(|_| s.along_x && k == 0).map(|(x, _)| ((x - 4).max(l0), (x + 4).min(l1)));
            let shaft = |l: i32| well.iter().any(|w| { let (b0, b1, c0, c1) = if s.along_x { (w.x0, w.x1, w.z0, w.z1) } else { (w.z0, w.z1, w.x0, w.x1) }; l >= b0 && l <= b1 && c0 <= s2 && c1 >= s1 });
            let passage = |l: i32| gaps.iter().any(|g| (l - g).abs() <= 1);
            let blocked = |l: i32| lobby.is_some_and(|h| l >= h.0 && l <= h.1) || shaft(l) || passage(l);
            for g in &gaps { if lobby.is_some_and(|h| *g >= h.0 && *g <= h.1) { continue } for a in s1.min(wall)..=s2.max(wall) { let (x, z) = put(*g, a); if self.at(x, z) == FREE { self.set(x, z, LANE); } } }
            let mut l = l0;
            while l <= l1 {
                if blocked(l) { l += 1; continue }
                let start = l;
                while l <= l1 && !blocked(l) { l += 1; }
                let (mut u, mut end) = (start, l - 1);
                if u > l0 { self.solid_line(&(s1..=s2).map(|a| put(u, a)).collect::<Vec<_>>()); u += 1; }
                if end < l1 { self.solid_line(&(s1..=s2).map(|a| put(end, a)).collect::<Vec<_>>()); end -= 1; }
                // one room after the other, as long as there is a wall for it; the last has what is left
                while end - u + 1 >= 3 {
                    let kind = of[next % of.len()];
                    next += 1;
                    let n = needs(kind) + r.int(0, 2);
                    let rest = end - u + 1;
                    let least = of.iter().map(|k| needs(k)).min().unwrap_or(5);
                    let wide = if rest - n - 1 < least { rest } else { n };
                    let (b0, b1) = (u, u + wide - 1);
                    if b1 < end { self.solid_line(&(s1..=s2).map(|a| put(b1 + 1, a)).collect::<Vec<_>>()); }
                    let line: Vec<_> = (b0..=b1).map(|l| put(l, wall)).collect();
                    self.partition(&line, face, None);
                    let ((x0, z0), (x1, z1)) = (put(b0, s1), put(b1, s2));
                    rooms.push((kind, Rect { x0: x0.min(x1), z0: z0.min(z1), x1: x0.max(x1), z1: z0.max(z1) }));
                    u = b1 + 2;
                }
                for l in start..=l - 1 { let (x, z) = put(l, wall); if self.at(x, z) == FREE { self.solid_line(&[(x, z)]); } }
            }
            if let Some(h) = lobby {
                let ((x0, z0), (x1, z1)) = (put(h.0, s1), put(h.1, s2));
                rooms.push((hall, Rect { x0: x0.min(x1), z0: z0.min(z1), x1: x0.max(x1), z1: z0.max(z1) }));
            }
        }
        let storey = self.unit;
        for (i, (k, q)) in rooms.into_iter().enumerate() {
            self.unit = (storey + 1) * 64 + i as u16;
            self.room(k, q, r);
        }
        self.unit = storey;
        for l in (l0 + 2..l1).step_by(6) {
            let (x, z) = put(l, s.c0 + s.wide / 2);
            if self.c.get(x, self.top - 1, z) == AIR { self.c.put(x, self.top - 1, z, self.st.lamp_in); }
        }
    }
}
