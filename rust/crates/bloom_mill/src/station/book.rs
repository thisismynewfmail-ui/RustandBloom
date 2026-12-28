//! An iron book higher than a man, and somebody who reads in it: a cowl with fire in it instead of a face, bowed over the pages, and two hands of bone that hold them open. In each page
//! is sand, and in the sand the glowing hollow of somebody. (-40, the breaking deck, by the dock; runs it: staff)
//!
//! Whoever is brought is stood between the pages on a plate with a wire up their back, as a sculptor stands his clay; their eyes are shut for them; the book is shut; the sand is rammed.
//! They are lifted out unharmed, and hung up again so that they can see what comes next. Then it is shut on nobody, and iron runs in.
//!
//! `in` and `out.0`: the rail (`dock.rs`); `in.1`: the cup at the nape of the cowl, where the ladle comes; `out.1`: the figure, the bust, the railings, the plates: to the Store.
//! The figure is their own body once more ([`Score::casting`]): somebody that comes after them all, and is nobody.

use super::cast::{hand, Fingers, CLAW, CUP, FIST, FLAT, LOOSE, POINT};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{Stuff, Weave, HOLE};
use crate::phrases::{tool_at, Hands};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat, Vec2};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "book",
    name: "the book",
    sort: Sort::Station,
    room: [6.9, 5.4, 5.8],
    options: &[
        Choice { id: "likeness", name: "A likeness", about: "Stood between the pages. \"Eyes shut, please.\"", takes: takes::BODY },
        Choice { id: "bust", name: "A bust", about: "The same, from the ribs up. The legs stay outside.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "iron", name: "Railings", about: "Hands, ribs, railings: the patterns cost nothing.", takes: takes::LOAD },
        Choice { id: "zincs", name: "Dockets", about: "Plates with nothing on them yet.", takes: takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.1, 14.0, 5.0, 8.4],
};

const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
use Temper::*;
use Voice::{Staff, Victim, Watcher};
pub const LINES: &[Line] = &[
    l(Victim, "hollow", Any, "There was somebody in there."),
    l(Victim, "hollow", Pleads, "Where is she? The one who was in there. Where is she now?"),
    l(Victim, "hollow", Talks, "She's smaller than me. It won't fit. I'm telling you now, it won't fit."),
    l(Victim, "hollow", Warns, "Next one, listen. It's sand. It's only sand. Breathe out before it shuts."),
    l(Victim, "hollow", Proud, "You might at least have swept."),
    l(Victim, "hollow", Numb, "It's warm."),
    l(Staff, "place", Exact, "Heels together. Weight on both feet. It is thirty seconds in the sand."),
    l(Staff, "place", Fond, "Any way you like to stand. It's how you will stand from now on, so do think."),
    l(Staff, "place", Sour, "Hands where they are. If you wave you'll wave for ever."),
    l(Staff, "place", Soft, "You can hide your face, if you'd rather. Some do. I don't mind which."),
    l(Staff, "place", Keen, "Chin up. No, up. There. Now you look like somebody."),
    l(Staff, "eyes", Exact, "Eyes shut, please."),
    l(Staff, "eyes", Fond, "Eyes shut, please. There. I'll do the other one."),
    l(Staff, "eyes", Soft, "Eyes shut, please. I'll say when."),
    l(Staff, "eyes", Keen, "Eyes shut, please. Or don't, it comes out either way."),
    l(Victim, "eyes", Pleads, "Don't shut it. I can stand very still without it. Look. Look how still."),
    l(Victim, "eyes", Bargains, "I know where there's another one like me. Better paint. I could tell you where."),
    l(Victim, "eyes", Fights, "Take your hand off my face."),
    l(Victim, "eyes", Talks, "Do I hold my breath? I don't breathe. Is that an advantage, in there?"),
    l(Staff, "ram", Exact, "Sixteen. I count aloud, so that you know."),
    l(Staff, "ram", Fond, "Hold still, and it will be over."),
    l(Staff, "ram", Sour, "You can knock as much as you like. It only makes it blurred."),
    l(Staff, "ram", Soft, "Nearly. Nearly. That was the worst of them."),
    l(Victim, "inside", Any, "I can't hear you any more."),
    l(Victim, "inside", Pleads, "It's in my mouth."),
    l(Victim, "inside", Numb, "It's quiet in here."),
    l(Victim, "out", Any, "Is that what I look like?"),
    l(Victim, "out", Proud, "The nose is wrong."),
    l(Victim, "out", Pleads, "Then you have it now. You have me. You don't need this one, do you? You don't need this one."),
    l(Victim, "out", Talks, "I can see where I was. I've never seen where I was before."),
    l(Staff, "waits", Fond, "It wants six minutes really. We say one."),
    l(Staff, "waits", Exact, "One does not open it early. It was opened early once."),
    l(Staff, "waits", Soft, "You can look away. It's only iron. People buy them for the garden."),
    l(Victim, "figure", Any, "She's looking at me."),
    l(Victim, "figure", Pleads, "Tell her to stop looking at me."),
    l(Victim, "figure", Proud, "She'll outlast you, you know."),
    l(Victim, "figure", Bargains, "If somebody asks for me, could they have that one? Would you tell them it's me?"),
    l(Victim, "figure", Numb, "That one can stay, then."),
    l(Staff, "figure", Fond, "Doesn't she look well. Not a mark on her. That's the sand, it's very kind."),
    l(Staff, "figure", Exact, "Eighty kilos. Signed on the sole. She goes up, and you go on."),
    l(Staff, "figure", Keen, "Which of you is it? Go on. Which?"),
    l(Staff, "figure", Soft, "I put them where they can see the gate. It's all I can do about it."),
    l(Watcher, "figure", Any, "I've seen that one. She stands in the park, by the water. I used to say good morning."),
    l(Victim, "bust", Any, "What happens to the rest of me?"),
    l(Staff, "bust", Exact, "From the ribs up. The legs are not wanted, you may do as you like with them."),
    l(Staff, "bust", Fond, "A head like that wants a good plinth."),
    l(Staff, "rails", Exact, "Seven to a length. The patterns cost nothing."),
    l(Staff, "rails", Sour, "They ask for spikes. We have hands. Hands keep people out just as well."),
    l(Staff, "rails", Soft, "I shut them, the hands, before I press them in. They look as if they held something."),
    l(Staff, "zincs", Exact, "Twenty-eight, and nothing on any of them yet."),
    l(Staff, "zincs", Fond, "This one's for whoever comes next. It's still warm."),
    l(Staff, "you", Any, "There is room. Would you like to see how you fit?"),
];

// ------------------------------------------------------------------------------------------------ where things are

/// Where the back of the book is; how far from it the middle of a page, and with that the place between the pages; how wide the sand is, half of it.
const H: f32 = 1.74;
const C: f32 = 0.90;
const HALF: f32 = 0.70;
const MIDST: f32 = H - C;
/// Each page is in two leaves, one over the other; the upper one may shut by itself.
const FOOT: f32 = 0.36;
const SPLIT: f32 = 1.34;
const TOP: f32 = 2.84;
/// It stands open so far that whoever is before it sees into both pages, and shuts through so many degrees more.
const OPEN: f32 = 14.0;
const SHUT: f32 = 90.0 - OPEN;
/// How far it is shut when nobody wants anything of it: as one holds a book.
const HELD: f32 = 0.24;
/// How far whoever stands between the pages is turned, as long as they are open: not quite into the one, so that whoever looks on sees who it is.
const ASIDE: f32 = 62.0;
/// The height at which everybody's head is in it, however tall they are; and how high the plate is when it is down.
const EYES: f32 = 2.10;
const PLATE: f32 = 0.33;
/// So far does the carriage go from the middle of the book to the dock.
const DOCKS: f32 = dock::DOCK[2] - MIDST;
/// How far the frame is turned for whoever is to see what has been made of them.
const FACES: f32 = 54.0;
/// Where a figure is stood for whoever hangs there to look at; and where it leaves.
const STANDS: P3 = [-1.12, 0.0, -0.52];
const LEAVES: P3 = [-3.35, 0.36, -0.50];

/// The page at +x, and the one at -x.
const SIDE: [f32; 2] = [1.0, -1.0];
const LEAF: [[&str; 2]; 2] = [["leaf.a0", "leaf.a1"], ["leaf.b0", "leaf.b1"]];
const RIM: [[&str; 2]; 2] = [["rim.a0", "rim.a1"], ["rim.b0", "rim.b1"]];
const PIT: [[&str; 2]; 2] = [["pit.a0", "pit.a1"], ["pit.b0", "pit.b1"]];
const CORE: [[&str; 2]; 2] = [["core.a0", "core.a1"], ["core.b0", "core.b1"]];
const FRESH: [[&str; 2]; 2] = [["fresh.a0", "fresh.a1"], ["fresh.b0", "fresh.b1"]];
const GLOW: [[&str; 2]; 2] = [["glow.a0", "glow.a1"], ["glow.b0", "glow.b1"]];
const FACE: [&str; 2] = ["face.a", "face.b"];
const RULE: [&str; 2] = ["rule.a", "rule.b"];
/// What fills a part of the hollow for somebody who has less: arms that hang, arms that are raised, legs, each on the side of the back of the book and on the side where it opens; the head.
const PLUG: [[&str; 7]; 2] = [["plug.a.hi", "plug.a.ho", "plug.a.ri", "plug.a.ro", "plug.a.li", "plug.a.lo", "plug.a.head"], ["plug.b.hi", "plug.b.ho", "plug.b.ri", "plug.b.ro", "plug.b.li", "plug.b.lo", "plug.b.head"]];
const HANDS_: [&str; 2] = ["pat.a.hands", "pat.b.hands"];
const RIBS_: [&str; 2] = ["pat.a.ribs", "pat.b.ribs"];
const BARS_: [&str; 2] = ["pat.a.bars", "pat.b.bars"];
const ZINC_: [&str; 2] = ["pat.a.zinc", "pat.b.zinc"];
const SEAM: [&str; 7] = ["seam0", "seam1", "seam2", "seam3", "seam4", "seam5", "seam6"];
const CLASP: [&str; 3] = ["clasp0", "clasp1", "clasp2"];
const RAM: [&str; 4] = ["ram0", "ram1", "ram2", "ram3"];
const ROW: [&str; 7] = ["row0", "row1", "row2", "row3", "row4", "row5", "row6"];

const SAND: Stuff = S::HIDE.run(0.0).edge(0.15).grain(1.1).polish(0.12);
const BURNT: Stuff = S::SOOTED.weave(Weave::Cast).run(0.0).edge(0.0).polish(0.1);

// ------------------------------------------------------------------------------------------------ the hollow of somebody

/// How far a place is outside something long and round, that is `ra` thick at one end and `rb` at the other; within it, below nought.
fn cap(p: Vec2, a: [f32; 2], b: [f32; 2], ra: f32, rb: f32) -> f32 {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + d * t) - (ra + (rb - ra) * t)
}
fn egg(p: Vec2, c: [f32; 2], r: [f32; 2]) -> f32 {
    let q = (p - Vec2::from(c)) / Vec2::from(r);
    (q.length() - 1.0) * r[0].min(r[1])
}
/// A head with its hair, a neck, a trunk that widens at the hem; `p` is measured from the middle of the page, towards where it opens, and from the floor.
fn trunk(p: Vec2) -> f32 {
    let hair = egg(p, [0.0, EYES + 0.045], [0.235, 0.205]).min(cap(p, [-0.165, EYES], [-0.185, EYES - 0.17], 0.070, 0.045)).min(cap(p, [0.165, EYES], [0.190, EYES - 0.15], 0.070, 0.050));
    let hips = cap(p, [0.0, 1.48], [0.0, 1.10], 0.150, 0.235);
    hair.min(egg(p, [0.0, EYES - 0.08], [0.170, 0.160]))
        .min(cap(p, [0.0, 1.95], [0.0, 1.78], 0.065, 0.085)).min(cap(p, [-0.17, 1.775], [0.17, 1.775], 0.078, 0.078))
        .min(cap(p, [0.0, 1.74], [0.0, 1.48], 0.180, 0.150)).min(hips)
}
/// An arm, on the side `s` says; hanging, or raised as in greeting.
fn arm(p: Vec2, s: f32, up: bool) -> f32 {
    let p = Vec2::new(p.x * s, p.y);
    if up {
        let hand = (0..4).map(|i| { let a = (-22.0 + 16.0 * i as f32).to_radians(); cap(p, [0.455, 2.20], [0.455 + a.sin() * 0.13, 2.20 + a.cos() * 0.13], 0.019, 0.014) }).fold(f32::MAX, f32::min);
        cap(p, [0.20, 1.785], [0.365, 1.90], 0.062, 0.050).min(cap(p, [0.365, 1.90], [0.44, 2.12], 0.048, 0.040)).min(cap(p, [0.44, 2.12], [0.455, 2.20], 0.044, 0.050)).min(hand).min(cap(p, [0.44, 2.17], [0.375, 2.23], 0.022, 0.015))
    } else {
        cap(p, [0.20, 1.785], [0.310, 1.60], 0.062, 0.052).min(cap(p, [0.310, 1.60], [0.350, 1.45], 0.048, 0.040)).min(cap(p, [0.352, 1.45], [0.360, 1.375], 0.050, 0.034))
    }
}
fn leg(p: Vec2, s: f32) -> f32 {
    let p = Vec2::new(p.x * s, p.y);
    cap(p, [0.10, 1.24], [0.105, 1.02], 0.080, 0.066).min(cap(p, [0.105, 1.02], [0.105, 0.76], 0.062, 0.050)).min(cap(p, [0.110, 0.72], [0.150, 0.685], 0.056, 0.044))
}
/// A hand at the end of a bar, reaching up: for railings.
fn grasp(p: Vec2, x: f32, open: bool) -> f32 {
    let p = Vec2::new(p.x - x, p.y);
    let palm = cap(p, [0.0, 2.02], [0.0, 2.10], 0.036, 0.046);
    let f = |i: i32| { let a = (if open { -20.0 + 13.0 * i as f32 } else { -6.0 + 4.0 * i as f32 } as f32).to_radians(); let l = if open { 0.125 } else { 0.055 }; let r = Vec2::new(-0.030 + 0.020 * i as f32, 2.13); cap(p, r.into(), (r + Vec2::new(a.sin(), a.cos()) * l).into(), 0.013, 0.009) };
    (0..4).map(f).fold(palm, f32::min).min(cap(p, [0.035, 2.06], [0.070, 2.12], 0.015, 0.011))
}

/// A sheet over the sand of a page (`q` 1 the one at +x, -1 the other): from `x[0]` to `x[1]` as measured from its middle towards where it opens, from such a height to such a one, `z` deep
/// in it, and painted only where `f` says so.
fn pane(k: &mut Bench, q: f32, x: [f32; 2], y: [f32; 2], z: f32, m: Stuff, f: impl Fn(Vec2) -> bool) {
    // (whoever stands before it has +x at the left)
    let (left, wide) = (if q > 0.0 { C + x[1] } else { -C - x[0] }, x[1] - x[0]);
    k.within(Affine3A::from_scale(Vec3::splat(0.5)), |k| {
        k.sheet([left * 2.0, y[1] * 2.0, z * 2.0], [-wide * 2.0, 0.0, 0.0], [0.0, (y[0] - y[1]) * 2.0, 0.0], m).draw(F::Skin, |t, _| {
            for v in 0..t.h { for u in 0..t.w {
                let at = left - (u as f32 + 0.5) / t.w as f32 * wide;
                if !f(Vec2::new(at * q - C, y[1] + (v as f32 + 0.5) / t.h as f32 * (y[0] - y[1]))) { t.put(u, v, HOLE); }
            } }
        });
    });
}
const ALL_: [f32; 2] = [-HALF, HALF];

/// One leaf of a page: a box of iron with sand in it, on the back of the book. `l` 0 the lower, 1 the upper. Made as it lies when it is flat open, its sand towards -z.
fn leaf(k: &mut Bench, s: &Spec, p: usize, q: f32, l: usize, bone: Stuff) -> Id {
    let (y0, y1) = if l == 0 { (FOOT, SPLIT - 0.012) } else { (SPLIT + 0.012, TOP) };
    // (where the two leaves meet the iron is thin, so that whoever is in there is not cut in two)
    let (w0, w1) = if l == 0 { (0.10, 0.012) } else { (0.012, 0.10) };
    let (mid, d) = ((y0 + y1) * 0.5, 0.42);
    let inner = [y0 + w0, y1 - w1];
    let id = k.part_r(LEAF[p][l], [0.0, 0.0, H], [0.0, q * OPEN, 0.0], |k| {
        k.cube([q * C, y0 + w0 * 0.5, d * 0.5], [HALF * 2.0 + 0.20, w0, d], S::BLACK_IRON);
        k.cube([q * C, y1 - w1 * 0.5, d * 0.5], [HALF * 2.0 + 0.20, w1, d], S::BLACK_IRON);
        for x in [C - HALF - 0.05, C + HALF + 0.05] { k.cube([q * x, mid, d * 0.5], [0.10, inner[1] - inner[0], d], S::BLACK_IRON); }
        let c = k.cube([q * C, mid, d - 0.035], [HALF * 2.0, inner[1] - inner[0], 0.05], S::PLATE_DARK);
        if l == 1 { c.sign(F::Back, if q > 0.0 { "LIKENESSES" } else { "FACE THIS SIDE" }, 1, 0xB79B62); }
        // rivets where one sees them, and a worn edge where hands have opened it
        for x in [C - HALF - 0.05, C + HALF + 0.05] { k.rivets([q * x, inner[0] + 0.10, 0.0], [q * x, inner[1] - 0.10, 0.0], [0.0, 0.0, -1.0], if l == 0 { 4 } else { 7 }, 0.018, S::STEEL); }
        // it has ribs on the outside, and a joint like a knuckle
        for i in 0..if l == 0 { 2 } else { 4 } {
            let y = y0 + 0.24 + i as f32 * 0.37;
            k.gut(&[(Vec3::new(q * 0.02, y, 0.20), 0.050), (Vec3::new(q * 0.34, y + 0.03, 0.49), 0.052), (Vec3::new(q * 1.10, y + 0.02, 0.53), 0.042), (Vec3::new(q * 1.72, y - 0.03, 0.47), 0.034), (Vec3::new(q * 1.93, y - 0.06, 0.28), 0.012)], 6, bone);
        }
        let y = y0 + 0.16 + 0.22 * p as f32;
        k.tube([0.0, y, 0.0], [0.0, y + 0.18, 0.0], 0.115, 9, S::IRON);
        k.beam([0.0, y + 0.09, 0.02], [q * 0.20, y + 0.09, 0.20], 0.14, 0.12, S::IRON);
        if l == 1 {
            // two openings above, with sand in them, for the rammers; and on the one page the cup of the mould
            for x in [H - 0.44, H - 1.12] { k.cube([q * x, y1 - 0.004, d * 0.5], [0.26, 0.02, 0.27], SAND.lit(0.9)); }
            if q > 0.0 { k.lathe([C, y1 - 0.01, 0.0], [0.0, 1.0, 0.0], &[[0.045, 0.0], [0.075, 0.07], [0.12, 0.13]], 9, S::FIREBRICK); }
        }
    });
    k.on(id, |k| {
        // ---- the sand as it is when somebody has been in it: hollow under hollow, each smaller than the one above
        let deep = |v: Vec2| (0..2).fold(trunk(v), |d, i| { let s = [1.0, -1.0][i]; d.min(arm(v, s, false)).min(arm(v, s, true)).min(leg(v, s)) });
        k.part(RIM[p][l], [0.0; 3], |k| { pane(k, q, ALL_, inner, 0.035, SAND, |v| deep(v) >= 0.0); pane(k, q, ALL_, inner, 0.062, BURNT, |v| deep(v) >= -0.013); });
        k.part(PIT[p][l], [0.0; 3], |k| { pane(k, q, ALL_, inner, 0.092, BURNT.lit(0.9), |v| deep(v) >= -0.030); pane(k, q, ALL_, inner, 0.122, BURNT.lit(1.3), |v| deep(v) >= -0.056); });
        k.part(CORE[p][l], [0.0; 3], |k| { pane(k, q, ALL_, inner, 0.150, BURNT.lit(1.6), |v| deep(v) >= -0.082); pane(k, q, ALL_, inner, 0.172, BURNT.lit(2.2), |_| true); });
        // what fills it again where there was nothing
        let part = |i: usize, v: Vec2| match i { 0 => arm(v, -1.0, false), 1 => arm(v, 1.0, false), 2 => arm(v, -1.0, true), 3 => arm(v, 1.0, true), 4 => leg(v, -1.0), 5 => leg(v, 1.0), _ => trunk(v) };
        for i in 0..7 {
            if (i == 4 || i == 5) != (l == 0) { continue; }
            let (x, y) = match i { 0 => ([-0.50, -0.06], [1.365, 1.90]), 1 => ([0.06, 0.50], [1.365, 1.90]), 2 => ([-0.62, -0.06], [1.68, 2.40]), 3 => ([0.06, 0.62], [1.68, 2.40]), 4 => ([-0.24, 0.0], [0.62, 1.315]), 5 => ([0.0, 0.24], [0.62, 1.315]), _ => ([-0.26, 0.26], [1.83, 2.36]) };
            k.part(PLUG[p][i], [0.0; 3], |k| pane(k, q, x, y, 0.030, SAND.lit(0.95), |v| part(i, v) < 0.012 && (i == 6 || trunk(v) >= 0.0)));
        }
        // and all of it smooth again, from above down
        k.part(FRESH[p][l], [0.0, inner[1], 0.0], |k| k.moved([0.0, -inner[1], 0.0], |k| pane(k, q, ALL_, inner, 0.020, SAND.grain(0.35).lit(1.10), |_| true)));
        // ---- other patterns: what shines through them is behind them
        k.part(GLOW[p][l], [0.0; 3], |k| pane(k, q, ALL_, inner, 0.085, BURNT.lit(1.4), |_| true));
        let bar = |v: Vec2, i: i32| cap(v, [-0.60 + 0.20 * i as f32, 0.62], [-0.60 + 0.20 * i as f32, 2.04], 0.026, 0.026);
        let bars = |v: Vec2| (0..7).fold(f32::MAX, |d, i| d.min(bar(v, i))).min(cap(v, [-0.68, 0.76], [0.68, 0.76], 0.030, 0.030)).min(cap(v, [-0.68, 1.66], [0.68, 1.66], 0.030, 0.030));
        if l == 0 {
            k.part(BARS_[p], [0.0; 3], |k| pane(k, q, ALL_, inner, 0.032, SAND, |v| bars(v) >= 0.0));
        } else {
            k.part(HANDS_[p], [0.0; 3], |k| pane(k, q, ALL_, inner, 0.032, SAND, |v| (0..7).fold(bars(v), |d, i| d.min(grasp(v, -0.60 + 0.20 * i as f32, i % 3 != 1))) >= 0.0));
            let rib = |v: Vec2| { let v = Vec2::new(v.x.abs(), v.y); (0..5).fold(cap(v, [0.0, 1.36], [0.0, 2.30], 0.040, 0.030), |d, i| { let y = 1.52 + 0.17 * i as f32; let w = [0.46, 0.55, 0.58, 0.52, 0.40][i]; d.min(cap(v, [0.0, y + 0.06], [w * 0.62, y + 0.05], 0.026, 0.024)).min(cap(v, [w * 0.62, y + 0.05], [w, y - 0.08], 0.024, 0.012)) }).min(cap(v, [0.66, 1.36], [0.66, 2.36], 0.028, 0.028)).min(cap(v, [0.0, 2.36], [0.66, 2.36], 0.028, 0.028)) };
            k.part(RIBS_[p], [0.0; 3], |k| pane(k, q, ALL_, inner, 0.032, SAND, |v| rib(v) >= 0.0));
            k.part(ZINC_[p], [0.0; 3], |k| pane(k, q, ALL_, inner, 0.032, SAND, |v| !(0..7).any(|i| (v.y - (2.62 - 0.185 * i as f32)).abs() < 0.072 && (0..4).any(|j| (v.x * -q - (-0.51 + 0.34 * j as f32)).abs() < 0.140))));
            // the face, in the page it was pressed into: shut eyes, a nose, a mouth
            k.part(FACE[p], [0.0; 3], |k| pane(k, q, [-0.15, 0.15], [EYES - 0.21, EYES + 0.05], 0.116, S::SOOTED.lit(0.4), |v| {
                let v = Vec2::new(v.x, v.y - EYES);
                let eye = |x: f32| { let d = v.x - x; d.abs() < 0.050 && (v.y + 0.022 + 0.020 * (1.0 - (d / 0.050).powi(2))).abs() < 0.012 };
                eye(0.075) || eye(-0.075) || cap(v, [0.0, -0.055], [0.0, -0.085], 0.010, 0.014) < 0.0 || cap(v, [-0.040, -0.146], [0.040, -0.146], 0.009, 0.009) < 0.0
            }));
        }
        // ---- a bar with a sharp edge, that goes down over the sand and leaves it smooth
        if l == 1 {
            k.part(RULE[p], [q * C, TOP + 0.045, -0.020], |k| { k.cube([0.0, 0.0, 0.0], [HALF * 2.0 + 0.14, 0.085, 0.055], S::STEEL); k.cube([0.0, -0.055, 0.012], [HALF * 2.0 - 0.02, 0.040, 0.018], S::BLADE); k.both(|k| { k.cube([HALF + 0.05, 0.0, 0.03], [0.07, 0.13, 0.09], S::BRASS); }); });
        }
        if q > 0.0 {
            // ---- where the pages meet: it is to be seen how high it has risen
            for i in 0..7 {
                if (i < 2) != (l == 0) { continue; }
                let (a, b) = [(0.40, 0.84), (0.86, 1.31), (1.37, 1.65), (1.67, 1.94), (1.96, 2.23), (2.25, 2.52), (2.54, 2.80)][i];
                k.part(SEAM[i], [C + HALF + 0.102, (a + b) * 0.5, 0.0], |k| { k.cube([0.0; 3], [0.012, b - a, 0.040], S::SOOTED.lit(0.7)); });
            }
            for i in 0..3 {
                if (i == 0) != (l == 0) { continue; }
                k.part_r(CLASP[i], [C + HALF + 0.115, [0.86, 1.80, 2.50][i], 0.19], [0.0, -112.0, 0.0], |k| {
                    k.tube([0.0, -0.09, 0.0], [0.0, 0.09, 0.0], 0.045, 8, S::STEEL);
                    k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.040), (Vec3::new(0.055, 0.0, -0.14), 0.038), (Vec3::new(0.055, 0.0, -0.32), 0.034), (Vec3::new(0.0, 0.0, -0.42), 0.026), (Vec3::new(-0.05, 0.0, -0.40), 0.010)], 6, if s.house == 1 { S::STEEL } else { S::BRASS });
                });
            }
        }
    });
    id
}
/// Seven bars, and each of them ends in a hand: some of them open, some shut on nothing.
fn railing(k: &mut Bench, m: Stuff) {
    for i in 0..7 {
        let x = -0.60 + 0.20 * i as f32;
        k.tube([x, 0.0, 0.0], [x, 1.38, 0.0], 0.022, 6, m);
        k.taper([x, 1.36, 0.0], [0.048, 0.034], [x, 1.47, 0.0], [0.086, 0.036], m);
        let open = i % 3 != 1;
        for f in 0..4 {
            let (r, a) = (Vec3::new(x - 0.030 + 0.020 * f as f32, 1.465, 0.0), (if open { -20.0 + 13.0 * f as f32 } else { -4.0 + 3.0 * f as f32 } as f32).to_radians());
            if open { let bend = 0.018 + 0.012 * ((i * 3 + f) % 3) as f32; k.gut(&[(r, 0.011), (r + Vec3::new(a.sin() * 0.06, a.cos() * 0.06, -0.006), 0.010), (r + Vec3::new(a.sin() * 0.115, a.cos() * 0.110, -bend), 0.005)], 5, m); }
            else { k.gut(&[(r, 0.012), (r + Vec3::new(0.0, 0.040, -0.012), 0.012), (r + Vec3::new(0.0, 0.034, -0.050), 0.011), (r + Vec3::new(0.0, -0.004, -0.046), 0.007)], 5, m); }
        }
        k.gut(&[(Vec3::new(x + 0.036, 1.40, 0.0), 0.012), (Vec3::new(x + 0.062, 1.44, -0.010), 0.011), (Vec3::new(x + if open { 0.080 } else { 0.040 }, 1.485, if open { -0.014 } else { -0.050 }), 0.006)], 5, m);
    }
    for y in [0.12f32, 1.02] { k.cube([0.0, y, 0.0], [1.36, 0.045, 0.030], m); }
}
/// A leaf of a gate that has been a chest.
fn gate(k: &mut Bench, m: Stuff) {
    k.spine(&[[0.0, 0.04, 0.0], [0.0, 1.68, 0.0]], [0.0, 0.0, 1.0], 0.10, 0.075, m);
    for i in 0..5 {
        let (y, w) = (0.87 + 0.17 * i as f32, [0.46f32, 0.55, 0.58, 0.52, 0.40][i]);
        k.both(|k| { k.gut(&[(Vec3::new(0.0, y + 0.06, 0.0), 0.022), (Vec3::new(w * 0.62, y + 0.05, -0.035), 0.021), (Vec3::new(w, y - 0.08, -0.050), 0.009)], 5, m); });
    }
    k.both(|k| { k.tube([0.66, 0.0, 0.0], [0.66, 1.74, 0.0], 0.026, 6, m); for i in 0..3 { let x = 0.16 + 0.17 * i as f32; k.tube([x, 0.0, 0.0], [x, 0.76, 0.0], 0.018, 5, m); } });
    for y in [0.06f32, 0.76, 1.72] { k.cube([0.0, y, 0.0], [1.36, 0.045, 0.030], m); }
}
/// Two boards beside it, with what nobody has fetched.
fn shelf(k: &mut Bench, bone: Stuff, m: Stuff) {
    for y in [0.94f32, 1.72] { k.cube([2.86, y, 2.10], [0.90, 0.05, 0.42], S::PLATE_DARK); }
    for x in [2.44f32, 3.28] { k.gut(&[(Vec3::new(x, 0.0, 2.26), 0.055), (Vec3::new(x, 0.50, 2.28), 0.034), (Vec3::new(x, 1.30, 2.24), 0.036), (Vec3::new(x, 1.95, 2.28), 0.020)], 6, bone); k.beam([x, 0.90, 2.24], [x, 0.90, 1.94], 0.04, 0.05, S::IRON); k.beam([x, 1.68, 2.24], [x, 1.68, 1.94], 0.04, 0.05, S::IRON); }
    for (i, (x, y)) in [(2.62f32, 0.965f32), (3.08, 0.965), (2.80, 1.745)].into_iter().enumerate() {
        // a head somebody ordered: they look out over whoever works here
        k.moved([x, y, 2.06], |k| k.turned([0.0; 3], [0.0, [12.0, -16.0, 6.0][i], 0.0], |k| {
            k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.11, 0.03], [0.055, 0.07], [0.050, 0.16]], 9, m);
            k.loft(&[([0.0, 0.13, 0.03], [0.20, 0.20], 2.4), ([0.0, 0.30, 0.04], [0.33, 0.30], 2.4), ([0.0, 0.46, 0.05], [0.32, 0.30], 2.3), ([0.0, 0.54, 0.05], [0.18, 0.18], 2.2)], [0.0, 1.0, 0.0], 9, m);
            k.within(Affine3A::from_translation(Vec3::new(0.0, 0.33, -0.050)) * Affine3A::from_rotation_x(-PI * 0.5) * Affine3A::from_scale(Vec3::new(0.94, 0.80, 0.90)), |k| super::cast::mask(k, false));
        }));
    }
    // and hands, that did not match
    for (i, x) in [3.02f32, 3.16, 3.28].into_iter().enumerate() { k.moved([x, 1.745, 2.06 + 0.05 * i as f32], |k| { k.taper([0.0; 3], [0.05, 0.05], [0.0, 0.10, 0.0], [0.08, 0.035], m); for f in 0..4 { let r = Vec3::new(-0.030 + 0.020 * f as f32, 0.095, 0.0); k.gut(&[(r, 0.011), (r + Vec3::new(0.0, 0.055, -0.006), 0.010), (r + Vec3::new(0.0, 0.095, -0.030 - 0.01 * i as f32), 0.005)], 5, m); } }); }
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let joint = if black { S::STEEL } else { S::IRON };
    let thin = if black { S::SINEW_DARK } else { S::SINEW };
    super::idle::build(k);
    // ---- the floor of it: a tray for the sand, rails for the carriage: out of the book to the dock, and across to where the finished ones go
    k.stand([0.0, 0.0, 0.62], [4.30, 0.07, 3.60], S::PLATE_DARK);
    k.beam([-2.1, 0.09, -1.16], [2.1, 0.09, -1.16], 0.10, 0.08, S::HAZARD);
    for x in [-0.27f32, 0.27] { k.beam([x, 0.095, -1.10], [x, 0.095, 1.36], 0.045, 0.05, S::STEEL); }
    for z in [-0.27f32, 0.27] { k.beam([-3.30, 0.095, STANDS[2] + z], [-0.30, 0.095, STANDS[2] + z], 0.045, 0.05, S::STEEL); }
    k.stand([-2.72, 0.0, STANDS[2]], [1.24, 0.07, 0.80], S::PLATE_DARK);
    // heaps of sand that has been shaken out, and a grid in the floor for it
    k.sheet([1.95, 0.085, 0.30], [-1.45, 0.0, 0.0], [0.0, 0.0, -0.80], S::GRATE);
    for (x, z, r) in [(1.72f32, 0.62f32, 0.30f32), (-1.62, 0.50, 0.24), (1.36, 0.86, 0.18)] { k.lathe([x, 0.06, z], [0.0, 1.0, 0.0], &[[r, 0.0], [r * 0.62, r * 0.30], [r * 0.20, r * 0.46], [0.0, r * 0.50]], 9, SAND.lit(0.8)); }
    // ---- the back of the book, that is a back
    k.stand([0.0, 0.0, 2.18], [1.05, 0.42, 0.62], S::PLATE_RUST).panel(F::Sides, 0.07);
    k.spine(&[[0.0, 0.40, 2.12], [0.0, 1.50, 2.02], [0.0, 2.75, 2.16], [0.0, 3.80, 2.22], [0.0, 4.55, 1.92], [0.0, 4.92, 1.38]], [0.0, 0.0, 1.0], 0.46, 0.34, bone);
    k.tube([0.0, 0.10, H], [0.0, 2.98, H], 0.075, 10, S::STEEL);
    for y in [0.32f32, SPLIT, 2.92] { k.beam([0.0, y, H], [0.0, y, 2.10], 0.20, 0.09, S::BLACK_IRON); }
    k.both(|k| {
        k.gut(&[(Vec3::new(0.40, 0.36, 2.28), 0.13), (Vec3::new(0.40, 1.50, 2.24), 0.090), (Vec3::new(0.34, 2.90, 2.36), 0.110), (Vec3::new(0.40, 4.05, 2.20), 0.100), (Vec3::new(0.62, 4.72, 1.50), 0.060)], 8, S::SINEW_DARK);
        k.hose_still(&[[0.30, 0.40, 2.46], [0.36, 1.70, 2.46], [0.24, 3.20, 2.52], [0.20, 4.40, 2.36], [0.14, 4.92, 1.70]], 0.055, S::HOSE);
        // the girdle its arms hang from
        k.gut(&[(Vec3::new(0.0, 4.78, 1.50), 0.13), (Vec3::new(0.40, 4.92, 1.30), 0.095), (Vec3::new(0.78, 4.90, 0.92), 0.085), (Vec3::new(0.92, 4.80, 0.58), 0.110)], 8, bone);
        k.gut(&[(Vec3::new(0.10, 4.30, 2.05), 0.050), (Vec3::new(0.52, 4.40, 1.60), 0.060), (Vec3::new(0.88, 4.72, 0.72), 0.032)], 6, thin);
    });
    // ---- the yoke with four rammers, over where the sand is when it is shut
    k.both(|k| { k.beam([0.215, 4.02, 2.06], [0.215, 3.98, 0.26], 0.085, 0.13, S::BLACK_IRON); });
    k.beam([-0.30, 3.98, 0.30], [0.30, 3.98, 0.30], 0.10, 0.15, S::HAZARD);
    for (i, n) in RAM.iter().enumerate() {
        let (x, z) = ([-0.215f32, 0.215][i % 2], [0.44f32, 1.12][i / 2]);
        k.tube([x, 3.90, z], [x, 4.22, z], 0.070, 8, S::IRON);
        k.part(n, [x, 3.98, z], |k| {
            k.tube([0.0, -0.62, 0.0], [0.0, 0.36, 0.0], 0.032, 7, S::ROD);
            k.taper([0.0, -0.80, 0.0], [0.17, 0.24], [0.0, -0.60, 0.0], [0.11, 0.14], S::STEEL);
        });
    }
    // ---- the cowl: riveted plate, fire in it, and a tongue
    let brow = k.part("brow", [0.0, 4.72, 1.18], |k| {
        // (from the nape, small, to where it opens, forwards and down)
        let ring = |c: P3, w: f32, h: f32, tip: f32| -> Vec<Vec3> { (0..14).map(|i| { let a = (i as f32 + 0.5) / 14.0 * TAU; let (x, y) = (a.cos(), a.sin()); Vec3::from(c) + Quat::from_rotation_x(tip.to_radians()) * Vec3::new(x * w * 0.5 * (1.0 - 0.16 * y.max(0.0)), y * h * 0.5 + if y > 0.0 { 0.06 * h * (1.0 - x.abs()) } else { 0.0 }, 0.0) }).collect() };
        let skin = [ring([0.0, 0.10, 0.26], 0.30, 0.30, -20.0), ring([0.0, 0.10, 0.06], 0.62, 0.62, -26.0), ring([0.0, -0.04, -0.22], 0.80, 0.86, -34.0), ring([0.0, -0.24, -0.46], 0.74, 0.90, -40.0), ring([0.0, -0.30, -0.56], 0.66, 0.84, -42.0)];
        k.skin(&skin, [true, false], if black { S::PLATE_DARK } else { S::PLATE_RUST.lit(0.8) });
        let at = k.faces.len();
        let inner: Vec<Vec<Vec3>> = skin.iter().map(|r| { let c = r.iter().sum::<Vec3>() / r.len() as f32; r.iter().map(|p| c + (*p - c) * 0.90 + Vec3::new(0.0, 0.0, -0.012)).collect() }).collect();
        k.skin(&inner, [false, false], S::FIREBRICK);
        for f in &mut k.faces[at..] { f.n = -f.n; }
        // its rim, and stitches round it
        let r = &skin[4];
        for i in 0..14 { let (a, b) = (r[i], r[(i + 1) % 14]); k.beam((a * 1.0).into(), b.into(), 0.05, 0.05, S::BLACK_IRON); }
        for r in [&skin[2], &skin[3]] { for i in (0..14).step_by(2) { k.bolt(r[i].into(), (r[i] - r.iter().sum::<Vec3>() / 14.0).normalize_or(Vec3::Y).into(), 0.026, S::STEEL); } }
        // a fire where one looks for a face: it goes back a long way
        k.turned([0.0, 0.00, -0.14], [-34.0, 0.0, 0.0], |k| { k.tube([0.0, 0.00, -0.10], [0.0, 0.00, -0.06], 0.27, 10, S::EMBER); k.tube([0.0, -0.06, -0.14], [0.0, -0.06, -0.10], 0.17, 9, S::MOLTEN); });
        k.lamp([0.0, -0.42, -0.66], [1.0, 0.46, 0.13], 4.4);
        // the cup at its nape
        k.vessel([0.0, 0.34, 0.14], &[[0.13, 0.0], [0.22, 0.14], [0.27, 0.24]], 0.04, 10, S::SOOTED, S::EMBER);
        k.tube([0.0, 0.22, 0.14], [0.0, 0.38, 0.14], 0.10, 8, S::BLACK_IRON);
        k.socket("in.1", [0.0, 0.60, 0.14], [0.0, -1.0, 0.0]);
    });
    k.beam([0.0, 4.86, 1.48], [0.0, 4.80, 1.16], 0.26, 0.20, S::BLACK_IRON);
    // (it runs down from under the cowl, along a pipe like a gullet, and out over the place where the cup of the mould is)
    k.gut(&[(Vec3::new(0.0, 4.10, 1.02), 0.085), (Vec3::new(0.0, 3.86, 0.94), 0.070), (Vec3::new(0.0, 3.66, 0.80), 0.064), (Vec3::new(0.0, 3.50, MIDST), 0.058)], 9, if black { S::HOSE } else { S::GULLET });
    k.lathe([0.0, 4.04, 1.00], [0.0, 1.0, 0.0], &[[0.09, 0.0], [0.16, 0.10], [0.19, 0.16]], 9, S::SOOTED);
    k.beam([0.0, 3.92, 1.0], [0.0, 3.98, 1.9], 0.10, 0.10, S::BLACK_IRON);
    k.part("lip", [0.0, 3.49, MIDST], |k| { k.lathe([0.0; 3], [0.0, -1.0, 0.0], &[[0.062, 0.0], [0.074, 0.03], [0.052, 0.07]], 8, S::FIREBRICK); k.tube([0.0, -0.068, 0.0], [0.0, -0.076, 0.0], 0.034, 7, S::MOLTEN); });
    k.part("stream", [0.0, 3.42, MIDST], |k| { k.gut(&[(Vec3::new(0.0, 0.01, 0.0), 0.030), (Vec3::new(0.0, -0.12, 0.0), 0.024), (Vec3::new(0.0, -0.40, 0.0), 0.020)], 6, S::MOLTEN); });
    let _ = brow;
    // ---- the pages
    let upper: Vec<Id> = SIDE.into_iter().enumerate().map(|(p, q)| { leaf(k, s, p, q, 0, bone); leaf(k, s, p, q, 1, bone) }).collect();
    k.lamp([0.0, 1.85, 0.62], [1.0, 0.34, 0.08], 4.4);
    // ---- the carriage: a truck, a lift, a plate that turns, and on it a wire up the back of whoever stands there
    let cart = k.part("cart", [0.0, 0.0, MIDST], |k| {
        k.cube([0.0, 0.205, 0.0], [0.70, 0.09, 0.70], S::BLACK_IRON).band(F::Sides, 0.0, 0.03, S::HAZARD);
        for x in [-0.27f32, 0.27] { for z in [-0.27f32, 0.27] { k.tube([x - 0.03, 0.155, z], [x + 0.03, 0.155, z], 0.050, 8, S::STEEL); } }
        k.tube([0.0, 0.10, 0.0], [0.0, 0.25, 0.0], 0.15, 10, S::IRON);
    });
    let lift = k.on(cart, |k| k.part("lift", [0.0, PLATE - 0.05, 0.0], |k| { k.tube([0.0, -0.52, 0.0], [0.0, 0.0, 0.0], 0.085, 9, S::ROD); }));
    let stage = k.on(lift, |k| k.part("stage", [0.0, 0.05, 0.0], |k| {
        k.lathe([0.0, -0.045, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.30, 0.012], [0.31, 0.030], [0.31, 0.045]], 14, S::STEEL);
        k.gear([0.0, -0.055, 0.0], [0.0, 1.0, 0.0], 0.235, 20, 0.03, 0.03, S::IRON);
    }));
    k.on(stage, |k| k.part("wire", [0.0, 0.0, 0.235], |k| {
        // (it stands behind them; what holds them goes round them from there)
        k.gut(&[(Vec3::new(0.0, -0.01, 0.0), 0.018), (Vec3::new(0.0, 0.45, 0.02), 0.013), (Vec3::new(0.0, 0.86, -0.02), 0.013), (Vec3::new(0.0, 1.18, -0.01), 0.011)], 5, S::STEEL);
        k.part("clip.w", [0.0, 0.92, -0.03], |k| k.both(|k| { k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.014), (Vec3::new(0.12, 0.0, -0.04), 0.013), (Vec3::new(0.175, 0.0, -0.19), 0.012), (Vec3::new(0.10, 0.0, -0.33), 0.006)], 5, S::STEEL); }));
        k.part("clip.n", [0.0, 1.19, -0.02], |k| k.both(|k| { k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.011), (Vec3::new(0.065, 0.0, -0.07), 0.010), (Vec3::new(0.090, 0.0, -0.20), 0.009), (Vec3::new(0.050, 0.0, -0.285), 0.004)], 5, S::STEEL); }));
    }));
    // what is stood on it when it is done: a plinth, railings of hands, a gate of ribs, a crate for plates
    let cold = S::IRON.rust(0.04, 4.0).polish(0.5);
    k.on(stage, |k| {
        k.part("plinth", [0.0; 3], |k| { k.stand([0.0, 0.0, 0.0], [0.46, 0.10, 0.36], cold); k.taper([0.0, 0.10, 0.0], [0.38, 0.29], [0.0, 0.78, 0.0], [0.30, 0.23], cold).panel(F::Sides, 0.05); k.stand([0.0, 0.78, 0.0], [0.40, 0.07, 0.31], cold); });
        k.part("railing", [0.0; 3], |k| railing(k, cold));
        k.part("gate", [0.0; 3], |k| gate(k, cold));
        k.part("crate", [0.0; 3], |k| { for z in [-1.0f32, 1.0] { k.cube([0.0, 0.13, z * 0.25], [0.86, 0.26, 0.03], S::PLATE_DARK); } k.both(|k| { k.cube([0.42, 0.13, 0.0], [0.03, 0.26, 0.50], S::PLATE_DARK); }); k.cube([0.0, 0.015, 0.0], [0.84, 0.03, 0.50], S::PLATE_DARK); });
    });
    k.on(stage, |k| k.lamp([0.0, 1.10, 0.0], [1.0, 0.24, 0.045], 3.4));
    // ---- twenty-eight plates with nothing on them, four to a row: they hang in the page until it is shaken
    let zinc = Stuff { ramp: [0x3C4448, 0x55606A, 0x74808A, 0x949FA6, 0xB4BCC0, 0xD6DCDE], ..S::STEEL }.rust(0.0, 4.0);
    k.on(upper[1], |k| for (i, n) in ROW.iter().enumerate() {
        k.part(n, [-C, 2.62 - 0.185 * i as f32, 0.02], |k| for j in 0..4 { let x = -0.51 + 0.34 * j as f32; k.cube([x, 0.0, 0.0], [0.27, 0.135, 0.016], zinc); k.tube([x, 0.045, -0.012], [x, 0.045, -0.006], 0.012, 6, S::BLACK_IRON); });
    });
    // ---- the light one works by
    k.cage_lamp([0.52, 3.72, 0.12], [0.0, -1.0, -0.25], 0.10, S::LAMP_AMBER, [1.0, 0.74, 0.42], 4.6);
    k.pipe(&[[0.24, 4.02, 0.32], [0.52, 4.00, 0.20], [0.52, 3.80, 0.14]], 0.020, 6, S::IRON);
    // ---- a shelf with what nobody has fetched
    shelf(k, bone, cold);
    // ---- its hands
    k.bare = true;
    for (n, x) in [("left", -1.0f32), ("right", 1.0)] {
        let a = k.arm(n, [x * 0.94, 4.70, 0.58], [180.0, 0.0, 0.0], Size { upper: 1.62, fore: 1.56, heft: 0.20 }, Look::Bone, Tool::Bare(0.46));
        hand(k, a, 1.62, bone, joint, thin);
        k.at_home(a, [x * 0.66, 2.35, -0.60], [0.0, 1.0, -0.05]);
    }
    k.bare = false;
    k.on(stage, |k| k.part("feeder", [0.0, 1.70, 0.0], |k| { k.cone([0.0, -0.10, 0.0], [0.0, 0.10, 0.0], 0.024, 0.040, 7, cold); k.lathe([0.0, 0.08, 0.0], [0.0, 1.0, 0.0], &[[0.040, 0.0], [0.085, 0.05], [0.092, 0.09]], 8, cold); }));
    // ---- a bag of powder on a hook
    k.beam([-0.42, 3.96, 0.30], [-0.28, 3.96, 0.30], 0.03, 0.03, S::STEEL);
    k.part("bag", [-0.42, 3.93, 0.30], |k| { k.beam([0.0, 0.03, 0.0], [0.0, -0.16, 0.0], 0.016, 0.016, S::WEBBING); k.gut(&[(Vec3::new(0.0, -0.14, 0.0), 0.028), (Vec3::new(0.0, -0.20, 0.0), 0.070), (Vec3::new(0.01, -0.31, 0.0), 0.105), (Vec3::new(0.0, -0.40, 0.0), 0.070), (Vec3::new(0.0, -0.44, 0.0), 0.015)], 8, S::ENAMEL.weave(Weave::Strap).rust(0.0, 4.0).lit(0.8)); });
    k.block([0.0, 0.0, 2.18], [1.1, 3.0, 0.8]);
    k.both(|k| k.block([1.0, 0.0, 1.86], [1.7, 2.9, 0.5]));
    k.socket("out.1", LEAVES, [-1.0, 0.0, 0.0]);
    dock::build(k, s);
}

// ------------------------------------------------------------------------------------------------ by itself

/// Which lamp is which: the fire in the cowl, what shines out of the pages, what a figure gives, the light one works by.
const COWL: usize = 0;
const PAGES: usize = 1;
const SHINE: usize = 2;
const WORK: usize = 3;
/// Which hand belongs to which page.
const ARM: [&str; 2] = ["right", "left"];
/// How hot the hollows are when they have been left alone.
const EMBERS: f32 = 0.36;

/// Where a place on a page is in the room, when it is so far shut (0 open .. 1).
fn on_page(q: f32, shut: f32, at: P3) -> Vec3 {
    Quat::from_rotation_y((q * (OPEN + SHUT * shut)).to_radians()) * Vec3::from(at) + Vec3::Z * H
}
fn turned(q: f32, shut: f32, way: P3) -> Vec3 {
    Quat::from_rotation_y((q * (OPEN + SHUT * shut)).to_radians()) * Vec3::from(way)
}
/// How far a hand has to be turned about the way it points for its palm to look there.
fn palm(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, to: Vec3) -> f32 {
    let d = way.normalize_or(Vec3::NEG_Y);
    let a = tool_at(rig, arm, tip, d, 0.0).transform_vector3(Vec3::Z);
    let b = (to - d * to.dot(d)).normalize_or(a);
    a.cross(b).dot(d).atan2(a.dot(b)).to_degrees()
}
/// Where a hand lies when it holds the book: flat against the outside of its page, near where it opens; and the way it points there.
fn cover(q: f32) -> (P3, P3) {
    ([q * 1.50, 2.30, 0.57], [q * 0.16, -0.985, 0.02])
}
fn covers(rig: &Rig, p: usize, shut: f32) -> f32 {
    let (at, way) = cover(SIDE[p]);
    palm(rig, rig.arm(ARM[p]), on_page(SIDE[p], shut, at), turned(SIDE[p], shut, way), turned(SIDE[p], shut, [0.0, 0.0, -1.0]))
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    super::idle::knows(rig, p, n, [[-2.2, 1.0, -2.0], [2.2, 2.3, 0.0]]);
    let k = super::idle(n);
    let near = since(n.clocks.near, 0.75, 2.6) * k;
    let b = |n: &str| rig.bone(n);
    // ---- as one holds a book that one knows: it breathes a little; and when somebody comes, it opens
    let read = HELD + 0.05 * stir(n.clock * 0.17, s ^ 1) + 0.012 * (n.clock * 0.8).sin() * n.rate;
    let shut = read * (1.0 - near) * k.max(if n.t.is_some() { 0.0 } else { 1.0 });
    for (i, q) in SIDE.into_iter().enumerate() { for l in 0..2 { p.turn(b(LEAF[i][l]), Vec3::Y, q * SHUT * shut); } }
    // ---- one of them was in it last: arms down, the face in the page at the left
    for i in 0..2 {
        for l in 0..2 {
            p.grow[b(FRESH[i][l]) as usize] = Vec3::new(1.0, GONE, 1.0);
            p.grow[b(GLOW[i][l]) as usize] = Vec3::splat(GONE);
            let h = (EMBERS + 0.05 * stir(n.clock * 0.7, s ^ (4 + i as u64)) + 0.03 * stir(n.clock * 3.1, s ^ 6) + 0.16 * near) * k;
            p.heat(b(PIT[i][l]), h);
            p.heat(b(CORE[i][l]), h + 0.16 * k);
        }
        for q in [0, 1, 4, 5, 6] { p.grow[b(PLUG[i][q]) as usize] = Vec3::splat(GONE); }
        for q in [HANDS_[i], RIBS_[i], BARS_[i], ZINC_[i]] { p.grow[b(q) as usize] = Vec3::splat(GONE); }
    }
    p.grow[b(FACE[1]) as usize] = Vec3::splat(GONE);
    for q in ROW.into_iter().chain(["plinth", "railing", "gate", "crate", "feeder", "stream", "wire"]) { p.grow[b(q) as usize] = Vec3::splat(GONE); }
    p.lamp[COWL] = 0.72 + 0.14 * stir(n.clock * 1.9, s ^ 7) + 0.08 * stir(n.clock * 6.3, s ^ 8);
    p.lamp[PAGES] = 0.62 + 0.10 * stir(n.clock * 1.2, s ^ 9) + 0.40 * near;
    p.lamp[SHINE] = 0.0;
    p.lamp[WORK] = if stir(n.clock * 4.3, s ^ 10) > 0.90 { 0.3 } else { 0.85 };
    // ---- it reads: along the line, back, and on to the next; and looks up, when there is something to look up for
    let line = (n.clock * 0.16).rem_euclid(1.0);
    let along = if line < 0.86 { line / 0.86 } else { 1.0 - (line - 0.86) / 0.14 } * 2.0 - 1.0;
    let page = (n.clock * 0.16 / 7.0).rem_euclid(1.0);
    let brow = b("brow");
    p.turn(brow, Vec3::Y, 9.0 * along * (1.0 - near) * k + 2.0 * stir(n.clock * 0.3, s ^ 11));
    p.turn(brow, Vec3::X, (-3.0 + 7.0 * page) * -1.0 * (1.0 - near) * k + 9.0 * near);
    let you = n.eyes.unwrap_or(Vec3::new(0.4, 1.6, -5.0));
    p.turn(brow, Vec3::Y, near * ((-(you.x)).atan2(-(you.z - 1.2)).to_degrees()).clamp(-26.0, 26.0) * 0.8);
    // ---- and its hands
    for (i, q) in SIDE.into_iter().enumerate() {
        let a = rig.arm(ARM[i]);
        let ((at, way), id) = (cover(q), b(LEAF[i][1]));
        let on = Spot::on(id, [at[0] + 0.012 * stir(n.clock * 0.4, s ^ (20 + i as u64)), at[1] + 0.03 * stir(n.clock * 0.23, s ^ (22 + i as u64)), at[2]]);
        let held = (Way::With(id, way.into()), covers(rig, i, shut));
        // (the one opens it for you; the other shows you where there is room)
        let show = if i == 1 { near } else { 0.0 };
        let to = Vec3::new(-0.62, 1.86, -0.10 + 0.03 * stir(n.clock * 0.7, s ^ 25));
        let point = Vec3::new(0.62, -0.18, 0.76).normalize();
        let open = palm(rig, a, to, point, Vec3::new(-0.2, 1.0, -0.35));
        p.reach[a] = Some(Reach { from: on, to: Spot::At(to), mix: show, arc: Vec3::new(-0.25, 0.10, -0.25), way: (held.0, Way::Dir(point), show), roll: held.1 + (open - held.1) * show, open: 0.0, shake: Vec3::ZERO });
        let mut c = LOOSE;
        for f in 0..5 { for g in 0..2 { c[f][g] = c[f][g] * 0.45; c[f][g] += (FLAT[f][g] - c[f][g]) * show; } }
        // (a finger lifts, and lies down again: it has come to the end of a line)
        if i == 0 && line > 0.86 { c[0][0] += 16.0 * ((line - 0.86) / 0.14 * PI).sin() * (1.0 - near); }
        Fingers::of(rig, ARM[i]).lives(p, &c, n.clock, s ^ (30 + i as u64), 2.2);
    }
    let bag = b("bag");
    p.turn(bag, Vec3::X, 3.0 * stir(n.clock * 0.5, s ^ 40));
    p.turn(bag, Vec3::Z, 3.0 * stir(n.clock * 0.43, s ^ 41));
    dock::habit(rig, p, n);
}

// ------------------------------------------------------------------------------------------------ with somebody

/// Its parts by number.
struct Parts { leaf: [[Id; 2]; 2], rim: [[Id; 2]; 2], pit: [[Id; 2]; 2], core: [[Id; 2]; 2], fresh: [[Id; 2]; 2], glow: [[Id; 2]; 2], face: [Id; 2], rule: [Id; 2], plug: [[Id; 7]; 2], hands: [Id; 2], ribs: [Id; 2], bars: [Id; 2], zinc: [Id; 2], seam: [Id; 7], clasp: [Id; 3], ram: [Id; 4], row: [Id; 7], brow: Id, stream: Id, bag: Id, cart: Id, lift: Id, stage: Id, wire: Id, waist: Id, nape: Id, plinth: Id, railing: Id, gate: Id, crate_: Id, feeder: Id }
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        let four = |v: [[&str; 2]; 2]| v.map(|v| v.map(b));
        Parts {
            leaf: four(LEAF), rim: four(RIM), pit: four(PIT), core: four(CORE), fresh: four(FRESH), glow: four(GLOW), face: FACE.map(b), rule: RULE.map(b), plug: PLUG.map(|v| v.map(b)), hands: HANDS_.map(b), ribs: RIBS_.map(b), bars: BARS_.map(b), zinc: ZINC_.map(b), seam: SEAM.map(b), clasp: CLASP.map(b), ram: RAM.map(b), row: ROW.map(b),
            brow: b("brow"), stream: b("stream"), bag: b("bag"), cart: b("cart"), lift: b("lift"), stage: b("stage"), wire: b("wire"), waist: b("clip.w"), nape: b("clip.n"), plinth: b("plinth"), railing: b("railing"), gate: b("gate"), crate_: b("crate"), feeder: b("feeder"),
        }
    }
}
/// What the hollow in the sand is of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Print {
    /// somebody: which page has the face; for each of the arms, theirs left and right, whether it hangs (0), is raised (1) or is not to be seen (2); their legs; their head
    One { page: usize, arms: [u8; 2], legs: [bool; 2], head: bool },
    Hands, Ribs, Plates,
}
fn shown(s: &mut Score, b: Id, t: f32, yes: bool) {
    if t <= 0.0 { s.set(b, Dof::Size, if yes { 0.0 } else { -1.0 }) } else { s.go(b, Dof::Size, t, 0.01, if yes { 0.0 } else { -1.0 }, Ease::Line); }
}

/// Whoever reads in it, at work: its parts, its two hands and their fingers, and how it goes about it.
struct Reader<'a> { rig: &'a Rig, b: Parts, h: [Hand; 2], f: [Fingers; 2], m: Hands, tall: f32, you: Option<Vec3>, first: usize }
impl<'a> Reader<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &Job) -> Reader<'a> {
        let b = Parts::of(rig);
        let worn = s.dice.range(0.1, 0.5);
        let r = Reader { rig, h: [s.hand(rig.arm(ARM[0])), s.hand(rig.arm(ARM[1]))], f: ARM.map(|a| Fingers::of(rig, a)), m: Hands::new(j.cruel, worn, 1.16 - 0.30 * j.cruel), tall: j.tall, you: (j.at.length_squared() > 0.01).then_some(j.at), first: s.dice.below(2), b };
        let b = &r.b;
        // ---- everything here is said once, so that the machine lets go of it as long as this lasts
        for i in 0..2 {
            for l in 0..2 {
                s.mine(b.leaf[i][l]);
                s.set(b.leaf[i][l], Dof::RY, SIDE[i] * SHUT * HELD);
                s.mine(b.fresh[i][l]);
                s.set(b.fresh[i][l], Dof::Long, -1.0);
                s.mine(b.glow[i][l]);
                s.set(b.pit[i][l], Dof::Heat, EMBERS);
                s.set(b.core[i][l], Dof::Heat, EMBERS + 0.16);
            }
            for q in b.plug[i].into_iter().chain([b.hands[i], b.ribs[i], b.bars[i], b.zinc[i], b.face[i]]) { s.mine(q); }
            let ((at, way), id) = (cover(SIDE[i]), b.leaf[i][1]);
            s.rests(r.h[i].arm, Spot::on(id, at), Way::With(id, way.into()));
            let roll = covers(rig, i, HELD);
            s.roll(&r.h[i], roll, 0.001, Ease::Line);
            r.f[i].begin(s, &LOOSE.map(|c| c.map(|v| v * 0.45)));
        }
        for q in b.row.into_iter().chain([b.plinth, b.railing, b.gate, b.crate_, b.feeder, b.stream, b.wire]) { s.mine(q); shown(s, q, 0.0, false); }
        for i in [COWL, PAGES, SHINE, WORK] { s.mine_lamp(i); }
        s.lamp(SHINE, 0.0, 0.01, 0.0);
        s.lamp(PAGES, 0.0, 0.01, 0.62);
        r.prints(s, 0.0, Print::One { page: 0, arms: [0, 0], legs: [true, true], head: true });
        r
    }
    /// The hollow is of something else from then on. (Said while it is shut, or smooth.)
    fn prints(&self, s: &mut Score, t: f32, what: Print) {
        let b = &self.b;
        let one = matches!(what, Print::One { .. });
        for i in 0..2 {
            for l in 0..2 { shown(s, b.rim[i][l], t, one); shown(s, b.pit[i][l], t, one); shown(s, b.core[i][l], t, one); shown(s, b.glow[i][l], t, !one); }
            shown(s, b.hands[i], t, what == Print::Hands);
            shown(s, b.ribs[i], t, what == Print::Ribs);
            shown(s, b.zinc[i], t, what == Print::Plates);
            shown(s, b.bars[i], t, matches!(what, Print::Hands | Print::Ribs));
            let Print::One { page, arms, legs, head } = what else { for q in b.plug[i].into_iter().chain([b.face[i]]) { shown(s, q, t, false); } continue };
            shown(s, b.face[i], t, head && page == i);
            // (looking into the page at +x their left is where it opens, looking into the other their right)
            let theirs = |out: bool| (out != (page == 0)) as usize;
            for (q, out) in [(0usize, false), (1, true)] {
                let w = theirs(out);
                shown(s, b.plug[i][q], t, arms[w] != 0);
                shown(s, b.plug[i][2 + q], t, arms[w] != 1);
                shown(s, b.plug[i][4 + q], t, !legs[w]);
            }
            shown(s, b.plug[i][6], t, !head);
        }
    }
    /// The hollows glow so from then on, and light the place.
    fn heats(&self, s: &mut Score, t: f32, secs: f32, to: f32) {
        for q in self.b.pit.iter().chain(&self.b.glow).flatten() { s.go(*q, Dof::Heat, t, secs, to, Ease::Line); }
        for q in self.b.core.iter().flatten() { s.go(*q, Dof::Heat, t, secs, if to > 0.02 { to + 0.16 } else { 0.0 }, Ease::Line); }
        s.lamp(PAGES, t, secs, to * 1.2);
    }
    /// Both pages, or only their upper leaves, go so far, 0 open .. 1 shut; the one a little after the other. Its hands go along. Says when both are there.
    fn swings(&mut self, s: &mut Score, leaves: &[usize], t: f32, secs: f32, to: f32, lag: f32, e: Ease) -> f32 {
        let mut end = t;
        for i in 0..2 {
            let t0 = t + if i == self.first { 0.0 } else { lag };
            for l in leaves { s.go(self.b.leaf[i][*l], Dof::RY, t0, secs, SIDE[i] * SHUT * to, e); }
            let roll = covers(self.rig, i, to);
            let h = Hand { t: t0, ..self.h[i] };
            s.roll(&h, roll, secs, e);
            s.hum(t0, secs, "arm.on.mill.ram", Spot::on(self.b.leaf[i][1], [SIDE[i], 1.5, 0.4]), 0.55, 0.7);
            end = f32::max(end, t0 + secs);
        }
        for h in &mut self.h { h.t = h.t.max(end); }
        end
    }
    /// A hand goes back to its page.
    fn holds(&mut self, s: &mut Score, i: usize, secs: f32, shut: f32) {
        let h = &mut self.h[i];
        let ((at, way), id) = (cover(SIDE[i]), self.b.leaf[i][1]);
        self.f[i].makes(s, h.t, secs, &LOOSE.map(|c| c.map(|v| v * 0.45)), Ease::Soft);
        s.point(h, Way::With(id, way.into()), secs);
        let roll = covers(self.rig, i, shut);
        s.roll(h, roll, secs, Ease::Soft);
        // (over the top of the page, and down behind it)
        s.over(h, Spot::on(id, at), secs, Ease::Soft, [SIDE[i] * 0.20, 0.75, 0.0]);
    }
    /// A hand goes somewhere in the room, points there along `way`, with its palm towards `face`.
    fn goes(&mut self, s: &mut Score, i: usize, at: Vec3, way: Vec3, face: Vec3, secs: f32, e: Ease, arc: P3) {
        let h = &mut self.h[i];
        let roll = palm(self.rig, h.arm, at, way, face);
        s.point(h, Way::Dir(way.normalize_or(Vec3::NEG_Y)), secs * 0.8);
        s.roll(h, roll, secs * 0.8, Ease::Soft);
        s.over(h, Spot::At(at), secs, e, arc);
    }
    /// The clasps shut, or are thrown back, one after the other. Says when.
    fn clasps(&self, s: &mut Score, t: f32, shut: bool, which: &[usize]) -> f32 {
        let mut order = which.to_vec();
        s.dice.shuffle(&mut order);
        let mut t = t;
        for i in order {
            let e = s.go(self.b.clasp[i], Dof::RY, t, 0.30, if shut { 112.0 } else { 0.0 }, if shut { Ease::Hit } else { Ease::Snap });
            s.sound(if shut { e } else { t }, if shut { "arm.mill.latch" } else { "arm.mill.unlatch" }, Spot::On(self.b.clasp[i], Vec3::ZERO), 0.8, 0.85);
            t += s.dice.range(0.22, 0.48);
        }
        t + 0.1
    }
    /// The bars go down over the sand and leave it smooth: whoever was in there is not there any more. Says when.
    fn wipes(&self, s: &mut Score, t: f32, secs: f32) -> f32 {
        let b = &self.b;
        let far = TOP + 0.045 - FOOT - 0.12;
        let when = |y: f32| t + secs * ((TOP + 0.045 - y) / far).clamp(0.0, 1.0);
        for i in 0..2 {
            s.go(b.rule[i], Dof::Y, t, secs, -far, Ease::Line);
            for (l, y) in [(1usize, [TOP - 0.10, SPLIT + 0.024]), (0, [SPLIT - 0.024, FOOT + 0.10])] { s.go(b.fresh[i][l], Dof::Long, when(y[0]), when(y[1]) - when(y[0]), 0.0, Ease::Line); }
            let on = Spot::on(b.rule[i], [0.0, -0.08, -0.04]);
            s.fx(t + 0.1, secs - 0.2, Fx::Dust, on, [0.0, -0.7, -0.7], 0.9);
            s.hum(t, secs, "arm.on.mill.stir", on, 0.5, 0.8);
            s.go(b.rule[i], Dof::Y, t + secs + 0.35, 1.0, 0.0, Ease::Soft);
        }
        self.heats(s, t, secs + 0.4, 0.0);
        t + secs
    }
    /// The sand is as it was found when it was opened, not smooth any more.
    fn unsmooth(&self, s: &mut Score, t: f32, leaves: &[usize]) {
        for q in &self.b.fresh { for l in leaves { s.go(q[*l], Dof::Long, t, 0.01, -1.0, Ease::Line); } }
    }
    /// So many blows on the sand. Says when they are over.
    fn rams(&self, s: &mut Score, t: f32, blows: usize, hard: f32, more: &mut dyn FnMut(&mut Score, usize, f32)) -> f32 {
        // (across, round, in pairs, or three and a rest: whoever does it always does it in the same way, and it is another every time)
        let how = s.dice.below(4);
        let order: [usize; 4] = [[0, 3, 1, 2], [0, 1, 3, 2], [0, 2, 1, 3], [2, 0, 3, 1]][s.dice.below(4)];
        let mut t = t;
        for i in 0..blows {
            let r = order[i % 4];
            let both = how == 2;
            for (k, r) in [r, 3 - r].into_iter().enumerate() {
                if k == 1 && !both { continue; }
                let at = Spot::on(self.b.ram[r], [0.0, -0.80, 0.0]);
                let q = s.go(self.b.ram[r], Dof::Y, t + 0.02 * k as f32, 0.15, -0.235, Ease::In);
                s.go(self.b.ram[r], Dof::Y, q + 0.03, 0.32, 0.0, Ease::Soft);
                if k == 0 { s.sound(q, "arm.mill.ram4", at, 0.6 + 0.3 * hard, s.dice.clone().range(0.9, 1.08)); s.cue(q, What::Jolt(0.10 + 0.12 * hard)); }
                s.fx(q, 0.18, Fx::Dust, at, [0.0, 0.8, -0.5], 0.8);
            }
            more(s, i, t + 0.15);
            t += BEAT * if how == 3 && i % 4 == 3 { 1.0 } else { 0.5 };
        }
        t
    }
    /// Iron runs in from above; where the pages meet one sees how high it stands. Says when it is full.
    fn pours(&self, s: &mut Score, t: f32, secs: f32, from: usize, heat: f32) -> f32 {
        let b = &self.b;
        s.heeds(b.brow, t - 0.8, 0.8, Some(Spot::at([0.0, 3.0, MIDST])), 5.0, -9.0);
        s.lamp(COWL, t - 0.4, 0.5, 1.7);
        s.go(b.stream, Dof::Size, t, 0.16, 0.0, Ease::In);
        s.go(b.stream, Dof::Y, t + secs - 0.14, 0.16, -0.34, Ease::Drop);
        s.go(b.stream, Dof::Size, t + secs, 0.03, -1.0, Ease::Line);
        s.go(b.stream, Dof::Y, t + secs + 0.05, 0.02, 0.0, Ease::Line);
        s.fx(t + 0.05, secs - 0.1, Fx::Pour, Spot::at([0.0, 3.40, MIDST]), [0.0, -1.0, 0.0], 0.55);
        s.fx(t + 0.1, secs, Fx::Embers, Spot::at([0.0, 3.08, MIDST]), [0.0, 1.0, -0.3], 1.2);
        s.hum_to(t, secs, "arm.on.mill.pour", Spot::at([0.0, 3.1, MIDST]), [0.7, 0.8], [0.85, 1.25]);
        s.sound(t, "arm.mill.pour_start", Spot::at([0.0, 3.3, MIDST]), 0.8, 1.0);
        // it rises; the air it drives out burns along the edge
        let n = 7 - from;
        for i in from..7 {
            let q = t + secs * (0.15 + 0.85 * (i - from) as f32 / n as f32);
            s.go(b.seam[i], Dof::Heat, q, 0.5, heat, Ease::Out);
            s.fx(q, 1.1, Fx::Fire, Spot::on(b.seam[i], [0.02, 0.0, 0.0]), [0.6, 0.8, 0.0], 0.35);
        }
        for z in [0.44, 1.12] { s.fx(t + secs * 0.45, secs * 0.8, Fx::Fire, Spot::at([0.0, 3.0, z]), [0.0, 1.0, 0.0], 0.55); }
        // too much of it: a tongue comes over the rim
        if s.dice.chance(0.45) { s.fx(t + secs - 0.3, 0.8, Fx::Slag, Spot::at([0.0, 3.0, -0.10]), [0.0, 0.2, -1.0], 0.9); s.sound(t + secs - 0.3, "arm.mill.spit", Spot::at([0.0, 3.0, -0.1]), 0.6, 1.1); }
        s.lamp(COWL, t + secs, 1.2, 0.75);
        t + secs
    }
    /// It cools: the line goes out from below. Says when.
    fn cools(&self, s: &mut Score, t: f32, secs: f32, from: usize) -> f32 {
        for i in from..7 { let q = t + secs * 0.7 * (i - from) as f32 / (7 - from) as f32; s.go(self.b.seam[i], Dof::Heat, q, secs * 0.4, 0.0, Ease::Line); }
        for i in 0..s.dice.int(3, 5) { let q = t + secs * (i as f32 + s.dice.range(0.0, 0.9)) / 5.0; s.sound(q, "arm.mill.tick", Spot::at([0.0, s.dice.clone().range(0.8, 2.6), -0.1]), 0.35, s.dice.clone().range(0.8, 1.4)); }
        t + secs
    }
    /// The carriage goes to a place on the floor.
    fn rolls(&self, s: &mut Score, t: f32, secs: f32, to: [f32; 2], e: Ease) -> f32 {
        let at = Spot::On(self.b.cart, Vec3::ZERO);
        s.hum(t, secs, "arm.on.mill.rollers", at, 0.45, 0.9);
        s.go(self.b.cart, Dof::X, t, secs, to[0], e);
        s.go(self.b.cart, Dof::Z, t, secs, to[1] - MIDST, e)
    }
    fn lifts(&self, s: &mut Score, t: f32, secs: f32, high: f32) -> f32 {
        s.hum(t, secs, "arm.on.mill.lift", Spot::On(self.b.lift, Vec3::ZERO), 0.4, 1.0);
        s.go(self.b.lift, Dof::Y, t, secs, high - PLATE, Ease::Oil)
    }
    fn turns(&self, s: &mut Score, t: f32, secs: f32, deg: f32, e: Ease) -> f32 {
        s.go(self.b.stage, Dof::RY, t, secs, deg, e)
    }
    fn k(&self) -> f32 { self.tall / 1.65 }
    /// How high the plate has to be: under the feet of whoever hangs at the dock; and for their head to be where all heads are.
    fn at_dock(&self) -> f32 { dock::HUNG[1] - (self.k() - 1.0) * 0.26 - 0.772 * self.k() }
    fn in_book(&self) -> f32 { EYES - 1.45 * self.k() }
    /// A place on the plate, for whoever stands on it, in shares of their own size.
    fn on(&self, p: P3) -> Spot { Spot::on(self.b.stage, p.map(|v| v * self.k())) }
}

/// How somebody is stood: where their wrists are, in shares of their own size, from the plate, as they look; and how each arm is to be seen in the sand (`Print::One`).
#[derive(Clone, Copy)]
struct Stance { l: P3, r: P3, seen: [u8; 2] }
/// At their sides; greeting; folded; a lamp held up; a hand on the heart; both before the face; reaching out, as they were when it shut.
const STANCES: [Stance; 7] = [
    Stance { l: [-0.330, 0.775, -0.04], r: [0.330, 0.775, -0.04], seen: [0, 0] },
    Stance { l: [-0.325, 0.780, -0.05], r: [0.435, 1.500, -0.07], seen: [0, 1] },
    Stance { l: [-0.045, 0.985, -0.250], r: [0.055, 1.030, -0.262], seen: [2, 2] },
    Stance { l: [-0.420, 1.470, -0.120], r: [0.325, 0.780, -0.05], seen: [1, 0] },
    Stance { l: [-0.330, 0.775, -0.05], r: [-0.035, 1.090, -0.225], seen: [0, 2] },
    Stance { l: [-0.105, 1.385, -0.245], r: [0.105, 1.400, -0.245], seen: [2, 2] },
    Stance { l: [-0.165, 1.180, -0.395], r: [0.160, 1.090, -0.410], seen: [2, 2] },
];
const WRISTS: [J; 2] = [J::WristL, J::WristR];
const ANKLES: [J; 2] = [J::AnkleL, J::AnkleR];

impl Reader<'_> {
    /// The plate comes up under them, the wire goes round them from behind, and the frame lets go. Says when it has them. `sits`: they are set on the plinth instead, and hold on to it.
    fn given(&self, s: &mut Score, d: &dock::Dock, j: &Job, t: f32, sits: bool) -> f32 {
        let (b, k) = (&self.b, self.k());
        let high = if sits { dock::HUNG[1] - (k - 1.0) * 0.26 - 0.85 } else { self.at_dock() };
        let up = self.lifts(s, t - 0.9, 1.0, high);
        if !sits {
            // (as tall as they are, and round them from behind)
            shown(s, b.wire, 0.1, true);
            s.go(b.wire, Dof::Long, 0.1, 0.01, k - 1.0, Ease::Line);
            for (q, late) in [(b.waist, 0.0), (b.nape, 0.35)] { s.go(q, Dof::Z, 0.1, 0.01, 0.34, Ease::Line); let e = s.go(q, Dof::Z, up + late, 0.35, 0.0, Ease::Hit); s.sound(e, "arm.mill.cuff", Spot::On(q, Vec3::ZERO), 0.6, 1.1); }
        }
        let on = if sits { self.b.stage } else { b.stage };
        let seat = if sits { Spot::on(on, [0.0, 0.85 + 0.02, -0.02]) } else { self.on([0.0, 0.772, 0.0]) };
        let t = s.seat(0, up + 0.25, 0.35, seat, Quat::IDENTITY, Ease::Soft);
        let mut order: Vec<J> = WRISTS.into_iter().chain(ANKLES).filter(|w| j.has & Part::of(*w).bit() != 0).collect();
        s.dice.shuffle(&mut order);
        let mut end = t;
        let was = |w: J| Spot::On(match w { J::WristL => d.cuffs[0], J::WristR => d.cuffs[1], J::AnkleL => d.loops[0], _ => d.loops[1] }, Vec3::ZERO);
        // (what is not there is held by nothing either)
        for w in WRISTS.into_iter().chain(ANKLES).filter(|w| !order.contains(w)) { s.pin(0, w, t - 0.1, 0.1, was(w), 0.0, Ease::Out); }
        for (i, w) in order.into_iter().enumerate() {
            let t0 = t + i as f32 * s.dice.range(0.12, 0.30);
            d.lets_go(s, w, t0);
            let was = was(w);
            s.pin(0, w, t0, 0.18, was, 0.0, Ease::Out);
            if ANKLES.contains(&w) { let at = if sits { self.dangles(w, 0.0) } else { self.on([if w == J::AnkleL { -0.106 } else { 0.106 }, 0.081, 0.0]) }; s.pin(0, w, t0 + 0.20, 0.30, at, if sits { 0.55 } else { 1.0 }, Ease::Soft); }
            if sits { if let Some(q) = [J::WristL, J::WristR].iter().position(|q| *q == w) { let x = [-0.235, 0.235][q] * k; s.pin(0, w, t0 + 0.25 + 0.3 * j.fight, 0.35, Spot::on(on, [x, 0.80, -0.09 * k]), 1.0, Ease::Snap); s.fist(0, q, t0 + 0.5, 0.2, Some(0.8)); } }
            end = f32::max(end, t0 + 0.45);
        }
        if sits { for (q, w) in [J::KneeL, J::KneeR].into_iter().zip(ANKLES) { if j.has & Part::of(w).bit() != 0 { s.pin(0, q, t - 0.1, 0.5, Spot::on(on, [if q == J::KneeL { -0.12 } else { 0.12 } * k, 0.87 - 0.20 * k, -0.02 - 0.32 * k]), 0.9, Ease::Soft); } } }
        d.lowers(s, end + 0.2, 1.4, 0.0);
        end + 0.3
    }
    /// Where an ankle is of whoever sits on the plinth: hanging, and kicked out so far.
    fn dangles(&self, w: J, kick: f32) -> Spot {
        let k = self.k();
        Spot::on(self.b.stage, [if w == J::AnkleL { -0.13 } else { 0.13 } * k, 0.87 - (0.47 - 0.16 * kick) * k, -0.02 - (0.30 + 0.20 * kick) * k])
    }
    /// Back into the frame they came in, and up. The carriage goes away from under them. Says when they hang in it.
    fn gives_back(&self, s: &mut Score, d: &dock::Dock, j: &Job, t: f32, sits: bool) -> f32 {
        let b = &self.b;
        let high = if sits { dock::HUNG[1] - (self.k() - 1.0) * 0.26 - 0.85 } else { self.at_dock() };
        let secs = s.dice.range(1.7, 2.3);
        self.lifts(s, t, 1.2, high);
        self.turns(s, t, secs * 0.8, 0.0, Ease::Soft);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Soft]);
        let q = self.rolls(s, t + 0.2, secs, [0.0, dock::DOCK[2]], e);
        d.lowers(s, t + 0.1, secs, dock::DROP);
        for (q2, late) in [(b.nape, 0.0), (b.waist, 0.2)] { if !sits { s.go(q2, Dof::Z, q + 0.5 + late, 0.3, 0.34, Ease::Snap); s.sound(q + 0.5 + late, "arm.mill.unclip", Spot::On(q2, Vec3::ZERO), 0.5, 1.1); } }
        for i in 0..2 { s.fist(0, i, q, 0.2, None); }
        if sits { for w in [J::KneeL, J::KneeR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, q, 0.4, at, 0.0, Ease::Out); } } }
        let t = d.takes_back(s, rig_of(self), j, q + 0.1, 0.5);
        self.lifts(s, t, 0.8, PLATE);
        t
    }
    /// The bag of powder is taken from its hook and patted over them, and hung up again. `f`: which way they look.
    fn dusts(&mut self, s: &mut Score, i: usize, f: f32, awake: bool) {
        let hook = Vec3::new(-0.42, 3.90, 0.30);
        let tool = self.rig.arms[self.h[i].arm].tool;
        let q = SIDE[i];
        self.f[i].makes(s, self.h[i].t, 0.4, &CUP, Ease::Soft);
        let secs = self.m.secsish(0.9);
        self.goes(s, i, hook + Vec3::new(0.0, 0.02, -0.06), Vec3::NEG_Y, Vec3::new(-q, 0.0, 0.2), secs, Ease::Soft, [0.0, 0.2, -0.2]);
        let t = self.h[i].t;
        s.rides(self.rig, self.b.bag, t, 0.16, Spot::on(tool, [0.0, -0.44, 0.10]), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        self.h[i].t += 0.16;
        let pats = s.dice.int(2, 4);
        // (from before them, and once on the crown, and once lower)
        let secs = self.m.secsish(0.9);
        self.goes(s, i, Vec3::new(f * 0.46, EYES + 0.36, MIDST), Vec3::NEG_Y, Vec3::new(-f, 0.0, 0.0), secs, Ease::Soft, [f * 0.25, 0.0, -0.1]);
        for n in 0..pats {
            let low = if n + 1 == pats { -0.36 } else { s.dice.range(-0.05, 0.08) };
            let h = &mut self.h[i];
            s.to(h, Spot::At(Vec3::new(f * 0.30, EYES + 0.36 + low, MIDST + s.dice.clone().range(-0.05, 0.05))), self.m.secsish(0.26), Ease::Hit);
            let at = Spot::limb(if n + 1 == pats { J::Chest } else { J::Face }, [0.0, 0.0, -0.03]);
            s.fx(h.t, 0.35, Fx::Dust, at, [0.0, 0.2, -1.0], 1.6);
            s.sound(h.t, "arm.mill.felt", at, 0.6, 1.0 + 0.05 * n as f32);
            if awake && n + 1 < pats { for e in 0..2 { s.lid(0, e, h.t - 0.02, 0.05, Some(0.05)); s.lid(0, e, h.t + 0.26, 0.2, Some(1.0)); s.lid(0, e, h.t + 0.5, 0.1, None); } }
            s.to(h, Spot::At(Vec3::new(f * 0.46, EYES + 0.36 + low, MIDST)), self.m.secsish(0.30), Ease::Out);
        }
        self.f[i].makes(s, self.h[i].t + 0.5, 0.4, &LOOSE, Ease::Soft);
        let secs = self.m.secsish(0.9);
        self.goes(s, i, hook + Vec3::new(0.0, 0.02, -0.06), Vec3::NEG_Y, Vec3::new(-q, 0.0, 0.2), secs, Ease::Soft, [0.0, 0.2, -0.2]);
        let t = self.h[i].t;
        s.returns(self.rig, self.b.bag, t, 0.2, Ease::Soft, [0.0; 3]);
        self.h[i].t += 0.1;
    }
    /// "Eyes shut, please." They do it by themselves; or a palm goes down over their face, as one does with those who cannot do it any more. Says when they are shut.
    fn shuts_eyes(&mut self, s: &mut Score, i: usize, f: f32, j: &Job) -> f32 {
        let t = self.h[i].t;
        s.say(t, Staff, "eyes");
        if s.dice.chance(0.65) { s.say(t + 1.1, Victim, "eyes"); }
        if j.cruel < 0.30 {
            // whoever can wait gets it for nothing
            let q = t + 1.0 + s.dice.range(0.3, 1.2) + j.fight;
            s.lid(0, 0, q, 0.5, Some(0.0));
            let late = s.dice.range(0.05, 0.4);
            s.lid(0, 1, q + late, 0.4, Some(0.0));
            self.h[i].t = q + 0.9;
            return q + 0.9;
        }
        let goes = if j.cruel > 0.65 { 2 } else { 1 };
        let mut end = t;
        for n in 0..goes + (j.fight > 0.65) as i32 {
            self.f[i].makes(s, self.h[i].t, 0.4, &FLAT, Ease::Soft);
            let x = f * (0.170 * self.k() + 0.085);
            let secs = self.m.secsish(1.0);
            self.goes(s, i, Vec3::new(x + f * 0.14, EYES + 0.22, MIDST), Vec3::NEG_Y, Vec3::new(-f, 0.0, 0.0), secs, Ease::Stalk, [f * 0.2, 0.0, -0.1]);
            // (it waits there until it has been seen)
            let w = self.m.secsish(0.3 + 0.8 * j.cruel);
            s.wait(&mut self.h[i], w);
            s.cue(self.h[i].t - 0.2, What::Dread(0.25));
            s.to(&mut self.h[i], Spot::At(Vec3::new(x, EYES + 0.16, MIDST)), 0.3, Ease::Soft);
            let q = self.h[i].t;
            let secs = self.m.secsish(0.85);
            s.to(&mut self.h[i], Spot::At(Vec3::new(x, EYES - 0.30, MIDST)), secs, Ease::Soft);
            for e in 0..2 { if goes == 1 || n >= 1 || e == 0 { s.lid(0, e, q + secs * 0.25, secs * 0.35, Some(0.0)); } }
            end = q + secs;
            if n == 0 && j.fight > 0.65 {
                // and they are open again
                for e in 0..2 { s.lid(0, e, end + 0.25, 0.12, Some(1.15)); }
                let w = 0.5 + 0.6 * j.cruel;
                s.wait(&mut self.h[i], w);
            }
        }
        for e in 0..2 { s.lid(0, e, end + 0.05, 0.05, Some(0.0)); }
        end
    }
    /// A hand has them by the wrist and puts it where it is to be.
    fn sets(&mut self, s: &mut Score, i: usize, w: J, to: Spot, f: f32) {
        let at = Spot::limb(w, [0.0; 3]);
        self.f[i].makes(s, self.h[i].t, 0.35, &CLAW, Ease::Soft);
        let near = Vec3::new(f * 0.12 + SIDE[i] * 0.16, 1.62, MIDST);
        let secs = self.m.secsish(0.8);
        self.goes(s, i, near, Vec3::new(-SIDE[i] * 0.35, -0.93, 0.10), Vec3::new(-SIDE[i], 0.0, 0.0), secs, Ease::Soft, [0.0, 0.1, -0.2]);
        let h = &mut self.h[i];
        s.to(h, at, self.m.secsish(0.35), Ease::Oil);
        self.f[i].makes(s, h.t - 0.1, 0.3, &FIST.map(|c| c.map(|v| v * 0.62)), Ease::Hit);
        s.sound(h.t + 0.1, "arm.mill.finger", at, 0.5, 0.9);
        h.t += 0.15;
        let secs = self.m.secsish(s.dice.range(0.7, 1.2));
        s.pin(0, w, h.t, secs, to, 1.0, Ease::Soft);
        s.to(h, to, secs, Ease::Soft);
        s.wait(h, self.m.secsish(0.25));
        self.f[i].makes(s, h.t, 0.3, &LOOSE, Ease::Soft);
        s.wait(h, 0.2);
    }
    /// How they are stood; whoever may choose stands as they like.
    fn stance(&mut self, s: &mut Score, j: &Job, t: f32, f: f32) -> (Stance, f32) {
        let own = j.cruel < 0.30;
        let which = if j.fight > 0.72 && j.awake { 6 } else if own { *s.dice.pick(&[0, 2, 5, 4, 1]) } else { *s.dice.pick(&[1, 3, 0, 4, 1, 3]) };
        let st = STANCES[which];
        s.say(t, Staff, "place");
        let mut end = t;
        let mut order = [0usize, 1];
        s.dice.shuffle(&mut order);
        for (n, a) in order.into_iter().enumerate() {
            if j.has & Part::of(WRISTS[a]).bit() == 0 { continue; }
            let to = self.on([st.l, st.r][a]);
            if own || which == 6 {
                let t0 = t + 0.7 + n as f32 * s.dice.range(0.2, 0.9) + if which == 6 { 1.4 } else { 0.0 };
                end = f32::max(end, s.pin(0, WRISTS[a], t0, s.dice.clone().range(0.5, 1.1), to, 1.0, if which == 6 { Ease::Snap } else { Ease::Soft }));
            } else {
                let i = n;
                self.h[i].t = self.h[i].t.max(t + 0.3 + 0.4 * n as f32);
                self.sets(s, i, WRISTS[a], to, f);
                end = f32::max(end, self.h[i].t);
            }
        }
        (st, end)
    }
    /// The hands go to the covers.
    fn both_hold(&mut self, s: &mut Score, shut: f32) -> f32 {
        for i in 0..2 { let secs = self.m.secsish(1.0); self.holds(s, i, secs, shut); }
        let t = self.h[0].t.max(self.h[1].t);
        for h in &mut self.h { h.t = t; }
        t
    }
    /// What is behind a page falls out of it when it is opened, and lies there.
    fn sheds(&self, s: &mut Score, t: f32, much: f32) {
        for i in 0..2 {
            let on = Spot::on(self.b.leaf[i][0], [SIDE[i] * C, 0.95, -0.05]);
            s.fx(t, 1.6, Fx::Dust, on, [0.0, -0.6, -0.8], much);
            s.fx(t + 0.1, 1.0, Fx::Shards, Spot::on(self.b.leaf[i][1], [SIDE[i] * C, 1.9, -0.04]), [0.0, -0.5, -1.0], much * 0.9);
        }
        s.sound(t, "arm.mill.crack", Spot::at([0.0, 1.6, MIDST]), 0.8, 0.8);
    }
}
fn rig_of<'a>(r: &Reader<'a>) -> &'a Rig { r.rig }

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    match j.option { 0 => likeness(rig, j), 1 => bust(rig, j), 2 => iron(rig, j), _ => zincs(rig, j) }
}

/// Somebody, once more, in iron.
fn likeness(rig: &Rig, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let mut r = Reader::new(&mut s, rig, j);
    let (cruel, k) = (j.cruel, r.k());
    let awake = j.awake && j.has & Part::Head.bit() != 0;
    let sees = |s: &mut Score, t: f32, at: Option<Spot>| if awake { s.sees(0, t, at) };
    // ---- they are brought; the book is opened for them, and the carriage comes to meet them
    let t = d.comes(&mut s, rig, j);
    s.heeds(r.b.brow, 0.6, 1.4, Some(Spot::limb(J::Neck, [0.0, 0.24, 0.0])), 26.0, -9.0);
    let e = *s.dice.pick(&[Ease::Soft, Ease::Oil]);
    let (secs, lag) = (s.dice.range(1.4, 2.2), s.dice.range(0.0, 0.6));
    r.swings(&mut s, &[0, 1], 0.5, secs, 0.0, lag, e);
    let page = s.dice.below(2);
    let f = SIDE[page];
    // (from the gate on one sees nothing else)
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    let hollow = |i: usize| Spot::on(r.b.leaf[i][1], [SIDE[i] * C, EYES, 0.12]);
    let (own, other) = (hollow(page), hollow(1 - page));
    sees(&mut s, 0.0, Some(other));
    let q = r.rolls(&mut s, t - 1.5, 1.9, [0.0, dock::DOCK[2]], Ease::Oil);
    let t = d.lowers(&mut s, t.max(q - 0.6) + 0.2, 2.2, dock::DROP);
    let t = r.given(&mut s, &d, j, t, false);
    // ---- turned towards a page, and in between them. In that page is whoever was here before
    let slow = r.m.secsish(1.0);
    let (a, b2) = if s.dice.chance(0.5) { (0.0, 0.7 * slow) } else { (0.6 * slow, 0.0) };
    r.turns(&mut s, t + a, 1.3 * slow, -ASIDE * f, Ease::Soft);
    let t1 = r.rolls(&mut s, t + b2, 2.0 * slow, [0.0, MIDST], Ease::Oil).max(t + a + 1.3 * slow);
    r.lifts(&mut s, t + 0.2, 1.4, r.in_book());
    sees(&mut s, t + 0.6, Some(own));
    s.cue(t1 - 0.3, What::Dread(0.5));
    if awake { s.say(t1, Victim, "hollow"); }
    let t = t1 + 0.9 + 1.8 * cruel;
    // ---- smooth. They look at whoever stands there: it is what one does
    let secs = s.dice.range(2.0, 2.8);
    sees(&mut s, t + 0.9, Some(you));
    let t = r.wipes(&mut s, t, secs);
    // ---- how one stands from now on; powder; eyes: in this order or in another
    let first = s.dice.chance(0.5);
    if first { r.h[1 - page].t = t - 0.8; r.dusts(&mut s, 1 - page, f, awake); let t = r.h[1 - page].t - 0.6; r.h[page].t = r.h[page].t.max(t); }
    let t0 = t.max(if first { r.h[1 - page].t - 1.0 } else { 0.0 });
    let (st, t) = r.stance(&mut s, j, t0, f);
    for h in &mut r.h { h.t = h.t.max(t - 0.2); }
    sees(&mut s, t0 + 0.4, Some(Spot::On(rig.arms[r.h[page].arm].tool, Vec3::NEG_Y * 0.4)));
    sees(&mut s, t0 + 0.4 + (t - t0) * 0.5, Some(you));
    if !first { r.dusts(&mut s, 1 - page, f, awake); }
    let mut t = t.max(r.h[1 - page].t - 0.8);
    if awake {
        r.h[page].t = r.h[page].t.max(t);
        t = r.shuts_eyes(&mut s, page, f, j);
        if let (true, Some(e)) = (cruel > 0.6, r.you) { let q = r.h[page].t; let mut h = r.h[page]; s.turns_to_you(&mut [&mut h], e); r.h[page].t = h.t.max(q); }
    }
    for h in &mut r.h { h.t = h.t.max(t); }
    // ---- the book is shut
    let t = r.both_hold(&mut s, 0.0);
    r.turns(&mut s, t, 1.2, -90.0 * f, Ease::Soft);
    let t = shuts(&mut s, &mut r, &[0, 1], t, cruel);
    let shut = t;
    let legs = [j.has & Part::LegL.bit() != 0, j.has & Part::LegR.bit() != 0];
    let arms = [if j.has & Part::ArmL.bit() != 0 { st.seen[0] } else { 2 }, if j.has & Part::ArmR.bit() != 0 { st.seen[1] } else { 2 }];
    r.prints(&mut s, shut + 0.2, Print::One { page, arms, legs, head: j.has & Part::Head.bit() != 0 });
    r.unsmooth(&mut s, shut + 0.3, &[0, 1]);
    s.fight(0, shut, 0.3, 0.12);
    let t = r.clasps(&mut s, t + 0.1, true, &[0, 1, 2]);
    // ---- sixteen
    let inside = Spot::at([0.0, 1.7, MIDST]);
    let t = beat(t + 0.4);
    s.say(t - 0.3, Staff, "ram");
    let half = *s.dice.pick(&[8usize, 8, 6, 10, 12]);
    let t = r.rams(&mut s, t, half, 0.4 + 0.5 * cruel, &mut |s, i, t| if i % 3 == 0 { s.cue(t, What::Hurt(0.04 + 0.05 * cruel)); });
    // (it stops, and listens; and whoever is in there thinks that it is over)
    let wait = 0.8 + cruel * s.dice.range(1.4, 3.4);
    if awake {
        s.say(t + 0.2, Victim, "inside");
        for i in 0..(1.0 + j.fight * 4.0) as i32 { s.sound(t + 0.5 + 0.28 * i as f32, "arm.mill.knock", inside, 0.30, 1.35); }
    }
    s.heeds(r.b.brow, t, 0.7, Some(Spot::at([0.0, 2.2, -0.2])), 26.0, -16.0);
    let t = beat(t + wait);
    let t = r.rams(&mut s, t, 16 - half, 0.5 + 0.5 * cruel, &mut |s, i, t| if i % 3 == 0 { s.cue(t, What::Hurt(0.05 + 0.06 * cruel)); });
    // ---- opened; they are what they were, only grey
    let t = t + 0.4 + cruel * s.dice.range(0.3, 1.8);
    let t = r.clasps(&mut s, t, false, &[0, 1, 2]);
    r.swings(&mut s, &[0, 1], t, 0.35, 0.90, 0.0, Ease::Hit);
    r.sheds(&mut s, t + 0.2, 1.0);
    let secs = s.dice.range(1.5, 2.2);
    let t1 = r.swings(&mut s, &[0, 1], t + 0.55, secs, 0.0, 0.25, Ease::Soft);
    s.lamp(PAGES, t + 0.6, 1.0, 0.16);
    s.fight(0, t + 1.0, 1.0, 0.15 + 0.3 * j.fight);
    s.fx(t + 0.8, 3.0, Fx::Dust, Spot::limb(J::Head, [0.0, 0.1, 0.0]), [0.0, -0.6, 0.0], 0.9);
    let t = t1 - 0.4;
    if awake {
        let a = s.dice.below(2);
        s.lid(0, a, t + 0.2, 0.5, Some(0.6)); s.lid(0, a, t + 0.8, 0.3, Some(1.0));
        let late = s.dice.range(0.4, 1.0);
        s.lid(0, 1 - a, t + 0.2 + late, 0.5, Some(1.0));
        for e in 0..2 { s.lid(0, e, t + 2.4, 0.1, None); }
        sees(&mut s, t, Some(own));
        sees(&mut s, t + 2.3, Some(you));
        s.say(t + 1.5, Victim, "out");
    }
    s.deed(t + 0.8, Deed::Serve(0));
    let t = t + 1.6 + cruel;
    // ---- hung up again. Whoever is asked nicely may look where they like
    let t = r.gives_back(&mut s, &d, j, t, false);
    for w in WRISTS { let _ = w; }
    // (turned to where it is going to stand, with the book in the corner of their eye; whoever is spared that hangs with their back to it, and sees the light on the floor)
    let made = cruel >= 0.30;
    if made { s.go(d.frame, Dof::RY, t + 0.1, 1.3, FACES, Ease::Soft); }
    let corner = Spot::at([-1.5, 1.95, 0.10]);
    sees(&mut s, t + 0.3, if made { Some(corner) } else { None });
    let hung = t;
    r.rolls(&mut s, t + 0.2, 1.8, [0.0, MIDST], Ease::Soft);
    r.turns(&mut s, t + 0.2, 1.4, -90.0 * f, Ease::Soft);
    r.lifts(&mut s, t + 1.0, 1.0, r.in_book());
    s.go(r.b.waist, Dof::Z, t + 1.2, 0.3, 0.0, Ease::Soft);
    s.go(r.b.nape, Dof::Z, t + 1.2, 0.3, 0.0, Ease::Soft);
    // ---- meanwhile a finger goes over the mouth of it. And once more
    let h = page;
    r.h[h].t = r.h[h].t.max(t - 0.6);
    let mouth = |x: f32, z: f32| on_page(f, 0.0, [f * (C + x), EYES - 0.146, z]);
    let way = turned(f, 0.0, [0.10 * f, -0.30, 0.95]);
    r.f[h].makes(&mut s, r.h[h].t, 0.5, &POINT, Ease::Soft);
    // (the finger is so much longer than the fist)
    let tip = |p: Vec3| p - way.normalize() * 0.235;
    let secs = r.m.secsish(1.1);
    r.goes(&mut s, h, tip(mouth(0.06, -0.10)), way, Vec3::NEG_Y, secs, Ease::Soft, [0.0, 0.1, -0.35]);
    let back = s.dice.int(1, 2) + (cruel * 2.0) as i32;
    for i in 0..back {
        s.to(&mut r.h[h], Spot::At(tip(mouth(0.05, 0.05))), 0.22, Ease::Soft);
        s.to(&mut r.h[h], Spot::At(tip(mouth(-0.05, 0.05))), r.m.secsish(0.5), Ease::Soft);
        s.fx(r.h[h].t - 0.2, 0.2, Fx::Dust, Spot::At(mouth(0.0, -0.02)), [0.0, -0.6, -0.4], 0.5);
        s.sound(r.h[h].t - 0.3, "arm.mill.wipe", Spot::At(mouth(0.0, 0.0)), 0.3, 1.3);
        s.to(&mut r.h[h], Spot::At(tip(mouth(0.03, -0.10))), 0.25, Ease::Out);
        if i + 1 < back { let w = r.m.secsish(0.3 + 0.6 * cruel); s.wait(&mut r.h[h], w); }
    }
    if s.dice.chance(0.35) {
        // a cheek of it falls. It will have a scar, and she will not
        let q = r.h[h].t + 0.2;
        s.fx(q, 0.4, Fx::Shards, Spot::At(on_page(f, 0.0, [f * (C + 0.10), EYES - 0.06, 0.0])), [0.0, -0.8, -0.6], 0.9);
        s.sound(q, "arm.mill.crack", Spot::At(mouth(0.0, 0.0)), 0.4, 1.5);
        s.wait(&mut r.h[h], 0.7);
    }
    // ---- and it is shut on nobody
    let t = r.both_hold(&mut s, 0.0).max(t + 2.2);
    for h in &mut r.h { h.t = t; }
    let secs = s.dice.range(1.3, 2.0);
    let t = r.swings(&mut s, &[0, 1], t, secs, 1.0, 0.12, Ease::Hit);
    s.sound(t, "arm.mill.press_home", Spot::at([0.0, 1.7, 0.2]), 0.9, 0.9);
    s.cue(t, What::Jolt(0.4));
    let t = r.clasps(&mut s, t + 0.1, true, &[0, 1, 2]);
    let secs = s.dice.range(3.4, 4.8);
    sees(&mut s, (hung + 3.0).min(t), Some(you));
    if made { sees(&mut s, t + 1.2, Some(corner)); }
    let t = r.pours(&mut s, t + 1.0, secs, 0, 0.92);
    sees(&mut s, t + 1.6, Some(you));
    r.heats(&mut s, t - 1.0, 0.8, 0.92);
    s.lamp(PAGES, t - 0.9, 0.1, 0.0);
    // ---- there stands somebody in it now who is nobody
    s.casting(1, j.has);
    s.seat(1, 0.0, 0.0, r.on([0.0, 0.772, 0.0]), Quat::IDENTITY, Ease::Line);
    s.fight(1, 0.0, 0.0, 0.051);
    for (i, w) in WRISTS.into_iter().enumerate() { s.pin(1, w, 0.0, 0.0, r.on([st.l, st.r][i]), 1.0, Ease::Line); s.pin(1, ANKLES[i], 0.0, 0.0, r.on([[-0.106, 0.106][i], 0.081, 0.0]), 1.0, Ease::Line); }
    s.glows(1, t, 0.01, 0.90);
    shown(&mut s, r.b.feeder, t, true);
    s.go(r.b.feeder, Dof::Y, t, 0.01, 1.70 * (k - 1.0), Ease::Line);
    s.go(r.b.feeder, Dof::Heat, t, 0.01, 0.8, Ease::Line);
    // ---- it cools. Nobody does anything
    s.say(t + 0.8, Staff, "waits");
    s.heeds(r.b.brow, t + 0.5, 1.2, Some(Spot::limb(J::Neck, [0.0, 0.24, 0.0])), 30.0, -10.0);
    let long = s.dice.range(5.0, 8.0) + 2.0 * cruel;
    let i = 1 - page;
    r.h[i].t = t + 1.2;
    if cruel < 0.35 {
        // a palm is held up between them and the light
        r.f[i].makes(&mut s, t + 1.2, 0.6, &FLAT, Ease::Soft);
        r.goes(&mut s, i, Vec3::new(SIDE[i] * 0.10, 2.16, -0.36), Vec3::new(-SIDE[i] * 0.55, -0.80, -0.10), Vec3::NEG_Z, 1.4, Ease::Soft, [SIDE[i] * 0.3, 0.1, -0.2]);
        s.wait(&mut r.h[i], (long - 4.0).max(0.6));
    } else if s.dice.chance(0.7) {
        // the sand is wiped off their cheek; a lock of hair is laid straight, with two fingers, while one waits
        r.f[i].makes(&mut s, t + 1.2, 0.6, &LOOSE, Ease::Soft);
        r.goes(&mut s, i, Vec3::new(SIDE[i] * 0.34, 2.20, -0.74), Vec3::new(-SIDE[i] * 0.42, -0.90, -0.05), Vec3::new(-SIDE[i], 0.0, 0.0), 1.4, Ease::Stalk, [SIDE[i] * 0.3, 0.1, -0.2]);
        for q in 0..s.dice.int(2, 3) { s.to(&mut r.h[i], Spot::At(Vec3::new(SIDE[i] * 0.27, 2.10 - 0.10 * (q % 2) as f32, -0.76)), 0.5, Ease::Soft); }
        s.cue(r.h[i].t, What::Dread(0.2));
        s.to(&mut r.h[i], Spot::At(Vec3::new(SIDE[i] * 0.60, 2.30, -0.60)), 0.6, Ease::Soft);
    }
    let t = r.cools(&mut s, t + 0.4, long, 0);
    let q = r.both_hold(&mut s, 1.0);
    let t = t.max(q);
    // ---- it is opened
    let t = r.clasps(&mut s, t, false, &[0, 1, 2]);
    for h in &mut r.h { h.t = h.t.max(t); }
    r.swings(&mut s, &[0, 1], t, 0.35, 0.90, 0.0, Ease::Hit);
    r.sheds(&mut s, t + 0.2, 1.4);
    s.fx(t + 0.3, 2.0, Fx::Steam, Spot::at([0.0, 1.4, 0.0]), [0.0, 0.8, -0.8], 1.1);
    s.lamp(PAGES, t + 0.3, 0.5, 1.2);
    s.lamp(SHINE, t + 0.3, 0.6, 1.1);
    s.lamp(SHINE, t + 1.6, 4.0, 0.62);
    s.glows(1, t, 1.8, 0.56);
    let secs = s.dice.range(1.6, 2.4);
    let t = r.swings(&mut s, &[0, 1], t + 0.6, secs, 0.0, 0.2, Ease::Soft);
    r.heats(&mut s, t - 0.5, 7.0, 0.36);
    let she = Spot::Of(1, J::Head, Vec3::ZERO);
    sees(&mut s, t - 1.4, Some(if made { corner } else { you }));
    s.cue(t - 0.5, What::Dread(0.9));
    // ---- what it was fed by is broken off its crown
    let i = s.dice.below(2);
    r.f[i].makes(&mut s, r.h[i].t, 0.4, &CLAW, Ease::Soft);
    let crown = Vec3::new(0.0, r.in_book() + 1.80 * k, MIDST);
    let secs = r.m.secsish(0.9);
    r.goes(&mut s, i, crown + Vec3::Y * 0.10, Vec3::new(-SIDE[i] * 0.45, -0.88, 0.0), Vec3::new(-SIDE[i], 0.0, 0.0), secs, Ease::Soft, [0.0, 0.3, -0.2]);
    r.f[i].makes(&mut s, r.h[i].t, 0.25, &FIST.map(|c| c.map(|v| v * 0.7)), Ease::Hit);
    s.wait(&mut r.h[i], 0.3);
    let q = r.h[i].t;
    s.go(r.b.feeder, Dof::RZ, q, 0.12, -SIDE[i] * 24.0, Ease::Hit);
    s.sound(q + 0.08, "arm.mill.snap", she, 0.9, 0.8);
    s.fx(q + 0.08, 0.25, Fx::Slag, she.off([0.0, 0.25, 0.0]), [SIDE[i] * 0.6, 0.8, 0.0], 1.3);
    let tool = rig.arms[r.h[i].arm].tool;
    s.rides(rig, r.b.feeder, q + 0.12, 0.10, Spot::on(tool, [0.0, -0.44, 0.10]), Quat::from_rotation_z(0.5), Ease::Soft, [0.0; 3]);
    r.h[i].t = q + 0.2;
    s.to(&mut r.h[i], Spot::At(crown + Vec3::new(SIDE[i] * 0.45, 0.10, -0.15)), 0.5, Ease::Out);
    let heap = Vec3::new(SIDE[i] * 1.55, 0.45, 0.50);
    s.to(&mut r.h[i], Spot::At(Vec3::new(SIDE[i] * 1.30, 1.35, 0.40)), 0.7, Ease::Soft);
    r.f[i].makes(&mut s, r.h[i].t - 0.1, 0.2, &LOOSE, Ease::Out);
    let q = s.rides(rig, r.b.feeder, r.h[i].t, 0.40, Spot::At(heap), Quat::from_rotation_z(1.4), Ease::Drop, [0.0; 3]);
    s.sound(q, "arm.mill.drop", Spot::At(heap), 0.5, 1.3);
    s.go(r.b.feeder, Dof::Heat, q, 6.0, 0.0, Ease::Line);
    r.holds(&mut s, i, 1.1, 0.0);
    // ---- it is brought before them
    let t = t.max(q - 1.4);
    let e = *s.dice.pick(&[Ease::Soft, Ease::Oil]);
    s.go(r.b.waist, Dof::Z, t - 0.4, 0.3, 0.34, Ease::Snap);
    s.go(r.b.nape, Dof::Z, t - 0.4, 0.3, 0.34, Ease::Snap);
    r.lifts(&mut s, t, 1.4, PLATE + (0.65 - PLATE) * 0.5);
    let near = if cruel > 0.6 { -0.92 } else { STANDS[0] };
    s.go(r.b.cart, Dof::X, t + 0.2, 2.6, near, e);
    s.go(r.b.cart, Dof::Z, t, 2.4, STANDS[2] - MIDST, e);
    s.hum(t, 2.8, "arm.on.mill.rollers", Spot::On(r.b.cart, Vec3::ZERO), 0.5, 0.8);
    r.turns(&mut s, t + 0.6, 2.2, -90.0 * f + turn_to(-90.0 * f, -79.0), Ease::Soft);
    let t = t + 3.0;
    s.glows(1, t - 3.0, 5.0, 0.42);
    // ---- and there they are
    sees(&mut s, t - 1.6, Some(she));
    sees(&mut s, t + 2.6, Some(you));
    sees(&mut s, t + 3.6, Some(she));
    if awake { s.say(t + 0.4, Victim, "figure"); }
    s.shows(0, t - 0.5, 2.5, crate::body::Feeling::Fear, 0.5 + 0.4 * j.fight);
    s.say(t + 2.2 + cruel, Staff, "figure");
    // its name goes on the sole, where nobody will look
    let q = t + s.dice.range(1.4, 2.6);
    s.sound(q, "arm.mill.stamp", Spot::On(r.b.stage, Vec3::ZERO), 0.8, 1.1);
    s.fx(q, 0.15, Fx::Sparks, Spot::on(r.b.stage, [0.0, 0.02, -0.1]), [0.0, 0.3, -1.0], 0.8);
    if cruel > 0.6 {
        // somebody has not looked properly: two fingers under the chin
        let i = 0;
        r.h[i].t = r.h[i].t.max(t + 0.2);
        r.f[i].makes(&mut s, r.h[i].t, 0.4, &POINT, Ease::Soft);
        let chin = Vec3::new(-0.14, 1.93, -0.73);
        let way = Vec3::new(-0.80, 0.18, 0.20);
        r.goes(&mut s, i, chin - way.normalize() * 0.24 + Vec3::new(0.10, 0.0, -0.06), way, Vec3::Y, 1.2, Ease::Stalk, [0.5, 0.2, -0.2]);
        s.smile(0, r.h[i].t, 0.6, Some(-0.5));
        let w = r.m.secsish(1.0 + cruel);
        s.wait(&mut r.h[i], w);
        s.smile(0, r.h[i].t, 0.8, None);
        r.holds(&mut s, i, 1.3, 0.0);
    }
    let t = t + 3.2 + cruel * s.dice.range(1.0, 3.6);
    s.deed(t, Deed::Serve(1));
    // ---- up to the Store with it; and for a while they go the same way
    let q = r.rolls(&mut s, t + 0.2, 2.4, [LEAVES[0], LEAVES[2]], Ease::Oil);
    s.glows(1, t, 2.6, 0.30);
    s.lamp(SHINE, t + 0.6, 2.0, 0.0);
    s.glows(1, q, 0.01, -1.0);
    shown(&mut s, r.b.wire, q, false);
    r.lifts(&mut s, q, 0.6, PLATE);
    r.turns(&mut s, q + 0.2, 1.6, 0.0, Ease::Soft);
    let q = r.rolls(&mut s, q + 0.15, 2.6, [0.0, MIDST], Ease::Soft);
    r.heats(&mut s, t, 5.0, EMBERS);
    s.heeds(r.b.brow, t + 1.0, 1.5, None, 26.0, -9.0);
    let (a, b2) = (r.h[0].t, r.h[1].t);
    r.swings(&mut s, &[0, 1], t.max(a).max(b2) + 1.4, 1.8, HELD, 0.2, Ease::Soft);
    s.lamp(WORK, t, 0.5, 0.85);
    let end = d.goes(&mut s, t + 1.6);
    s.end(end.max(q + 0.1));
    s.done()
}
/// The shorter way round from one bearing to another.
fn turn_to(from: f32, to: f32) -> f32 { (to - from + 180.0).rem_euclid(360.0) - 180.0 }
fn beat(t: f32) -> f32 { (t / BEAT - 0.02).ceil() * BEAT }

/// The pages come together round somebody. Never twice in the same way. Says when it is shut.
fn shuts(s: &mut Score, r: &mut Reader, leaves: &[usize], t: f32, cruel: f32) -> f32 {
    s.cue(t + 0.5, What::Dread(0.7));
    let slow = r.m.secsish(1.0);
    let t = match s.dice.weighted(&[1.0, 0.8, 0.3 + 1.6 * cruel]) {
        // both, as one shuts a book
        0 => { let (secs, lag) = (s.dice.range(2.8, 3.8) * slow, s.dice.range(0.0, 0.5)); r.swings(s, leaves, t, secs, 1.0, lag, Ease::Oil) }
        // the one, and then the other
        1 => { let secs = s.dice.range(1.8, 2.4) * slow; r.swings(s, leaves, t, secs, 1.0, secs * 0.9, Ease::Soft) }
        // to a hand's breadth; and there it stays, for a while
        _ => {
            let secs = s.dice.range(2.0, 2.8) * slow;
            let q = r.swings(s, leaves, t, secs, 0.80, 0.2, Ease::Oil);
            let w = 0.8 + cruel * s.dice.range(0.8, 2.6);
            s.cue(q + w * 0.6, What::Dread(0.5));
            for h in &mut r.h { h.t = q + w; }
            r.swings(s, leaves, q + w, 0.9, 1.0, 0.06, Ease::In)
        }
    };
    s.sound(t, "arm.mill.press_home", Spot::at([0.0, 1.7, 0.3]), 0.8, 0.8);
    s.fx(t - 0.1, 0.5, Fx::Dust, Spot::at([0.0, 1.9, -0.12]), [0.0, 0.1, -1.0], 1.2);
    s.cue(t, What::Jolt(0.3));
    s.cue(t, What::Hurt(0.12));
    t
}

/// Somebody from the ribs up. They sit on the plinth it will stand on, and only the upper leaves shut: what hangs out below is still theirs, and says so.
fn bust(rig: &Rig, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let mut r = Reader::new(&mut s, rig, j);
    let (cruel, k) = (j.cruel, r.k());
    let head = j.has & Part::Head.bit() != 0;
    let awake = j.awake && head;
    let sees = |s: &mut Score, t: f32, at: Option<Spot>| if awake { s.sees(0, t, at) };
    // ---- the plinth is brought first: they see it before they see what it is for
    shown(&mut s, r.b.plinth, 0.02, true);
    let q = r.rolls(&mut s, 0.4, 2.0, [0.0, dock::DOCK[2]], Ease::Oil);
    let round = 360.0 * s.dice.sign();
    r.turns(&mut s, 0.6, 2.4, round, Ease::Soft);
    r.swings(&mut s, &[0, 1], 1.0, 1.6, 0.0, 0.2, Ease::Soft);
    let t = d.comes(&mut s, rig, j);
    sees(&mut s, 0.0, Some(Spot::on(r.b.stage, [0.0, 0.9, 0.0])));
    s.go(r.b.stage, Dof::RY, 3.2, 0.01, 0.0, Ease::Line);
    s.heeds(r.b.brow, 0.8, 1.4, Some(Spot::limb(J::Neck, [0.0, 0.24, 0.0])), 26.0, -9.0);
    let t = d.lowers(&mut s, t.max(q - 0.6).max(3.4) + 0.2, 2.2, dock::DROP);
    let t = r.given(&mut s, &d, j, t, true);
    s.say(t - 0.4, Staff, "bust");
    sees(&mut s, t - 2.2, None);
    // ---- measured: a hand on either side of the head, and then the hands are looked at
    if head {
        for i in 0..2 {
            r.h[i].t = t - 0.6 + i as f32 * s.dice.range(0.0, 0.3);
            r.f[i].makes(&mut s, r.h[i].t, 0.5, &FLAT, Ease::Soft);
            let q = SIDE[i];
            r.goes(&mut s, i, Vec3::new(q * 0.46, 2.06, -0.77), Vec3::new(-q * 0.10, -0.99, 0.02), Vec3::new(-q, 0.0, 0.0), 1.0, Ease::Soft, [q * 0.2, 0.0, -0.3]);
        }
        let mut a = r.h; let q = { let [x, y] = &mut a; s.meet(&mut [x, y]) }; r.h = a;
        for i in 0..2 {
            let q2 = SIDE[i];
            s.to(&mut r.h[i], Spot::At(Vec3::new(q2 * 0.265, 2.06, -0.77)), 0.35, Ease::Oil);
            s.wait(&mut r.h[i], 0.4 + 0.7 * cruel);
            s.to(&mut r.h[i], Spot::At(Vec3::new(q2 * 0.29, 2.50, -0.45)), 0.7, Ease::Soft);
            s.wait(&mut r.h[i], 0.5);
        }
        s.sound(q + 0.35, "arm.mill.felt", Spot::limb(J::Head, [0.0; 3]), 0.4, 0.9);
        if awake { for e in 0..2 { s.lid(0, e, q + 0.3, 0.1, Some(1.2)); s.lid(0, e, q + 1.4, 0.1, None); } }
    }
    let page = s.dice.below(2);
    let f = SIDE[page];
    // ---- turned, and drawn in between the pages
    let t0 = t + if head { 1.2 } else { 0.2 };
    r.turns(&mut s, t0, 1.4, -ASIDE * f, Ease::Soft);
    let t = r.rolls(&mut s, t0 + 0.4, 1.9, [0.0, MIDST], Ease::Oil);
    r.lifts(&mut s, t0 + 0.2, 1.4, EYES - 0.678 * k - 0.87);
    sees(&mut s, t0 + 0.5, Some(Spot::on(r.b.leaf[page][1], [f * C, EYES, 0.12])));
    let own = Spot::on(r.b.leaf[page][1], [f * C, EYES, 0.12]);
    if awake && s.dice.chance(0.6) { s.say(t, Victim, "hollow"); }
    let you = Spot::On(rig.bone("you"), Vec3::ZERO);
    sees(&mut s, t + 0.7, Some(you));
    let secs = s.dice.range(1.6, 2.2);
    let t = r.wipes(&mut s, t + 0.5 + cruel, secs);
    for h in &mut r.h { h.t = h.t.max(t - 0.6); }
    let mut t = t;
    if awake { t = r.shuts_eyes(&mut s, page, f, j); s.say(t + 0.2, Victim, "bust"); }
    for h in &mut r.h { h.t = h.t.max(t); }
    let t = r.both_hold(&mut s, 0.0);
    r.turns(&mut s, t, 1.2, -90.0 * f, Ease::Soft);
    let t = shuts(&mut s, &mut r, &[1], t, cruel);
    r.prints(&mut s, t + 0.2, Print::One { page, arms: [2, 2], legs: [false, false], head });
    r.unsmooth(&mut s, t + 0.3, &[1]);
    let t = r.clasps(&mut s, t + 0.1, true, &[1, 2]);
    // ---- nine blows, and what hangs out below answers each of them
    let t = beat(t + 0.3);
    s.say(t - 0.2, Staff, "ram");
    let legs: Vec<usize> = (0..2).filter(|i| j.has & Part::of(ANKLES[*i]).bit() != 0).collect();
    let me = &r;
    let mut kicks: Vec<(usize, f32, f32)> = vec![];
    for i in 0..9usize { for l in &legs { if s.dice.chance(0.45 + 0.5 * j.fight) { let v = s.dice.range(0.35, 1.0) * (0.35 + 0.65 * j.fight.max(0.3)); kicks.push((i, *l as f32, v)); } } }
    let t1 = me.rams(&mut s, t, 9, 0.6 + 0.4 * cruel, &mut |s, i, t| {
        s.cue(t, What::Hurt(0.05 + 0.05 * cruel));
        for (_, l, v) in kicks.iter().filter(|q| q.0 == i) { let w = ANKLES[*l as usize]; s.pin(0, w, t + 0.03, 0.10, me.dangles(w, *v), 0.8, Ease::Out); s.pin(0, w, t + 0.15, 0.22, me.dangles(w, 0.0), 0.55, Ease::Soft); }
    });
    if awake { s.say(t1 - 0.4, Victim, "inside"); }
    // (and once more, a good while after)
    let t = t1 + 0.6 + 1.6 * cruel;
    for l in &legs { let w = ANKLES[*l]; let q = t - 0.4 + 0.5 * *l as f32; s.pin(0, w, q, 0.5, r.dangles(w, 0.4), 0.7, Ease::Soft); s.pin(0, w, q + 0.6, 0.8, r.dangles(w, 0.0), 0.5, Ease::Soft); }
    let t = r.clasps(&mut s, t, false, &[1, 2]);
    r.swings(&mut s, &[1], t, 0.3, 0.90, 0.0, Ease::Hit);
    r.sheds(&mut s, t + 0.2, 0.8);
    let t = r.swings(&mut s, &[1], t + 0.5, 1.6, 0.0, 0.25, Ease::Soft);
    s.fx(t - 1.2, 2.6, Fx::Dust, Spot::limb(if head { J::Head } else { J::Chest }, [0.0, 0.1, 0.0]), [0.0, -0.6, 0.0], 0.9);
    if awake { for e in 0..2 { s.lid(0, e, t + 0.4 * e as f32, 0.4, Some(1.0)); s.lid(0, e, t + 1.4, 0.1, None); } sees(&mut s, t - 0.2, Some(own)); sees(&mut s, t + 1.6, Some(you)); }
    s.deed(t + 0.5, Deed::Serve(0));
    // ---- they are taken off it again: it is wanted
    let t = r.gives_back(&mut s, &d, j, t + 0.7, true);
    let made = cruel >= 0.30;
    if made { s.go(d.frame, Dof::RY, t + 0.1, 1.2, FACES, Ease::Soft); }
    sees(&mut s, t + 0.3, if made { Some(Spot::at([-1.5, 1.95, 0.10])) } else { None });
    let high = EYES - 0.678 * k - 0.87;
    r.rolls(&mut s, t + 0.2, 1.6, [0.0, MIDST], Ease::Soft);
    r.turns(&mut s, t + 0.2, 1.3, -90.0 * f, Ease::Soft);
    r.lifts(&mut s, t + 0.9, 0.9, high);
    for h in &mut r.h { h.t = t + 2.1; }
    let t = r.swings(&mut s, &[1], t + 2.1, 1.2, 1.0, 0.1, Ease::Hit);
    s.sound(t, "arm.mill.press_home", Spot::at([0.0, 1.9, 0.2]), 0.8, 1.0);
    s.cue(t, What::Jolt(0.3));
    let t = r.clasps(&mut s, t + 0.1, true, &[1, 2]);
    let t = r.pours(&mut s, t + 0.7, 2.6, 2, 0.92);
    r.heats(&mut s, t - 0.8, 0.6, 0.92);
    s.lamp(PAGES, t - 0.7, 0.1, 0.0);
    s.casting(1, j.has & (Part::Head.bit() | Part::Torso.bit()));
    s.seat(1, 0.0, 0.0, Spot::on(r.b.stage, [0.0, 0.87, -0.02]), Quat::IDENTITY, Ease::Line);
    s.fight(1, 0.0, 0.0, 0.051);
    s.glows(1, t, 0.01, 0.90);
    s.go(r.b.plinth, Dof::Heat, t, 1.5, 0.35, Ease::Line);
    s.say(t + 0.6, Staff, "waits");
    s.heeds(r.b.brow, t + 0.4, 1.2, Some(Spot::limb(J::Neck, [0.0, 0.24, 0.0])), 30.0, -10.0);
    let long = s.dice.range(3.6, 5.4) + cruel;
    let t = r.cools(&mut s, t + 0.3, long, 2);
    let t = r.clasps(&mut s, t, false, &[1, 2]);
    for h in &mut r.h { h.t = h.t.max(t); }
    r.swings(&mut s, &[1], t, 0.3, 0.90, 0.0, Ease::Hit);
    r.sheds(&mut s, t + 0.2, 1.2);
    s.fx(t + 0.2, 1.6, Fx::Steam, Spot::at([0.0, 1.8, 0.0]), [0.0, 0.8, -0.8], 1.0);
    s.lamp(PAGES, t + 0.3, 0.5, 1.1);
    s.lamp(SHINE, t + 0.3, 0.6, 1.1);
    s.lamp(SHINE, t + 1.6, 4.0, 0.62);
    let t = r.swings(&mut s, &[1], t + 0.5, 1.6, 0.0, 0.2, Ease::Soft);
    r.heats(&mut s, t - 0.5, 6.0, EMBERS);
    s.glows(1, t - 1.6, 1.6, 0.54); s.glows(1, t, 5.0, 0.42);
    let she = Spot::Of(1, J::Head, Vec3::ZERO);
    sees(&mut s, t + 1.2, Some(she));
    s.cue(t - 0.4, What::Dread(0.8));
    // ---- it is turned before them, all the way round, as one turns something one has made
    s.go(r.b.cart, Dof::X, t + 0.2, 2.2, STANDS[0] + 0.10, Ease::Soft);
    s.go(r.b.cart, Dof::Z, t, 2.0, STANDS[2] - MIDST, Ease::Soft);
    s.hum(t, 2.3, "arm.on.mill.rollers", Spot::On(r.b.cart, Vec3::ZERO), 0.5, 0.8);
    r.lifts(&mut s, t, 1.5, PLATE + 0.10);
    let way = s.dice.sign();
    let to = -90.0 * f + turn_to(-90.0 * f, -78.0) + 360.0 * way;
    let secs = 3.4 + 1.6 * cruel;
    r.turns(&mut s, t + 0.8, secs, to, Ease::Soft);
    s.hum(t + 0.8, secs, "arm.on.mill.ringgear", Spot::On(r.b.stage, Vec3::ZERO), 0.4, 1.0);
    let t = t + 0.8 + secs;
    sees(&mut s, t + 0.8, Some(you));
    if awake { s.say(t, Victim, "figure"); }
    if s.dice.chance(0.6) { s.say(t + 1.6, Staff, "figure"); }
    s.sound(t + 0.8, "arm.mill.stamp", Spot::On(r.b.plinth, Vec3::ZERO), 0.7, 1.2);
    let t = t + 2.0 + 1.6 * cruel;
    s.deed(t, Deed::Serve(2));
    let q = r.rolls(&mut s, t + 0.1, 2.2, [LEAVES[0], LEAVES[2]], Ease::Oil);
    s.lamp(SHINE, t + 0.5, 1.8, 0.0);
    s.glows(1, q, 0.01, -1.0);
    shown(&mut s, r.b.plinth, q, false);
    r.lifts(&mut s, q, 0.6, PLATE);
    let whole = (s.now(r.b.stage, Dof::RY, q) / 360.0).round() * 360.0;
    r.turns(&mut s, q + 0.1, 1.4, whole, Ease::Soft);
    let q = r.rolls(&mut s, q + 0.15, 2.4, [0.0, MIDST], Ease::Soft);
    s.heeds(r.b.brow, t + 0.8, 1.5, None, 26.0, -9.0);
    for h in &mut r.h { h.t = h.t.max(t + 0.9); }
    r.swings(&mut s, &[0, 1], t + 0.9, 1.8, HELD, 0.2, Ease::Soft);
    r.unsmooth(&mut s, t + 2.6, &[0]);
    let end = d.goes(&mut s, t + 1.2);
    s.end(end.max(q + 0.1));
    s.done()
}

/// Railings: seven bars that end in hands; or a leaf of a gate that has been a chest. What it is pressed from came off somebody long ago, and is used every time.
fn iron(rig: &Rig, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    s.set(d.frame, Dof::Size, -1.0);
    let mut r = Reader::new(&mut s, rig, j);
    let cruel = j.cruel;
    let what = if s.dice.chance(0.6) { Print::Hands } else { Print::Ribs };
    let piece = if what == Print::Hands { r.b.railing } else { r.b.gate };
    // ---- the pattern comes in from the side, cold, and is turned edge on
    s.set(r.b.cart, Dof::X, 0.0);
    r.swings(&mut s, &[0, 1], 0.2, 1.3, 0.0, 0.15, Ease::Snap);
    let t = r.wipes(&mut s, 0.9, 1.7);
    r.rolls(&mut s, 0.3, 1.5, [LEAVES[0] + 0.25, LEAVES[2]], Ease::Soft);
    shown(&mut s, piece, 1.85, true);
    s.say(2.2, Staff, "rails");
    let q = r.rolls(&mut s, 2.0, 2.0, [0.0, MIDST], Ease::Oil);
    r.turns(&mut s, 2.8, 1.2, 90.0, Ease::Soft);
    r.lifts(&mut s, 2.8, 1.2, 0.65);
    let t = t.max(q);
    if what == Print::Hands {
        // ---- one of the hands is taken, and held for a moment: whoever does this has done it before
        let i = s.dice.below(2);
        r.h[i].t = t - 0.4;
        let n = s.dice.int(1, 5);
        let at = Vec3::new(0.0, 0.65 + 1.52, MIDST - (-0.60 + 0.20 * n as f32));
        r.f[i].makes(&mut s, r.h[i].t, 0.5, &CUP, Ease::Soft);
        r.goes(&mut s, i, at + Vec3::new(SIDE[i] * 0.05, 0.10, -0.06), Vec3::new(-SIDE[i] * 0.70, -0.70, 0.0), Vec3::new(0.0, -0.6, 0.8), 0.9, Ease::Soft, [0.0, 0.2, -0.2]);
        r.f[i].makes(&mut s, r.h[i].t, 0.4, &FIST.map(|c| c.map(|v| v * 0.66)), Ease::Soft);
        let w = r.m.secsish(0.7 + 0.5 * (1.0 - cruel));
        s.wait(&mut r.h[i], w);
        r.f[i].makes(&mut s, r.h[i].t, 0.3, &LOOSE, Ease::Soft);
        s.wait(&mut r.h[i], 0.2);
        r.holds(&mut s, i, 0.9, 0.0);
    }
    let t = t.max(r.h[0].t).max(r.h[1].t);
    for h in &mut r.h { h.t = t; }
    let t = r.swings(&mut s, &[0, 1], t, 1.5, 1.0, 0.1, Ease::Hit);
    s.sound(t, "arm.mill.press_home", Spot::at([0.0, 1.6, 0.2]), 0.9, 0.9);
    s.cue(t, What::Jolt(0.35));
    r.prints(&mut s, t + 0.1, what);
    r.unsmooth(&mut s, t + 0.2, &[0, 1]);
    let t = beat(t + 0.4);
    let n = s.dice.int(6, 8) as usize;
    let t = r.rams(&mut s, t, n, 0.7, &mut |_, _, _| {});
    // ---- it is drawn out again and stands aside
    let t = r.swings(&mut s, &[0, 1], t + 0.1, 1.2, 0.0, 0.15, Ease::Snap);
    r.sheds(&mut s, t - 0.9, 0.7);
    let q = r.rolls(&mut s, t - 0.2, 1.7, [LEAVES[0] + 0.25, LEAVES[2]], Ease::Oil);
    r.turns(&mut s, t + 0.2, 1.1, 0.0, Ease::Soft);
    shown(&mut s, piece, q, false);
    let back = r.rolls(&mut s, q + 0.05, 1.6, [0.0, MIDST], Ease::Oil);
    r.turns(&mut s, q + 0.2, 1.0, 90.0, Ease::Soft);
    let t = back - 0.5;
    for h in &mut r.h { h.t = h.t.max(t); }
    let t = r.swings(&mut s, &[0, 1], t.max(back), 1.1, 1.0, 0.05, Ease::Hit);
    s.cue(t, What::Jolt(0.35));
    let t = r.clasps(&mut s, t, true, &[0, 1, 2]);
    let t = r.pours(&mut s, t + 0.3, 2.8, 0, 0.95);
    r.heats(&mut s, t - 0.8, 0.6, 0.95);
    s.lamp(PAGES, t - 0.8, 0.1, 0.0);
    s.go(piece, Dof::Heat, t - 0.5, 0.1, 0.92, Ease::Line);
    shown(&mut s, piece, t, true);
    let long = s.dice.range(2.4, 3.4);
    let t = r.cools(&mut s, t + 0.2, long, 0);
    let t = r.clasps(&mut s, t, false, &[0, 1, 2]);
    for h in &mut r.h { h.t = h.t.max(t); }
    s.lamp(PAGES, t + 0.1, 0.4, 1.3);
    s.lamp(SHINE, t + 0.1, 0.4, 1.0);
    s.lamp(SHINE, t + 1.2, 4.0, 0.62);
    let t = r.swings(&mut s, &[0, 1], t, 1.4, 0.0, 0.1, Ease::Snap);
    r.sheds(&mut s, t - 1.0, 1.3);
    s.fx(t - 0.8, 1.6, Fx::Steam, Spot::at([0.0, 1.4, 0.2]), [0.0, 0.8, -0.8], 1.0);
    // ---- red, and out with it; and past whoever stands there it is turned, so that they may see what it is
    s.go(piece, Dof::Heat, t - 0.8, 1.4, 0.56, Ease::Line);
    s.go(piece, Dof::Heat, t + 0.6, 5.0, 0.40, Ease::Line);
    r.heats(&mut s, t + 0.5, 4.0, EMBERS);
    let e = *s.dice.pick(&[Ease::Soft, Ease::Oil]);
    s.go(r.b.cart, Dof::X, t + 0.2, 2.2, STANDS[0] + 0.45, e);
    s.go(r.b.cart, Dof::Z, t + 0.1, 2.0, STANDS[2] - MIDST - 0.2, e);
    s.hum(t, 2.4, "arm.on.mill.rollers", Spot::On(r.b.cart, Vec3::ZERO), 0.5, 0.8);
    r.turns(&mut s, t + 0.5, 1.5, 12.0, Ease::Soft);
    r.lifts(&mut s, t + 0.3, 1.2, PLATE + 0.05);
    let t = t + 2.5;
    let i = s.dice.below(2);
    // (a fingernail along the bars: every one has its note)
    r.h[i].t = r.h[i].t.max(t - 0.9);
    r.f[i].makes(&mut s, r.h[i].t, 0.4, &POINT, Ease::Soft);
    let from = Vec3::new(STANDS[0] + 0.45, PLATE + 1.02, STANDS[2] - 0.2);
    r.goes(&mut s, i, from + Vec3::new(0.62, 0.42, 0.10), Vec3::new(-0.10, -0.95, -0.25), Vec3::NEG_Z, 0.9, Ease::Soft, [0.0, 0.2, 0.0]);
    let q = r.h[i].t;
    s.to(&mut r.h[i], Spot::At(from + Vec3::new(-0.60, 0.42, 0.16)), 0.9, Ease::Line);
    for n in 0..7 { s.sound(q + 0.07 + 0.128 * n as f32, "arm.mill.ringout", Spot::on(r.b.stage, [0.6 - 0.2 * n as f32, 1.0, 0.0]), 0.35, 0.8 + 0.09 * n as f32); }
    s.to(&mut r.h[i], Spot::At(from + Vec3::new(-0.50, 0.95, 0.40)), 0.4, Ease::Out);
    r.holds(&mut s, i, 1.2, 0.0);
    let t = t.max(q + 1.0);
    s.deed(t + 0.4, Deed::Serve(3));
    let q = r.rolls(&mut s, t + 0.2, 1.9, [LEAVES[0], LEAVES[2]], Ease::Oil);
    s.lamp(SHINE, t + 0.4, 1.4, 0.0);
    shown(&mut s, piece, q, false);
    r.turns(&mut s, q + 0.1, 0.8, 0.0, Ease::Soft);
    r.lifts(&mut s, q, 0.6, PLATE);
    let q = r.rolls(&mut s, q + 0.1, 2.0, [0.0, MIDST], Ease::Soft);
    r.prints(&mut s, q - 0.02, Print::One { page: 0, arms: [0, 0], legs: [true, true], head: true });
    let t = q.max(r.h[0].t).max(r.h[1].t) - 1.6;
    r.swings(&mut s, &[0, 1], t, 1.5, HELD, 0.1, Ease::Soft);
    s.end(q.max(t + 1.7));
    s.done()
}

/// Twenty-eight plates with nothing on them. It takes less than half a minute, and nobody looks.
fn zincs(rig: &Rig, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    s.set(d.frame, Dof::Size, -1.0);
    let mut r = Reader::new(&mut s, rig, j);
    // ---- open, smooth, shut: one two three
    r.swings(&mut s, &[1], 0.1, 0.9, 0.0, 0.08, Ease::Snap);
    let t = r.wipes(&mut s, 0.5, 1.2);
    shown(&mut s, r.b.crate_, 0.02, true);
    r.rolls(&mut s, 0.3, 1.8, [-0.92, MIDST + 0.36], Ease::Oil);
    s.say(1.4, Staff, "zincs");
    let t = r.swings(&mut s, &[1], t + 0.2, 0.7, 1.0, 0.0, Ease::Hit);
    s.sound(t, "arm.mill.press_home", Spot::at([0.0, 1.9, 0.2]), 0.9, 1.1);
    s.cue(t, What::Jolt(0.45));
    r.prints(&mut s, t + 0.1, Print::Plates);
    r.unsmooth(&mut s, t + 0.2, &[0, 1]);
    let t = beat(t + 0.2);
    let t = r.rams(&mut s, t, 4, 0.5, &mut |_, _, _| {});
    // ---- it is thin, and runs like water. It does not glow
    let q = t + 0.2;
    s.heeds(r.b.brow, q - 0.6, 0.6, Some(Spot::at([0.0, 3.0, MIDST])), 5.0, -9.0);
    s.fx(q, 1.3, Fx::Water, Spot::at([0.0, 3.40, MIDST]), [0.0, -1.0, 0.0], 0.8);
    s.fx(q + 0.3, 1.6, Fx::Smoke, Spot::at([0.0, 3.05, MIDST]), [0.0, 1.0, -0.2], 0.8);
    s.hum(q, 1.4, "arm.on.mill.pour", Spot::at([0.0, 3.1, MIDST]), 0.5, 1.5);
    for i in 2..7 { s.go(r.b.seam[i], Dof::Heat, q + 0.2 + 0.2 * i as f32, 0.3, 0.30, Ease::Line); s.go(r.b.seam[i], Dof::Heat, q + 1.6 + 0.1 * i as f32, 0.9, 0.0, Ease::Line); }
    let t = q + 2.2;
    for i in 0..2 { r.h[i].t = r.h[i].t.max(t); }
    for (i, b) in r.b.row.iter().enumerate() { shown(&mut s, *b, t - 0.05 + 0.001 * i as f32, true); }
    let t = r.swings(&mut s, &[1], t, 0.9, 0.0, 0.05, Ease::Snap);
    s.fx(t - 0.8, 1.2, Fx::Smoke, Spot::at([-0.6, 2.0, 0.8]), [0.0, 0.6, -0.8], 0.9);
    // ---- a knock at the back of the page, and another; and they fall, row by row, from below, or as they like
    let mut order: Vec<usize> = (0..6).rev().collect();
    if s.dice.chance(0.5) { s.dice.shuffle(&mut order); }
    let last = 6usize;
    let mut t = t + 0.2;
    let page = r.b.leaf[1][1];
    let (at, way) = cover(-1.0);
    let h = 1usize;
    r.f[h].makes(&mut s, t - 0.2, 0.3, &FIST, Ease::Snap);
    s.point(&r.h[h], Way::With(page, way.into()), 0.2);
    let mut i = 0;
    while i < order.len() {
        r.h[h].t = r.h[h].t.max(t);
        s.to(&mut r.h[h], Spot::on(page, [at[0], at[1] - 0.1, at[2] + 0.22]), 0.20, Ease::Out);
        s.to(&mut r.h[h], Spot::on(page, [at[0], at[1] - 0.1, at[2] + 0.02]), 0.10, Ease::In);
        let q = r.h[h].t;
        s.sound(q, "arm.mill.knock", Spot::on(page, [at[0], 2.2, 0.4]), 0.7, 0.9 + 0.03 * i as f32);
        s.cue(q, What::Jolt(0.10));
        for l in 1..2 { let was = s.now(r.b.leaf[1][l], Dof::RY, q); s.go(r.b.leaf[1][l], Dof::RY, q, 0.06, was - 1.4, Ease::Out); s.go(r.b.leaf[1][l], Dof::RY, q + 0.06, 0.2, was, Ease::Soft); }
        for _ in 0..s.dice.int(1, 2) {
            let Some(k) = order.get(i).copied() else { break };
            let b = r.b.row[k];
            // (off the page, and down past the sand, into the crate)
            let high = 2.62 - 0.185 * k as f32 - 0.62 - 0.03 * i as f32;
            let late = q + 0.02 + 0.07 * (i % 2) as f32;
            s.go(b, Dof::Z, late, 0.12, -0.10, Ease::Out);
            s.go(b, Dof::RX, late, 0.42, -s.dice.clone().range(60.0, 100.0), Ease::In);
            let fall = (2.0 * high / 9.81f32).sqrt();
            let e = s.go(b, Dof::Y, late, fall, -high, Ease::Drop);
            s.go(b, Dof::Z, late + 0.12, fall - 0.12, -0.22, Ease::Line);
            s.sound(e, "arm.mill.plate", Spot::on(r.b.stage, [0.0, 0.1, 0.0]), 0.7, 0.9 + 0.05 * i as f32);
            i += 1;
        }
        t = q + s.dice.range(0.28, 0.62);
    }
    // ---- one is left. It is looked at on both sides; there is nothing on it, on either
    let q = r.h[h].t.max(t + 0.3);
    let n = 0usize;
    let i = 1 - n;
    let b = r.b.row[last];
    r.h[i].t = q;
    r.f[i].makes(&mut s, q, 0.4, &CUP, Ease::Soft);
    let from = on_page(-1.0, 0.0, [-C, 2.62 - 0.185 * last as f32, 0.0]);
    r.goes(&mut s, i, from + Vec3::new(0.0, 0.24, -0.12), Vec3::new(0.10, -0.95, 0.20), Vec3::Z, 0.9, Ease::Soft, [0.0, 0.3, -0.5]);
    s.to(&mut r.h[i], Spot::At(from + Vec3::new(0.0, 0.05, -0.06)), 0.3, Ease::Soft);
    let t = r.h[i].t;
    let tool = rig.arms[r.h[i].arm].tool;
    // (three of the four break off and fall; one stays in the fingers)
    s.rides(rig, b, t, 0.12, Spot::on(tool, [0.0, -0.47, 0.12]), Quat::from_rotation_y(PI), Ease::Soft, [0.0; 3]);
    s.sound(t, "arm.mill.snap", Spot::At(from), 0.5, 1.6);
    let show = Vec3::new(-0.55, 1.95, -1.05);
    let you = r.you.unwrap_or(Vec3::new(0.5, 1.6, -5.0));
    let out = (you - show).with_y(0.0).normalize_or(Vec3::NEG_Z);
    r.goes(&mut s, i, show, Vec3::new(0.0, -0.98, 0.0) + out * 0.15, out, 1.1, Ease::Soft, [0.0, 0.2, -0.3]);
    s.heeds(r.b.brow, t + 0.3, 1.0, Some(Spot::At(you)), 28.0, -12.0);
    let w = r.m.secsish(1.0 + j.cruel);
    s.wait(&mut r.h[i], w);
    if j.cruel > 0.4 { let q = r.h[i].t; s.say(q - 0.6, Staff, "zincs"); }
    // ---- and down with it, to the others
    let into = Vec3::new(-0.92, 0.95, MIDST + 0.30);
    r.goes(&mut s, i, into, Vec3::NEG_Y, Vec3::Z, 1.0, Ease::Soft, [0.0, 0.2, 0.0]);
    let q = r.h[i].t;
    let e = s.rides(rig, b, q, 0.32, Spot::on(r.b.stage, [0.0, 0.10, 0.0]), Quat::from_rotation_x(-1.5), Ease::Drop, [0.0; 3]);
    s.sound(e, "arm.mill.plate", Spot::on(r.b.stage, [0.0, 0.1, 0.0]), 0.6, 1.3);
    r.f[i].makes(&mut s, q, 0.25, &LOOSE, Ease::Out);
    r.holds(&mut s, 0, 1.2, 0.0);
    r.h[1].t = r.h[1].t.max(q - 0.6);
    r.holds(&mut s, 1, 1.0, 0.0);
    s.deed(e + 0.2, Deed::Serve(4));
    for b in r.b.row { shown(&mut s, b, e + 0.25, false); }
    let q = r.rolls(&mut s, e + 0.3, 1.9, [LEAVES[0], LEAVES[2]], Ease::Oil);
    shown(&mut s, r.b.crate_, q, false);
    let q = r.rolls(&mut s, q + 0.1, 1.9, [0.0, MIDST], Ease::Soft);
    s.heeds(r.b.brow, e, 1.2, None, 28.0, -12.0);
    r.prints(&mut s, q - 0.02, Print::One { page: 0, arms: [0, 0], legs: [true, true], head: true });
    r.heats(&mut s, q - 1.4, 1.2, EMBERS);
    let t = q.max(r.h[0].t).max(r.h[1].t) - 1.4;
    r.swings(&mut s, &[0, 1], t, 1.4, HELD, 0.1, Ease::Soft);
    s.end(q.max(t + 1.6));
    s.done()
}
