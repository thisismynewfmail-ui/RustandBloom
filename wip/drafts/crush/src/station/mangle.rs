//! The mangle. A wringer for a giant: two rolls between two hip-bones, and the ends of the rolls sit in the sockets like the heads of thighs. Behind, a board that comes up to meet
//! whoever is let down, and lies back with them; before it a table that slopes to the gallery, as a picture stands on an easel: there they come out. (-40, the breaking deck; runs it: staff,
//! the Laundress, who has large kind hands with the sleeves rolled up, two of them, on the machine, and hates a crease.)
//!
//! Whoever goes in lies on their back with their head uphill, and feet first, so that one sees their face until there is only the face to be seen; and then one sees it again.
//!
//! `out.0`: the rail: the empty frame, or whoever only went through once; `out.1`: the front peg of the airer: a plate, with somebody in it. `in.1`: the top of the board: bars from the
//! forge, and what is loose.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::{Part, J};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What, BEAT};
use crate::stuff as S;
use glam::Quat;
use over::Over;

pub const MAKE: Make = Make {
    id: "mangle",
    name: "the mangle",
    sort: Sort::Station,
    room: [6.4, 5.0, 5.0],
    options: &[
        Choice { id: "once", name: "Once", about: "Stiff, but it bends.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "thrice", name: "Three times", about: "Between them she turns the wheel, and looks.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sheet", name: "A sheet", about: "A glowing bar in, a plate out.", takes: takes::LOAD },
        Choice { id: "limbs", name: "What is loose", about: "Side by side, for a screen or a gate.", takes: takes::LIMB },
    ],
    build,
    habit,
    score,
    view: [1.95, 14.0, 9.0, 7.6],
};
use Temper::*;
use Voice::{Staff, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "here", Any, "It's a mangle. I know what that is. I had one. What are you washing?"),
    l(Victim, "here", Talks, "You want to do the collars first. Collars, then cuffs, then the large pieces."),
    l(Victim, "here", Pleads, "Those on the line. They're. Are those. Tell me those are aprons."),
    l(Victim, "here", Numb, "They're all looking this way. They've all got plenty of time."),
    l(Staff, "begin", Fond, "Look at the state of you. We'll soon have that out."),
    l(Staff, "begin", Exact, "One, whole, creased. Wheel to ten."),
    l(Staff, "begin", Soft, "Come along. Come along, love. I'll do it properly, at least."),
    l(Staff, "lean", Fond, "Lean back. I've got you. All of you, don't hold anything up."),
    l(Staff, "lean", Exact, "Back. Further. Heels on the step."),
    l(Staff, "lean", Sour, "Lie down. You'll not fall. Where would you fall?"),
    l(Victim, "lying", Any, "I haven't lain down in three weeks. That's. That's rather nice, actually."),
    l(Victim, "lying", Fights, "Take that off me. I can see where it slopes to. Take it off me!"),
    l(Victim, "lying", Bargains, "I'm no good flat. Nobody wants me flat. Ask anybody what I'm good for."),
    l(Staff, "still", Fond, "Arms down. There. Let go in the shoulders. And the hands. And the face."),
    l(Staff, "still", Exact, "Nothing may lie double. What lies double, cracks."),
    l(Staff, "still", Soft, "If you let go everywhere it isn't half so bad. They all tell me that, after."),
    l(Staff, "elbow", Any, "Elbow. No. Elbow, down. Thank you."),
    l(Staff, "elbow", Fond, "There's always one that stands up. We don't want you hung with that."),
    l(Staff, "hair", Fond, "Such hair. We'll have it lie nicely, you'll be glad of it later."),
    l(Staff, "hair", Keen, "Fringe out of the eyes, or you'll be looking at it for good."),
    l(Staff, "in", Exact, "Feet first. Going in."),
    l(Staff, "in", Soft, "Look at me. Not down there. Look at me. That's it."),
    l(Staff, "in", Sour, "Off we go. Mind your toes. That was a joke."),
    l(Victim, "toes", Any, "Oh. Oh, they're gone cold. No, they're gone wide."),
    l(Victim, "toes", Fights, "Turn it back! Turn it back, it's a wheel, it goes both ways, turn it back!"),
    l(Victim, "toes", Talks, "Seven denier. They were new on Sunday. I'd like that known."),
    l(Victim, "half", Any, "I can feel the table with all of my legs. All of them at once."),
    l(Victim, "half", Warns, "Tell the next one to breathe out before it gets to the ribs. Tell her that from me."),
    l(Victim, "half", Pleads, "This much is enough. Isn't it? You could use me like this. As a. As a seat."),
    l(Staff, "crease", Exact, "Crease. Back."),
    l(Staff, "crease", Fond, "No, no. Look at that. I can't let you go out like that. Once more, dear."),
    l(Victim, "again", Any, "Not again, that part was done. You'd done that part!"),
    l(Staff, "tight", Any, "Too tight. Wait. Give me an eighth."),
    l(Staff, "look", Fond, "Do you want to see? That's you. Listen, how it rings."),
    l(Staff, "look", Keen, "Which half would you say was the real one? Most say the top. Everybody says the top."),
    l(Victim, "breath", Any, "There's no. No room to. To say it. In."),
    l(Victim, "humming", Any, "Hm, hm, hm, hmm. What comes after that? You had it just now."),
    l(Victim, "humming", Numb, "Hmm, hm."),
    l(Staff, "nearly", Soft, "Nearly. Only your face now, and then it's done. Shut your eyes."),
    l(Staff, "nearly", Exact, "Chin up, or it comes out short."),
    l(Victim, "flat", Any, "I can hear you. You're all very tall."),
    l(Victim, "flat", Talks, "Is that my hand? It's a long way over there. It says yes when I ask it."),
    l(Victim, "flat", Numb, "Oh. It is quiet, down here."),
    l(Staff, "once", Any, "Once is enough for you. Stiff, but you'll bend. Up."),
    l(Victim, "bends", Any, "I made a noise. When I moved. I made a noise like a tray."),
    l(Staff, "wheel", Exact, "Four. And back up."),
    l(Staff, "again", Exact, "Two and a half. Now it's only for the finish."),
    l(Staff, "curls", Fond, "She curls. She doesn't want to. Over again, the other way."),
    l(Victim, "thin", Any, "The light comes through me. Look. There's light coming through."),
    l(Staff, "hang", Fond, "There. Now isn't that a lovely flat thing. Up with the others."),
    l(Staff, "hang", Exact, "One, plain, no holes. Peg."),
    l(Victim, "hung", Any, "Excuse me. Could I be turned to the window? Is there a window?"),
    l(Victim, "hung", Proud, "I've been in worse company. How do you do."),
    l(Watcher, "leaf", Any, "Don't swing. It makes one so tired, when you swing."),
    l(Watcher, "leaf", Talks, "You hum, don't you? Good. We've been short of an alto."),
    l(Watcher, "leaf", Numb, "They fetch you for a door. Or a tray. The door's better. One sees people."),
    l(Staff, "loose", Any, "All one way. Thumbs up. It's for a gate; people look at a gate."),
    l(Staff, "gate", Fond, "Edge to edge. You'd never know they weren't all one person's."),
    l(Staff, "bar", Any, "Hot. Hot. Back with it. An eighth. And in."),
    l(Staff, "cools", Sour, "It's gone cold on me. That'll be a roof, then, and not a door."),
];

/// Where the rolls meet, how steep it goes down there (it is half way between lying and standing), and how thick a roll is.
const NIP: P3 = [0.0, 1.55, 0.62];
const H: f32 = std::f32::consts::FRAC_1_SQRT_2;
const R: f32 = 0.34;
/// So far under the way they go the board lies, and so far uphill from the rolls it begins.
const BED: f32 = 0.13;
const FOOT: f32 = 0.34;
/// How far in they are carried, over the rolls and beyond.
const IN: f32 = 0.86;
/// A place on the slope: so far uphill from the rolls, and so far out of it, towards whoever looks.
fn up(s: f32, out: f32) -> Vec3 {
    Vec3::new(0.0, NIP[1] + H * (s + out), NIP[2] + H * (s - out))
}
/// How whoever lies on it lies.
fn lean() -> Quat {
    Quat::from_rotation_x(std::f32::consts::FRAC_PI_4)
}
const LEAF: [&str; 6] = ["leaf0", "leaf1", "leaf2", "leaf3", "leaf4", "leaf5"];
const EYES: [&str; 6] = ["eyes0", "eyes1", "eyes2", "eyes3", "eyes4", "eyes5"];
const SLAT: [&str; 6] = ["slat0", "slat1", "slat2", "slat3", "slat4", "slat5"];
const FLAT: [&str; 4] = ["flat0", "flat1", "flat2", "flat3"];
const STRAP: [&str; 4] = ["strap0", "strap1", "strap2", "strap3"];
/// The pegs of the airer, the front one first.
fn peg(i: f32) -> Vec3 {
    Vec3::new(1.86 + 0.19 * i, 2.16, -0.30 + 0.25 * i)
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gum = if black { S::SINEW_DARK } else { S::SINEW };
    let shade = if black { S::PLATE_DARK } else { S::ENAMEL };
    idle::build(k);
    // ---- a white-shaded lamp over the rolls, and the gas that keeps the lower one warm
    k.gut(&[(Vec3::new(1.38, 2.50, 1.10), 0.045), (Vec3::new(1.30, 3.05, 0.80), 0.030), (Vec3::new(1.06, 3.24, 0.36), 0.026), (Vec3::new(0.86, 3.12, 0.16), 0.022)], 6, S::IRON);
    k.part("shade", [0.86, 3.12, 0.16], |k| {
        k.lathe([0.0, 0.0, 0.0], [0.10, -1.0, 0.0], &[[0.045, 0.0], [0.075, 0.07], [0.23, 0.17], [0.25, 0.23]], 12, shade);
        k.tube([0.015, -0.16, 0.0], [0.02, -0.215, 0.0], 0.12, 10, if black { S::LAMP_COLD } else { S::LAMP_AMBER.lit(1.2) });
        k.lamp([0.03, -0.32, 0.0], if black { [0.66, 0.82, 1.0] } else { [1.0, 0.86, 0.62] }, 4.4);
    });
    k.lamp([0.0, 0.72, 1.05], [1.0, 0.36, 0.10], 2.6);
    k.pipe(&[[-1.27, 0.50, 1.10], [-1.10, 0.62, 1.02], [1.10, 0.62, 1.02], [1.27, 0.50, 1.10]], 0.035, 6, S::COPPER_PIPE);
    for i in 0..9 { let x = -0.96 + 0.24 * i as f32; k.cone([x, 0.64, 1.02], [x, 0.80, 0.98], 0.035, 0.006, 5, S::EMBER); }
    // ---- the hip-bones
    for x in [1.0f32, -1.0] {
        let crest = [(Vec3::new(x * 1.24, 2.16, 0.40), 0.12), (Vec3::new(x * 1.40, 2.44, 0.84), 0.13), (Vec3::new(x * 1.50, 2.54, 1.34), 0.13), (Vec3::new(x * 1.42, 2.34, 1.84), 0.13), (Vec3::new(x * 1.26, 1.86, 2.04), 0.12), (Vec3::new(x * 1.20, 1.36, 1.86), 0.14)];
        k.gut(&crest, 8, bone);
        // the wing between the crest and the socket
        let c = up(-0.0, -R - 0.03);
        let ring = |a: f32, r: f32| c + Vec3::new(x * 1.20, a.to_radians().sin() * r, a.to_radians().cos() * r);
        let edge = [ring(120.0, 0.27), ring(92.0, 0.27), ring(64.0, 0.27), ring(36.0, 0.27), ring(8.0, 0.27), ring(-20.0, 0.27)];
        for i in 0..5 { k.quad([crest[i].0, edge[i], edge[i + 1], crest[i + 1].0], None, if (i + s.variant as usize) % 5 == 3 { S::PLATE_RUST } else { bone }); }
        let round: Vec<(Vec3, f32)> = (0..=12).map(|i| (ring(i as f32 * 30.0, 0.26), 0.075)).collect();
        k.gut(&round, 7, bone);
        // two legs, and the hole between them
        k.gut(&[(ring(150.0, 0.26), 0.12), (Vec3::new(x * 1.24, 1.06, 0.18), 0.13), (Vec3::new(x * 1.30, 0.60, -0.04), 0.095), (Vec3::new(x * 1.34, 0.30, -0.10), 0.12), (Vec3::new(x * 1.34, 0.0, -0.12), 0.17)], 8, bone);
        k.gut(&[(Vec3::new(x * 1.20, 1.40, 1.84), 0.13), (Vec3::new(x * 1.28, 0.90, 1.92), 0.10), (Vec3::new(x * 1.34, 0.42, 1.98), 0.11), (Vec3::new(x * 1.36, 0.0, 2.00), 0.17)], 8, bone);
        k.gut(&[(Vec3::new(x * 1.28, 0.62, -0.02), 0.085), (Vec3::new(x * 1.26, 0.46, 0.50), 0.070), (Vec3::new(x * 1.26, 0.50, 1.20), 0.070), (Vec3::new(x * 1.32, 0.60, 1.94), 0.080)], 7, bone);
        // posts that go on up from the wings and hold the girders
        k.gut(&[(Vec3::new(x * 1.50, 2.52, 1.36), 0.12), (Vec3::new(x * 1.62, 3.4, 1.66), 0.10), (Vec3::new(x * 1.46, 4.5, 1.62), 0.085), (Vec3::new(x * over::SIDE, 5.55, 1.20), 0.080)], 7, bone);
        k.tendons([x * 1.52, 2.50, 1.30], [x * 1.56, 3.4, 1.60], [x * 1.42, 4.5, 1.58], 3, 0.022, gum);
        k.beam([x * 1.34, 0.05, -0.30], [x * 1.34, 0.05, 2.20], 0.40, 0.10, S::PLATE_DARK);
    }
    k.beam([-1.2, 0.06, 1.98], [1.2, 0.06, 1.98], 0.24, 0.12, S::PLATE_DARK);
    k.beam([-1.2, 0.46, 1.96], [1.2, 0.46, 1.96], 0.10, 0.10, S::IRON);
    // ---- the lower roll, in a blanket; its ends are what they look like
    let ball = |k: &mut Bench, x: f32| { k.tube([x * 0.96, 0.0, 0.0], [x * 1.08, 0.0, 0.0], 0.11, 8, S::STEEL); k.lathe([x * 1.06, 0.0, 0.0], [x, 0.0, 0.0], &[[0.10, 0.0], [0.18, 0.05], [0.205, 0.12], [0.18, 0.20], [0.09, 0.245]], 10, bone); };
    k.part("roll.l", up(0.0, -R - 0.03).into(), |k| {
        k.tube([-0.98, 0.0, 0.0], [0.98, 0.0, 0.0], R, 16, S::HIDE).draw(F::Skin, |t, d| for _ in 0..34 { let (u, v) = (d.int(0, t.w - 1), d.int(0, t.h - 1)); for i in 0..d.int(3, 12) { for q in 0..d.int(1, 4) { t.lift(u + i, v + q, -1.4); } } });
        for x in [-0.86f32, -0.30, 0.28, 0.88] { k.tube([x - 0.03, 0.0, 0.0], [x + 0.03, 0.0, 0.0], R + 0.006, 16, S::WEBBING); }
        k.both(|k| { k.tube([0.98, 0.0, 0.0], [1.01, 0.0, 0.0], R * 1.06, 14, S::STEEL); });
        ball(k, 1.0);
        ball(k, -1.0);
    });
    // ---- the upper one, bright, in a yoke with two screws
    let yoke = k.part_r("yoke", NIP, [-45.0, 0.0, 0.0], |k| {
        for x in [1.0f32, -1.0] {
            k.cube([x * 1.18, R, 0.0], [0.22, 0.34, 0.36], S::BLACK_IRON).panel(F::Sides, 0.04);
            k.cube([x * 1.18, R + 0.20, 0.0], [0.26, 0.07, 0.28], S::STEEL);
        }
    });
    k.on(yoke, |k| {
        k.part("roll.u", [0.0, R, 0.0], |k| {
            k.tube([-0.98, 0.0, 0.0], [0.98, 0.0, 0.0], R, 16, S::STEEL).draw(F::Skin, |t, d| for _ in 0..26 { let (u, v) = (d.int(0, t.w - 1), d.int(0, t.h - 1)); for i in 0..d.int(4, 22) { t.lift(u, v + i, -1.6); } });
            k.both(|k| { k.tube([0.98, 0.0, 0.0], [1.02, 0.0, 0.0], R * 1.08, 14, bone); });
            k.cube([-0.70, R * 0.985, 0.0], [0.30, 0.03, 0.14], S::ENAMEL_RED);
            ball(k, 1.0);
            ball(k, -1.0);
        });
        for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
            k.part(["screw0", "screw1"][i], [x * 1.18, R + 0.20, 0.0], |k| { k.worm([0.0, 0.0, 0.0], [0.0, 0.66, 0.0], 0.062, 9.0, S::STEEL); k.tube([0.0, 0.62, 0.0], [0.0, 0.70, 0.0], 0.09, 6, S::BRASS); });
        }
    });
    // what the screws go through, and the rod that turns them both
    for x in [1.0f32, -1.0] {
        let p = up(0.0, R + 0.62) + Vec3::X * x * 1.18;
        k.cube_r(p.into(), [0.30, 0.13, 0.30], [-45.0, 0.0, 0.0], S::BLACK_IRON);
        k.gut(&[(p, 0.075), (p + Vec3::new(x * 0.10, 0.02, 0.22), 0.085), (Vec3::new(x * 1.26, 2.16, 0.40), 0.10)], 7, bone);
    }
    let rod = up(-0.12, R + 0.66);
    k.tube([-1.30, rod.y, rod.z], [1.30, rod.y, rod.z], 0.030, 7, S::STEEL);
    // ---- the hand wheel, for whoever stands there
    let hub = [-1.92f32, 1.50, -0.34];
    k.gut(&[(Vec3::new(hub[0], 0.0, 0.10), 0.16), (Vec3::new(hub[0], 0.5, 0.06), 0.09), (Vec3::new(hub[0] + 0.02, 1.1, 0.02), 0.085), (Vec3::new(hub[0], 1.50, 0.0), 0.12)], 8, if black { S::BLACK_IRON } else { S::GULLET });
    k.tube([hub[0], hub[1], -0.30], [hub[0], hub[1], 0.18], 0.055, 8, S::STEEL);
    k.gear([hub[0], hub[1], 0.16], [0.0, 0.0, 1.0], 0.17, 12, 0.03, 0.06, S::BRASS);
    k.beam([hub[0] + 0.12, hub[1] + 0.10, 0.12], [-1.30, rod.y, rod.z + 0.02], 0.05, 0.05, S::STEEL);
    k.part("wheel", hub, |k| {
        let rim: Vec<(Vec3, f32)> = (0..=16).map(|i| { let a = (i as f32 * 22.5).to_radians(); (Vec3::new(a.cos() * 0.44, a.sin() * 0.44, 0.0), 0.030) }).collect();
        k.gut(&rim, 6, S::BRASS);
        for i in 0..7 { let a = (i as f32 * 360.0 / 7.0).to_radians(); let p = |r: f32| Vec3::new(a.cos() * r, a.sin() * r, 0.0); k.gut(&[(p(0.06), 0.030), (p(0.30), 0.018), (p(0.44), 0.022), (p(0.54), 0.026), (p(0.60), 0.012)], 5, if i == 2 { S::STEEL } else { bone }); }
        k.lathe([0.0, 0.0, 0.05], [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.10, 0.06], [0.05, 0.11]], 8, S::BRASS);
    });
    // ---- the board: a washboard for a giant, with a blanket at the head of it
    let board = k.part_r("board", up(FOOT, -BED).into(), [45.0, 0.0, 0.0], |k| {
        k.cube([0.0, 1.14, 0.085], [0.86, 2.24, 0.05], S::PLATE_DARK);
        for i in 0..17 { let y = 0.10 + 0.105 * i as f32; k.tube([-0.40, y, 0.050], [0.40, y, 0.050], 0.030, 5, if i % 6 == 4 { S::RUSTED } else { S::STEEL }); }
        k.both(|k| { k.gut(&[(Vec3::new(0.46, 0.0, 0.05), 0.065), (Vec3::new(0.48, 0.7, 0.05), 0.048), (Vec3::new(0.48, 1.6, 0.05), 0.050), (Vec3::new(0.45, 2.22, 0.05), 0.075)], 7, bone); });
        k.cube([0.0, 2.02, 0.035], [0.80, 0.44, 0.07], S::HIDE);
        k.tube([-0.40, 2.22, 0.02], [0.40, 2.22, 0.02], 0.07, 8, S::HIDE);
        k.tube([-0.56, 0.0, 0.05], [0.56, 0.0, 0.05], 0.045, 8, S::STEEL);
        k.socket("in.1", [0.0, 2.25, -0.13], [0.0, -1.0, 0.0]);
    });
    for (i, x) in [0.60f32, -0.60].into_iter().enumerate() { k.ram_between(["tilt0", "tilt1"][i], 0, [x, 0.52, 1.96], board, [x * 0.76, 1.30, 0.11], 0.060, 0.92); }
    k.both(|k| { k.beam([0.56, up(FOOT, -BED - 0.05).y, up(FOOT, -BED - 0.05).z], [1.16, 1.36, 1.50], 0.09, 0.09, S::IRON); });
    // a sledge that goes along it: a step for the feet, four ribs with padded ends
    let sledge = k.on(board, |k| k.part("sledge", [0.0; 3], |k| {
        k.both(|k| { k.cube([0.405, 0.66, 0.012], [0.05, 1.30, 0.05], S::IRON); });
        k.cube([0.0, 0.98, 0.030], [0.84, 0.07, 0.03], S::IRON);
        k.cube([0.0, 1.24, 0.030], [0.84, 0.07, 0.03], S::IRON);
        k.cube([0.0, 0.04, 0.020], [0.84, 0.05, 0.04], S::IRON);
        k.part("step", [0.0, 0.045, 0.0], |k| { k.cube([0.0, 0.0, -0.13], [0.46, 0.03, 0.25], S::TREAD); k.tube([-0.25, 0.0, 0.0], [0.25, 0.0, 0.0], 0.022, 6, S::STEEL); });
        for (i, (x, y)) in [(0.405f32, 0.98f32), (-0.405, 0.98), (0.405, 1.24), (-0.405, 1.24)].into_iter().enumerate() {
            k.part(STRAP[i], [x, y, 0.0], |k| {
                let x = x.signum();
                k.tube([0.0, -0.05, 0.0], [0.0, 0.05, 0.0], 0.034, 7, S::STEEL);
                k.gut(&[(Vec3::ZERO, 0.032), (Vec3::new(x * 0.045, 0.0, -0.15), 0.034), (Vec3::new(-x * 0.06, -0.01, -0.29), 0.028), (Vec3::new(-x * 0.24, -0.02, -0.33), 0.022), (Vec3::new(-x * 0.31, -0.02, -0.31), 0.016)], 6, bone);
                k.cube_r([-x * 0.20, -0.02, -0.295], [0.20, 0.09, 0.035], [0.0, x * 8.0, 0.0], S::HIDE);
            });
        }
    }));
    let _ = sledge;
    if black { k.tube([-0.84, 3.52, 2.44], [0.84, 3.52, 2.44], 0.030, 6, S::LAMP_COLD); k.both(|k| { k.beam([0.86, 3.52, 2.44], [1.60, 3.40, 1.70], 0.05, 0.05, S::IRON); }); k.lamp([0.0, 3.46, 2.46], [0.55, 0.78, 1.0], 4.8); }
    // ---- the table before it
    k.within(glam::Affine3A::from_rotation_translation(lean(), NIP.into()), |k| {
        k.cube([0.0, -1.18, 0.075], [1.00, 1.66, 0.05], S::PLATE_DARK);
        k.both(|k| { k.gut(&[(Vec3::new(0.54, -0.34, 0.06), 0.060), (Vec3::new(0.56, -1.0, 0.06), 0.045), (Vec3::new(0.56, -1.6, 0.06), 0.048), (Vec3::new(0.53, -2.02, 0.05), 0.070)], 7, bone); });
        for i in 0..6 { k.part(SLAT[i], [0.0, -0.44, 0.040], |k| { k.tube([-0.49, 0.0, 0.0], [0.49, 0.0, 0.0], 0.017, 5, S::STEEL); }); }
        // the bar, the plate it becomes, and what is loose when it has been through
        k.part("bar", [0.0; 3], |k| { k.cube([0.0, 0.30, -0.02], [0.46, 0.60, 0.17], S::EMBER); });
        k.part("plate", [0.0; 3], |k| { k.cube([0.0, -0.62, 0.0], [0.78, 1.24, 0.020], S::STEEL).draw(F::All, |t, d| for _ in 0..20 { let (u, v) = (d.int(0, t.w - 1), d.int(0, t.h - 1)); for i in 0..d.int(2, 9) { t.lift(u + i, v, -1.0); } }); });
        for (i, n) in FLAT.into_iter().enumerate() {
            let arm = i < 2;
            k.part(n, [0.0; 3], |k| {
                let (l, w) = if arm { (0.27f32, 0.075f32) } else { (0.36, 0.10) };
                let mut c = |a: f32, b: f32, w: f32, m| { k.cube([(a + b) * 0.5, 0.0, 0.0], [b - a, w * 2.0, 0.020], m); };
                c(-l, -l * 0.05, w, S::SHELL);
                c(-l * 0.05, l * 0.03, w * 0.8, S::NEST);
                c(l * 0.03, l * 0.80, w * 0.9, S::SHELL);
                c(l * 0.80, l * 1.15, if arm { w * 1.2 } else { w * 1.3 }, if arm { S::SHELL } else { S::HIDE });
            });
        }
    });
    k.both(|k| { let p = up(-1.75, -0.08); k.beam([0.50, p.y, p.z], [0.54, 0.0, p.z + 0.10], 0.08, 0.08, S::IRON); let p = up(-0.75, -0.10); k.beam([0.50, p.y, p.z], [1.24, 0.70, 0.16], 0.07, 0.07, S::IRON); });
    k.stand([0.0, 0.0, up(-2.0, 0.0).z - 0.16], [1.30, 0.17, 0.22], S::PLATE_DARK).band(F::Sides, 0.02, 0.10, S::HAZARD);
    // ---- the airer: whoever is done hangs there until somebody comes for them
    let (a, b) = (peg(-1.4), peg(6.0));
    k.gut(&[(a + Vec3::new(0.0, -0.10, -0.02), 0.022), (a, 0.034), (a.lerp(b, 0.5) + Vec3::Y * 0.03, 0.030), (b, 0.036)], 7, bone);
    for q in [0.06f32, 0.94] { let p = a.lerp(b, q); k.gut(&[(p + Vec3::Y * 0.02, 0.035), (Vec3::new(p.x + 0.16, 1.2, p.z + 0.10), 0.030), (Vec3::new(p.x + 0.10, 0.0, p.z + 0.05), 0.050)], 6, bone); k.stand([p.x + 0.10, 0.0, p.z + 0.05], [0.42, 0.05, 0.20], S::IRON); }
    for i in 0..6 { leaf(k, i, peg(i as f32)); }
    k.socket("out.1", [peg(-1.0).x, 1.25, peg(-1.0).z], [1.0, 0.0, 0.0]);
    // ---- her hands: cream enamel, stained; the sleeves are rolled up
    k.bare = true;
    for (n, x) in [("left", 1.0f32), ("right", -1.0)] {
        k.stand([x * 1.30, 2.14, 0.44], [0.34, 0.12, 0.36], S::BLACK_IRON);
        let a = k.arm(n, [x * 1.30, 2.26, 0.44], [0.0, 0.0, 0.0], Size { upper: 1.36, fore: 1.28, heft: 0.17 }, Look::Clinic, Tool::Claw(4, 0.24));
        k.at_home(a, [-x * 0.48, 0.30, -0.36], [-x * 0.35, -0.85, -0.3]);
        let fore = k.arms[a].fore;
        k.on(fore, |k| { k.lathe([0.0, 0.18, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.125, 0.03], [0.110, 0.10], [0.130, 0.15], [0.105, 0.20]], 9, S::HIDE.dyed(0x9EA8BC, 0.7)); });
    }
    k.bare = false;
    match s.variant {
        1 => { k.cube_r([1.36, 1.70, 1.62], [0.05, 0.34, 0.46], [0.0, 0.0, 6.0], S::HAZARD); }
        2 => { k.beam([-1.60, 0.10, 0.60], [-1.36, 1.30, 0.70], 0.10, 0.06, S::WARNING); }
        _ => { k.cube_r([-1.44, 2.02, 1.30], [0.04, 0.30, 0.40], [0.0, 0.0, -8.0], S::STEEL); }
    }
    k.block([1.34, 0.0, 0.95], [0.6, 2.4, 2.6]);
    k.block([-1.34, 0.0, 0.95], [0.6, 2.4, 2.6]);
    k.block([0.0, 0.0, 0.7], [2.2, 1.6, 2.8]);
    k.block([2.40, 0.0, 0.40], [1.1, 2.1, 1.5]);
    over::build(k, IN - dock::DOCK[2]);
    dock::build(k, s);
}
/// Somebody who has been through: flat as a tray, on two pegs. Whoever it was, it is not known here.
fn leaf(k: &mut Bench, i: usize, at: Vec3) {
    let (cloth, hair) = [(S::ENAMEL_GREEN.rust(0.05, 4.0), S::COPPER), (S::HIDE, S::BLACK_IRON), (S::RUBBER.dyed(0x3A4A84, 0.8), S::BRASS), (S::ENAMEL_RED.rust(0.05, 4.0), S::IRON), (S::ENAMEL.rust(0.05, 4.0), S::HIDE), (S::PLATE_DARK, S::WARNING)][i % 6];
    let far = k.part(LEAF[i], at.into(), |k| {
        let shell = S::SHELL;
        for x in [-0.12f32, 0.12] { k.cube([x, 0.0, 0.0], [0.030, 0.10, 0.045], S::HIDE); }
        k.cube([0.0, -0.20, 0.0], [0.34, 0.33, 0.022], shell);
        k.cube([0.0, -0.075, -0.004], [0.41, 0.11, 0.030], hair);
        for x in [-0.19f32, 0.19] { k.cube([x, -0.21, 0.004], [0.055, 0.26 + 0.05 * (i % 3) as f32, 0.022], hair); }
        k.cube([0.0, -0.395, 0.0], [0.08, 0.08, 0.018], S::NEST);
        k.plate([0.0, -0.57, 0.0], &[[-0.17, 0.15], [0.17, 0.15], [0.12, -0.16], [-0.12, -0.16]], 0.026, cloth);
        let w = [0.27f32, 0.17, 0.30, 0.18, 0.24, 0.16][i % 6];
        k.plate([0.0, -0.93, 0.0], &[[-0.12, 0.20], [0.12, 0.20], [w, -0.20], [-w, -0.20]], 0.024, cloth);
        let up = i % 4 == 1;
        for x in [-1.0f32, 1.0] {
            if up { k.cube_r([x * 0.245, -0.30, 0.003], [0.07, 0.44, 0.018], [0.0, 0.0, -x * 8.0], shell); } else { k.cube_r([x * 0.225, -0.69, 0.003], [0.07, 0.50, 0.018], [0.0, 0.0, x * 9.0], shell); }
            if i != 3 || x > 0.0 { k.cube([x * 0.085, -1.34, 0.0], [0.09, 0.44, 0.018], shell); k.cube([x * 0.10, -1.58, 0.0], [0.13, 0.07, 0.020], cloth); }
        }
        k.cube([0.0, -0.315, -0.013], [0.07, 0.014, 0.006], S::OIL);
    });
    k.on(far, |k| k.part(EYES[i], [0.0, -0.215, -0.012], |k| { for x in [-0.075f32, 0.075] { k.cube([x, 0.0, 0.0], [0.055, 0.060, 0.010], S::LAMP_COLD); k.cube([x, 0.0, -0.005], [0.022, 0.030, 0.006], S::OIL); } }));
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let c = n.t.unwrap_or(n.run);
    idle::knows(rig, p, n, [[-1.4, 1.0, -1.35], [1.4, 1.9, -0.5]]);
    let near = since(n.clocks.near, 0.5, 1.4);
    // ---- the rolls run dry, now a little one way, now a long way the other
    let dry = c * 14.0 + 40.0 * (c * 0.23).sin();
    p.turn(rig.bone("roll.u"), Vec3::X, dry);
    p.turn(rig.bone("roll.l"), Vec3::X, -dry);
    let breath = (c * std::f32::consts::TAU / (BEAT * 4.0)).sin();
    p.slide(rig.bone("yoke"), Vec3::Y * (0.050 + 0.016 * breath));
    // (the wheel is given an eighth, and thinks better of it)
    let w = stir(c * 0.13, s ^ 3);
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    p.turn(rig.bone("wheel"), Vec3::Z, 45.0 * soft((w - 0.1) * 4.0));
    for (i, b) in SLAT.into_iter().enumerate() { let y = (dry.to_radians() * R + i as f32 * 0.27).rem_euclid(1.62); p.slide(rig.bone(b), Vec3::NEG_Y * y); }
    // ---- the board is never quite down
    p.turn(rig.bone("board"), Vec3::X, -1.2 - 1.0 * (c * 0.7).sin());
    for (i, b) in STRAP.into_iter().enumerate() { let x = [1.0f32, -1.0][i % 2]; p.turn(rig.bone(b), Vec3::Y, -x * (92.0 + 9.0 * stir(c * 0.5, s ^ (20 + i as u64)))); }
    let q = rig.bone("shade");
    p.turn(q, Vec3::X, stir(n.clock * 0.4, s ^ 6) * 4.0);
    p.turn(q, Vec3::Z, stir(n.clock * 0.33, s ^ 7) * 4.0);
    p.lamp[1] *= 0.75 + 0.25 * stir(n.clock * 3.1, s ^ 8);
    // ---- they hang there and look: at the next one, at the lamp; at you, all of them, one after another, and whoever hangs nearest hums
    let you = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -4.0));
    for i in 0..6 {
        let (b, e) = (rig.bone(LEAF[i]), rig.bone(EYES[i]));
        let q = s ^ (31 * i as u64 + 5);
        let k = since(n.clocks.near - 0.16 * i as f32, 0.35, 1.8);
        let at = peg(i as f32);
        let to = (-(you.x - at.x)).atan2(-(you.z - at.z)).to_degrees().clamp(-70.0, 70.0);
        p.turn(b, Vec3::Y, (-12.0 + stir(n.clock * 0.16, q) * 11.0) * (1.0 - k) + to * k);
        p.turn(b, Vec3::X, stir(n.clock * 0.42, q ^ 2) * 2.6 + if i == 1 { (n.clock * 31.0).sin() * 0.35 * soft((stir(n.clock * 0.2, q ^ 9) + 0.2) * 3.0) } else { 0.0 });
        // eyes: they shut, seldom, and slide to the side
        let every = 3.1 + 0.7 * i as f32;
        let u = (n.clock + i as f32 * 1.37).rem_euclid(every);
        let open = if u < 0.16 { 1.0 - (u / 0.16 * std::f32::consts::PI).sin() * 0.94 } else { 1.0 };
        p.grow[e as usize] *= Vec3::new(1.0, open.max(0.05), 1.0);
        p.slide(e, Vec3::new(stir(n.clock * 0.31, q ^ 4) * 0.018 * (1.0 - k), 0.0, 0.0));
    }
    if n.t.is_none() {
        for b in ["bar", "plate"].into_iter().chain(FLAT) { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
        idle::acts(rig, sp, p, n, "mangle", 11.0, &|q, i| act(q, rig, i));
        idle::notices(rig, sp, p, n, "mangle", &|q| notice(q, rig));
    }
    dock::habit(rig, p, n);
    let _ = near;
}
/// What her hands do when there is nothing in it.
fn act(s: &mut Score, rig: &Rig, _: u64) {
    let m = Hands::new(0.4, 0.2, 0.8);
    let (mut l, mut r) = (s.hand_at(rig.arm("left"), 0.3), s.hand_at(rig.arm("right"), 0.8));
    match s.dice.below(5) {
        0 => {
            // a cloth along the bright roll, from one end to the other
            let y = up(0.0, R * 2.0 + 0.07);
            s.point(&r, Way::Dir(Vec3::new(0.0, -H, H)), 0.6);
            s.open(&r, 0.3, 0.4, Ease::Soft);
            s.to(&mut r, Spot::At(y + Vec3::X * -0.75), 1.2, Ease::Soft);
            for i in 0..5 { let x = -0.75 + 0.34 * (i + 1) as f32; s.to(&mut r, Spot::At(y + Vec3::new(x, 0.03, 0.05 * if i % 2 == 0 { 1.0 } else { -1.0 })), 0.75, Ease::Soft); }
            s.home(&mut r, 1.4);
        }
        1 => {
            // a crease in the blanket is found, and smoothed, and looked at
            let b = rig.bone("board");
            let at = Spot::on(b, [0.10, 2.0, -0.06]);
            s.point(&l, Way::With(b, Vec3::Z), 0.6);
            s.to(&mut l, at.off([0.12, 0.0, -0.2]), 1.4, Ease::Soft);
            for i in 0..4 { s.to(&mut l, at.off([-0.16 + 0.10 * (i % 2) as f32, 0.10 - 0.07 * i as f32, 0.0]), 0.5, Ease::Soft); s.to(&mut l, at.off([0.16, 0.10 - 0.07 * i as f32, 0.0]), 0.6, Ease::Soft); }
            s.to(&mut l, at.off([0.1, 0.1, -0.3]), 0.6, Ease::Out);
            s.wait(&mut l, 0.7);
            s.home(&mut l, 1.5);
        }
        2 => {
            // one of them on the airer is turned a little, so that it sees something else
            let i = s.dice.int(0, 3) as usize;
            let b = rig.bone(LEAF[i]);
            let at = Spot::on(b, [-0.20, -0.36, -0.03]);
            s.point(&l, Way::Dir(Vec3::new(0.5, -0.3, 0.6)), 0.6);
            s.comes_near(&mut l, &m, at, Vec3::new(-0.6, 0.3, -0.6), 0.30);
            s.to(&mut l, at, 0.5, Ease::Soft);
            s.open(&l, 0.1, 0.2, Ease::Soft);
            let d = s.dice.sign() * s.dice.range(18.0, 34.0);
            s.go(b, Dof::RY, l.t + 0.2, 1.2, d, Ease::Soft);
            s.wait(&mut l, 1.5);
            s.open(&l, 0.8, 0.2, Ease::Out);
            s.go(b, Dof::RY, l.t + 1.0, 2.2, 0.0, Ease::Soft);
            s.home(&mut l, 1.4);
        }
        3 => {
            // the hands wash one another
            let mid = Vec3::new(0.0, 2.46, 0.14);
            s.point(&l, Way::Dir(Vec3::new(-1.0, -0.2, 0.0)), 0.6);
            s.point(&r, Way::Dir(Vec3::new(1.0, -0.2, 0.0)), 0.6);
            s.meet(&mut [&mut l, &mut r]);
            s.to(&mut l, Spot::At(mid + Vec3::X * 0.12), 1.0, Ease::Soft);
            s.to(&mut r, Spot::At(mid - Vec3::X * 0.12), 1.0, Ease::Soft);
            for i in 0..5 {
                let (a, b) = (0.05 * [1.0f32, -1.0][i % 2], 0.04 * [1.0f32, 0.0, -1.0][i % 3]);
                s.to(&mut l, Spot::At(mid + Vec3::new(0.05, a, b)), 0.55, Ease::Soft);
                s.to(&mut r, Spot::At(mid + Vec3::new(-0.05, -a, -b)), 0.55, Ease::Soft);
                s.open(&l, [0.1, 0.5][i % 2], 0.4, Ease::Soft);
                s.open(&r, [0.5, 0.1][i % 2], 0.4, Ease::Soft);
            }
            s.home(&mut l, 1.3);
            s.home(&mut r, 1.3);
        }
        _ => {
            // it is felt whether the roll is warm: the back of a finger, twice
            let y = up(0.0, R * 2.0 + 0.05);
            let x = s.dice.range(-0.5, 0.5);
            s.point(&l, Way::Dir(Vec3::new(0.0, -H, H)), 0.6);
            s.open(&l, 0.15, 0.4, Ease::Soft);
            s.to(&mut l, Spot::At(y + Vec3::new(x, 0.16, -0.16)), 1.2, Ease::Soft);
            for _ in 0..2 { s.to(&mut l, Spot::At(y + Vec3::X * x), 0.16, Ease::Soft); s.to(&mut l, Spot::At(y + Vec3::new(x, 0.12, -0.12)), 0.20, Ease::Out); s.wait(&mut l, 0.5); }
            s.open(&l, 0.8, 0.2, Ease::Snap);
            s.home(&mut l, 1.4);
        }
    }
}
/// You have come near: one hand comes out to the hem of your coat, and feels whether it has been ironed; the other wheels the lamp round.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you.near");
    let mut r = s.hand(rig.arm("right"));
    let mut l = s.hand_at(rig.arm("left"), 0.15);
    let at = Spot::on(you, [0.10, -0.10, 0.10]);
    s.point(&r, Way::To(Spot::on(rig.bone("you"), [0.0, -0.35, 0.0])), 0.4);
    s.open(&r, 1.0, 0.3, Ease::Out);
    s.to(&mut r, at.off([0.0, 0.10, 0.25]), 0.8, Ease::Soft);
    s.to(&mut r, at, 0.5, Ease::Stalk);
    for i in 0..5 { s.open(&r, if i % 2 == 0 { 0.10 } else { 0.42 }, 0.22, Ease::Soft); s.to(&mut r, at.off([0.02 * [1.0, -1.0][i % 2], 0.015, 0.0]), 0.34, Ease::Soft); }
    s.roll(&r, 60.0, 0.6, Ease::Soft);
    s.to(&mut r, at.off([-0.02, 0.14, 0.04]), 0.7, Ease::Soft);
    s.wait(&mut r, 1.6);
    s.open(&r, 0.9, 0.3, Ease::Out);
    s.roll(&r, 0.0, 0.5, Ease::Soft);
    s.to(&mut r, at.off([0.0, 0.05, 0.12]), 0.6, Ease::Soft);
    s.wait(&mut r, 2.6);
    s.point(&l, Way::To(Spot::on(rig.bone("you"), [0.0, 0.0, 0.0])), 0.5);
    s.to(&mut l, Spot::at([0.62, 2.05, -0.42]), 0.9, Ease::Soft);
    s.open(&l, 0.9, 0.3, Ease::Soft);
    for _ in 0..3 { s.to(&mut l, Spot::at([0.62, 2.09, -0.46]), 0.9, Ease::Soft); s.to(&mut l, Spot::at([0.62, 2.03, -0.40]), 0.9, Ease::Soft); }
    // (the board comes up a hand's breadth, to be ready)
    s.go(rig.bone("board"), Dof::RX, 0.2, 1.6, -14.0, Ease::Oil);
    for (i, b) in STRAP.into_iter().enumerate() { let x = [1.0f32, -1.0][i % 2]; s.go(rig.bone(b), Dof::RY, 0.5 + 0.1 * i as f32, 0.6, x * 26.0, Ease::Snap); }
    s.end(9.0);
}

/// Whoever lies on it: how far uphill their seat is, how thick they still are, and how far the rolls have turned.
struct Wash {
    k: f32,
    has: u8,
    s: f32,
    half: f32,
    turned: f32,
    screw: f32,
    sledge: f32,
    roll: [Id; 2],
    yoke: Id,
    wheel: Id,
    screws: [Id; 2],
    ride: Id,
}
impl Wash {
    fn of(s: &mut Score, rig: &Rig, j: &Job) -> Wash {
        let b = |n: &str| rig.bone(n);
        let w = Wash { k: (j.tall / 1.65).max(0.5), has: j.has, s: 0.0, half: 0.20, turned: 0.0, screw: 0.0, sledge: 0.0, roll: [b("roll.u"), b("roll.l")], yoke: b("yoke"), wheel: b("wheel"), screws: [b("screw0"), b("screw1")], ride: b("sledge") };
        for q in [w.roll[0], w.roll[1], w.yoke, w.wheel, b("board")] { s.mine(q); }
        for q in SLAT.into_iter().chain(STRAP) { s.mine(b(q)); }
        for (i, q) in STRAP.into_iter().enumerate() { s.set(b(q), Dof::RY, [-1.0f32, 1.0][i % 2] * 92.0); }
        for (i, q) in SLAT.into_iter().enumerate() { s.set(b(q), Dof::Y, -0.27 * i as f32); }
        for q in ["bar", "plate"].into_iter().chain(FLAT) { s.set(b(q), Dof::Size, -1.0); }
        s.set(w.yoke, Dof::Y, 0.05);
        w
    }
    /// The wheel is turned, and the bright roll stands so far off the other (half of it).
    fn sets(&mut self, s: &mut Score, t: f32, long: f32, half: f32, e: Ease) -> f32 {
        let turn = (half - self.half).abs().max(0.02) * 1500.0;
        self.screw += turn * (half - self.half).signum();
        s.go(self.wheel, Dof::RZ, t, long, self.screw * 0.7, e);
        for q in self.screws { s.go(q, Dof::RY, t, long, self.screw * 2.0, e); }
        self.half = half;
        s.hum(t, long, "arm.on.mill.ratchet", Spot::On(self.wheel, Vec3::ZERO), 0.6, 1.0);
        s.go(self.yoke, Dof::Y, t, long, half, e)
    }
    /// The rolls go round so far, in metres, forwards being down.
    fn rolls(&mut self, s: &mut Score, rig: &Rig, t: f32, long: f32, by: f32, e: Ease) {
        self.turned += by;
        let deg = (self.turned / R).to_degrees();
        s.go(self.roll[0], Dof::RX, t, long, deg, e);
        s.go(self.roll[1], Dof::RX, t, long, -deg, e);
        s.hum(t, long, "arm.on.mill.roll", Spot::At(NIP.into()), 0.6, 0.8 + by.abs() / long.max(0.1));
        for (i, q) in SLAT.into_iter().enumerate() {
            // (each goes round for itself: it is put back at the top when it has got to the bottom)
            let b = rig.bone(q);
            let (a, z) = (s.now(b, Dof::Y, t), by);
            let to = a - z;
            if to < -1.62 { s.go(b, Dof::Y, t, long * 0.5, -1.62, Ease::Line); s.go(b, Dof::Y, t + long * 0.5, 0.01, 0.0, Ease::Line); s.go(b, Dof::Y, t + long * 0.5 + 0.02, long * 0.5 - 0.02, to + 1.62, Ease::Line); } else if to > 0.0 { s.go(b, Dof::Y, t, long, 0.0, Ease::Line); s.go(b, Dof::Y, t + long + 0.001, 0.01, -1.62 + 0.27 * i as f32 * 0.2, Ease::Line); } else { s.go(b, Dof::Y, t, long, to, e); }
        }
    }
    /// They go with them. The sledge goes along as far as it can.
    fn moves(&mut self, s: &mut Score, rig: &Rig, t: f32, by: f32, pace: f32, e: Ease) -> f32 {
        let long = by.abs() / pace;
        self.s -= by;
        self.rolls(s, rig, t, long, by, e);
        s.seat(0, t, long, Spot::At(up(self.s, 0.0)), lean(), e);
        let to = (self.sledge - by).clamp(-0.86, 0.0);
        if (to - self.sledge).abs() > 1e-3 { s.go(self.ride, Dof::Y, t, long, to, e); self.sledge = to; }
        t + long
    }
    /// The sheet they have become goes somewhere: where their seat is then, and how it is turned.
    fn sheet_to(&self, s: &mut Score, t: f32, long: f32, seat: Vec3, turn: Quat, e: Ease) -> f32 {
        s.moves_room(0, t, long, Spot::At(seat - turn * Vec3::Y * self.s), turn, e)
    }
    fn limb(&self, p: Part) -> bool {
        self.has & p.bit() != 0
    }
    /// How far uphill whatever is between the rolls is from their seat: what is just being done.
    fn part(&self) -> f32 {
        -self.s / self.k
    }
}
fn straps(s: &mut Score, rig: &Rig, t: f32, shut: bool, which: &[usize]) -> f32 {
    let mut end = t;
    for (n, i) in which.iter().enumerate() {
        let x = [1.0f32, -1.0][i % 2];
        let q = t + n as f32 * 0.16;
        let e = if shut { *s.dice.pick(&[Ease::Snap, Ease::Oil, Ease::Hit]) } else { Ease::Soft };
        end = s.go(rig.bone(STRAP[*i]), Dof::RY, q, if shut { 0.55 } else { 0.7 }, if shut { x * 4.0 } else { -x * 96.0 }, e);
        s.sound(end, if shut { "arm.mill.clamp" } else { "arm.mill.unlatch" }, Spot::On(rig.bone(STRAP[*i]), Vec3::ZERO), 0.4, 1.1);
    }
    end
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let d = dock::Dock::of(rig);
    let o = Over::of(rig);
    let mut w = Wash::of(&mut s, rig, j);
    match j.option {
        2 => { s.set(d.frame, Dof::Size, -1.0); sheet(&mut s, rig, j, &mut w); return s.done(); }
        3 => { s.set(d.frame, Dof::Size, -1.0); limbs(&mut s, rig, j, &mut w); return s.done(); }
        _ => {}
    }
    if j.has & Part::Torso.bit() == 0 { s.set(d.frame, Dof::Size, -1.0); limbs(&mut s, rig, j, &mut w); return s.done(); }
    let m = Hands::new(j.cruel, 0.2, 1.0 - 0.15 * j.cruel);
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    let t = laid(&mut s, rig, j, &d, &o, &mut w, &m, &mut l, &mut r);
    let t = passes(&mut s, rig, j, &mut w, &m, &mut l, &mut r, t);
    if j.option == 0 { back_on_the_line(&mut s, rig, j, &d, &mut w, &m, &mut l, &mut r, t); } else { thinner(&mut s, rig, j, &mut w, &m, &mut l, &mut r, t); }
    s.done()
}

/// They are carried over the rolls and let down between the hands; the board comes up behind them; and they lie down with it. She tells them to let go everywhere, and it helps.
#[allow(clippy::too_many_arguments)]
fn laid(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, o: &Over, w: &mut Wash, m: &Hands, l: &mut Hand, r: &mut Hand) -> f32 {
    let (board, k) = (rig.bone("board"), w.k);
    let t = d.comes(s, rig, j);
    if j.awake { let q = s.dice.range(0.35, 0.8); s.say(t * q, Voice::Victim, "here"); }
    s.sees(0, 0.6, Some(Spot::at([0.0, 1.9, 0.4])));
    s.say(t * 0.95, Voice::Staff, "begin");
    w.sets(s, t * 0.4, 1.5, 0.10, Ease::Notch(4));
    let secs = s.dice.range(1.9, 2.5) + 0.5 * j.cruel;
    let t = o.carries(s, t + 0.2 + 0.6 * j.cruel, secs, IN - dock::DOCK[2], Ease::Oil);
    let deg = s.dice.range(2.0, 4.0);
    d.sways(s, t, deg);
    // ---- the board: up, nearly on its foot, until it has their back
    let raised = 72.0f32;
    s.go(board, Dof::RX, t - 1.6, 2.2, 45.0 - raised, Ease::Oil);
    s.hum(t - 1.6, 2.2, "arm.on.mill.ram", Spot::on(board, [0.0, 1.2, 0.1]), 0.5, 0.9);
    let foot = 0.12 + 0.772 * k;
    let on = Spot::on(board, [0.0, foot, -BED]);
    // (where that is while the board stands: they are let down until they are at that height)
    let high = up(FOOT, -BED).y + foot * raised.to_radians().sin() + BED * raised.to_radians().cos();
    let by = (dock::RAIL - super::hanger::SEAT - (k - 1.0) * 0.26 - high).max(0.0);
    // the hands take them by the shoulders meanwhile
    for (h, a, x) in [(&mut *l, J::ShoulderR, 1.0f32), (&mut *r, J::ShoulderL, -1.0)] {
        h.t = t - 1.2;
        let at = Spot::limb(a, [x * 0.03, 0.0, 0.0]);
        s.point(h, Way::Dir(Vec3::new(-x, -0.25, 0.1)), 0.5);
        s.open(h, 1.0, 0.4, Ease::Out);
        s.comes_near(h, m, at, Vec3::new(x, 0.3, -0.2), 0.30);
        s.to(h, at.off([x * 0.05, 0.0, 0.0]), 0.5, Ease::Soft);
        s.open(h, 0.35, 0.3, Ease::Soft);
    }
    let t = d.lowers(s, t + 0.2, 1.4 + 0.4 * j.cruel, by);
    let t = t.max(l.t).max(r.t);
    s.say(t - 0.4, Voice::Staff, "lean");
    s.sees(0, t - 0.5, Some(Spot::at([0.0, 4.6, 0.6])));
    // ---- the frame lets go of them, and the ribs draw them back against it
    let mut end = t;
    let mut order = [J::AnkleL, J::AnkleR, J::WristL, J::WristR];
    s.dice.shuffle(&mut order);
    for (i, a) in order.into_iter().enumerate() {
        let q = t + 0.1 + 0.17 * i as f32;
        d.lets_go(s, a, q);
        let was = Spot::On(match a { J::WristL => d.cuffs[0], J::WristR => d.cuffs[1], J::AnkleL => d.loops[0], _ => d.loops[1] }, Vec3::ZERO);
        s.pin(0, a, q, 0.18, was, 0.0, Ease::Out);
        end = end.max(q + 0.18);
    }
    // whoever is kind has them come back slowly; whoever is not lets them fall the last of it
    let back = if j.cruel < 0.6 { 0.9 } else { 0.42 };
    s.seat(0, end - 0.2, back, on, Quat::IDENTITY, if j.cruel < 0.6 { Ease::Soft } else { Ease::Hit });
    if j.cruel >= 0.6 { s.sound(end - 0.2 + back, "arm.mill.drop", on, 0.7, 0.7); s.cue(end - 0.2 + back, What::Hurt(0.25)); s.cue(end - 0.2 + back, What::Jolt(0.08)); }
    let t = end - 0.2 + back;
    let shut = straps(s, rig, t - 0.35, true, &[0, 1, 2, 3]);
    let away = d.lowers(s, end + 0.15, 1.0, 0.0);
    let away = o.carries(s, away + 0.1, 1.9, 0.0, Ease::Oil);
    d.sends_off(s, away + 0.1);
    for (i, a) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { let x = [-0.10f32, 0.10][i]; s.pin(0, a, t, 0.4, Spot::limb(J::Seat, [x * k, -0.688 * k, 0.012]), 0.92, Ease::Soft); }
    // ---- and it lies down with them
    let secs = s.dice.range(1.7, 2.6);
    let t = s.go(board, Dof::RX, shut + 0.1, secs, 0.0, *s.dice.clone().pick(&[Ease::Oil, Ease::Soft, Ease::Notch(2)]));
    s.hum(shut + 0.1, secs, "arm.on.mill.ram", Spot::on(board, [0.0, 1.2, 0.1]), 0.5, 0.8);
    s.fight(0, shut, 0.8, if j.awake { 0.15 + 0.5 * j.fight } else { 0.0 });
    if j.awake { s.say(shut + 0.9, Voice::Victim, "lying"); }
    w.s = FOOT + foot;
    s.seat(0, t, 0.05, Spot::At(up(w.s, 0.0)), lean(), Ease::Line);
    l.t = t - 0.4;
    r.t = t - 0.2;
    // ---- straightened: arms beside them or over their head; hair; hem. Nothing may lie double
    let over_head = s.dice.chance(0.45);
    let first = s.dice.below(2);
    if j.awake || s.dice.chance(0.5) { s.say(t + 0.2, Voice::Staff, "still"); }
    let elbow = if s.dice.chance(0.25 + 0.35 * j.fight) { s.dice.below(2) } else { 9 };
    for n in [first, 1 - first] {
        let x = [-1.0f32, 1.0][n];
        let (a, e, q) = ([J::WristL, J::WristR][n], [J::ElbowL, J::ElbowR][n], [Part::ArmL, Part::ArmR][n]);
        let h = if n == 0 { &mut *r } else { &mut *l };
        let to = if over_head { Spot::limb(J::Seat, [x * 0.17 * k, 0.79 * k, 0.0]) } else { Spot::limb(J::Seat, [x * 0.285 * k, 0.00, -0.01]) };
        if !w.limb(q) { continue; }
        let at = Spot::limb(a, [0.0, 0.0, -0.02]);
        s.point(h, Way::With(board, Vec3::new(0.0, 0.0, 1.0)), 0.5);
        s.comes_near(h, m, at, Vec3::new(0.0, 0.0, -1.0), 0.20);
        s.to(h, at, 0.3, Ease::Soft);
        s.open(h, 0.12, 0.25, Ease::Soft);
        s.wait(h, 0.2);
        let secs = s.dice.range(0.6, 1.0);
        s.pin(0, a, h.t, secs, to, 0.94, Ease::Soft);
        s.wait(h, secs);
        s.sound(h.t, "arm.mill.tap", at, 0.3, 0.8);
        if n == elbow {
            // (an elbow stands up; it is laid flat with one finger)
            let t = h.t + 0.15;
            s.pin(0, e, t, 0.22, Spot::limb(J::Seat, [x * 0.30 * k, 0.22 * k, -0.26]), 0.9, Ease::Snap);
            s.open(h, 0.9, 0.2, Ease::Snap);
            s.to(h, Spot::limb(e, [0.0, 0.0, -0.30]), 0.55, Ease::Soft);
            s.wait(h, 0.4 + 0.5 * j.cruel);
            s.say(h.t - 0.3, Voice::Staff, "elbow");
            s.open(h, 0.05, 0.2, Ease::Soft);
            s.to(h, Spot::limb(e, [0.0, 0.0, -0.05]), 0.4, Ease::Soft);
            s.pin(0, e, h.t, 0.7, Spot::limb(J::Seat, [x * 0.28 * k, 0.16 * k, 0.0]), 0.8, Ease::Soft);
            s.wait(h, 0.8);
            s.pin(0, e, h.t, 0.2, Spot::limb(J::Seat, [x * 0.28 * k, 0.16 * k, 0.0]), 0.0, Ease::Soft);
        }
        s.open(h, 0.6, 0.25, Ease::Out);
        s.to(h, at.off([0.0, 0.0, -0.16]), 0.3, Ease::Out);
    }
    s.meet(&mut [l, r]);
    let hair = s.dice.below(2) == 0;
    {
        let h: &mut Hand = if hair { &mut *l } else { &mut *r };
        let at = if w.limb(Part::Head) { Spot::limb(J::Head, [if hair { 0.12 } else { -0.12 }, 0.10, -0.16]) } else { Spot::limb(J::Chest, [0.0, 0.05, -0.13]) };
        s.point(h, Way::With(board, Vec3::new(0.0, -0.3, 1.0)), 0.4);
        s.wipes_up(h, m, at, Vec3::new(0.0, 0.2, -1.0));
        s.say(h.t - 0.8, Voice::Staff, "hair");
    }
    let t = s.meet(&mut [l, r]);
    let t = if j.at != Vec3::ZERO && s.dice.chance(0.15 + 0.30 * j.cruel) { s.turns_to_you(&mut [&mut *l, &mut *r], j.at).max(t) } else { t };
    // the wheel, a turn or two: she looks at how thick they are, and then at the gap
    let half = 0.045 * k.min(1.2);
    let long = s.dice.range(1.1, 1.8);
    w.sets(s, t - 1.0, long, half, Ease::Notch(5));
    let deep = 0.215 * k;
    let t = t - 1.0 + long;
    s.chamber(0, t, Spot::At(NIP.into()), lean(), [1.4, 3.2, deep]);
    s.wall(0, 2, t, 0.01, half, Ease::Line);
    s.rolls(0, 0.0, 0.52, 0.0);
    t + 0.1
}

/// Through, for the first time. This is where they get thinner; and where whoever likes it stops, and goes back over a crease.
#[allow(clippy::too_many_arguments)]
fn passes(s: &mut Score, rig: &Rig, j: &Job, w: &mut Wash, m: &Hands, l: &mut Hand, r: &mut Hand, t: f32) -> f32 {
    let k = w.k;
    let board = rig.bone("board");
    let pace = 0.23 - 0.10 * j.cruel;
    s.say(t, Voice::Staff, "in");
    s.lamp(0, t, 1.0, 1.15);
    s.go(rig.bone("step"), Dof::RX, t + 0.2, 0.6, -84.0, Ease::Soft);
    let through = -(FOOT + 0.02 + if w.limb(Part::Head) { 0.88 } else { 0.46 } * k);
    let all = w.s - through;
    // ---- one hand stays with them. If she is kind it holds theirs, for as long as there is one to hold
    let kind = j.cruel < 0.5;
    let side = if w.limb(Part::ArmL) { 0 } else { 1 };
    let (near, far): (&mut Hand, &mut Hand) = if side == 0 { (&mut *r, &mut *l) } else { (&mut *l, &mut *r) };
    let has_hand = w.limb(Part::ArmL) || w.limb(Part::ArmR);
    near.t = near.t.max(t - 0.6);
    far.t = far.t.max(t - 0.4);
    let theirs = if has_hand { Spot::limb([J::HandL, J::HandR][side], [0.0, 0.0, -0.05]) } else { Spot::limb(J::Chest, [0.0, 0.0, -0.13]) };
    s.point(near, Way::With(board, Vec3::new(0.0, -0.2, 1.0)), 0.5);
    s.to(near, if kind { theirs } else { Spot::limb(J::Chest, [0.0, 0.02, -0.14]) }, 0.8, Ease::Soft);
    s.open(near, if kind { 0.15 } else { 0.7 }, 0.3, Ease::Soft);
    // the other smooths before the rolls what comes to them
    let mut hold = true;
    let crease = if s.dice.chance(0.25 + 0.45 * j.cruel) { s.dice.range(0.28, 0.52) } else { 9.0 };
    let tight = if s.dice.chance(0.22) { s.dice.range(0.40, 0.62) } else { 9.0 };
    let looks = if j.cruel > 0.55 { s.dice.range(0.55, 0.72) } else { 9.0 };
    let (mut creased, mut tightened, mut looked, mut said, mut freed) = (false, false, false, 0, 0);
    let mut t = t + 0.5;
    let t0 = t;
    let mut n = 0;
    while w.s > through + 0.004 {
        let u = w.part();
        let done = 1.0 - (w.s - through) / all;
        n += 1;
        // ---- a crease: back with them, it is smoothed, and again
        if done > crease && !creased {
            creased = true;
            let by = s.dice.range(0.22, 0.42) * k;
            s.say(t + 0.1, Voice::Staff, "crease");
            let was = t;
            let e = w.moves(s, rig, t + 0.3, -by, 0.30, Ease::Oil);
            s.nip(0, was + 0.3, e - was - 0.3, by, Ease::Oil);
            let at = Spot::At(up(0.42, 0.10));
            far.t = far.t.max(e - 0.5);
            s.point(far, Way::With(board, Vec3::Z), 0.3);
            s.wipes_up(far, m, at, Vec3::new(0.0, H, -H));
            if j.awake { s.say(e + 0.3, Voice::Victim, "again"); }
            let go = far.t + 0.1;
            let e = w.moves(s, rig, go, by, pace * 1.6, Ease::Oil);
            s.nip(0, go, e - go, 0.0, Ease::Oil);
            t = e;
            continue;
        }
        // ---- the wheel has gone a little too far: it stands still and steams, until she gives it an eighth back
        if done > tight && !tightened {
            tightened = true;
            s.sound(t, "arm.mill.slip", Spot::At(NIP.into()), 0.9, 0.5);
            s.hum_to(t, 1.4, "arm.on.mill.strain", Spot::At(NIP.into()), [0.4, 1.0], [0.9, 0.6]);
            s.fx(t + 0.2, 2.2, Fx::Steam, Spot::At(up(0.10, 0.06)), [0.0, 1.0, -0.6], 1.6);
            s.cue(t + 0.6, What::Hurt(0.6));
            s.say(t + 0.7, Voice::Staff, "tight");
            let h = w.half;
            w.sets(s, t + 1.3, 0.5, h + 0.022, Ease::Notch(2));
            w.sets(s, t + 2.6, 1.0, h, Ease::Soft);
            t += 2.0;
            continue;
        }
        // ---- half of them is flat, and she stops to look: which half would you rather be?
        if done > looks && !looked {
            looked = true;
            far.t = far.t.max(t + 0.2);
            s.point(far, Way::To(Spot::At(up(-0.8, 0.0))), 0.4);
            s.to(far, Spot::At(up(-0.75, 0.32)) , 0.9, Ease::Soft);
            s.wait(far, 0.3);
            let lift = Spot::At(up(-0.75, 0.05));
            for _ in 0..2 { s.to(far, lift, 0.12, Ease::Hit); s.sound(far.t, "arm.mill.tin", lift, 0.5, 1.2); s.to(far, Spot::At(up(-0.75, 0.16)), 0.18, Ease::Out); }
            s.say(t + 0.8, Voice::Staff, "look");
            if j.awake { s.say(t + 3.0, Voice::Victim, "half"); }
            s.sees(0, t + 0.6, Some(Spot::At(up(-0.6, 0.3))));
            t += 3.4 + 1.6 * j.cruel;
            s.home(far, 1.0);
            continue;
        }
        let one = s.dice.range(0.16, 0.30).min(w.s - through);
        let slow = if (0.35..0.80).contains(&u) { 1.15 } else { 1.0 };
        let was = t;
        t = w.moves(s, rig, t, one, pace * slow * s.dice.clone().range(0.9, 1.1), Ease::Line);
        // the rolls have what the ribs were holding
        while freed < 2 && u > [-0.16, 0.14][freed] - 0.10 { straps(s, rig, was, false, &[freed * 2, freed * 2 + 1]); freed += 1; }
        if u > -0.80 {
            let at = Spot::At(up(0.16, 0.08) + Vec3::X * s.dice.range(-0.25, 0.25));
            if n % 2 == 0 { s.fx(was, 0.6, Fx::Steam, at, [0.0, 1.0, -0.7], 0.5); }
            if s.dice.chance(0.35) { s.fx(was, 0.7, Fx::Oil, Spot::At(up(0.06, 0.02) + Vec3::X * s.dice.clone().range(-0.3, 0.3)), [0.2, -0.3, -0.6], 0.7); }
            s.cue(was + 0.2, What::Hurt(0.18));
            if s.dice.chance(0.5) { s.sound(was + 0.2, "arm.mill.crease", at, 0.5, s.dice.clone().range(0.8, 1.2)); }
        }
        if j.awake {
            if said == 0 && u > -0.62 { said = 1; s.say(was, Voice::Victim, "toes"); s.fight(0, was, 0.3, (0.4 + 0.6 * j.fight).min(1.0)); s.sees(0, was, Some(Spot::At(up(0.1, 0.3)))); }
            if said == 1 && u > -0.18 { said = 2; if creased || looked { s.say(was, Voice::Victim, "breath"); } else { s.say(was, Voice::Victim, "half"); } s.sees(0, was, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.9, 3.0, 0.1]) })); }
            if said == 2 && u > 0.26 { said = 3; let hum = s.dice.chance(0.4); s.say(was, if hum { Voice::Victim } else { Voice::Staff }, if hum { "humming" } else { "nearly" }); s.sees(0, was, Some(Spot::On(rig.arms[near.arm].tool, Vec3::ZERO))); s.fight(0, was, 0.8, 0.06); }
        }
        // the hand lets go when the rolls have come to it
        if hold && u > if kind { if s.pinned(0, J::WristL).is_some() && has_hand { -0.10 } else { 0.10 } } else { 0.10 } {
            hold = false;
            near.t = near.t.max(was);
            s.open(near, 0.9, 0.3, Ease::Out);
            s.to(near, Spot::limb(J::Head, [0.0, 0.10, -0.34]), 0.7, Ease::Soft);
            if kind {
                // (and is laid on their forehead)
                s.to(near, Spot::limb(J::Head, [0.0, 0.13, -0.19]), 0.5, Ease::Soft);
                s.open(near, 0.25, 0.3, Ease::Soft);
                s.wait(near, 0.8);
            }
            s.home(near, 1.1);
        }
    }
    s.hum(t0, t - t0, "arm.on.mill.song", Spot::at([-0.6, 2.3, 0.2]), 0.25 + 0.3 * (1.0 - j.cruel), 1.0);
    // ---- and there they are. The face comes out under the roll and lies there, and nothing happens; and then it opens its eyes
    if w.limb(Part::Head) && j.awake {
        for e in 0..2 { s.lid(0, e, t - 1.2, 0.3, Some(0.0)); s.lid(0, e, t + 0.8 + 0.12 * e as f32, 0.35, Some(1.1)); s.lid(0, e, t + 1.9, 0.10, Some(0.0)); s.lid(0, e, t + 2.05, 0.12, Some(1.0)); s.lid(0, e, t + 2.8, 0.3, None); }
    }
    s.fight(0, t - 0.5, 0.4, 0.0);
    s.fight(0, t + 1.0, 0.8, if j.awake { 0.12 } else { 0.0 });
    s.nip(0, t + 0.1, 0.1, 9.0, Ease::Line);
    s.deed(t, Deed::Crush(0.40));
    s.sees(0, t + 0.6, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.0, 1.6, -3.5]) }));
    s.go(w.ride, Dof::Y, t, 1.6, 0.0, Ease::Oil);
    s.go(rig.bone("step"), Dof::RX, t + 1.4, 0.5, 0.0, Ease::Soft);
    w.sledge = 0.0;
    s.meet(&mut [l, r]);
    l.t = l.t.max(t);
    r.t = r.t.max(t);
    t + 2.4 + 0.8 * j.cruel
}

/// Her two hands take the sheet by its upper corners, or by its shoulders if it ends there.
fn takes_corners(s: &mut Score, w: &Wash, m: &Hands, l: &mut Hand, r: &mut Hand, t: f32) -> f32 {
    let head = w.limb(Part::Head);
    for (h, x) in [(&mut *l, 1.0f32), (&mut *r, -1.0)] {
        h.t = h.t.max(t);
        let at = if head { Spot::limb(J::Head, [x * 0.17 * w.k, 0.11 * w.k, 0.0]) } else { Spot::limb(J::Chest, [x * 0.16 * w.k, 0.10 * w.k, 0.0]) };
        s.point(h, Way::Dir(Vec3::new(-x * 0.7, -0.5, 0.35)), 0.5);
        s.open(h, 1.0, 0.3, Ease::Out);
        s.comes_near(h, m, at, Vec3::new(x * 0.8, 0.5, -0.5), 0.22);
        s.to(h, at, 0.35, Ease::Soft);
        s.open(h, 0.05, 0.2, Ease::Snap);
        s.wait(h, 0.2);
    }
    let t = s.meet(&mut [l, r]);
    s.sound(t, "arm.mill.tin", Spot::limb(J::Chest, [0.0; 3]), 0.5, 0.9);
    t
}
/// Shaken, as one shakes a cloth: it wobbles, and rings.
fn shaken(s: &mut Score, w: &Wash, t: f32, at: Vec3, yaw: f32, times: i32) -> f32 {
    let mut t = t;
    for i in 0..times {
        let a = [1.0f32, -1.0][(i % 2) as usize] * (13.0 - 2.5 * i as f32).max(3.0);
        t = w.sheet_to(s, t, 0.26, at + Vec3::Y * 0.05 * (i % 2) as f32, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(a.to_radians()) * Quat::from_rotation_z((a * 0.35).to_radians()), Ease::Soft);
        if i % 2 == 0 { s.sound(t, "arm.mill.tin", Spot::At(at), 0.8 - 0.1 * i as f32, s.dice.clone().range(0.8, 1.1)); }
        s.cue(t, What::Hurt(0.05));
    }
    t
}

/// Once: stiff, but it bends. They are hung up again where they came from.
#[allow(clippy::too_many_arguments)]
fn back_on_the_line(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, w: &mut Wash, m: &Hands, l: &mut Hand, r: &mut Hand, t: f32) {
    let k = w.k;
    s.say(t - 0.6, Voice::Staff, "once");
    if j.awake { s.say(t + 0.9, Voice::Victim, "flat"); }
    let t = takes_corners(s, w, m, l, r, t);
    let yaw = 0.0;
    let hold = Vec3::new(0.0, 0.40 + 0.772 * k, -0.62);
    let t = w.sheet_to(s, t, 1.1, hold, Quat::from_rotation_y(yaw), Ease::Soft);
    let n = s.dice.int(3, 5);
    let t = shaken(s, w, t, hold, yaw, n);
    let t = w.sheet_to(s, t, 0.5, hold, Quat::from_rotation_y(yaw), Ease::Soft);
    // a frame comes round for them again
    s.go(d.frame, Dof::X, t - 3.2, 0.01, 1.4, Ease::Line);
    s.go(d.frame, Dof::RY, t - 3.2, 0.01, 90.0, Ease::Line);
    s.go(d.frame, Dof::Size, t - 3.1, 0.01, 0.0, Ease::Line);
    s.go(d.frame, Dof::X, t - 3.0, 1.6, 0.0, Ease::Oil);
    s.go(d.frame, Dof::RY, t - 1.8, 1.0, 0.0, Ease::Soft);
    s.hum(t - 3.0, 1.6, "arm.on.mill.rail", Spot::On(d.frame, Vec3::ZERO), 0.4, 1.0);
    let seat = dock::RAIL - super::hanger::SEAT - (k - 1.0) * 0.26;
    let by = (seat - hold.y - 0.10).clamp(0.2, dock::DROP);
    let q = d.lowers(s, t - 1.3, 1.6, by);
    let t = q.max(t);
    let off = Vec3::new(0.0, -(super::hanger::SEAT - 0.32) - (k - 1.0) * 0.26 - w.s, 0.0);
    s.moves_room(0, t, 0.7, Spot::On(d.swing, off), Quat::IDENTITY, Ease::Oil);
    let e = d.takes_back(s, rig, j, t, 0.7);
    // (what was arms goes up into the cuffs, stiffly)
    for h in [&mut *l, &mut *r] { h.t = h.t.max(e - 0.2); s.open(h, 1.0, 0.25, Ease::Out); s.wait(h, 0.2); let x = if h.arm == rig.arm("left") { 0.7 } else { -0.7 }; s.to(h, Spot::at([x, 2.0, -0.2]), 0.7, Ease::Soft); s.home(h, 1.0); }
    if j.awake { s.say(e + 0.3, Voice::Victim, "bends"); }
    s.sound(e + 0.5, "arm.mill.clip", Spot::On(d.swing, Vec3::ZERO), 0.8, 1.0);
    w.sets(s, e, 1.6, 0.05, Ease::Notch(3));
    d.goes(s, e + 0.4);
}

/// And twice more; between them the wheel is turned, and she looks. Then they are lifted off by two corners, and hung up with the others.
#[allow(clippy::too_many_arguments)]
fn thinner(s: &mut Score, rig: &Rig, j: &Job, w: &mut Wash, m: &Hands, l: &mut Hand, r: &mut Hand, t: f32) {
    let k = w.k;
    let mut t = t;
    let pace = 0.42 - 0.12 * j.cruel;
    if j.awake { s.say(t - 0.7, Voice::Victim, "flat"); }
    let halves = [0.022, 0.0125];
    let top = FOOT + 0.10 + 0.772 * k;
    let bottom = w.s;
    for (n, half) in halves.into_iter().enumerate() {
        // ---- the wheel, and a finger along the edge
        s.say(t, Voice::Staff, if n == 0 { "wheel" } else { "again" });
        w.sets(s, t + 0.3, 1.4, half, Ease::Notch(6));
        let h: &mut Hand = if s.dice.chance(0.5) { &mut *l } else { &mut *r };
        h.t = h.t.max(t);
        let at = Spot::At(if n == 0 { up(-1.0, 0.06) } else { up(1.0, 0.06) });
        s.point(h, Way::Dir(Vec3::new(0.0, -H, H)), 0.4);
        s.wipes_up(h, m, at, Vec3::new(0.0, H, -H));
        s.home(h, 0.9);
        t = (t + 1.8).max(h.t - 0.8) + s.dice.range(0.0, 1.2) * j.cruel;
        // up the first time, and down again the second
        let by = if n == 0 { bottom - top } else { top - bottom };
        let was = t;
        let long = by.abs() / pace;
        // (it curls: back a little, and over it again)
        if s.dice.chance(0.25) {
            let one = by * 0.4;
            t = w.moves(s, rig, t, one, pace, Ease::Soft);
            s.say(t, Voice::Staff, "curls");
            t = w.moves(s, rig, t + 0.3, -one * 0.6, pace, Ease::Soft);
            let left = by - one * 0.4;
            t = w.moves(s, rig, t + 0.2, left, pace, Ease::Oil);
        } else {
            t = w.moves(s, rig, t, by, pace, *s.dice.clone().pick(&[Ease::Oil, Ease::Soft]));
        }
        s.wall(0, 2, was, long, half, Ease::Line);
        s.fx(was + 0.3, long * 0.7, Fx::Steam, Spot::At(up(0.08, 0.05)), [0.0, 1.0, -0.8], 0.8);
        s.hum(was, t - was, "arm.on.mill.song", Spot::at([-0.6, 2.3, 0.2]), 0.3, 1.0);
        s.cue(was + long * 0.5, What::Hurt(0.35));
        s.deed(t, Deed::Crush([0.70, 1.0][n]));
        if j.awake { s.say(t + 0.4, Voice::Victim, if n == 0 { "humming" } else { "thin" }); }
        s.sees(0, t, Some(if n == 0 { Spot::at([0.86, 2.9, 0.16]) } else if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.0, 1.6, -3.5]) }));
        t += 0.7 + 0.8 * j.cruel;
    }
    // ---- off the table by two corners; shaken; held against the light; and up with the others
    let t = takes_corners(s, w, m, l, r, t);
    let hold = Vec3::new(0.0, 0.42 + 0.772 * k, -0.66);
    let t = w.sheet_to(s, t, 1.1, hold, Quat::IDENTITY, Ease::Soft);
    let n = s.dice.int(4, 6);
    let t = shaken(s, w, t, hold, 0.0, n);
    s.say(t, Voice::Staff, "hang");
    s.sees(0, t, Some(Spot::On(rig.bone(LEAF[0]), Vec3::new(0.0, -0.2, 0.0))));
    // (against the lamp, turned round once: is there a thin place?)
    let light = Vec3::new(0.10, 0.62 + 0.772 * k, -0.50);
    let t = w.sheet_to(s, t, 0.8, light, Quat::from_rotation_y(0.5), Ease::Soft);
    let t = w.sheet_to(s, t + 0.4 + 0.8 * j.cruel, 0.9, light, Quat::from_rotation_y(-0.45), Ease::Soft);
    // (the peg is beyond the reach of the one: the other hangs them up by itself)
    r.t = r.t.max(t + 0.1);
    s.open(r, 1.0, 0.25, Ease::Out);
    s.wait(r, 0.2);
    s.home(r, 1.2);
    let p = peg(-1.0);
    let last = Vec3::new(p.x, p.y - 0.03 - if w.limb(Part::Head) { 0.88 } else { 0.46 } * k, p.z);
    let t = w.sheet_to(s, t + 0.2, 0.9, last + Vec3::new(-0.35, 0.10, -0.12), Quat::from_rotation_y(-0.35), Ease::Soft);
    let t = w.sheet_to(s, t, 0.7, last, Quat::from_rotation_y(-0.20), Ease::Soft);
    s.sound(t, "arm.mill.latch", Spot::At(p), 0.5, 1.5);
    s.sound(t + 0.3, "arm.mill.latch", Spot::At(p), 0.5, 1.6);
    l.t = l.t.max(t + 0.15);
    s.open(l, 1.0, 0.2, Ease::Out);
    s.wait(l, 0.15);
    s.to(l, Spot::At(p + Vec3::new(-0.42, 0.08, 0.05)), 0.5, Ease::Soft);
    let t = w.sheet_to(s, t + 0.5, 0.7, last, Quat::from_rotation_y(-0.02) * Quat::from_rotation_x(0.05), Ease::Soft);
    let t = w.sheet_to(s, t, 0.8, last, Quat::from_rotation_y(-0.12) * Quat::from_rotation_x(-0.03), Ease::Soft);
    if j.awake { s.say(t - 0.6, Voice::Victim, "hung"); s.say(t + 0.6, Voice::Watcher, "leaf"); }
    // a pat, on the way back
    s.to(l, Spot::limb(J::Head, [0.0, -0.05, -0.12]), 0.5, Ease::Soft);
    s.to(l, Spot::limb(J::Head, [0.0, -0.05, -0.04]), 0.15, Ease::Soft);
    s.to(l, Spot::limb(J::Head, [0.0, -0.05, -0.16]), 0.25, Ease::Out);
    s.home(l, 1.0);
    w.sets(s, t, 1.6, 0.05, Ease::Notch(3));
    let t = r.t.max(l.t).max(t + 1.7);
    s.sound(t - 0.4, "arm.mill.clip", Spot::At(p), 0.8, 1.0);
    s.deed(t, Deed::Pass(1));
    s.end(t + 0.05);
}

/// A bar from the forge comes down the board, white, and goes away as a plate.
fn sheet(s: &mut Score, rig: &Rig, j: &Job, w: &mut Wash) {
    let (bar, plate) = (rig.bone("bar"), rig.bone("plate"));
    let m = Hands::new(j.cruel, 0.2, 1.0);
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    let t = s.dice.range(0.2, 0.8);
    w.sets(s, t, 1.2, 0.075, Ease::Notch(3));
    // ---- down it comes; the hands keep their distance, and one of them wipes itself
    s.set(bar, Dof::Heat, 1.0);
    s.set(bar, Dof::Y, 2.1);
    s.set(bar, Dof::Z, -0.06);
    s.go(bar, Dof::Size, t, 0.01, 0.0, Ease::Line);
    let e = s.go(bar, Dof::Y, t + 0.1, s.dice.clone().range(1.4, 2.2), 0.10, Ease::In);
    s.go(bar, Dof::Z, e - 0.3, 0.3, 0.0, Ease::Line);
    s.hum(t, e - t, "arm.on.mill.slide", Spot::On(bar, Vec3::Y * 0.3), 0.7, 0.6);
    s.fx(t, e - t + 2.0, Fx::Embers, Spot::On(bar, Vec3::Y * 0.4), [0.0, 1.0, -0.5], 1.2);
    s.sound(e, "arm.mill.drop", Spot::At(NIP.into()), 0.9, 0.5);
    s.cue(e, What::Jolt(0.25));
    for (h, x) in [(&mut l, 1.0f32), (&mut r, -1.0)] { h.t = e - 0.6; s.point(h, Way::To(Spot::On(bar, Vec3::Y * 0.4)), 0.4); s.to(h, Spot::At(up(0.75, 0.42) + Vec3::X * x * 0.55), 0.9, Ease::Soft); }
    // ---- in, out: three passes, each longer than the last; what was as long as an arm is as long as a bed
    let passes = s.dice.int(2, 3);
    let mut t = e + 0.4;
    s.go(plate, Dof::Size, t, 0.01, 0.0, Ease::Line);
    s.set(plate, Dof::Long, -0.98);
    s.set(plate, Dof::Heat, 0.9);
    let mut in_ = 1.0f32;
    let mut out = 0.02f32;
    let cools = s.dice.chance(0.25);
    for i in 0..passes {
        let last = i + 1 == passes;
        let to = if last { 1.0 } else { 0.45 + 0.2 * i as f32 };
        let pace = 0.30 - 0.08 * j.cruel;
        let long = (to - out) * 1.24 / pace;
        w.rolls(s, rig, t, long, (to - out) * 1.24, Ease::Oil);
        s.go(plate, Dof::Long, t, long, to - 1.0, Ease::Oil);
        let left = if last { 0.0 } else { 1.0 - 0.8 * to };
        s.go(bar, Dof::Long, t, long, left - 1.0, Ease::Oil);
        if i == 0 { s.go(bar, Dof::Y, t, 0.5, 0.0, Ease::Soft); }
        s.fx(t, long, Fx::Slag, Spot::At(up(0.10, 0.10)), [0.0, 0.8, -0.8], 1.3);
        s.fx(t, long, Fx::Sparks, Spot::At(up(0.02, 0.06) + Vec3::X * 0.3), [0.6, 0.4, -0.8], 0.6);
        s.fx(t + 0.2, long, Fx::Steam, Spot::At(up(-0.3, 0.05)), [0.0, 1.0, -0.4], 1.0);
        s.hum(t, long, "arm.on.mill.roll", Spot::At(NIP.into()), 0.9, 0.7);
        s.cue(t + 0.1, What::Jolt(0.15));
        t += long;
        (in_, out) = (left, to);
        if last { s.go(bar, Dof::Size, t, 0.02, -1.0, Ease::Line); break; }
        // back it goes, thinner by a turn of the wheel
        s.say(t + 0.1, Voice::Staff, "bar");
        let back = out - 0.12;
        w.rolls(s, rig, t + 0.3, 1.0, -back * 1.24 * 0.7, Ease::Oil);
        s.go(plate, Dof::Long, t + 0.3, 1.0, out * 0.3 - 1.0, Ease::Oil);
        s.go(bar, Dof::Long, t + 0.3, 1.0, left + 0.35 - 1.0, Ease::Oil);
        let h = w.half;
        w.sets(s, t + 1.4, 0.8, h * 0.6, Ease::Notch(3));
        out *= 0.3;
        t += 2.3;
    }
    let _ = in_;
    // ---- it goes dark from its lower end, and rings; and is taken off by two corners
    s.go(plate, Dof::Heat, t - 0.5, 3.0, 0.12, Ease::Out);
    if cools { s.say(t + 0.3, Voice::Staff, "cools"); }
    s.sound(t + 0.8, "arm.mill.tin", Spot::On(plate, Vec3::NEG_Y * 0.6), 0.6, 0.6);
    for (h, x) in [(&mut l, 1.0f32), (&mut r, -1.0)] {
        h.t = h.t.max(t + 0.6);
        let at = Spot::on(plate, [x * 0.38, -0.42, -0.01]);
        s.point(h, Way::Dir(Vec3::new(-x * 0.7, -0.5, 0.35)), 0.5);
        s.open(h, 1.0, 0.3, Ease::Out);
        s.comes_near(h, &m, at, Vec3::new(x * 0.7, 0.0, -0.6), 0.24);
        // (hot: it lets go again, and takes it once more)
        if x > 0.0 && s.dice.chance(0.5) { s.to(h, at, 0.2, Ease::Soft); s.open(h, 0.2, 0.1, Ease::Snap); s.open(&Hand { t: h.t + 0.15, ..*h }, 1.0, 0.1, Ease::Snap); s.to(h, at.off([x * 0.12, 0.06, -0.14]), 0.18, Ease::Out); s.sound(h.t, "arm.mill.vent", at, 0.4, 1.6); s.shake(h, 0.7, 0.02, 9.0); s.wait(h, 0.8); }
        s.to(h, at, 0.35, Ease::Soft);
        s.open(h, 0.05, 0.2, Ease::Snap);
        s.wait(h, 0.2);
    }
    let t = s.meet(&mut [&mut l, &mut r]);
    // up, forward, round, and away over the airer
    s.go(plate, Dof::RX, t, 1.2, -45.0, Ease::Soft);
    s.go(plate, Dof::Z, t, 1.2, -0.55, Ease::Soft);
    s.go(plate, Dof::Y, t, 1.2, 0.35, Ease::Soft);
    let t = t + 1.2;
    for i in 0..4 { let a = [9.0f32, -7.0, 5.0, 0.0][i]; s.go(plate, Dof::RX, t + 0.24 * i as f32, 0.24, -45.0 + a, Ease::Soft); }
    s.sound(t + 0.1, "arm.mill.tin", Spot::On(plate, Vec3::NEG_Y * 0.6), 1.0, 0.8);
    s.sound(t + 0.6, "arm.mill.tin", Spot::On(plate, Vec3::NEG_Y * 0.6), 0.7, 0.9);
    let t = t + 1.0;
    s.go(plate, Dof::X, t, 1.3, 1.30, Ease::Soft);
    s.go(plate, Dof::RZ, t, 1.3, 10.0, Ease::Soft);
    let t = t + 1.35;
    s.sound(t, "arm.mill.latch", Spot::On(plate, Vec3::ZERO), 0.6, 1.3);
    s.deed(t, Deed::Serve(0));
    for h in [&mut l, &mut r] { h.t = t; s.open(h, 1.0, 0.2, Ease::Out); s.wait(h, 0.2); s.home(h, 1.2); }
    s.go(plate, Dof::Size, t + 1.1, 0.2, -1.0, Ease::Line);
    s.sound(t + 0.9, "arm.mill.clip", Spot::at([1.6, 1.8, -0.4]), 0.8, 1.0);
    w.sets(s, t, 1.2, 0.05, Ease::Soft);
    s.end(t + 1.4);
}

/// Arms and legs, side by side across the board; what comes out below is laid edge to edge.
fn limbs(s: &mut Score, rig: &Rig, j: &Job, w: &mut Wash) {
    let m = Hands::new(j.cruel, 0.2, 1.0);
    let board = rig.bone("board");
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    let mut have: Vec<Part> = Part::LIMBS.into_iter().filter(|p| j.has & p.bit() != 0).collect();
    if have.is_empty() { have = Part::LIMBS.to_vec(); }
    s.dice.shuffle(&mut have);
    w.sets(s, 0.2, 1.4, 0.035, Ease::Notch(4));
    // ---- they come down the board one by one, and are laid across; a hand turns up the wrong way is turned
    let across = |p: Part, flip: f32| Quat::from_rotation_z(p.side().signum() * std::f32::consts::FRAC_PI_2) * Quat::from_rotation_y(flip);
    let mut things = vec![];
    let mut t = 0.4;
    for (i, p) in have.iter().copied().enumerate() {
        let len = if p.arm() { 0.25 } else { 0.33 };
        let y = 0.42 + 0.24 * i as f32;
        let x = -p.side().signum() * len;
        let g = s.limb(p, Spot::on(board, [x, 2.55, -0.10]), across(p, 0.0));
        let e = s.lay(g, t, s.dice.clone().range(1.0, 1.5), Spot::on(board, [x, y, -0.05]), across(p, s.dice.clone().range(-0.5, 0.5)), Ease::In, [0.0; 3]);
        s.hum(t, e - t, "arm.on.mill.slide", Spot::thing(g), 0.4, 1.3);
        s.sound(e, "arm.mill.drop", Spot::thing(g), 0.5, 1.2);
        // straightened by whichever hand is free
        let h = if i % 2 == 0 { &mut l } else { &mut r };
        h.t = h.t.max(e - 0.4);
        let at = Spot::on(board, [0.0, y, -0.09]);
        s.point(h, Way::With(board, Vec3::Z), 0.4);
        s.comes_near(h, &m, at, Vec3::NEG_Z, 0.18);
        s.to(h, at, 0.25, Ease::Soft);
        s.lay(g, h.t, 0.35, Spot::on(board, [x, y, -0.05]), across(p, 0.0), Ease::Soft, [0.0; 3]);
        s.wait(h, 0.35);
        s.sound(h.t, "arm.mill.tap", at, 0.35, 0.9);
        s.to(h, at.off([0.0, 0.0, -0.18]), 0.25, Ease::Out);
        if i == 1 { s.say(h.t, Voice::Staff, "loose"); }
        things.push((g, p, y, x));
        t = e - s.dice.range(0.1, 0.5);
    }
    let t = s.meet(&mut [&mut l, &mut r]) + 0.2;
    s.home(&mut l, 0.9);
    s.home(&mut r, 1.0);
    // ---- all of them through: the first is at the rolls when the last still lies there
    let pace = 0.24 - 0.08 * j.cruel;
    let far = 0.42 + 0.24 * (have.len() - 1) as f32 + FOOT + 1.9;
    let long = far / pace;
    w.rolls(s, rig, t, long * 0.62, far * 0.62, Ease::Line);
    let mut place = 0;
    let mut end = t;
    for (g, p, y, x) in things {
        let to_nip = (y + FOOT - 0.06) / pace;
        s.lay(g, t, to_nip, Spot::At(up(0.06, 0.02) + Vec3::X * x), lean() * across(p, 0.0), Ease::Line, [0.0; 3]);
        let at = t + to_nip;
        s.size(g, at - 0.05, 0.35, 0.0, Ease::Line);
        s.sound(at, "arm.mill.crease", Spot::At(NIP.into()), 0.8, s.dice.clone().range(0.8, 1.1));
        s.fx(at - 0.1, 0.7, Fx::Oil, Spot::At(up(0.05, 0.03)), [0.0, -0.2, -1.0], 1.0);
        s.fx(at, 0.5, Fx::Steam, Spot::At(up(0.12, 0.08)), [0.0, 1.0, -0.6], 0.8);
        s.fx(at, 0.25, Fx::Crackle, Spot::At(up(0.05, 0.05)), [0.0, 1.0, -0.6], 0.8);
        // what it is now: from under the roll, down to the others
        let f = rig.bone(FLAT[Part::LIMBS.iter().position(|q| *q == p).unwrap_or(0)]);
        let (a, b) = (-0.36f32, -1.78 + 0.235 * place as f32);
        s.set(f, Dof::Y, a);
        s.set(f, Dof::Z, 0.012);
        s.go(f, Dof::Size, at + 0.9, 0.05, 0.0, Ease::Line);
        s.go(f, Dof::RZ, at + 0.9, 0.01, s.dice.clone().range(-10.0, 10.0) + if s.dice.clone().chance(0.4) { 180.0 } else { 0.0 }, Ease::Line);
        end = s.go(f, Dof::Y, at + 0.9, (a - b) / pace, b, Ease::Line).max(end);
        s.sound(at + 0.9 + (a - b) / pace, "arm.mill.tin", Spot::On(f, Vec3::ZERO), 0.4, 1.4);
        place += 1;
    }
    // ---- laid edge to edge, with a finger, and patted
    for (i, p) in have.iter().enumerate() {
        let f = rig.bone(FLAT[Part::LIMBS.iter().position(|q| q == p).unwrap_or(0)]);
        let h = if i % 2 == 0 { &mut l } else { &mut r };
        h.t = h.t.max(end - 0.6 + 0.3 * i as f32);
        let at = Spot::On(f, Vec3::new(0.0, 0.0, -0.05));
        s.point(h, Way::Dir(Vec3::new(0.0, -H, H)), 0.4);
        s.comes_near(h, &m, at, Vec3::NEG_Z, 0.16);
        s.to(h, at, 0.2, Ease::Soft);
        let was = s.now(f, Dof::RZ, h.t);
        let to = if was.abs() > 90.0 { 180.0 } else { 0.0 };
        s.go(f, Dof::RZ, h.t, 0.4, to, Ease::Soft);
        s.wait(h, 0.45);
        s.sound(h.t, "arm.mill.tap", at, 0.3, 1.3);
        s.to(h, at.off([0.0, 0.0, -0.2]), 0.3, Ease::Out);
    }
    let t = s.meet(&mut [&mut l, &mut r]);
    s.say(t - 0.5, Voice::Staff, "gate");
    s.home(&mut l, 1.0);
    s.home(&mut r, 1.0);
    s.deed(t, Deed::Crush(1.0));
    for p in &have { let f = rig.bone(FLAT[Part::LIMBS.iter().position(|q| q == p).unwrap_or(0)]); s.go(f, Dof::X, t + 0.5, 1.2, 1.9, Ease::In); s.go(f, Dof::Size, t + 1.7, 0.05, -1.0, Ease::Line); }
    s.sound(t + 1.4, "arm.mill.clip", Spot::at([1.2, 0.8, -0.4]), 0.8, 1.0);
    w.sets(s, t, 1.2, 0.05, Ease::Soft);
    if j.has != 0 { s.deed(t + 1.8, Deed::Pass(1)); }
    s.end(t + 1.9);
}
