//! What lies under the hall: the stoke, where there is no fire, but walls that are warm; and the combs, where whoever is not wanted just now lies behind a pane.
//!
//! The stoke is the oldest part of it, and the only one that looks as if somebody from here had built it. (Somebody from here has. There was something else in this place before.) A duct as wide as a street goes along
//! under its roof into a cone that stands on the floor like something that has been dropped: what is breathed into the one end comes out warm at the other, and goes up from there through all the walls.

use super::*;

pub fn draw(d: &mut Draw) {
    stoke(d);
    combs(d);
}

fn stoke(d: &mut Draw) {
    let (x0, z0, x1, z1) = STOKE;
    let f = LOW;
    d.room(STOKE, f, LOW_TOP, &HEATED);
    // ---- the roof: trusses, and what light comes down between them
    for x in (x0 + 5..x1).step_by(10) {
        for y in [LOW_TOP, LOW_TOP - 2] { for z in z0..=z1 { d.k.put(x, y, z, st(IRON_WEEP, shape::BEAM_Z)); } }
        for z in (z0..z1 - 1).step_by(4) { d.k.strut((x, LOW_TOP - 2, z), (x, LOW_TOP, z + 2), st(IRON_WEEP, shape::POST)); d.k.strut((x, LOW_TOP, z + 2), (x, LOW_TOP - 2, z + 4), st(IRON_WEEP, shape::POST)); }
    }
    // ---- the duct, and the cone it runs into
    let (cy, cz) = (f as f32 + 9.0, 63.5);
    let (cx, foot) = (74.0f32, 8.2f32);
    d.k.vault(v(x0 as f32 - 0.5, cy - 2.6, cz), v(cx - 1.0, cy - 2.6, cz), &super::super::kit::Line::new(&[(1.0, 0.0), (2.2, 0.7), (2.6, 2.6), (2.2, 4.5), (1.0, 5.2)]), None, |p| if (p.x as i32) % 6 == 0 { NEST_SPINE } else if (p.x as i32) % 6 < 3 { IRON_WEEP } else { NEST_SCALE });
    let line = super::super::kit::Line::new(&[(foot + 0.8, 0.0), (foot, 1.0), (foot * 0.86, 3.0), (foot * 0.56, 6.0), (3.2, 8.4), (2.7, 9.6), (3.0, 11.0), (3.0, 12.0)]);
    d.k.lathe(v(cx, f as f32 + 1.0, cz), 1, &line, None, |p| { let h = (p.y - f as f32) as i32; if h % 4 == 1 { NEST_SPINE } else if d_ring(p, cx, cz) { NEST_RIBBED } else { NEST_SCALE } });
    // its mouths: what shines out of them is not fire
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        let (x, z) = (cx + a.cos() * (foot - 0.6), cz + a.sin() * (foot - 0.6));
        for y in 2..=3 { d.k.put(x.floor() as i32, f + y, z.floor() as i32, PANES_LIT); }
    }
    for i in 0..4 { let a = (i as f32 + 0.25) / 4.0 * std::f32::consts::TAU; let (x, z) = (cx + a.cos() * 5.2, cz + a.sin() * 5.2); d.k.put(x.floor() as i32, f + 6, z.floor() as i32, NEST_GLARE); }
    // ---- catwalks: along either side of the duct, where they hang that breathe for it; and stairs up to them
    for (a, b) in [(57, 59), (67, 69)] {
        for x in x0..=57 { for z in a..=b { d.k.put(x, f + 5, z, st(GRATE, shape::SLAB_TOP)); } }
        d.k.verge((x0, a, 57, b), f + 6, RAILING_BLACK);
        for x in (x0 + 3..57).step_by(10) { for z in [a, b] { d.k.post(x, z, f + 1, f + 4, st(IRON_WEEP, shape::POST)); } }
        // (up from the floor towards the cone, three wide)
        for i in 0..5 { for z in a..=b { d.k.put(62 - i, f + 1 + i, z, st(IRON_WEEP, shape::STAIR + W as u16)); for u in 1..=3 { d.k.put(62 - i, f + 1 + i + u, z, AIR); } } }
        for z in a..=b { for u in 6..=8 { d.k.put(57, f + u, z, AIR); } }
    }
    // ---- lamps on posts, as in a street
    for x in [13, 25, 37, 49, 61] { for z in [51, 76] {
        d.k.post(x, z, f + 1, f + 5, st(IRON_WEEP, shape::POST));
        d.k.put(x, f + 6, z, NEST_LAMP);
        d.k.put(x, f + 7, z, st(IRON_WEEP, shape::SLAB));
    } }
    // ---- the two warm walls: a course over and one under what is set into them
    for x in 28..=56 { for y in [f + 1, f + 6] { d.k.put(x, y, z0 - 1, IRON_WEEP); d.k.put(x, y, z1 + 1, IRON_WEEP); } }
    // pipes up out of it through the roof: everything else lives on what goes up in these
    for (x, z) in [(66.0, 50.0), (82.0, 50.0), (66.0, 77.0), (82.0, 77.0)] {
        d.bow(&[(v(cx + (x - cx) * 0.55, f as f32 + 5.0, cz + (z - cz) * 0.5), 1.0), (v(cx + (x - cx) * 0.9, f as f32 + 7.0, cz + (z - cz) * 0.9), 0.95), (v(x, f as f32 + 10.0, z), 0.95), (v(x, LOW_TOP as f32 + 2.0, z), 1.0)], NEST_TUBES);
    }
}
fn d_ring(p: Vec3, cx: f32, cz: f32) -> bool {
    (((p.z - cz).atan2(p.x - cx) / std::f32::consts::TAU * 24.0).rem_euclid(2.0)) < 1.0
}

fn combs(d: &mut Draw) {
    let (x0, z0, x1, z1) = COMBS;
    let f = LOW;
    d.room(COMBS, f, LOW_TOP, &BAYS);
    // (light enough to read a number by, and no more)
    for z in [11, 20, 29] { for x in (x0 + 5..x1).step_by(11) { d.k.put(x, LOW_TOP + 1, z, NEST_SLIT); } }
    for x in (x0 + 4..x1).step_by(9) { d.slit(x, f + 3, z0 - 1, 4); d.k.put(x, f, if x % 2 == 0 { 20 } else { 21 }, NEST_KEY_LIT); }
    for x in GAPS { d.k.hollow((x - 2, z1, x + 3, STOKE.1), f + 1, f + 6); for z in z1 + 1..STOKE.1 { for q in x - 2..=x + 3 { d.k.put(q, f, z, NEST_KEY); d.k.put(q, f + 7, z, NEST_SPINE); } for q in [x - 3, x + 4] { for y in f + 1..=f + 6 { d.k.put(q, y, z, NEST_SPINE); } } } }
    // the rails the crane goes on, along both sides of the banks
    for z in [z0, 32] { for x in x0..=x1 { d.k.put(x, LOW_TOP - 1, z, st(IRON_WEEP, shape::BEAM_X)); } }
}
