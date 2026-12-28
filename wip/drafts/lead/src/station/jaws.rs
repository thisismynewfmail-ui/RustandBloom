//! Grandfather. A skull on its back with its mouth to the rail, six metres high; a flywheel for an eye; and it chews, one stroke to a beat, and has done so for a hundred years. (-40,
//! the breaking deck; runs it: nobody. There was a head once. Its socket is stopped with a rag.)
//!
//! Whoever hangs at the dock is carried on over the mouth, face to the gallery, and let down until their feet are between the teeth. From there on it goes by itself.
//!
//! `out.0`: the rail: the empty frame, or whoever was only cracked, or frightened; `out.1`: the belt under the mouth, to the back: lumps for the furnace.
//! `in.1`: the chute from the hopper, over the back of the mouth.

use super::*;
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::rig::Spot;
use crate::score::{Deed, Dof, Ease, Fx, Voice, What, BEAT};
use crate::stuff as S;
use glam::{Affine3A, Quat};

pub const MAKE: Make = Make {
    id: "jaws",
    name: "grandfather",
    sort: Sort::Station,
    room: [6.0, 5.2, 5.8],
    options: &[
        Choice { id: "chew", name: "Feet first", about: "A stroke a beat, nine centimetres deeper each.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "first", name: "Head first", about: "Three strokes. It has to be asked for.", takes: takes::BODY | takes::TRUNK | takes::HEAD },
        Choice { id: "crack", name: "Crack", about: "Three strokes on chest or hip and no more: whoever is too large is opened here, to be picked by hand.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "gum", name: "Shims in", about: "It closes until it touches and no further, every beat, until somebody takes the shims out.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "feed", name: "Feed", about: "By the shovel.", takes: takes::LIMB | takes::CUBE | takes::LOAD },
    ],
    build,
    habit,
    score,
    view: [2.35, 10.0, 6.0, 8.4],
};
use Temper::*;
use Voice::{Staff, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "here", Any, "That's the knocking. That's what we heard, all the way down."),
    l(Victim, "here", Talks, "It's only iron. I've dusted iron. It's only iron with a rhythm to it."),
    l(Victim, "here", Pleads, "Who do I speak to? There must be somebody one speaks to."),
    l(Victim, "here", Numb, "There's nobody in it. I looked. There's nobody in it at all."),
    l(Victim, "mouth", Any, "Not over it. Beside it. Put me down beside it, please."),
    l(Victim, "mouth", Fights, "I can get my foot on it. If I get my foot on it I can hold it. I can hold it."),
    l(Victim, "mouth", Bargains, "I can count. I can count for you. I do accounts. You don't have to stop, only tell them."),
    l(Victim, "mouth", Proud, "Straight, if you would. I should like to go in straight."),
    l(Staff, "teases", Fond, "He's only smelling you."),
    l(Staff, "teases", Keen, "Did you see that? Did you see her feet go up? Wait. Again."),
    l(Victim, "bite", Any, "It's got my. It's got my shoe."),
    l(Victim, "bite", Talks, "One. That's one. That was the left one, and that was one."),
    l(Victim, "bite", Fights, "Lift! You're supposed to lift! Up, up, it's got hold!"),
    l(Victim, "bite", Pleads, "Please. Stop. It. Just. For. One."),
    l(Victim, "count", Any, "Seven. Eight. It's even. It doesn't even hurry."),
    l(Victim, "count", Talks, "If you say a word in between it fits exactly. There. You see. It. Fits."),
    l(Victim, "half", Any, "I can't feel where I stop."),
    l(Victim, "half", Warns, "You, on the hook. Ask for head first. They have to do it if you ask."),
    l(Victim, "half", Proud, "I had very good knees. You may write that down."),
    l(Victim, "last", Any, "Tell her the key's under the. The blue. Under the."),
    l(Victim, "last", Pleads, "Not my face, I still need it, I'm still looking at"),
    l(Victim, "last", Numb, "Oh, it's quite light in here."),
    l(Victim, "dinner", Any, "It's stopped. Is it over? Somebody. It's stopped. You could get me out now."),
    l(Victim, "dinner", Bargains, "Forty seconds. The one before me said it's forty. Two bolts. You've got a hand free. Please."),
    l(Victim, "dinner", Numb, "Listen. You can hear the others, when he's quiet."),
    l(Watcher, "dinner", Any, "Don't talk to it. It'll hear that there's somebody."),
    l(Watcher, "dinner", Soft, "Breathe. No. Sorry. Just look at me, then."),
    l(Staff, "dinner", Exact, "Five more. Mind your sleeves."),
    l(Staff, "dinner", Fond, "He can't help it. It's his dinner. He's had it at noon since before you were a drawing."),
    l(Victim, "first", Any, "Head first. I'm allowed to ask for that. Head first, please."),
    l(Victim, "first", Proud, "I should prefer it the other way up. If it's no trouble."),
    l(Staff, "first", Exact, "Asked for and granted. Over you go."),
    l(Staff, "first", Soft, "Yes. Yes, of course. Shut your eyes. It's three, and you'll only hear the one."),
    l(Staff, "first", Sour, "Suit yourself. Comes to the same weight."),
    l(Victim, "upside", Any, "Everybody's standing on the ceiling. You're standing on the ceiling."),
    l(Victim, "upside", Talks, "The moment before is the longest, I'm told. I'd say that's about ri"),
    l(Victim, "head", Any, "Which way is down, please? I'd like to know which way I'm facing."),
    l(Victim, "crack", Any, "That's not a door. That's not a door, don't, that doesn't open."),
    l(Victim, "crack", Fights, "Is that all you've got? Is that all you"),
    l(Staff, "wont", Sour, "Won't crack. Built for a quarry. Once more, then, and once more."),
    l(Staff, "opened", Exact, "Open. Somebody reach in and get the good parts out while she's looking up."),
    l(Staff, "opened", Fond, "There. Now one can see what you're made of. It's lovely work, some of that."),
    l(Staff, "shims", Exact, "Wedges in. It'll touch you. It can't shut. Mostly it can't."),
    l(Staff, "shims", Keen, "I'll only be a minute. Don't go away."),
    l(Victim, "touch", Any, "It's stopping. It touches and it stops. It touches and it stops."),
    l(Victim, "count", Bargains, "Twelve and it's held twelve times, so it'll hold. That's how it works, isn't it?"),
    l(Victim, "shims", Any, "It's coming out. That thing. It comes out a bit each time. Hello? It's coming out!"),
    l(Victim, "shims", Talks, "You did say a minute. I've been counting. It isn't a minute any more."),
    l(Watcher, "shims", Any, "Don't look at the wedge. You make it worse, looking at it."),
    l(Victim, "spared", Any, "That was where I was. That was just where I was."),
    l(Victim, "spared", Numb, "You can put me back. I'd got used to it."),
    l(Victim, "cube", Any, "No, no. I've been done. Look at the number. I've been done already."),
    l(Staff, "feed", Any, "Arms, legs and sundries. Don't stand under the chute."),
    l(Staff, "feed", Sour, "He'll eat anything. That's why nobody has to think here."),
    l(Staff, "through", Exact, "Through. Next."),
    l(Staff, "through", Soft, "Sorry. I'm sorry. Next. I'm sorry."),
    l(Staff, "through", Fond, "Hear that? That's the button off her collar. It always goes last."),
    l(Watcher, "next", Any, "Is it quick? You're nearer. Does it look quick?"),
    l(Watcher, "next", Warns, "Say head first. Whatever they ask you, say head first."),
];

/// How high it is where the teeth are nearest, how far they stand from the middle there when it has shut, and how much further for every metre up.
const NIP: f32 = 0.85;
const FOOT: f32 = 0.045;
const LEAN: f32 = 0.149;
/// Where the tips of the teeth are at such a height, from the middle, when it has shut.
fn gap(y: f32) -> f32 {
    FOOT + LEAN * (y - NIP)
}
/// How far behind the rail whoever is in it stands; and the middle of the mouth.
const MOUTH: f32 = 0.62;
const DEEP: f32 = 0.82;
const HINGE: P3 = [-0.42, 0.78, 0.0];
const EYE: P3 = [1.40, 3.26, 0.0];
/// The middle of its brain-pan, where its ear is.
const EAR: P3 = [1.80, 1.54, 0.0];
/// How far it opens when it means it, in degrees.
const WIDE: f32 = 8.5;

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gum = if black { S::SINEW_DARK } else { S::SINEW };
    // ---- what it lies on: two sledges, and between them the belt that takes away what falls through
    k.stand([1.62, 0.0, 0.88], [2.44, 0.34, 1.90], S::PLATE_DARK).band(F::Sides, 0.08, 0.14, S::HAZARD);
    k.stand([-1.36, 0.0, 0.88], [1.92, 0.34, 1.70], S::PLATE_DARK).band(F::Sides, 0.08, 0.14, S::HAZARD);
    over::belt(k);
    k.lamp([0.0, 0.42, 0.20], [1.0, 0.24, 0.07], 3.6);

    cranium(k, s, bone);
    // ---- the still jaw: a slab, and three rows of what bites on it
    let (a, b) = (0.74f32, 3.74f32);
    let row = |x: f32, y: f32| [[x + gap(y) + 0.21, y, 0.10], [x + gap(y) + 0.47, y, 0.10], [x + gap(y) + 0.47, y, 1.54], [x + gap(y) + 0.21, y, 1.54]];
    let (p, q) = (row(0.0, a), row(0.0, b));
    k.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], S::BLACK_IRON).panel(F::Front, 0.05);
    for (z, r) in [(0.04f32, 1.0f32), (1.60, 0.9)] {
        k.gut(&[(Vec3::new(0.46, 0.66, z), 0.13 * r), (Vec3::new(0.60, 1.35, z), 0.115 * r), (Vec3::new(0.66, 2.2, z - 0.02), 0.10 * r), (Vec3::new(0.80, 3.1, z), 0.115 * r), (Vec3::new(0.84, 3.72, z + 0.02), 0.15 * r)], 8, bone);
    }
    teeth(k, 1.0, [0.0; 3], 0.98, s);
    for i in 0..7 { let y = 0.80 + i as f32 * 0.42; k.gut(&[(Vec3::new(gap(y) + 0.20, y, 0.14), 0.05), (Vec3::new(gap(y) + 0.19, y + 0.01, 0.82), 0.075), (Vec3::new(gap(y) + 0.20, y, 1.50), 0.05)], 6, gum); }
    // ---- the lip in front, worn bright where hands have been, and a plate under it
    k.cube([0.02, 0.72, 0.045], [0.80, 0.56, 0.07], S::PLATE_DARK).panel(F::Front, 0.05);
    k.gut(&[(Vec3::new(-0.44, 1.02, -0.04), 0.045), (Vec3::new(-0.2, 1.00, -0.075), 0.034), (Vec3::new(0.2, 1.00, -0.075), 0.032), (Vec3::new(0.46, 1.02, -0.04), 0.045)], 7, S::ROD);
    // ---- the hinge it swings on
    for z in [-0.02f32, 1.68] {
        k.tube([HINGE[0], HINGE[1], z - 0.07], [HINGE[0], HINGE[1], z + 0.07], 0.29, 12, S::BLACK_IRON);
        k.tube([HINGE[0], HINGE[1], z - 0.12], [HINGE[0], HINGE[1], z + 0.12], 0.13, 8, S::STEEL);
        k.taper([HINGE[0] - 0.02, 0.32, z], [0.78, 0.13], [HINGE[0], 0.74, z], [0.44, 0.11], S::BLACK_IRON);
    }
    // ---- the other jaw
    let jaw = k.part("jaw", HINGE, |k| k.moved([-HINGE[0], -HINGE[1], 0.0], |k| {
        let c = DEEP;
        k.tube([HINGE[0], HINGE[1], 0.07], [HINGE[0], HINGE[1], 1.57], 0.22, 10, S::STEEL);
        // two branches that meet at the chin
        for d in [-1.0f32, 1.0] {
            let z = |far: f32| c + d * far;
            k.gut(&[(Vec3::new(-0.44, 0.70, z(0.62)), 0.24), (Vec3::new(-0.66, 1.08, z(0.65)), 0.25), (Vec3::new(-0.80, 1.66, z(0.66)), 0.205), (Vec3::new(-0.92, 2.40, z(0.62)), 0.185), (Vec3::new(-1.06, 3.12, z(0.50)), 0.215), (Vec3::new(-1.10, 3.66, z(0.28)), 0.27), (Vec3::new(-0.94, 3.98, z(0.02)), 0.24)], 9, bone);
            // the horn that the muscle has hold of
            k.gut(&[(Vec3::new(-0.60, 1.25, z(0.70)), 0.12), (Vec3::new(-0.96, 1.52, z(0.74)), 0.10), (Vec3::new(-1.18, 1.95, z(0.70)), 0.055), (Vec3::new(-1.16, 2.22, z(0.66)), 0.02)], 7, bone);
        }
        k.loft(&[([-0.66, 3.78, c], [0.80, 0.40], 2.6), ([-0.94, 3.98, c], [1.10, 0.62], 2.6), ([-1.26, 4.06, c], [0.92, 0.54], 2.5), ([-1.48, 4.04, c], [0.50, 0.26], 2.2)], [-1.0, 0.25, 0.0], 9, bone);
        let (a, b) = (0.96f32, 3.74f32);
        let row = |y: f32| [[-gap(y) - 0.42, y, 0.13], [-gap(y) - 0.21, y, 0.13], [-gap(y) - 0.21, y, 1.51], [-gap(y) - 0.42, y, 1.51]];
        let (p, q) = (row(a), row(b));
        k.hull([p[0], p[1], p[2], p[3], q[0], q[1], q[2], q[3]], S::BLACK_IRON).panel(F::Front, 0.04);
        teeth(k, -1.0, [0.0; 3], 1.19, s);
        for i in 0..7 { let y = 1.00 + i as f32 * 0.42; k.gut(&[(Vec3::new(-gap(y) - 0.20, y, 0.16), 0.05), (Vec3::new(-gap(y) - 0.19, y + 0.01, 0.82), 0.075), (Vec3::new(-gap(y) - 0.20, y, 1.48), 0.05)], 6, gum); }
        k.tendons([-0.98, 1.60, 0.12], [-0.72, 2.2, 0.10], [-0.84, 3.2, 0.24], 4, 0.030, gum);
        // a treadle, as on a sewing machine; somebody trod it, before there was a wheel
        k.gut(&[(Vec3::new(HINGE[0], 0.66, -0.17), 0.10), (Vec3::new(0.02, 0.52, -0.19), 0.062), (Vec3::new(0.58, 0.44, -0.19), 0.055)], 7, S::IRON);
        k.cube_r([0.62, 0.47, -0.22], [0.40, 0.035, 0.22], [0.0, 0.0, -6.0], S::TREAD);
        k.tube([HINGE[0], 0.72, -0.20], [HINGE[0], 0.72, 0.10], 0.09, 7, S::IRON);
    }));
    // ---- the wheel in the socket
    let wheel = k.part("wheel", EYE, |k| {
        let iron = if black { S::STEEL } else { S::IRON };
        let one = k.cast(|k| { let (a, r) = ((180.0f32 / 18.0).to_radians(), [0.52f32, 0.69]); let p = |r: f32, s: f32, z: f32| [a.sin() * r * s, a.cos() * r, z]; k.hull([p(r[0], -1.0, -0.05), p(r[0], 1.0, -0.05), p(r[0], 1.0, 0.11), p(r[0], -1.0, 0.11), p(r[1], -1.0, -0.05), p(r[1], 1.0, -0.05), p(r[1], 1.0, 0.11), p(r[1], -1.0, 0.11)], iron); });
        for i in 0..18 { k.put_at(&one, [0.0; 3], [0.0, 0.0, i as f32 * 20.0]); }
        for i in 0..5 {
            let a = (i as f32 * 72.0).to_radians();
            let p = |r: f32, d: f32, z: f32| Vec3::new((a + d).sin() * r, (a + d).cos() * r, z);
            k.gut(&[(p(0.10, 0.0, 0.03), 0.070), (p(0.26, 0.14, 0.02), 0.044), (p(0.42, 0.08, 0.03), 0.038), (p(0.55, -0.05, 0.03), 0.060)], 6, bone);
        }
        k.lathe([0.0, 0.0, 0.13], [0.0, 0.0, -1.0], &[[0.19, 0.0], [0.19, 0.12], [0.14, 0.17], [0.14, 0.20], [0.08, 0.22]], 12, S::BLACK_IRON);
        // (it was cast with a weight on one side, and that is how one sees it turn)
        k.cube([0.0, 0.605, -0.062], [0.34, 0.13, 0.03], S::ENAMEL_RED).stencil(F::Front, [0.06, 0.02], "11", 1, 0xD8C9A0);
        k.tube([0.0, -0.13, -0.02], [0.0, -0.13, -0.14], 0.045, 7, S::STEEL);
    });
    k.ram_between("rod", wheel, [0.0, -0.13, -0.13], jaw, [0.62 - HINGE[0], 0.49 - HINGE[1], -0.21], 0.052, 1.62);
    // ---- strings at the corner of the mouth, from the cheek to the jaw
    for i in 0..5 {
        let f = i as f32;
        k.cable(["string0", "string1", "string2", "string3", "string4"][i], (0, [0.42 + 0.03 * f, 1.00 + 0.10 * f, -0.06 + 0.02 * f]), (jaw, [-0.66 - 0.02 * f - HINGE[0], 0.98 + 0.15 * f - HINGE[1], -0.02 + 0.03 * f]), 1.12 + 0.05 * f, 0.021 + 0.004 * (f - 2.0).abs(), gum);
    }
    // ---- behind the jaw: the block it pushes itself off from, a spring, and the plate that is meant to break
    k.taper([-2.02, 0.34, 0.86], [0.60, 1.30], [-1.98, 1.75, 0.86], [0.36, 1.0], S::PLATE_RUST).panel(F::Sides, 0.08).stencil(F::Front, [0.10, 0.62], "2", 2, 0xC9A227);
    k.ram_between("spring", 0, [-1.90, 1.36, 0.60], jaw, [-1.02 - HINGE[0], 1.70 - HINGE[1], 0.52], 0.085, 0.62);
    k.part("toggle", [-1.83, 0.98, 1.0], |k| { k.taper([0.0, 0.0, 0.0], [0.10, 0.52], [0.0, 0.05, 0.0], [0.10, 0.52], S::IRON); k.beam([0.02, 0.0, 0.0], [1.08, -0.04, 0.0], 0.46, 0.09, S::STEEL); });
    k.hose("vein", (0, [-1.98, 1.78, 0.62], [0.2, 1.0, -0.3]), (jaw, [-0.92 - HINGE[0], 2.62 - HINGE[1], 0.16], [-0.8, 0.2, -0.5]), 2.05, 0.070, S::HOSE);
    // a rib that goes up from there and holds the girder on that side
    k.gut(&[(Vec3::new(-2.12, 0.30, 1.36), 0.24), (Vec3::new(-2.30, 1.6, 1.42), 0.17), (Vec3::new(-2.22, 3.2, 1.40), 0.15), (Vec3::new(-1.78, 4.6, 1.25), 0.13), (Vec3::new(-1.05, 5.50, 1.02), 0.11)], 8, bone);
    k.spine(&[[-2.42, 0.8, 1.52], [-2.50, 2.0, 1.56], [-2.38, 3.4, 1.52], [-1.96, 4.7, 1.38]], [-0.8, 0.0, 0.6], 0.20, 0.13, bone);
    k.ibeam([-1.10, 5.52, 1.02], [1.12, 5.52, 1.02], 0.12, 0.18, S::PLATE_DARK);
    // ---- the chute from the hopper, over the back of the mouth
    let (t, f) = ([0.0f32, 5.05, 2.62], [0.0f32, 4.02, 1.52]);
    k.sheet([-0.42, t[1], t[2]], [0.84, 0.0, 0.0], [0.0, f[1] - t[1], f[2] - t[2]], S::STEEL);
    k.both(|k| { k.quad([Vec3::new(0.42, t[1] + 0.34, t[2]), Vec3::new(0.42, t[1], t[2]), Vec3::new(0.42, f[1], f[2]), Vec3::new(0.42, f[1] + 0.30, f[2])], None, S::PLATE_RUST); k.beam([0.42, t[1] + 0.34, t[2]], [0.42, f[1] + 0.30, f[2]], 0.05, 0.05, S::IRON); k.beam([0.46, 5.44, 1.02], [0.46, 4.26, 1.62], 0.05, 0.07, S::IRON); });
    if black { k.tube([0.0, 1.30, 1.84], [0.0, 3.70, 1.84], 0.030, 6, S::LAMP_RED); for y in [1.26f32, 3.74] { k.beam([-0.62, y, 1.84], [0.62, y, 1.84], 0.05, 0.05, S::IRON); } k.lamp([0.0, 2.50, 1.90], [1.0, 0.16, 0.08], 4.6); }
    // ---- the tongue
    let mut on = 0;
    for i in 0..TONGUE.len() {
        let f = i as f32 / (TONGUE.len() - 1) as f32;
        let (w0, w1, l) = (0.60 - 0.14 * f, 0.60 - 0.14 * (f + 0.17).min(1.0) - if i + 1 == TONGUE.len() { 0.20 } else { 0.0 }, SEG);
        let make = |k: &mut Bench| k.part(TONGUE[i], if i == 0 { [-0.05, 0.97, -0.09] } else { [0.0, 0.0, -SEG] }, |k| {
            k.hull([[-w1 * 0.5, -0.05, -l], [w1 * 0.5, -0.05, -l], [w0 * 0.5, -0.07, 0.0], [-w0 * 0.5, -0.07, 0.0], [-w1 * 0.46, 0.0, -l], [w1 * 0.46, 0.0, -l], [w0 * 0.46, 0.0, 0.0], [-w0 * 0.46, 0.0, 0.0]], S::RUBBER).clad(F::Top, gum);
            k.tube([-w0 * 0.49, -0.035, 0.0], [w0 * 0.49, -0.035, 0.0], 0.042, 6, S::RUBBER);
            k.both(|k| { k.gut(&[(Vec3::new(w0 * 0.44, -0.012, 0.02), 0.020), (Vec3::new((w0 + w1) * 0.23, 0.006, -l * 0.5), 0.034), (Vec3::new(w1 * 0.44, -0.012, -l - 0.01), 0.020)], 5, S::RUBBER); });
            k.gut(&[(Vec3::new(0.0, -0.012, 0.01), 0.014), (Vec3::new(0.0, 0.0, -l * 0.5), 0.020), (Vec3::new(0.0, -0.012, -l), 0.014)], 4, S::OIL);
            k.gut(&[(Vec3::new(0.0, -0.06, 0.0), 0.030), (Vec3::new(0.0, -0.085, -l * 0.5), 0.042), (Vec3::new(0.0, -0.05, -l), 0.026)], 6, gum);
        });
        on = if i == 0 { make(k) } else { k.on(on, make) };
    }
    k.on(on, |k| k.socket("tongue", [0.0, 0.02, -SEG * 0.6], [0.0, 1.0, 0.0]));
    // ---- two wedges on chains, that keep it from shutting
    k.beam([-0.46, 1.02, -0.05], [-0.60, 1.42, -0.12], 0.03, 0.03, S::IRON);
    for (i, x) in [-0.62f32, -0.54].into_iter().enumerate() {
        k.part(["shim0", "shim1"][i], [x, 1.16, -0.16 - 0.03 * i as f32], |k| { k.hull([[-0.02, -0.17, -0.05], [0.02, -0.17, -0.05], [0.02, -0.17, 0.05], [-0.02, -0.17, 0.05], [-0.045, 0.12, -0.05], [0.045, 0.12, -0.05], [0.045, 0.12, 0.05], [-0.045, 0.12, 0.05]], S::STEEL).band(F::Sides, 0.0, 0.10, S::WARNING); k.tube([0.0, 0.11, 0.0], [0.0, 0.17, 0.0], 0.018, 5, S::IRON); });
    }
    // ---- what comes out below
    for i in 0..LUMP.len() {
        k.part(LUMP[i], [0.0, 0.30, 0.45], |k| {
            let c = |k: &mut Bench, at: P3, s: P3, m| { let d = [k.dice.range(-50.0, 50.0), k.dice.range(0.0, 180.0), k.dice.range(-50.0, 50.0)]; k.cube_r(at, s, d, m); };
            c(k, [0.0, 0.0, 0.0], [0.24, 0.10, 0.17], [S::SHELL, S::IRON, S::SHELL, S::STEEL, S::SHELL, S::RUBBER][i]);
            c(k, [0.06, 0.03, 0.05], [0.16, 0.05, 0.13], [S::IRON, S::SHELL, S::NEST, S::SHELL, S::HIDE, S::SHELL][i]);
            c(k, [-0.07, 0.01, -0.03], [0.13, 0.07, 0.08], S::NEST);
            k.gut(&[(Vec3::new(-0.05, 0.02, 0.0), 0.012), (Vec3::new(-0.16, 0.05, 0.08), 0.010), (Vec3::new(-0.22, -0.02, 0.17), 0.006)], 4, S::SINEW_DARK);
        });
    }
    k.block([1.62, 0.0, 0.88], [2.6, 4.2, 1.95]);
    k.block([-1.36, 0.0, 0.88], [1.92, 3.8, 1.7]);
    k.block([0.0, 0.0, 1.0], [0.9, 1.0, 2.1]);
    k.socket("in.1", [0.0, 5.12, 2.62], [0.0, -0.68, -0.73]);
    // a cup on a bone behind the cheek, for whoever is wanted after all
    k.gut(&[(Vec3::new(-2.36, 2.55, 1.46), 0.075), (Vec3::new(-2.18, 2.62, 1.80), 0.050), (Vec3::new(-2.02, 2.52, 2.06), 0.045), (Vec3::new(-2.00, 2.36, 2.16), 0.060)], 6, bone);
    k.lathe([-2.00, 2.36, 2.16], [0.0, 1.0, 0.0], &[[0.06, 0.0], [0.13, 0.03], [0.17, 0.10], [0.16, 0.11], [0.10, 0.05]], 9, S::STEEL);
    k.socket("out.2", [-2.00, 2.44, 2.16], [0.0, 0.0, 1.0]);
    over::build(k, MOUTH - dock::DOCK[2]);
    dock::build(k, s);
}
const LUMP: [&str; 6] = ["lump0", "lump1", "lump2", "lump3", "lump4", "lump5"];
/// How it hangs out over the lip when nobody is there: down, and curled at the tip.
const ROLLED: [f32; 6] = [-84.0, 6.0, -3.0, 16.0, 46.0, 58.0];
const TONGUE: [&str; 6] = ["tongue0", "tongue1", "tongue2", "tongue3", "tongue4", "tongue5"];
/// A joint of the tongue is so long.
const SEG: f32 = 0.27;

/// The teeth of one jaw, on their line: molars below, longer above, one of steel, one missing. `side` 1 the still one.
fn teeth(k: &mut Bench, side: f32, o: P3, first: f32, s: &Spec) {
    let own = if s.house == 1 { S::STEEL } else { S::ENAMEL.rust(0.07, 3.5) };
    // (made pointing along +x, their tips at nought)
    let molar = |k: &mut Bench, m| k.cast(|k| { k.loft(&[([-0.26, 0.0, 0.0], [0.26, 0.24], 3.2), ([-0.16, 0.0, 0.0], [0.33, 0.29], 3.4), ([-0.05, 0.0, 0.0], [0.31, 0.26], 3.0), ([0.0, 0.0, 0.0], [0.21, 0.15], 2.4)], [1.0, 0.0, 0.0], 7, m); });
    let fang = |k: &mut Bench, m| k.cast(|k| { k.loft(&[([-0.27, 0.02, 0.0], [0.20, 0.24], 2.8), ([-0.14, 0.01, 0.0], [0.23, 0.22], 2.6), ([-0.03, -0.04, 0.0], [0.15, 0.13], 2.4), ([0.03, -0.08, 0.0], [0.05, 0.04], 2.0)], [1.0, 0.0, 0.0], 6, m); });
    let kinds = [molar(k, own), fang(k, own), molar(k, S::STEEL), fang(k, S::STEEL)];
    let gone = 3 + s.variant as usize * 5 + (side < 0.0) as usize * 7;
    for r in 0..7 {
        let y = first + r as f32 * 0.42;
        if y > 3.72 { break; }
        for c in 0..4 {
            let i = r * 4 + c;
            if i == gone { continue; }
            let z = 0.27 + c as f32 * 0.37 + if r % 2 == 1 { 0.05 } else { 0.0 };
            let steel = (i * 7 + s.variant as usize * 3 + 1) % 9 == 0;
            let up = r > 4 || r > 2 && c == 0;
            let grow = k.dice.range(0.88, 1.08);
            let q = Quat::from_rotation_y(if side > 0.0 { std::f32::consts::PI } else { 0.0 }) * Quat::from_rotation_z(k.dice.range(-0.10, 0.10) + side * 0.0) * Quat::from_rotation_x(k.dice.range(-0.12, 0.12));
            let which = up as usize + 2 * steel as usize;
            k.put(&kinds[which], Affine3A::from_scale_rotation_translation(Vec3::new(1.0, grow, grow), q, Vec3::new(o[0] + side * gap(y), o[1] + y, o[2] + z)));
        }
    }
}

/// How far the outline of the brain-pan is from its ear, in such a direction (degrees, 0 to the back of the head at +x, 90 up to the brow).
fn vault(deg: f32) -> f32 {
    const V: [[f32; 2]; 12] = [[-90.0, 1.23], [-45.0, 1.14], [0.0, 1.01], [30.0, 1.10], [50.0, 1.24], [75.0, 1.40], [100.0, 1.46], [130.0, 1.34], [160.0, 1.14], [185.0, 1.05], [230.0, 1.14], [270.0, 1.23]];
    let deg = (deg + 90.0).rem_euclid(360.0) - 90.0;
    let i = V.iter().rposition(|v| v[0] <= deg).unwrap_or(0).min(V.len() - 2);
    let u = ((deg - V[i][0]) / (V[i + 1][0] - V[i][0])).clamp(0.0, 1.0);
    V[i][1] + (V[i + 1][1] - V[i][1]) * u
}
/// From before to behind over its side: how much of the way out from the ear it is, and how deep in.
const ARCH: [[f32; 2]; 7] = [[0.34, 0.02], [0.70, 0.02], [0.93, 0.17], [1.0, 0.52], [1.0, 1.02], [0.92, 1.42], [0.62, 1.64]];

fn cranium(k: &mut Bench, s: &Spec, bone: crate::paint::Stuff) {
    let black = s.house == 1;
    let from = |c: P3, deg: f32, r: f32, z: f32| { let a = deg.to_radians(); Vec3::new(c[0] + a.cos() * r, c[1] + a.sin() * r, z) };
    // ---- the brain-pan: plates of bone from seam to seam; some have gone, and one sees what turns in there
    let n = 18;
    let gone = [[2usize, 3usize], [3, 3], [3, 2], [14, 4], [7 + s.variant as usize, 4]];
    for i in 0..n {
        let (a, b) = (i as f32 * 20.0, (i + 1) as f32 * 20.0);
        for j in 0..ARCH.len() - 1 {
            if gone.contains(&[i, j]) { continue; }
            let at = |deg: f32, q: [f32; 2]| from(EAR, deg, vault(deg) * q[0], q[1]);
            let c = [at(a, ARCH[j + 1]), at(a, ARCH[j]), at(b, ARCH[j]), at(b, ARCH[j + 1])];
            let mended = (i * 5 + j * 3 + s.variant as usize) % 19 == 0;
            k.quad(c, None, if mended { S::PLATE_RUST } else { bone });
        }
        // the seams stand up a little
        if i % 2 == 0 {
            let w = 0.026 + 0.012 * (i % 3) as f32;
            let line: Vec<(Vec3, f32)> = ARCH.iter().enumerate().map(|(j, q)| (from(EAR, a + if j % 2 == 0 { 1.6 } else { -1.6 }, vault(a) * (q[0] + 0.012), q[1] - if j < 2 { 0.015 } else { 0.0 }), w)).collect();
            k.gut(&line, 5, bone);
        }
    }
    let rim: Vec<(Vec3, f32)> = (0..=12).map(|i| (from(EAR, i as f32 * 30.0, vault(i as f32 * 30.0) * 0.36, 0.0), 0.050)).collect();
    k.gut(&rim, 6, bone);
    // what goes round in there, before a fire
    k.part("gear0", [2.24, 2.02, 0.86], |k| k.gear([0.0; 3], [0.0, 0.0, 1.0], 0.44, 18, 0.06, 0.12, S::STEEL));
    k.part("gear1", [2.40, 1.40, 0.86], |k| k.gear([0.0; 3], [0.0, 0.0, 1.0], 0.24, 10, 0.06, 0.13, S::BRASS));
    k.tube([2.24, 2.02, 0.40], [2.24, 2.02, 1.66], 0.05, 6, S::STEEL);
    k.tube([2.40, 1.40, 0.50], [2.40, 1.40, 1.55], 0.05, 6, S::STEEL);
    k.cube([1.86, 1.22, 1.16], [1.0, 0.10, 0.16], S::EMBER.lit(0.6));
    k.cube([1.90, 0.94, 1.18], [0.7, 0.16, 0.20], S::EMBER);
    k.stand([1.80, 0.30, 1.24], [1.3, 1.5, 0.12], S::SOOTED);
    k.lamp([2.05, 1.95, 0.70], [1.0, 0.26, 0.08], 2.4);
    // ---- the forehead, and the bridge of the nose
    k.loft(&[([2.24, 2.55, 0.80], [1.36, 0.62], 2.8), ([2.14, 3.05, 0.80], [1.30, 0.52], 2.8), ([1.98, 3.55, 0.80], [1.16, 0.46], 2.7), ([1.74, 4.00, 0.78], [0.90, 0.40], 2.6), ([1.46, 4.40, 0.74], [0.62, 0.30], 2.4), ([1.30, 4.62, 0.70], [0.40, 0.16], 2.2)], [-0.42, 0.9, 0.0], 10, bone);
    // ---- the socket: a funnel into the dark with a lamp at the bottom of it
    let at = k.faces.len();
    let ring = |r: f32, z: f32| Bench::round(Vec3::new(EYE[0], EYE[1], z), Vec3::Z, r, 14);
    k.skin(&[ring(0.76, 0.12), ring(0.62, 0.46), ring(0.36, 0.80)], [false, true], S::SOOTED);
    for f in &mut k.faces[at..] { f.n = -f.n; }
    k.tube([EYE[0], EYE[1], 0.78], [EYE[0], EYE[1], 0.70], 0.27, 12, if black { S::LAMP_RED } else { S::LAMP_AMBER });
    k.lamp([EYE[0] - 0.1, EYE[1], 0.26], if black { [1.0, 0.16, 0.08] } else { [1.0, 0.58, 0.20] }, 4.2);
    k.tube([EYE[0], EYE[1], 0.10], [EYE[0], EYE[1], 0.74], 0.075, 8, S::STEEL);
    let rim: Vec<(Vec3, f32)> = (0..=16).map(|i| { let a = i as f32 * 22.5 + 8.0; (from(EYE, a, 0.82, 0.06), 0.085 + 0.055 * ((a - 25.0).to_radians().cos()).max(0.0)) }).collect();
    k.gut(&rim, 8, bone);
    // a brow over it, and what is left of a temple
    k.gut(&[(Vec3::new(2.40, 2.66, 0.12), 0.10), (Vec3::new(2.30, 3.05, 0.05), 0.17), (Vec3::new(2.14, 3.55, 0.02), 0.20), (Vec3::new(1.80, 4.00, 0.05), 0.18), (Vec3::new(1.42, 4.22, 0.12), 0.11)], 9, bone);
    // ---- its crest
    let c = |deg: f32| -> P3 { from(EAR, deg, vault(deg) + 0.09, 0.80).into() };
    k.spine(&[[1.62, 4.44, 0.76], [1.98, 4.10, 0.80], [2.28, 3.60, 0.80], [2.44, 3.10, 0.80]], [0.9, 0.5, 0.0], 0.17, 0.23, bone);
    k.spine(&[[2.52, 2.98, 0.80], c(48.0), c(28.0), c(8.0), c(-14.0), c(-36.0)], [1.0, 0.0, 0.0], 0.23, 0.18, bone);
    // ---- the nose: a dark hole with an edge, and a horn over it that holds the girder
    k.quad([Vec3::new(0.84, 4.60, 0.26), Vec3::new(0.66, 3.90, 0.26), Vec3::new(1.36, 3.98, 0.26), Vec3::new(1.26, 4.52, 0.26)], None, S::OIL);
    k.gut(&[(Vec3::new(0.70, 3.84, 0.10), 0.14), (Vec3::new(0.62, 4.12, 0.10), 0.095), (Vec3::new(0.74, 4.50, 0.12), 0.075), (Vec3::new(0.90, 4.88, 0.20), 0.085), (Vec3::new(0.98, 5.30, 0.34), 0.085), (Vec3::new(0.98, 5.56, 0.44), 0.095)], 8, bone);
    k.gut(&[(Vec3::new(0.90, 4.86, 0.20), 0.080), (Vec3::new(1.16, 4.62, 0.12), 0.095), (Vec3::new(1.32, 4.26, 0.10), 0.105), (Vec3::new(1.20, 4.00, 0.08), 0.11), (Vec3::new(0.86, 3.92, 0.08), 0.13)], 8, bone);
    k.gut(&[(Vec3::new(1.00, 3.94, 0.20), 0.05), (Vec3::new(0.97, 4.24, 0.20), 0.026), (Vec3::new(0.94, 4.62, 0.22), 0.02)], 5, bone);
    k.hull([[0.58, 3.66, 0.12], [1.02, 3.66, 0.12], [1.02, 3.66, 1.52], [0.70, 3.66, 1.52], [0.66, 4.00, 0.18], [1.20, 4.00, 0.18], [1.30, 4.10, 1.30], [0.66, 3.96, 1.48]], S::PLATE_RUST);
    // ---- the cheekbone, down to the hinge
    k.gut(&[(from(EYE, 200.0, 0.84, 0.02), 0.11), (Vec3::new(0.52, 2.50, -0.02), 0.13), (Vec3::new(0.46, 1.84, -0.05), 0.105), (Vec3::new(0.34, 1.24, -0.06), 0.085), (Vec3::new(0.06, 0.84, -0.05), 0.095), (Vec3::new(-0.30, 0.68, -0.05), 0.13)], 8, bone);
    k.gut(&[(from(EYE, 236.0, 0.84, 0.04), 0.12), (Vec3::new(0.84, 2.20, 0.02), 0.10), (Vec3::new(0.80, 1.70, 0.02), 0.12)], 8, bone);
    k.gut(&[(Vec3::new(0.50, 1.90, 0.10), 0.09), (Vec3::new(0.60, 1.2, 0.10), 0.10), (Vec3::new(0.72, 0.36, 0.12), 0.16)], 8, bone);
    // ---- where a head was: a collar in its ear, a rag in that, and the number it went by
    let t = EAR;
    k.lathe([t[0], t[1], 0.30], [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.13, 0.05], [0.11, 0.11], [0.15, 0.17], [0.13, 0.22], [0.165, 0.29], [0.150, 0.32]], 10, if black { S::HOSE } else { S::GULLET });
    k.tube([t[0], t[1], 0.28], [t[0], t[1], 1.08], 0.10, 8, S::HOSE);
    k.part("rag", [t[0], t[1], -0.02], |k| {
        k.loft(&[([0.0, 0.0, 0.06], [0.24, 0.24], 2.0), ([0.01, 0.01, -0.02], [0.27, 0.24], 2.2), ([-0.01, -0.01, -0.08], [0.17, 0.15], 2.0), ([0.0, -0.02, -0.12], [0.05, 0.05], 2.0)], [0.0, 0.0, -1.0], 7, S::HIDE);
        k.gut(&[(Vec3::new(0.05, -0.05, -0.06), 0.040), (Vec3::new(0.08, -0.18, -0.10), 0.046), (Vec3::new(0.06, -0.34, -0.09), 0.030), (Vec3::new(0.09, -0.44, -0.08), 0.010)], 5, S::HIDE);
    });
    k.cube([t[0] - 0.32, t[1] - 0.34, -0.015], [0.24, 0.10, 0.03], S::BRASS);
    // ---- what it leaks through, what feeds it
    k.hose_still(&[[2.66, 0.34, -0.02], [2.90, 0.9, 0.02], [2.88, 1.6, 0.16], [2.78, 2.2, 0.36]], 0.055, S::HOSE);
    k.hose_still(&[[2.50, 0.34, 0.00], [2.42, 0.62, -0.08], [2.10, 0.80, -0.06], [1.7, 0.60, -0.06], [1.2, 0.44, 0.02]], 0.045, S::HOSE);
    // the neck it had
    k.spine(&[[1.5, 0.62, 1.82], [1.1, 0.42, 2.15], [0.72, 0.24, 2.35]], [0.0, 1.0, 0.4], 0.34, 0.26, bone);
    // ---- mended
    match s.variant {
        1 => { k.cube_r([2.10, 0.78, -0.02], [0.62, 0.30, 0.05], [0.0, 0.0, -34.0], S::HAZARD); k.beam([2.78, 0.34, -0.06], [2.62, 2.5, 0.06], 0.14, 0.10, S::WARNING); }
        2 => { k.cube_r([1.30, 2.32, -0.03], [0.46, 0.30, 0.05], [0.0, 0.0, 20.0], S::ENAMEL_GREEN).panel(F::Front, 0.03); k.beam([0.70, 3.9, -0.04], [1.5, 4.24, -0.04], 0.07, 0.05, S::STEEL); }
        _ => { k.cube_r([1.42, 0.92, -0.01], [0.50, 0.34, 0.05], [0.0, 0.0, 28.0], S::STEEL).panel(F::Front, 0.03); }
    }
}

/// How far the jaw is open at a share of a beat, 0 shut .. 1; a little below nought it grinds.
fn chews(u: f32) -> f32 {
    let u = u.rem_euclid(1.0);
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    if u < 0.12 { -0.05 * (u / 0.12 * std::f32::consts::PI).sin() } else if u < 0.56 { soft((u - 0.12) / 0.44) } else if u < 0.66 { 1.0 } else { 1.0 - ((u - 0.66) / 0.34).powi(2) }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let c = n.t.unwrap_or(n.run);
    let beat = c / BEAT;
    let k = beat.floor();
    // ---- the eye goes round at the same speed whether there is anybody in it or not
    let deg = -(beat.rem_euclid(1.0)) * 360.0;
    p.turn(rig.bone("wheel"), Vec3::Z, deg);
    p.turn(rig.bone("gear0"), Vec3::Z, (c * 26.0).rem_euclid(360.0));
    p.turn(rig.bone("gear1"), Vec3::Z, -(c * 26.0 * 18.0 / 11.0).rem_euclid(360.0));
    // (five spokes go past the lamp behind it)
    p.lamp[1] *= (0.78 + 0.22 * (deg.to_radians() * 5.0).cos()) * (0.35 + 0.65 * n.rate);
    p.lamp[0] *= 0.82 + 0.18 * stir(n.clock * 1.7, s ^ 3);
    p.lamp[2] *= 0.7 + 0.3 * stir(n.clock * 2.6, s ^ 4);
    // ---- it chews on nothing: now wider, now hardly, from side to side as an old man does; every eleventh is heavier. And when somebody comes near it stands
    // open and waits
    let near = since(n.clocks.near, 0.55, 1.6);
    let much = if k as i64 % 11 == 10 { 1.0 } else { 0.42 + 0.30 * stir(k * 0.77, s ^ 5) };
    let jaw = rig.bone("jaw");
    let wait = near * (1.0 - 0.5 * since(n.clocks.near - 9.0, 2.0, 0.1));
    let a = chews(beat) * much * (1.0 - wait) + wait * (1.12 + 0.03 * (n.clock * 1.3).sin());
    p.turn(jaw, Vec3::Z, a * WIDE);
    p.slide(jaw, Vec3::Z * stir(beat * 0.5, s ^ 6) * 0.025 * (1.0 - wait));
    p.turn(jaw, Vec3::Y, stir(beat * 0.41, s ^ 7) * 0.9 * (1.0 - wait));
    // ---- the tongue: it hangs out over the lip, and stirs; for you it lifts itself and comes
    for (i, b) in TONGUE.into_iter().enumerate() {
        let b = rig.bone(b);
        let f = i as f32;
        let lies = ROLLED[i] + stir(n.clock * 0.6 - f * 0.35, s ^ 9) * (3.0 + f * 1.6);
        let out = [-34.0, 4.0, -6.0, 8.0, 14.0, 22.0][i] + stir(n.clock * 0.9 - f * 0.5, s ^ 10) * (2.0 + f * 2.2);
        // (it unrolls from its root)
        let u = since(n.clocks.near - 0.12 * f, 0.6, 1.2).min(near.max(0.0));
        p.turn(b, Vec3::X, lies + (out - lies) * u);
        if i == 0 { p.turn(b, Vec3::Y, stir(n.clock * 0.35, s ^ 11) * 9.0 * u); }
    }
    // ---- something breathes behind the rag
    let b = rig.bone("rag");
    let air = (beat * std::f32::consts::TAU).sin();
    p.slide(b, Vec3::Z * (-0.012 * air));
    p.grow[b as usize] *= Vec3::new(1.0 - 0.03 * air, 1.0 - 0.03 * air, 1.0 + 0.10 * air);
    over::belt_runs(rig, p, c);
    if n.t.is_none() { for l in LUMP { p.grow[rig.bone(l) as usize] = Vec3::splat(GONE); } }
    dock::habit(rig, p, n);
}

/// The jaw while a score runs: when it was last shut.
struct Jaw {
    b: Id,
    t: f32,
}
impl Jaw {
    fn of(s: &mut Score, rig: &Rig) -> Jaw {
        let b = rig.bone("jaw");
        s.mine(b);
        Jaw { b, t: 0.0 }
    }
    /// It opens so far (in degrees), and shuts until it is so far from shut. Says when.
    fn bites(&mut self, s: &mut Score, open: f32, to: f32, secs: f32, e: Ease) -> f32 {
        let t = self.t;
        s.go(self.b, Dof::RZ, t + 0.12 * secs, 0.44 * secs, open, Ease::Soft);
        s.go(self.b, Dof::RZ, t + 0.66 * secs, 0.34 * secs, to, e);
        let side = s.dice.range(-0.022, 0.022);
        s.go(self.b, Dof::Z, t + 0.3 * secs, 0.6 * secs, side, Ease::Soft);
        self.t = t + secs;
        s.sound(self.t, "arm.mill.tooth", Spot::on(self.b, [0.3, 1.0, 0.6]), 0.35, s.dice.clone().range(0.85, 1.1));
        self.t
    }
    /// On nothing, until then: it has never stopped, and they have heard it from two floors up.
    fn idles(&mut self, s: &mut Score, until: f32) {
        while self.t + BEAT * 0.5 < until {
            let open = WIDE * s.dice.range(0.35, 0.75);
            self.bites(s, open, 0.0, BEAT, Ease::In);
        }
    }
    /// It stands where it is for a while, though the wheel runs on: somebody has a foot on the clutch.
    fn stands(&mut self, secs: f32) {
        self.t += (secs / BEAT).round() * BEAT;
    }
}
/// The wheel runs down, stands, and gets under way again: `long` from the first to the last.
fn wheel_stands(s: &mut Score, rig: &Rig, t: f32, long: f32) {
    let (w, v) = (rig.bone("wheel"), 360.0 / BEAT);
    let (down, up) = (2.4f32.min(long * 0.3), 3.0f32.min(long * 0.3));
    let was = s.now(w, Dof::RZ, t);
    let a = was + v * down / 2.3;
    let b = a + v * (long - down - up);
    s.go(w, Dof::RZ, t, down, a, Ease::In);
    s.go(w, Dof::RZ, t + down, long - down - up, b, Ease::Line);
    s.go(w, Dof::RZ, t + long - up, up, b + v * up / 2.3, Ease::Out);
}
/// Lumps that fall through and go away on the belt: one after another out of six.
#[derive(Default)]
struct Falls {
    n: usize,
    free: [f32; 6],
}
impl Falls {
    fn hide(s: &mut Score, rig: &Rig) {
        for l in LUMP { s.set(rig.bone(l), Dof::Size, -1.0); }
    }
    fn one(&mut self, s: &mut Score, rig: &Rig, t: f32) {
        let i = self.n % 6;
        if self.free[i] > t { return; }
        self.n += 1;
        let b = rig.bone(LUMP[i]);
        let (x, z, y) = (s.dice.range(-0.12, 0.12), s.dice.range(-0.10, 0.25), s.dice.range(-200.0, 200.0));
        s.go(b, Dof::X, t - 0.02, 0.01, x, Ease::Line);
        s.go(b, Dof::Z, t - 0.02, 0.01, z, Ease::Line);
        s.go(b, Dof::Y, t - 0.02, 0.01, 0.50, Ease::Line);
        s.go(b, Dof::RY, t - 0.02, 0.01, y, Ease::Line);
        let q = s.dice.range(-0.15, 0.35);
        s.go(b, Dof::Size, t, 0.02, q, Ease::Line);
        s.go(b, Dof::Y, t, 0.32, -0.07, Ease::Drop);
        s.go(b, Dof::RY, t, 0.32, y + 70.0, Ease::Line);
        // (under the bed one does not see it any more)
        let way = 0.95 - z;
        s.go(b, Dof::Z, t + 0.32, way / over::BELT, 0.95, Ease::Line);
        s.go(b, Dof::Size, t + 0.32 + way / over::BELT, 0.05, -1.0, Ease::Line);
        s.sound(t + 0.32, "arm.mill.drop", Spot::at([x, 0.2, 0.45]), 0.5, s.dice.clone().range(0.8, 1.3));
        s.fx(t + 0.30, 0.15, Fx::Dust, Spot::at([x, 0.24, 0.35]), [0.0, 0.4, -1.0], 0.7);
        self.free[i] = t + 0.5 + way / over::BELT;
    }
}

/// The middle of the chamber: the mouth, up to the rail; what is through lies on the floor of it.
const ROOM: f32 = 3.0;
/// Whoever is in it: how high their seat is, which way they look, and what they have hold of.
struct Meal {
    /// how large they are: 1 for 1.65 m
    k: f32,
    has: u8,
    y: f32,
    yaw: f32,
    tilt: f32,
    down: bool,
    hands: [Option<f32>; 2],
    free: bool,
}
impl Meal {
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw.to_radians()) * Quat::from_rotation_z(self.tilt.to_radians()) * if self.down { Quat::from_rotation_x(-std::f32::consts::PI) } else { Quat::IDENTITY }
    }
    fn top(&self) -> f32 {
        if self.down { self.y + 0.79 * self.k } else { self.y + if self.has & Part::Head.bit() != 0 { 0.88 } else { 0.46 } * self.k }
    }
    /// The middle of their head, and their shoulders.
    fn head(&self) -> f32 {
        self.y + if self.down { -0.68 } else { 0.68 } * self.k
    }
    fn shoulder(&self) -> f32 {
        self.y + if self.down { -0.38 } else { 0.38 } * self.k
    }
    /// How easily what is between the teeth just now goes through: legs do, hips and chests do not.
    fn gives(&self) -> f32 {
        let u = if self.down { (self.y + 0.772 * self.k - 1.55) / self.k } else { (1.55 - self.y) / self.k + 0.772 };
        if u < 0.66 { 1.25 } else if u < 0.92 { 0.75 } else if u < 1.0 { 1.1 } else if u < 1.24 { 0.72 } else if u < 1.32 { 1.1 } else { 0.80 }
    }
    /// Their hands: against the teeth, one on each side, as if one could hold it open. Whoever has slipped too far lets go and takes hold again.
    fn braces(&mut self, s: &mut Score, jaw: Id, t: f32, j: &Job) {
        if !self.free || !j.awake { return; }
        let y = self.shoulder();
        for (i, (w, p)) in [(J::WristL, Part::ArmL), (J::WristR, Part::ArmR)].into_iter().enumerate() {
            if self.has & p.bit() == 0 { continue; }
            let far = self.hands[i].map_or(9.0, |h| (h - y).abs());
            if far < 0.43 * self.k && y > 1.10 { continue; }
            if let Some(at) = s.pinned(0, w).filter(|_| self.hands[i].is_some()) { s.pin(0, w, t, 0.12, at, 0.0, Ease::Out); s.sound(t, "arm.mill.slip", at, 0.25, 1.3); }
            self.hands[i] = None;
            if y < 1.15 || !s.dice.chance(0.55 + 0.45 * j.fight) { continue; }
            // (whichever side that hand is on, as they are turned)
            let left = (i == 0) == (self.yaw.to_radians().cos() >= 0.0);
            let h = (y + self.k * s.dice.range(0.16, 0.40)).min(3.6);
            let x = gap(h) - 0.02;
            let z = MOUTH + s.dice.range(-0.26, -0.06);
            let at = if left { Spot::on(jaw, [-x - HINGE[0], h - HINGE[1], z]) } else { Spot::at([x, h, z]) };
            let q = s.dice.range(0.16, 0.40);
            s.pin(0, w, t + 0.14 + i as f32 * 0.09, q, at, 0.86, *s.dice.clone().pick(&[Ease::Snap, Ease::Out, Ease::Soft]));
            s.sound(t + 0.14 + q, "arm.mill.tap", at, 0.3, 1.2);
            self.hands[i] = Some(h);
        }
    }
    /// The walls are round them from now on; nothing is pressed yet.
    fn between(&self, s: &mut Score, t: f32) {
        s.chamber(0, t, Spot::at([0.0, ROOM, MOUTH]), Quat::IDENTITY, [0.27 * self.k, 3.40, 1.4]);
        s.wall(0, 0, t, 0.01, FOOT, Ease::Line);
        s.wall(0, 1, t, 0.01, 2.65, Ease::Line);
        s.jaws(0, NIP - ROOM - 0.70, LEAN);
        s.seat(0, t, 0.06, Spot::at([0.0, self.y, MOUTH]), self.turn(), Ease::Line);
    }
    /// One stroke. They slip so much deeper while it stands open, and take what is pressed already along; the bite presses the rest.
    #[allow(clippy::too_many_arguments)]
    fn stroke(&mut self, s: &mut Score, jaw: &mut Jaw, j: &Job, deep: f32, open: f32, secs: f32, e: Ease) -> f32 {
        let (t, nip) = (jaw.t, NIP - ROOM);
        let (a, long) = (t + 0.36 * secs, 0.27 * secs);
        self.y -= deep;
        let how = if deep > 0.0 { *s.dice.pick(&[Ease::In, Ease::Drop, Ease::Notch(2), Ease::In]) } else { Ease::Out };
        s.seat(0, a, long, Spot::at([0.0, self.y, MOUTH]), self.turn(), how);
        s.nip(0, a, long, nip - deep, how);
        self.braces(s, jaw.b, a - 0.1, j);
        let shut = jaw.bites(s, open, 0.0, secs, e);
        s.nip(0, shut - 0.12, 0.12, nip, Ease::In);
        let at = Spot::at([s.dice.range(-0.10, 0.10), 1.25, MOUTH - 0.24]);
        s.sound(shut, "arm.mill.bitebig", at, 0.9, s.dice.clone().range(0.85, 1.12));
        s.sound(shut + 0.05, "arm.mill.strain", at, 0.5, s.dice.clone().range(0.7, 1.0));
        s.cue(shut, What::Hurt((0.35 + 1.6 * deep.max(0.0)).min(1.0)));
        s.cue(shut, What::Jolt(0.10));
        s.fx(shut - 0.04, 0.24, Fx::Shards, at, [0.0, 0.8, -1.0], 1.6);
        if s.dice.chance(0.5) { s.fx(shut, 0.9, Fx::Oil, at.off([0.0, -0.1, 0.0]), [0.0, -0.4, -1.0], 1.0); }
        if s.dice.chance(0.3) { s.fx(shut, 0.25, Fx::Gush, at, [s.dice.clone().range(-0.5, 0.5), 0.5, -1.0], 0.8); }
        s.fight(0, shut, 0.1, if j.awake { (0.55 + j.fight * 0.45).min(1.0) } else { 0.0 });
        s.fight(0, shut + 0.35, 0.4, if j.awake { (0.15 + j.fight * 0.6).min(1.0) } else { 0.0 });
        shut
    }
    /// What they look at when: down at it, up where the light is, at whoever stands there, at the wheel.
    fn looks(&self, s: &mut Score, t: f32, j: &Job) {
        let what = match s.dice.weighted(&[0.6, 0.5, if j.at != Vec3::ZERO { 2.2 } else { 0.0 }, 0.7]) {
            0 => Spot::at([0.0, 1.3, MOUTH - 0.35]),
            1 => Spot::at([0.3, 6.0, MOUTH - 0.6]),
            2 => Spot::At(j.at),
            _ => Spot::at([EYE[0], EYE[1], -0.3]),
        };
        s.sees(0, t, Some(what));
    }
}
/// The light behind the eyes goes white, and out.
fn goes_out(s: &mut Score, t: f32) {
    s.power(0, t - 0.08, 0.08, Some(1.9));
    s.power(0, t + 0.06, 0.10, Some(0.5));
    s.power(0, t + 0.18, 0.06, Some(1.5));
    s.power(0, t + 0.26, 0.22, Some(0.0));
    let f = Spot::limb(J::Head, [0.0, 0.0, -0.10]);
    s.fx(t, 0.4, Fx::Crackle, f, [0.0, 1.0, -0.4], 1.6);
    s.fx(t, 0.3, Fx::Shards, f, [0.0, 0.8, -1.0], 1.6);
    s.sound(t, "arm.mill.crack", f, 1.0, 1.0);
    s.cue(t, What::Hurt(1.0));
    s.cue(t, What::Jolt(0.35));
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let o = over::Over::of(rig);
    let mut jaw = Jaw::of(&mut s, rig);
    let mut falls = Falls::default();
    Falls::hide(&mut s, rig);
    let trunk = j.has & Part::Torso.bit() != 0;
    match j.option {
        4 => { feeds(&mut s, rig, j, &d, &mut jaw, &mut falls); return s.done(); }
        1 if !trunk && j.has & Part::Head.bit() != 0 => { only_a_head(&mut s, rig, j, &d, &mut jaw, &mut falls); return s.done(); }
        _ => {}
    }
    let k = j.tall / 1.65;
    // ---- they come, and are carried on over it. It has not stopped for them, and does not begin for them either
    let t = d.comes(&mut s, rig, j);
    if j.awake { let q = s.dice.range(0.3, 0.8); s.say(t * q, Voice::Victim, "here"); }
    s.sees(0, 0.6, Some(Spot::at([0.0, 2.2, MOUTH])));
    let wait = 0.15 + j.cruel * s.dice.range(0.2, 1.2);
    let secs = s.dice.range(1.5, 2.1) + 0.7 * j.cruel;
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3)]);
    let t = o.carries(&mut s, t + wait, secs, MOUTH - dock::DOCK[2], e);
    let deg = s.dice.range(3.0, 6.0);
    d.sways(&mut s, t, deg);
    if s.dice.chance(0.4) { s.say(t - 0.6, Voice::Watcher, "next"); }
    match j.option {
        1 => { first(&mut s, rig, j, &d, &o, &mut jaw, &mut falls, t, k); }
        2 => { cracks(&mut s, j, &d, &o, &mut jaw, t, k); }
        3 => { gums(&mut s, rig, j, &d, &o, &mut jaw, t, k); }
        _ => { chew(&mut s, rig, j, &d, &o, &mut jaw, &mut falls, t, k); }
    }
    s.done()
}

/// The empty frame goes up, comes forward again and is sent away, while it goes on eating.
fn frame_leaves(s: &mut Score, d: &dock::Dock, o: &over::Over, t: f32) -> f32 {
    let t = d.lowers(s, t, 1.1, 0.0);
    let t = o.carries(s, t + 0.1, 1.7, 0.0, Ease::Oil);
    d.sends_off(s, t + 0.1)
}
/// Nobody hangs in it, and it is not wanted: there is no frame.
fn no_frame(s: &mut Score, d: &dock::Dock) {
    s.set(d.frame, Dof::Size, -1.0);
}
/// It is clipped to what has become of them, and goes out below. The last thing.
fn is_through(s: &mut Score, jaw: &mut Jaw, t: f32, whoever: bool) {
    jaw.idles(s, t + 1.6);
    s.sound(t + 1.4, "arm.mill.clip", Spot::at([0.0, 0.5, 0.4]), 0.8, 1.0);
    if whoever { s.deed(t + 1.8, Deed::Pass(1)); }
    s.end(t + 1.9);
}

#[allow(clippy::too_many_arguments)]
fn chew(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &over::Over, jaw: &mut Jaw, falls: &mut Falls, t: f32, k: f32) {
    let by = (0.70 - 1.03 * (k - 1.0)).max(0.06);
    let mut m = Meal { k, has: j.has, y: dock::RAIL - super::hanger::SEAT - by - (k - 1.0) * 0.26, yaw: 0.0, tilt: 0.0, down: false, hands: [None; 2], free: false };
    // ---- let down until it can almost reach them; whoever likes that lets it snap once or twice under their soles
    let teases = if j.cruel > 0.35 { s.dice.int(0, 1 + (j.cruel * 2.4) as i32) } else { 0 };
    let t = d.lowers(s, t + 0.2, 1.3 + 0.5 * j.cruel, if teases > 0 { by - 0.20 } else { by });
    if j.awake { s.say(t - 0.7, Voice::Victim, "mouth"); }
    jaw.idles(s, t);
    for i in 0..teases {
        // (they draw their feet up)
        let t = jaw.t;
        for (n, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
            let at = Spot::on(d.loops[n], [0.0, 0.0, 0.0]);
            s.pin(0, w, t + 0.35, 0.3, at.off([0.0, 0.24, -0.26]), 0.7, Ease::Snap);
            s.pin(0, w, t + BEAT + 0.3, 0.5, at, 0.6, Ease::Soft);
        }
        let shut = jaw.bites(s, WIDE * 1.2, -0.6, BEAT, Ease::In);
        s.cue(shut, What::Dread(0.4));
        s.sound(shut, "arm.mill.bitebig", Spot::at([0.0, 1.7, MOUTH]), 0.6, 1.25);
        if i == 0 && j.awake { s.say(shut + 0.2, Voice::Staff, "teases"); }
        jaw.stands(if s.dice.chance(0.5) { BEAT } else { 0.0 });
    }
    if teases > 0 { let t = jaw.t; d.lowers(s, t, BEAT, by); jaw.bites(s, WIDE * 1.1, 0.0, BEAT, Ease::Soft); }
    // ---- what it gets hold of first is what hangs lowest: a foot, or both, or a hand that would not stay up
    m.between(s, jaw.t);
    s.sees(0, jaw.t, Some(Spot::at([0.0, 1.5, MOUTH - 0.3])));
    let t0 = jaw.t;
    for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
        let q = t0 + 0.3 + i as f32 * 0.2;
        d.lets_go(s, w, q);
        s.pin(0, w, q, 0.2, Spot::On(d.loops[i], Vec3::ZERO), 0.0, Ease::Out);
    }
    // how deep each stroke goes: whoever is in a hurry has them through in fifteen
    let base = 0.175 - 0.075 * j.cruel + s.dice.range(-0.012, 0.012);
    let from = m.y;
    let to = 0.93 - (m.top() - m.y);
    let hooks = s.dice.int(1, 2);
    let (dinner, piece) = (if s.dice.chance(0.17) { s.dice.range(0.30, 0.62) } else { 9.0 }, if s.dice.chance(0.30) { s.dice.range(0.35, 0.70) } else { 9.0 });
    let turns = s.dice.chance(0.55);
    let (mut dined, mut stood, mut out, mut said, mut deeds) = (false, false, false, 0, 0);
    let mut n = 0;
    while m.y > to + 0.005 && n < 60 {
        let done = (from - m.y) / (from - to);
        n += 1;
        // ---- the hooter goes, and it is his dinner: forty seconds, whoever is in it
        if done > dinner && !dined {
            dined = true;
            dinner_time(s, rig, j, jaw, &mut m);
        }
        // ---- something stands across: the wheel slows, and then it does not
        let hard = done > piece && !stood;
        stood |= hard;
        let secs = if hard { BEAT * 2.0 } else if j.cruel > 0.5 && s.dice.chance(0.25 * j.cruel) { BEAT * 2.0 } else { BEAT };
        if hard {
            let (t, w) = (jaw.t, rig.bone("wheel"));
            let was = s.now(w, Dof::RZ, t);
            s.go(w, Dof::RZ, t + 0.9, secs - 0.9, was + 360.0 / BEAT * 0.62 * (secs - 0.9), Ease::In);
            s.hum_to(t + 0.9, secs - 0.9, "arm.on.mill.strain", Spot::at([0.0, 1.6, MOUTH]), [0.4, 1.0], [1.0, 0.6]);
            s.fx(t + secs, 0.3, Fx::Sparks, Spot::at([-0.2, 1.7, MOUTH - 0.3]), [0.4, 0.8, -1.0], 1.0);
            s.cue(t + secs, What::Jolt(0.6));
        }
        // ---- it does not always go down with them: now and then it only throws them up a little
        let up = n > 2 && !hard && s.dice.chance(0.13);
        let deep = if up { -0.055 } else { (base * m.gives() * s.dice.range(0.8, 1.2)).min(m.y - to) };
        if turns && n > 3 && s.dice.chance(0.34) { m.yaw = (m.yaw + s.dice.sign() * s.dice.range(18.0, 60.0)).clamp(-75.0, 75.0); }
        m.tilt = s.dice.range(-7.0, 7.0) * (0.4 + 0.6 * j.fight);
        // (as long as the cuffs have them the chains are drawn out after them)
        if n <= hooks { for c in d.cuffs { s.go(c, Dof::Y, jaw.t + 0.36 * secs, 0.27 * secs, m.y - deep - from, Ease::In); } }
        let shut = m.stroke(s, jaw, j, deep, WIDE * s.dice.clone().range(0.9, 1.15), secs, if hard { Ease::Notch(4) } else { Ease::In });
        if n > 2 { falls.one(s, rig, shut + 0.12); }
        if n % 2 == 0 || n == 1 { m.looks(s, shut + 0.2, j); }
        // ---- the frame lets go of their wrists, one and then the other; from now on only the teeth have them
        if n == hooks {
            let first = s.dice.below(2);
            for i in [first, 1 - first] {
                let w = [J::WristL, J::WristR][i];
                let q = shut + 0.15 + if i == first { 0.0 } else { 0.35 + j.cruel * 0.5 };
                d.lets_go(s, w, q);
                s.pin(0, w, q, 0.18, Spot::On(d.cuffs[i], Vec3::ZERO), 0.0, Ease::Out);
                s.go(d.cuffs[i], Dof::Y, q + 0.05, 0.4, 0.0, Ease::Snap);
            }
            m.free = true;
        }
        if n == hooks + 1 && !out { out = true; frame_leaves(s, d, o, shut + 0.1); }
        // ---- words, and what is owed
        if j.awake {
            if n == 1 { s.say(shut + 0.15, Voice::Victim, "bite"); }
            if said == 0 && done > 0.34 { said = 1; let c = s.dice.chance(0.5); s.say(shut + 0.2, Voice::Victim, if c { "count" } else { "half" }); }
            if said == 1 && done > 0.66 { said = 2; s.say(shut + 0.2, Voice::Victim, "last"); }
        }
        if deeds == 0 && done > 0.30 { deeds = 1; s.deed(shut, Deed::Crush(0.30)); }
        if deeds == 1 && done > 0.58 { deeds = 2; s.deed(shut, Deed::Crush(0.60)); }
        if deeds < 3 && m.head() < 1.44 {
            deeds = 3;
            if j.has & Part::Head.bit() != 0 { goes_out(s, shut); }
            s.fight(0, shut, 0.2, 0.0);
        }
        // ---- whoever is at the lever and has time lets it stand on them for a moment
        if j.cruel > 0.45 && !up && s.dice.chance(0.16 * j.cruel) && done < 0.8 { jaw.stands(BEAT * s.dice.clone().int(1, 2) as f32); }
    }
    if !out { frame_leaves(s, d, o, jaw.t); }
    let t = jaw.t;
    s.deed(t, Deed::Crush(1.0));
    falls.one(s, rig, t + 0.3);
    if s.dice.chance(0.5) { s.say(t + 0.6, Voice::Staff, "through"); }
    is_through(s, jaw, t, true);
}

/// At the hooter he stops, whatever he has in his mouth. Nobody ever taught him that it might wait.
fn dinner_time(s: &mut Score, rig: &Rig, j: &Job, jaw: &mut Jaw, m: &mut Meal) {
    let t = jaw.t;
    let long = 40.0;
    s.sound(t - 0.4, "arm.mill.hooter", Spot::at([1.4, 4.6, 0.8]), 1.0, 1.0);
    wheel_stands(s, rig, t, long);
    // (it is not even shut: it has them as one has something between one's teeth while one listens)
    s.go(jaw.b, Dof::RZ, t + 0.3, 1.6, 1.6, Ease::Soft);
    s.lamp(1, t + 0.5, 2.0, 0.35);
    s.lamp(1, t + long - 3.0, 2.0, 1.0);
    s.fx(t + 1.2, 1.4, Fx::Steam, Spot::at([0.8, 4.3, 0.1]), [-0.2, 0.3, -1.0], 0.7);
    s.sound(t + 1.2, "arm.mill.vent", Spot::at([0.8, 4.3, 0.1]), 0.6, 0.7);
    s.fx(t + 2.0, long - 4.0, Fx::Oil, Spot::at([0.0, 1.15, MOUTH - 0.2]), [0.0, -1.0, -0.2], 0.25);
    if j.awake {
        s.say(t + 3.4, Voice::Victim, "dinner");
        let q = s.dice.range(12.0, 17.0);
        s.say(t + q, Voice::Watcher, "dinner");
        let q = s.dice.range(22.0, 27.0);
        s.say(t + q, Voice::Victim, "dinner");
        s.say(t + 33.0, Voice::Staff, "dinner");
        s.fight(0, t + 1.0, 1.0, 0.08);
        s.fight(0, t + 5.0, 1.0, (0.3 + j.fight * 0.7).min(1.0));
        s.fight(0, t + 9.0 + 6.0 * j.fight, 3.0, 0.10);
        s.fight(0, t + long - 7.0, 1.5, (0.4 + j.fight * 0.6).min(1.0));
        let mut q = t + 2.0;
        while q < t + long - 3.0 { m.looks(s, q, j); q += s.dice.range(2.2, 5.5); }
        // somebody who has two hands and forty seconds tries what can be tried
        let y = m.shoulder();
        for (i, (w, p)) in [(J::WristL, Part::ArmL), (J::WristR, Part::ArmR)].into_iter().enumerate() {
            if j.has & p.bit() == 0 || y < 1.3 || !m.free { continue; }
            let mut q = t + 5.0 + i as f32 * 0.7;
            while q < t + 9.0 + 10.0 * j.fight {
                let h = y - s.dice.range(0.05, 0.28) * m.k;
                let x = [-1.0, 1.0][i] * (gap(h) - 0.02);
                let at = if i == 0 { Spot::on(jaw.b, [x - HINGE[0], h - HINGE[1], MOUTH - 0.12]) } else { Spot::at([x, h, MOUTH - 0.12]) };
                s.pin(0, w, q, 0.5, at, 0.86, Ease::Soft);
                q += s.dice.range(1.4, 3.0);
            }
            if let Some(at) = s.pinned(0, w) { s.pin(0, w, q, 0.8, at, 0.0, Ease::Soft); }
            m.hands[i] = None;
        }
    }
    s.sound(t + long - 3.2, "arm.mill.hooter", Spot::at([1.4, 4.6, 0.8]), 1.0, 1.0);
    s.cue(t + long - 3.0, What::Dread(0.8));
    s.go(jaw.b, Dof::RZ, t + long - 1.4, 1.2, 0.0, Ease::Notch(3));
    jaw.stands(long);
}

#[allow(clippy::too_many_arguments)]
fn first(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &over::Over, jaw: &mut Jaw, falls: &mut Falls, t: f32, k: f32) {
    // ---- it has to be asked for
    if j.awake { s.say(t + 0.2, Voice::Victim, "first"); s.deed(t + 0.2, Deed::Ask); s.sees(0, t, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.0, 1.6, -3.5]) })); }
    let t = t + 0.6 + j.cruel * s.dice.range(0.8, 2.6);
    s.say(t, Voice::Staff, "first");
    // ---- up a hand's breadth; the cuffs open; and they fall over forward, towards whoever stands there, and hang by their feet between the teeth
    let up = 0.20;
    let t = d.lowers(s, t + 0.2, 0.7, -up);
    let feet = j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0;
    let hold = dock::RAIL + up - 0.32 - 2.12;
    let seat0 = dock::RAIL + up - super::hanger::SEAT - (k - 1.0) * 0.26;
    // (their head in the end where the teeth just do not reach)
    let end = 1.74 + 0.68 * k;
    for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() {
        let q = t + 0.1 + i as f32 * s.dice.range(0.0, 0.25);
        d.lets_go(s, w, q);
        s.pin(0, w, q, 0.15, Spot::On(d.cuffs[i], Vec3::ZERO), 0.0, Ease::Out);
    }
    for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
        if feet { s.pin(0, w, t, 0.2, Spot::On(d.loops[i], Vec3::ZERO), 0.94, Ease::Snap); } else { s.pin(0, w, t, 0.2, Spot::On(d.loops[i], Vec3::ZERO), 0.0, Ease::Out); }
    }
    let t = t + 0.35;
    s.cue(t + 0.2, What::Dread(0.7));
    s.fight(0, t, 0.3, if j.awake { 0.8 } else { 0.0 });
    let falls_for = 1.15;
    let mut at = t;
    const N: usize = 9;
    for i in 1..=N {
        let u = i as f32 / N as f32;
        // slowly at first, as anything that tips over
        let a = (u * 180.0f32).to_radians();
        let when = t + falls_for * u.powf(0.55);
        let r = if feet { (seat0 - hold).min(0.66 * k) + ((hold - end) - (seat0 - hold).min(0.66 * k)) * u * u } else { 0.0 };
        let c = if feet { Vec3::new(0.0, hold, MOUTH + 0.10 * (1.0 - u)) } else { Vec3::new(0.0, seat0 + (end - seat0) * u * u, MOUTH) };
        let p = c + Vec3::new(0.0, a.cos() * r, -a.sin() * r);
        s.seat(0, at, when - at, Spot::At(p), Quat::from_rotation_x(-a), Ease::Line);
        at = when;
    }
    d.sways(s, at, 9.0);
    s.sound(at, "arm.mill.chain", Spot::on(d.swing, [0.0, -1.5, 0.0]), 0.8, 0.8);
    s.cue(at, What::Hurt(0.3));
    let mut m = Meal { k, has: j.has, y: end, yaw: 0.0, tilt: 0.0, down: true, hands: [None; 2], free: true };
    // (upside down they look to the back: it lets them turn round once on the chain)
    let round = s.dice.sign();
    let secs = s.dice.range(1.2, 2.0);
    for i in 1..=2 {
        m.yaw = round * 90.0 * i as f32;
        s.seat(0, at + (i - 1) as f32 * secs * 0.5, secs * 0.5, Spot::at([0.0, m.y, MOUTH]), m.turn(), if i == 1 { Ease::In } else { Ease::Out });
    }
    s.go(d.frame, Dof::RY, at, secs, round * 180.0, Ease::Soft);
    let t = at + secs;
    if j.awake { s.say(t, Voice::Victim, "upside"); }
    s.sees(0, t, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.0, 1.6, -3.5]) }));
    let wait = j.cruel * s.dice.range(0.0, 3.4);
    jaw.idles(s, t + 0.4 + wait);
    // ---- three strokes. After the first nobody is there any more
    m.between(s, jaw.t);
    let to = 0.93 - 0.79 * k;
    let deep = [0.34 * k, (m.y - to - 0.34 * k) * 0.44, 9.0];
    let mut n = 0;
    // (caught by a shoulder: one more)
    let caught = s.dice.chance(0.28);
    while m.y > to + 0.005 && n < 12 {
        let one = if n == 1 && caught { 0.10 } else { deep[if caught { n.max(1) - 1 } else { n }.min(2)] };
        let q = one.min(m.y - to);
        m.tilt = s.dice.range(-6.0, 6.0);
        if n == 1 {
            for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { let q = jaw.t + 0.3 + 0.1 * i as f32; d.lets_go(s, w, q); s.pin(0, w, q, 0.15, Spot::On(d.loops[i], Vec3::ZERO), 0.0, Ease::Out); }
        }
        let shut = m.stroke(s, jaw, j, q, WIDE * 1.2, BEAT, Ease::In);
        if n == 0 {
            if j.has & Part::Head.bit() != 0 { goes_out(s, shut); }
            s.fight(0, shut + 0.05, 0.25, 0.0);
            m.free = false;
            for w in [J::WristL, J::WristR] { if let Some(at) = s.pinned(0, w) { s.pin(0, w, shut + 0.05, 0.3, at, 0.0, Ease::Out); } }
            s.cue(shut, What::Jolt(0.4));
        }
        falls.one(s, rig, shut + 0.12);
        n += 1;
        if n == 2 { frame_leaves(s, d, o, shut); }
    }
    let t = jaw.t;
    s.deed(t, Deed::Crush(1.0));
    falls.one(s, rig, t + 0.3);
    is_through(s, jaw, t.max(s.long - 1.9), true);
}

/// A head by itself comes down the chute, and lies there between the teeth for as long as it takes to look round.
fn only_a_head(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, jaw: &mut Jaw, falls: &mut Falls) {
    no_frame(s, d);
    let k = j.tall / 1.65;
    let top = rig.socket("in.1").at;
    let r = 0.17 * k;
    let roll = |a: f32, b: f32| Quat::from_rotation_y(b.to_radians()) * Quat::from_rotation_x(a.to_radians());
    // (it rolls: the end of the neck goes round the middle of the head)
    let neck = |mid: Vec3, q: Quat| Spot::At(mid - q * Vec3::Y * 0.24 * k);
    let (a, b, c) = (Vec3::from(top) + Vec3::Y * r, Vec3::new(0.0, 4.02 + r, 1.50), Vec3::new(0.0, 1.95, MOUTH + 0.16));
    let turns = [150.0 + s.dice.range(-40.0, 40.0), 0.0];
    s.perch(0, 0.0, 0.0, neck(a, roll(-turns[0] - 200.0, 0.0)), roll(-turns[0] - 200.0, 0.0), Ease::Line);
    s.fight(0, 0.0, 0.1, if j.awake { 0.4 } else { 0.0 });
    s.sound(0.2, "arm.mill.slide", Spot::At(top), 0.6, 1.2);
    let long = s.dice.range(1.0, 1.6);
    let mut t = 0.3;
    for i in 1..=5 { let u = i as f32 / 5.0; let q = roll(-turns[0] - 200.0 * (1.0 - u), 8.0 * u); let e = 0.3 + long * u.powf(0.7); s.perch(0, t, e - t, neck(a.lerp(b, u), q), q, Ease::Line); t = e; }
    for i in 1..=4 { let u = i as f32 / 4.0; let q = roll(-turns[0] * (1.0 - u) + 14.0 * (1.0 - u), 8.0 + 12.0 * u); let m = b.lerp(c, u); let y = b.y + (c.y - b.y) * u * u; s.perch(0, t, 0.16, neck(Vec3::new(m.x, y, m.z), q), q, Ease::Line); t += 0.16; }
    s.sound(t, "arm.mill.drop", Spot::At(c), 0.8, 1.2);
    s.cue(t, What::Hurt(0.4));
    let last = roll(0.0, s.dice.range(-24.0, 24.0));
    let mut y = c.y;
    s.perch(0, t, 0.25, neck(Vec3::new(0.0, y, MOUTH), last), last, Ease::Out);
    if j.awake { s.say(t + 0.6, Voice::Victim, "head"); }
    s.sees(0, t + 0.3, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.0, 1.6, -3.5]) }));
    jaw.idles(s, t + 0.8 + j.cruel * 2.2);
    let t0 = jaw.t;
    s.chamber(0, t0, Spot::at([0.0, ROOM, MOUTH]), Quat::IDENTITY, [0.20 * k, 3.40, 1.4]);
    s.wall(0, 0, t0, 0.01, FOOT, Ease::Line);
    s.wall(0, 1, t0, 0.01, 2.65, Ease::Line);
    s.jaws(0, NIP - ROOM - 0.7, LEAN);
    for (n, deep) in [0.16f32, 0.34, 0.60].into_iter().enumerate() {
        let (a, long) = (jaw.t + 0.40, 0.30);
        y -= deep;
        s.perch(0, a, long, neck(Vec3::new(0.0, y, MOUTH), last), last, Ease::In);
        s.nip(0, a, long, NIP - ROOM - deep - if n == 0 { 0.2 } else { 0.0 }, Ease::In);
        let shut = jaw.bites(s, WIDE, 0.0, BEAT, Ease::In);
        s.nip(0, shut - 0.12, 0.12, NIP - ROOM, Ease::In);
        s.sound(shut, "arm.mill.bitebig", Spot::at([0.0, 1.5, MOUTH]), 0.9, 1.1);
        s.fx(shut, 0.25, Fx::Shards, Spot::at([0.0, 1.5, MOUTH - 0.2]), [0.0, 0.8, -1.0], 1.0);
        if n == 1 { goes_out(s, shut); s.fight(0, shut, 0.1, 0.0); }
        if n > 0 { falls.one(s, rig, shut + 0.15); }
    }
    let t = jaw.t;
    s.deed(t, Deed::Crush(1.0));
    is_through(s, jaw, t, true);
}

/// Whoever is too large is opened here: their feet are hung out over the lip, and it takes them by the chest. Three strokes, and no more.
#[allow(clippy::too_many_arguments)]
fn cracks(s: &mut Score, j: &Job, d: &dock::Dock, o: &over::Over, jaw: &mut Jaw, t: f32, k: f32) {
    // ---- the feet first: out of the way, forward, on the lip
    for (i, b) in d.loops.into_iter().enumerate() {
        let q = t + 0.1 + i as f32 * s.dice.range(0.15, 0.6);
        s.go(b, Dof::Z, q, 0.9, -0.50 - 0.06 * k, Ease::Soft);
        s.go(b, Dof::Y, q, 0.9, 0.24 - 0.62 * (k - 1.0).max(0.0) * 0.3, Ease::Soft);
        s.sound(q, "arm.mill.chain", Spot::On(b, Vec3::ZERO), 0.4, 1.0);
        s.pin(0, [J::AnkleL, J::AnkleR][i], q, 0.9, Spot::On(b, Vec3::ZERO), 0.9, Ease::Soft);
    }
    let by = 0.70 - 0.20 * (k - 1.0).max(0.0);
    let t = d.lowers(s, t + 0.7, 1.5, by);
    if j.awake { s.say(t - 0.8, Voice::Victim, "mouth"); }
    jaw.idles(s, t + 0.2);
    // where their chest is in the frame, and how far that is above the floor
    let chest = Vec3::new(0.0, -(super::hanger::SEAT - 0.32) - (k - 1.0) * 0.26 + 0.25 * k, 0.0);
    let y = dock::RAIL - by - 0.32 + chest.y;
    let t0 = jaw.t;
    s.chamber(0, t0, Spot::On(d.swing, chest), Quat::IDENTITY, [0.27 * k, 9.0, 1.4]);
    s.wall(0, 0, t0, 0.01, 0.40 * k, Ease::Line);
    s.rolls(0, 0.10 * k, 1.6, 0.0);
    s.sees(0, t0, Some(Spot::on(jaw.b, [0.2, y - HINGE[1], MOUTH])));
    // ---- it goes further than shut up there: there is nothing under it that would stop it
    let half = [0.235 * k, 0.200 * k, 0.165 * k];
    let will_not = s.dice.chance(0.22);
    let strokes = if will_not { 6 } else { 3 };
    for n in 0..strokes {
        let step = if will_not { n / 2 } else { n }.min(2);
        // (against the still jaw, so they go over to that side with it)
        let x = (gap(y) - half[step] - 0.01).max(0.0);
        let tip = x - half[step];
        let to = -((tip + gap(y)) / (y - HINGE[1])).asin().to_degrees();
        let open = WIDE * s.dice.range(0.8, 1.1);
        let secs = if j.cruel > 0.5 && s.dice.chance(0.5) { BEAT * 2.0 } else { BEAT };
        let shut = jaw.t + secs;
        s.go(d.swing, Dof::X, shut - 0.20 * secs, 0.20 * secs, x, Ease::In);
        s.wall(0, 0, shut - 0.12 * secs, 0.12 * secs, half[step], Ease::In);
        jaw.bites(s, open, to, secs, Ease::In);
        let at = Spot::limb(J::Chest, [0.0, 0.05, -0.12]);
        s.sound(shut, "arm.mill.bitebig", at, 1.0, 0.9);
        s.sound(shut + 0.03, "arm.mill.crack", at, 0.9, s.dice.clone().range(0.8, 1.0));
        s.cue(shut, What::Hurt(0.8));
        s.cue(shut, What::Jolt(0.25));
        s.fight(0, shut, 0.1, if j.awake { 1.0 } else { 0.0 });
        s.fight(0, shut + 0.5, 0.6, if j.awake { 0.2 + 0.3 * j.fight } else { 0.0 });
        s.fx(shut, 0.3, Fx::Shards, at, [0.0, 0.6, -1.0], 1.3);
        s.fx(shut, 0.4, Fx::Gush, at, [-0.3, 0.2, -1.0], 0.9);
        s.fx(shut + 0.3, 5.0, Fx::Oil, at, [0.0, -1.0, -0.1], 0.6);
        if n == 0 && j.awake { s.say(shut + 0.25, Voice::Victim, "crack"); }
        if will_not && n == 3 { s.say(shut + 0.2, Voice::Staff, "wont"); }
        s.go(d.swing, Dof::X, shut + 0.45 * BEAT, 0.5, x * 0.6, Ease::Soft);
        s.sees(0, shut + 0.4, Some(Spot::limb(J::Chest, [0.0, 0.0, -0.3])));
    }
    let t = jaw.t;
    s.deed(t, Deed::Crush(0.30));
    s.deed(t + 0.3, Deed::Serve(0));
    s.fx(t + 0.1, 0.7, Fx::Crackle, Spot::limb(J::Chest, [0.0, 0.0, -0.1]), [0.0, 1.0, -0.5], 1.0);
    // ---- and back on the hook, open
    s.go(d.swing, Dof::X, t + 0.6, 0.9, 0.0, Ease::Soft);
    let t = d.lowers(s, t + 0.7, 1.5, 0.0);
    for b in d.loops { s.go(b, Dof::Z, t - 0.9, 1.0, 0.0, Ease::Soft); s.go(b, Dof::Y, t - 0.9, 1.0, 0.0, Ease::Soft); }
    jaw.idles(s, t);
    if s.dice.chance(0.6) { s.say(t, Voice::Staff, "opened"); }
    s.sees(0, t, None);
    let t = o.carries(s, t + 0.2, 1.7, 0.0, Ease::Oil);
    jaw.idles(s, t + 2.6);
    s.sound(t + 0.9, "arm.mill.clip", Spot::On(d.swing, Vec3::ZERO), 0.8, 1.0);
    d.goes(s, t);
}

/// With the wedges in it cannot shut: it only touches them, every beat. With every beat a wedge creeps out by a finger's breadth.
#[allow(clippy::too_many_arguments)]
fn gums(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &over::Over, jaw: &mut Jaw, t: f32, k: f32) {
    let shims = [rig.bone("shim0"), rig.bone("shim1")];
    // ---- they are put in before their eyes: between the lip and the jaw
    s.sees(0, t - 0.4, Some(Spot::On(shims[0], Vec3::ZERO)));
    for (i, b) in shims.into_iter().enumerate() {
        let q = t + 0.1 + 0.5 * i as f32;
        s.go(b, Dof::X, q, 0.5, 0.36 + 0.04 * i as f32, Ease::Soft);
        s.go(b, Dof::Y, q, 0.25, 0.16, Ease::Out);
        s.go(b, Dof::Z, q + 0.1, 0.4, 0.06, Ease::Soft);
        s.go(b, Dof::Y, q + 0.45, 0.25, 0.0, Ease::Hit);
        s.sound(q + 0.7, "arm.mill.tap", Spot::On(b, Vec3::ZERO), 0.7, 0.7);
    }
    let by = (0.70 - 1.03 * (k - 1.0)).max(0.06);
    let t = d.lowers(s, t + 1.0, 1.6, by);
    if j.awake { s.say(t - 0.6, Voice::Victim, "mouth"); s.say(t - 2.0, Voice::Staff, "shims"); }
    jaw.idles(s, t);
    // ---- and now it touches them, every beat, for as long as nobody comes
    let strokes = s.dice.int(24, 32);
    let slip = s.dice.below(2);
    let mut up = 0.0f32;
    let ask = [s.dice.int(4, 7), s.dice.int(12, 16), s.dice.int(19, 22)];
    for n in 0..strokes {
        let u = n as f32 / strokes as f32;
        let t = jaw.t;
        // the wedge: it holds, and works its way out
        up += 0.17 / strokes as f32 * if u > 0.7 { 1.7 } else { 0.7 };
        s.go(shims[slip], Dof::Y, t + BEAT * 0.98, 0.06, up + 0.02, Ease::Out);
        s.go(shims[slip], Dof::Y, t + BEAT * 1.08, 0.12, up, Ease::Soft);
        s.go(shims[slip], Dof::RZ, t + BEAT * 0.98, 0.10, s.dice.clone().range(-4.0, 4.0) * (0.4 + u), Ease::Soft);
        let to = 1.55 - 1.0 * u + s.dice.range(-0.15, 0.15);
        let shut = jaw.bites(s, WIDE * s.dice.clone().range(0.7, 1.05), to, BEAT, Ease::Soft);
        s.sound(shut, "arm.mill.tap", Spot::at([0.0, 1.8, MOUTH - 0.1]), 0.5, 0.6 + 0.2 * u);
        s.cue(shut, What::Dread(0.12 + 0.2 * u));
        // they keep their feet up for as long as they can
        let tired = (u * 1.5 - 0.2 - 0.4 * j.fight).clamp(0.0, 1.0);
        for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() {
            if !j.awake || j.has & [Part::LegL, Part::LegR][i].bit() == 0 { continue; }
            let at = Spot::on(d.loops[i], [0.0, 0.0, 0.0]);
            let high = (1.0 - tired) * s.dice.range(0.10, 0.26);
            s.pin(0, w, shut - 0.40, 0.30, at.off([0.0, high, -high]), 0.75, Ease::Snap);
            s.pin(0, w, shut + 0.10, 0.45, at.off([0.0, high * 0.3, -high * 0.3]), 0.65, Ease::Soft);
        }
        s.fight(0, shut - 0.35, 0.2, if j.awake { 0.25 + 0.5 * j.fight + 0.2 * u } else { 0.0 });
        s.fight(0, shut + 0.15, 0.5, if j.awake { 0.10 } else { 0.0 });
        if n % 3 == 0 {
            let what = match s.dice.below(4) { 0 => Spot::On(shims[slip], Vec3::ZERO), 1 if j.at != Vec3::ZERO => Spot::At(j.at), 2 => Spot::at([0.0, 1.4, MOUTH - 0.4]), _ => Spot::on(jaw.b, [0.2, 1.6, MOUTH]) };
            s.sees(0, shut, Some(what));
        }
        for (i, a) in ask.into_iter().enumerate() { if n == a && j.awake { s.say(shut + 0.2, Voice::Victim, ["touch", "count", "shims"][i]); } }
        if n == strokes / 2 && s.dice.chance(0.6) { s.say(shut + 0.3, Voice::Watcher, "shims"); }
    }
    // ---- somebody has remembered. They are drawn up out of it, and the next stroke is the one it has been wanting to make all the while
    let t = jaw.t;
    s.deed(t + 0.2, Deed::Serve(1));
    s.sees(0, t, Some(Spot::On(shims[slip], Vec3::ZERO)));
    let late = j.cruel > 0.5;
    d.lowers(s, t + if late { 0.55 } else { 0.05 }, 1.0, 0.0);
    let (b, shut) = (shims[slip], t + BEAT);
    s.go(b, Dof::Y, t + 0.35, 0.12, up + 0.10, Ease::Out);
    s.go(b, Dof::X, t + 0.40, 0.45, 0.02, Ease::Out);
    s.go(b, Dof::Z, t + 0.40, 0.40, -0.55, Ease::Out);
    s.go(b, Dof::RZ, t + 0.40, 0.5, 250.0, Ease::Line);
    s.go(b, Dof::Y, t + 0.48, 0.42, -0.98, Ease::Drop);
    s.sound(t + 0.90, "arm.mill.drop", Spot::On(b, Vec3::ZERO), 0.8, 1.6);
    s.sound(t + 1.15, "arm.mill.tap", Spot::On(b, Vec3::ZERO), 0.4, 1.8);
    jaw.bites(s, WIDE * 1.25, -1.2, BEAT, Ease::In);
    s.sound(shut, "arm.mill.bitebig", Spot::at([0.0, 1.8, MOUTH]), 1.0, 1.0);
    s.cue(shut, What::Jolt(0.5));
    s.cue(shut, What::Dread(1.0));
    s.fx(shut, 0.2, Fx::Sparks, Spot::at([0.0, 1.5, MOUTH - 0.4]), [0.0, 0.6, -1.0], 0.8);
    s.fight(0, shut, 0.1, if j.awake { 1.0 } else { 0.0 });
    s.fight(0, shut + 1.2, 1.4, if j.awake { 0.10 } else { 0.0 });
    let t = t + 1.9;
    if j.awake { s.say(t + 0.4, Voice::Victim, "spared"); }
    s.sees(0, t, None);
    // (it is hung up again where it was, by whoever it is that does that)
    s.go(b, Dof::Size, t + 1.2, 0.02, -1.0, Ease::Line);
    for (i, b) in shims.into_iter().enumerate() {
        for (q, v) in [(Dof::X, 0.0), (Dof::Y, 0.0), (Dof::Z, 0.0), (Dof::RZ, 0.0)] { s.go(b, q, t + 1.6 + 0.2 * i as f32, if i == slip { 0.02 } else { 0.6 }, v, Ease::Soft); }
    }
    s.go(b, Dof::Size, t + 2.2, 0.02, 0.0, Ease::Line);
    let t = o.carries(s, t + 0.3, 1.8, 0.0, Ease::Oil);
    jaw.idles(s, t + 2.6);
    s.sound(t + 0.9, "arm.mill.clip", Spot::On(d.swing, Vec3::ZERO), 0.8, 1.0);
    d.goes(s, t);
}

/// What the hopper sends: down the chute, over the back of the mouth, and it does not look what it is.
fn feeds(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, jaw: &mut Jaw, falls: &mut Falls) {
    no_frame(s, d);
    let top = rig.socket("in.1").at;
    let lip = Vec3::new(0.0, 4.06, 1.50);
    let limbs: Vec<Part> = Part::LIMBS.into_iter().filter(|p| j.has & p.bit() != 0).collect();
    let cube = j.has & Part::Torso.bit() != 0 || j.has & Part::Head.bit() != 0;
    let mut t = s.dice.range(0.3, 0.9);
    if cube {
        // ---- somebody who has been pressed already. It takes them all the same; the face goes last, if it lies that way
        let half = (j.tall * 0.5).clamp(0.2, 0.5);
        let rest = (NIP + (half - FOOT) / LEAN).min(3.4);
        let yaw = s.dice.range(-14.0, 14.0);
        let q = |deg: f32| Quat::from_rotation_y((yaw * 0.017).clamp(-1.0, 1.0)) * Quat::from_rotation_x(deg.to_radians());
        s.block(0, half);
        s.seat(0, 0.0, 0.0, Spot::At(top + Vec3::Y * half), q(-34.0), Ease::Line);
        s.fight(0, 0.0, 0.1, if j.awake { 0.3 } else { 0.0 });
        let a = s.seat(0, t, 1.3, Spot::At(lip + Vec3::Y * half), q(-34.0), Ease::In);
        s.hum(t, 1.3, "arm.on.mill.slide", Spot::At(lip), 0.6, 0.7);
        let b = s.seat(0, a, 0.42, Spot::at([0.0, rest, MOUTH + 0.05]), q(0.0), Ease::Drop);
        s.cue(b, What::Jolt(0.45));
        s.sound(b, "arm.mill.drop", Spot::at([0.0, rest, MOUTH]), 1.0, 0.6);
        if j.awake { s.say(b + 0.5, Voice::Victim, "cube"); }
        jaw.idles(s, b + 0.9 + j.cruel);
        let mut y = rest;
        let mut n = 0;
        while y > 0.95 - half && n < 24 {
            let deep = (0.17 - 0.05 * j.cruel) * s.dice.range(0.7, 1.3);
            y -= deep;
            s.seat(0, jaw.t + 0.40, 0.28, Spot::at([0.0, y, MOUTH + 0.05]), Quat::from_rotation_z(s.dice.clone().range(-0.10, 0.10)), Ease::In);
            let shut = jaw.bites(s, WIDE * 1.1, (4.6 - 0.5 * n as f32).max(0.0), if n % 4 == 3 { BEAT * 2.0 } else { BEAT }, Ease::Hit);
            s.sound(shut, "arm.mill.bitebig", Spot::at([0.0, 1.7, MOUTH]), 1.0, 0.8);
            s.fx(shut, 0.3, Fx::Shards, Spot::at([s.dice.clone().range(-0.2, 0.2), 1.7, MOUTH - 0.3]), [0.0, 0.8, -1.0], 1.3);
            s.cue(shut, What::Jolt(0.2));
            s.cue(shut, What::Hurt(0.6));
            if n > 1 { falls.one(s, rig, shut + 0.15); }
            n += 1;
        }
    } else if !limbs.is_empty() {
        // ---- what has come off somebody: one at a time, or two that got entangled
        let mut order = limbs.clone();
        s.dice.shuffle(&mut order);
        for (i, p) in order.into_iter().enumerate() {
            let long = if p.arm() { 0.5 } else { 0.7 };
            let lies = Quat::from_rotation_x(-(std::f32::consts::FRAC_PI_2 + 0.75)) * Quat::from_rotation_y(s.dice.range(-0.6, 0.6));
            let g = s.limb(p, Spot::At(top + Vec3::new(s.dice.clone().range(-0.15, 0.15), 0.10, 0.25)), lies);
            let e = s.lay(g, t, s.dice.clone().range(0.9, 1.4), Spot::At(lip + Vec3::Y * 0.10), lies, Ease::In, [0.0; 3]);
            s.hum(t, e - t, "arm.on.mill.slide", Spot::thing(g), 0.4, 1.2);
            let stand = Quat::from_rotation_z(s.dice.range(-0.35, 0.35)) * Quat::from_rotation_x(s.dice.range(-0.3, 0.2));
            let mut y = 1.62 + long * 0.82;
            let e = s.lay(g, e, 0.40, Spot::at([0.0, y, MOUTH]), stand, Ease::Drop, [0.0; 3]);
            s.sound(e, "arm.mill.drop", Spot::thing(g), 0.8, 1.1);
            jaw.idles(s, e + 0.2);
            let mut n = 0;
            while y > 0.94 && n < 9 {
                y -= (0.30 - 0.10 * j.cruel) * s.dice.range(0.8, 1.2);
                s.lay(g, jaw.t + 0.40, 0.26, Spot::at([s.dice.clone().range(-0.03, 0.03), y, MOUTH]), stand, Ease::In, [0.0; 3]);
                let shut = jaw.bites(s, WIDE * 0.9, 0.0, BEAT, Ease::In);
                s.sound(shut, "arm.mill.bitebig", Spot::at([0.0, 1.4, MOUTH]), 0.8, 1.15);
                s.fx(shut, 0.25, Fx::Shards, Spot::at([0.0, 1.35, MOUTH - 0.22]), [0.0, 0.8, -1.0], 1.0);
                if n == 0 && i == 0 && s.dice.chance(0.45) {
                    // (spat back over the lip: it is licked up again)
                    licks(s, rig, shut, Some(g), Spot::at([0.0, y + 0.1, MOUTH]), stand);
                    jaw.idles(s, shut + 3.2);
                }
                n += 1;
            }
            s.size(g, jaw.t, 0.05, 0.0, Ease::Line);
            falls.one(s, rig, jaw.t + 0.1);
            t = jaw.t + s.dice.range(0.0, 0.8);
        }
    } else {
        // ---- loads: by the shovel
        let n = 2 + (j.much.clamp(0.0, 1.0) * 3.0).round() as usize;
        for i in 0..n.min(6) {
            let b = rig.bone(LUMP[i]);
            let home = Vec3::new(0.0, 0.30, 0.45);
            let go = |s: &mut Score, t: f32, long: f32, p: Vec3, e: Ease| { let v = p - home; for (d, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(b, d, t, long, v, e); } t + long };
            let side = s.dice.range(-0.16, 0.16);
            go(s, t - 0.05, 0.01, top + Vec3::new(side, 0.12, 0.0), Ease::Line);
            let big = s.dice.range(0.7, 1.3);
            s.go(b, Dof::Size, t, 0.05, big, Ease::Line);
            s.go(b, Dof::RX, t, 1.0, -110.0, Ease::In);
            let e = go(s, t + 0.05, 1.0, lip + Vec3::new(side, 0.12, 0.0), Ease::In);
            let e = go(s, e, 0.40, Vec3::new(side * 0.4, 2.0, MOUTH), Ease::Drop);
            s.sound(e, "arm.mill.drop", Spot::at([0.0, 2.0, MOUTH]), 0.9, s.dice.clone().range(0.6, 1.0));
            s.fx(e, 0.4, Fx::Dust, Spot::at([0.0, 2.0, MOUTH]), [0.0, 1.0, -0.4], 1.4);
            jaw.idles(s, e);
            let mut y = 2.0;
            for q in 0..3 {
                y -= [0.28, 0.38, 0.45][q];
                go(s, jaw.t + 0.40, 0.26, Vec3::new(side * 0.2, y, MOUTH), Ease::In);
                let shut = jaw.bites(s, WIDE * 0.95, 0.0, BEAT, Ease::In);
                s.go(b, Dof::Size, shut - 0.08, 0.10, big * [0.55, 0.05, -0.4][q], Ease::In);
                s.sound(shut, "arm.mill.bitebig", Spot::at([0.0, 1.4, MOUTH]), 0.8, s.dice.clone().range(0.9, 1.2));
                s.fx(shut, 0.3, Fx::Shards, Spot::at([0.0, 1.5, MOUTH - 0.2]), [0.0, 0.8, -1.0], 1.2);
                s.cue(shut, What::Jolt(0.12));
            }
            // (it comes out at the bottom as itself, only smaller)
            let q = jaw.t + 0.1;
            go(s, q, 0.01, Vec3::new(side * 0.4, 0.80, 0.45), Ease::Line);
            let e = go(s, q + 0.02, 0.32, Vec3::new(side * 0.4, 0.23, 0.45), Ease::Drop);
            let e = go(s, e, 2.15 / over::BELT, Vec3::new(side * 0.4, 0.23, 2.60), Ease::Line);
            s.go(b, Dof::Size, e, 0.05, -1.0, Ease::Line);
            t = jaw.t + s.dice.range(0.0, 0.7);
            if i == 0 && s.dice.chance(0.4) { licks(s, rig, jaw.t, None, Spot::at([0.0, 1.8, MOUTH]), Quat::IDENTITY); }
        }
    }
    if s.dice.chance(0.6) { let q = jaw.t - 1.0; s.say(q, Voice::Staff, "feed"); }
    let t = jaw.t;
    s.deed(t, Deed::Crush(1.0));
    is_through(s, jaw, t, j.has != 0);
}

/// Something has come up again and lies on the tongue. It is taken back in.
fn licks(s: &mut Score, rig: &Rig, t: f32, what: Option<u8>, back: Spot, turn: Quat) {
    let rolled = ROLLED;
    let flat = [-12.0f32, -4.0, -8.0, 0.0, 10.0, 26.0];
    let scoop = [38.0f32, 30.0, 26.0, 22.0, 18.0, 30.0];
    for (i, b) in TONGUE.into_iter().enumerate() {
        let b = rig.bone(b);
        s.over_from(b, t - 0.05, 0.4);
        let q = i as f32 * 0.05;
        s.go(b, Dof::RX, t - 0.06, 0.01, rolled[i], Ease::Line);
        s.go(b, Dof::RX, t + 0.05 + q, 0.55, flat[i], Ease::Out);
        s.go(b, Dof::RX, t + 1.2 + q, 0.8, scoop[i], Ease::Soft);
        s.go(b, Dof::RX, t + 2.1 + q, 0.35, rolled[i] + 12.0, Ease::Snap);
        s.go(b, Dof::RX, t + 2.8 + q, 0.5, rolled[i], Ease::Soft);
    }
    s.sound(t + 0.2, "arm.mill.slide", rig.at("tongue"), 0.5, 0.7);
    if let Some(g) = what {
        let on = Spot::on(rig.bone("tongue2"), [0.0, 0.07, -0.16]);
        let lies = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let e = s.lay(g, t + 0.02, 0.55, on, lies, Ease::Line, [0.0, 0.55, -0.25]);
        s.sound(e, "arm.mill.drop", on, 0.6, 1.2);
        s.lay(g, t + 2.25, 0.42, back, turn, Ease::Out, [0.0, 0.9, 0.0]);
    }
    s.sound(t + 2.4, "arm.mill.swallow", rig.at("tongue"), 0.7, 1.0);
}
