//! The cube. Four shin-bones under a crown, a chest without a lid between them, and a polished rod as thick as somebody sitting in it. Whoever is let down before it hangs with their back
//! to it, and is drawn in backwards by two tongs. What comes out in front is half a metre each way, wired and numbered, and it is still whoever it was. (-40, the breaking deck; run by a
//! head, `neck.0`: the Packer, twenty years folding shirts in a shop. He goes up and down the left-hand shin on a slide, and has to see everything.)
//!
//! `out.0`: the rail: the empty frame; `out.1`: the rollers in front, to the right: the cube. `in.1`: from above, through the crown: what the hopper sends.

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

const ANY: u8 = takes::BODY | takes::TRUNK | takes::HEAD | takes::LIMB | takes::LOAD;
pub const MAKE: Make = Make {
    id: "cuber",
    name: "the cube",
    sort: Sort::Station,
    room: [5.4, 6.0, 6.0],
    options: &[
        Choice { id: "cube", name: "Cube", about: "Folded, pressed three ways, wired. The face to the front, if there is one.", takes: ANY },
        Choice { id: "slow", name: "By stages", about: "A hand's breadth at a time, with a look in between. For whoever is to understand it.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "twice", name: "Twice over", about: "Pressed, let go, turned and pressed again: a third smaller, and nothing in it moves any more.", takes: ANY },
        Choice { id: "blind", name: "Face inward", about: "The face goes to the middle. It keeps the paint better.", takes: takes::BODY },
        Choice { id: "bits", name: "What is loose", about: "Packed like a suitcase. Somebody's head last, with the face to the front.", takes: takes::LIMB | takes::HEAD | takes::TRUNK },
        Choice { id: "pair", name: "Two in one", about: "Two who knew each other, or not. Seventy-five centimetres, and never apart again.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.05, 14.0, 7.0, 7.8],
};
use Temper::*;
use Voice::{Head, Victim};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Victim, "here", Any, "Is that the lift? They said there'd be a lift."),
    l(Victim, "here", Talks, "It's a very clean floor, for here. Somebody takes trouble over that floor."),
    l(Victim, "here", Fights, "I'm not getting in that. I'm five foot five. I don't go in that."),
    l(Victim, "here", Numb, "They come out over there. I've watched four. They come out over there."),
    l(Head, "size50", Exact, "Fifty."),
    l(Head, "size50", Exact, "Fifty, if you keep your elbows in."),
    l(Head, "size75", Exact, "Seventy-five. Broad in the shoulder."),
    l(Head, "size100", Exact, "A metre. We don't often get to do a metre."),
    l(Victim, "behind", Any, "What is it? What's behind me? Would somebody please say what's behind me?"),
    l(Victim, "behind", Pleads, "I was looking at that lamp. Let me look at that lamp a bit longer."),
    l(Victim, "behind", Proud, "I can walk. I'd rather walk. Turn me round and I'll walk in."),
    l(Head, "foot", Exact, "She's got a foot on the sill. Again. They will do it."),
    l(Head, "round", Exact, "Face to the back. It keeps the paint. And one hasn't got them looking."),
    l(Victim, "press", Any, "It's coming down. Does it know I'm in here? Does it know?"),
    l(Victim, "press", Talks, "Knees up, that's sensible, that's how one would do it. That's how I'd do it."),
    l(Victim, "press", Bargains, "I fold. I can fold myself. Show me how you want it and I'll hold it like that."),
    l(Head, "sit", Exact, "Sit. Right back. As if you were cold."),
    l(Head, "tuck", Exact, "Cuff inside. Thank you."),
    l(Head, "tuck", Fond, "In with that. We don't want it hanging out. People judge by the edges."),
    l(Head, "chin", Exact, "Chin in. There."),
    l(Head, "chin", Fond, "Chin in. A little more. There, now you look like somebody."),
    l(Victim, "holding", Any, "I've got it. I can hold it. I've got it. I've got it."),
    l(Victim, "holding", Fights, "Is that all? I carried a wardrobe up five floors. Is that all you've"),
    l(Head, "nearly", Exact, "Nearly. They always hold it for a moment. It's nice to see."),
    l(Head, "stage1", Exact, "A hand's breadth. How is that? Can you still turn your head?"),
    l(Head, "stage2", Exact, "And another. Now it's the back that folds. I'll wait."),
    l(Head, "stage3", Exact, "That noise is only the ribs. They're made to."),
    l(Head, "stage4", Exact, "Last one. Whatever you want to be looking at, look at it now."),
    l(Victim, "stage", Any, "Why do you stop? Go on or stop. Don't. Don't keep stopping."),
    l(Victim, "stage", Talks, "I see what you mean. I do see. It's the knees first. I do understand it."),
    l(Victim, "stage", Numb, "You may as well. I'm most of the way there."),
    l(Head, "corner", Exact, "That corner's round. Once more. I can't let it go out like that."),
    l(Head, "twice", Exact, "Over, and again. It wants to be smaller."),
    l(Victim, "cube", Any, "Hello? Is it. Have I still got a. I can see your shoes."),
    l(Victim, "cube", Talks, "I'm all in the one place. It's very odd. My foot is just behind my ear."),
    l(Victim, "cube", Pleads, "Tell me what I look like. Somebody. You needn't be kind about it."),
    l(Victim, "cube", Numb, "Oh. So that's what the floor looks like."),
    l(Victim, "cube", Fights, "I'll bite. I've still got that. Come nearer and I'll bite."),
    l(Head, "sides", Exact, "Let's have the other side. And the other. Good. One can stand on that."),
    l(Head, "done", Exact, "Fifty by fifty by fifty. To the hair."),
    l(Head, "done", Fond, "There. No loose ends. I do like it when there's a face in the middle."),
    l(Victim, "bits", Any, "Those aren't mine. The left one's not mine. Whose are those?"),
    l(Head, "pack", Exact, "Thighs at the bottom. Then what's flat. One packs a case so that it can be opened again."),
    l(Head, "face", Exact, "Which way is up? Ah. Face to the front."),
    l(Victim, "company", Any, "There's somebody's hand in my. It's holding on. Whoever it is, it's holding on."),
    l(Head, "metal", Exact, "Bedsteads. No, I needn't come down for bedsteads."),
    l(Head, "sticks", Exact, "Something's standing up in there. Up again. And now without manners."),
    l(Victim, "two", Any, "Not her. Do me, I'm here already. She hasn't done anything, do me."),
    l(Victim, "two", Warns, "Don't look. Turn your head. Whatever you hear, you turn your head."),
    l(Head, "pair", Exact, "Two. Friends? It's all one, but friends pack better."),
    l(Head, "over", Exact, "Move up. There's another one coming in."),
    l(Victim, "second", Any, "It's all right. I'm here. I've kept you the side by the wall."),
    l(Victim, "second", Numb, "I don't know you. I'm sorry. It'd be nicer if we knew each other."),
    l(Victim, "hands", Any, "Give me your hand. Quick. Before it's in the way of something."),
    l(Head, "together", Exact, "Side by side, then. Both to the front. I'm not a monster, I'm a packer."),
    l(Head, "apart", Exact, "Back to back. Otherwise they talk, and it's a noise in the stacks."),
    l(Victim, "both", Any, "Are you there? Say something. I can feel you say it, I can't hear it."),
    l(Victim, "both", Talks, "Is that you or me? That's you. No. Never mind. It's us."),
];

/// Where the middle of it is, behind the rail; how high the bed is; and half the size of the chamber when everything stands open.
const MID: f32 = 1.30;
const BED: f32 = 0.48;
const OPEN: P3 = [0.80, 1.40, 0.78];
/// How high the underside of the great ram is when it is up.
const LID: f32 = 3.06;
/// The rollers, before the gate, under where they hung.
const ROLLS: f32 = -0.75;
const TOP: f32 = 0.445;
const ROLL: [&str; 13] = ["roll0", "roll1", "roll2", "roll3", "roll4", "roll5", "roll6", "roll7", "roll8", "roll9", "roll10", "roll11", "roll12"];
/// The Packer's slide, and how high his neck is when he has nothing to look at.
const SLIDE: P3 = [1.02, 2.92, 0.06];

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let gum = if black { S::SINEW_DARK } else { S::SINEW };
    let col = if black { S::PLATE_DARK } else { S::SOOTED };
    idle::build(k);
    // ---- a light in the chest, one over the sill
    k.beam([0.52, 3.98, 2.30], [0.52, 3.72, 2.30], 0.05, 0.05, S::IRON);
    k.lathe([0.52, 3.76, 2.30], [0.0, -1.0, -0.35], &[[0.04, 0.0], [0.07, 0.05], [0.16, 0.14]], 10, S::ENAMEL_GREEN);
    k.tube([0.52, 3.66, 2.265], [0.52, 3.63, 2.255], 0.09, 8, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
    k.lamp([0.52, 3.55, 2.20], if black { [0.60, 0.80, 1.0] } else { [1.0, 0.80, 0.50] }, 4.2);
    k.cage_lamp([-1.12, 3.92, 0.05], [0.0, -1.0, -0.2], 0.12, S::LAMP_AMBER, [1.0, 0.6, 0.2], 5.0);
    // ---- the bed, sunk into a frame, with a channel round it for what runs out
    k.stand([0.0, 0.0, MID], [3.5, 0.38, 2.9], S::PLATE_DARK).band(F::Sides, 0.05, 0.14, S::HAZARD);
    k.stand([0.0, 0.38, MID], [1.72, BED - 0.38, 1.66], S::STEEL).draw(F::Top, |t, d| { for _ in 0..30 { let (u, v) = (d.int(2, t.w - 3), d.int(2, t.h - 3)); for i in 0..d.int(3, 14) { t.lift(u + i, v + i / 3, -1.3); } } });
    k.both(|k| { k.beam([0.98, 0.40, 0.42], [0.98, 0.40, 2.2], 0.16, 0.05, S::OIL); });
    k.beam([-1.0, 0.40, 0.44], [1.0, 0.40, 0.44], 0.05, 0.10, S::OIL);
    // a sill of steel, worn hollow, from the bed to the rollers
    k.hull([[-0.52, 0.30, -0.40], [0.52, 0.30, -0.40], [0.62, 0.38, 0.48], [-0.62, 0.38, 0.48], [-0.52, 0.43, -0.40], [0.52, 0.43, -0.40], [0.62, 0.468, 0.48], [-0.62, 0.468, 0.48]], S::STEEL);
    k.hose_still(&[[1.2, 0.30, 0.30], [1.7, 0.14, 0.10], [2.0, 0.08, 0.5], [2.3, 0.06, 1.4]], 0.07, S::HOSE);
    // ---- four shins, with their calf-bones beside them, and what draws them together
    for x in [1.0f32, -1.0] {
        for (i, z) in [0.26f32, 2.34].into_iter().enumerate() {
            k.gut(&[(Vec3::new(x * 1.48, 0.30, z), 0.33), (Vec3::new(x * 1.45, 0.62, z), 0.25), (Vec3::new(x * 1.40, 1.35, z), 0.185), (Vec3::new(x * 1.40, 2.5, z), 0.175), (Vec3::new(x * 1.45, 3.35, z), 0.24), (Vec3::new(x * 1.48, 3.98, z), 0.34)], 10, bone);
            k.gut(&[(Vec3::new(x * 1.74, 0.46, z + 0.10), 0.13), (Vec3::new(x * 1.70, 1.4, z + 0.06), 0.075), (Vec3::new(x * 1.70, 2.6, z + 0.06), 0.075), (Vec3::new(x * 1.70, 3.84, z + 0.08), 0.14)], 7, bone);
            k.tendons([x * 1.56, 3.7, z - 0.18], [x * 1.52, 0.8, z - 0.22], [x * 1.64, 0.7, z - 0.08], 3, 0.032, gum);
            if i == 1 { k.spine(&[[x * 1.90, 0.40, z + 0.16], [x * 1.94, 1.9, z + 0.18], [x * 1.90, 3.9, z + 0.14]], [x, 0.0, 0.5], 0.23, 0.18, bone); }
            k.block([x * 1.50, 0.0, z], [0.66, 2.2, 0.66]);
        }
        k.ribs([x * 1.34, 2.40, MID], [x * 1.38, 3.70, MID], [x, 0.0, 0.0], 3, 2.0, 0.50, 0.055, bone);
    }
    k.block([0.0, 0.0, MID], [3.5, 0.5, 2.9]);
    // ---- the crown: a casting with ribs laid over it, and a backbone along the top
    k.stand([0.0, 3.94, MID], [3.56, 0.80, 2.78], col).panel(F::Sides, 0.12).sign(F::Front, "MIND YOUR HANDS", 2, 0xC9A227);
    k.taper([0.0, 4.74, MID], [3.0, 2.3], [0.0, 5.30, MID], [1.7, 1.5], S::PLATE_DARK);
    for i in 0..5 {
        let x = -1.40 + 0.70 * i as f32;
        let h = 5.46 - 0.10 * (i as f32 - 2.0).abs();
        let w = k.dice.range(0.9, 1.12);
        k.gut(&[(Vec3::new(x * 1.04, 4.02, -0.13), 0.040 * w), (Vec3::new(x * 1.03, 4.60, -0.14), 0.075 * w), (Vec3::new(x * 0.95, 5.10, 0.18), 0.080 * w), (Vec3::new(x * 0.86, h, 0.78), 0.078 * w), (Vec3::new(x * 0.80, h + 0.08, MID), 0.085 * w), (Vec3::new(x * 0.88, h - 0.10, 2.0), 0.070 * w), (Vec3::new(x * 1.0, 4.74, 2.72), 0.055 * w)], 7, bone);
    }
    k.spine(&[[-1.55, 5.18, MID + 0.02], [-0.6, 5.54, MID + 0.02], [0.6, 5.54, MID + 0.02], [1.55, 5.18, MID + 0.02]], [0.0, 1.0, 0.0], 0.24, 0.24, bone);
    k.main_pipe(&[[0.9, 5.0, 2.0], [1.5, 5.40, 2.45], [2.15, 4.7, 2.62], [2.15, 0.4, 2.62]], 0.15, S::RUSTED);
    k.main_pipe(&[[-0.9, 5.0, 2.0], [-1.5, 5.52, 2.45], [-2.2, 4.8, 2.58], [-2.2, 0.4, 2.58]], 0.19, S::COPPER_PIPE);
    k.stand([2.15, 0.0, 2.62], [0.5, 0.46, 0.5], S::PLATE_DARK);
    k.stand([-2.2, 0.0, 2.58], [0.6, 0.46, 0.5], S::PLATE_DARK);
    let _ = k.dial("dial", [-0.62, 4.52, -0.10], [0.0, 0.15, -1.0], 0.19);
    let _ = k.dial("dial2", [-0.20, 4.52, -0.10], [0.0, 0.15, -1.0], 0.13);
    // ---- the great ram: three rods out of the crown, strings that hold its foot, and under it a plate that has been polished by foreheads
    k.part("top", [0.0, LID + 0.16, MID], |k| {
        k.stand([0.0, -0.10, 0.0], [1.50, 0.46, 1.46], S::BLACK_IRON).band(F::Sides, 0.0, 0.10, S::STEEL).band(F::Sides, 0.36, 0.10, S::HAZARD);
        k.stand([0.0, -0.16, 0.0], [1.44, 0.07, 1.40], S::STEEL);
        k.tube([0.0, 0.32, 0.0], [0.0, 2.30, 0.0], 0.33, 14, S::ROD);
        k.both(|k| { k.tube([0.54, 0.32, 0.0], [0.54, 2.1, 0.0], 0.12, 8, S::ROD); });
        k.lathe([0.0, 0.34, 0.0], [0.0, 1.0, 0.0], &[[0.44, 0.0], [0.42, 0.08], [0.36, 0.12]], 12, S::IRON);
        k.tendons([0.0, 0.92, -0.36], [-0.6, 0.36, -0.58], [0.6, 0.36, -0.58], 5, 0.030, gum);
    });
    // ---- from both sides
    let my = BED + 0.50;
    for (n, x) in [("side.l", -1.0f32), ("side.r", 1.0)] {
        k.part(n, [x * 0.80, my, MID], |k| {
            k.cube([x * 0.10, 0.0, 0.0], [0.20, 0.98, 1.44], S::STEEL);
            k.cube([x * 0.23, 0.0, 0.0], [0.08, 0.62, 0.9], S::IRON);
            k.tube([x * 0.20, 0.0, 0.0], [x * 1.5, 0.0, 0.0], 0.22, 10, S::ROD);
        });
        k.tube([x * 1.64, my, MID], [x * 2.46, my, MID], 0.37, 12, col);
        k.flange([x * 1.67, my, MID], [1.0, 0.0, 0.0], 0.33, 10, S::IRON);
        k.stand([x * 2.05, 0.0, MID], [0.7, 0.68, 0.7], S::PLATE_DARK);
        k.hose_still(&[[x * 2.20, my + 0.34, MID], [x * 2.34, 1.9, MID + 0.1], [x * 2.10, 3.0, MID + 0.4], [x * 1.70, 4.2, MID + 0.5]], 0.070, S::HOSE);
    }
    // ---- and from behind: this one also puts out what is done, as far as the rollers, in three lengths
    k.part("back", [0.0, my, MID + 0.78], |k| {
        k.cube([0.0, 0.0, 0.10], [1.40, 0.98, 0.20], S::STEEL);
        k.cube([0.0, 0.0, 0.24], [1.1, 0.5, 0.10], S::IRON);
    });
    for i in 0..3 { let r = 0.075 + 0.026 * i as f32; k.part(["back.t0", "back.t1", "back.t2"][i], [0.0, my, MID + 1.06], |k| { k.both(|k| { k.tube([0.42, 0.0, 0.0], [0.42, 0.0, 0.78], r, 8, S::ROD); k.tube([0.42, 0.0, 0.0], [0.42, 0.0, 0.05], r + 0.018, 8, S::IRON); }); }); }
    k.stand([0.0, 0.38, MID + 1.42], [1.5, 1.10, 0.62], S::PLATE_DARK).panel(F::Sides, 0.08);
    // ---- the gate: ribs that swing down from both shins and close like the fingers of two hands
    for (n, x) in [("gate.l", -1.0f32), ("gate.r", 1.0)] {
        k.part(n, [x * 1.12, 1.0, 0.40], |k| {
            k.tube([0.0, -0.62, 0.0], [0.0, 1.10, 0.0], 0.060, 8, S::STEEL);
            // (between the lowest and the next there is a gap: he wants to see who it is)
            for h in if x < 0.0 { [0.56f32, 1.16, 1.50, 1.86] } else { [0.44f32, 1.32, 1.68, 2.03] } {
                let y = h - 1.0;
                k.gut(&[(Vec3::new(0.0, y, 0.0), 0.056), (Vec3::new(-x * 0.40, y + 0.03, -0.16), 0.046), (Vec3::new(-x * 0.84, y + 0.02, -0.18), 0.036), (Vec3::new(-x * 1.24, y - 0.03, -0.06), 0.018)], 6, bone);
            }
        });
        k.tube([x * 1.12, 0.36, 0.40], [x * 1.12, 0.42, 0.40], 0.10, 8, S::IRON);
        k.beam([x * 1.12, 2.10, 0.40], [x * 1.40, 2.16, 0.30], 0.10, 0.07, S::IRON);
    }
    // ---- a table of rollers under where they hung
    for z in [ROLLS - 0.36, ROLLS + 0.36] { k.beam([1.7, 0.29, z], [-2.62, 0.29, z], 0.09, 0.15, S::PLATE_DARK); }
    for i in 0..13 { let x = 1.45 - i as f32 * 0.325; k.part(ROLL[i], [x, TOP - 0.085, ROLLS], |k| { k.roller([0.0, 0.0, -0.33], [0.0, 0.0, 0.33], 0.085, S::STEEL); k.cube([0.0, 0.078, 0.05 * (i % 4) as f32], [0.03, 0.02, 0.10], S::RUSTED); }); }
    for x in [1.5f32, -0.5, -2.45] { k.taper([x, 0.0, ROLLS], [0.30, 0.8], [x, 0.23, ROLLS], [0.14, 0.76], S::BLACK_IRON); }
    if black { k.tube([-0.70, 3.40, 2.62], [0.70, 3.40, 2.62], 0.030, 6, S::LAMP_COLD); k.both(|k| { k.beam([0.72, 3.40, 2.62], [0.72, 3.96, 2.60], 0.05, 0.05, S::IRON); }); k.lamp([0.0, 3.30, 2.70], [0.55, 0.78, 1.0], 4.6); }
    // ---- what feeds it from above
    k.hose("feed", (0, [0.62, 5.36, 0.30], [0.4, 0.5, -0.8]), (0, [1.30, 4.10, -0.12], [0.3, -0.2, -1.0]), 1.75, 0.070, S::HOSE);
    // ---- the Packer: a head on a carriage, on a slide down the left-hand shin
    k.gut(&[(Vec3::new(1.22, 3.96, 0.16), 0.06), (Vec3::new(1.20, 2.4, 0.16), 0.042), (Vec3::new(1.20, 0.9, 0.16), 0.045), (Vec3::new(1.26, 0.40, 0.18), 0.07)], 7, S::STEEL);
    for i in 0..14 { let y = 1.05 + 0.19 * i as f32; k.beam([1.205, y, 0.12], [1.205, y, 0.075], 0.05, 0.030, S::IRON); }
    let packer = k.part("packer", SLIDE, |k| {
        k.cube([0.185, -0.36, 0.09], [0.13, 0.22, 0.15], S::BLACK_IRON);
        k.gut(&[(Vec3::new(0.17, -0.36, 0.05), 0.060), (Vec3::new(0.10, -0.40, 0.0), 0.050), (Vec3::new(0.02, -0.34, 0.0), 0.055), (Vec3::new(0.0, -0.22, 0.0), 0.062)], 8, bone);
        k.hose_still(&[[0.17, -0.27, 0.12], [0.10, -0.18, 0.15], [0.03, -0.20, 0.08]], 0.020, S::HOSE);
    });
    k.on(packer, |k| k.part("packer.neck", [0.0, -0.10, 0.0], |k| { throat::throat_in(k, 0, [0.0, 0.10, 0.0], true, s.house); }));
    // ---- its hands: two tongs, that hang from the crown, and a stamp
    k.bare = true;
    for (n, x) in [("left", 1.0f32), ("right", -1.0)] {
        let a = k.arm(n, [x * 0.98, 3.94, 0.62], [180.0, 0.0, 0.0], Size { upper: 1.80, fore: 1.74, heft: 0.19 }, Look::Bone, Tool::Tongs(0.36));
        k.at_home(a, [x * -0.26, 1.72, 0.28], [-x * 0.10, 1.0, 0.25]);
    }
    let a = k.arm("tagger", [-1.86, 0.0, 0.02], [0.0, 0.0, 0.0], Size { upper: 1.02, fore: 0.96, heft: 0.15 }, Look::Mill, Tool::Stamp(0.28));
    k.at_home(a, [0.10, 1.35, 0.30], [0.35, -0.9, -0.2]);
    k.bare = false;
    k.stand([-1.86, 0.0, 0.02], [0.44, 0.03, 0.44], S::IRON);
    // ---- a bale: what loads and loose limbs become; open in front, where a face goes, and a bung for when there is none
    let bale = k.part("bale", [0.0, BED + 0.25, MID], |k| {
        let w = 0.245f32;
        for (c, s_) in [([0.0, -0.20, 0.02], [0.47, 0.09, 0.45]), ([0.0, 0.20, 0.02], [0.47, 0.09, 0.45]), ([0.205, 0.0, 0.02], [0.07, 0.32, 0.45]), ([-0.205, 0.0, 0.02], [0.07, 0.32, 0.45]), ([0.0, 0.0, 0.17], [0.36, 0.32, 0.15])] { k.cube(c, s_, S::NEST); }
        for i in 0..34 {
            let (f, u, v) = (i % 5, k.dice.range(-0.19, 0.19), k.dice.range(-0.19, 0.19));
            let c: P3 = match f { 0 => [u, w - 0.02, v], 1 => [u, -w + 0.02, v], 2 => [w - 0.02, u, v], 3 => [-w + 0.02, u, v], _ => [u, v, w - 0.02] };
            let (a, b) = (k.dice.range(0.10, 0.20), k.dice.range(0.07, 0.15));
            let s_: P3 = match f { 0 | 1 => [a, 0.045, b], 2 | 3 => [0.045, a, b], _ => [a, b, 0.045] };
            let m = [S::SHELL, S::IRON, S::SHELL, S::HIDE, S::SHELL, S::PLATE_DARK, S::STEEL][i % 7];
            let d = [k.dice.range(-9.0, 9.0), k.dice.range(-9.0, 9.0), k.dice.range(-9.0, 9.0)];
            k.cube_r(c, s_, d, m);
        }
        // hands, flat against the front
        for (x, y, d) in [(0.185f32, -0.13f32, 20.0f32), (-0.18, 0.15, 160.0)] { k.turned([x, y, -w + 0.005], [0.0, 0.0, d], |k| { k.cube([x, y, -w + 0.005], [0.075, 0.09, 0.03], S::SHELL); for f in 0..4 { k.cube([x - 0.030 + 0.020 * f as f32, y + 0.075, -w + 0.006], [0.015, 0.075, 0.022], S::SHELL); } }); }
        for x in [-0.12f32, 0.12] { for (c, s_) in [([x, w + 0.004, 0.0], [0.014, 0.012, 0.50]), ([x, -w - 0.004, 0.0], [0.014, 0.012, 0.50]), ([x, 0.0, w + 0.004], [0.014, 0.50, 0.012])] { k.cube(c, s_, S::STEEL); } }
        for (c, s_) in [([0.0, 0.0, w + 0.006], [0.50, 0.014, 0.012]), ([w + 0.004, 0.0, 0.0], [0.012, 0.014, 0.50]), ([-w - 0.004, 0.0, 0.0], [0.012, 0.014, 0.50])] { k.cube(c, s_, S::STEEL); }
    });
    k.on(bale, |k| k.part("bung", [0.0, 0.0, -0.10], |k| {
        k.cube([0.0, 0.0, 0.05], [0.33, 0.30, 0.20], S::IRON);
        for i in 0..7 { let d = [k.dice.range(-14.0, 14.0), k.dice.range(-14.0, 14.0), k.dice.range(0.0, 90.0)]; let c = [k.dice.range(-0.10, 0.10), k.dice.range(-0.10, 0.10), -0.115]; k.cube_r(c, [0.15, 0.09, 0.05], d, [S::SHELL, S::RUSTED, S::STEEL, S::PLATE_DARK][i % 4]); }
        k.beam([-0.24, 0.0, -0.148], [0.24, 0.0, -0.148], 0.014, 0.014, S::STEEL);
    }));
    // a cloth, that they fold when there is nothing else to fold
    k.part("cloth", [0.0, 0.96, 0.72], |k| { k.cube([0.0, -0.24, 0.0], [0.60, 0.48, 0.014], S::HIDE); });
    match s.variant {
        1 => { k.cube_r([1.42, 2.0, 0.04], [0.40, 0.16, 0.05], [0.0, 0.0, 12.0], S::HAZARD); k.beam([-1.76, 0.40, 0.02], [-1.40, 2.7, 0.02], 0.12, 0.08, S::WARNING); }
        2 => { k.cube_r([0.75, 4.30, -0.115], [0.70, 0.40, 0.04], [0.0, 0.0, -3.0], S::ENAMEL_GREEN).sign(F::Front, "50 75 100", 1, 0xE4E0C6); }
        _ => { k.cube_r([1.10, 4.34, -0.115], [0.46, 0.32, 0.04], [0.0, 0.0, 4.0], S::STEEL).panel(F::Front, 0.03); }
    }
    k.socket("in.1", [0.0, 3.55, 1.9], [0.0, -0.8, -0.6]);
    k.socket("out.1", [-2.72, TOP + 0.02, ROLLS], [-1.0, 0.0, 0.0]);
    dock::build(k, s);
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let c = n.t.unwrap_or(n.run);
    idle::knows(rig, p, n, [[-1.3, 1.1, -1.75], [1.3, 1.9, -0.9]]);
    throat::alive(rig, p, n, 0);
    // the needles never quite rest, and there is always a little weight on the ram
    p.turn(rig.bone("dial"), Vec3::Z, 100.0 - 24.0 * (0.5 + 0.5 * stir(n.clock * 0.8, 3 ^ s)));
    p.turn(rig.bone("dial2"), Vec3::Z, 100.0 - 60.0 * n.rate - 10.0 * stir(n.clock * 2.3, 4 ^ s));
    for g in ["gate.l", "gate.r"] { p.turn(rig.bone(g), Vec3::Y, stir(n.clock * 0.4, s ^ 8) * 0.7); }
    p.lamp[1] *= if stir(n.clock * 6.0, s ^ 5) > 0.9 { 0.35 } else { 1.0 };
    let live = n.t.is_none();
    if live {
        let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        // it sinks by a hand, and goes up; and now and then the sides meet, exactly, twice
        let every = BEAT * 18.0;
        let u = (c / every).rem_euclid(1.0) * every;
        let near = since(n.clocks.near, 0.4, 1.2);
        p.slide(rig.bone("top"), Vec3::NEG_Y * (0.10 * soft((u - 2.0) / 3.0) * (1.0 - soft((u - 7.0) / 3.5)) + 0.010 * (c * 1.4).sin()));
        let meets = soft((u - 11.0) / 1.0) * (1.0 - soft((u - 12.3) / 0.7)) + soft((u - 13.3) / 0.5) * (1.0 - soft((u - 14.2) / 1.6));
        for (b, x) in [("side.l", -1.0f32), ("side.r", 1.0)] { p.slide(rig.bone(b), Vec3::X * x * -0.78 * meets * (1.0 - near)); }
        for (g, d) in [("gate.l", 1.0f32), ("gate.r", -1.0)] { p.turn(rig.bone(g), Vec3::Y, d * 78.0); }
        for b in ["bale"] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
        // ---- the Packer goes up and down: into the chest, at the dial, at the gallery
        let h = rig.bone("packer");
        let v = stir(c * 0.11, s ^ 21);
        let steps = ((v * 0.5 + 0.5) * 4.0).floor() / 4.0 + soft(((v * 0.5 + 0.5) * 4.0).fract() * 3.0) / 4.0;
        let own = -1.05 * steps - 0.05;
        let you = n.eyes.map_or(1.62, |e| e.y) + 0.0;
        let to = (you - 0.24 - SLIDE[1]).clamp(-1.75, 0.1);
        p.slide(h, Vec3::Y * (own + (to - own) * near));
        let head = Vec3::new(SLIDE[0], you, SLIDE[2]);
        let turn = n.eyes.map_or(0.0, |e| (-(e.x - head.x)).atan2(-(e.z - head.z)).to_degrees()).clamp(-75.0, 75.0);
        let looks = 95.0 * soft((stir(c * 0.17, s ^ 22) - 0.1) * 4.0) - 12.0 + 8.0 * stir(c * 0.4, s ^ 23);
        p.turn(rig.bone("packer.neck"), Vec3::X, -7.0 * near);
        p.turn(rig.bone("packer.neck"), Vec3::Y, looks * (1.0 - near) + turn * near);
        for (i, r) in ROLL.into_iter().enumerate() { p.turn(rig.bone(r), Vec3::Z, 22.0 * (c * 0.5 - i as f32 * 0.6).sin()); }
        idle::acts(rig, sp, p, n, "cuber", 12.0, &|q, i| act(q, rig, i));
        idle::notices(rig, sp, p, n, "cuber", &|q| notice(q, rig));
    }
    dock::habit(rig, p, n);
}
/// A cloth is folded: in half, and in half again, and once more; and shaken out, because it was not straight.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let cloth = rig.bone("cloth");
    let (mut l, mut r) = (s.hand_at(rig.arm("left"), 0.2), s.hand_at(rig.arm("right"), 0.35));
    s.set(cloth, Dof::Size, -1.0);
    if i % 3 == 2 {
        // or a crumb is picked out of the corner of the bed, and looked at
        let at = Spot::at([s.dice.sign() * 0.62, BED + 0.02, MID - 0.55]);
        s.point(&r, Way::DOWN, 0.5);
        s.to(&mut r, at.off([0.0, 0.40, 0.0]), 1.4, Ease::Stalk);
        s.open(&r, 0.5, 0.3, Ease::Soft);
        s.to(&mut r, at.off([0.0, 0.03, 0.0]), 0.7, Ease::Soft);
        s.open(&r, 0.0, 0.3, Ease::Soft);
        s.wait(&mut r, 0.4);
        s.to(&mut r, Spot::at([0.45, 2.2, 0.35]), 1.4, Ease::Soft);
        s.roll(&r, 80.0, 0.8, Ease::Soft);
        s.wait(&mut r, 1.0);
        s.to(&mut r, Spot::at([-0.70, 1.9, 0.10]), 0.9, Ease::Soft);
        s.open(&r, 0.9, 0.12, Ease::Snap);
        s.home(&mut r, 1.4);
        return;
    }
    let mid = Vec3::new(0.0, 1.95, 0.72);
    s.set(cloth, Dof::Y, 0.99);
    s.point(&l, Way::Dir(Vec3::new(-0.6, -0.8, 0.0)), 0.5);
    s.point(&r, Way::Dir(Vec3::new(0.6, -0.8, 0.0)), 0.5);
    s.go(cloth, Dof::Size, 0.9, 0.35, 0.0, Ease::Out);
    let mut w = 0.29f32;
    s.to(&mut l, Spot::At(mid + Vec3::X * w), 1.0, Ease::Soft);
    s.to(&mut r, Spot::At(mid - Vec3::X * w), 1.0, Ease::Soft);
    for q in [&l, &r] { s.open(q, 0.05, 0.2, Ease::Snap); }
    s.meet(&mut [&mut l, &mut r]);
    for n in 0..3 {
        // over, and the edges laid together
        let t = l.t + 0.25;
        l.t = t;
        r.t = t;
        w *= 0.5;
        s.go(cloth, Dof::Wide, t, 0.7, [-0.5f32, -0.75, -0.87][n], Ease::Soft);
        s.go(cloth, Dof::Long, t + 0.35, 0.5, [-0.05f32, -0.5, -0.72][n], Ease::Soft);
        s.over(&mut l, Spot::At(mid + Vec3::X * w), 0.7, Ease::Soft, [0.0, 0.10, -0.12]);
        s.over(&mut r, Spot::At(mid - Vec3::X * w), 0.7, Ease::Soft, [0.0, 0.10, 0.10]);
        s.to(&mut l, Spot::At(mid + Vec3::new(w, -0.02, 0.0)), 0.14, Ease::Hit);
        s.to(&mut r, Spot::At(mid + Vec3::new(-w, -0.02, 0.0)), 0.14, Ease::Hit);
        s.wait(&mut l, 0.35);
        s.wait(&mut r, 0.35);
    }
    s.go(cloth, Dof::Size, l.t + 0.5, 0.25, -1.0, Ease::In);
    s.wait(&mut l, 0.7);
    s.wait(&mut r, 0.7);
    s.home(&mut l, 1.5);
    s.home(&mut r, 1.4);
}
/// He has come down to your height. The tongs come out on either side of you, and stand as far apart as you are wide; and that is carried back into the chest, and the sides close to it.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you.near");
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand_at(rig.arm("right"), 0.1));
    let w = 0.27;
    for (h, x) in [(&mut l, 1.0f32), (&mut r, -1.0)] {
        s.point(h, Way::Dir(Vec3::new(-x * 0.25, -0.35, -1.0)), 0.4);
        s.open(h, 0.2, 0.3, Ease::Soft);
        s.to(h, Spot::on(you, [x * 0.52, -0.05, 0.25]), 0.9, Ease::Soft);
        s.to(h, Spot::on(you, [x * w, -0.12, 0.10]), 0.6, Ease::Stalk);
    }
    s.meet(&mut [&mut l, &mut r]);
    for _ in 0..2 { for (h, x) in [(&mut l, 1.0f32), (&mut r, -1.0)] { s.to(h, Spot::on(you, [x * (w - 0.03), -0.12, 0.10]), 0.16, Ease::Soft); s.to(h, Spot::on(you, [x * w, -0.12, 0.10]), 0.22, Ease::Soft); s.wait(h, 0.35); } }
    // as wide as that it is taken along
    for (h, x) in [(&mut l, 1.0f32), (&mut r, -1.0)] {
        s.point(h, Way::DOWN, 0.9);
        s.to(h, Spot::at([x * w, 1.75, 0.9]), 1.4, Ease::Soft);
        s.to(h, Spot::at([x * w, 1.42, MID]), 0.9, Ease::Soft);
        s.wait(h, 1.8);
        s.to(h, Spot::at([x * 0.9, 2.0, 0.35]), 1.2, Ease::Soft);
        s.wait(h, 1.5);
    }
    let t = 5.0;
    for (b, x) in [("side.l", -1.0f32), ("side.r", 1.0)] { s.go(rig.bone(b), Dof::X, t, 1.0, x * (w + 0.10 - 0.80), Ease::Oil); s.go(rig.bone(b), Dof::X, t + 2.6, 1.2, 0.0, Ease::Oil); }
    s.end(11.0);
}

// ---------------------------------------------------------------------------------------------------------------- the press

struct Press {
    top: Id,
    back: Id,
    tubes: [Id; 3],
    sides: [(Id, f32); 2],
    gates: [(Id, f32); 2],
    /// which gate shuts first
    first: usize,
    /// half the size of what is made
    half: f32,
}
impl Press {
    fn of(s: &mut Score, rig: &Rig, half: f32) -> Press {
        let b = |n: &str| rig.bone(n);
        let p = Press { top: b("top"), back: b("back"), tubes: [b("back.t0"), b("back.t1"), b("back.t2")], sides: [(b("side.l"), -1.0), (b("side.r"), 1.0)], gates: [(b("gate.l"), 1.0), (b("gate.r"), -1.0)], first: s.dice.below(2) as usize, half };
        for (g, d) in p.gates { s.set(g, Dof::RY, d * 78.0); }
        s.set(b("bale"), Dof::Size, -1.0);
        s.set(b("cloth"), Dof::Size, -1.0);
        p
    }
    fn mid(&self) -> f32 {
        BED + self.half
    }
    fn room(&self) -> Spot {
        Spot::at([0.0, self.mid(), MID])
    }
    fn gate(&self, s: &mut Score, t: f32, shut: bool) -> f32 {
        let mut t = t;
        for i in if shut { [self.first, 1 - self.first] } else { [1 - self.first, self.first] } {
            let (g, d) = self.gates[i];
            let long = s.dice.range(0.55, 0.95);
            let e = if shut { *s.dice.pick(&[Ease::Hit, Ease::Oil, Ease::Snap]) } else { Ease::Soft };
            s.go(g, Dof::RY, t, long, if shut { 0.0 } else { d * 78.0 }, e);
            s.sound(if shut { t + long } else { t }, if shut { "arm.mill.latch" } else { "arm.mill.unlatch" }, Spot::at([d * -0.6, 1.4, 0.3]), 0.8, 1.0);
            t += long * s.dice.range(0.5, 1.0);
        }
        t + 0.4
    }
    /// The underside of the great ram goes to such a height over the bed; whoever is under it knows it.
    fn lid(&self, s: &mut Score, whom: &[u8], t: f32, long: f32, high: f32, e: Ease) -> f32 {
        s.go(self.top, Dof::Y, t, long, BED + high - LID, e);
        for w in whom { s.wall(*w, 1, t, long, high - self.half, e); }
        s.hum_to(t, long, "arm.on.mill.ram", Spot::on(self.top, [0.0; 3]), [0.5, 0.8], [1.0, 0.8]);
        t + long
    }
    fn lid_up(&self, s: &mut Score, t: f32, long: f32) -> f32 {
        s.go(self.top, Dof::Y, t, long, 0.0, Ease::Oil);
        s.sound(t, "arm.mill.vent", Spot::on(self.top, [0.0; 3]), 0.8, 0.9);
        s.fx(t, 1.0, Fx::Steam, Spot::at([0.0, 1.4, 0.6]), [0.0, 0.4, -1.0], 1.2);
        t + long
    }
    /// The two sides come to so far from the middle, one a little after the other.
    fn sides(&self, s: &mut Score, t: f32, long: f32, half: f32, lag: f32) -> f32 {
        let i = s.dice.below(2) as usize;
        for (n, i) in [i, 1 - i].into_iter().enumerate() { let (b, x) = self.sides[i]; s.go(b, Dof::X, t + lag * n as f32, long, x * (half - 0.80), Ease::Oil); }
        s.hum(t, long + lag, "arm.on.mill.ram", Spot::at([1.6, 1.0, MID]), 0.6, 0.9);
        t + long + lag
    }
    /// What pushes from behind stands so far before where it rests (nought or less), its three lengths after it.
    fn behind(&self, s: &mut Score, t: f32, long: f32, z: f32, e: Ease) -> f32 {
        s.go(self.back, Dof::Z, t, long, z, e);
        for (i, b) in self.tubes.into_iter().enumerate() { s.go(b, Dof::Z, t, long, z * (3 - i) as f32 / 3.0, e); }
        t + long
    }
    /// Everything there is, for as long as it takes.
    fn holds(&self, s: &mut Score, t: f32, hold: f32, hard: f32) -> f32 {
        let at = Spot::at([0.0, 0.9, MID]);
        s.hum_to(t, hold, "arm.on.mill.strain", at, [0.6, 1.0], [0.9, 1.12]);
        s.cue(t + 0.2, What::Hurt(1.0));
        s.cue(t + hold * 0.5, What::Jolt(0.7 * hard));
        s.sound(t + hold * 0.5, "arm.mill.press_home", at, 1.0, 1.0);
        s.fx(t + 0.1, hold, Fx::Steam, Spot::at([1.0, 1.0, 0.44]), [0.7, 0.3, -0.7], 0.7);
        s.fx(t + 0.3, hold, Fx::Steam, Spot::at([-1.0, 1.3, 0.44]), [-0.7, 0.3, -0.7], 0.5);
        s.fx(t + hold * 0.45, 0.7, Fx::Gush, Spot::at([0.0, 0.52, 0.42]), [0.0, 0.0, -1.0], 1.4);
        s.fx(t + hold * 0.5, 0.3, Fx::Crackle, Spot::at([0.1, 0.9, 0.9]), [0.0, 0.0, -1.0], 1.0);
        s.go(self.top, Dof::Y, t + hold * 0.5, 0.10, s.now(self.top, Dof::Y, t) - 0.01, Ease::Hit);
        t + hold
    }
}
/// The Packer, on his slide.
struct Packer {
    body: Id,
    neck: Id,
}
impl Packer {
    fn of(s: &mut Score, rig: &Rig) -> Packer {
        let p = Packer { body: rig.bone("packer"), neck: rig.bone("packer.neck") };
        s.set(p.body, Dof::Y, -0.6);
        p
    }
    /// He comes to such a height with his eyes, and looks there.
    fn goes(&self, s: &mut Score, t: f32, eyes: f32, at: Option<Spot>) -> f32 {
        let y = (eyes - 0.24 - SLIDE[1]).clamp(-1.85, 0.15);
        let was = s.now(self.body, Dof::Y, t);
        let secs = 0.35 + 0.55 * (y - was).abs();
        let e = *s.dice.pick(&[Ease::Snap, Ease::Soft, Ease::Oil]);
        s.go(self.body, Dof::Y, t, secs, y, e);
        s.hum(t, secs, "arm.on.mill.rail", Spot::On(self.body, Vec3::ZERO), 0.25, 1.6);
        s.heeds(self.neck, t + secs * 0.3, 0.5, at, 150.0, 8.0);
        t + secs
    }
}

/// How large a mould somebody needs, half of it.
fn mould(j: &Job) -> f32 {
    if j.tall > 2.3 { 0.5 } else if j.tall > 1.95 || j.option == 0 && j.tall > 1.85 { 0.375 } else { 0.25 }
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let torso = j.has & Part::Torso.bit() != 0;
    let d = dock::Dock::of(rig);
    if j.option == 5 && torso { pair(&mut s, rig, j, &d); return s.done(); }
    if j.option == 4 || !torso { s.set(d.frame, Dof::Size, -1.0); bits(&mut s, rig, j); return s.done(); }
    let half = mould(j) * if j.option == 2 { 0.88 } else { 1.0 };
    let p = Press::of(&mut s, rig, half);
    let boss = Packer::of(&mut s, rig);
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    let m = Hands::new(j.cruel, 0.25, 1.1 - 0.25 * j.cruel);
    let turn = if j.option == 3 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
    let t = d.comes(&mut s, rig, j);
    if j.awake { let q = s.dice.range(0.3, 0.8); s.say(t * q, Voice::Victim, "here"); }
    s.sees(0, 0.4, Some(Spot::On(boss.neck, Vec3::Y * 0.3)));
    boss.goes(&mut s, t * 0.4, 2.7, Some(Spot::limb(J::Face, [0.0; 3])));
    s.say(t * 0.8, Voice::Head, if half > 0.45 { "size100" } else if half > 0.3 { "size75" } else { "size50" });
    // ---- down before it, face to the gallery; behind their back the tongs come out
    let t = d.lowers(&mut s, t + 0.2, 1.9 + 0.5 * j.cruel, dock::DROP);
    s.sees(0, t - 0.8, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.3, 1.6, -4.0]) }));
    let t = drawn_in(&mut s, rig, j, &d, 0, &m, &mut l, &mut r, t, 0.0);
    boss.goes(&mut s, t - 1.0, 1.9, Some(Spot::limb(J::Face, [0.0; 3])));
    let t = if j.at != Vec3::ZERO && s.dice.chance(0.15 + 0.35 * j.cruel) { boss.goes(&mut s, t, j.at.y.clamp(1.2, 2.2), Some(Spot::At(j.at))); s.turns_to_you(&mut [&mut l, &mut r], j.at).max(t) } else { t };
    // ---- the gate shuts: one hand, then the other between its fingers
    let t = if j.option == 3 { let q = s.seat(0, t + 0.1, 0.9, stood(j, 0.0), turn, Ease::Soft); s.say(t + 0.2, Voice::Head, "round"); q + 0.1 } else { t };
    let wait = s.dice.range(0.1, 0.6);
    let shut = p.gate(&mut s, t + wait, true);
    let t = under_it(&mut s, j, &p, &boss, &m, &mut l, &mut r, shut, turn);
    // ---- it lets go: the ram first; then the ribs open, and one sees who it is
    let t = if j.option == 2 { twice(&mut s, &p, &boss, t) } else { t };
    p.lid_up(&mut s, t, m.secsish(1.6));
    for (b, x) in p.sides { s.go(b, Dof::X, t + 0.5, 1.2, x * 0.02, Ease::Oil); }
    boss.goes(&mut s, t + 0.3, 1.35, Some(p.room()));
    let t = p.gate(&mut s, t + 0.9, false);
    out_it_goes(&mut s, rig, j, &p, &boss, &m, t + 0.1, &[0], Quat::IDENTITY);
    s.done()
}
/// Standing on the bed, `x` to the side.
fn stood(j: &Job, x: f32) -> Spot {
    Spot::at([x, BED + if j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0 { 0.772 } else { 0.12 } * j.tall / 1.65, MID - 0.05])
}

/// Two tongs from behind, under the arms or above the elbows; the frame lets go; and they are drawn in backwards, over the rollers, over the sill, with their heels dragging. Says when they
/// stand on the bed.
#[allow(clippy::too_many_arguments)]
fn drawn_in(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, who: u8, m: &Hands, l: &mut Hand, r: &mut Hand, t: f32, x: f32) -> f32 {
    let k = j.tall / 1.65;
    let of = |q: J, o: P3| if who == 0 { Spot::limb(q, o) } else { Spot::Of(who, q, o.into()) };
    for (h, (e, sh, p, q)) in [(&mut *r, (J::ElbowL, J::ShoulderL, Part::ArmL, -1.0f32)), (&mut *l, (J::ElbowR, J::ShoulderR, Part::ArmR, 1.0))] {
        h.t = h.t.max(t - 2.2);
        let at = if j.has & p.bit() != 0 { of(e, [0.0, 0.08, 0.0]) } else { of(sh, [q * 0.02, -0.06, 0.0]) };
        s.point(h, Way::Dir(Vec3::new(-q * 0.35, -0.35, -1.0)), 0.6);
        s.open(h, 1.0, 0.4, Ease::Out);
        s.comes_near(h, m, at, Vec3::new(q * 0.5, 0.1, 1.0), 0.34);
        if j.cruel > 0.6 && s.dice.chance(0.6) { let w = s.dice.range(0.4, 1.4); s.shake(h, w, 0.005, 6.0); s.wait(h, w); s.sees(who, h.t - 0.2, Some(Spot::On(rig.arms[h.arm].tool, Vec3::ZERO))); }
        s.grips(h, m, at);
    }
    let t = s.meet(&mut [l, r]).max(t);
    s.fight(who, t - 0.1, 0.2, if j.awake { (0.6 + j.fight * 0.4).min(1.0) } else { 0.0 });
    if j.awake { s.say(t, Voice::Victim, "behind"); }
    // ---- the frame opens, feet first
    let mut end = t;
    for (i, a) in [J::AnkleL, J::AnkleR, J::WristL, J::WristR].into_iter().enumerate() {
        let q = t + 0.1 + 0.14 * i as f32;
        d.lets_go(s, a, q);
        let was = Spot::On(match a { J::WristL => d.cuffs[0], J::WristR => d.cuffs[1], J::AnkleL => d.loops[0], _ => d.loops[1] }, Vec3::ZERO);
        s.pin(who, a, q, 0.16, was, 0.0, Ease::Out);
        end = end.max(q + 0.16);
    }
    let up = d.lowers(s, end + 0.1, 1.5, 0.0);
    let _ = up;
    // ---- in, backwards; whoever fights gets a foot against the sill, and it takes a second pull
    let to = stood(j, x);
    let secs = m.secsish(1.7);
    let sill = j.awake && j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0 && s.dice.chance(0.15 + 0.6 * j.fight);
    let hung = 1.42 - (k - 1.0) * 0.26;
    let t = end + 0.05;
    s.sound(t, "arm.mill.strain", Spot::at([0.0, 1.6, -0.4]), 0.6, 1.0);
    for (i, r) in ROLL.into_iter().enumerate().skip(2).take(5) { let q = t + 0.05 * i as f32; s.spin(rig.bone(r), Vec3::X, q, 0.15, 0.9); s.spin(rig.bone(r), Vec3::X, q + 0.6, 0.8, 0.0); }
    s.hum(t, 0.9, "arm.on.mill.belt", Spot::at([0.0, TOP, ROLLS]), 0.3, 1.3);
    let Spot::At(to_) = to else { return t };
    let t = if sill {
        let foot = if s.dice.chance(0.5) { J::AnkleL } else { J::AnkleR };
        let a = s.seat(who, t, secs * 0.55, Spot::at([x, (hung + to_.y) * 0.5 + 0.04, 0.34]), Quat::from_rotation_x(0.16), Ease::Oil);
        s.pin(who, foot, t + secs * 0.2, secs * 0.3, Spot::at([if foot == J::AnkleL { -0.44 } else { 0.44 }, 0.72, 0.12]), 0.9, Ease::Snap);
        s.sound(a, "arm.mill.drop", Spot::at([0.4, 0.7, 0.1]), 0.5, 1.4);
        let w = s.dice.range(0.6, 1.5);
        for h in [&mut *l, &mut *r] { h.t = a; s.shake(h, w, 0.010, 13.0); }
        s.hum(a, w, "arm.on.mill.strain", Spot::at([0.0, 1.5, 0.4]), 0.6, 1.2);
        s.say(a + 0.2, Voice::Head, "foot");
        s.pin(who, foot, a + w - 0.1, 0.12, Spot::at([if foot == J::AnkleL { -0.40 } else { 0.40 }, 0.72, 0.14]), 0.0, Ease::Out);
        s.seat(who, a + w, 0.45, to, Quat::IDENTITY, Ease::Hit)
    } else {
        s.seat(who, t, secs, to, Quat::IDENTITY, *s.dice.clone().pick(&[Ease::Oil, Ease::Soft, Ease::Notch(2)]))
    };
    s.sound(t, "arm.mill.drop", Spot::at([x, BED, MID]), 0.7, 0.8);
    s.cue(t, What::Jolt(0.05));
    d.sends_off(s, up.max(t - 0.6));
    l.t = l.t.max(t);
    r.t = r.t.max(t);
    t
}

/// The great ram, and what they do under it. Sat down and tucked in first by whoever wants to have it done; or left standing, for whoever wants to see how long they hold it up.
#[allow(clippy::too_many_arguments)]
fn under_it(s: &mut Score, j: &Job, p: &Press, boss: &Packer, m: &Hands, l: &mut Hand, r: &mut Hand, shut: f32, turn: Quat) -> f32 {
    let k = j.tall / 1.65;
    let half = p.half;
    let legs = j.has & (Part::LegL.bit() | Part::LegR.bit()) != 0;
    let slow = j.option == 1;
    let stands = slow || j.cruel > 0.5;
    let room = p.room();
    let Spot::At(st) = stood(j, 0.0) else { return shut };
    if j.awake { s.say(shut, Voice::Victim, "press"); }
    s.sees(0, shut - 0.3, Some(Spot::On(p.top, Vec3::ZERO)));
    let folds = |s: &mut Score, t: f32, long: f32, e: Ease| { s.fold(0, t, long, 1.0, e); s.seat(0, t, long * 0.95, Spot::at([0.0, BED + 0.30 * k, MID + if j.option == 3 { -0.10 } else { 0.10 }]), turn, e); };
    let mut t;
    let tall = if legs { j.tall } else { 0.95 * k };
    if stands {
        // ---- it comes down to where they can reach it, and rests on them
        for h in [&mut *l, &mut *r] { s.open(h, 1.0, 0.25, Ease::Out); s.wait(h, 0.2); s.home(h, 1.1); }
        t = shut + 0.3 + j.cruel * s.dice.range(0.4, 1.6);
        s.sound(t - 0.3, "arm.mill.valve", Spot::on(p.top, [0.0; 3]), 0.7, 1.0);
        s.chamber(0, t, room, Quat::IDENTITY, [OPEN[0], LID - p.mid(), OPEN[2]]);
        t = p.lid(s, &[0], t, m.secsish(1.5), tall + 0.05, Ease::Oil);
        s.cue(t, What::Dread(0.6));
        s.sound(t, "arm.mill.press", Spot::on(p.top, [0.0; 3]), 0.5, 1.2);
        boss.goes(s, t - 0.6, (BED + tall * 0.9).min(3.0), Some(Spot::limb(J::Face, [0.0; 3])));
        // both hands against it. For a while they really hold it
        let arms = [(J::WristL, Part::ArmL, -1.0f32), (J::WristR, Part::ArmR, 1.0)];
        for (w, q, x) in arms { if j.awake && j.has & q.bit() != 0 { s.pin(0, w, t - 0.5, 0.35, Spot::on(p.top, [x * 0.20 * k, -0.20, -0.16]), 0.9, Ease::Snap); } }
        s.fight(0, t, 0.3, if j.awake { (j.fight + 0.4).min(1.0) } else { 0.0 });
        if j.awake { s.say(t + 0.3, Voice::Victim, "holding"); }
        let give = 0.10 * k;
        t = p.lid(s, &[0], t + 0.2, 1.0, tall - give, Ease::Notch(3));
        s.seat(0, t - 1.0, 1.0, Spot::At(st - Vec3::Y * give), turn, Ease::Notch(3));
        s.shake(&Hand { t: t - 0.8, ..*l }, 0.1, 0.0, 1.0);
        let long = 0.5 + j.cruel * s.dice.range(0.8, 2.8) * if j.awake { 1.0 } else { 0.2 };
        s.hum(t, long, "arm.on.mill.strain", Spot::on(p.top, [0.0; 3]), 0.5, 1.2);
        s.say(t + long * 0.5, Voice::Head, "nearly");
        t += long;
        for (w, q, x) in arms { if j.has & q.bit() != 0 { s.pin(0, w, t + 0.1, 0.5, Spot::on(p.top, [x * 0.20 * k, -0.20, -0.16]), 0.0, Ease::Out); } }
        // ---- and then they fold
        let (from, to) = (tall - give, half * 2.0 + half * 0.32);
        let steps = if slow { 5 } else { 1 };
        let one = if slow { 1.0 } else { m.secsish(2.4) };
        if !slow { folds(s, t, one * 0.98, Ease::Oil); }
        for i in 0..steps {
            let q = (i + 1) as f32 / steps as f32;
            if slow {
                // (they go down as it does, a fifth at a time)
                s.fold(0, t, one, q, Ease::Notch(2));
                let y = st.y - give + (BED + 0.30 * k - st.y + give) * q;
                s.seat(0, t, one, Spot::at([0.0, y, MID - 0.05 + 0.15 * q]), turn, Ease::Notch(2));
            }
            t = p.lid(s, &[0], t, one, from + (to - from) * q, if slow { Ease::Notch(2) } else { Ease::Oil });
            s.cue(t - 0.3, What::Hurt(0.5 / steps as f32));
            s.sound(t - 0.5, "arm.mill.strain", Spot::at([0.0, 1.0, MID]), 0.7, s.dice.clone().range(0.8, 1.1));
            if slow && i + 1 < steps {
                // he comes down with it, and looks in between the ribs
                let e = boss.goes(s, t, BED + (from + (to - from) * q) * 0.8, Some(Spot::limb(J::Face, [0.0; 3])));
                s.sees(0, t + 0.2, Some(Spot::On(boss.neck, Vec3::Y * 0.3)));
                s.say(e, Voice::Head, ["stage1", "stage2", "stage3", "stage4"][i]);
                if j.awake && i == 1 { s.say(e + 1.2, Voice::Victim, "stage"); }
                if j.awake && i == 3 { s.say(e + 1.0, Voice::Victim, "stage"); }
                t = e.max(t) + 1.4 + j.cruel * 1.2;
            }
        }
        boss.goes(s, t - 0.3, 1.45, Some(room));
    } else {
        // ---- sat down, and tucked in like a shirt: this wrist, that wrist, the knees, the chin
        let t0 = shut + 0.1;
        let low = BED + if legs { 0.22 } else { 0.12 } * k;
        s.sound(t0 - 0.2, "arm.mill.valve", Spot::on(p.top, [0.0; 3]), 0.7, 1.0);
        s.fold(0, t0, 1.1, 0.42, Ease::Soft);
        s.seat(0, t0, 1.1, Spot::at([0.0, low + 0.10, MID + 0.08]), turn, Ease::Oil);
        for (h, x, q) in if j.option == 3 { [(&mut *l, -1.0f32, J::ShoulderL), (&mut *r, 1.0, J::ShoulderR)] } else { [(&mut *l, 1.0f32, J::ShoulderR), (&mut *r, -1.0, J::ShoulderL)] } { h.t = t0 - 0.1; s.point(h, Way::DOWN, 0.5); s.to(h, Spot::limb(q, [x * 0.03, 0.08, 0.0]), 0.4, Ease::Soft); s.open(h, 0.3, 0.3, Ease::Soft); s.wait(h, 0.8); }
        s.say(t0 + 0.2, Voice::Head, "sit");
        boss.goes(s, t0 + 0.4, 1.75, Some(Spot::limb(J::Face, [0.0; 3])));
        let mut out: Vec<(J, Part)> = vec![(J::WristL, Part::ArmL), (J::WristR, Part::ArmR), (J::KneeL, Part::LegL), (J::KneeR, Part::LegR)].into_iter().filter(|q| j.has & q.1.bit() != 0).collect();
        if s.dice.chance(0.5) && out.len() > 1 { out.swap(0, 1); }
        if s.dice.chance(0.4) { out.reverse(); }
        let many = s.dice.int(2, 4) as usize;
        out.truncate(many.max(1));
        let mut t = t0 + 1.2;
        for (n, (w, q)) in out.into_iter().enumerate() {
            let round = if j.option == 3 { -1.0 } else { 1.0 };
            let x = q.side() * round;
            let h = if x < 0.0 { &mut *r } else { &mut *l };
            h.t = h.t.max(t - 0.4);
            let at = Spot::limb(w, [0.0, 0.0, 0.0]);
            s.point(h, Way::To(at), 0.3);
            s.comes_near(h, m, at, Vec3::new(x * round * 0.6, 0.6, -0.5 * round), 0.22);
            s.to(h, at, 0.25, Ease::Soft);
            s.open(h, 0.10, 0.2, Ease::Snap);
            s.wait(h, 0.2);
            if q.arm() {
                // (across the shins, where it will be wanted)
                let to = Spot::at([x * 0.10, low + 0.30 * k, MID - 0.22 * k * round]);
                s.pin(0, w, h.t, 0.55, to, 0.9, Ease::Soft);
                s.wait(h, 0.55);
                s.pin(0, w, h.t + 0.3, 0.4, to, 0.0, Ease::Out);
            } else { s.wait(h, 0.35); }
            s.sound(h.t, "arm.mill.tap", at, 0.35, 0.8);
            s.open(h, 0.8, 0.2, Ease::Out);
            s.to(h, at.off([x * round * 0.10, 0.20, 0.0]), 0.3, Ease::Out);
            if n == 0 { s.say(h.t - 0.4, Voice::Head, "tuck"); }
            t = h.t;
        }
        s.fold(0, t - 0.8, 1.2, 0.85, Ease::Soft);
        // the chin: one finger under it
        if j.has & Part::Head.bit() != 0 {
            let h = if s.dice.chance(0.5) { &mut *l } else { &mut *r };
            h.t = h.t.max(t);
            let c = Spot::limb(J::Face, [0.0, -0.14, 0.02]);
            s.point(h, Way::Dir(Vec3::new(0.0, -0.2, 1.0)), 0.3);
            s.open(h, 0.0, 0.2, Ease::Soft);
            s.to(h, c.off([0.0, -0.05, -0.10]), 0.6, Ease::Soft);
            s.to(h, c, 0.35, Ease::Soft);
            s.say(h.t, Voice::Head, "chin");
            s.wait(h, 0.5);
            s.to(h, c.off([0.1, -0.05, -0.30]), 0.3, Ease::Out);
            t = h.t;
        }
        s.home(l, 1.0);
        s.home(r, 1.0);
        let t0 = t + 0.1;
        s.chamber(0, t0, room, Quat::IDENTITY, [OPEN[0], LID - p.mid(), OPEN[2]]);
        s.fold(0, t0 + 0.4, 1.8, 1.0, Ease::Oil);
        s.seat(0, t0 + 0.4, 1.8, Spot::at([0.0, BED + 0.30 * k, MID + if j.option == 3 { -0.10 } else { 0.10 }]), turn, Ease::Oil);
        boss.goes(s, t0 + 0.6, 1.45, Some(room));
        let t = p.lid(s, &[0], t0, m.secsish(2.4), half * 2.32, Ease::Oil);
        return pressed(s, p, m, t, slow);
    }
    pressed(s, p, m, t, slow)
}
/// The last of it, from all sides: a hand's breadth each, and then for as long as it takes.
fn pressed(s: &mut Score, p: &Press, m: &Hands, t: f32, slow: bool) -> f32 {
    let half = p.half;
    s.fx(t - 0.6, 1.2, Fx::Oil, Spot::at([0.4, 0.55, 0.46]), [0.0, -0.2, -1.0], 1.0);
    let lag = s.dice.range(0.1, 0.7);
    let long = m.secsish(1.9);
    // (or what is behind comes first: it is all one)
    let back_first = s.dice.chance(0.35);
    let far = -(0.78 - half);
    let sides = |s: &mut Score, t: f32| { let e = p.sides(s, t, long, half, lag); s.wall(0, 0, t + lag * 0.5, long, half, Ease::Oil); s.fx(e - 0.9, 0.9, Fx::Gush, Spot::at([s.dice.clone().range(-0.4, 0.4), 0.56, 0.44]), [0.0, 0.1, -1.0], 1.0); e };
    let back = |s: &mut Score, t: f32| { let long = m.secsish(1.5); s.wall(0, 2, t, long, half, Ease::Oil); s.hum(t, long, "arm.on.mill.ram", Spot::at([0.0, 1.0, 2.4]), 0.6, 1.0); p.behind(s, t, long, far, Ease::Oil) };
    let t = if back_first { let q = back(s, t); sides(s, q - 0.3) } else { let q = sides(s, t); back(s, q - 0.2) };
    let t = p.lid(s, &[0], t - 0.4, m.secsish(1.3), half * 2.0, Ease::Oil);
    s.deed(t, Deed::Crush(0.6));
    // ---- everything there is
    let hold = if slow { 3.4 } else { s.dice.range(1.4, 2.4) };
    s.drives(0, t, hold * 0.8, 1.0, Ease::Oil);
    s.fight(0, t + hold * 0.4, 0.4, 0.0);
    let e = p.holds(s, t, hold, 1.0);
    s.deed(t + hold * 0.9, Deed::Crush(1.0));
    // (a corner that has stayed round gets it once more)
    if s.dice.chance(0.35) { let u = s.now(p.top, Dof::Y, e); s.go(p.top, Dof::Y, e, 0.4, u + 0.10, Ease::Oil); s.go(p.top, Dof::Y, e + 0.45, 0.28, u, Ease::Hit); s.cue(e + 0.73, What::Jolt(0.5)); s.sound(e + 0.73, "arm.mill.press_home", Spot::at([0.0, 1.0, MID]), 0.8, 1.1); s.say(e + 0.1, Voice::Head, "corner"); return e + 0.9; }
    e
}
/// Let go, and once more, from the other side.
fn twice(s: &mut Score, p: &Press, boss: &Packer, t: f32) -> f32 {
    s.say(t, Voice::Head, "twice");
    for (b, _) in p.sides { let was = s.now(b, Dof::X, t); s.go(b, Dof::X, t, 0.6, was * 0.55, Ease::Oil); s.go(b, Dof::X, t + 2.0, 1.1, was, Ease::Oil); }
    s.go(p.top, Dof::Y, t, 0.9, BED + p.half * 2.0 + 0.55 - LID, Ease::Oil);
    // it is turned over in there
    let q = t + 0.7;
    s.moves_room(0, q, 0.35, Spot::at([0.0, p.mid() + 0.12, MID]), Quat::from_rotation_z(0.6), Ease::Out);
    s.moves_room(0, q + 0.35, 0.35, p.room(), Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Ease::In);
    s.sound(q + 0.7, "arm.mill.drop", p.room(), 0.9, 0.7);
    s.cue(q + 0.7, What::Jolt(0.3));
    boss.goes(s, q, 1.5, Some(p.room()));
    s.go(p.top, Dof::Y, t + 2.4, 0.55, BED + p.half * 2.0 - LID, Ease::Hit);
    s.cue(t + 2.95, What::Jolt(1.0));
    s.cue(t + 2.95, What::Hurt(1.0));
    s.sound(t + 2.95, "arm.mill.press_home", Spot::at([0.0, 1.0, MID]), 1.0, 0.85);
    s.fx(t + 2.95, 0.4, Fx::Shards, Spot::at([0.0, 0.9, 0.7]), [0.0, 0.3, -1.0], 1.0);
    t + 4.0
}

/// With a push from behind, over the sill, on to the rollers. He wants to see it; and what he sees looks back. Wired, stamped, clipped; and away.
#[allow(clippy::too_many_arguments)]
fn out_it_goes(s: &mut Score, rig: &Rig, j: &Job, p: &Press, boss: &Packer, m: &Hands, t: f32, whom: &[u8], up: Quat) {
    let half = p.half;
    let bale = rig.bone("bale");
    let as_bale = whom.is_empty() || j.option == 4 || j.has & Part::Torso.bit() == 0;
    // each has a place in the block of their own: that is kept
    let lies = |x: f32, z: f32, q: Quat, i: usize| { let off = if whom.len() > 1 { Vec3::X * [-1.0f32, 1.0][i] * half * 0.5 } else { Vec3::ZERO }; Vec3::new(x, TOP + half + if z > -0.3 { BED - TOP } else { 0.0 }, z) + q * off };
    let mut q = up;
    let push = m.secsish(1.9);
    let far = ROLLS + half + 0.03 - (MID + 0.78);
    let e = p.behind(s, t, push, far, Ease::Oil);
    s.hum(t, push, "arm.on.mill.ram", Spot::On(p.back, Vec3::ZERO), 0.6, 1.1);
    let turn = if j.option == 2 { Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
    if !as_bale { for (i, w) in whom.iter().enumerate() { s.moves_room(*w, t, push, Spot::At(lies(0.0, ROLLS, q, i)), q * turn, Ease::Oil); } }
    if as_bale { s.go(bale, Dof::Z, t, push, ROLLS - MID, Ease::Oil); s.go(bale, Dof::Y, t + push * 0.6, push * 0.4, half - 0.25 + TOP - BED, Ease::Oil); if !whom.is_empty() { head_to(s, t, push, Vec3::new(0.0, TOP + half, ROLLS - half + 0.185), Ease::Oil); } }
    s.sound(t + push * 0.3, "arm.mill.cube_out", Spot::at([0.0, 0.7, 0.4]), 0.8, 1.0);
    s.cue(e, What::Jolt(0.3));
    s.sound(e, "arm.mill.drop", Spot::at([0.0, TOP, ROLLS]), 0.8, 0.6);
    p.behind(s, e + 0.1, 1.6, 0.0, Ease::Oil);
    // ---- the moment after. The eyes are shut; then they are not
    boss.goes(s, t + push * 0.4, 1.30, Some(Spot::at([0.0, TOP + half, ROLLS])));
    for w in whom {
        if !j.awake { continue; }
        for i in 0..2 { s.lid(*w, i, t - 0.4, 0.2, Some(0.0)); s.lid(*w, i, e + 0.5 + 0.16 * i as f32 + 0.5 * *w as f32, 0.45, Some(1.15)); s.lid(*w, i, e + 1.7, 0.09, Some(0.0)); s.lid(*w, i, e + 1.82, 0.12, Some(1.0)); s.lid(*w, i, e + 2.6, 0.3, None); }
        s.fight(*w, e, 0.5, 0.25);
        s.sees(*w, e + 0.6, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.4, 1.5, -4.0]) }));
    }
    if j.awake && !whom.is_empty() { s.say(e + 1.0, Voice::Victim, if whom.len() > 1 { "both" } else { "cube" }); }
    // (whoever has time turns it round once, a quarter at a time, and looks at every side)
    let mut e = e + 0.5;
    if j.cruel > 0.55 && !as_bale && s.dice.chance(0.75) {
        s.say(e + 0.2, Voice::Head, "sides");
        let way = s.dice.sign();
        for n in 1..=4 {
            q = up * Quat::from_rotation_y(way * n as f32 * std::f32::consts::FRAC_PI_2);
            for (i, w) in whom.iter().enumerate() { s.moves_room(*w, e, 0.65, Spot::At(lies(0.0, ROLLS, q, i)), q * turn, Ease::Soft); }
            s.hum(e, 0.65, "arm.on.mill.belt", Spot::at([0.0, TOP, ROLLS]), 0.35, 0.7);
            e += 0.65 + s.dice.range(0.2, 0.6);
        }
    }
    // ---- wired and numbered
    let mut tag = s.hand_at(rig.arm("tagger"), e - 0.2);
    let on = Spot::at([-0.12, TOP + half * 2.0, ROLLS + 0.02]);
    s.point(&tag, Way::DOWN, 0.4);
    s.comes_near(&mut tag, m, on, Vec3::Y, 0.30);
    for i in 0..s.dice.int(1, 2) {
        s.to(&mut tag, on, 0.16, Ease::Hit);
        s.sound(tag.t, "arm.mill.stamp", on, 0.9, 1.0 + i as f32 * 0.05);
        s.cue(tag.t, What::Jolt(0.1));
        s.fx(tag.t, 0.12, Fx::Dust, on, [0.0, 1.0, 0.0], 0.8);
        s.to(&mut tag, on.off([0.0, 0.22, 0.0]), 0.3, Ease::Out);
    }
    s.deed(tag.t - 0.4, Deed::Stamp);
    s.home(&mut tag, 0.9);
    s.say(tag.t - 0.8, Voice::Head, "done");
    // ---- and away on the rollers: he watches it as far as he can
    let t = tag.t - 0.5;
    let out = rig.socket("out.1").at;
    let away = (-out.x) / 1.15;
    for r in ROLL { s.spin(rig.bone(r), Vec3::Z, t, 0.3, 1.15 / (0.085 * std::f32::consts::TAU)); s.spin(rig.bone(r), Vec3::Z, t + away, 0.5, 0.0); }
    s.hum(t, away, "arm.on.mill.belt", Spot::at([-1.0, TOP, ROLLS]), 0.4, 0.8);
    if as_bale { s.go(bale, Dof::X, t + 0.15, away, out.x, Ease::Line); if !whom.is_empty() { head_to(s, t + 0.15, away, Vec3::new(out.x, TOP + half, ROLLS - half + 0.185), Ease::Line); } } else { for (i, w) in whom.iter().enumerate() { s.moves_room(*w, t + 0.15, away, Spot::At(lies(out.x, ROLLS, q, i)), q * turn, Ease::Line); } }
    s.heeds(boss.neck, t + 0.3, 0.8, Some(Spot::at([-2.4, 0.9, ROLLS])), 150.0, 8.0);
    s.heeds(boss.neck, t + away - 0.4, 0.6, None, 150.0, 8.0);
    s.sound(t + away - 0.25, "arm.mill.clip", Spot::at([out.x, TOP, ROLLS]), 0.8, 1.0);
    if j.has != 0 { s.deed(t + away + 0.15, Deed::Pass(1)); }
    s.end(t + away + 0.3);
}
/// The head that has been packed into the front of a bale goes along with it: its middle is there then.
fn head_to(s: &mut Score, t: f32, long: f32, mid: Vec3, e: Ease) {
    s.moves_room(0, t, long, Spot::At(mid), Quat::IDENTITY, e);
}

/// What is loose: laid in crosswise, thighs below, then arms, hands inwards, as one packs a suitcase; and somebody's head on the top of it with the face to the front.
fn bits(s: &mut Score, rig: &Rig, j: &Job) {
    let big = j.option != 2;
    let p = Press::of(s, rig, if big { 0.25 } else { 0.22 });
    let boss = Packer::of(s, rig);
    let m = Hands::new(j.cruel, 0.25, 1.1);
    let (mut l, mut r) = (s.hand_at(rig.arm("left"), 0.3), s.hand_at(rig.arm("right"), 0.6));
    let (bale, bung) = (rig.bone("bale"), rig.bone("bung"));
    let head = j.has & Part::Head.bit() != 0;
    let limbs: Vec<Part> = [Part::LegL, Part::LegR, Part::ArmL, Part::ArmR].into_iter().filter(|q| j.has & q.bit() != 0).collect();
    let k = (j.tall / 1.65).max(0.6);
    boss.goes(s, 0.3, 1.9, Some(p.room()));
    let mut t = 0.6;
    let mut things = vec![];
    if head {
        // the head waits on the rollers, and has to look on
        let at = Spot::at([0.95, TOP + 0.02, ROLLS]);
        s.perch(0, 0.0, 0.0, at, Quat::from_rotation_y(-2.4), Ease::Line);
        s.fight(0, 0.0, 0.1, if j.awake { 0.4 } else { 0.0 });
        s.sees(0, 0.0, Some(p.room()));
        if j.awake { s.say(1.2, Voice::Victim, "bits"); }
    }
    for (i, q) in limbs.iter().copied().enumerate() {
        let x0 = 0.35 - 0.36 * i as f32;
        let lies = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(q.side() * 0.1);
        let g = s.limb(q, Spot::at([x0, TOP + 0.07, ROLLS + 0.26]), lies);
        things.push((g, q, x0));
    }
    // ---- they are taken from the rollers one by one; each is turned over, and found a place
    for (i, (g, q, x0)) in things.iter().copied().enumerate() {
        let h = if x0 < 0.0 { &mut r } else { &mut l };
        h.t = h.t.max(t);
        // (by its middle, from above. Where it lies, and not the thing itself: once it is held it is wherever the hand is)
        let at = Spot::at([x0, TOP + 0.08, ROLLS + 0.14]);
        s.point(h, Way::DOWN, 0.4);
        s.to(h, Spot::at([x0, TOP + 0.36, ROLLS + 0.38]), 0.7, Ease::Stalk);
        s.open(h, 1.0, 0.2, Ease::Out);
        s.to(h, at, 0.3, Ease::Soft);
        s.open(h, 0.10, 0.2, Ease::Snap);
        s.wait(h, 0.2);
        s.take(rig, h, g, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
        s.over(h, Spot::at([0.10 * q.side(), 1.62, 0.30]), 0.8, Ease::Soft, [0.0, 0.30, 0.0]);
        let deg = s.dice.sign() * s.dice.range(60.0, 180.0);
        s.roll(h, deg, 0.6, Ease::Snap);
        s.wait(h, 0.2 + 0.5 * j.cruel);
        // crosswise on the one before
        let y = BED + 0.09 + 0.085 * i as f32;
        let across = if i % 2 == 0 { std::f32::consts::FRAC_PI_2 } else { 0.0 };
        let spot = if i % 2 == 0 { Spot::at([-0.24 * q.side(), y, MID + [-0.12, 0.10][i / 2 % 2]]) } else { Spot::at([[0.12, -0.10][i / 2 % 2], y, MID + 0.28]) };
        let lies = if i % 2 == 0 { Quat::from_rotation_z(-q.side() * std::f32::consts::FRAC_PI_2) } else { Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) };
        let _ = across;
        s.over(h, spot.off([0.0, 0.55, 0.0]), 0.8, Ease::Soft, [0.0, 0.05, 0.0]);
        s.to(h, spot.off([0.0, 0.16, 0.0]), 0.4, Ease::Soft);
        s.open(h, 1.0, 0.2, Ease::Out);
        let e = s.drop(g, h.t, spot, lies, 0.10);
        s.sound(h.t + 0.15, "arm.mill.drop", spot, 0.5, 1.1);
        s.to(h, spot.off([0.0, 0.34, 0.0]), 0.3, Ease::Out);
        if i == 0 { s.say(h.t, Voice::Head, "pack"); }
        t = e - 0.9;
    }
    let t = s.meet(&mut [&mut l, &mut r]).max(t);
    let mut t = t;
    if things.is_empty() && !head {
        // ---- loads: through the crown, from the hopper; it takes no trouble over them
        for i in 0..3 { let q = 0.5 + i as f32 * 0.6; s.fx(q, 0.5, Fx::Shards, Spot::at([0.0, 3.0, MID + 0.2]), [0.0, -1.0, 0.0], 1.8); s.fx(q + 0.5, 0.6, Fx::Dust, Spot::at([0.0, BED + 0.1, MID]), [0.0, 0.8, -0.6], 1.6); s.sound(q + 0.5, "arm.mill.drop", Spot::at([0.0, BED, MID]), 0.9, 0.7 + 0.15 * i as f32); s.cue(q + 0.5, What::Jolt(0.15)); }
        s.go(bale, Dof::Size, 0.8, 0.02, 0.10, Ease::Line);
        s.go(bale, Dof::Y, 0.79, 0.01, 1.2, Ease::Line);
        s.go(bale, Dof::RY, 0.79, 0.01, 30.0, Ease::Line);
        s.go(bale, Dof::Y, 0.82, 0.38, 0.03, Ease::Drop);
        s.home(&mut l, 1.0);
        s.home(&mut r, 1.0);
        t = 2.6;
        s.say(1.4, Voice::Head, "metal");
    }
    if head {
        // ---- and the head, last; it is held up, and turned round, so that the face is in front
        let h = &mut l;
        s.point(h, Way::DOWN, 0.4);
        let crown = Spot::limb(J::Head, [0.0, 0.10, 0.0]);
        s.open(h, 1.0, 0.3, Ease::Out);
        s.comes_near(h, &m, crown, Vec3::Y, 0.28);
        s.to(h, crown, 0.35, Ease::Soft);
        s.open(h, 0.25, 0.2, Ease::Snap);
        s.wait(h, 0.25);
        let g = h.t;
        let high = if limbs.is_empty() { BED + 0.02 } else { BED + 0.26 };
        let a = s.perch(0, g, 0.9, Spot::at([0.55, 1.55, 0.05]), Quat::from_rotation_y(-2.9), Ease::Soft);
        let a = s.perch(0, a + 0.1 + 0.6 * j.cruel, 0.9, Spot::at([0.10, 1.62, 0.45]), Quat::from_rotation_y(-0.2), Ease::Soft);
        s.say(a - 0.6, Voice::Head, "face");
        s.sees(0, a - 0.5, Some(if j.at != Vec3::ZERO { Spot::At(j.at) } else { Spot::at([0.3, 1.6, -4.0]) }));
        let a = s.perch(0, a + 0.1, 1.0, Spot::at([0.0, high + 0.12, MID - 0.10]), Quat::IDENTITY, Ease::Soft);
        let a = s.perch(0, a, 0.35, Spot::at([0.0, high, MID - 0.10]), Quat::IDENTITY, Ease::Soft);
        h.t = a;
        s.open(h, 1.0, 0.2, Ease::Out);
        // (patted, to see whether it sits)
        for _ in 0..2 { s.to(h, crown.off([0.0, 0.12, 0.0]), 0.2, Ease::Out); s.to(h, crown.off([0.0, 0.03, 0.0]), 0.12, Ease::Hit); s.sound(h.t, "arm.mill.tap", crown, 0.3, 1.2); }
        if j.awake { s.say(h.t, Voice::Victim, "company"); }
        t = h.t + 0.2;
    }
    s.home(&mut l, 1.1);
    s.home(&mut r, 1.0);
    // ---- shut, and pressed; nothing of it says anything, or one thing does
    let shut = p.gate(s, t.max(l.t - 0.8), true);
    boss.goes(s, shut - 0.4, 1.45, Some(p.room()));
    if head { let q = shut; s.chamber(0, q, Spot::at([0.0, if limbs.is_empty() { BED + 0.02 } else { BED + 0.26 } + 0.24 * k, MID - 0.10]), Quat::IDENTITY, [0.21 * k, 0.24 * k, 0.21 * k]); s.rolls(0, -9.0, 0.0, 0.0); }
    let t = p.lid(s, &[], shut + 0.1, m.secsish(2.2), 0.72, Ease::Oil);
    let long = m.secsish(1.7);
    // (will not close: something stands up, and it goes up again, and down harder)
    let sticks = s.dice.chance(0.3);
    let t = if sticks { let q = p.lid(s, &[], t, 0.6, 0.64, Ease::Notch(2)); s.sound(q, "arm.mill.slip", Spot::at([0.0, 1.0, MID]), 0.8, 0.7); s.say(q + 0.1, Voice::Head, "sticks"); let q = p.lid(s, &[], q + 0.5, 0.7, 1.05, Ease::Oil); p.lid(s, &[], q + 0.3, 0.6, 0.62, Ease::Hit) } else { t };
    let e = p.sides(s, t, long, p.half, 0.3);
    let e = p.behind(s, e - 0.3, 1.2, -(0.78 - p.half), Ease::Oil);
    // behind the ribs, in the steam, it becomes one thing
    s.fx(e - 1.4, 2.2, Fx::Steam, Spot::at([0.0, 0.9, 0.55]), [0.0, 0.3, -1.0], 2.0);
    for (g, _, _) in &things { s.size(*g, e - 0.9, 0.5, 0.0, Ease::In); }
    s.go(bale, Dof::RY, e - 0.9, 0.3, 0.0, Ease::Soft);
    s.go(bale, Dof::Size, e - 0.8, 0.45, p.half / 0.25 - 1.0, Ease::Soft);
    s.go(bale, Dof::Y, e - 0.8, 0.45, p.half - 0.25, Ease::Soft);
    if head {
        s.go(bung, Dof::Size, 0.0, 0.01, -1.0, Ease::Line);
        s.set(bung, Dof::Size, -1.0);
        for (a, v) in [(0usize, 0.180f32), (1, 0.165), (2, 0.180)] { s.wall(0, a, e - 1.0, 0.9, v * k.min(1.1), Ease::Oil); }
        s.moves_room(0, e - 1.0, 0.9, Spot::at([0.0, p.mid(), MID - p.half + 0.185]), Quat::IDENTITY, Ease::Oil);
        s.cue(e - 0.3, What::Hurt(0.7));
    }
    let t = p.lid(s, &[], e - 0.6, 0.9, p.half * 2.0, Ease::Oil);
    let hold = s.dice.range(1.2, 2.0);
    let t = p.holds(s, t, hold, 0.8);
    s.deed(t - 0.2, Deed::Crush(1.0));
    let t = if j.option == 2 { s.say(t, Voice::Head, "twice"); let u = s.now(p.top, Dof::Y, t); s.go(p.top, Dof::Y, t, 0.6, u + 0.3, Ease::Oil); s.go(p.top, Dof::Y, t + 0.9, 0.35, u, Ease::Hit); s.cue(t + 1.25, What::Jolt(1.0)); s.sound(t + 1.25, "arm.mill.press_home", Spot::at([0.0, 1.0, MID]), 1.0, 0.85); t + 1.8 } else { t };
    p.lid_up(s, t, m.secsish(1.5));
    for (b, x) in p.sides { s.go(b, Dof::X, t + 0.5, 1.2, x * 0.02, Ease::Oil); }
    let t = p.gate(s, t + 0.8, false);
    out_it_goes(s, rig, j, &p, &boss, &m, t + 0.1, if head { &[0] } else { &[] }, Quat::IDENTITY);
}

/// Two. The first sits in the chest and sees the second come. Whether they may look the same way depends on who asks, and on who is asked.
fn pair(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock) {
    let p = Press::of(s, rig, 0.375);
    let boss = Packer::of(s, rig);
    let m = Hands::new(j.cruel, 0.25, 1.15 - 0.25 * j.cruel);
    let k = j.tall / 1.65;
    let (mut l, mut r) = (s.hand(rig.arm("left")), s.hand(rig.arm("right")));
    let t = d.comes(s, rig, j);
    // ---- the other one waits at the gate meanwhile, and looks on
    let gate = Vec3::from(dock::GATE);
    let down = Vec3::Y * (super::hanger::SEAT + (k - 1.0) * 0.26);
    s.seat(1, 0.0, 0.0, Spot::At(gate - down), Quat::from_rotation_y(std::f32::consts::PI), Ease::Line);
    for (w, x) in [(J::WristL, 0.38f32), (J::WristR, -0.38)] { s.pin(1, w, 0.0, 0.0, Spot::At(gate + Vec3::new(x, -1.12, 0.06)), 0.94, Ease::Line); }
    for (w, x) in [(J::AnkleL, 0.16f32), (J::AnkleR, -0.16)] { s.pin(1, w, 0.0, 0.0, Spot::At(gate + Vec3::new(x, -2.44, -0.10)), 0.7, Ease::Line); }
    s.fight(1, 0.0, 0.1, j.fight * 0.6);
    s.sees(1, 0.0, Some(Spot::limb(J::Face, [0.0; 3])));
    s.sees(0, 0.5, Some(Spot::Of(1, J::Face, Vec3::ZERO)));
    if j.awake { s.say(t * 0.5, Voice::Victim, "two"); }
    boss.goes(s, t * 0.5, 2.6, Some(Spot::limb(J::Face, [0.0; 3])));
    s.say(t * 0.85, Voice::Head, "pair");
    let t = d.lowers(s, t + 0.2, 2.0, dock::DROP);
    let side = 0.36;
    let t = drawn_in(s, rig, j, d, 0, &m, &mut l, &mut r, t, -side);
    // ---- sat down on the one side, and turned to where the other will come from
    let sits = |x: f32| Spot::at([x, BED + 0.26 * k, MID + 0.02]);
    let facing = |x: f32, cruel: bool| if cruel { if x < 0.0 { Quat::IDENTITY } else { Quat::from_rotation_y(std::f32::consts::PI) } } else { Quat::IDENTITY };
    s.fold(0, t + 0.1, 1.2, 0.55, Ease::Soft);
    let a = s.seat(0, t + 0.1, 1.2, sits(-side), Quat::IDENTITY, Ease::Soft);
    s.say(t + 0.3, Voice::Head, "over");
    s.sees(0, t, Some(Spot::Of(1, J::Face, Vec3::ZERO)));
    s.fight(0, a, 0.6, if j.awake { 0.25 } else { 0.0 });
    for h in [&mut l, &mut r] { s.open(h, 1.0, 0.3, Ease::Out); s.wait(h, 0.2); s.home(h, 1.0); }
    // ---- the second: the same frame, or one like it, comes round the corner
    let back = d.sends_gone(s, a);
    let t = second_comes(s, rig, j, d, back.max(a + 0.3), k);
    if j.awake { s.say(t - 1.6, Voice::Victim, "second"); }
    let t = d.lowers(s, t + 0.1, 1.8, dock::DROP);
    let t = drawn_in(s, rig, j, d, 1, &m, &mut l, &mut r, t, side);
    s.fold(1, t + 0.1, 1.2, 0.55, Ease::Soft);
    let a = s.seat(1, t + 0.1, 1.2, sits(side), Quat::IDENTITY, Ease::Soft);
    s.sees(1, t, Some(Spot::limb(J::Face, [0.0; 3])));
    s.sees(0, t, Some(Spot::Of(1, J::Face, Vec3::ZERO)));
    for h in [&mut l, &mut r] { s.open(h, 1.0, 0.3, Ease::Out); s.wait(h, 0.2); s.home(h, 1.0); }
    // ---- a hand each, that nobody has forbidden
    let both = j.has & Part::ArmR.bit() != 0 && j.has & Part::ArmL.bit() != 0 && j.awake;
    if both {
        let mid = Spot::at([0.0, BED + 0.42 * k, MID - 0.20]);
        s.pin(0, J::WristR, a, 0.8, mid.off([-0.03, 0.0, 0.0]), 0.9, Ease::Soft);
        s.pin(1, J::WristL, a + 0.3, 0.7, mid.off([0.03, 0.02, 0.0]), 0.9, Ease::Soft);
        s.say(a + 0.6, Voice::Victim, "hands");
    }
    boss.goes(s, a - 0.6, 1.6, Some(Spot::at([0.0, BED + 0.6, MID])));
    // ---- he has to say which way they are to look
    let apart = j.cruel > 0.5;
    let t = a + 1.3 + s.dice.range(0.0, 1.0);
    s.say(t, Voice::Head, if apart { "apart" } else { "together" });
    if apart {
        if both { s.pin(0, J::WristR, t + 0.5, 0.2, Spot::at([-0.2, BED + 0.4, MID - 0.2]), 0.0, Ease::Out); s.pin(1, J::WristL, t + 0.5, 0.2, Spot::at([0.2, BED + 0.4, MID - 0.2]), 0.0, Ease::Out); }
        let h = &mut l;
        h.t = h.t.max(t);
        let at = Spot::Of(1, J::ShoulderR, Vec3::new(0.05, 0.0, 0.0));
        s.point(h, Way::DOWN, 0.4);
        s.comes_near(h, &m, at, Vec3::Y, 0.25);
        s.to(h, at, 0.3, Ease::Soft);
        s.seat(1, h.t, 0.9, sits(side), facing(1.0, true), Ease::Soft);
        s.wait(h, 0.9);
        s.sees(1, h.t, None);
        s.home(h, 1.0);
    }
    let t = t + if apart { 2.0 } else { 0.6 };
    let shut = p.gate(s, t.max(l.t - 0.8).max(r.t - 0.8), true);
    // ---- each has half of it
    let h = p.half;
    for (w, x) in [(0u8, -1.0f32), (1, 1.0)] {
        s.chamber(w, shut, Spot::at([x * h * 0.5, p.mid(), MID]), Quat::IDENTITY, [OPEN[0], LID - p.mid(), OPEN[2]]);
        s.fold(w, shut + 0.3, 2.0, 1.0, Ease::Oil);
        s.seat(w, shut + 0.3, 2.0, Spot::at([x * h * 0.52, BED + 0.33 * k, MID + if apart && x > 0.0 { -0.08 } else { 0.08 }]), facing(x, apart), Ease::Oil);
        s.fight(w, shut, 0.5, if j.awake { 0.4 + 0.4 * j.fight } else { 0.0 });
        s.sees(w, shut + 0.2, Some(Spot::On(p.top, Vec3::ZERO)));
    }
    if both && !apart { for (w, a) in [(0u8, J::WristR), (1, J::WristL)] { s.pin(w, a, shut + 1.4, 0.8, Spot::at([0.0, BED + 0.34 * k, MID - 0.18]), 0.0, Ease::Out); } }
    if j.awake { s.say(shut + 0.4, Voice::Victim, "press"); }
    let t = p.lid(s, &[0, 1], shut + 0.2, m.secsish(2.6), h * 2.25, Ease::Oil);
    let long = m.secsish(1.9);
    let e = p.sides(s, t, long, h, 0.35);
    for w in [0u8, 1] { s.wall(w, 0, t + 0.2, long, h * 0.5, Ease::Oil); s.wall(w, 2, e - 0.2, m.secsish(1.5), h, Ease::Oil); }
    let e = p.behind(s, e - 0.2, m.secsish(1.5), -(0.78 - h), Ease::Oil);
    s.fx(e - 1.0, 0.9, Fx::Gush, Spot::at([0.1, 0.56, 0.44]), [0.0, 0.1, -1.0], 1.2);
    let t = p.lid(s, &[0, 1], e - 0.4, m.secsish(1.3), h * 2.0, Ease::Oil);
    let hold = s.dice.range(1.8, 2.8);
    for w in [0u8, 1] { s.drives(w, t, hold * 0.8, 1.0, Ease::Oil); s.fight(w, t + hold * 0.4, 0.4, 0.0); }
    let e = p.holds(s, t, hold, 1.2);
    s.deed(e - 0.2, Deed::Crush(1.0));
    p.lid_up(s, e, m.secsish(1.7));
    for (b, x) in p.sides { s.go(b, Dof::X, e + 0.5, 1.2, x * 0.02, Ease::Oil); }
    let t = p.gate(s, e + 0.9, false);
    out_it_goes(s, rig, j, &p, &boss, &m, t + 0.1, &[0, 1], Quat::IDENTITY);
}
/// A second frame comes to the dock in the course of a score: the parts are the same, and nobody sees where they were meanwhile. The second hangs in it. Says when it stands still.
fn second_comes(s: &mut Score, rig: &Rig, j: &Job, d: &dock::Dock, t: f32, k: f32) -> f32 {
    let (a, b, c) = (Vec3::from(dock::GATE), Vec3::from(dock::way_in()[1]), Vec3::from(dock::DOCK));
    let go = |s: &mut Score, t: f32, long: f32, p: Vec3, deg: f32| { let v = p - c; for (q, v) in [(Dof::X, v.x), (Dof::Z, v.z), (Dof::RY, deg)] { s.go(d.frame, q, t, long, v, Ease::Line); } };
    go(s, t - 0.02, 0.01, a, 180.0);
    s.go(d.frame, Dof::Size, t, 0.01, 0.0, Ease::Line);
    let seat = d.seat(rig, j);
    s.seat(1, t + 0.02, 0.01, seat, Quat::IDENTITY, Ease::Line);
    for (i, w) in [J::WristL, J::WristR].into_iter().enumerate() { s.pin(1, w, t + 0.02, 0.01, Spot::On(d.cuffs[i], Vec3::ZERO), 0.94, Ease::Line); }
    for (i, w) in [J::AnkleL, J::AnkleR].into_iter().enumerate() { s.pin(1, w, t + 0.02, 0.01, Spot::On(d.loops[i], Vec3::ZERO), 0.7, Ease::Line); }
    let secs = s.dice.range(2.6, 3.4);
    let r = 1.0f32;
    let (l1, l2, l3) = ((b.z - a.z) - r, r * std::f32::consts::FRAC_PI_2, (b.x - c.x) - r);
    let all = l1 + l2 + l3;
    const N: usize = 14;
    for i in 1..=N {
        let u = Ease::Oil.at(i as f32 / N as f32) * all;
        let (p, deg) = if u < l1 { (Vec3::new(a.x, c.y, a.z + u), 180.0) } else if u < l1 + l2 { let w = (u - l1) / r; (Vec3::new(a.x - r + w.cos() * r, c.y, b.z - r + w.sin() * r), 180.0 - w.to_degrees()) } else { let v = u - l1 - l2; (Vec3::new(a.x - r - v, c.y, c.z), 90.0 - 90.0 * (v / l3)) };
        go(s, t + 0.04 + secs * (i - 1) as f32 / N as f32, secs / N as f32, p, deg);
    }
    s.hum(t, secs, "arm.on.mill.rail", Spot::On(d.frame, Vec3::ZERO), 0.45, 1.0);
    s.sound(t + secs, "arm.mill.carrier_stop", Spot::At(c), 0.7, 1.0);
    d.sways(s, t + secs, 4.0);
    let _ = k;
    t + secs + 0.05
}
trait Gone {
    fn sends_gone(&self, s: &Score, t: f32) -> f32;
}
impl Gone for dock::Dock {
    /// When the frame that has been sent away is really out of sight.
    fn sends_gone(&self, s: &Score, t: f32) -> f32 {
        s.cues.iter().filter(|c| c.what == What::Deed(Deed::Frame(0))).map(|c| c.t + 0.1).fold(t, f32::max)
    }
}
