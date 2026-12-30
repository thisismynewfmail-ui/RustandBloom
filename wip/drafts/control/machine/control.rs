//! The master desk. In a cabin on four legs over the middle of the hall stands the one machine that has every other in its hand: as large as an organ, and played like one. A pipe to every storey; a stop to every
//! storey; a wheel that turns for every row and every road, and a shoe over each of them; two boards with as many holes as there are boxes in the walls outside; type bars like ribs, that have been bent open; and in
//! the middle of them, where in an organ there is nothing, she who types. Whatever is done from here she writes down.
//!
//! Over her, out of the roof, hangs the Foreman, on as much of a backbone as he needs, and goes from window to window. He never raises his voice. He has seen it before you have.
//!
//! At the one pier stands the wheel by which the beat of the house is set, as tall as a man; at the other the board with the mains; before the windows to the fires three cases of glass in which the great ones stand once
//! more, small, and do in the same second what they do outside ([`CASES`]; the wheels in the middle one are parts of this machine).
//!
//! It takes nobody. `neck.0` is his, `neck.1` hers. What it is asked (the options) are the sorts of command there are: each has a score of its own, so that whoever stands by sees and hears what has been done. What it does to
//! the house is done by the house itself, at the moment at which it is asked for, and does not wait for any of this.
//!
//! What the numbers of a job mean. `Job::place`: which box it is about, as the holes on the two boards are counted ([`hole`]: 0 .. 55 the left wall, 56 .. 111 the right one, from the street and from above), 112 .. 119 a storey
//! as such, 128 .. 138 a row or a road ([`GANGS`]), 255 nothing in particular; `Job::many`: into which hole somebody is put who is sent elsewhere, or where the wheel of the beat has stood until then, in thousandths; `Job::kind`: which row or road, or which of the mains, from one; `Job::much`: how far the wheel is turned to,
//! 0 .. 1; whether a main goes on (1) or off (0), and the lamps of the hall.
//!
//! What it is told besides (`Now::show`, by whoever knows the house: [`told`]): which mains are on, which rows and roads somebody holds, the brake, and who hangs on which hook of the two wheels. `Now::state`: where the wheel
//! of the beat stands, 0 .. 1.

use super::cradle::fine;
use super::pickup::looks;
use super::tower_kit::*;
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::gears::HOOK;
use crate::kit::{Id, F, P3};
use crate::paint::{Rgba, Stuff, Tile, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "control",
    name: "the master desk",
    sort: Sort::Station,
    room: [11.0, 11.0, 6.0],
    options: &[
        Choice { id: "look", name: "Look", about: "The eye shuts, and opens somewhere else.", takes: takes::NOTHING },
        Choice { id: "hold", name: "Hold", about: "A shoe comes down on a wheel, and down there something stands still.", takes: takes::NOTHING },
        Choice { id: "go", name: "Let go", about: "The shoe goes up.", takes: takes::NOTHING },
        Choice { id: "set", name: "Set going", about: "What is to be done is typed, rolled up, and blown down a pipe.", takes: takes::NOTHING },
        Choice { id: "send", name: "Send elsewhere", about: "Everybody down there is a plug on a cord here. It is moved from one number to another.", takes: takes::NOTHING },
        Choice { id: "main", name: "A main", about: "One of eight knife switches. There is a spark, and a part of the house goes quiet.", takes: takes::NOTHING },
        Choice { id: "wheel", name: "The beat", about: "The whole house goes by it.", takes: takes::NOTHING },
        Choice { id: "dark", name: "Blackout", about: "Seven levers, one after the other, from the street to the fires.", takes: takes::NOTHING },
        Choice { id: "stop", name: "Stop everything", about: "Under a lid of glass. She stops in the middle of a word.", takes: takes::NOTHING },
        Choice { id: "count", name: "Read it out", about: "The end of a shift: how many. Then it is torn off.", takes: takes::NOTHING },
        Choice { id: "no", name: "Not from here", about: "Ribs close over the keys, and he says why.", takes: takes::NOTHING },
        Choice { id: "his", name: "His own idea", about: "Nobody has asked him. He has thought about it.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.4, 8.0, 6.0, 7.4],
};

use Temper::*;
use Voice::{Head, Second};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
/// What is said there. `Head` is he; `Second` is she, who only reads out what she has written.
pub const LINES: &[Line] = &[
    l(Head, "you", Any, "Come in. Mind the ladder. One sees everything from here, and nobody sees that one does."),
    l(Head, "you", Exact, "Eleven steps from the door to the desk. You took nine."),
    l(Head, "you", Fond, "I saw you on the bridge. I said to myself, that one will come up."),
    l(Head, "you", Sour, "Everybody comes up once. Don't lean on the keys."),
    l(Head, "you", Soft, "You can sit down with your back to the windows, if you like. Some do."),
    l(Head, "you", Keen, "Somebody! Ask me where something is. I know where everything is!"),
    l(Head, "hold", Any, "It stands. One can hear it from here, if one knows which it is."),
    l(Head, "hold", Exact, "Held. In two minutes and nine seconds that will be the whole row."),
    l(Head, "hold", Fond, "There. Now they have a moment to themselves."),
    l(Head, "hold", Sour, "I'd have let it finish. But it's your hand."),
    l(Head, "hold", Soft, "Thank you. I never know whether I may."),
    l(Head, "hold", Keen, "Look how they all look up!"),
    l(Head, "go", Any, "And on it goes."),
    l(Head, "go", Exact, "Some time has been lost. We shall find it again. We always find it on them."),
    l(Head, "go", Fond, "They had begun to hope, you know. One sees it in the shoulders."),
    l(Head, "go", Sour, "Good. It was getting quiet."),
    l(Head, "go", Soft, "I would have left it a little longer."),
    l(Head, "go", Keen, "There it goes! One always thinks that it won't."),
    l(Head, "set", Any, "That is down the pipe. They'll have it in four seconds."),
    l(Head, "set", Exact, "Written, sent, and nobody down there will ask who it was."),
    l(Head, "set", Fond, "I would have chosen that one as well."),
    l(Head, "set", Sour, "They know how to do it by themselves."),
    l(Head, "set", Soft, "One needn't watch. She puts that down too, whether one has watched."),
    l(Head, "set", Keen, "Oh, good. I haven't seen that one since Tuesday."),
    l(Head, "send", Any, "Somebody who was on the way to one thing is on the way to another."),
    l(Head, "send", Exact, "From one number to another. Nothing is lost by it."),
    l(Head, "send", Fond, "They'll think that it is good news. They always do, when the points go over."),
    l(Head, "send", Sour, "I had them down for somewhere else. Now she has to strike it out."),
    l(Head, "send", Soft, "Was it for their good? You needn't say."),
    l(Head, "send", Keen, "Did you see them swing round? They didn't know!"),
    l(Head, "off", Any, "That is off. Listen how much of it was only that."),
    l(Head, "off", Exact, "Off. It can stand so for an hour. After that they get cold."),
    l(Head, "off", Fond, "They'll wonder what it was. They'll think that it was something they said."),
    l(Head, "off", Sour, "Somebody will come up and ask. I shall say that it was you."),
    l(Head, "off", Soft, "I don't suppose that they mind. One gets used to not being told."),
    l(Head, "on", Any, "There. They had begun to talk to one another."),
    l(Head, "on", Exact, "On. All of it has come back. That is not always so."),
    l(Head, "on", Sour, "I could have told you that one can't do without it."),
    l(Head, "on", Keen, "Hear that? That's four hundred things, all at once!"),
    l(Head, "faster", Any, "Faster. It will jam more often, and one gets used to that as well."),
    l(Head, "faster", Exact, "That is more of them in an hour, and less of each."),
    l(Head, "faster", Fond, "They count along, you know. Now they will have to count more quickly."),
    l(Head, "faster", Sour, "The Tuner won't like it."),
    l(Head, "faster", Soft, "Nobody can count as fast as that. I think it is kinder, not to be able to count."),
    l(Head, "faster", Keen, "Watch the wheels now. One can't tell the hooks apart any more!"),
    l(Head, "slower", Any, "Slower. So they have more time to look about them."),
    l(Head, "slower", Exact, "That is fewer in an hour. I shall put down whose idea it was."),
    l(Head, "slower", Fond, "Now one hears each of them by itself."),
    l(Head, "slower", Sour, "It'll be a long evening, then."),
    l(Head, "slower", Soft, "If it went slowly enough it would stand still. I have thought about that."),
    l(Head, "dark", Any, "One bay after the other. They hold their breath until it is their turn."),
    l(Head, "dark", Exact, "Seven bars. It leaves the fires, and their eyes."),
    l(Head, "dark", Fond, "Look now. Every one of those little lights is somebody."),
    l(Head, "dark", Sour, "And in a minute they'll all be up here with a torch."),
    l(Head, "dark", Soft, "They call out, at first. Then they count one another."),
    l(Head, "light", Any, "And there they all are again."),
    l(Head, "light", Exact, "Nobody missing. I counted the eyes."),
    l(Head, "light", Fond, "They always look at their hands first. To see whether they are still there."),
    l(Head, "light", Soft, "I liked it better before. I beg your pardon."),
    l(Head, "stop", Any, "Listen."),
    l(Head, "stop", Exact, "Everything stands. After a minute the heat goes out of the iron. Then it goes out of them."),
    l(Head, "stop", Fond, "That is all of them, breathing. One never gets to hear that."),
    l(Head, "stop", Sour, "And who is to start it again?"),
    l(Head, "stop", Soft, "So that is what it sounds like. I had forgotten that there was anybody there."),
    l(Head, "stop", Keen, "All of it! And it is only a button!"),
    l(Head, "count", Any, "It balances. It always balances. That is what is the matter with it."),
    l(Head, "count", Exact, "Correct. She has never been wrong. I used to check."),
    l(Head, "count", Fond, "Keep it, if you like. They are only numbers by now."),
    l(Head, "count", Sour, "And tomorrow it begins again at nought."),
    l(Head, "count", Soft, "I don't listen to that part."),
    l(Head, "no", Any, "Not from here, if you please. I have seen you down there."),
    l(Head, "no", Exact, "This isn't your desk. There is a list of who may, and it is a short one."),
    l(Head, "no", Fond, "Look for as long as you like. But with your hands behind your back."),
    l(Head, "no", Sour, "No. And don't touch the glass."),
    l(Head, "no", Soft, "I can't. She writes it down if I let you."),
    l(Head, "no", Keen, "You'd only stop it. You have the face of somebody who would stop it."),
    l(Head, "his", Any, "I have seen to that already."),
    l(Head, "his", Exact, "That was due. One sees it from up here before they do."),
    l(Head, "his", Fond, "One ought to have a hand in it, now and then. I have only the one."),
    l(Head, "his", Sour, "Nobody else would have."),
    l(Head, "his", Soft, "If I do it, it is over sooner."),
    l(Head, "his", Keen, "That one was mine!"),
    l(Second, "count", Any, "I read it out. Nobody has to listen."),
    l(Second, "count", Exact, "End of shift. Read back for correction."),
    l(Second, "count", Fond, "They like to be read out. I say each of them slowly."),
    l(Second, "count", Sour, "Again. From the beginning. Every day from the beginning."),
    l(Second, "count", Soft, "I left out the names. There is no column for names."),
    l(Second, "count", Keen, "There are ever so many of them today!"),
];

// ------------------------------------------------------------------------------------------------ what is where, for whoever draws something into it

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// The storeys, from the street down, as every row of holes, stops and pipes has them.
pub const STOREYS: [i8; 8] = [0, -7, -14, -21, -28, -35, -42, -49];
/// The rows and the roads, in the order of their wheels.
pub const GANGS: [&str; 11] = ["row1", "row2", "row3", "row4", "road1", "road2", "road3", "road4", "road5", "road6", "road7"];
/// `Job::place` from here on is a storey, and from there on a row or a road; and this is nothing in particular.
pub const STOREY: u8 = 112;
pub const GANG: u8 = 128;
pub const NOWHERE: u8 = 255;

/// A sheet of glass, or of paper, on which whoever draws the picture shows how things are just now: where the middle of it is and how it is turned (it looks to its own -z), half as wide and half as high as it is, and is it round?
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    pub at: Affine3A,
    pub half: [f32; 2],
    pub round: bool,
}
/// What one can stand to there, in its own room, corner to corner: its front, from the keys up to the lids of the tube; the wheel of the beat; and the board with the mains. Whoever points at any of them means the desk.
pub const FRONTS: [(P3, P3); 3] = [([-2.5, 0.72, 2.05], [2.5, 3.60, 3.60]), ([3.95, 0.35, -1.10], [4.60, 3.05, 1.10]), ([-4.95, 0.85, -1.10], [-4.45, 2.75, 1.10])];
/// How many there are, and which: the great tube; the six small ones, those beside the left wall's board first, from above; the two boards, the left wall's first; the paper.
pub const PANES: usize = 10;
pub const TUBE: usize = 0;
pub const PORTS: usize = 1;
pub const BOARDS: usize = 7;
pub const PAPER_: usize = 9;

/// The great tube: the middle of its glass, half as large, and how far it leans down to whoever stands there.
const EYE: P3 = [0.0, 2.86, 3.36];
const EYE_HALF: [f32; 2] = [0.92, 0.68];
const EYE_LEANS: f32 = -13.0;
/// The six ports: how far from the middle, how high the uppermost is, how far from one to the next; how large; and where.
const PORT_X: f32 = 1.42;
const PORT_Y: [f32; 2] = [3.44, 0.56];
const PORT_R: f32 = 0.225;
const PORT_Z: f32 = 3.42;
/// A wing of the desk begins there, and is turned so far towards whoever stands before it. On it, from its own beginning: the middle of the keys, of the wheels, of the board.
const WING: P3 = [0.62, 0.0, 2.96];
const TURNED: f32 = 19.0;
const KEYS: P3 = [0.78, 1.00, -0.20];
const DISCS: P3 = [0.80, 1.36, 0.06];
const BOARD: P3 = [0.94, 1.84, 0.20];
const BOARD_HALF: [f32; 2] = [0.70, 0.31];
/// The paper, as far as one reads it: from the roller down to the edge of the desk.
const SLOPE: P3 = [0.0, 1.092, 2.640];
const SLOPE_HALF: [f32; 2] = [0.50, 0.255];
const SLOPES: f32 = 24.0;
/// Where a type bar strikes, how long it is, and the roller under that place.
const STRIKES: P3 = [0.0, 1.235, 2.955];
const BARS: f32 = 0.56;
/// The ends of the necks: hers, in the middle of the bars; his, from the trolley, as he hangs when nobody is there.
const HERS: P3 = [0.0, 1.365, 3.375];
/// The rail he goes along, under the roof; how far to either side.
const RAIL: P3 = [0.0, 5.74, 1.92];
const RUNS: f32 = 3.05;
/// How long his backbone is, in two halves; and the arm beside it.
const LONG: f32 = 2.12;
const ARM: [f32; 2] = [2.04, 2.00];
/// The wheel of the beat: its middle; how large. And the board of the mains.
const WHEEL: P3 = [4.20, 1.42, 0.0];
const RIM: f32 = 0.92;
const MAINS: P3 = [-4.74, 1.72, 0.0];

/// Which wall a side is: 0 the left one, which is at the right hand of whoever stands here, for they look at the street; 1 the right one. And on which side of the desk that is.
fn side(wall: usize) -> f32 {
    if wall == 0 { -1.0 } else { 1.0 }
}
/// The frame of a wing.
fn wing(wall: usize) -> Affine3A {
    let m = side(wall);
    Affine3A::from_rotation_translation(Quat::from_rotation_y((TURNED * m).to_radians()), V(WING[0] * m, WING[1], WING[2]))
}
/// The hole of a box: which wall, which storey (0 .. 7 from the street down), which column (0 .. 6, A to G: from the street to the fires).
pub fn hole(wall: usize, storey: usize, column: usize) -> u8 {
    (wall.min(1) * 56 + storey.min(7) * 7 + column.min(6)) as u8
}
/// Where that hole is, and which way it looks. On both boards the street is at the same end as outside: so a slant on the wall is a slant on the board.
fn at_hole(n: u8) -> (Vec3, Vec3) {
    let (w, r, c) = (n as usize / 56 % 2, n as usize % 56 / 7, n as usize % 7);
    let x = wing(w);
    // (whoever stands here looks at the street: what is nearer to it is nearer to the middle of the desk)
    let p = V(side(w) * (BOARD[0] - BOARD_HALF[0] + (c as f32 + 0.5) * BOARD_HALF[0] * 2.0 / 7.0), BOARD[1] + BOARD_HALF[1] - (r as f32 + 0.5) * BOARD_HALF[1] * 2.0 / 8.0, BOARD[2] - 0.035);
    (x.transform_point3(p), x.transform_vector3(Vec3::NEG_Z))
}
/// Where each of the panes is, in the room of the machine.
pub fn pane(n: usize) -> Pane {
    let lean = |d: f32| Quat::from_rotation_x(d.to_radians());
    match n {
        TUBE => Pane { at: Affine3A::from_rotation_translation(lean(EYE_LEANS), Vec3::from(EYE)), half: EYE_HALF, round: false },
        PORTS..=6 => { let (w, k) = ((n - PORTS) / 3, (n - PORTS) % 3); Pane { at: Affine3A::from_translation(V(side(w) * PORT_X, PORT_Y[0] - PORT_Y[1] * k as f32, PORT_Z - 0.030)), half: [PORT_R - 0.012; 2], round: true } }
        BOARDS | 8 => { let w = n - BOARDS; Pane { at: wing(w) * Affine3A::from_translation(V(side(w) * BOARD[0], BOARD[1], BOARD[2] - 0.034)), half: BOARD_HALF, round: false } }
        _ => Pane { at: Affine3A::from_rotation_translation(lean(90.0 - SLOPES), Vec3::from(SLOPE) + V(0.0, 0.006, 0.0)), half: SLOPE_HALF, round: false },
    }
}
/// So many ribs hang at the edge of a wing.
const RIBS: usize = 5;
/// The three cases at the door: which great machine stands in which, where its foot is, and how much smaller it is. (In the middle one are the wheels: they are made here.)
pub const CASES: [(&str, P3, f32); 2] = [("press.w", [-2.20, 0.665, -4.32], 0.052), ("old", [-3.86, 0.665, -4.32], 0.046)];
const CASE: P3 = [2.05, 0.66, -4.30];
/// The two wheels in theirs: how large, how many hooks, how high.
const RINGS: [(f32, usize, f32); 2] = [(0.46, 48, 1.42), (0.345, 36, 1.20)];

/// Out of which of the windows he looks (or would, if nobody were there): round the cabin, 2 and 3 to the right wall, 4 and 5 to the fires, 6 and 7 to the left one (2 and 7 are nearest to the street); 0: he reads what she has written, and 1: he looks
/// at the tube. `run`: how long the machine has run, `seed` its own. For whoever shuts the lids of the others.
pub fn window(run: f32, seed: u32) -> usize {
    his_round((run / STAYS).floor() as i64, seed) as usize
}
/// Where the claw of that arm is when it is folded away, from its foot (which hangs: up is down).
const HIS_REST: P3 = [0.25, 0.62, 0.55];
/// So long he stays at one, seconds.
const STAYS: f32 = 13.2;
fn his_round(i: i64, seed: u32) -> u8 {
    const WAY: [u8; 10] = [7, 6, 0, 2, 3, 3, 4, 7, 1, 6];
    WAY[(i + (seed % 10) as i64).rem_euclid(10) as usize]
}

/// What the house has told it (`Now::show`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Told {
    /// has anybody said anything at all?
    pub knows: bool,
    /// a bit for each main that is on (`flow::circuit`)
    pub mains: u8,
    /// a bit for each row and road that somebody holds ([`GANGS`]); the brake; and for each storey that has been stopped
    pub held: u16,
    pub brake: bool,
    pub still: u8,
    /// a bit for each hook of the great wheel, and of the small one, on which somebody hangs
    pub great: u64,
    pub small: u64,
}
impl Told {
    pub fn packed(&self) -> [u32; 4] {
        [self.mains as u32 | (self.held as u32 & 0x7FF) << 8 | (self.brake as u32) << 19 | (self.still as u32) << 20 | (self.knows as u32) << 31, self.great as u32, (self.great >> 32) as u32 & 0xFFFF | (self.small as u32 & 0xFFFF) << 16, (self.small >> 16) as u32]
    }
    pub fn of(v: [u32; 4]) -> Told {
        if v[0] >> 31 == 0 { return Told { mains: 255, great: 0x7DF7_FEFB_DFEF, small: 0xD_BFEE_F7DB, ..Told::default() }; }
        Told { knows: true, mains: v[0] as u8, held: (v[0] >> 8 & 0x7FF) as u16, brake: v[0] >> 19 & 1 == 1, still: (v[0] >> 20) as u8, great: v[1] as u64 | (v[2] as u64 & 0xFFFF) << 32, small: (v[2] >> 16) as u64 | (v[3] as u64) << 16 }
    }
}
/// What there is to be told of it just now.
pub fn told(n: &Now) -> Told {
    Told::of(n.show)
}

// ------------------------------------------------------------------------------------------------ what it looks like

const PAPER: Stuff = Stuff::new([0x5A5546, 0x7C7663, 0xA09983, 0xBFB8A2, 0xD6D0BC, 0xE9E4D3], Weave::Cast).run(0.0).polish(0.02).grain(0.5).edge(0.3);
struct Dress {
    bone: Stuff, brass: Stuff, iron: Stuff, case: Stuff, panel: Stuff, plate: Stuff, white: Stuff, black_key: Stuff, pipe: Stuff, thin: Stuff, glass: Stuff, lamp: Stuff,
    /// what is written on a plate, and on paper; the light of its lamps, and that of the glass
    ink: Rgba, on_paper: Rgba, rgb: [f32; 3], glow: [f32; 3], black: bool,
}
fn dress(s: &Spec) -> Dress {
    if s.house == 1 {
        Dress {
            bone: S::BLACK_IRON.rust(0.04, 5.0).lit(1.2), brass: S::STEEL.rust(0.02, 4.0), iron: S::BLACK_IRON.rust(0.05, 7.0), case: S::BLACK_IRON.weave(Weave::Enamel).rust(0.02, 5.0).run(0.1).polish(0.8), panel: S::ENAMEL_RED.rust(0.03, 5.0).run(0.1).polish(0.7),
            plate: S::BLACK_IRON.rust(0.0, 4.0).lit(1.25), white: S::BLACK_IRON.weave(Weave::Enamel).rust(0.0, 4.0).run(0.0).polish(0.9).lit(1.35), black_key: S::ENAMEL_RED.rust(0.0, 4.0).run(0.0), pipe: S::STEEL.rust(0.02, 5.0).lit(0.8), thin: S::SINEW_DARK,
            glass: S::SCREEN.dyed(0xFF2A16, 0.92), lamp: S::LAMP_RED, ink: [198, 34, 24, 255], on_paper: [150, 26, 20, 255], rgb: [1.0, 0.36, 0.24], glow: [1.0, 0.20, 0.12], black: true,
        }
    } else {
        Dress {
            bone: S::BONE.rust(0.08, 7.0), brass: S::BRASS.rust(0.05, 4.0), iron: S::BLACK_IRON.rust(0.10, 7.0).run(0.4), case: S::PLATE_DARK, panel: S::ENAMEL_GREEN.rust(0.10, 6.0), plate: S::ENAMEL.rust(0.0, 4.0).run(0.0), white: S::ENAMEL.rust(0.02, 3.0).run(0.1).lit(1.05),
            black_key: S::BLACK_IRON.rust(0.0, 3.0), pipe: S::COPPER_PIPE, thin: S::SINEW, glass: S::SCREEN, lamp: S::LAMP_AMBER, ink: [34, 40, 38, 255], on_paper: [40, 38, 44, 255], rgb: [1.0, 0.74, 0.42], glow: [0.32, 1.0, 0.52], black: false,
        }
    }
}
/// Something in the middle of a small plate, kept clean: it is there to be read.
fn wrote(t: &mut Tile, s: &str, size: i32, c: Rgba) {
    let w = s.chars().count() as i32 * 4 * size - size;
    t.write((t.w - w) / 2, (t.h - 5 * size) / 2, s, size, c);
}
/// A plate that says something, looking to -z: its middle, how wide and high, and how many squares to a metre.
fn says(k: &mut Bench, w: &Dress, at: Vec3, wide: f32, high: f32, fine_: f32, text: &str, size: i32) {
    k.cube((at + V(0.0, 0.0, 0.006)).into(), [wide, high, 0.012], w.brass);
    let (a, b) = (wide * 0.5 - 0.006, high * 0.5 - 0.006);
    let (pw, ph) = ((a * 2.0 * fine_).round() as i32, (b * 2.0 * fine_).round() as i32);
    let ink = w.ink;
    let m = w.plate;
    fine(k, [at + V(a, b, -0.002), at + V(a, -b, -0.002), at + V(-a, -b, -0.002), at + V(-a, b, -0.002)], Vec3::NEG_Z, pw, ph, m, |t| {
        let ground = t.own(if m.ramp[0] == S::BLACK_IRON.ramp[0] { 1 } else { 4 });
        t.rect(0, 0, t.w, t.h, ground);
        for (x, y) in [(0, 0), (t.w - 1, 0), (0, t.h - 1), (t.w - 1, t.h - 1)] { t.put(x, y, [96, 50, 26, 255]); }
        wrote(t, text, size, ink);
    });
}

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    idle::build(k);
    body(k, &w);
    for i in 0..2 { k.within(wing(i), |k| a_wing(k, &w, i)); }
    types(k, s, &w);
    tubes(k, &w);
    pipes(k, &w);
    he(k, s, &w);
    beat_wheel(k, &w);
    mains(k, &w);
    cases(k, &w);
}

/// What all of it stands in: a case on either side of whoever sits here, the wind chest over it, lungs in between.
fn body(k: &mut Bench, w: &Dress) {
    k.stand([0.0, 0.0, 3.90], [7.50, 0.09, 1.90], w.iron).band(F::Front, 0.0, 9.0, S::HAZARD);
    for m in [-1.0f32, 1.0] {
        k.stand([m * 2.16, 0.09, 3.98], [2.96, 0.80, 1.70], w.case).vents(F::Front, [0.5, 0.30], [0.34, 0.035], [0.66, 0.08], [3, 4], [10, 9, 10, 255]);
        // (a plate has been let in where a door was)
        k.cube([m * 2.16, 0.46, 3.118], [0.80, 0.52, 0.016], w.panel).panel(F::Front, 0.05);
        k.block([m * 2.10, 0.0, 3.80], [3.40, 1.20, 2.10]);
        // ---- its lungs, one on either side, each between two boards, in ribs that open and shut with them
        k.cube([m * 2.92, 0.915, 4.16], [1.36, 0.05, 0.86], w.iron);
        k.part(if m < 0.0 { "lung0" } else { "lung1" }, [m * 2.92, 0.94, 4.16], |k| {
            for i in 0..5 { let y = 0.033 + 0.066 * i as f32; k.cube([0.0, y, 0.0], [1.22, 0.050, 0.72], S::HIDE); k.cube([0.0, y + 0.030, 0.0], [1.30, 0.014, 0.80], if w.black { S::BLACK_IRON } else { S::RUBBER }); }
        });
        k.part(if m < 0.0 { "lid0" } else { "lid1" }, [m * 2.92, 1.290, 4.16], |k| { k.cube([0.0, 0.0, 0.0], [1.36, 0.04, 0.86], w.iron); for x in [-0.4f32, 0.0, 0.4] { k.cube([x, 0.035, 0.0], [0.09, 0.04, 0.30], S::PLATE_RUST); } });
        for (i, z) in [3.80f32, 4.05, 4.30, 4.52].into_iter().enumerate() {
            let bulge = 0.02 * i as f32;
            k.gut(&[(V(m * 2.18, 0.92, z), 0.030), (V(m * 2.06, 1.10 + bulge, z), 0.026), (V(m * 2.16, 1.40, z), 0.024), (V(m * 2.40, 1.50, z), 0.020)], 6, w.bone);
            k.gut(&[(V(m * 3.64, 0.92, z), 0.030), (V(m * 3.76, 1.10 - bulge, z), 0.026), (V(m * 3.68, 1.40, z), 0.024), (V(m * 3.44, 1.50, z), 0.020)], 6, w.bone);
        }
        // ---- the wind chest: whatever is breathed goes into this, and out of it into the pipes
        k.cube([m * 2.86, 1.62, 4.18], [1.96, 0.26, 0.56], w.case).band(F::Sides, 0.02, 0.05, w.brass).panel(F::Front, 0.05);
        for x in [1.98f32, 3.76] { k.beam([m * x, 0.86, 4.44], [m * x, 1.52, 4.44], 0.08, 0.08, w.iron); }
        // what feeds it: two windpipes out of the floor, behind
        k.gut(&[(V(m * 1.72, 0.80, 4.40), 0.110), (V(m * 1.70, 1.30, 4.46), 0.090), (V(m * 1.92, 1.60, 4.36), 0.085)], 9, if w.black { S::HOSE } else { S::GULLET });
    }
    // ---- between the cases, where one's knees would go: drums on a shaft, and what runs from them up to her
    k.stand([0.0, 0.09, 4.30], [1.44, 0.80, 1.06], w.iron).vents(F::Front, [0.25, 0.2], [0.20, 0.03], [0.32, 0.07], [3, 6], [10, 9, 10, 255]);
    k.tube([-0.72, 0.46, 3.62], [0.72, 0.46, 3.62], 0.022, 7, w.brass);
    k.part("shaft", [0.0, 0.46, 3.62], |k| {
        for (i, x) in [-0.56f32, -0.34, -0.12, 0.10, 0.32, 0.54].into_iter().enumerate() {
            let r = [0.14, 0.10, 0.17, 0.12, 0.15, 0.09][i];
            k.lathe([x - 0.05, 0.0, 0.0], [1.0, 0.0, 0.0], &[[r, 0.0], [r + 0.014, 0.012], [r, 0.024], [r, 0.076], [r + 0.014, 0.088], [r, 0.10]], 11, if i % 3 == 1 { w.panel } else { w.iron });
            k.cube([x, r + 0.004, 0.0], [0.05, 0.014, 0.04], w.brass);
        }
    });
    for m in [-1.0f32, 1.0] { k.beam([m * 0.70, 0.09, 3.62], [m * 0.70, 0.52, 3.62], 0.05, 0.10, w.iron); }
    k.tendons([0.0, 0.92, 3.74], [-0.42, 0.50, 3.70], [0.42, 0.50, 3.70], 7, 0.012, w.thin);
}

/// One wing of the desk: three rows of keys like teeth, wheels over them with a shoe each, and the board. Measured from its own beginning, outward along ±x.
fn a_wing(k: &mut Bench, w: &Dress, wall: usize) {
    let m = side(wall);
    // ---- the top, its edge, and a leg out of something else
    k.cube([m * 1.10, 0.925, 0.02], [2.36, 0.06, 1.00], w.case).band(F::Sides, 0.0, 9.0, w.brass);
    k.tube([m * 0.0, 0.905, -0.505], [m * 2.26, 0.905, -0.505], 0.020, 7, w.brass);
    k.gut(&[(V(m * 2.10, 0.0, -0.36), 0.075), (V(m * 2.12, 0.06, -0.36), 0.045), (V(m * 2.02, 0.48, -0.30), 0.036), (V(m * 2.12, 0.86, -0.34), 0.046), (V(m * 2.10, 0.91, -0.33), 0.070)], 8, w.bone);
    k.beam([m * 0.10, 0.90, -0.42], [m * 0.24, 0.30, 0.16], 0.05, 0.05, w.iron);
    // ---- the keys: groups of six, for they go down like that
    for t in 0..3usize {
        let (y, z) = (KEYS[1] + 0.055 * t as f32, KEYS[2] + 0.155 * t as f32);
        k.cube([m * KEYS[0], y - 0.052, z + 0.02], [1.34, 0.055, 0.17], w.iron);
        for x in [-0.675f32, 0.675] { k.cube([m * KEYS[0] + x, y - 0.015, z + 0.01], [0.050, 0.110, 0.19], if t == 1 { w.panel } else { w.case }); }
        for g in 0..4usize {
            k.part(&format!("key{wall}{t}{g}"), [m * KEYS[0] + (g as f32 - 1.5) * 0.320, y, z + 0.075], |k| {
                for i in 0..6 {
                    let x = (i as f32 - 2.5) * 0.0525;
                    k.hull([[x - 0.0235, -0.026, -0.155], [x + 0.0235, -0.026, -0.155], [x + 0.0235, -0.026, 0.0], [x - 0.0235, -0.026, 0.0], [x - 0.0205, 0.004, -0.150], [x + 0.0205, 0.004, -0.150], [x + 0.0225, 0.010, 0.0], [x - 0.0225, 0.010, 0.0]], w.white);
                    if ![2, 5].contains(&i) { k.cube([x + 0.026, 0.014, -0.040], [0.022, 0.026, 0.080], w.black_key); }
                }
            });
        }
    }
    // ---- ribs, that hang from the edge as if they were only ornament; and shut over the keys when somebody has no business here
    for i in 0..RIBS {
        k.part(&format!("rib{wall}{i}"), [m * (0.22 + 0.30 * i as f32), 0.905, -0.525], |k| {
            k.tube([-0.030, 0.0, 0.0], [0.030, 0.0, 0.0], 0.024, 7, w.brass);
            k.gut(&[(V(0.0, 0.0, 0.0), 0.024), (V(0.0, -0.14, -0.085), 0.021), (V(0.0, -0.34, -0.120), 0.017), (V(0.0, -0.50, -0.050), 0.010), (V(0.0, -0.56, 0.010), 0.003)], 6, if (i + wall) % 5 == 3 { S::COPPER_PIPE } else { w.bone });
        });
    }
    // ---- a wheel for every row, or for every road, and a shoe over each: whoever holds one holds what it stands for
    let n = if wall == 0 { 4 } else { 7 };
    let first = if wall == 0 { 0 } else { 4 };
    k.cube([m * DISCS[0], DISCS[1] - 0.005, DISCS[2] + 0.075], [1.36, 0.30, 0.05], w.iron).band(F::Front, 0.0, 9.0, if w.black { S::BLACK_IRON.rust(0.0, 4.0) } else { S::SOOTED });
    k.cube([m * DISCS[0], DISCS[1] - 0.26, DISCS[2] + 0.10], [1.20, 0.26, 0.05], w.iron);
    for i in 0..n {
        let g = first + i;
        let c = V(m * DISCS[0] + (i as f32 - (n as f32 - 1.0) * 0.5) * -m * 0.184, DISCS[1], DISCS[2]);
        k.part(&format!("disc{g}"), c.into(), |k| {
            k.tube([0.0, 0.0, -0.014], [0.0, 0.0, 0.060], 0.013, 6, S::STEEL);
            k.lathe([0.0, 0.0, 0.014], [0.0, 0.0, -1.0], &[[0.074, 0.0], [0.082, 0.004], [0.082, 0.020], [0.072, 0.026]], 16, w.brass);
            let (r, h) = (w.ink, w.black);
            fine(k, [V(0.071, 0.071, -0.0135), V(0.071, -0.071, -0.0135), V(-0.071, -0.071, -0.0135), V(-0.071, 0.071, -0.0135)], Vec3::NEG_Z, 28, 28, w.plate, |t| {
                // (one slice of it is red: that is the time in which they fall)
                for y in 0..28 { for x in 0..28 {
                    let (a, b) = (x as f32 - 13.5, y as f32 - 13.5);
                    let d = (a * a + b * b).sqrt();
                    if d > 13.6 { continue; }
                    let q = a.atan2(-b).to_degrees();
                    let ground = if h { [30, 30, 34, 255] } else { [214, 206, 180, 255] };
                    t.put(x, y, if d < 4.0 { ground } else if q.abs() < 17.0 { [186, 32, 22, 255] } else if (q.rem_euclid(45.0) - 22.5).abs() > 20.0 { r } else { ground });
                } }
            });
        });
        k.part(&format!("shoe{g}"), [c.x, c.y + 0.165, c.z + 0.02], |k| {
            k.tube([-0.016, 0.0, 0.0], [0.016, 0.0, 0.0], 0.016, 6, S::STEEL);
            k.beam([0.0, 0.0, 0.0], [0.0, -0.046, -0.022], 0.018, 0.018, w.bone);
            k.cube([0.0, -0.054, -0.024], [0.062, 0.018, 0.026], S::RUBBER);
            k.beam([0.0, 0.0, 0.0], [0.0, 0.075, -0.035], 0.012, 0.014, S::STEEL);
            k.lathe([0.0, 0.072, -0.034], [0.0, 0.9, -0.42], &[[0.010, 0.0], [0.018, 0.008], [0.018, 0.020], [0.008, 0.028]], 7, S::ENAMEL_RED);
        });
        k.beam([c.x, c.y + 0.10, c.z + 0.07], [c.x, c.y + 0.172, c.z + 0.040], 0.020, 0.030, w.iron);
        says(k, w, V(c.x, c.y - 0.120, c.z + 0.036), 0.060, 0.052, 220.0, ["I", "II", "III", "IV", "1", "2", "3", "4", "5", "6", "7"][g], 1);
    }
    // ---- the board: a hole to every box of that wall
    let (b, h) = (V(m * BOARD[0], BOARD[1], BOARD[2]), BOARD_HALF);
    k.cube((b + V(0.0, 0.0, 0.03)).into(), [h[0] * 2.0 + 0.12, h[1] * 2.0 + 0.12, 0.07], w.case).band(F::Front, 0.0, 9.0, w.brass);
    for x in [-0.55f32, 0.55] { k.beam([b.x + x, 0.94, b.z + 0.10], [b.x + x, b.y + 0.1, b.z + 0.08], 0.05, 0.05, w.iron); }
    let (ink, red) = (w.ink, w.black);
    fine(k, [b + V(h[0], h[1], -0.0075), b + V(h[0], -h[1], -0.0075), b + V(-h[0], -h[1], -0.0075), b + V(-h[0], h[1], -0.0075)], Vec3::NEG_Z, 154, 72, S::BLACK_IRON.rust(0.0, 4.0), |t| {
        t.rect(0, 0, t.w, t.h, if red { [14, 13, 16, 255] } else { [26, 34, 31, 255] });
        for r in 0..8 { for c in 0..7 {
            let (x, y) = (c * 22 + 11, r * 9 + 4);
            for (dx, dy) in [(-1, -2), (0, -2), (1, -2), (-2, -1), (-2, 0), (-2, 1), (2, -1), (2, 0), (2, 1), (-1, 2), (0, 2), (1, 2)] { t.put(x + dx, y + dy, if red { [120, 124, 132, 255] } else { [176, 140, 66, 255] }); }
            t.rect(x - 1, y - 1, 3, 3, [4, 4, 5, 255]);
            if c > 0 { t.put(x - 11, y, [ink[0] / 2 + 40, ink[1] / 2 + 40, ink[2] / 2 + 36, 255]); }
        } }
    });
    says(k, w, b + V(0.0, h[1] + 0.105, 0.015), 0.62, 0.092, 74.0, if wall == 0 { "LEFT WALL" } else { "RIGHT WALL" }, 1);
    // ---- three plugs, each on a cord out of a box under the board
    for i in 0..3usize {
        let (at, way) = at_hole(hole(wall, [1, 4, 6][i], [2, 4, 1][(i + wall) % 3]));
        let back = wing(wall).inverse();
        let q = k.part(&format!("plug{wall}{i}"), back.transform_point3(at).into(), |k| {
            k.tube([0.0, 0.0, 0.012], [0.0, 0.0, -0.020], 0.0075, 6, S::STEEL);
            k.lathe([0.0, 0.0, -0.014], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.017, 0.006], [0.015, 0.046], [0.008, 0.062]], 7, if i == 1 { S::ENAMEL_RED } else { w.brass });
        });
        let _ = way;
        k.strand(&format!("cord{wall}{i}"), (crate::kit::BASE, wing(wall).transform_point3(V(m * (0.52 + 0.40 * i as f32), 1.525, 0.13)).into(), [0.0, 0.2, -1.0]), (q, [0.0, 0.0, -0.075], [0.0, 0.0, -1.0]), 0.72, 7, 0.0075, 5, false, [0.1, 0.5, 0.004], if i == 1 { S::SINEW } else { S::HOSE });
    }
    // ---- a lamp for the hands
    k.part(&format!("glow{wall}"), [m * 1.62, 1.22, 0.02], |k| {
        k.gut(&[(V(0.0, -0.26, 0.10), 0.016), (V(0.0, 0.10, 0.10), 0.011), (V(m * -0.06, 0.22, 0.02), 0.011), (V(m * -0.16, 0.18, -0.10), 0.012)], 6, w.brass);
        k.lathe([m * -0.18, 0.18, -0.12], [m * -0.35, -1.0, -0.30], &[[0.020, -0.01], [0.045, 0.02], [0.095, 0.085]], 10, if w.black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
        k.lathe([m * -0.185, 0.168, -0.125], [m * -0.35, -1.0, -0.30], &[[0.030, 0.0], [0.038, 0.03], [0.018, 0.058]], 7, w.lamp);
        k.lamp([m * -0.24, 0.02, -0.20], w.rgb, 2.6);
    });
}

/// The middle of it: a roller, paper over it and down before the desk; fourteen gangs of type bars that stand about her like ribs that have been opened; stops at her cheeks; and she.
fn types(k: &mut Bench, s: &Spec, w: &Dress) {
    let p = Vec3::from(STRIKES);
    // ---- what the paper lies on, and what holds the roller
    k.hull([[-0.60, 0.90, 2.36], [0.60, 0.90, 2.36], [0.60, 0.90, 3.02], [-0.60, 0.90, 3.02], [-0.60, 0.955, 2.38], [0.60, 0.955, 2.38], [0.60, 1.170, 2.90], [-0.60, 1.170, 2.90]], w.case);
    k.cube([0.0, 0.93, 2.70], [1.26, 0.06, 0.70], w.iron).band(F::Front, 0.0, 9.0, w.brass);
    for m in [-1.0f32, 1.0] {
        k.gut(&[(V(m * 0.66, 0.90, 3.02), 0.060), (V(m * 0.69, 1.02, 2.98), 0.040), (V(m * 0.68, 1.12, 2.955), 0.046), (V(m * 0.66, 1.175, 2.955), 0.052)], 8, w.bone);
        k.beam([m * 0.62, 0.30, 2.62], [m * 0.62, 0.92, 2.50], 0.05, 0.06, w.iron);
        k.beam([m * 0.62, 0.32, 2.62], [m * 0.66, 0.10, 3.10], 0.05, 0.06, w.iron);
    }
    k.part("roller", [0.0, p.y - 0.060, p.z], |k| {
        k.tube([-0.62, 0.0, 0.0], [0.62, 0.0, 0.0], 0.056, 12, S::RUBBER);
        for m in [-1.0f32, 1.0] { k.lathe([m * 0.72, 0.0, 0.0], [m, 0.0, 0.0], &[[0.018, -0.10], [0.018, 0.0], [0.052, 0.008], [0.056, 0.050], [0.040, 0.062]], 10, w.brass); }
    });
    // ---- the paper: up out of the case behind the roller, over it, down the slope, over the edge, and into a basket
    let ink = w.on_paper;
    let way = [V(0.0, 1.02, 3.075), V(0.0, 1.150, 3.030), V(0.0, 1.236, 2.965), V(0.0, 1.215, 2.900), V(0.0, SLOPE[1] + 0.105, SLOPE[2] + 0.235), V(0.0, SLOPE[1] - 0.098, SLOPE[2] - 0.232), V(0.0, 0.930, 2.330), V(0.0, 0.62, 2.300), V(0.0, 0.40, 2.250)];
    let mut dice = k.dice.fork("paper");
    for (i, q) in way.windows(2).enumerate() {
        let h = (q[1] - q[0]).length();
        let (a, b) = (SLOPE_HALF[0] + 0.03, (h * 110.0).round().max(2.0) as i32);
        let out = (q[1] - q[0]).cross(Vec3::X).normalize_or(Vec3::Y);
        fine(k, [q[0] + Vec3::X * a, q[1] + Vec3::X * a, q[1] - Vec3::X * a, q[0] - Vec3::X * a], out, 116, b, PAPER, |t| {
            for y in 0..t.h { for x in 0..t.w { let e = x < 3 || x > t.w - 4; t.put(x, y, if e && (y * 3 + x) % 6 == 0 { [120, 112, 96, 255] } else { t.own(5) }); } }
            if i < 2 { return; }
            for y in (1..t.h - 1).step_by(3) { let to = t.w - 8 - dice.int(0, 46); let mut x = 8; while x < to { let l = dice.int(1, 5); for u in 0..l { if x + u < to { t.put(x + u, y, ink); } } x += l + 1; } }
        });
    }
    k.vessel([0.0, 0.0, 2.24], &[[0.24, 0.0], [0.27, 0.12], [0.33, 0.42]], 0.014, 12, S::NETTING, S::BLACK_IRON);
    for (x, z, r) in [(-0.10f32, 2.22f32, 24.0f32), (0.08, 2.28, -40.0), (0.0, 2.20, 70.0)] { k.cube_r([x, 0.26 + x, z], [0.26, 0.004, 0.22], [r * 0.6, r, r * 0.4], PAPER); }
    // (what cuts it off when the shift is over)
    k.part("blade", [0.0, SLOPE[1] - 0.030, SLOPE[2] - 0.275], |k| {
        k.cube([0.0, 0.0, 0.0], [1.16, 0.024, 0.030], w.brass);
        k.teeth([-0.55, -0.010, 0.0], [0.55, -0.010, 0.0], [0.0, -1.0, 0.1], 36, 0.024, S::BLADE);
        for m in [-1.0f32, 1.0] { k.beam([m * 0.59, 0.0, 0.0], [m * 0.61, -0.10, 0.06], 0.020, 0.024, S::STEEL); }
    });
    k.part("torn", [0.0, 0.930, 2.318], |k| { k.sheet([-0.50, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, -0.52, -0.05], PAPER); });
    // ---- the bars. They stand round her, and look at the one place at which all of them strike
    for m in [-1.0f32, 1.0] {
        let arc: Vec<(Vec3, f32)> = (0..=8).map(|i| { let a = (33.0 + 7.5 * i as f32).to_radians(); (p + V(m * BARS * a.sin(), -0.035, BARS * a.cos()), 0.040) }).collect();
        k.gut(&arc, 7, if w.black { S::STEEL } else { S::COPPER });
        for a in [40.0f32, 64.0, 88.0] { let a = a.to_radians(); let q = p + V(m * BARS * a.sin(), 0.0, BARS * a.cos()); k.beam([q.x, 0.90, q.z], [q.x, q.y - 0.03, q.z], 0.045, 0.045, w.iron); }
    }
    for g in 0..14usize {
        let (m, i) = (if g < 7 { -1.0f32 } else { 1.0 }, g % 7);
        let a = 39.0 + 8.0 * i as f32;
        let q = p + V(m * BARS * a.to_radians().sin(), 0.0, BARS * a.to_radians().cos());
        k.part_r(&format!("bars{g}"), q.into(), [0.0, m * a, 0.0], |k| {
            for d in [-1.0f32, 1.0] {
                let x = d * 0.020;
                k.tube([x - 0.013, 0.0, 0.0], [x + 0.013, 0.0, 0.0], 0.014, 6, S::STEEL);
                k.gut(&[(V(x, 0.0, 0.0), 0.011), (V(x * 1.4, 0.16, 0.036), 0.013), (V(x * 1.5, 0.34, 0.044), 0.012), (V(x * 1.2, 0.52, 0.010), 0.008)], 5, if (g + (d > 0.0) as usize) % 9 == 4 { S::COPPER_PIPE } else { w.bone });
                k.cube([x * 1.2, BARS - 0.012, 0.004], [0.024, 0.040, 0.030], S::STEEL);
            }
        });
    }
    // ---- at her cheeks the stops: a storey each, for either wall
    for wall in 0..2 {
        let m = side(wall);
        k.cube([m * 0.745, 1.745, 3.10], [0.13, 0.86, 0.05], w.case).band(F::Front, 0.0, 9.0, w.panel);
        k.beam([m * 0.745, 0.92, 3.13], [m * 0.745, 1.40, 3.12], 0.05, 0.05, w.iron);
        for r in 0..8usize {
            let y = 2.095 - 0.100 * r as f32;
            k.lathe([m * 0.745, y, 3.078], [0.0, 0.0, -1.0], &[[0.022, -0.01], [0.022, 0.006], [0.012, 0.010]], 7, w.brass);
            k.part(&format!("stop{wall}{r}"), [m * 0.745, y, 3.060], |k| {
                k.tube([0.0, 0.0, 0.06], [0.0, 0.0, -0.030], 0.0085, 6, S::STEEL);
                k.lathe([0.0, 0.0, -0.022], [0.0, 0.0, -1.0], &[[0.012, 0.0], [0.034, 0.008], [0.036, 0.020], [0.030, 0.027]], 11, w.bone);
                let ink = w.ink;
                let m = w.plate;
                fine(k, [V(0.024, 0.024, -0.0505), V(0.024, -0.024, -0.0505), V(-0.024, -0.024, -0.0505), V(-0.024, 0.024, -0.0505)], Vec3::NEG_Z, 13, 13, m, |t| {
                    let g = t.own(if ink[0] > 100 { 1 } else { 5 });
                    for y in 0..13 { for x in 0..13 { let (a, b) = (x as f32 - 6.0, y as f32 - 6.0); if a * a + b * b < 43.0 { t.put(x, y, g); } } }
                    wrote(t, &(STOREYS[r].unsigned_abs()).to_string(), 1, ink);
                });
            });
        }
    }
    // ---- a shell behind her, so that one sees her face from the door; and the light in it
    for i in 0..9 {
        let a = (-80.0 + 20.0 * i as f32).to_radians();
        let b = a + 20.0f32.to_radians();
        let (c, r) = (V(0.0, 1.42, 3.66), 0.40);
        let e = |a: f32, r: f32, z: f32| c + V(a.sin() * r, a.cos() * r, z);
        k.quad([e(a, 0.05, 0.10), e(a, r, -0.03), e(b, r, -0.03), e(b, 0.05, 0.10)], None, if i % 2 == 0 { w.brass } else { w.brass.lit(0.8) });
    }
    k.stand([0.0, 0.88, 3.74], [0.46, 0.56, 0.10], w.iron);
    k.lathe([0.0, 1.42, 3.72], [0.0, 0.0, -1.0], &[[0.10, -0.03], [0.10, 0.0], [0.05, 0.03]], 10, w.iron);
    k.part("glow.her", [0.0, 1.90, 3.55], |k| {
        k.gut(&[(V(0.0, -0.10, 0.12), 0.014), (V(0.0, 0.04, 0.06), 0.010), (V(0.0, 0.02, -0.06), 0.010)], 5, w.brass);
        k.lathe([0.0, 0.03, -0.07], [0.0, -1.0, -0.15], &[[0.016, -0.012], [0.032, 0.006], [0.058, 0.046]], 9, w.iron);
        k.lathe([0.0, 0.015, -0.072], [0.0, -1.0, -0.15], &[[0.020, 0.0], [0.024, 0.016], [0.010, 0.032]], 6, w.lamp);
        k.lamp([0.0, -0.06, -0.24], w.rgb, 1.7);
    });
    // ---- and she: on a stalk, out of the middle of all that
    k.spine(&[[0.0, 0.86, 3.62], [0.0, 1.02, 3.60], [0.0, 1.16, 3.46], [0.0, 1.22, 3.39]], [0.0, 0.2, 1.0], 0.120, 0.085, w.bone);
    throat::throat_in(k, 1, HERS, true, s.house);
    // ---- her hands: too long, for they have to get everywhere
    k.bare = true;
    for wall in 0..2 {
        let m = side(wall);
        let a = k.arm(if wall == 0 { "hand0" } else { "hand1" }, [m * 0.36, 0.955, 3.40], [0.0, m * -50.0, 0.0], Size { upper: 0.86, fore: 0.86, heft: 0.052 }, if w.black { Look::Insect } else { Look::Bone }, Tool::Claw(5, 0.115));
        let (at, way) = rests(wall);
        let x = k.rest_of(k.arms[a].foot).inverse();
        k.at_home(a, x.transform_point3(at).into(), x.transform_vector3(way).into());
    }
    k.bare = false;
}
/// Where her hands lie by themselves: on the middle row of keys.
fn rests(wall: usize) -> (Vec3, Vec3) {
    let x = wing(wall);
    (x.transform_point3(V(side(wall) * (KEYS[0] - 0.16), KEYS[1] + 0.105, KEYS[2] + 0.06)), x.transform_vector3(V(0.0, -1.0, -0.30)).normalize())
}

/// The great tube, with lids; six ports beside it; and over it three wheels that count the beats until everybody falls.
fn tubes(k: &mut Bench, w: &Dress) {
    k.within(Affine3A::from_rotation_translation(Quat::from_rotation_x(EYE_LEANS.to_radians()), Vec3::from(EYE)), |k| {
        let (a, b) = (EYE_HALF[0], EYE_HALF[1]);
        k.loft(&[([0.0, 0.0, 0.92], [0.60, 0.50], 2.6), ([0.0, 0.0, 0.60], [1.30, 0.98], 3.4), ([0.0, 0.0, 0.16], [2.02, 1.52], 5.0), ([0.0, 0.0, 0.030], [2.06, 1.56], 5.0)], [0.0, 0.0, -1.0], 20, w.case);
        k.loft(&[([0.0, 0.0, 0.034], [a * 2.0 + 0.02, b * 2.0 + 0.02], 5.0), ([0.0, 0.0, 0.022], [a * 1.6, b * 1.6], 4.4), ([0.0, 0.0, 0.012], [a * 0.9, b * 0.9], 3.4)], [0.0, 0.0, -1.0], 20, w.glass);
        // (the frame of it, bolted on; one length has been replaced by a rib)
        let rim = |t: f32| { let q = t * TAU; let f = |v: f32| v.signum() * v.abs().powf(0.40); V(f(q.cos()) * (a + 0.045), f(q.sin()) * (b + 0.045), -0.004) };
        let v: Vec<(Vec3, f32)> = (0..=36).map(|i| (rim(i as f32 / 36.0), 0.050)).collect();
        k.gut(&v, 7, w.brass);
        for i in 0..18 { let c = rim((i as f32 + 0.5) / 18.0); k.bolt([c.x, c.y, -0.045], [0.0, 0.0, -1.0], 0.018, w.iron); }
        // ---- two lids, as thick as a thumb, on a pin at either side
        for m in [-1.0f32, 1.0] { k.lathe([m * 1.04, 0.0, 0.55], [m, 0.0, 0.0], &[[0.05, -0.05], [0.13, 0.0], [0.13, 0.05], [0.06, 0.07]], 10, w.iron); k.beam([m * 1.02, 0.0, 0.55], [m * 0.90, 0.0, 0.30], 0.08, 0.10, w.iron); }
        for (n, q) in [("lid.up", 1.0f32), ("lid.low", -1.0)] {
            k.part(n, [0.0, 0.0, 0.55], |k| {
                let e = |x: f32, a: f32, r: f32| V(x, q * a.to_radians().sin() * r, -a.to_radians().cos() * r);
                for i in 0..5 {
                    let (u, v) = (-1.0 + 10.0 * i as f32, 9.4 + 10.0 * i as f32);
                    let (wide, r) = (1.02 - 0.004 * i as f32, 1.000 + 0.010 * (i % 2) as f32);
                    let c = |x: f32, a: f32, r: f32| <[f32; 3]>::from(e(x, a, r));
                    k.hull([c(-wide, u, r), c(wide, u, r), c(wide, u, r + 0.022), c(-wide, u, r + 0.022), c(-wide, v, r), c(wide, v, r), c(wide, v, r + 0.022), c(-wide, v, r + 0.022)], if i == 0 { w.brass } else { w.iron });
                }
                for x in [-1.0f32, 1.0] { k.beam(e(x * 1.00, 46.0, 1.0).into(), [x * 1.01, 0.0, 0.0], 0.030, 0.060, w.iron); k.beam(e(x * 1.00, 4.0, 1.0).into(), [x * 1.01, 0.0, 0.0], 0.030, 0.050, w.iron); }
            });
        }
        k.lamp([0.0, -0.10, -0.55], w.glow, 4.4);
    });
    // ---- what carries it: two shoulders out of the case
    for m in [-1.0f32, 1.0] {
        k.gut(&[(V(m * 1.20, 0.92, 4.30), 0.110), (V(m * 1.26, 1.60, 4.36), 0.080), (V(m * 1.10, 2.20, 4.24), 0.078), (V(m * 1.02, 2.76, 3.96), 0.120)], 9, w.bone);
        k.tendons([m * 0.60, 3.30, 4.10], [m * 1.10, 1.90, 4.30], [m * 0.96, 1.80, 4.34], 4, 0.016, w.thin);
        // ---- the ports, on an upright
        k.beam([m * PORT_X, 1.90, PORT_Z + 0.24], [m * PORT_X, 3.80, PORT_Z + 0.24], 0.10, 0.08, w.iron);
        k.beam([m * PORT_X, 2.00, PORT_Z + 0.24], [m * 1.24, 1.70, 4.30], 0.07, 0.07, w.iron);
        k.beam([m * PORT_X, 3.70, PORT_Z + 0.24], [m * 1.62, 3.60, 4.20], 0.06, 0.06, w.iron);
        for i in 0..3 {
            let c = V(m * PORT_X, PORT_Y[0] - PORT_Y[1] * i as f32, PORT_Z);
            k.lathe((c + V(0.0, 0.0, 0.26)).into(), [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.17, 0.06], [PORT_R + 0.03, 0.17], [PORT_R + 0.045, 0.24], [PORT_R + 0.040, 0.292], [PORT_R - 0.010, 0.300]], 16, if i == 1 { w.panel } else { w.iron });
            k.lathe((c + V(0.0, 0.0, 0.03)).into(), [0.0, 0.0, -1.0], &[[PORT_R + 0.050, 0.0], [PORT_R + 0.054, 0.030], [PORT_R + 0.020, 0.050], [PORT_R - 0.004, 0.046]], 16, w.brass);
            k.lathe((c + V(0.0, 0.0, -0.014)).into(), [0.0, 0.0, -1.0], &[[PORT_R, 0.0], [PORT_R * 0.7, 0.008], [PORT_R * 0.3, 0.012]], 16, w.glass);
        }
    }
    // ---- how many beats there are left
    let c = V(0.0, 3.98, 3.42);
    k.cube((c + V(0.0, 0.0, 0.10)).into(), [1.06, 0.40, 0.34], w.case).band(F::Sides, 0.0, 0.03, w.brass);
    for x in [-0.44f32, 0.44] { k.beam([x, 3.72, 3.80], [x, 3.96, 3.60], 0.06, 0.06, w.iron); }
    k.cube((c + V(0.0, 0.0, -0.078)).into(), [0.80, 0.27, 0.014], S::OIL);
    for i in 0..3 { k.part(&format!("count{i}"), (c + V(0.235 * (1.0 - i as f32), 0.0, 0.050)).into(), |k| digits(k, w)); }
    says(k, w, c + V(0.0, 0.262, -0.02), 0.88, 0.110, 74.0, "UNTIL THEY FALL", 1);
}
/// A wheel with ten figures on it: nought looks out when it is as it was made, and it goes on by a figure with every 36 degrees about x.
fn digits(k: &mut Bench, w: &Dress) {
    let ink = if w.black { [214, 36, 24, 255] } else { [30, 32, 34, 255] };
    for d in 0..10 {
        k.turned([0.0; 3], [-36.0 * d as f32, 0.0, 0.0], |k| {
            let (r, h) = (0.1490f32, 0.0484f32);
            let plate = w.plate;
            fine(k, [V(0.105, h, -r), V(0.105, -h, -r), V(-0.105, -h, -r), V(-0.105, h, -r)], Vec3::NEG_Z, 21, 10, plate, |t| {
                let g = t.own(if ink[0] > 100 { 1 } else { 5 });
                t.rect(0, 0, t.w, t.h, g);
                t.write(7, 0, &d.to_string(), 2, ink);
            });
        });
    }
    for q in [-1.0f32, 1.0] { k.tube([q * 0.104, 0.0, 0.0], [q * 0.112, 0.0, 0.0], 0.155, 12, w.brass); }
}

/// A pipe for every storey, on either side: whatever is sent down there goes by the one that has its number. They get shorter outwards, as in a church; and behind the tube stand nine thin ones that say nothing.
fn pipes(k: &mut Bench, w: &Dress) {
    let top = |i: usize| 5.62 - 0.20 * i as f32 - 0.018 * (i * i) as f32;
    for wall in 0..2 {
        let m = side(wall);
        for i in 0..8usize {
            let (x, r, h) = (m * (2.02 + 0.236 * i as f32), 0.106 - 0.0052 * i as f32, top(i));
            let mouth = 2.24 + 0.05 * (i % 3) as f32;
            let stuff = match (i + wall * 3) % 8 { 1 | 4 => if w.black { S::HOSE } else { S::GULLET }, 6 => w.bone, 3 if wall == 1 => S::RUSTED, _ => w.pipe };
            k.lathe([x, 1.74, 4.18], [0.0, 1.0, 0.0], &[[r * 0.42, 0.0], [r * 0.55, 0.05], [r * 0.98, mouth - 1.80], [r, mouth - 1.74]], 11, stuff);
            k.vessel([x, mouth + 0.10, 4.18], &[[r * 0.90, 0.0], [r, 0.03], [r, h - mouth - 0.16], [r * 1.05, h - mouth - 0.13], [r * 1.05, h - mouth - 0.10]], 0.012, 11, stuff, S::OIL);
            // (the mouth: a slot, two cheeks, and a lip that trembles when something goes through)
            k.lathe([x, mouth - 0.004, 4.18], [0.0, 1.0, 0.0], &[[r * 0.80, 0.0], [r * 0.80, 0.108]], 9, S::OIL);
            for q in [-1.0f32, 1.0] { k.beam([x + q * r * 0.86, mouth - 0.05, 4.18 - r * 0.62], [x + q * r * 0.86, mouth + 0.16, 4.18 - r * 0.62], 0.018, 0.036, w.brass); }
            k.part(&format!("lip{wall}{i}"), [x, mouth + 0.104, 4.18 - r * 0.90], |k| { k.hull([[-r * 0.72, -0.052, -0.014], [r * 0.72, -0.052, -0.014], [r * 0.72, -0.052, -0.006], [-r * 0.72, -0.052, -0.006], [-r * 0.66, 0.062, -0.020], [r * 0.66, 0.062, -0.020], [r * 0.66, 0.062, 0.0], [-r * 0.66, 0.062, 0.0]], w.brass); });
            says(k, w, V(x, 1.905, 4.18 - r * 1.02), 0.150, 0.082, 110.0, &STOREYS[i].unsigned_abs().to_string(), 1);
            // (and a bead under the number: something is on its way there)
            k.part(&format!("bead{wall}{i}"), [x, 1.830, 4.18 - r * 0.86], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.016, -0.01], [0.016, 0.012], [0.008, 0.022]], 7, w.lamp); });
        }
        // ---- two belts that hold them, and what they lean on
        for (y, n) in [(3.02f32, 8usize), (4.06, 5)] {
            let (a, b) = (1.86f32, 2.02 + 0.236 * (n as f32 - 1.0) + 0.14);
            k.beam([m * a, y, 4.055], [m * b, y, 4.055], 0.020, 0.070, w.brass);
            k.beam([m * a, y, 4.31], [m * b, y, 4.31], 0.05, 0.09, w.iron);
            for x in [a + 0.01, b - 0.01] { k.beam([m * x, y, 4.05], [m * x, y, 4.33], 0.05, 0.030, w.brass); }
        }
        for x in [1.90f32, 3.70] { k.beam([m * x, 1.60, 4.40], [m * x, if x < 2.0 { 5.30 } else { 3.10 }, 4.36], 0.07, 0.07, w.iron); }
    }
    // ---- behind the tube
    k.cube([0.0, 3.86, 4.46], [3.70, 0.14, 0.26], w.iron);
    for i in 0..9 {
        let x = (i as f32 - 4.0) * 0.40;
        let h = 5.30 + 0.05 * (4.0 - (i as f32 - 4.0).abs()) - if i % 2 == 0 { 0.0 } else { 0.38 };
        let r = if i % 2 == 0 { 0.075 } else { 0.052 };
        k.lathe([x, 3.92, 4.46], [0.0, 1.0, 0.0], &[[r * 0.5, 0.0], [r, 0.16], [r, h - 3.92], [r * 1.1, h - 3.90], [r * 0.8, h - 3.90]], 9, if i == 2 { w.bone } else { w.pipe });
    }
    k.beam([-1.90, 4.86, 4.40], [1.90, 4.86, 4.40], 0.030, 0.06, w.brass);
}

/// Whoever hangs over it: a rail under the roof, a trolley, and as much of a backbone as he needs. On his collar a lamp, a watch, a book and a pencil on a little arm of its own: he writes down which one was pulled.
fn he(k: &mut Bench, s: &Spec, w: &Dress) {
    for z in [-0.11f32, 0.11] { k.beam([-RUNS - 0.45, RAIL[1], RAIL[2] + z], [RUNS + 0.45, RAIL[1], RAIL[2] + z], 0.045, 0.085, w.iron); }
    for x in [-RUNS - 0.45, 0.0, RUNS + 0.45] { k.beam([x, RAIL[1] + 0.03, RAIL[2] - 0.16], [x, RAIL[1] + 0.03, RAIL[2] + 0.16], 0.09, 0.05, w.brass); }
    // (it hangs from the roof by three brackets, and leans on the pipes)
    for x in [-RUNS - 0.42, 0.0, RUNS + 0.42] { k.beam([x, RAIL[1] + 0.05, RAIL[2]], [x, 5.99, RAIL[2]], 0.06, 0.06, w.iron); }
    for m in [-1.0f32, 1.0] { k.gut(&[(V(m * 1.90, 5.20, 4.36), 0.060), (V(m * 1.90, 5.62, 4.00), 0.050), (V(m * 1.85, 5.74, 3.00), 0.046), (V(m * 1.80, RAIL[1], RAIL[2] + 0.12), 0.050)], 7, w.bone); }
    let car = k.part("car", RAIL, |k| {
        k.cube([0.0, 0.06, 0.0], [0.46, 0.09, 0.30], w.iron).band(F::Sides, 0.0, 9.0, w.brass);
        for x in [-0.17f32, 0.17] { for z in [-0.11f32, 0.11] { k.lathe([x, 0.075, z - 0.02], [0.0, 0.0, 1.0], &[[0.02, -0.02], [0.052, 0.0], [0.040, 0.012], [0.040, 0.03], [0.052, 0.042], [0.02, 0.06]], 10, S::STEEL); } }
        k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.10, 0.0], [0.16, 0.04], [0.14, 0.12], [0.09, 0.16]], 12, w.iron);
        k.tendons([0.0, 0.0, 0.0], [-0.12, -0.26, 0.05], [0.12, -0.26, 0.05], 5, 0.013, w.thin);
        k.beam([0.10, 0.02, 0.06], [0.34, -0.02, 0.06], 0.06, 0.06, w.iron);
    });
    k.on(car, |k| {
        // (an arm, folded away under the roof: one does not see it until it does something)
        k.bare = true;
        let a = k.arm("his", [0.33, 0.0, 0.06], [180.0, 0.0, 0.0], Size { upper: ARM[0], fore: ARM[1], heft: 0.056 }, Look::Insect, Tool::Claw(3, 0.105));
        k.at_home(a, HIS_REST, [0.25, 1.0, -0.2]);
        k.bare = false;
        let n = k.arm("neck", [0.0, -0.10, 0.0], [180.0, 0.0, 0.0], Size { upper: LONG, fore: LONG, heft: 0.165 }, Look::Spine, Tool::Bare(0.10));
        k.shortest.push(n);
        let tool = k.arms[n].tool;
        k.on(tool, |k| {
            // (its end points up: so what stands on it is upside down for it)
            let q = k.bone_r("collar", [0.0, -0.16, 0.0], [0.0, 0.0, 180.0]);
            k.on(q, |k| {
                k.gut(&[(V(0.0, -0.21, 0.0), 0.052), (V(0.0, -0.14, 0.0), 0.056)], 7, w.bone);
                throat::throat_in(k, 0, [0.0; 3], true, s.house);
                // ---- a yoke, as wide as his shoulders were
                k.gut(&[(V(-0.27, -0.235, 0.02), 0.020), (V(-0.14, -0.195, 0.05), 0.034), (V(0.0, -0.185, 0.07), 0.040), (V(0.14, -0.195, 0.05), 0.034), (V(0.27, -0.235, 0.02), 0.020)], 7, w.bone);
                for m in [-1.0f32, 1.0] { k.lathe([m * 0.275, -0.235, 0.02], [m, 0.0, 0.0], &[[0.030, -0.02], [0.040, 0.0], [0.034, 0.024], [0.012, 0.034]], 8, w.iron); }
                // (a watch, on a chain)
                k.part("watch", [-0.255, -0.255, 0.0], |k| { k.gut(&[(V(0.0, 0.0, 0.0), 0.004), (V(0.0, -0.14, 0.0), 0.004)], 4, w.brass); k.lathe([0.0, -0.175, 0.008], [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.034, 0.004], [0.034, 0.014], [0.028, 0.018]], 11, w.brass); k.lathe([0.0, -0.175, -0.0095], [0.0, 0.0, -1.0], &[[0.026, 0.0], [0.026, 0.001]], 11, PAPER); });
                // (his book, on a bracket, and the pencil)
                k.gut(&[(V(0.27, -0.245, 0.02), 0.012), (V(0.26, -0.33, -0.06), 0.010), (V(0.20, -0.36, -0.14), 0.010)], 5, w.brass);
                k.part_r("book", [0.185, -0.355, -0.165], [58.0, 14.0, 0.0], |k| {
                    k.cube([0.0, 0.0, 0.006], [0.19, 0.24, 0.012], if w.black { S::ENAMEL_RED.rust(0.0, 4.0) } else { S::HIDE });
                    k.cube([0.0, 0.0, -0.004], [0.176, 0.226, 0.010], PAPER).draw(F::Front, |t, d| for y in (1..t.h).step_by(2) { for x in 1..t.w - 1 { if d.chance(0.6) { t.put(x, y, [70, 66, 70, 255]); } } });
                });
                k.part("scribe", [0.265, -0.250, -0.02], |k| {
                    k.gut(&[(V(0.0, 0.0, 0.0), 0.009), (V(0.030, 0.010, -0.09), 0.008), (V(-0.020, 0.0, -0.17), 0.007)], 5, w.bone);
                    k.tube([-0.020, 0.030, -0.170], [-0.052, -0.082, -0.158], 0.0065, 6, S::WARNING);
                    k.cone([-0.052, -0.082, -0.158], [-0.057, -0.100, -0.156], 0.0065, 0.001, 6, S::HIDE);
                });
                // (a lamp on a wire, that lights whatever he looks at, and him)
                k.part("glow.him", [0.0, -0.165, 0.10], |k| {
                    k.gut(&[(V(0.0, 0.0, 0.0), 0.010), (V(0.150, 0.16, 0.14), 0.008), (V(0.250, 0.42, 0.06), 0.008), (V(0.250, 0.52, -0.16), 0.008)], 6, w.brass);
                    k.lathe([0.250, 0.525, -0.175], [-0.25, -0.75, -0.55], &[[0.014, -0.012], [0.030, 0.006], [0.054, 0.048]], 9, w.iron);
                    k.lathe([0.248, 0.516, -0.182], [-0.25, -0.75, -0.55], &[[0.018, 0.0], [0.024, 0.016], [0.010, 0.034]], 6, w.lamp);
                    k.lamp([0.16, 0.40, -0.36], w.rgb, 1.9);
                });
            });
        });
    });
}

/// The wheel of the beat, at a pier: a helm, a train of gears behind it, an escapement, and under a dial a pendulum. At the end of that hangs somebody, as long as a hand, in brass: the same who hangs before the window.
fn beat_wheel(k: &mut Bench, w: &Dress) {
    let c = Vec3::from(WHEEL);
    let x = c.x + 0.42;
    k.stand([x + 0.06, 0.0, 0.0], [0.46, 0.12, 1.16], w.iron).band(F::Sides, 0.0, 9.0, S::HAZARD);
    for z in [-0.40f32, 0.40] {
        k.gut(&[(V(x + 0.05, 0.08, z), 0.085), (V(x + 0.05, 0.90, z * 0.86), 0.056), (V(x + 0.03, 1.42, z * 0.70), 0.070), (V(x + 0.05, 2.20, z * 0.86), 0.050), (V(x + 0.06, 3.30, z), 0.078)], 8, w.bone);
    }
    for (y, h) in [(1.42f32, 0.20f32), (2.52, 0.12), (3.30, 0.14)] { k.cube([x + 0.05, y, 0.0], [0.10, h, 0.92], w.iron); }
    k.block([c.x + 0.36, 0.0, 0.0], [0.80, 2.40, 1.50]);
    k.tube([c.x - 0.10, c.y, 0.0], [x + 0.10, c.y, 0.0], 0.045, 9, S::STEEL);
    k.part("wheel", WHEEL, |k| {
        k.lathe([-0.12, 0.0, 0.0], [1.0, 0.0, 0.0], &[[0.05, 0.0], [0.13, 0.03], [0.13, 0.20], [0.08, 0.24]], 12, w.brass);
        let rim: Vec<(Vec3, f32)> = (0..=28).map(|i| { let a = i as f32 / 28.0 * TAU; (V(0.0, a.cos() * RIM, a.sin() * RIM), 0.042) }).collect();
        k.gut(&rim, 7, if w.black { S::ENAMEL_RED.rust(0.02, 4.0) } else { S::HIDE.lit(1.2) });
        for i in 0..10 {
            let a = i as f32 / 10.0 * TAU;
            let d = V(0.0, a.cos(), a.sin());
            k.gut(&[(d * 0.10, 0.030), (d * 0.34, 0.020), (d * 0.70, 0.020), (d * (RIM - 0.02), 0.030)], 6, if i == 7 { S::RUSTED } else { w.bone });
            k.lathe((d * RIM).into(), d.into(), &[[0.026, 0.0], [0.020, 0.06], [0.030, 0.13], [0.024, 0.20], [0.010, 0.22]], 7, if i == 0 { w.lamp.lit(0.7) } else { w.brass });
        }
    });
    // ---- what it drives: three wheels, and the last of them is let go a tooth at a time
    k.part("train", [x - 0.06, c.y + 0.74, 0.17], |k| { k.gear([0.0; 3], [1.0, 0.0, 0.0], 0.30, 30, 0.035, 0.035, w.brass); k.tube([-0.05, 0.0, 0.0], [0.14, 0.0, 0.0], 0.022, 7, S::STEEL); });
    k.part("escape", [x - 0.10, c.y + 1.28, 0.0], |k| {
        k.lathe([0.0; 3], [1.0, 0.0, 0.0], &[[0.13, -0.010], [0.13, 0.010]], 15, w.brass);
        let e = |a: f32, r: f32| V(0.0, a.cos() * r, a.sin() * r);
        for i in 0..15 { let a = i as f32 / 15.0 * TAU; k.beam(e(a, 0.118).into(), e(a + 0.16, 0.205).into(), 0.016, 0.012, S::STEEL); }
        for i in 0..2 { let a = 0.4 + i as f32 / 4.0 * TAU; k.beam(e(a, 0.150).into(), e(a + std::f32::consts::PI, 0.150).into(), 0.018, 0.014, w.brass); }
        k.tube([-0.05, 0.0, 0.0], [0.18, 0.0, 0.0], 0.018, 6, S::STEEL);
    });
    k.part("anchor", [x - 0.10, c.y + 1.62, 0.0], |k| {
        k.tube([-0.06, 0.0, 0.0], [0.18, 0.0, 0.0], 0.020, 7, S::STEEL);
        k.gut(&[(V(0.0, -0.17, -0.17), 0.010), (V(0.0, -0.02, -0.15), 0.018), (V(0.0, 0.03, 0.0), 0.024), (V(0.0, -0.02, 0.15), 0.018), (V(0.0, -0.17, 0.17), 0.010)], 6, w.bone);
        // (the rod of it goes down behind everything, and in front of all at its end)
        k.gut(&[(V(-0.09, 0.0, 0.0), 0.008), (V(-0.16, -0.30, 0.0), 0.008), (V(-0.17, -0.78, 0.0), 0.008)], 5, S::STEEL);
        // (a frame, a hand high, and whoever hangs in it: arms up, feet together)
        k.moved([-0.17, -0.78, 0.0], |k| {
            for z in [-0.075f32, 0.075] { k.beam([0.0, 0.0, z], [0.0, -0.30, z], 0.010, 0.012, w.iron); }
            k.beam([0.0, 0.0, -0.085], [0.0, 0.0, 0.085], 0.012, 0.014, w.iron);
            let b = w.brass.lit(1.2);
            k.lathe([0.0, -0.058, 0.0], [0.0, 1.0, 0.0], &[[0.012, -0.022], [0.020, -0.006], [0.018, 0.014], [0.006, 0.022]], 7, b);
            k.taper([0.0, -0.170, 0.0], [0.026, 0.030], [0.0, -0.084, 0.0], [0.030, 0.050], b);
            for z in [-1.0f32, 1.0] { k.beam([0.0, -0.092, z * 0.024], [0.0, -0.004, z * 0.066], 0.010, 0.010, b); k.beam([0.0, -0.168, z * 0.008], [0.0, -0.290, z * 0.007], 0.014, 0.014, b); }
        });
    });
    // ---- the dial: from the one end to the other, and a red mark for how it was meant
    let d = V(x - 0.03, 3.62, 0.0);
    k.lathe((d + V(0.10, 0.0, 0.0)).into(), [-1.0, 0.0, 0.0], &[[0.12, -0.02], [0.30, 0.0], [0.33, 0.03], [0.33, 0.09], [0.29, 0.10]], 18, w.brass);
    let (ink, m) = (w.ink, w.plate);
    fine(k, [d + V(-0.006, 0.28, -0.28), d + V(-0.006, -0.28, -0.28), d + V(-0.006, -0.28, 0.28), d + V(-0.006, 0.28, 0.28)], Vec3::NEG_X, 56, 56, m, |t| {
        let g = t.own(if ink[0] > 100 { 1 } else { 5 });
        for y in 0..56 { for x in 0..56 { let (a, b) = (x as f32 - 27.5, y as f32 - 27.5); if a * a + b * b < 27.6 * 27.6 { t.put(x, y, g); } } }
        for i in 0..=20 { let a = (i as f32 / 20.0 * 240.0 - 120.0).to_radians(); let mark = i == 11; for r in 0..(if i % 5 == 0 || mark { 6 } else { 3 }) { let q = 25.0 - r as f32; t.put((27.5 + a.sin() * q).round() as i32, (27.5 - a.cos() * q).round() as i32, if mark { [200, 34, 24, 255] } else { ink }); } }
        t.write(4, 42, "FAST", 1, ink);
        t.write(37, 42, "SLOW", 1, ink);
    });
    k.part("pace", (d + V(-0.018, 0.0, 0.0)).into(), |k| { k.cube([0.0, 0.09, 0.0], [0.006, 0.27, 0.018], S::BLACK_IRON.lit(if w.black { 3.0 } else { 1.0 })); k.tube([-0.008, 0.0, 0.0], [0.008, 0.0, 0.0], 0.030, 9, w.brass); });
    k.part("glow.beat", [x - 0.02, 4.05, 0.0], |k| {
        k.gut(&[(V(0.10, -0.12, 0.0), 0.018), (V(0.06, 0.10, 0.0), 0.012), (V(-0.24, 0.12, 0.0), 0.012)], 6, w.brass);
        k.lathe([-0.27, 0.12, 0.0], [-0.25, -1.0, 0.0], &[[0.020, -0.01], [0.05, 0.02], [0.10, 0.08]], 10, w.iron);
        k.lathe([-0.275, 0.10, 0.0], [-0.25, -1.0, 0.0], &[[0.030, 0.0], [0.038, 0.03], [0.016, 0.055]], 7, w.lamp);
        k.lamp([-0.38, -0.14, 0.0], w.rgb, 3.0);
    });
    k.beam([x + 0.08, 3.30, 0.0], [x + 0.08, 3.98, 0.0], 0.06, 0.06, w.iron);
}

/// The board with the mains, at the other pier: eight knives as long as a forearm; under them seven levers, for the lamps of the hall, from the street to the fires; and, under a lid of glass, the red one.
fn mains(k: &mut Bench, w: &Dress) {
    let c = Vec3::from(MAINS);
    let slate = if w.black { S::BLACK_IRON.rust(0.0, 4.0).lit(0.9) } else { Stuff::new([0x1C2224, 0x2A3336, 0x3A4649, 0x4E5C5F, 0x67777A, 0x8A9A9C], Weave::Brushed).run(0.1).polish(0.3) };
    k.cube([c.x - 0.02, c.y + 0.20, 0.0], [0.06, 1.86, 1.86], slate);
    for z in [-0.88f32, 0.88] { k.beam([c.x - 0.09, 0.0, z], [c.x - 0.09, 2.98, z], 0.08, 0.08, w.iron); k.beam([c.x + 0.05, 0.0, z], [c.x - 0.06, 0.90, z], 0.05, 0.06, w.iron); }
    k.beam([c.x - 0.02, 2.90, -0.98], [c.x - 0.02, 2.90, 0.98], 0.09, 0.09, w.brass);
    k.block([c.x, 0.0, 0.0], [0.50, 2.90, 1.90]);
    // (what goes into it from above: bars as thick as a wrist)
    for i in 0..4 { let z = -0.63 + 0.42 * i as f32; k.gut(&[(V(c.x - 0.06, 2.72, z), 0.030), (V(c.x - 0.06, 3.40, z), 0.030), (V(c.x - 0.10, 4.20, z * 0.7), 0.030), (V(c.x - 0.12, 5.98, z * 0.6), 0.036)], 6, if i == 2 { S::COIL } else { S::COPPER }); }
    let names = ["THE LINE", "BELTS", "CHUTES", "LIFTS", "UPPER", "FOUNDRY", "HEADS", "THE FEED"];
    for n in 0..8usize {
        let (y, z) = knife(n);
        let x = c.x + 0.012;
        for (dy, long) in [(0.0f32, 0.05f32), (0.30, 0.06)] { for q in [-0.030f32, 0.030] { k.cube([x + 0.030, y + dy, z + q], [0.060, long, 0.010], S::COPPER); } k.cube([x + 0.004, y + dy, z], [0.012, 0.09, 0.11], w.brass); }
        k.part(&format!("main{n}"), [x + 0.045, y, z], |k| {
            k.tube([0.0, 0.0, -0.040], [0.0, 0.0, 0.040], 0.010, 6, S::STEEL);
            for q in [-0.018f32, 0.018] { k.cube([0.0, 0.165, q], [0.030, 0.350, 0.008], S::COPPER.rust(0.02, 4.0)); }
            k.cube([0.0, 0.345, 0.0], [0.034, 0.026, 0.060], w.iron);
            k.lathe([0.0, 0.350, 0.0], [0.30, 1.0, 0.0], &[[0.012, 0.0], [0.024, 0.02], [0.028, 0.09], [0.018, 0.13]], 8, if n == 7 { S::ENAMEL_RED } else { w.white });
        });
        // (what is written under it, looking to +x)
        let (a, b) = (0.170f32, 0.030f32);
        let q = V(x + 0.012, y - 0.105, z);
        k.cube([x + 0.004, y - 0.105, z], [0.012, 0.074, 0.36], w.brass);
        let (ink, m) = (w.ink, w.plate);
        fine(k, [q + V(0.0, b, a), q + V(0.0, -b, a), q + V(0.0, -b, -a), q + V(0.0, b, -a)], Vec3::X, 40, 7, m, |t| { let g = t.own(if ink[0] > 100 { 1 } else { 5 }); t.rect(0, 0, t.w, t.h, g); wrote(t, names[n], 1, ink); });
    }
    // ---- the lamps of the hall, bay by bay
    k.cube([c.x + 0.03, 1.02, 0.0], [0.05, 0.22, 1.62], w.iron).band(F::Sides, 0.0, 0.02, w.brass);
    for i in 0..7 {
        let z = bay(i);
        k.part(&format!("bay{i}"), [c.x + 0.060, 1.02, z], |k| { k.tube([0.0, 0.0, -0.022], [0.0, 0.0, 0.022], 0.016, 6, S::STEEL); k.gut(&[(V(0.0, 0.0, 0.0), 0.009), (V(0.075, 0.055, 0.0), 0.007)], 5, S::STEEL); k.lathe([0.072, 0.052, 0.0], [0.8, 0.6, 0.0], &[[0.008, 0.0], [0.018, 0.012], [0.012, 0.030]], 7, w.white); });
        k.part(&format!("bulb{i}"), [c.x + 0.056, 1.095, z], |k| { k.lathe([0.0; 3], [1.0, 0.0, 0.0], &[[0.016, -0.01], [0.016, 0.014], [0.008, 0.024]], 7, w.lamp); });
    }
    // ---- and the one that is for all of it
    let r = V(c.x + 0.30, 0.86, 0.0);
    k.beam([c.x + 0.02, 0.62, 0.0], [r.x, r.y - 0.16, 0.0], 0.10, 0.10, w.iron);
    k.lathe([r.x, r.y - 0.20, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.17, 0.03], [0.17, 0.10], [0.13, 0.14]], 14, w.iron).band(F::Skin, 0.0, 9.0, S::HAZARD);
    k.part("red", [r.x, r.y - 0.06, 0.0], |k| { k.tube([0.0, -0.06, 0.0], [0.0, 0.03, 0.0], 0.034, 8, S::STEEL); k.lathe([0.0, 0.015, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.108, 0.016], [0.104, 0.044], [0.066, 0.068], [0.02, 0.076]], 14, S::LAMP_RED.lit(0.75)); k.lamp([0.10, 0.20, 0.0], [1.0, 0.16, 0.08], 1.6); });
    k.part("lid.red", [r.x - 0.15, r.y - 0.05, 0.0], |k| {
        for z in [-0.14f32, 0.14] { k.beam([0.0, 0.0, z], [0.0, 0.17, z], 0.010, 0.012, w.brass); k.beam([0.30, 0.0, z], [0.30, 0.17, z], 0.010, 0.012, w.brass); k.beam([0.0, 0.17, z], [0.30, 0.17, z], 0.012, 0.012, w.brass); }
        for x in [0.0f32, 0.30] { k.beam([x, 0.17, -0.14], [x, 0.17, 0.14], 0.012, 0.012, w.brass); }
        k.tube([0.0, 0.0, -0.15], [0.0, 0.0, 0.15], 0.012, 6, S::STEEL);
    });
}
/// Where the pin of a knife is on that board: how high, and how far along; and where the lever of a bay is.
fn knife(n: usize) -> (f32, f32) {
    (MAINS[1] + if n < 4 { 0.52 } else { -0.16 }, -0.63 + 0.42 * (n % 4) as f32)
}
fn bay(i: usize) -> f32 {
    -0.66 + 0.22 * i as f32
}

/// Three cases of glass before the windows to the fires: the frames of them, and in the middle one the two wheels with whoever hangs there. (The other two machines are drawn into theirs by whoever draws the great ones.)
fn cases(k: &mut Bench, w: &Dress) {
    let case = |k: &mut Bench, at: Vec3, wide: f32, high: f32| {
        let (x, z, y) = (at.x, at.z, at.y);
        k.cube([x, y - 0.05, z], [wide + 0.10, 0.09, 0.96], w.case).band(F::Sides, 0.0, 0.03, w.brass);
        for a in [-1.0f32, 1.0] { for b in [-1.0f32, 1.0] {
            k.gut(&[(V(x + a * (wide * 0.5 - 0.04), 0.0, z + b * 0.38), 0.040), (V(x + a * (wide * 0.5 - 0.08), 0.30, z + b * 0.33), 0.022), (V(x + a * (wide * 0.5 - 0.02), y - 0.08, z + b * 0.40), 0.036)], 6, w.bone);
            k.beam([x + a * wide * 0.5, y - 0.02, z + b * 0.44], [x + a * wide * 0.5, y + high, z + b * 0.44], 0.026, 0.026, w.brass);
        } }
        for h in [0.0f32, high] { for b in [-0.44f32, 0.44] { k.beam([x - wide * 0.5, y + h, z + b], [x + wide * 0.5, y + h, z + b], 0.026, 0.026, w.brass); } for a in [-0.5f32, 0.5] { k.beam([x + a * wide, y + h, z - 0.44], [x + a * wide, y + h, z + 0.44], 0.026, 0.026, w.brass); } }
        k.cube([x, y + high + 0.012, z], [wide + 0.05, 0.022, 0.93], w.iron);
        k.block([x, 0.0, z], [wide + 0.10, y + high, 0.96]);
    };
    case(k, V(CASES[0].1[0], CASES[0].1[1], CASES[0].1[2]), 0.92, 1.16);
    case(k, V(CASES[1].1[0], CASES[1].1[1], CASES[1].1[2]), 0.92, 1.42);
    let c = Vec3::from(CASE);
    case(k, c, 1.24, 1.30);
    // ---- the wheels: two rings on one shaft, spokes, and on every hook somebody, or nobody
    k.tube([c.x, c.y, c.z], [c.x, c.y + 1.22, c.z], 0.016, 7, S::STEEL);
    let who = k.cast(|k| {
        let m = if w.black { S::STEEL } else { S::BONE.rust(0.0, 4.0).lit(1.1) };
        k.beam([0.0, 0.0, 0.0], [0.0, -0.020, 0.0], 0.0030, 0.0030, S::STEEL);
        k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.004, -0.006], [0.0070, 0.0], [0.004, 0.007]], 5, m);
        k.taper([0.0, -0.092, 0.0], [0.007, 0.007], [0.0, -0.038, 0.0], [0.014, 0.010], m);
    });
    for (n, (r, hooks, y)) in RINGS.into_iter().enumerate() {
        let b = k.part(["ring.great", "ring.small"][n], [c.x, y, c.z], |k| {
            let v: Vec<(Vec3, f32)> = (0..=30).map(|i| { let a = i as f32 / 30.0 * TAU; (V(a.sin() * r, 0.0, a.cos() * r), 0.0085) }).collect();
            k.gut(&v, 5, w.brass);
            for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.beam([0.0, 0.012, 0.0], [a.sin() * r, 0.0, a.cos() * r], 0.008, 0.006, w.iron); }
            k.tube([0.0, -0.02, 0.0], [0.0, 0.03, 0.0], 0.030, 8, w.brass);
        });
        // (each is a part of its own: it is there when somebody hangs on that hook, and not when nobody does)
        k.on(b, |k| for h in 0..hooks { let a = h as f32 / hooks as f32 * TAU; k.part(&format!("hook{n}.{h}"), [a.sin() * r, -0.006, a.cos() * r], |k| k.put(&who, Affine3A::IDENTITY)); });
    }
    // (what lights them)
    for (i, (x, y)) in [(CASES[0].1[0], 1.74f32), (CASES[1].1[0], 2.00), (c.x, 1.88)].into_iter().enumerate() {
        k.part(&format!("glow.case{i}"), [x, y, c.z + 0.30], |k| { k.cube([0.0, 0.03, 0.0], [0.24, 0.030, 0.05], w.iron); k.cube([0.0, 0.010, 0.0], [0.20, 0.016, 0.03], w.lamp); k.lamp([0.0, -0.22, -0.16], w.rgb, 1.3); });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far a bar leans out while nothing is written, and how far it goes to strike; how far the lids of the eye open; how far a shoe stands off; and a knife that is out.
const LEANS: f32 = 13.0;
const BLOW: f32 = -97.0;
const LIDS: f32 = 61.0;
const OFF: f32 = -26.0;
const OUT: f32 = -74.0;
/// How far the ribs go round until they lie over the keys.
const SHUT: f32 = 248.0;
/// How often the wheel goes round from the one end to the other, in degrees; and the needle.
const TURNS: f32 = 1080.0;
fn needle(state: f32) -> f32 {
    240.0 * state.clamp(0.0, 1.0) - 120.0
}
/// How far round the wheel of a row or a road is at such a beat: its red slice is on top when they fall.
fn round(b: f32) -> f32 {
    ((b / 128.0).fract() - 1.0) * 360.0
}
/// Where that slice is when somebody holds it.
const HELD: f32 = -180.0;
/// Where the wheel of the beat stands as long as nobody has been at it.
const USUAL: f32 = 0.53;
/// How he hangs at each of the windows ([`window`]): where the trolley is, where the end of his neck is from there, and what he looks at, from there as well.
fn hangs_at(i: usize) -> (f32, Vec3, Vec3) {
    match i {
        0 => (0.78, V(-0.05, -3.42, 0.05), V(-0.78, -4.60, 0.72)),
        1 => (-1.05, V(0.12, -3.00, -0.20), V(1.05, -2.70, 1.60)),
        2 => (2.90, V(0.85, -2.98, 1.05), V(14.0, -9.0, 6.0)),
        3 => (2.90, V(0.95, -2.94, -1.20), V(14.0, -5.0, -9.0)),
        4 => (1.95, V(0.05, -2.62, -2.10), V(3.0, -9.0, -26.0)),
        5 => (-1.95, V(-0.05, -2.55, -2.15), V(-3.0, -7.0, -26.0)),
        6 => (-2.90, V(-0.95, -2.94, -1.20), V(-14.0, -7.0, -9.0)),
        _ => (-2.90, V(-0.85, -2.98, 1.05), V(-14.0, -2.0, 6.0)),
    }
}
/// How he hangs beside whoever stands there: over their shoulder, near enough to read what they read.
fn beside(eyes: Vec3) -> (f32, Vec3, Vec3) {
    let m = if eyes.x > 0.9 { -1.0 } else { 1.0 };
    let x = (eyes.x + 0.86 * m).clamp(-RUNS, RUNS);
    let z = (eyes.z - RAIL[2] + 0.28).clamp(-1.8, 0.35);
    (x, V(0.0, -3.46 + 0.10 * z.abs().min(1.6), z), eyes - V(x, RAIL[1], RAIL[2]))
}
/// The end of his neck is there, and he looks at that; both from the trolley.
fn he_looks(rig: &Rig, p: &mut Pose, at: Vec3, to: Vec3, bows: f32) {
    let car = rig.bone("car");
    let (up, roll) = looks(at, to, bows);
    let (at, way) = (Spot::On(car, at - up * 0.06), Way::With(car, up));
    p.reach[rig.arm("neck")] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
}

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (c, seed) = (n.clock, n.seed as u64);
    let b = |x: &str| rig.bone(x);
    let t = told(n);
    let beat = beat(n);
    let u = beat.fract();
    idle::knows(rig, p, n, [[-2.2, 1.0, -2.0], [2.2, 2.4, 3.1]]);
    throat::alive(rig, p, n, 0);
    throat::alive(rig, p, n, 1);
    let near = since(n.clocks.near.max(n.clocks.stare), 1.1, 2.4);
    let free = idle(n);
    // ---- what is not there as long as nobody needs it
    p.grow[b("torn") as usize] = Vec3::splat(GONE);
    // ---- the eye: open; and now and then it shuts for a moment, as eyes do
    let every = 7.3 + 5.0 * crate::dice::at((c / 12.3) as i32, 3, seed);
    let blinks = hump((c / every).fract() * every, 0.10, 0.11) * free;
    p.turn(b("lid.up"), Vec3::X, LIDS * (1.0 - blinks));
    p.turn(b("lid.low"), Vec3::X, -LIDS * (1.0 - blinks));
    // ---- the wheels of rows and roads, and the shoes over them
    for g in 0..11usize {
        let held = t.held >> g & 1 == 1 || t.brake;
        p.turn(b(&format!("disc{g}")), Vec3::Z, if held { HELD } else { round(beat) });
        p.turn(b(&format!("shoe{g}")), Vec3::X, if held { 0.0 } else { OFF + 2.0 * stir(c * 0.7 + g as f32, seed ^ 40) });
    }
    // ---- so many beats until they fall. Each goes over with the beat, and is a hair late
    let left = 128.0 - (beat.rem_euclid(128.0)).floor();
    let over = ease((u - 0.02) / 0.11);
    for i in 0..3 {
        let ten = [100.0f32, 10.0, 1.0][i];
        let (is, was) = ((left / ten).floor() % 10.0, ((left + 1.0) / ten).floor() % 10.0);
        let by = if is == was { 0.0 } else { (is - was + 5.0).rem_euclid(10.0) - 5.0 };
        p.turn(b(&format!("count{i}")), Vec3::X, 36.0 * (was + by * over));
    }
    // ---- what goes round and breathes in it
    p.turn(b("shaft"), Vec3::X, (n.run * 74.0).rem_euclid(360.0));
    for i in 0..2 {
        let x = ((beat / 4.0) + 0.5 * i as f32).fract();
        let full = if x < 0.42 { ease(x / 0.42) } else { 1.0 - ease((x - 0.42) / 0.58) };
        let k = 0.80 + 0.22 * full;
        p.grow[b(["lung0", "lung1"][i]) as usize] = Vec3::new(1.0 + 0.02 * full, k, 1.0);
        p.slide(b(["lid0", "lid1"][i]), Vec3::Y * (0.350 * (k - 1.0)));
    }
    // ---- the pipes: their lips tremble, one after the other; and now and then something comes up, and the bead under its number burns for a moment
    let slot = c / 4.7;
    let who = crate::dice::at(slot as i32, 5, seed);
    let comes = hump(slot.fract() * 4.7, 0.5, 0.5);
    for wall in 0..2 { for i in 0..8 {
        let mine = (who * 24.0) as usize == wall * 8 + i;
        let k = if mine { comes } else { 0.0 };
        p.turn(b(&format!("lip{wall}{i}")), Vec3::X, 3.0 * stir(c * 1.3 + (wall * 8 + i) as f32 * 1.7, seed ^ 41).max(0.0) + 14.0 * k * (0.7 + 0.3 * (c * 60.0).sin()));
        p.grow[b(&format!("bead{wall}{i}")) as usize] = Vec3::splat((k * 1.0).max(GONE));
        // (the stop of a storey that has been stopped is out)
        p.slide(b(&format!("stop{wall}{i}")), Vec3::NEG_Z * if t.still >> i & 1 == 1 { 0.052 } else { 0.0 });
    } }
    // ---- the bars stand open, and breathe; and if somebody comes near they stand up a little, as hair does
    for g in 0..14usize {
        let v = LEANS + 4.0 * stir(c * 0.45 + g as f32 * 0.5, seed ^ 42) * (1.0 - 0.5 * near) - 7.0 * near;
        p.turn(b(&format!("bars{g}")), Vec3::X, v);
    }
    for i in 0..2 { let l = lamp_on(rig, &format!("glow{i}")); p.lamp[l] = 0.90 + 0.10 * stir(c * 2.7 + i as f32 * 5.0, seed ^ 43); }
    let l = lamp_on(rig, "glow.her"); p.lamp[l] = 0.72 + 0.18 * stir(c * 1.9, seed ^ 44);
    // ---- the wheel of the beat stands where somebody has left it, and what it drives goes by it
    let state = if n.state > 0.0 { n.state.clamp(0.0, 1.0) } else { USUAL };
    p.turn(b("wheel"), Vec3::X, state * TURNS + 0.5 * stir(c * 0.8, seed ^ 45));
    p.turn(b("pace"), Vec3::X, needle(state) + 1.2 * stir(c * 1.4, seed ^ 46));
    p.turn(b("train"), Vec3::X, (-6.0 * beat).rem_euclid(360.0));
    p.turn(b("escape"), Vec3::X, 12.0 * (beat.floor() + ease(u / 0.10)) % 360.0);
    // (at the end of every swing it stands for a moment, and that is the beat)
    p.turn(b("anchor"), Vec3::X, -6.5 * (beat * std::f32::consts::PI).cos());
    // ---- the mains, as they are; and the lamps of the hall
    for i in 0..8 { p.turn(b(&format!("main{i}")), Vec3::Z, if t.mains >> i & 1 == 1 { 0.0 } else { OUT }); }
    let light = t.mains != 0 && t.mains != 4;
    for i in 0..7 {
        p.turn(b(&format!("bay{i}")), Vec3::Z, if light { 0.0 } else { -62.0 });
        p.grow[b(&format!("bulb{i}")) as usize] = Vec3::splat(if light { 1.0 } else { 0.55 });
        p.heat(b(&format!("bulb{i}")), 0.0);
    }
    // ---- the two small wheels, hook by hook, as the great ones do; and whoever hangs there
    for (n_, name) in ["ring.great", "ring.small"].into_iter().enumerate() {
        let hooks = RINGS[n_].1 as f32;
        let q = (beat - if n_ == 0 { 0.0 } else { 2.0 }) / HOOK as f32;
        p.turn(b(name), Vec3::Y, ((q.rem_euclid(hooks)) * 360.0 / hooks).rem_euclid(360.0));
    }
    let (g0, s0) = (b("hook0.0") as usize, b("hook1.0") as usize);
    for h in 0..48 { if t.great >> h & 1 == 0 { p.grow[g0 + h] = Vec3::splat(GONE); } }
    for h in 0..36 { if t.small >> h & 1 == 0 { p.grow[s0 + h] = Vec3::splat(GONE); } }
    // ---- he goes from window to window. He does not hurry; and if somebody has come in he is beside them, and has been for a while
    let run = n.run;
    let i = (run / STAYS).floor();
    let v = ease((run - i * STAYS) / 3.4);
    let (was, is) = (hangs_at(his_round(i as i64 - 1, n.seed) as usize), hangs_at(his_round(i as i64, n.seed) as usize));
    let along = (was.0 + (is.0 - was.0) * v, was.1.lerp(is.1, v), was.2.lerp(is.2, v));
    // (on the way he looks where he goes, and that is past whoever stands below)
    let along = (along.0, along.1 + Vec3::Y * 0.22 * hump(v, 0.5, 0.5) * ((is.0 - was.0).abs() / 3.0).min(1.0), along.2);
    let to = n.eyes.map_or(along, beside);
    let k = if n.eyes.is_some() { near } else { 0.0 };
    let o = V(stir(c * 0.21, seed ^ 47) * 0.07, stir(c * 0.26, seed ^ 48) * 0.05, stir(c * 0.19, seed ^ 49) * 0.07);
    let (x, at, gaze) = (along.0 + (to.0 - along.0) * k, along.1.lerp(to.1, k) + o, along.2.lerp(to.2, k) + o * 3.0);
    let car = b("car");
    p.slide(car, Vec3::X * x);
    he_looks(rig, p, at, gaze, 0.7);
    // (his watch hangs down whichever way he goes; and he writes, a few words at a time)
    p.turn(b("watch"), Vec3::Z, 5.0 * stir(c * 0.9, seed ^ 50));
    let x = (c / 9.7 + 0.13 * (seed % 7) as f32).fract() * 9.7;
    let writes = hump(x, 1.5, 0.35).max(hump(x, 2.3, 0.45)).max(hump(x, 6.1, 0.4));
    p.turn(b("scribe"), Vec3::Y, 3.0 + 7.0 * writes * ((x * 1.1).fract() - 0.5) + writes * 1.6 * (c * 23.0).sin());
    p.turn(b("scribe"), Vec3::X, -9.0 * (1.0 - writes) + writes * 1.3 * (c * 31.0).sin());
    let l = lamp_on(rig, "glow.him"); p.lamp[l] = 0.85 + 0.10 * stir(c * 2.2, seed ^ 51);
    // ---- her hands lie on the keys; and there is always something to be written down
    for wall in 0..2 {
        let (at, way) = rests(wall);
        let q = V(stir(c * 0.3 + wall as f32 * 3.0, seed ^ 52), 0.4 * stir(c * 0.5, seed ^ 53), stir(c * 0.27 + wall as f32, seed ^ 54)) * 0.018;
        p.reach[rig.arm(["hand0", "hand1"][wall])] = Some(Reach { from: Spot::At(at + q), to: Spot::At(at + q), mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(way), Way::Dir(way), 1.0), roll: 0.0, open: 0.34 + 0.10 * stir(c * 0.6 + wall as f32, seed ^ 55), shake: Vec3::ZERO });
    }
    let _ = sp;
    porter_idle::plays(rig, sp, p, n, MAKE.id, secs(9.0), &|s, i| writes_it_down(s, rig, i), &|s| has_seen_you(s, rig));
}
fn lamp_on(rig: &Rig, part: &str) -> usize {
    let b = rig.bone(part);
    rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0)
}

// ------------------------------------------------------------------------------------------------ what it does when somebody asks something of it

/// Whoever plays it: her two hands and where the bars are, his neck and his arm.
struct Desk<'a> {
    rig: &'a Rig,
    h: [Hand; 2],
    car: Id,
    neck: Hand,
    his: Hand,
    /// which of her hands is not on the keys just now
    away: [bool; 2],
    /// how far the roller has gone
    rolled: f32,
}
impl<'a> Desk<'a> {
    fn of(s: &mut Score, rig: &'a Rig, act: bool) -> Desk<'a> {
        let d = Desk { rig, h: [s.hand(rig.arm("hand0")), s.hand(rig.arm("hand1"))], car: rig.bone("car"), neck: s.hand(rig.arm("neck")), his: s.hand(rig.arm("his")), away: [false; 2], rolled: 0.0 };
        for w in 0..2 { let (at, way) = rests(w); s.rests(d.h[w].arm, Spot::At(at), Way::Dir(way)); }
        for g in 0..14 { let b = rig.bone(&format!("bars{g}")); s.mine(b); s.set(b, Dof::RX, LEANS); }
        if !act { s.over_from(d.car, 0.0, 1.0); }
        d
    }
    fn b(&self, n: &str) -> Id {
        self.rig.bone(n)
    }
    // ---- she
    /// So many letters are struck from `t` on, a word at a time. Says when that is over.
    fn types(&mut self, s: &mut Score, t: f32, n: usize, hard: f32) -> f32 {
        let mut t = t;
        let mut last = 20usize;
        for i in 0..n {
            let mut g = s.dice.below(14);
            if g == last { g = (g + 5) % 14; }
            if self.away[g / 7] && !self.away[1 - g / 7] { g = (g + 7) % 14; }
            last = g;
            let (b, w) = (self.b(&format!("bars{g}")), g / 7);
            s.go(b, Dof::RX, t - 0.052, 0.050, BLOW, Ease::Hit);
            s.go(b, Dof::RX, t + 0.006, 0.105, LEANS + 3.0, Ease::Out);
            s.go(b, Dof::RX, t + 0.115, 0.10, LEANS, Ease::Soft);
            s.sound(t, "arm.mill.type", Spot::at(STRIKES), 0.50 * hard, 0.90 + 0.022 * g as f32);
            // (the keys under that hand go down, and the hand with them)
            let key = self.b(&format!("key{w}{}{}", s.dice.below(3), s.dice.below(4)));
            s.go(key, Dof::RX, t - 0.055, 0.045, 5.5, Ease::Hit);
            s.go(key, Dof::RX, t + 0.02, 0.09, 0.0, Ease::Out);
            if i % 2 == 0 && !self.away[w] {
                let (at, _) = rests(w);
                let (dx, dz) = (s.dice.range(-0.17, 0.17), s.dice.range(-0.05, 0.15));
                let mut h = self.h[w];
                h.t = h.t.max(t - 0.075);
                if h.t < t + 0.01 {
                    let q = at + V(dx, 0.022 + 0.10 * (dz + 0.05), dz);
                    let long = (t - h.t).max(0.03);
                    s.over(&mut h, Spot::At(q - Vec3::Y * 0.016), long, Ease::Hit, [0.0, 0.018, 0.0]);
                    s.to(&mut h, Spot::At(q), 0.06, Ease::Out);
                    self.h[w] = h;
                }
            }
            t += s.dice.range(0.070, 0.105) + if s.dice.chance(0.16) { 0.12 } else { 0.0 };
        }
        t
    }
    /// The roller goes on by a line, and the paper with it.
    fn feeds(&mut self, s: &mut Score, t: f32) -> f32 {
        self.rolled -= 31.0;
        s.go(self.b("roller"), Dof::RX, t, 0.16, self.rolled, Ease::Notch(3));
        s.sound(t + 0.02, "arm.mill.home", Spot::at(STRIKES), 0.42, 1.0);
        t + 0.18
    }
    /// One of her hands is there at that second.
    fn reaches(&mut self, s: &mut Score, w: usize, t: f32, long: f32, at: Spot, way: Way, e: Ease) {
        let mut h = self.h[w];
        h.t = h.t.max(t - long);
        s.point(&h, way, (t - h.t).max(0.06) * 0.9);
        let long = (t - h.t).max(0.06);
        s.over(&mut h, at, long, e, [0.0, 0.05, -0.05]);
        self.h[w] = h;
        self.away[w] = true;
    }
    fn home(&mut self, s: &mut Score, w: usize, t: f32, long: f32) {
        let mut h = self.h[w];
        h.t = h.t.max(t);
        s.open(&h, 0.4, 0.2, Ease::Out);
        s.home(&mut h, long);
        self.h[w] = h;
        self.away[w] = false;
    }
    /// She draws the stop of a storey: it comes out at `t`, and the pipe of that storey speaks.
    fn stop(&mut self, s: &mut Score, wall: usize, r: usize, t: f32, long: f32, loud: f32) {
        let b = self.b(&format!("stop{wall}{r}"));
        let grip = Spot::on(b, [0.0, 0.0, -0.050]);
        self.reaches(s, wall, t - 0.10, 0.42, grip, Way::Dir(V(side(wall) * -0.25, -0.10, 1.0).normalize()), Ease::Snap);
        let h = self.h[wall];
        s.open(&h, 0.04, 0.08, Ease::Snap);
        s.mine(b);
        s.go(b, Dof::Z, t, 0.07, -0.056, Ease::Snap);
        s.sound(t + 0.05, "arm.mill.button", grip, 0.6, 0.9);
        let mut h = self.h[wall];
        h.t = h.t.max(t);
        s.to(&mut h, grip, 0.10, Ease::Line);
        self.h[wall] = h;
        self.speaks(s, wall, r, t + 0.12, long, loud);
        self.home(s, wall, t + 0.22, 0.55);
        s.go(b, Dof::Z, t + long + 0.2, 0.12, 0.0, Ease::Hit);
        s.sound(t + long + 0.31, "arm.mill.tick", grip, 0.4, 0.8);
    }
    /// A pipe speaks: its lip stands off, there is steam at its mouth, and the bead under its number burns.
    fn speaks(&self, s: &mut Score, wall: usize, r: usize, t: f32, long: f32, loud: f32) {
        let (lip, bead) = (self.b(&format!("lip{wall}{r}")), self.b(&format!("bead{wall}{r}")));
        s.mine(bead);
        s.set(bead, Dof::Size, -1.0);
        s.go(bead, Dof::Size, t - 0.04, 0.05, 0.25, Ease::Snap);
        s.go(bead, Dof::Size, t + long, 0.30, -1.0, Ease::In);
        s.go(lip, Dof::RX, t, 0.06, 21.0, Ease::Hit);
        for i in 0..(long / 0.09) as usize { s.go(lip, Dof::RX, t + 0.06 + 0.09 * i as f32, 0.09, if i % 2 == 0 { 15.0 } else { 20.0 }, Ease::Soft); }
        s.go(lip, Dof::RX, t + long, 0.25, 0.0, Ease::Out);
        let mouth = Spot::on(lip, [0.0, -0.02, -0.05]);
        s.fx(t, long * 0.7, Fx::Steam, mouth, [side(wall) * -0.10, 0.30, -1.0], 0.34 * loud);
        s.sound(t, "arm.mill.tube", mouth, 0.55 * loud, 1.25 - 0.07 * r as f32);
        // (the longest one is the lowest: a tone for every storey, down a scale that nobody sings)
        s.hum(t + 0.03, long, "arm.on.mill.organ", mouth, 0.42 * loud, 1.50 / 2f32.powf(r as f32 / 7.0) * if wall == 0 { 1.0 } else { 1.189 });
    }
    // ---- he
    /// He is there at `t` (the trolley, and the end of his neck from it), and looks at that; it takes him so long at the most.
    #[allow(clippy::too_many_arguments)]
    fn he(&mut self, s: &mut Score, t: f32, long: f32, to: (f32, Vec3, Vec3), bows: f32, e: Ease) {
        self.neck.t = self.neck.t.max(t - long);
        let from = self.neck.t;
        let long = (t - from).max(0.2);
        s.go(self.car, Dof::X, from, long, to.0, Ease::Soft);
        let (up, roll) = looks(to.1, to.2, bows);
        s.point(&self.neck, Way::With(self.car, up), long * 0.95);
        let was = s.rolled_to(self.neck.arm);
        s.roll(&self.neck, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.95, Ease::Soft);
        let mut h = self.neck;
        s.over(&mut h, Spot::On(self.car, to.1 - up * 0.06), long, e, [0.0; 3]);
        self.neck = h;
    }
    /// Where he is when it begins, upright, whatever his habit had him do: from there he goes on.
    fn he_hangs(&self, s: &mut Score, to: (f32, Vec3, Vec3)) {
        let (up, roll) = looks(to.1, to.2, 0.7);
        s.rests(self.neck.arm, Spot::On(self.car, to.1 - up * 0.06), Way::With(self.car, up));
        s.rolled(self.neck.arm, roll);
        s.set(self.car, Dof::X, to.0);
    }
    /// He writes it down: with the pencil, for so long.
    fn notes(&self, s: &mut Score, t: f32, long: f32) {
        let b = self.b("scribe");
        s.over_from(b, t, 0.15);
        let n = (long / 0.13) as usize;
        for i in 0..n { let u = (i % 9) as f32; s.go(b, Dof::RY, t + 0.13 * i as f32, 0.12, -4.0 + 1.4 * u + if i % 2 == 0 { 1.6 } else { -1.6 }, Ease::Soft); }
        s.go(b, Dof::RY, t + long, 0.2, 3.0, Ease::Soft);
        s.go(b, Dof::RX, t, 0.12, 1.0, Ease::Soft);
        s.go(b, Dof::RX, t + long, 0.25, -9.0, Ease::Soft);
        s.hum(t, long, "arm.on.mill.pen", Spot::On(b, Vec3::ZERO), 0.30, 1.1);
    }
}
/// Which wall, which storey and which column a job is about; and if it is about none of the boxes, a storey, or nothing.
fn about(j: &Job) -> (Option<usize>, Option<usize>) {
    let p = j.place;
    if p < STOREY { (Some(p as usize / 56), Some(p as usize % 56 / 7)) } else if p < STOREY + 8 { (None, Some((p - STOREY) as usize)) } else if (GANG..GANG + 11).contains(&p) { (Some((p - GANG >= 4) as usize), None) } else { (None, None) }
}
/// Out of which window one sees that wall best.
fn towards(wall: Option<usize>, r: Option<usize>) -> (f32, Vec3, Vec3) {
    let lower = r.map_or(0.0, |r| 6.0 - 4.0 * r as f32);
    match wall {
        Some(0) => (-2.7, V(-0.90, -2.98, -0.40), V(-14.0, -5.0 + lower * 0.6, -2.0)),
        Some(_) => (2.7, V(0.90, -2.98, -0.40), V(14.0, -5.0 + lower * 0.6, -2.0)),
        None => (1.4, V(0.0, -2.62, -2.10), V(-1.0, -7.0 + lower * 0.5, -24.0)),
    }
}

/// What she does of her own accord: a line or two of what has happened out there; now and then she stops in the middle, listens, and strikes out a word.
fn writes_it_down(s: &mut Score, rig: &Rig, i: u64) {
    let mut d = Desk::of(s, rig, true);
    let n = 9 + s.dice.below(12);
    let t = d.types(s, 0.7, n, 0.55);
    match i % 4 {
        0 => { let t = d.feeds(s, t + 0.12); let t = d.types(s, t + 0.4, 7, 0.5); d.feeds(s, t + 0.1); }
        1 => { let t = t + 0.7; for k in 0..5 { let g = rig.bone("bars3"); s.go(g, Dof::RX, t + 0.12 * k as f32 - 0.05, 0.05, BLOW, Ease::Hit); s.go(g, Dof::RX, t + 0.12 * k as f32 + 0.005, 0.06, LEANS, Ease::Out); s.sound(t + 0.12 * k as f32, "arm.mill.type", Spot::at(STRIKES), 0.35, 0.8); } }
        2 => {
            // (a stop has come out a finger's breadth, and she pushes it home)
            let r = s.dice.below(8);
            let w = s.dice.below(2);
            let b = rig.bone(&format!("stop{w}{r}"));
            let at = Spot::on(b, [0.0, 0.0, -0.052]);
            d.reaches(s, w, t + 1.0, 0.8, at, Way::Dir(Vec3::Z), Ease::Soft);
            s.sound(t + 1.0, "arm.mill.tap", at, 0.3, 1.2);
        }
        _ => { d.feeds(s, t + 0.1); }
    }
    for w in 0..2 { let t = d.h[w].t + 0.15; d.home(s, w, t, 0.6); }
}
/// What she does when somebody has come in: she writes that down as well, and then her hands lie still.
fn has_seen_you(s: &mut Score, rig: &Rig) {
    let mut d = Desk::of(s, rig, true);
    let t = d.types(s, 0.5, 5, 0.6);
    d.feeds(s, t + 0.1);
    for w in 0..2 { let t = d.h[w].t + 0.1; d.home(s, w, t, 0.5); }
    s.end(6.0);
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut d = Desk::of(&mut s, rig, false);
    let (wall, r) = about(j);
    let w = wall.unwrap_or(1);
    let stands = (j.at != Vec3::ZERO).then_some(j.at).unwrap_or(V(0.05, 1.62, 1.10));
    let you = beside(stands);
    d.he_hangs(&mut s, you);
    // (whatever is done, he looks at it, and then at whoever has done it)
    let lids = [rig.bone("lid.up"), rig.bone("lid.low")];
    let shuts = |s: &mut Score, t: f32, long: f32, to: f32, e: Ease| { for (i, b) in lids.into_iter().enumerate() { s.go(b, Dof::RX, t, long, if i == 0 { to } else { -to }, e); } };
    let gang = (j.kind as usize).checked_sub(1).filter(|g| *g < 11);
    match j.option {
        0 => {
            // ---- the eye shuts, and opens somewhere else
            for b in lids { s.mine(b); }
            shuts(&mut s, 0.0, 0.0, LIDS, Ease::Line);
            for (i, b) in lids.into_iter().enumerate() { s.set(b, Dof::RX, if i == 0 { LIDS } else { -LIDS }); }
            shuts(&mut s, 0.10, 0.13, 0.0, Ease::In);
            s.sound(0.23, "arm.mill.lid", Spot::at(EYE), 0.65, 0.8);
            shuts(&mut s, 0.42, 0.30, LIDS * 1.06, Ease::Snap);
            shuts(&mut s, 0.74, 0.30, LIDS, Ease::Soft);
            s.sound(0.46, "arm.mill.lens", Spot::at(EYE), 0.45, 1.0);
            if let Some(r) = r { d.stop(&mut s, w, r, 0.62, 0.75, 0.8); }
            d.he(&mut s, 1.1, 1.0, towards(wall, r), 0.9, Ease::Soft);
            let t = d.types(&mut s, 0.95, 5, 0.6);
            d.feeds(&mut s, t + 0.08);
            s.deed(0.24, Deed::Serve(0));
            s.end(2.6);
        }
        1 | 2 => {
            // ---- a shoe comes down on a wheel, or goes up from it
            let down = j.option == 1;
            let g = gang.unwrap_or(if w == 0 { 0 } else { 4 });
            let side_ = (g >= 4) as usize;
            let (shoe, disc) = (rig.bone(&format!("shoe{g}")), rig.bone(&format!("disc{g}")));
            let knob = Spot::on(shoe, [0.0, 0.082, -0.050]);
            let t = next(j, 0.75, 1.0, 0.0);
            s.over_from(shoe, 0.0, 0.03);
            s.set(shoe, Dof::RX, if down { OFF } else { 0.0 });
            s.over_from(disc, 0.0, 0.03);
            // (it runs until then as it runs; and afterwards as it will)
            let b = |t: f32| round(first(j) + t / crate::score::BEAT);
            let end = t + 2.2;
            if down { s.set(disc, Dof::RZ, b(0.0)); s.go(disc, Dof::RZ, 0.0, t, b(t), Ease::Line); s.go(disc, Dof::RZ, t, 0.55, HELD + if b(t) > HELD { 0.0 } else { 0.0 }, Ease::Out); }
            else { s.set(disc, Dof::RZ, HELD); s.go(disc, Dof::RZ, t + 0.05, end - t - 0.05, b(end), Ease::In); }
            d.reaches(&mut s, side_, t - 0.12, 0.55, knob, Way::Dir(V(0.0, -0.62, 0.78)), Ease::Snap);
            let h = d.h[side_];
            s.open(&h, 0.06, 0.08, Ease::Snap);
            s.go(shoe, Dof::RX, t - 0.06, 0.06, if down { 0.0 } else { OFF }, if down { Ease::Hit } else { Ease::Snap });
            s.sound(t, if down { "arm.mill.clamp" } else { "arm.mill.unlatch" }, knob, 0.75, if down { 0.9 } else { 1.1 });
            if down { s.hum(t, 0.55, "arm.on.mill.strain", knob, 0.40, 1.6); s.sound(t + 0.5, "arm.mill.squeak", knob, 0.4, 1.2); s.fx(t, 0.4, Fx::Sparks, Spot::on(disc, [0.0, 0.085, 0.0]), [side(side_) * 0.5, 0.6, -0.6], 0.16); }
            let mut h = d.h[side_];
            h.t = h.t.max(t);
            s.to(&mut h, knob, 0.15, Ease::Line);
            d.h[side_] = h;
            d.home(&mut s, side_, t + 0.35, 0.6);
            if let Some(r) = r { d.speaks(&mut s, w, r, t + 0.18, 0.45, 0.7); }
            d.he(&mut s, t + 0.6, 0.9, towards(Some(side_), r), 0.9, Ease::Soft);
            let u = d.types(&mut s, t + 0.55, 7, 0.65);
            d.feeds(&mut s, u + 0.08);
            s.deed(t, Deed::Serve(j.option));
            s.say(t + 0.7, Voice::Head, if down { "hold" } else { "go" });
            s.end(end + 0.3);
        }
        3 => {
            // ---- what is to be done is typed out, torn off, rolled up, and blown down a pipe
            let t = d.types(&mut s, 0.35, 13, 0.75);
            let t = d.feeds(&mut s, t + 0.06);
            let r = r.unwrap_or(0);
            d.stop(&mut s, w, r, t + 0.45, 0.95, 1.25);
            let u = t + 0.57;
            s.sound(u + 0.10, "arm.mill.valve", Spot::on(rig.bone(&format!("lip{w}{r}")), [0.0; 3]), 0.8, 0.8);
            s.cue(u, What::Jolt(0.04));
            let l = rig.bone(["lung0", "lung1"][w]);
            s.go(l, Dof::Long, u - 0.05, 0.16, -0.22, Ease::Hit);
            s.go(l, Dof::Long, u + 0.4, 0.9, 0.0, Ease::Oil);
            d.he(&mut s, u + 0.8, 1.0, towards(wall, Some(r)), 0.9, Ease::Soft);
            d.notes(&mut s, u + 0.9, 0.9);
            s.deed(u, Deed::Serve(3));
            s.say(u + 0.7, Voice::Head, "set");
            s.end(u + 2.0);
        }
        4 => {
            // ---- somebody is a plug on a cord: out of one hole, and into another
            let to = (j.many as u8).min(111);
            let (wt, rt) = (to as usize / 56, to as usize % 56 / 7);
            let i = s.dice.below(3);
            let plug = rig.bone(&format!("plug{wt}{i}"));
            let back = wing(wt);
            let facing = Quat::from_rotation_y((TURNED * side(wt)).to_radians());
            let (home, _) = at_hole(hole(wt, [1, 4, 6][i], [2, 4, 1][(i + wt) % 3]));
            let (at, _) = at_hole(to);
            let hold = Spot::on(plug, [0.0, 0.0, -0.052]);
            let into = Way::Dir(back.transform_vector3(V(0.0, -0.10, 1.0)).normalize());
            let out = back.transform_vector3(Vec3::NEG_Z);
            let t = 0.75;
            s.mine(plug);
            s.rides(rig, plug, 0.0, 0.0, Spot::At(home), facing, Ease::Line, [0.0; 3]);
            d.reaches(&mut s, wt, t, 0.62, hold, into, Ease::Snap);
            let h = d.h[wt];
            s.open(&h, 0.02, 0.10, Ease::Snap);
            s.sound(t + 0.06, "arm.mill.finger", hold, 0.4, 1.0);
            // (it does not come at once: whoever that is holds on)
            for (k, far) in [(0usize, 0.006f32), (1, 0.002)] { s.rides(rig, plug, t + 0.14 + 0.12 * k as f32, 0.10, Spot::At(home + out * far), facing, Ease::Soft, [0.0; 3]); }
            let a = t + 0.42;
            s.rides(rig, plug, a, 0.10, Spot::At(home + out * 0.09), facing, Ease::Snap, [0.0; 3]);
            s.sound(a + 0.02, "arm.mill.unplug", Spot::At(home), 0.7, 1.0);
            s.fx(a + 0.02, 0.12, Fx::Sparks, Spot::At(home), (out + Vec3::Y * 0.3).into(), 0.10);
            let far = (at - home).length();
            let b = s.rides(rig, plug, a + 0.14, 0.45 + 0.5 * far, Spot::At(at + out * 0.09), facing, Ease::Soft, (out * (0.06 + 0.10 * far)).into());
            let b = s.rides(rig, plug, b + 0.10, 0.08, Spot::At(at), facing, Ease::Hit, [0.0; 3]);
            s.sound(b, "arm.mill.plug", Spot::At(at), 0.8, 1.0);
            let mut h = d.h[wt];
            h.t = a;
            s.to(&mut h, hold, (b - a).max(0.1), Ease::Line);
            d.h[wt] = h;
            d.speaks(&mut s, wt, rt, b + 0.10, 0.60, 0.8);
            d.he(&mut s, b + 0.7, 1.1, towards(Some(wt), Some(rt)), 0.9, Ease::Soft);
            let u = d.types(&mut s, b + 0.30, 8, 0.6);
            d.feeds(&mut s, u + 0.08);
            // (and home with it: whoever it was is on the way)
            let c = b + 1.55;
            d.reaches(&mut s, wt, c, 0.5, hold, into, Ease::Snap);
            let h = d.h[wt];
            s.open(&h, 0.02, 0.10, Ease::Snap);
            s.rides(rig, plug, c + 0.10, 0.10, Spot::At(at + out * 0.09), facing, Ease::Snap, [0.0; 3]);
            s.sound(c + 0.12, "arm.mill.unplug", Spot::At(at), 0.5, 1.1);
            let e = s.rides(rig, plug, c + 0.24, 0.45 + 0.4 * far, Spot::At(home + out * 0.09), facing, Ease::Soft, (out * 0.06).into());
            let e = s.rides(rig, plug, e, 0.08, Spot::At(home), facing, Ease::Hit, [0.0; 3]);
            s.sound(e, "arm.mill.plug", Spot::At(home), 0.5, 0.9);
            let mut h = d.h[wt];
            h.t = c + 0.10;
            s.to(&mut h, hold, e - c - 0.10, Ease::Line);
            d.h[wt] = h;
            s.deed(b, Deed::Serve(4));
            s.say(b + 0.6, Voice::Head, "send");
            s.end(e + 0.9);
        }
        5 => {
            // ---- a knife goes over, and it spits
            let n = ((j.kind as usize).max(1) - 1).min(7);
            let on = j.much > 0.5;
            let b = rig.bone(&format!("main{n}"));
            let t = next(j, 0.9, 1.0, 0.0);
            let (y, z) = knife(n);
            let clip = Spot::at([MAINS[0] + 0.07, y + 0.30, z]);
            s.over_from(b, 0.0, 0.03);
            s.set(b, Dof::RZ, if on { OUT } else { 0.0 });
            // (it leans before it goes, as if it thought about it)
            s.go(b, Dof::RZ, t - 0.55, 0.30, if on { OUT + 5.0 } else { -4.0 }, Ease::Soft);
            s.go(b, Dof::RZ, t - 0.09, 0.09, if on { 0.0 } else { OUT - 6.0 }, Ease::Hit);
            if !on { s.go(b, Dof::RZ, t, 0.3, OUT, Ease::Out); }
            s.fx(t - if on { 0.02 } else { 0.08 }, 0.28, Fx::Arc, clip, [1.0, 0.1, 0.0], 0.8);
            s.fx(t, 0.5, Fx::Sparks, clip, [0.8, 0.3, 0.3], 0.55);
            s.sound(t, if on { "arm.mill.breaker_on" } else { "arm.mill.breaker_off" }, clip, 1.0, 0.95 + 0.02 * n as f32);
            s.sound(t + 0.02, "arm.mill.arc", clip, 0.6, 1.0);
            s.cue(t, What::Jolt(0.10));
            for (i, k) in [0.25f32, 0.9, 0.5, 1.0].into_iter().enumerate() { for q in ["glow0", "glow1", "glow.her", "glow.him", "glow.beat"] { let l = lamp_on(rig, q); s.lamp(l, t + 0.07 * i as f32, 0.05, k); } }
            d.he(&mut s, t - 0.1, 0.8, (-2.2, V(-0.55, -3.05, -0.80), V(MAINS[0] + 2.2, y + 0.2 - RAIL[1], z - RAIL[2])), 0.9, Ease::Soft);
            let u = d.types(&mut s, t + 0.7, 7, 0.65);
            d.feeds(&mut s, u + 0.08);
            s.deed(t, Deed::Serve(5));
            s.say(t + 0.9, Voice::Head, if on { "on" } else { "off" });
            s.end(t + 2.6);
        }
        6 => {
            // ---- the wheel goes round, and everything in the house with it
            let (from, to) = (j.many as f32 / 1000.0, j.much.clamp(0.0, 1.0));
            let from = from.min(1.0);
            let (wheel, pace, train) = (rig.bone("wheel"), rig.bone("pace"), rig.bone("train"));
            let t = next(j, 0.7, 1.0, 0.0);
            let turns = (to - from) * TURNS;
            let notches = ((turns.abs() / 36.0).round() as usize).clamp(1, 30);
            let long = (0.16 * notches as f32).clamp(0.5, 3.4);
            for b in [wheel, pace] { s.over_from(b, 0.0, 0.03); }
            s.set(wheel, Dof::RX, from * TURNS);
            s.set(pace, Dof::RX, needle(from));
            for i in 0..notches {
                let a = (i + 1) as f32 / notches as f32;
                let q = t + long * i as f32 / notches as f32;
                s.go(wheel, Dof::RX, q, long / notches as f32 * 0.8, from * TURNS + turns * a, Ease::Snap);
                s.sound(q + 0.02, "arm.mill.pawl", Spot::at([WHEEL[0] + 0.3, WHEEL[1], 0.0]), 0.75, 0.80 + 0.012 * i as f32 * (to - from).signum());
            }
            s.go(pace, Dof::RX, t + 0.15, long, needle(to) + 5.0 * (to - from).signum(), Ease::Soft);
            s.go(pace, Dof::RX, t + 0.15 + long, 0.5, needle(to), Ease::Out);
            s.go(train, Dof::RX, t, long, turns * 0.6, Ease::Line);
            s.hum(t, long, "arm.on.mill.winder", Spot::at(WHEEL), 0.6, 0.8);
            let e = next(j, t + long + 0.1, 1.0, 0.0);
            s.sound(e, "arm.mill.hook_home", Spot::at(WHEEL), 0.95, 0.75);
            s.cue(e, What::Jolt(0.08));
            d.he(&mut s, t + 0.3, 0.9, (2.1, V(0.30, -3.10, -0.90), V(WHEEL[0] - 2.1, 1.6 - RAIL[1], -RAIL[2])), 0.9, Ease::Soft);
            d.he(&mut s, e + 1.4, 1.0, (2.1, V(0.10, -3.05, -1.00), stands - V(2.1, RAIL[1], RAIL[2])), 0.9, Ease::Soft);
            let u = d.types(&mut s, e + 0.5, 9, 0.65);
            d.feeds(&mut s, u + 0.08);
            s.deed(e, Deed::Serve(6));
            s.say(e + 0.8, Voice::Head, if to > from { "slower" } else { "faster" });
            s.end(e + 2.8);
        }
        7 => {
            // ---- seven levers, one in every bar, from the street to the fires; or from the fires to the street, and there is light
            let on = j.much > 0.5;
            let t = next(j, 0.8, 2.0, 0.0);
            for i in 0..7usize {
                let k = if on { 6 - i } else { i };
                let (b, q) = (rig.bone(&format!("bay{k}")), rig.bone(&format!("bulb{k}")));
                let at = t + secs(2.0 * i as f32);
                for x in [b, q] { s.over_from(x, 0.0, 0.03); }
                s.set(b, Dof::RZ, if on { -62.0 } else { 0.0 });
                s.go(b, Dof::RZ, at - 0.06, 0.06, if on { 0.0 } else { -62.0 }, Ease::Hit);
                s.set(q, Dof::Size, if on { -0.45 } else { 0.0 });
                s.go(q, Dof::Size, at, 0.05, if on { 0.0 } else { -0.45 }, Ease::Snap);
                let p = Spot::on(b, [0.05, 0.04, 0.0]);
                s.sound(at, if on { "arm.mill.switch" } else { "arm.mill.relay" }, p, 0.8, 0.9);
                s.sound(at + 0.05, if on { "arm.mill.start" } else { "arm.mill.stop" }, Spot::at([0.0, 5.0, -10.0 + 3.0 * i as f32]), 0.35, 0.8);
                if !on { s.fx(at, 0.15, Fx::Sparks, p, [1.0, 0.2, 0.0], 0.12); }
            }
            // (and with the last of them the lamps in here, but for one)
            let e = t + secs(12.0);
            for q in ["glow0", "glow1", "glow.beat", "glow.case0", "glow.case1", "glow.case2"] { let l = lamp_on(rig, q); if on { s.lamp(l, 0.0, 0.01, 0.12); } s.lamp(l, e + 0.1, 0.25, if on { 1.0 } else { 0.12 }); }
            d.he(&mut s, t + 1.5, 1.4, towards(None, Some(2)), 0.9, Ease::Soft);
            d.he(&mut s, e + 1.6, 1.2, you, 0.8, Ease::Soft);
            let u = d.types(&mut s, t + 1.2, 6, 0.55);
            d.feeds(&mut s, u + 0.1);
            s.say(t + secs(3.0), Voice::Head, if on { "light" } else { "dark" });
            s.deed(t, Deed::Serve(7));
            s.end(e + 3.0);
        }
        8 => {
            // ---- the lid goes up, and somebody's hand comes down. She stops in the middle of a word
            let t = next(j, 1.0, 1.0, 0.0);
            let (lid, red) = (rig.bone("lid.red"), rig.bone("red"));
            s.go(lid, Dof::RZ, t - 0.75, 0.35, 105.0, Ease::Snap);
            s.sound(t - 0.45, "arm.mill.glass", Spot::On(lid, Vec3::ZERO), 0.5, 1.2);
            s.go(red, Dof::Y, t - 0.05, 0.05, -0.048, Ease::Hit);
            s.go(red, Dof::Y, t + 2.6, 0.5, 0.0, Ease::Oil);
            s.go(lid, Dof::RZ, t + 3.4, 0.5, 0.0, Ease::Hit);
            s.sound(t, "arm.mill.stop", Spot::On(red, Vec3::ZERO), 1.0, 0.8);
            s.sound(t + 0.03, "arm.mill.breaker_off", Spot::at(MAINS), 0.9, 0.7);
            s.cue(t, What::Jolt(0.22));
            s.cue(t, What::Dread(0.6));
            // (she writes until that moment; and what was in the air stays there)
            let mut u = 0.10;
            while u < t - 0.16 { u = d.types(&mut s, u, 1, 0.7); }
            for (g, far) in [(2usize, -44.0f32), (9, -61.0), (12, -30.0)] {
                let b = rig.bone(&format!("bars{g}"));
                s.go(b, Dof::RX, t - 0.03, 0.05, far, Ease::Hit);
                for k in 0..4 { s.go(b, Dof::RX, t + 0.05 + 0.11 * k as f32, 0.11, far + [3.0, -2.0, 1.0, 0.0][k], Ease::Soft); }
                s.go(b, Dof::RX, t + 3.0 + 0.1 * g as f32, 0.7, LEANS, Ease::Oil);
            }
            for g in 0..11 {
                let q = rig.bone(&format!("disc{g}"));
                let b = |t: f32| round(first(j) + t / crate::score::BEAT);
                s.over_from(q, 0.0, 0.03);
                s.set(q, Dof::RZ, b(0.0));
                s.go(q, Dof::RZ, 0.0, t, b(t), Ease::Line);
                s.go(q, Dof::RZ, t, 0.7 + 0.05 * g as f32, HELD, Ease::Out);
            }
            for (i, l) in ["lung0", "lung1"].into_iter().enumerate() { let b = rig.bone(l); s.go(b, Dof::Long, t, 1.4 + 0.3 * i as f32, -0.45, Ease::Oil); }
            // (there is nothing to be seen on the tube; its lids come half down)
            for b in lids { s.mine(b); }
            for (i, b) in lids.into_iter().enumerate() { s.set(b, Dof::RX, if i == 0 { LIDS } else { -LIDS }); }
            shuts(&mut s, t + 0.25, 0.9, LIDS * 0.34, Ease::Oil);
            shuts(&mut s, t + 3.2, 1.0, LIDS, Ease::Soft);
            for q in ["glow0", "glow1"] { let l = lamp_on(rig, q); s.lamp(l, t, 0.08, 0.10); s.lamp(l, t + 3.0, 0.8, 1.0); }
            s.sound(t + 0.9, "arm.mill.still", Spot::at(EYE), 0.8, 1.0);
            d.he(&mut s, t + 1.6, 1.4, you, 0.9, Ease::Soft);
            s.say(t + 1.9, Voice::Head, "stop");
            s.deed(t, Deed::Serve(8));
            s.end(t + 4.6);
        }
        9 => {
            // ---- the end of a shift: she reads out how many, and the paper runs; then it is cut off, and falls
            let mut t = 0.4;
            for i in 0..4 { let n = 6 + s.dice.below(6); t = d.types(&mut s, t, n, 0.7); t = d.feeds(&mut s, t + 0.04); if i == 0 { s.say(t, Voice::Second, "count"); } t += 0.25; }
            let run = t;
            for i in 0..6 { d.feeds(&mut s, run + 0.10 * i as f32); }
            s.hum(run, 0.8, "arm.on.mill.paper", Spot::at(STRIKES), 0.6, 1.2);
            let c = next(j, run + 1.2, 1.0, 0.0);
            let (blade, torn) = (rig.bone("blade"), rig.bone("torn"));
            s.go(blade, Dof::Y, c - 0.45, 0.30, 0.045, Ease::Soft);
            s.go(blade, Dof::Y, c - 0.05, 0.05, -0.050, Ease::Hit);
            s.go(blade, Dof::Y, c + 0.35, 0.5, 0.0, Ease::Oil);
            s.sound(c, "arm.mill.blade", Spot::On(blade, Vec3::ZERO), 0.95, 1.0);
            s.over_from(torn, 0.0, 0.02);
            s.set(torn, Dof::Size, -1.0);
            s.go(torn, Dof::Size, c - 0.03, 0.02, 0.0, Ease::Line);
            s.go(torn, Dof::RX, c + 0.02, 0.35, 34.0, Ease::In);
            s.go(torn, Dof::Y, c + 0.10, 0.55, -0.40, Ease::Drop);
            s.go(torn, Dof::Size, c + 1.6, 0.25, -1.0, Ease::Soft);
            s.sound(c + 0.12, "arm.mill.strip", Spot::On(torn, Vec3::ZERO), 0.6, 1.0);
            d.he(&mut s, 1.4, 1.2, hangs_at(0), 1.0, Ease::Soft);
            d.notes(&mut s, c - 0.6, 1.4);
            d.he(&mut s, c + 1.8, 1.2, you, 0.8, Ease::Soft);
            s.say(c + 0.8, Voice::Head, "count");
            s.deed(c, Deed::Serve(9));
            s.end(c + 3.2);
        }
        10 => {
            // ---- ribs shut over the keys, from the outside inwards; and he comes down and says why
            let t = next(j, 0.6, 1.0, 0.0);
            for wall in 0..2 { for i in 0..RIBS {
                let b = rig.bone(&format!("rib{wall}{i}"));
                let at = t + 0.055 * (RIBS - 1 - i) as f32 + 0.02 * wall as f32;
                s.go(b, Dof::RX, at - 0.42, 0.42, SHUT, Ease::In);
                s.sound(at, "arm.mill.ribs", Spot::on(b, [0.0, -0.3, -0.1]), 0.5, 0.9 + 0.04 * i as f32);
                s.go(b, Dof::RX, t + 3.4 + 0.07 * i as f32, 0.9, 0.0, Ease::Oil);
            } }
            // (her hands are off them just in time)
            for w in 0..2 { let (at, _) = rests(w); d.reaches(&mut s, w, t - 0.10, 0.30, Spot::At(at + V(side(w) * -0.18, 0.34, -0.02)), Way::Dir(V(0.0, -0.7, 0.7)), Ease::Snap); let h = d.h[w]; s.open(&h, 0.9, 0.12, Ease::Snap); d.home(&mut s, w, t + 4.2, 0.7); }
            s.sound(t + 0.02, "arm.mill.gate", Spot::at([0.0, 1.1, 2.6]), 0.7, 1.1);
            s.cue(t, What::Dread(0.5));
            d.he(&mut s, t + 0.9, 0.9, you, 0.8, Ease::Snap);
            s.say(t + 1.0, Voice::Head, "no");
            s.deed(t, Deed::Serve(10));
            s.end(t + 5.2);
        }
        _ => {
            // ---- an arm comes down from under the roof that one had not seen; it draws a stop, or puts a finger on a shoe. She writes it down like everything else
            let r = r.unwrap_or_else(|| s.dice.below(8));
            let b = rig.bone(&format!("stop{w}{r}"));
            let grip = Spot::on(b, [0.0, 0.0, -0.055]);
            d.he(&mut s, 0.9, 0.9, (side(w) * 1.05, V(side(w) * -0.12, -3.12, 0.10), V(side(w) * -0.32, 1.9 - RAIL[1], 1.1)), 0.9, Ease::Soft);
            let mut h = d.his;
            h.t = 0.35;
            s.point(&h, Way::Dir(V(side(w) * -0.2, -0.75, 0.62)), 1.2);
            s.over(&mut h, grip.off([0.0, 0.10, -0.22]), 1.25, Ease::Stalk, [side(w) * 0.10, 0.0, -0.30]);
            s.point(&h, Way::Dir(V(side(w) * -0.15, -0.35, 1.0)), 0.4);
            s.wait(&mut h, 0.35);
            s.to(&mut h, grip, 0.35, Ease::Soft);
            s.open(&h, 0.0, 0.12, Ease::Snap);
            let t = next(j, h.t + 0.25, 1.0, 0.0);
            s.mine(b);
            s.go(b, Dof::Z, t - 0.07, 0.07, -0.056, Ease::Snap);
            s.sound(t, "arm.mill.button", grip, 0.7, 0.8);
            h.t = t - 0.07;
            s.to(&mut h, grip, 0.12, Ease::Line);
            d.speaks(&mut s, w, r, t + 0.10, 1.0, 1.0);
            s.open(&h, 0.8, 0.2, Ease::Out);
            s.wait(&mut h, 0.4);
            s.over(&mut h, grip.off([0.0, 0.25, -0.35]), 0.5, Ease::Soft, [0.0; 3]);
            s.home(&mut h, 1.4);
            d.his = h;
            s.go(b, Dof::Z, t + 1.6, 0.14, 0.0, Ease::Hit);
            let u = d.types(&mut s, t + 0.5, 7, 0.6);
            d.feeds(&mut s, u + 0.08);
            d.he(&mut s, t + 2.0, 1.2, towards(wall, Some(r)), 0.9, Ease::Soft);
            d.notes(&mut s, t + 2.2, 0.8);
            s.deed(t, Deed::Serve(11));
            s.say(t + 0.7, Voice::Head, "his");
            s.end(t + 3.6);
        }
    }
    for w in 0..2 { let t = d.h[w].t + 0.10; d.home(&mut s, w, t, 0.6); }
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan_great::{FLOORS, LEFT, RIGHT};
    use crate::rig::Frame;

    fn moment(rig: &Rig, spec: &Spec, s: Option<&Score>, t: f32, n: &Now) -> Frame {
        let mut p = rig.still();
        (p.now, p.rate) = (n.clock, 1.0);
        habit(rig, spec, &mut p, n);
        if let Some(s) = s { s.pose(&mut p, t); }
        rig.solve(&p, &[])
    }
    fn there(eyes: Option<Vec3>, clock: f32) -> Now {
        Now { clock, run: clock, rate: 1.0, awake: 1.0, seed: 3, eyes, clocks: Clocks { near: if eyes.is_some() { 6.0 } else { -999.0 }, ..Default::default() }, ..Default::default() }
    }

    /// Whatever it has been told about the house it knows, to the last hook.
    #[test]
    fn what_it_is_told_it_knows() {
        for k in 0..40u64 {
            let q = mix(k ^ 0xC0);
            let t = Told { knows: true, mains: q as u8, held: (q >> 8) as u16 & 0x7FF, brake: q >> 30 & 1 == 1, still: (q >> 32) as u8, great: mix(q) & 0xFFFF_FFFF_FFFF, small: mix(q ^ 1) & 0xF_FFFF_FFFF };
            assert_eq!(Told::of(t.packed()), t);
        }
        // (and as long as nobody has said anything it is not dark in there)
        let t = told(&Now::default());
        assert!(!t.knows && t.mains == u8::MAX && t.held == 0);
    }
    /// Every box of both walls has one hole on its own board, and no two of them the same.
    #[test]
    fn every_box_has_a_hole_of_its_own() {
        assert_eq!(STOREYS, FLOORS);
        let mut seen: Vec<(u8, Vec3)> = vec![];
        for (w, wall) in [LEFT, RIGHT].into_iter().enumerate() { for (f, row) in wall { for (c, id) in row.iter().enumerate().filter(|r| !r.1.is_empty()) {
            let n = hole(w, FLOORS.iter().position(|x| x == f).expect("a storey"), c);
            let at = at_hole(n).0;
            assert!(n < STOREY && at.x * side(w) > 0.0, "{id} is on the wrong board");
            assert!(seen.iter().all(|s| s.0 != n && s.1.distance(at) > 0.03), "{id} has no hole of its own");
            // (and it is on the board: within the edge of it)
            let p = pane(BOARDS + w);
            let q = p.at.inverse().transform_point3(at);
            assert!(q.x.abs() < p.half[0] + 0.02 && q.y.abs() < p.half[1] + 0.02, "{id} lies beside the board, at {q}");
            seen.push((n, at));
        } } }
        assert!(seen.len() > 90, "only {}", seen.len());
    }
    /// Whoever hangs over it is upright and has a face, whatever he looks at, whatever is asked, and wherever somebody stands; and his neck is long enough for it.
    #[test]
    fn he_is_never_the_wrong_way_up() {
        for house in [0u8, 1] {
            let spec = Spec { house, ..Default::default() };
            let rig = MAKE.bones(&spec);
            let s = rig.sockets.iter().find(|s| s.name == "neck.0").expect("he hangs there");
            let well = |f: &Frame, what: &str| {
                let up = f.bones[s.bone as usize].transform_vector3(Vec3::Y).normalize();
                assert!(up.y > 0.5, "{what}: he hangs {:.0} degrees from upright", up.y.clamp(-1.0, 1.0).acos().to_degrees());
                let short = f.short[rig.arm("neck")];
                assert!(short < 0.05, "{what}: his neck is {short:.2} too short");
            };
            for k in 0..50 { well(&moment(&rig, &spec, None, 0.0, &there(None, k as f32 * 3.1)), &format!("by himself at {:.1}", k as f32 * 3.1)); }
            for x in [-4.4f32, -2.0, 0.0, 2.0, 4.4] { for z in [-4.6f32, -2.0, 0.0, 1.4] {
                let eyes = V(x, 1.62, z);
                well(&moment(&rig, &spec, None, 0.0, &there(Some(eyes), 40.0)), &format!("beside somebody at {x}, {z}"));
                for (o, c) in MAKE.options.iter().enumerate() {
                    let j = Job { option: o as u8, seed: 7 + o as u64, place: 60, kind: 2, many: 17, much: 0.8, at: eyes, ..Default::default() };
                    let sc = score(&rig, &spec, &j);
                    for i in 0..(sc.long / 0.45) as usize { let t = i as f32 * 0.45; well(&moment(&rig, &spec, Some(&sc), t, &there(Some(eyes), 40.0 + t)), &format!("{} at {t:.1}, somebody at {x}, {z}", c.id)); }
                }
            } }
        }
    }
    /// What is heavy up there falls on the beat of the house, whenever it was asked for; and it is done in the same moment in which one sees it.
    #[test]
    fn what_is_heavy_falls_on_the_beat() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        for id in ["hold", "go", "main", "wheel", "stop", "no"] { for beat in [0u32, 5, 90] {
            let o = MAKE.option(id).expect("it can be asked");
            let j = Job { option: o, seed: beat as u64 + 3, place: 60, kind: 6, much: 0.9, beat, at: V(0.2, 1.6, 1.3), ..Default::default() };
            let s = score(&rig, &spec, &j);
            let t = s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Serve(k)) if k == o)).unwrap_or_else(|| panic!("{id} is never done")).t;
            let n = first(&j) + t / crate::score::BEAT;
            assert!((n - n.round()).abs() < 0.04, "{id}: with beat {n:.2}");
        } }
    }
    /// Four of the same sort, one after the other, are four different ones.
    #[test]
    fn no_two_are_quite_alike() {
        let spec = Spec::default();
        let rig = MAKE.bones(&spec);
        for (o, c) in MAKE.options.iter().enumerate() {
            let of = |seed: u64| score(&rig, &spec, &Job { option: o as u8, seed, place: 60, kind: 2, many: 90, much: 0.7, at: V(0.2, 1.6, 1.3), ..Default::default() }).cues.iter().map(|q| (q.t * 1000.0) as i32).collect::<Vec<_>>();
            let v: Vec<Vec<i32>> = (0..4).map(of).collect();
            for a in 0..4 { for b in 0..a { assert_ne!(v[a], v[b], "{}: {a} and {b}", c.id); } }
        }
    }
}
