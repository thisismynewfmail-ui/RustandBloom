//! What comes out of a nest (`life/fast.rs`, `civ/own/nest.rs`): metal that has been grown and not cast, and light where there ought to be a joint.
//! Some of it is only the foot of something: what stands over it is a machine (`bloom_mill`), and is drawn by whoever draws those.

use super::*;

/// How many marks there are round the dial of a plate.
const MARKS: usize = 12;

/// A plate, a hand high, that somebody can be kept over in the air (`life/stand.rs`): four studs that the field comes out of, and a ring one turns.
pub fn display_stand(m: &mut M, s: &Look, _: f32) {
    let lit = hx(0x5CF0C8);
    m.drum(0.0, 0.0, 0.0, 21.0, 1.8, "steel_dark", "steel_dark", W);
    m.drum(0.0, 1.8, 0.0, 18.6, 1.5, "obsidian", "steel_dark", W);
    // the ring that turns, and what is written on it
    for i in 0..MARKS {
        let a = i as f32 / MARKS as f32 * std::f32::consts::TAU;
        let long = if i % 3 == 0 { 3.0 } else { 1.7 };
        m.r(a.cos() * 16.2, 3.55, a.sin() * 16.2, long, 0.5, 0.9, [0.0, -a.to_degrees(), 0.0], "steel", W);
        m.glow(a.cos() * 19.6, 1.9, a.sin() * 19.6, 0.9, 0.35, 0.9, "crystal", if i % 3 == 0 { lit } else { hx(0x2A7A68) });
    }
    // where it comes from
    m.drum(0.0, 3.3, 0.0, 9.0, 0.7, "gold", "steel_dark", W);
    m.drum(0.0, 4.0, 0.0, 6.4, 0.4, "obsidian", "gold", W);
    m.glow(0.0, 4.4, 0.0, 5.0, 0.25, 5.0, "crystal", lit);
    // four studs, like the feet of something that has been turned over
    for i in 0..4 {
        let a = (45.0 + 90.0 * i as f32).to_radians();
        let (x, z) = (a.cos() * 13.0, a.sin() * 13.0);
        m.r(x, 3.9, z, 4.4, 1.3, 2.6, [0.0, -a.to_degrees(), 0.0], "bio_bone", W);
        m.r(x * 1.16, 3.2, z * 1.16, 3.0, 1.8, 1.6, [0.0, -a.to_degrees(), 0.0], "bio_bone", W);
    }
    // the little window on the side that has the number of it
    m.b(0.0, 0.5, -20.6, 7.0, 1.0, 1.0, "steel");
    let _ = s;
}

/// Where what has been taken off people goes: a coffer that was grown shut and has had to be cut open. Nobody of theirs ever has to look for the lid.
pub fn coffer(m: &mut M, s: &Look, f: f32) {
    let open = f > 0.0;
    m.k(0.0, 0.0, 0.0, 46.0, 3.0, 28.0, "nest_scale", "nest_scale");
    m.k(0.0, 3.0, 0.0, 42.0, 16.0, 24.0, "nest_key", "nest_key");
    for q in LR {
        // ribs that hold it shut
        m.r(q * 14.0, 11.0, 0.0, 3.6, 19.0, 27.4, [0.0, 0.0, q * -3.0], "bio_bone", W);
        m.b(q * 21.8, 9.0, 0.0, 2.4, 8.0, 10.0, "nest_scale");
        m.b(q * 23.6, 11.0, 0.0, 1.4, 3.0, 6.0, "bio_bone");
    }
    m.k(0.0, 19.0, 1.0, 40.0, 4.0, 21.0, "nest_scale", "nest_scale");
    m.b(0.0, 23.0, 1.0, 30.0, 2.0, 13.0, "nest_spine");
    // an eye for a lock
    m.b(0.0, 9.0, -12.6, 11.0, 9.0, 1.6, "nest_scale");
    m.glow(0.0, 10.8, -13.7, 6.0, 5.0, 0.8, "crystal", if open { hx(0x8CE02A) } else { hx(0xE02A18) });
    m.b(0.0, 10.4, -14.3, 1.2, 5.8, 0.5, "asphalt");
    let _ = s;
}

/// Where one of them sleeps: upright, in something like the half of a shell.
pub fn niche(m: &mut M, s: &Look, _: f32) {
    m.k(0.0, 0.0, 0.0, 34.0, 4.0, 22.0, "nest_resin", "nest_resin");
    m.b(0.0, 4.0, 9.4, 28.0, 66.0, 3.0, "nest_hide");
    for q in LR {
        m.r(q * 14.8, 34.0, 3.0, 3.6, 64.0, 13.0, [0.0, q * -14.0, 0.0], "nest_ribbed", W);
        m.r(q * 9.4, 73.0, 4.0, 14.0, 3.6, 12.0, [0.0, 0.0, q * 26.0], "nest_ribbed", W);
        for i in 0..5 { m.r(q * 11.6, 12.0 + i as f32 * 12.0, 1.2, 5.6, 2.0, 8.0, [0.0, q * 24.0, 0.0], "bio_bone", W); }
    }
    for i in 0..6 { m.b(0.0, 6.0 + i as f32 * 10.4, 7.0, 4.4, 7.0, 2.4, "bio_bone"); }
    m.quick(Motion::Swing { axis: Vec3::X, by: 2.0, every: 5.2 }, [0.0, 70.0, 2.0], |m| { m.b(-3.0, 52.0, 1.0, 1.4, 18.0, 1.4, "bio_conduit"); m.b(3.4, 47.0, 2.0, 1.2, 23.0, 1.2, "bio_conduit"); m.glow(-3.0, 50.4, 1.0, 2.0, 2.0, 2.0, "crystal", hx(0xE0901E)); });
    let _ = s;
}

/// A long table with a channel down the middle of it, on ribs.
pub fn table(m: &mut M, s: &Look, _: f32) {
    m.k(0.0, 27.0, 0.0, 96.0, 3.0, 38.0, "nest_key", "nest_scale");
    m.b(0.0, 30.0, 0.0, 88.0, 0.5, 6.0, "nest_tubes");
    for x in [-38.0f32, -13.0, 13.0, 38.0] {
        m.b(x, 0.0, 0.0, 5.0, 3.0, 30.0, "nest_scale");
        for q in LR { m.r(x, 15.0, q * 9.0, 3.6, 25.0, 4.0, [q * 16.0, 0.0, 0.0], "bio_bone", W); }
        m.b(x, 3.0, 0.0, 3.0, 24.0, 3.0, "nest_spine");
    }
    // what is being worked on: pieces that have not decided yet what of
    for i in 0..5 {
        let x = -36.0 + i as f32 * 18.0 + (s.h(i) - 0.5) * 8.0;
        let z = if i % 2 == 0 { -11.0 } else { 11.0 };
        match (s.h(10 + i) * 3.0) as i32 {
            0 => { m.r(x, 32.2, z, 9.0, 4.4, 6.0, [0.0, s.h(20 + i) * 90.0, 0.0], "nest_tubes", W); m.glow(x, 34.4, z, 2.4, 0.8, 2.4, "crystal", hx(0x5CF0C8)); }
            1 => { m.r(x, 31.4, z, 12.0, 2.8, 3.0, [0.0, 20.0 + s.h(20 + i) * 60.0, 0.0], "bio_bone", W); m.r(x + 3.0, 31.2, z + 3.6, 7.0, 2.4, 2.4, [0.0, -30.0, 0.0], "bio_sinew", W); }
            _ => { m.b(x, 30.0, z, 7.0, 5.0, 7.0, "nest_amber"); m.b(x, 35.0, z, 5.0, 1.4, 5.0, "nest_scale"); }
        }
    }
}

/// The table with the country on it: every place they know of stands up out of it, and shines as brightly as there are lines there.
pub fn chart(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 14.0, 4.0, "nest_scale", "nest_scale", W);
    m.drum(0.0, 4.0, 0.0, 7.0, 20.0, "nest_spine", "nest_spine", W);
    m.drum(0.0, 24.0, 0.0, 40.0, 3.4, "nest_key", "nest_scale", W);
    m.drum(0.0, 27.4, 0.0, 36.0, 0.6, "nest_void", "nest_key", W);
    for i in 0..16 {
        let (a, r) = (i as f32 * 2.399, 32.0 * ((i as f32 + 0.6) / 16.0).sqrt());
        let h = 1.6 + 6.0 * s.h(i).powi(2);
        m.b(a.cos() * r, 28.0, a.sin() * r, 2.4, h, 2.4, "nest_scale");
        m.glow(a.cos() * r, 28.0 + h, a.sin() * r, 1.6, 1.2, 1.6, "crystal", if i % 5 == 0 { hx(0xE02A18) } else { hx(0xBE66F6) });
    }
    m.quick(Motion::Spin { axis: Vec3::Y, rate: 0.045 }, [0.0, 46.0, 0.0], |m| { for q in LR { m.b(q * 7.4, 45.0, 0.0, 12.0, 1.0, 1.0, "bio_bone"); m.glow(q * 13.0, 44.6, 0.0, 2.0, 2.0, 2.0, "crystal", hx(0xBE66F6)); } m.b(0.0, 43.0, 0.0, 4.0, 5.0, 4.0, "nest_runes"); });
    m.b(0.0, 28.0, 0.0, 1.6, 15.0, 1.6, "nest_tubes");
}

/// Faces, on pegs, looking at whoever comes in: men's. They are of something like wax, and each has somebody walking about under it who does not know that there are two of him.
pub fn visages(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 6.0, 100.0, 5.0, 14.0, "nest_scale");
    m.b(0.0, 5.0, 9.6, 96.0, 66.0, 3.0, "nest_ribbed");
    for q in LR { m.b(q * 47.0, 5.0, 6.6, 4.4, 70.0, 7.0, "nest_spine"); }
    m.b(0.0, 71.0, 6.6, 92.0, 4.0, 7.0, "nest_spine");
    const SKIN: [u32; 6] = [0xE6C2A4, 0xC48E68, 0x8A5A3C, 0xF0D6C0, 0x5E3C28, 0xD2A27E];
    for r in 0..3 { for c in 0..5 {
        let k = r * 5 + c;
        if s.h(k as i64) < 0.18 { continue }
        let (x, y) = (-36.0 + c as f32 * 18.0, 11.0 + r as f32 * 20.0);
        let t = hx(SKIN[(s.h(30 + k as i64) * 6.0) as usize % 6]);
        m.t(x, y, 6.2, 11.0, 13.0, 3.6, "wax", t);
        m.t(x, y + 5.0, 3.9, 2.6, 5.0, 1.8, "wax", t);
        for q in LR { m.b(x + q * 2.9, y + 8.2, 4.2, 2.4, 1.6, 0.6, "asphalt"); m.t(x + q * 2.9, y + 10.4, 4.1, 3.4, 0.8, 0.8, "wax", t.scale(0.45)); }
        m.b(x, y + 2.6, 4.2, 4.4, 0.8, 0.6, "asphalt");
        m.b(x, y + 13.0, 6.8, 2.0, 2.4, 2.0, "bio_bone");
    } }
    m.glow(0.0, 72.2, 2.6, 30.0, 1.4, 1.4, "crystal", hx(0xE0901E));
}

/// What has been read off people, on plates of bone as thin as a nail, thousands of them: from whom to whom, back to where nobody has a name any more.
pub fn ledger(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 4.0, 98.0, 4.0, 18.0, "nest_scale");
    for q in LR { m.b(q * 47.0, 4.0, 4.0, 4.0, 72.0, 17.0, "nest_spine"); }
    m.b(0.0, 4.0, 11.4, 90.0, 72.0, 2.0, "nest_ribbed");
    for r in 0..4 {
        let y = 4.0 + r as f32 * 18.0;
        if r > 0 { m.b(0.0, y, 3.4, 90.0, 1.6, 14.0, "nest_scale"); }
        let mut x = -43.0;
        let mut k = 0;
        while x < 40.0 {
            let w = 3.0 + 5.0 * s.h(r * 40 + k);
            if s.h(500 + r * 40 + k) < 0.86 { m.b(x + w * 0.5, y + if r > 0 { 1.6 } else { 0.0 }, 3.6, w - 0.6, 10.0 + 3.0 * s.h(900 + r * 40 + k), 10.0, if k % 4 == 0 { "bio_tag" } else { "bio_bone" }); }
            x += w;
            k += 1;
        }
    }
    m.b(0.0, 76.0, 4.0, 98.0, 3.0, 18.0, "nest_scale");
}

/// Something to sit on, if one is made like that.
pub fn stool(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 9.0, 2.6, "nest_scale", "nest_scale", W);
    for i in 0..3 { let a = i as f32 * 2.094 + s.h(1); m.r(a.cos() * 4.0, 7.4, a.sin() * 4.0, 2.4, 11.0, 2.4, [a.sin() * 12.0, 0.0, -a.cos() * 12.0], "bio_bone", W); }
    m.drum(0.0, 12.0, 0.0, 8.6, 2.0, "nest_hide", "nest_scale", W);
}

/// Three shelves between ribs, and on them what somebody is going to be put into: rings, bells, crowns, masks, helmets, blanks for leaves; each on its peg.
pub fn shelf(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 2.0, 92.0, 4.0, 22.0, "nest_scale");
    m.b(0.0, 4.0, 11.0, 86.0, 70.0, 2.0, "nest_ribbed");
    for q in LR { m.b(q * 43.6, 4.0, 2.0, 4.4, 74.0, 20.0, "nest_spine"); m.r(q * 40.0, 74.0, 2.0, 12.0, 4.0, 18.0, [0.0, 0.0, q * -24.0], "bio_bone", W); }
    for r in 0..3 {
        let y = if r == 0 { 4.0 } else { 6.0 + r as f32 * 23.0 };
        if r > 0 { m.b(0.0, y - 2.0, 3.0, 83.0, 2.0, 16.0, "nest_key"); }
        for c in 0..4 {
            let k = r * 4 + c;
            let x = -30.0 + c as f32 * 20.0 + (s.h(k) - 0.5) * 3.0;
            match (s.h(40 + k) * 7.0) as i32 {
                // rings, one in another
                0 => for i in 0..3 { m.drum(x, y + i as f32 * 3.4, 3.0, 7.4 - 0.8 * i as f32, 3.0, "nest_scale", "bio_bone", W); },
                // a bell, upside down
                1 => { m.drum(x, y, 3.0, 5.0, 2.0, "nest_scale", "nest_scale", W); m.drum(x, y + 2.0, 3.0, 7.2, 11.0, "glass", "nest_scale", hx(0xCFE8E0)); m.glow(x, y + 5.0, 3.0, 2.0, 2.4, 2.0, "crystal", hx(0xE0B040)); }
                // a crown of cables
                2 => { m.drum(x, y + 6.0, 3.0, 6.0, 2.6, "nest_scale", "nest_scale", W); for i in 0..6 { let a = i as f32 / 6.0 * std::f32::consts::TAU; m.r(x + a.cos() * 5.4, y + 4.0, 3.0 + a.sin() * 5.4, 1.4, 9.0, 1.4, [a.sin() * 16.0, 0.0, -a.cos() * 16.0], "bio_conduit", W); } m.b(x, y, 3.0, 1.6, 6.0, 1.6, "bio_bone"); }
                // masks on a peg
                3 => for i in 0..2 { let q = x - 4.0 + 8.0 * i as f32; m.b(q, y + 3.0, 1.0, 7.0, 9.0, 4.0, "nest_hide"); m.b(q, y + 4.0, -1.6, 3.4, 3.4, 2.4, "nest_tubes"); m.b(q, y + 11.0, 5.4, 2.0, 3.0, 10.4, "bio_bone"); },
                // a helmet, and it looks at one
                4 => { m.k(x, y, 3.0, 13.0, 12.0, 13.0, "nest_scale", "nest_scale"); m.b(x, y + 3.6, -3.7, 11.0, 3.0, 0.8, "asphalt"); m.glow(x, y + 4.4, -4.2, 7.0, 1.2, 0.5, "crystal", hx(0xE02A18)); for q in LR { m.r(x + q * 6.0, y + 11.0, 3.0, 2.0, 8.0, 2.0, [0.0, 0.0, q * -34.0], "bio_bone", W); } }
                // cuffs, in a bundle
                5 => for i in 0..4 { m.r(x - 5.0 + 3.4 * i as f32, y + 1.0, 2.0, 2.6, 9.0, 8.0, [0.0, 0.0, 8.0 * (s.h(60 + k + i) - 0.5)], "bio_conduit", W); },
                _ => { m.k(x, y, 3.0, 14.0, 10.0, 13.0, "nest_resin", "nest_resin"); m.b(x, y + 10.0, 3.0, 10.0, 1.6, 9.0, "bio_tag"); }
            }
        }
    }
    m.glow(0.0, 74.6, -4.6, 26.0, 1.2, 1.2, "crystal", hx(0x8CE02A));
}

/// A drum of something that is kept warm: it has a skin, and one sees that it is full.
pub fn drum(m: &mut M, s: &Look, _: f32) {
    m.drum(0.0, 0.0, 0.0, 14.0, 4.0, "nest_scale", "nest_scale", W);
    m.drum(0.0, 4.0, 0.0, 11.6, 27.0, if s.h(1) < 0.5 { "nest_amber" } else { "nest_hide" }, "nest_scale", W);
    for i in 0..3 { m.drum(0.0, 6.0 + i as f32 * 9.6, 0.0, 12.8, 2.2, "nest_spine", "nest_spine", W); }
    m.drum(0.0, 31.0, 0.0, 13.0, 3.4, "nest_scale", "nest_key", W);
    m.drum(0.0, 34.4, 0.0, 6.0, 2.0, "bio_bone", "nest_scale", W);
    m.r(5.0, 38.0, 3.0, 3.2, 11.0, 3.2, [22.0, 0.0, -30.0], "nest_tubes", W);
    m.b(0.0, 15.0, -12.4, 7.0, 9.0, 1.2, "nest_scale");
    m.glow(0.0, 16.2, -13.2, 3.6, 2.0 + 4.6 * s.h(2), 0.6, "crystal", if s.h(3) < 0.6 { hx(0x5CF0C8) } else { hx(0xE0901E) });
}

/// Pipes that come out of the floor and go into it again, three wheels on them, and an eye that shows how much goes through.
pub fn valves(m: &mut M, s: &Look, _: f32) {
    m.b(0.0, 0.0, 0.0, 46.0, 4.0, 18.0, "nest_scale");
    for i in 0..3 {
        let x = -15.0 + i as f32 * 15.0;
        let h = 40.0 + 18.0 * s.h(i);
        m.b(x, 4.0, 2.0, 6.4, h, 6.4, "nest_tubes");
        for y in [10.0f32, 26.0, h - 2.0] { m.b(x, y, 2.0, 8.2, 2.6, 8.2, "nest_spine"); }
        // the wheel, with four arms like fingers
        let y = 20.0 + 8.0 * s.h(10 + i);
        m.b(x, y, -3.6, 2.0, 2.0, 5.0, "bio_bone");
        for a in 0..4 { m.r(x, y + 1.0, -6.0, 11.0, 1.7, 1.7, [0.0, 0.0, a as f32 * 45.0 + 30.0 * s.h(20 + i)], "bio_bone", W); }
        m.glow(x, h - 8.0, -1.6, 2.4, 2.4, 0.8, "crystal", [hx(0x8CE02A), hx(0xE0901E), hx(0xE02A18)][(s.h(30 + i) * 3.0) as usize % 3]);
    }
    m.r(0.0, 58.0, 2.0, 36.0, 5.4, 5.4, [0.0, 0.0, 4.0], "nest_ribbed", W);
    m.r(20.0, 40.0, 3.0, 4.0, 40.0, 4.0, [0.0, 0.0, -7.0], "nest_tubes", W);
}

/// Cord, on a wheel as high as a table. The end of it is never quite still.
pub fn reel(m: &mut M, s: &Look, _: f32) {
    for q in LR {
        m.b(q * 15.0, 0.0, 0.0, 4.4, 3.0, 30.0, "nest_scale");
        for z in LR { m.r(q * 15.0, 15.0, z * 6.4, 3.4, 27.0, 3.4, [z * 22.0, 0.0, 0.0], "bio_bone", W); }
        m.r(q * 12.4, 25.0, 0.0, 2.6, 32.0, 32.0, [0.0, 0.0, 0.0], "nest_scale", W);
        m.r(q * 12.6, 25.0, 0.0, 2.2, 32.0, 32.0, [45.0, 0.0, 0.0], "nest_scale", W);
        m.b(q * 15.4, 23.0, 0.0, 3.6, 4.0, 4.0, "bio_bone");
    }
    let r = 20.0 + 6.0 * s.h(1);
    for a in 0..3 { m.r(0.0, 25.0, 0.0, 22.4, r, r, [a as f32 * 30.0, 0.0, 0.0], "bio_conduit", W); }
    m.quick(Motion::Swing { axis: Vec3::X, by: 5.0, every: 3.1 }, [0.0, 34.0, -12.0], |m| { m.b(4.0, 10.0, -13.4, 1.8, 24.0, 1.8, "nest_tubes"); m.b(4.0, 8.6, -13.4, 2.4, 2.4, 2.4, "bio_bone"); });
}

/// What has come off somebody who was undone, and nobody has cleared away yet.
pub fn husks(m: &mut M, s: &Look, _: f32) {
    // (the lowest of it lies flat, and the rest on that, at all angles)
    m.b(0.0, 0.0, 0.0, 34.0, 1.8, 24.0, "nest_hide");
    m.r(-9.0, 1.2, 3.0, 22.0, 2.2, 24.0, [0.0, 34.0, 0.0], "nest_resin", W);
    m.r(10.0, 1.4, -2.0, 24.0, 2.4, 20.0, [0.0, -28.0, 0.0], "nest_hide", W);
    for i in 0..9 {
        let (x, z) = ((s.h(i) - 0.5) * 24.0, (s.h(20 + i) - 0.5) * 14.0);
        let w = 8.0 + 8.0 * s.h(40 + i);
        m.r(x, 4.4 + 3.2 * s.h(60 + i) * (1.0 - x.abs() / 16.0), z, w, 2.4, w * 0.7, [s.h(80 + i) * 30.0 - 15.0, s.h(100 + i) * 180.0, s.h(120 + i) * 30.0 - 15.0], if i % 3 == 0 { "nest_resin" } else { "nest_hide" }, W);
    }
    for i in 0..3 { let x = (s.h(140 + i) - 0.5) * 22.0; m.r(x, 7.0, (s.h(150 + i) - 0.5) * 10.0, 2.0, 13.0, 2.0, [30.0 + 40.0 * s.h(160 + i), s.h(170 + i) * 360.0, 0.0], "bio_bone", W); }
}

/// Something as high as three men that bends its head and has one light in it, and that has a rim of another colour.
pub fn lamp(m: &mut M, s: &Look, f: f32) {
    m.drum(0.0, 0.0, 0.0, 9.0, 4.0, "nest_scale", "nest_scale", W);
    for i in 0..3 { let a = (i as f32 * 120.0).to_radians(); m.r(a.cos() * 8.0, 3.0, a.sin() * 8.0, 9.0, 3.0, 3.0, [0.0, -(i as f32) * 120.0, 0.0], "bio_bone", W); }
    for i in 0..9 { let w = 5.0 - 0.28 * i as f32; m.b(0.0, 4.0 + i as f32 * 8.2, 0.0, w, 7.0, w, "nest_spine"); m.b(0.0, 10.6 + i as f32 * 8.2, 0.0, w * 0.7, 2.0, w * 0.7, "bio_sinew"); }
    m.r(0.0, 80.0, -3.6, 3.0, 13.0, 3.0, [-48.0, 0.0, 0.0], "nest_spine", W);
    m.k(0.0, 78.0, -11.0, 13.0, 5.0, 13.0, "nest_scale", "nest_scale");
    if f > 0.5 {
        m.glow(0.0, 75.4, -11.0, 9.0, 2.6, 9.0, "crystal", hx(0xFFE2B0));
        m.glow(-4.9, 75.4, -11.0, 0.8, 2.6, 9.0, "crystal", hx(0xE02A60));
        m.glow(4.9, 75.4, -11.0, 0.8, 2.6, 9.0, "crystal", hx(0x3AA0F0));
    } else { m.b(0.0, 75.4, -11.0, 9.0, 2.6, 9.0, "asphalt"); }
    let _ = s;
}
