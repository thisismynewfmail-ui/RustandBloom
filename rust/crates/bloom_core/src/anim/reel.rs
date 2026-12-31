//! What a body does about having been struck, all by itself, before anybody in it has thought about it.
//!
//! It goes by where the blow landed and by what it was made of. Current makes an arm go rigid and then hang;
//! through the trunk it makes a bow of the whole back. A bullet jerks whatever it hits and is gone; a club takes
//! the body along with it. A lash makes the back arch away and a hand fly to the place. Whoever is on fire beats
//! at it with both hands. All of it is laid over whatever they were doing, weapon and all.
//!
//! There are three things to it. The push of the blow is worked out from where it landed and which way it was going
//! (`PUSH` has how hard each kind of harm shoves, and how fast whoever got it comes back). What the body makes of it
//! is written down in `ROWS`: for each harm and each place a list of orders to the trunk, the arms, the legs and the
//! eyes, each with the moment it is given. And what goes on for longer than a blow (a dead arm, flames, cold, ringing
//! ears, a barrel in one's face) has standing orders (`standing`), which hold when the blow has nothing more to say.
//!
//! Whoever runs on current takes current worse than anybody (`IRON`): what goes in at an elbow has all of them, and those
//! who were made most finely it has the longest. For the rest of it a good half of them have never been told that one holds
//! the place. They look at it, and see whether it still works.
//!
//! `Animator::reeling` reads the orders once a picture. The trunk and the legs are bent by them while the rest of the
//! pose is being worked out, so that feet stay where they are planted; the arms come last of all (`reel_arms`), because a
//! hand has to find a place on a body that has already got to where it is going.

use super::gait::Way;
use super::ik::{clamp_rot, limb};
use super::*;
use crate::body::shape::Shape;
use crate::droid::Class;
use crate::life::med::Part;
use bloom_arms::Harm;
use glam::Mat3;

/// Has somebody said that they cannot do with things that flash? Then what goes on and off in an android's head does so slowly.
pub static CALM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The latest blow, as the body has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reel {
    pub part: Part,
    pub how: Harm,
    /// 0 a tap .. 1.4 no getting up from
    pub force: f32,
    /// seconds since
    pub t: f32,
    /// the way it was going, world
    pub dir: Vec3,
    /// which one it is, to tell it from the last
    pub n: u32,
    /// where on the part, as in `Wound`: round it from the middle of its front by way of their own right, and down it
    pub at: [f32; 2],
}

/// What passes off by itself, or goes on until it does (`life/med.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Woe {
    /// left arm, right arm, left leg, right leg: 1 hanging there
    pub limp: [f32; 4],
    pub alight: f32,
    pub chill: f32,
    pub acid: f32,
    pub ring: f32,
    /// dread of what is being pointed at them, or of what was
    pub cringe: f32,
    // ---- and of somebody who was put together (`life/spark`)
    /// current has hold of it, and is not letting go: how hard, 0..1
    pub fit: f32,
    /// torn ends that spit, by the socket they hang out of, in the order of `droid::Seat::ALL`
    pub torn: [f32; 6],
    /// something burns on in there
    pub smoke: f32,
}
impl Woe {
    pub fn of(b: &crate::life::med::Body) -> Woe {
        let w = b.wires.as_deref();
        Woe { limp: b.limp, alight: b.alight, chill: b.chill, acid: b.acid, ring: b.ring, cringe: 0.0, fit: w.map_or(0.0, |w| if w.fit > 0.0 { w.grip.max(0.35) } else { 0.0 }), torn: w.map_or([0.0; 6], |w| w.torn), smoke: w.map_or(0.0, |w| w.smoulder) }
    }
    fn any(&self) -> bool {
        self.fit > 0.0 || self.limp.iter().any(|l| *l > 0.02) || self.alight > 0.02 || self.chill > 0.02 || self.acid > 0.02 || self.ring > 0.02 || self.cringe > 0.02
    }
}

// ------------------------------------------------------------------------------------------ how it is written down

/// How the trunk is held at one moment, in texels of the design body and degrees. Sideways is toward the side that was
/// struck, whichever that was.
#[derive(Clone, Copy, Debug)]
struct Bear {
    /// the hips: down, sideways, ahead
    hips: [f32; 3],
    /// hips, back and head: bent forward, the struck side turned back, the struck side down
    tip: [f32; 3],
    back: [f32; 3],
    head: [f32; 3],
    /// the shoulders: the struck one up, the other one up, both forward
    shrug: [f32; 3],
    toes: f32,
}
const fn bear(hips: [f32; 3], tip: [f32; 3], back: [f32; 3], head: [f32; 3], shrug: [f32; 3], toes: f32) -> Bear {
    Bear { hips, tip, back, head, shrug, toes }
}

/// Every string pulled at once: on the toes, the back a bow, the head thrown back.
const BOWED: Bear = bear([-0.4, 0.0, 3.4], [-9.0, 0.0, 0.0], [-34.0, 0.0, 3.0], [-10.0, 7.0, 9.0], [17.0, 17.0, -4.0], 1.2);
/// and all of them cut
const CUT: Bear = bear([6.5, 0.6, -0.6], [12.0, 0.0, 4.0], [36.0, 5.0, 8.0], [36.0, 8.0, 14.0], [-8.0, -8.0, 7.0], 0.0);
/// dragged along by an arm that is not one's own any more
const SNATCHED: Bear = bear([0.5, -1.8, 0.0], [0.0, -4.0, -6.0], [-3.0, -10.0, -11.0], [2.0, 30.0, 24.0], [20.0, 2.0, 0.0], 0.2);
/// a dead arm brought round to where it can be looked at
const NUMBED: Bear = bear([1.0, -0.9, 0.0], [2.0, -9.0, 3.0], [8.0, -20.0, 10.0], [2.0, 8.0, 12.0], [-8.0, 6.0, 5.0], 0.0);
const KICKED: Bear = bear([-0.2, -2.8, 0.8], [-10.0, -6.0, -7.0], [-12.0, 6.0, 9.0], [-8.0, 8.0, 5.0], [14.0, 14.0, 0.0], 0.0);
/// the shoulder thrown back, and the body turned by it
const THROWN: Bear = bear([1.0, -0.8, -1.4], [-4.0, 16.0, 0.0], [-7.0, 40.0, 3.0], [6.0, -26.0, 4.0], [10.0, 2.0, 0.0], 0.0);
const CLUTCHING: Bear = bear([2.8, 0.5, -1.4], [9.0, 5.0, 3.0], [21.0, 8.0, 12.0], [0.0, 4.0, 10.0], [11.0, 8.0, 9.0], 0.0);
/// folded over it, no breath
const DOUBLED: Bear = bear([4.0, 0.0, -4.2], [30.0, 0.0, 0.0], [42.0, 0.0, 4.0], [-30.0, 0.0, 6.0], [14.0, 14.0, 10.0], 0.0);
const WINDED: Bear = bear([5.2, 0.0, -3.4], [26.0, 0.0, 2.0], [34.0, 0.0, 6.0], [-14.0, 6.0, 8.0], [10.0, 10.0, 10.0], 0.0);
/// bent sideways round it
const RIBS: Bear = bear([1.8, -4.4, 0.0], [2.0, 0.0, 16.0], [8.0, 8.0, 40.0], [0.0, 6.0, 22.0], [14.0, -6.0, 2.0], 0.0);
const HIP_BACK: Bear = bear([2.4, -1.4, -2.2], [12.0, 28.0, 8.0], [14.0, -14.0, 8.0], [4.0, -14.0, 2.0], [6.0, 2.0, 0.0], 0.0);
/// away from what came from behind: the shoulder blades together
const ARCHED: Bear = bear([-0.3, 0.0, 3.6], [-9.0, 0.0, 0.0], [-32.0, 0.0, 0.0], [-28.0, 0.0, 4.0], [13.0, 13.0, -20.0], 1.0);
const SMARTING: Bear = bear([0.8, -0.8, 2.0], [-3.0, 14.0, 2.0], [-10.0, 18.0, 13.0], [2.0, 32.0, 8.0], [12.0, 6.0, -10.0], 0.2);
const STIFF_BACK: Bear = bear([1.0, 0.0, 1.8], [8.0, 4.0, 0.0], [-13.0, 5.0, 7.0], [8.0, 16.0, 4.0], [8.0, 8.0, -8.0], 0.0);
/// the face turned away and an arm up
const WARDED: Bear = bear([1.8, -1.0, -3.2], [-3.0, 14.0, 0.0], [4.0, 26.0, 6.0], [10.0, 34.0, 12.0], [18.0, 14.0, 8.0], 0.0);
/// drawn back from an edge
const RECOIL: Bear = bear([1.8, -1.0, -2.8], [-10.0, 12.0, 0.0], [-13.0, 24.0, 5.0], [-2.0, -20.0, 6.0], [18.0, 15.0, -4.0], 0.1);
/// the middle of them gone from where it was, and the rest still there
const HOLLOW: Bear = bear([2.8, -0.6, -5.6], [22.0, 8.0, 0.0], [12.0, 14.0, 6.0], [-20.0, -12.0, 6.0], [20.0, 18.0, 10.0], 0.0);
const OVER_ARM: Bear = bear([2.2, 0.0, -1.2], [10.0, -8.0, 4.0], [20.0, -16.0, 14.0], [-2.0, 10.0, 12.0], [12.0, 4.0, 14.0], 0.0);
const DROPPED: Bear = bear([1.2, -1.6, 0.0], [2.0, 4.0, 6.0], [8.0, 12.0, 18.0], [6.0, 14.0, 10.0], [-12.0, 6.0, 0.0], 0.0);
const SNAPPED: Bear = bear([1.6, -1.4, -0.6], [-2.0, -4.0, -4.0], [4.0, -14.0, -10.0], [8.0, -40.0, -18.0], [2.0, 8.0, 0.0], 0.0);
const DAZED: Bear = bear([2.8, 0.6, 0.0], [3.0, 0.0, 3.0], [13.0, 4.0, 8.0], [20.0, -10.0, 16.0], [-3.0, -3.0, 5.0], 0.0);
const HOLDING_HEAD: Bear = bear([2.6, 0.0, -1.0], [10.0, 0.0, 0.0], [26.0, 0.0, 6.0], [24.0, 4.0, 10.0], [14.0, 12.0, 10.0], 0.0);
const LEG_OUT: Bear = bear([5.0, 1.8, 0.0], [8.0, 10.0, 14.0], [14.0, -6.0, -14.0], [6.0, 4.0, -8.0], [8.0, 10.0, 0.0], 0.0);
const LAME: Bear = bear([2.8, -2.2, -1.8], [18.0, 2.0, 5.0], [28.0, -4.0, 12.0], [-14.0, 6.0, 6.0], [6.0, 8.0, 8.0], 0.0);
const ON_ONE_LEG: Bear = bear([1.4, -3.0, 0.4], [6.0, 0.0, -8.0], [30.0, -4.0, 8.0], [6.0, 6.0, 4.0], [8.0, 8.0, 10.0], 0.0);
const GASPED: Bear = bear([-0.6, 0.0, -1.2], [2.0, 0.0, 0.0], [-10.0, 0.0, 0.0], [-10.0, 0.0, 0.0], [24.0, 24.0, 4.0], 0.9);
const HUDDLED: Bear = bear([0.8, 0.0, 0.0], [4.0, 0.0, 0.0], [17.0, 0.0, 0.0], [6.0, 0.0, 4.0], [24.0, 24.0, 18.0], 0.0);
/// under something that cannot be got out from under
const COWED: Bear = bear([4.4, 0.0, -2.6], [20.0, 0.0, 0.0], [32.0, 0.0, 0.0], [2.0, 0.0, 6.0], [20.0, 20.0, 10.0], 0.0);
/// the hips first and the rest of them after
const FLUNG: Bear = bear([1.0, 0.0, -4.0], [20.0, 0.0, 0.0], [26.0, 0.0, 0.0], [18.0, 0.0, 0.0], [10.0, 10.0, 12.0], 0.0);
const SLACK: Bear = bear([3.0, 0.8, 0.0], [3.0, 0.0, 7.0], [14.0, 6.0, 13.0], [20.0, 8.0, 22.0], [-10.0, -10.0, 6.0], 0.0);
/// drawn in from it, and not touching it
const HOLLOWED: Bear = bear([1.8, -1.4, -3.6], [16.0, 6.0, 0.0], [24.0, 10.0, 16.0], [18.0, 6.0, 6.0], [18.0, 16.0, 6.0], 0.0);
const THROTTLED: Bear = bear([2.8, 0.0, 0.0], [6.0, 0.0, 2.0], [16.0, 0.0, 6.0], [10.0, 8.0, 14.0], [22.0, 16.0, 8.0], 0.0);
const WRITHING: Bear = bear([2.4, 1.0, -1.6], [10.0, -8.0, 6.0], [24.0, -14.0, 14.0], [12.0, 14.0, 10.0], [16.0, 8.0, 10.0], 0.0);
/// half turned away from it, the chin down between the shoulders
const CRINGING: Bear = bear([2.2, -0.8, -2.8], [2.0, 20.0, 0.0], [16.0, 28.0, 8.0], [14.0, -30.0, -8.0], [22.0, 24.0, 12.0], 0.0);
// ---- and what only a body does that has motors in it
/// every joint there is, as far as it goes, and all of them at once
const LOCKED: Bear = bear([-0.9, 0.0, 0.6], [-3.0, 0.0, 0.0], [-8.0, 0.0, 0.0], [-11.0, 0.0, 0.0], [9.0, 9.0, -7.0], 0.9);
/// wound up one way from the hips, and the head the other; and back
const WRUNG: Bear = bear([0.8, 1.8, 1.4], [-6.0, 18.0, 9.0], [-24.0, 32.0, 15.0], [-16.0, -50.0, 24.0], [20.0, 2.0, -6.0], 0.9);
const UNWRUNG: Bear = bear([1.4, -2.0, -0.6], [4.0, -20.0, -8.0], [10.0, -34.0, -17.0], [-22.0, 48.0, -20.0], [3.0, 19.0, 4.0], 0.6);
const JACKKNIFED: Bear = bear([3.4, 0.0, -4.4], [24.0, 8.0, 0.0], [46.0, -10.0, 9.0], [-34.0, 24.0, -14.0], [16.0, 16.0, 12.0], 0.3);
const SPENT: Bear = bear([5.0, 0.6, -0.4], [10.0, 0.0, 3.0], [31.0, 4.0, 7.0], [35.0, 6.0, 12.0], [-9.0, -9.0, 8.0], 0.0);
/// up again already, and the head has not heard of it yet
const STARTING: Bear = bear([1.3, 0.0, 0.0], [2.0, 0.0, 0.0], [8.0, 0.0, 0.0], [28.0, 0.0, 0.0], [-5.0, -5.0, 3.0], 0.0);
/// a shoulder that jumps by itself
const JUMPED: Bear = bear([0.6, -1.0, 0.2], [0.0, 5.0, 4.0], [-2.0, 15.0, 9.0], [4.0, -20.0, 13.0], [17.0, 0.0, 0.0], 0.0);
/// bent to see what has been done to it
const PEERING: Bear = bear([0.6, 0.3, 0.0], [3.0, 3.0, 0.0], [11.0, 8.0, 6.0], [15.0, 6.0, 8.0], [2.0, 0.0, 4.0], 0.0);
/// drawn out as far as every joint of it goes, and there it stays; and then the head goes round, a tooth of the wheel at a time,
/// further than it was made to
const RACKED: Bear = bear([-1.3, 0.0, 1.6], [-5.0, 0.0, 0.0], [-21.0, 0.0, 0.0], [-40.0, 0.0, 3.0], [8.0, 8.0, -15.0], 1.3);
const RACKED_A: Bear = bear([-1.3, 0.0, 1.6], [-5.0, 0.0, 0.0], [-21.0, 3.0, 0.0], [-33.0, 24.0, 7.0], [9.0, 8.0, -15.0], 1.3);
const RACKED_B: Bear = bear([-1.3, 0.2, 1.5], [-5.0, 0.0, 0.0], [-20.0, 5.0, 2.0], [-25.0, 47.0, 12.0], [11.0, 8.0, -14.0], 1.3);
const RACKED_C: Bear = bear([-1.2, 0.3, 1.4], [-5.0, 2.0, 0.0], [-19.0, 7.0, 3.0], [-16.0, 71.0, 17.0], [13.0, 7.0, -13.0], 1.25);
/// one half of it has let go, and the other has not heard
const HALVED: Bear = bear([1.4, -2.2, 0.2], [2.0, 9.0, 11.0], [4.0, 17.0, 27.0], [21.0, -14.0, 31.0], [-13.0, 19.0, 0.0], 0.7);
/// she has herself in hand: upright, shaking with it, and the chin down
const MASTERED: Bear = bear([1.0, 0.0, -0.4], [2.0, 0.0, 0.0], [7.0, 0.0, 2.0], [9.0, 0.0, 0.0], [17.0, 17.0, 6.0], 0.15);

/// What a hand does to the place where it hurts.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Touch {
    /// how far off it stays, texels
    off: f32,
    /// how far it goes to and fro along it, and how often a second
    along: f32,
    hz: f32,
    /// how far it comes away each time
    lift: f32,
    grip: f32,
}
const fn touch(off: f32, along: f32, hz: f32, lift: f32, grip: f32) -> Arm {
    Arm::On(Touch { off, along, hz, lift, grip })
}
const PRESS: Arm = touch(0.0, 0.0, 0.0, 0.0, 0.22);
const CLAMP: Arm = touch(0.0, 0.0, 0.0, 0.0, 0.60);
const RUB: Arm = touch(0.0, 1.9, 2.3, 0.0, 0.34);
const CLAW: Arm = touch(0.0, 1.8, 4.6, 0.7, 0.55);
const SLAP: Arm = touch(0.0, 0.8, 4.4, 3.6, 0.0);
/// near it, and not on it
const HOVER: Arm = touch(3.0, 0.0, 0.0, 0.0, 0.05);
const PLUCK: Arm = touch(0.2, 0.0, 1.8, 3.2, 0.78);
/// round what is sticking out of it
const SHAFT: Arm = touch(4.6, 0.0, 0.0, 0.0, 1.0);
/// a finger along the edge of the hole
const PROBE: Arm = touch(0.4, 0.9, 0.7, 1.2, 0.62);

/// What the hands do that is not about the place: somewhere to be, measured from somewhere, and a way of moving there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
    from: Whence,
    /// outward, up, ahead
    at: [f32; 3],
    /// where the palm and the fingers look: outward, up, ahead
    palm: [f32; 3],
    fingers: [f32; 3],
    elbow: [f32; 3],
    grip: f32,
    /// how far to and fro, how often a second, and how much the wrist has to do with it (degrees)
    wag: [f32; 3],
    hz: f32,
    wrist: f32,
    /// the fingers open and close as well
    flex: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Whence {
    /// its own shoulder, in lengths of the arm
    Shoulder,
    /// the other one
    Across,
    /// the middle of the chin, in thirteenths of the head
    Head,
    /// the waist at the back, texels
    Waist,
}
const OUT: [f32; 3] = [0.62, -0.80, -0.25];
const fn hold(from: Whence, at: [f32; 3], palm: [f32; 3], fingers: [f32; 3], grip: f32) -> Hold {
    Hold { from, at, palm, fingers, elbow: OUT, grip, wag: [0.0; 3], hz: 0.0, wrist: 0.0, flex: false }
}
const fn waving(h: Hold, wag: [f32; 3], hz: f32, wrist: f32) -> Hold {
    Hold { wag, hz, wrist, ..h }
}
const fn elbow(h: Hold, elbow: [f32; 3]) -> Hold {
    Hold { elbow, ..h }
}
use Whence::*;
/// fists drawn up to the chest
const DRAWN: Hold = elbow(hold(Shoulder, [-0.16, -0.14, 0.34], [-0.7, 0.0, -0.7], [-0.25, 0.95, 0.2], 1.0), [0.30, -1.0, 0.1]);
/// a hand up between oneself and it
const WARD: Hold = hold(Shoulder, [-0.12, 0.14, 0.62], [0.0, 0.1, 1.0], [-0.30, 0.95, 0.1], 0.06);
const GUARD: Hold = hold(Shoulder, [-0.30, -0.20, 0.50], [-0.2, 0.1, 0.95], [-0.25, 0.95, 0.15], 0.10);
const CLAWS: Hold = hold(Head, [9.0, 5.0, 4.0], [-1.0, 0.0, -0.2], [0.1, 1.0, 0.1], 0.45);
const TEMPLE: Hold = hold(Head, [7.1, 6.6, 1.6], [-1.0, 0.0, -0.1], [0.0, 0.85, -0.5], 0.12);
const EARS: Hold = hold(Head, [7.3, 4.6, 0.2], [-1.0, 0.0, 0.0], [0.0, 0.92, -0.4], 0.14);
const FACE_IN_HANDS: Hold = hold(Head, [2.9, 4.4, 8.4], [-0.1, 0.0, -1.0], [-0.22, 1.0, 0.0], 0.12);
const BREATH: Hold = hold(Head, [1.7, 0.2, 9.8], [-0.5, 0.0, -0.86], [-0.25, 0.95, 0.1], 0.5);
const BALANCE: Hold = hold(Shoulder, [0.76, -0.06, 0.26], [0.1, -1.0, 0.1], [1.0, 0.1, 0.25], 0.05);
const FLAIL: Hold = waving(hold(Shoulder, [0.62, 0.10, 0.34], [0.1, -1.0, 0.1], [0.9, 0.4, 0.25], 0.05), [0.10, 0.26, 0.10], 2.6, 14.0);
/// held against the belly
const CRADLE: Hold = hold(Shoulder, [-0.42, -0.62, 0.50], [-0.1, 0.35, -0.95], [-1.0, 0.10, 0.10], 0.40);
const DRAWN_IN: Hold = hold(Shoulder, [-0.18, -0.34, 0.36], [-1.0, 0.0, -0.2], [-0.2, 0.75, 0.6], 0.55);
const TUCKED: Hold = hold(Across, [0.16, -0.30, 0.16], [-0.3, 0.2, -0.9], [-0.95, -0.1, -0.3], 0.45);
const SEE: Hold = hold(Shoulder, [-0.36, -0.10, 0.54], [0.0, 0.15, -1.0], [-0.12, 1.0, 0.0], 0.10);
const FLAP: Hold = waving(hold(Shoulder, [-0.02, -0.40, 0.62], [0.0, -1.0, 0.0], [0.0, -0.15, 1.0], 0.08), [0.05, 0.06, 0.0], 6.2, 36.0);
const FLEXED: Hold = Hold { flex: true, hz: 0.9, ..hold(Shoulder, [-0.26, -0.30, 0.56], [0.0, 0.55, -0.85], [-0.15, 0.75, 0.6], 0.45) };
const FLICK: Hold = waving(hold(Shoulder, [0.44, -0.24, 0.40], [0.2, -1.0, 0.0], [0.8, -0.2, 0.6], 0.05), [0.44, 0.24, 0.10], 2.2, 48.0);
const BEHIND: Hold = waving(elbow(hold(Waist, [1.8, 0.8, -2.0], [0.0, 0.0, 1.0], [-0.95, 0.30, 0.0], 0.15), [1.0, 0.0, -0.45]), [0.0, 0.7, 0.0], 1.1, 0.0);
const WINGS: Hold = elbow(hold(Shoulder, [0.30, -0.52, -0.02], [-1.0, 0.0, 0.0], [0.0, -0.1, 1.0], 0.8), [0.35, 0.15, -1.0]);
const CROSSED: Hold = hold(Shoulder, [-0.66, 0.06, 0.46], [0.0, 0.0, -1.0], [-0.55, 0.85, 0.0], 0.45);
const HELD_OUT: Hold = hold(Shoulder, [0.22, -0.34, 0.76], [0.0, 1.0, 0.1], [0.12, 0.05, 1.0], 0.12);
const PROP: Hold = hold(Shoulder, [0.20, -0.98, 0.20], [0.0, -1.0, 0.1], [0.35, -0.1, 0.95], 0.0);
const HUGGED: Hold = elbow(hold(Across, [0.10, -0.48, 0.44], [0.1, 0.1, -1.0], [-1.0, 0.25, -0.1], 0.3), [0.55, -0.75, 0.5]);
/// and the other arm over that one
const HUGGING: Hold = elbow(hold(Across, [0.10, -0.32, 0.54], [0.1, -0.1, -1.0], [-1.0, 0.05, -0.1], 0.3), [0.60, -0.55, 0.7]);
/// one's own arm as one sees it: stiff in front of one; thrown up by the blow
const MY_STIFF: Hold = hold(Shoulder, [0.12, 0.04, 0.99], [0.0, -1.0, 0.0], [0.06, 0.02, 1.0], 1.0);
const MY_FLUNG: Hold = hold(Shoulder, [0.22, 0.26, 0.86], [0.1, -0.6, 0.6], [0.35, 0.75, 0.55], 0.10);
const MY_BEAT: Hold = waving(hold(Shoulder, [-0.12, -0.26, 0.50], [-0.4, -0.7, -0.6], [-0.5, 0.45, 0.7], 0.05), [0.24, 0.24, 0.12], 3.4, 18.0);
const MY_SIDE: Hold = hold(Shoulder, [-0.24, -0.50, 0.46], [-0.1, 0.35, -0.95], [-1.0, 0.15, 0.1], 0.30);
const FLANK: Hold = hold(Shoulder, [-0.10, -0.62, 0.26], [-0.35, 0.0, -0.94], [-0.9, -0.15, 0.1], 0.3);
/// the flat of a hand against the side of one's own head, and again, in case that helps
const THUMP: Hold = waving(hold(Head, [9.4, 7.4, 1.2], [-1.0, 0.0, -0.1], [0.0, 0.92, -0.35], 0.10), [2.4, 0.0, 0.0], 2.6, 0.0);

/// What an arm is told to do.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    Free,
    /// rigid, the fist clenched: how far out from the side, how far ahead, how bent
    Stiff(f32, f32, f32),
    /// where the blow throws it
    Flung,
    /// hanging, whatever the limb itself would have to say about it
    Dead,
    On(Touch),
    At(&'static Hold),
    /// under the other forearm, which cannot hold itself up
    Lift,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leg {
    Free,
    /// straight out, stiff
    Kick,
    /// from under them
    Swept,
    /// drawn up to where the hands can get at it
    Up,
    /// on the toes, with nothing on it
    Light,
    Give,
    /// snatched off the ground and put down again
    Snatch,
    /// from one foot to the other, on the toes
    Dance,
    /// brought along behind
    Drag,
    /// bent the way a leg does not bend
    Broken,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Eyes {
    Free,
    /// on the place
    Place,
    /// on the hand of the struck side, or the other
    Near,
    Far,
    Up,
    Down,
    /// over the shoulder
    Behind,
}

/// An order, and to whom.
#[derive(Clone, Copy, Debug)]
enum V {
    Be(&'static Bear, f32),
    /// the arm on the struck side; the other one; both
    Near(Arm),
    Far(Arm),
    Both(Arm),
    Struck(Leg),
    /// on the sound leg, so many times a second
    Hop(f32),
    Look(Eyes),
    /// shaking, so many times a second and so many degrees: all of them, or only the limb
    Shake(f32, f32),
    Limb(f32, f32),
    /// unsteady on the feet, degrees
    Sway(f32),
    /// heaving for breath
    Heave(f32),
    /// the head shaken, as if there were water in the ears
    Deaf(f32),
    /// and that is all
    Over,
}
use Eyes::{Behind, Far as FarHand, Near as NearHand, Place};
use V::*;
/// One order and when it is given, in seconds. (Whatever comes after the first third of a second takes longer the harder
/// they were hit.)
#[derive(Clone, Copy, Debug)]
struct K(f32, V);

const SKULL: u16 = 1;
const FACE: u16 = 2;
const NECK: u16 = 4;
const CHEST: u16 = 8;
const BELLY: u16 = 16;
const HIPS: u16 = 32;
const UPARM: u16 = 64;
const FOREARM: u16 = 128;
const HAND: u16 = 256;
const THIGH: u16 = 512;
const SHIN: u16 = 1024;
const FOOT: u16 = 2048;
const HEAD: u16 = SKULL | FACE;
const TRUNK: u16 = CHEST | BELLY | HIPS;
const ARM: u16 = UPARM | FOREARM | HAND;
const LEG: u16 = THIGH | SHIN | FOOT;
const ANY: u16 = 4095;
/// from in front, from behind, either
const F: u8 = 1;
const B_: u8 = 2;
const E: u8 = 3;

struct Row {
    how: u32,
    at: u16,
    side: u8,
    v: &'static [K],
}
const fn of(v: &[Harm]) -> u32 {
    let (mut m, mut i) = (0, 0);
    while i < v.len() {
        m |= 1 << v[i] as u32;
        i += 1;
    }
    m
}
const fn row(how: u32, at: u16, side: u8, v: &'static [K]) -> Row {
    Row { how, at, side, v }
}
const SHOCK: u32 = of(&[Harm::Shock]);
const LEAD: u32 = of(&[Harm::Gun, Harm::Heavy, Harm::Shot]);
const ARROW: u32 = of(&[Harm::Bow]);
const STICK: u32 = of(&[Harm::Club, Harm::Blunt]);
const CRUSH: u32 = of(&[Harm::Crush]);
const LASH: u32 = of(&[Harm::Whip]);
const BLADE: u32 = of(&[Harm::Edge, Harm::Point]);
const FIRE: u32 = of(&[Harm::Fire]);
const COLD: u32 = of(&[Harm::Cold]);
const ACID: u32 = of(&[Harm::Acid]);
const STAR: u32 = of(&[Harm::Plasma, Harm::Beam]);
const SOUND: u32 = of(&[Harm::Sonic]);
const SHOVE: u32 = of(&[Harm::Force]);
const VENOM: u32 = of(&[Harm::Toxin]);
const BOMB: u32 = of(&[Harm::Blast]);

/// What the body makes of it: the first row that has the harm, the place and the side it came from.
const ROWS: &[Row] = &[
    // ---- current. An arm goes rigid, then it is somebody else's. Through the trunk it has all of them
    row(SHOCK, ARM, E, &[
        K(0.0, Be(&SNATCHED, 1.0)), K(0.0, Near(Arm::Stiff(40.0, 14.0, 4.0))), K(0.0, Far(Arm::At(&DRAWN))), K(0.0, Limb(12.0, 9.0)), K(0.0, Shake(12.0, 1.6)), K(0.0, Look(Place)),
        K(0.62, Be(&NUMBED, 1.0)), K(0.62, Near(Arm::Free)), K(0.62, Far(Arm::Free)), K(0.62, Shake(0.0, 0.0)), K(0.62, Limb(8.0, 1.6)),
        K(1.0, Far(CLAMP)), K(1.9, Near(Arm::At(&FLAP))), K(1.9, Far(Arm::Free)), K(1.9, Be(&NUMBED, 0.6)), K(1.9, Limb(0.0, 0.0)), K(2.7, Near(Arm::At(&FLEXED))), K(4.4, Over),
    ]),
    row(SHOCK, LEG, E, &[
        K(0.0, Be(&KICKED, 1.0)), K(0.0, Struck(Leg::Kick)), K(0.0, Both(Arm::At(&BALANCE))), K(0.0, Limb(12.0, 8.0)), K(0.0, Shake(12.0, 1.4)), K(0.0, Look(Place)),
        K(0.48, Be(&LAME, 1.2)), K(0.48, Struck(Leg::Give)), K(0.48, Shake(0.0, 0.0)), K(0.48, Limb(8.0, 2.0)), K(0.62, Both(PRESS)),
        K(2.0, Both(RUB)), K(2.0, Struck(Leg::Light)), K(3.4, Far(Arm::Free)), K(4.4, Over),
    ]),
    row(SHOCK, HEAD, E, &[
        K(0.0, Be(&BOWED, 0.9)), K(0.0, Both(Arm::At(&CLAWS))), K(0.0, Shake(12.0, 5.5)), K(0.0, Look(Eyes::Up)),
        K(0.95, Be(&CUT, 0.9)), K(0.95, Both(Arm::Dead)), K(0.95, Shake(7.0, 1.6)), K(0.95, Look(Eyes::Down)),
        K(1.45, Be(&HOLDING_HEAD, 1.0)), K(1.45, Both(Arm::At(&TEMPLE))), K(1.45, Sway(5.0)), K(2.0, Shake(0.0, 0.0)), K(3.4, Far(Arm::Free)), K(3.4, Be(&DAZED, 0.8)), K(4.8, Over),
    ]),
    row(SHOCK, ANY, E, &[
        K(0.0, Be(&BOWED, 1.0)), K(0.0, Both(Arm::At(&DRAWN))), K(0.0, Shake(12.0, 5.0)), K(0.0, Look(Eyes::Up)),
        K(0.95, Be(&CUT, 1.0)), K(0.95, Both(Arm::Dead)), K(0.95, Shake(7.0, 1.6)), K(0.95, Look(Eyes::Down)),
        K(1.6, Be(&CLUTCHING, 1.1)), K(1.6, Near(PRESS)), K(1.6, Sway(4.0)), K(1.6, Look(Place)), K(2.2, Shake(0.0, 0.0)), K(2.2, Heave(1.0)), K(3.8, Near(RUB)), K(5.0, Over),
    ]),
    // ---- in the eye, whatever it was: both hands over it, and down
    row(LEAD | ARROW | BLADE | STICK | CRUSH | LASH, FACE, E, &[
        K(0.0, Be(&SNAPPED, 1.0)), K(0.12, Near(PRESS)), K(0.18, Far(Arm::At(&FACE_IN_HANDS))), K(0.26, Be(&DOUBLED, 0.75)), K(0.26, Look(Eyes::Down)), K(0.5, Sway(6.0)), K(0.5, Shake(7.0, 1.0)), K(2.4, Be(&HOLDING_HEAD, 1.1)), K(2.4, Far(Arm::At(&BALANCE))), K(4.8, Over),
    ]),
    // ---- a bullet. It is gone before they know, and then they look
    row(LEAD, UPARM, E, &[
        K(0.0, Be(&THROWN, 1.1)), K(0.0, Near(Arm::Flung)), K(0.26, Look(Place)), K(0.26, Be(&THROWN, 0.5)),
        K(0.44, Be(&OVER_ARM, 1.0)), K(0.44, Near(Arm::At(&CRADLE))), K(0.44, Far(CLAMP)), K(4.0, Over),
    ]),
    row(LEAD, FOREARM | HAND, E, &[
        K(0.0, Be(&THROWN, 0.55)), K(0.0, Near(Arm::Flung)), K(0.24, Look(Place)),
        K(0.38, Be(&OVER_ARM, 1.25)), K(0.38, Near(Arm::At(&CRADLE))), K(0.38, Far(CLAMP)), K(4.0, Over),
    ]),
    row(LEAD, THIGH, E, &[
        K(0.0, Be(&LEG_OUT, 1.0)), K(0.0, Struck(Leg::Swept)), K(0.0, Far(Arm::At(&BALANCE))), K(0.28, Look(Place)), K(0.28, Struck(Leg::Give)),
        K(0.42, Be(&LAME, 1.2)), K(0.42, Near(CLAMP)), K(0.9, Far(CLAMP)), K(1.5, Struck(Leg::Light)), K(2.6, Far(Arm::Free)), K(4.4, Over),
    ]),
    row(LEAD, SHIN, E, &[
        K(0.0, Be(&LEG_OUT, 1.25)), K(0.0, Struck(Leg::Swept)), K(0.0, Both(Arm::At(&BALANCE))), K(0.26, Struck(Leg::Give)), K(0.26, Look(Place)),
        K(0.5, Be(&LAME, 1.5)), K(0.5, Both(CLAMP)), K(2.4, Struck(Leg::Light)), K(2.4, Be(&LAME, 0.9)), K(2.4, Far(Arm::Free)), K(4.2, Over),
    ]),
    row(LEAD, FOOT, E, &[
        K(0.0, Struck(Leg::Snatch)), K(0.0, Be(&ON_ONE_LEG, 0.7)), K(0.0, Both(Arm::At(&BALANCE))), K(0.18, Look(Place)),
        K(0.26, Struck(Leg::Up)), K(0.26, Hop(2.3)), K(0.26, Be(&ON_ONE_LEG, 1.0)), K(0.32, Near(CLAMP)), K(0.6, Far(CLAMP)),
        K(1.9, Hop(0.0)), K(1.9, Struck(Leg::Light)), K(1.9, Be(&LAME, 0.9)), K(1.9, Far(Arm::Free)), K(4.0, Over),
    ]),
    row(LEAD, BELLY, F, &[
        K(0.0, Be(&DOUBLED, 0.8)), K(0.16, Look(Place)), K(0.22, Near(PRESS)), K(0.34, Far(PRESS)), K(0.45, Be(&DOUBLED, 1.0)), K(0.8, Struck(Leg::Give)),
        K(1.5, Be(&WINDED, 1.0)), K(1.5, Heave(1.0)), K(4.6, Over),
    ]),
    row(LEAD, HIPS, F, &[
        K(0.0, Be(&HIP_BACK, 1.3)), K(0.0, Struck(Leg::Give)), K(0.0, Far(Arm::At(&BALANCE))), K(0.28, Look(Place)), K(0.36, Near(CLAMP)), K(0.45, Be(&LAME, 1.0)), K(0.9, Struck(Leg::Light)), K(0.9, Far(Arm::Free)), K(4.0, Over),
    ]),
    row(LEAD, CHEST, F, &[
        K(0.0, Be(&THROWN, 1.15)), K(0.0, Near(Arm::Flung)), K(0.24, Look(Place)), K(0.24, Be(&THROWN, 0.55)), K(0.34, Far(PRESS)),
        K(0.6, Be(&CLUTCHING, 1.0)), K(0.6, Near(Arm::Free)), K(1.0, Near(PRESS)), K(1.0, Heave(1.2)), K(2.6, Near(Arm::Free)), K(2.6, Be(&CLUTCHING, 0.8)), K(4.4, Over),
    ]),
    row(LEAD, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.1)), K(0.0, Both(Arm::At(&FLAIL))), K(0.0, Look(Eyes::Up)), K(0.40, Be(&STIFF_BACK, 1.0)), K(0.40, Near(Arm::At(&BEHIND))), K(0.40, Far(Arm::At(&BALANCE))), K(0.40, Look(Behind)),
        K(1.1, Far(Arm::Free)), K(1.6, Be(&CLUTCHING, 0.8)), K(1.6, Heave(1.0)), K(4.0, Over),
    ]),
    row(LEAD, NECK, E, &[
        K(0.0, Be(&SNAPPED, 0.7)), K(0.12, Near(CLAMP)), K(0.12, Look(Eyes::Up)), K(0.28, Be(&THROTTLED, 1.1)), K(0.34, Far(CLAMP)), K(1.2, Heave(1.6)), K(2.8, Far(Arm::At(&WARD))), K(4.4, Over),
    ]),
    row(LEAD, HEAD, E, &[
        K(0.0, Be(&SNAPPED, 1.25)), K(0.18, Near(PRESS)), K(0.22, Be(&HOLDING_HEAD, 1.1)), K(0.5, Far(Arm::At(&TEMPLE))), K(0.5, Sway(6.0)), K(1.6, Far(Arm::At(&BALANCE))), K(1.6, Be(&DAZED, 1.0)), K(4.2, Over),
    ]),
    // ---- an arrow stays. They look at it, and close a hand round it
    row(ARROW, ARM, E, &[
        K(0.0, Be(&THROWN, 0.7)), K(0.0, Near(Arm::Flung)), K(0.24, Look(Place)), K(0.26, Far(HOVER)), K(0.4, Be(&OVER_ARM, 0.9)), K(0.4, Near(Arm::At(&CRADLE))), K(0.8, Far(SHAFT)), K(0.9, Shake(7.0, 0.9)), K(4.4, Over),
    ]),
    row(ARROW, LEG, E, &[
        K(0.0, Be(&LEG_OUT, 0.8)), K(0.0, Struck(Leg::Swept)), K(0.0, Far(Arm::At(&BALANCE))), K(0.26, Look(Place)), K(0.26, Near(HOVER)), K(0.3, Struck(Leg::Light)), K(0.4, Be(&LAME, 1.1)), K(0.7, Near(SHAFT)), K(0.9, Shake(7.0, 0.9)), K(1.0, Far(PRESS)), K(4.4, Over),
    ]),
    row(ARROW, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.0)), K(0.0, Both(Arm::At(&FLAIL))), K(0.4, Near(Arm::At(&BEHIND))), K(0.4, Be(&STIFF_BACK, 1.2)), K(0.4, Look(Behind)), K(0.4, Far(Arm::Free)), K(1.8, Near(Arm::Free)), K(1.8, Far(Arm::At(&BEHIND))), K(3.6, Over),
    ]),
    row(ARROW, ANY, E, &[
        K(0.0, Be(&THROWN, 0.8)), K(0.0, Both(Arm::Flung)), K(0.24, Both(HOVER)), K(0.26, Look(Place)), K(0.4, Be(&CLUTCHING, 1.0)), K(0.75, Near(SHAFT)), K(1.1, Far(PRESS)), K(1.0, Shake(7.0, 0.9)), K(1.0, Heave(0.8)), K(4.6, Over),
    ]),
    // ---- a stick, a board, a fist: the body goes along with it
    row(STICK, HEAD, E, &[
        K(0.0, Be(&SNAPPED, 1.4)), K(0.0, Both(Arm::Flung)), K(0.30, Be(&DAZED, 1.0)), K(0.30, Sway(9.0)), K(0.42, Near(Arm::At(&TEMPLE))), K(0.42, Far(Arm::At(&BALANCE))), K(1.5, Be(&HOLDING_HEAD, 0.8)), K(1.5, Far(Arm::Free)), K(1.5, Sway(5.0)), K(3.4, Over),
    ]),
    row(STICK, NECK, E, &[
        K(0.0, Be(&SNAPPED, 0.8)), K(0.22, Near(CLAMP)), K(0.22, Be(&THROTTLED, 0.9)), K(1.0, Near(RUB)), K(3.0, Over),
    ]),
    row(STICK, CHEST, F, &[
        K(0.0, Be(&RIBS, 1.25)), K(0.0, Far(Arm::Flung)), K(0.20, Near(Arm::At(&FLANK))), K(0.36, Far(PRESS)), K(0.36, Be(&RIBS, 0.8)), K(0.6, Heave(1.3)), K(0.6, Look(Eyes::Down)), K(2.4, Far(Arm::Free)), K(3.4, Over),
    ]),
    row(STICK, BELLY, F, &[
        K(0.0, Be(&DOUBLED, 1.15)), K(0.06, Both(PRESS)), K(0.06, Look(Eyes::Free)), K(1.0, Be(&WINDED, 1.0)), K(1.0, Heave(2.0)), K(1.0, Look(Eyes::Down)), K(2.4, Far(Arm::Free)), K(3.6, Over),
    ]),
    row(STICK, HIPS, F, &[
        K(0.0, Be(&HIP_BACK, 1.1)), K(0.24, Near(RUB)), K(0.24, Look(Place)), K(0.24, Struck(Leg::Light)), K(0.4, Be(&LAME, 0.6)), K(2.8, Over),
    ]),
    row(STICK, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.0)), K(0.0, Both(Arm::At(&WINGS))), K(0.34, Be(&STIFF_BACK, 1.0)), K(0.34, Near(Arm::At(&BEHIND))), K(0.34, Far(Arm::Free)), K(0.8, Heave(0.8)), K(3.2, Over),
    ]),
    row(STICK, UPARM, E, &[
        K(0.0, Be(&DROPPED, 1.3)), K(0.0, Near(Arm::Flung)), K(0.40, Look(Place)), K(0.40, Be(&OVER_ARM, 0.7)), K(0.44, Far(RUB)), K(0.44, Near(Arm::At(&DRAWN_IN))), K(3.0, Over),
    ]),
    row(STICK, FOREARM, E, &[
        K(0.0, Be(&DROPPED, 0.7)), K(0.0, Near(Arm::Flung)), K(0.20, Look(Place)), K(0.22, Near(Arm::At(&CRADLE))), K(0.26, Be(&OVER_ARM, 1.0)), K(0.30, Far(CLAMP)), K(1.2, Far(RUB)), K(3.2, Over),
    ]),
    row(STICK, HAND, E, &[
        K(0.0, Be(&DROPPED, 0.6)), K(0.0, Near(Arm::Flung)), K(0.12, Near(Arm::At(&FLAP))), K(0.12, Look(NearHand)), K(0.3, Far(Arm::At(&DRAWN))), K(1.1, Near(Arm::At(&TUCKED))), K(1.1, Be(&OVER_ARM, 1.3)), K(1.2, Far(Arm::At(&HUGGED))), K(1.1, Look(Eyes::Down)), K(3.0, Over),
    ]),
    row(STICK, THIGH, E, &[
        K(0.0, Be(&LEG_OUT, 0.7)), K(0.0, Struck(Leg::Swept)), K(0.0, Far(Arm::At(&BALANCE))), K(0.26, Struck(Leg::Light)), K(0.3, Be(&LAME, 1.0)), K(0.36, Near(CLAMP)), K(0.36, Look(Place)), K(1.0, Near(RUB)), K(1.0, Far(Arm::Free)), K(3.2, Over),
    ]),
    row(STICK | CRUSH, SHIN | FOOT, E, &[
        K(0.0, Struck(Leg::Snatch)), K(0.0, Be(&ON_ONE_LEG, 0.8)), K(0.0, Both(Arm::At(&BALANCE))), K(0.16, Struck(Leg::Up)), K(0.16, Hop(2.4)), K(0.16, Look(Place)), K(0.2, Be(&ON_ONE_LEG, 1.0)), K(0.22, Near(CLAMP)), K(0.42, Far(CLAMP)),
        K(2.3, Hop(0.0)), K(2.3, Struck(Leg::Light)), K(2.3, Be(&LAME, 0.9)), K(2.3, Far(Arm::Free)), K(2.3, Near(RUB)), K(3.6, Over),
    ]),
    // ---- something with the weight to break bones: it gives way at a wrong angle, and is held after that
    row(CRUSH, UPARM | FOREARM, E, &[
        K(0.0, Be(&DROPPED, 1.7)), K(0.0, Near(Arm::Stiff(26.0, -6.0, -52.0))), K(0.0, Limb(9.0, 2.0)), K(0.30, Look(Place)), K(0.34, Near(Arm::At(&CRADLE))), K(0.40, Far(CLAMP)), K(0.36, Be(&OVER_ARM, 1.5)), K(0.4, Limb(8.0, 1.2)), K(1.4, Shake(7.0, 1.0)), K(5.0, Over),
    ]),
    row(CRUSH, HAND, E, &[
        K(0.0, Be(&DROPPED, 1.2)), K(0.0, Near(Arm::Flung)), K(0.22, Near(Arm::At(&CRADLE))), K(0.24, Look(NearHand)), K(0.26, Far(CLAMP)), K(0.26, Be(&OVER_ARM, 1.6)), K(0.5, Shake(8.0, 1.2)), K(4.6, Over),
    ]),
    row(CRUSH, LEG, E, &[
        K(0.0, Be(&LEG_OUT, 1.5)), K(0.0, Struck(Leg::Broken)), K(0.0, Both(Arm::At(&BALANCE))), K(0.36, Struck(Leg::Give)), K(0.36, Look(Place)), K(0.5, Be(&LAME, 1.5)), K(0.5, Both(CLAMP)), K(0.9, Shake(8.0, 1.2)), K(3.4, Far(Arm::Free)), K(5.0, Over),
    ]),
    row(CRUSH, HEAD | NECK, E, &[
        K(0.0, Be(&SNAPPED, 1.7)), K(0.0, Both(Arm::Flung)), K(0.40, Be(&CUT, 0.7)), K(0.40, Sway(11.0)), K(0.40, Both(Arm::Dead)), K(1.2, Be(&HOLDING_HEAD, 1.2)), K(1.2, Both(Arm::At(&TEMPLE))), K(3.0, Far(Arm::Free)), K(4.6, Over),
    ]),
    row(CRUSH, CHEST, F, &[
        K(0.0, Be(&RIBS, 1.6)), K(0.0, Far(Arm::Flung)), K(0.22, Near(Arm::At(&FLANK))), K(0.40, Be(&CLUTCHING, 1.4)), K(0.40, Far(PRESS)), K(0.40, Struck(Leg::Give)), K(0.8, Heave(2.0)), K(0.8, Look(Eyes::Down)), K(4.4, Over),
    ]),
    row(CRUSH, TRUNK, F, &[
        K(0.0, Be(&DOUBLED, 1.4)), K(0.04, Both(PRESS)), K(0.5, Struck(Leg::Give)), K(0.9, Be(&WINDED, 1.3)), K(0.9, Heave(2.2)), K(0.9, Look(Eyes::Down)), K(4.4, Over),
    ]),
    row(CRUSH, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.4)), K(0.0, Both(Arm::At(&FLAIL))), K(0.42, Be(&WINDED, 1.0)), K(0.42, Near(Arm::At(&BEHIND))), K(0.42, Far(Arm::At(&BALANCE))), K(1.2, Far(Arm::Free)), K(1.2, Heave(1.6)), K(4.4, Over),
    ]),
    // ---- a lash: away from it, up on the toes, and a hand there
    row(LASH, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.25)), K(0.0, Both(Arm::At(&WINGS))), K(0.0, Struck(Leg::Dance)), K(0.0, Look(Eyes::Up)), K(0.34, Be(&SMARTING, 1.0)), K(0.34, Near(Arm::At(&BEHIND))), K(0.34, Look(Behind)), K(0.6, Struck(Leg::Free)), K(1.0, Far(Arm::At(&DRAWN))), K(2.6, Over),
    ]),
    row(LASH, TRUNK, F, &[
        K(0.0, Be(&WARDED, 1.2)), K(0.0, Both(Arm::At(&CROSSED))), K(0.0, Struck(Leg::Dance)), K(0.36, Be(&WRITHING, 0.9)), K(0.36, Far(PRESS)), K(0.36, Near(Arm::At(&WARD))), K(0.5, Struck(Leg::Free)), K(0.5, Look(Place)), K(1.2, Far(RUB)), K(2.6, Over),
    ]),
    row(LASH, ARM, E, &[
        K(0.0, Be(&RECOIL, 1.0)), K(0.0, Near(Arm::At(&DRAWN_IN))), K(0.0, Struck(Leg::Dance)), K(0.14, Far(CLAMP)), K(0.14, Look(Place)), K(0.3, Be(&OVER_ARM, 0.9)), K(0.3, Struck(Leg::Free)), K(1.0, Far(RUB)), K(2.6, Over),
    ]),
    row(LASH, LEG, E, &[
        K(0.0, Struck(Leg::Snatch)), K(0.0, Be(&ON_ONE_LEG, 0.7)), K(0.0, Both(Arm::At(&BALANCE))), K(0.0, Hop(3.2)), K(0.16, Look(Place)), K(0.24, Struck(Leg::Up)), K(0.24, Near(CLAMP)), K(1.1, Hop(0.0)), K(1.1, Struck(Leg::Light)), K(1.1, Be(&LAME, 0.8)), K(1.1, Near(RUB)), K(1.1, Far(Arm::Free)), K(2.6, Over),
    ]),
    row(LASH, HEAD | NECK, E, &[
        K(0.0, Be(&WARDED, 1.3)), K(0.0, Both(Arm::At(&CROSSED))), K(0.0, Struck(Leg::Dance)), K(0.4, Near(PRESS)), K(0.4, Be(&HOLDING_HEAD, 1.0)), K(0.4, Struck(Leg::Free)), K(1.0, Far(Arm::At(&WARD))), K(2.8, Over),
    ]),
    // ---- an edge, a point: drawn back from it, a hand pressed on it, and then a look at the hand
    row(BLADE, ARM, E, &[
        K(0.0, Be(&RECOIL, 1.0)), K(0.0, Near(Arm::At(&DRAWN_IN))), K(0.18, Look(Place)), K(0.2, Far(CLAMP)), K(0.4, Be(&OVER_ARM, 0.9)), K(1.4, Far(Arm::At(&SEE))), K(1.4, Look(FarHand)), K(1.4, Be(&OVER_ARM, 0.4)), K(2.3, Far(CLAMP)), K(2.3, Look(Place)), K(2.3, Be(&OVER_ARM, 1.0)), K(4.0, Over),
    ]),
    row(BLADE, LEG, E, &[
        K(0.0, Be(&RECOIL, 0.9)), K(0.0, Struck(Leg::Snatch)), K(0.0, Far(Arm::At(&WARD))), K(0.24, Struck(Leg::Light)), K(0.24, Look(Place)), K(0.28, Near(CLAMP)), K(0.34, Be(&LAME, 1.1)), K(1.5, Near(Arm::At(&SEE))), K(1.5, Look(NearHand)), K(1.5, Be(&LAME, 0.6)), K(2.3, Near(CLAMP)), K(2.3, Look(Place)), K(2.3, Be(&LAME, 1.1)), K(4.0, Over),
    ]),
    row(BLADE, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.0)), K(0.0, Both(Arm::At(&WINGS))), K(0.36, Be(&SMARTING, 1.0)), K(0.36, Near(Arm::At(&BEHIND))), K(0.36, Look(Behind)), K(0.36, Far(Arm::Free)), K(1.6, Near(Arm::At(&SEE))), K(1.6, Look(NearHand)), K(1.6, Be(&CLUTCHING, 0.6)), K(2.5, Near(Arm::At(&BEHIND))), K(3.8, Over),
    ]),
    row(BLADE, HEAD | NECK, E, &[
        K(0.0, Be(&RECOIL, 1.3)), K(0.0, Far(Arm::At(&WARD))), K(0.16, Near(PRESS)), K(0.4, Be(&THROTTLED, 0.9)), K(1.4, Near(Arm::At(&SEE))), K(1.4, Look(NearHand)), K(2.2, Near(PRESS)), K(2.2, Look(Eyes::Free)), K(2.2, Far(Arm::Free)), K(4.0, Over),
    ]),
    row(BLADE, ANY, E, &[
        K(0.0, Be(&HOLLOW, 1.2)), K(0.0, Far(Arm::At(&WARD))), K(0.2, Near(PRESS)), K(0.36, Be(&CLUTCHING, 1.0)), K(0.36, Look(Place)), K(1.3, Near(Arm::At(&SEE))), K(1.3, Look(NearHand)), K(1.3, Be(&CLUTCHING, 0.5)), K(1.3, Far(PRESS)), K(2.2, Near(PRESS)), K(2.2, Look(Place)), K(2.2, Be(&CLUTCHING, 1.15)), K(4.2, Over),
    ]),
    // ---- fire: off, off, off. (Whoever goes on burning has standing orders)
    row(FIRE, HEAD | NECK, E, &[
        K(0.0, Be(&RECOIL, 1.4)), K(0.0, Both(Arm::At(&WARD))), K(0.22, Both(SLAP)), K(0.22, Be(&WRITHING, 1.0)), K(1.4, Both(Arm::At(&FACE_IN_HANDS))), K(1.4, Be(&HOLDING_HEAD, 1.0)), K(3.0, Over),
    ]),
    row(FIRE, ARM, E, &[
        K(0.0, Be(&RECOIL, 1.1)), K(0.0, Near(Arm::At(&FLAP))), K(0.2, Far(SLAP)), K(0.2, Near(Arm::At(&HELD_OUT))), K(0.2, Look(Place)), K(0.2, Be(&WRITHING, 0.8)), K(1.5, Near(Arm::At(&CRADLE))), K(1.5, Far(HOVER)), K(1.5, Be(&HOLLOWED, 0.8)), K(3.0, Over),
    ]),
    row(FIRE, ANY, E, &[
        K(0.0, Be(&HOLLOW, 1.1)), K(0.18, Both(SLAP)), K(0.18, Look(Place)), K(0.18, Be(&WRITHING, 1.0)), K(1.5, Near(HOVER)), K(1.5, Far(Arm::Free)), K(1.5, Be(&HOLLOWED, 0.8)), K(3.0, Over),
    ]),
    // ---- cold: the breath goes in and does not come out
    row(COLD, ARM, E, &[
        K(0.0, Be(&GASPED, 0.9)), K(0.0, Near(Arm::Stiff(22.0, 38.0, 74.0))), K(0.0, Look(Place)), K(0.0, Limb(9.0, 1.4)), K(0.4, Be(&HUDDLED, 0.9)), K(0.4, Far(RUB)), K(0.4, Shake(9.0, 1.5)), K(2.2, Near(Arm::At(&BREATH))), K(2.2, Far(Arm::At(&BREATH))), K(2.2, Limb(0.0, 0.0)), K(2.2, Look(Eyes::Down)), K(4.0, Over),
    ]),
    row(COLD, LEG, E, &[
        K(0.0, Be(&GASPED, 0.9)), K(0.0, Limb(9.0, 1.5)), K(0.0, Look(Place)), K(0.4, Be(&LAME, 0.8)), K(0.4, Struck(Leg::Light)), K(0.4, Near(RUB)), K(0.4, Far(Arm::At(&HUGGED))), K(0.4, Shake(9.0, 1.6)), K(3.6, Over),
    ]),
    row(COLD, HEAD | NECK, E, &[
        K(0.0, Be(&GASPED, 1.1)), K(0.0, Both(Arm::At(&WARD))), K(0.35, Both(Arm::At(&FACE_IN_HANDS))), K(0.35, Be(&HUDDLED, 1.2)), K(0.35, Shake(9.0, 1.8)), K(3.6, Over),
    ]),
    row(COLD, ANY, E, &[
        K(0.0, Be(&GASPED, 1.2)), K(0.0, Both(Arm::At(&WINGS))), K(0.36, Be(&HUDDLED, 1.15)), K(0.36, Near(Arm::At(&HUGGED))), K(0.36, Far(Arm::At(&HUGGING))), K(0.36, Shake(9.0, 2.0)), K(4.4, Over),
    ]),
    // ---- acid: clawing at it, and then it is on the hand
    row(ACID, HEAD | NECK, E, &[
        K(0.0, Be(&RECOIL, 1.3)), K(0.12, Both(CLAW)), K(0.12, Be(&HOLDING_HEAD, 1.2)), K(1.0, Far(Arm::At(&FLICK))), K(1.5, Far(CLAW)), K(1.5, Near(Arm::At(&FLICK))), K(2.0, Near(CLAW)), K(3.4, Over),
    ]),
    row(ACID, ARM, E, &[
        K(0.0, Be(&RECOIL, 1.0)), K(0.0, Near(Arm::At(&HELD_OUT))), K(0.14, Far(CLAW)), K(0.14, Look(Place)), K(0.14, Be(&WRITHING, 0.9)), K(1.0, Far(Arm::At(&FLICK))), K(1.0, Look(FarHand)), K(1.5, Far(CLAW)), K(1.5, Look(Place)), K(2.3, Far(Arm::At(&FLICK))), K(2.8, Far(CLAW)), K(3.6, Over),
    ]),
    row(ACID, ANY, E, &[
        K(0.0, Be(&HOLLOW, 1.2)), K(0.14, Near(CLAW)), K(0.14, Look(Place)), K(0.14, Be(&WRITHING, 1.1)), K(0.9, Near(Arm::At(&FLICK))), K(0.9, Look(NearHand)), K(0.9, Far(CLAW)), K(1.4, Near(CLAW)), K(1.4, Look(Place)), K(1.4, Far(Arm::At(&FLICK))), K(1.9, Far(CLAW)), K(3.6, Over),
    ]),
    // ---- star fire, light: a jolt, and a hand that will not touch it
    row(STAR, ARM, E, &[
        K(0.0, Be(&RECOIL, 1.2)), K(0.0, Near(Arm::Flung)), K(0.18, Look(Place)), K(0.22, Near(Arm::At(&HELD_OUT))), K(0.30, Be(&HOLLOWED, 0.8)), K(0.36, Far(HOVER)), K(0.36, Limb(8.0, 1.6)), K(3.6, Over),
    ]),
    row(STAR, LEG, E, &[
        K(0.0, Be(&LEG_OUT, 0.8)), K(0.0, Struck(Leg::Snatch)), K(0.0, Both(Arm::At(&BALANCE))), K(0.24, Struck(Leg::Light)), K(0.24, Look(Place)), K(0.34, Be(&LAME, 1.1)), K(0.4, Both(HOVER)), K(0.4, Shake(8.0, 1.0)), K(3.6, Over),
    ]),
    row(STAR, TRUNK, B_, &[
        K(0.0, Be(&ARCHED, 1.3)), K(0.0, Both(Arm::At(&WINGS))), K(0.4, Be(&STIFF_BACK, 1.3)), K(0.4, Shake(8.0, 1.2)), K(0.4, Look(Behind)), K(1.0, Near(Arm::At(&HELD_OUT))), K(3.6, Over),
    ]),
    row(STAR, HEAD | NECK, E, &[
        K(0.0, Be(&SNAPPED, 1.0)), K(0.2, Both(Arm::At(&CLAWS))), K(0.2, Be(&HOLDING_HEAD, 1.1)), K(0.2, Shake(8.0, 1.4)), K(3.6, Over),
    ]),
    row(STAR, ANY, E, &[
        K(0.0, Be(&HOLLOWED, 1.4)), K(0.0, Both(Arm::At(&WARD))), K(0.2, Look(Place)), K(0.3, Both(HOVER)), K(0.3, Be(&HOLLOWED, 1.1)), K(0.3, Shake(8.0, 1.2)), K(3.8, Over),
    ]),
    // ---- a sound felt in the teeth
    row(SOUND, ANY, E, &[
        K(0.0, Be(&COWED, 1.1)), K(0.0, Both(Arm::At(&EARS))), K(0.0, Shake(14.0, 0.9)), K(0.3, Sway(8.0)), K(1.2, Shake(0.0, 0.0)), K(1.8, Be(&COWED, 0.8)), K(1.8, Deaf(1.0)), K(3.0, Near(Arm::Free)), K(3.8, Over),
    ]),
    // ---- a shove from nowhere: the hips first, arms and legs behind
    row(SHOVE, ANY, F, &[
        K(0.0, Be(&FLUNG, 1.2)), K(0.0, Both(Arm::Flung)), K(0.0, Struck(Leg::Swept)), K(0.42, Be(&THROWN, 0.4)), K(0.42, Both(Arm::At(&FLAIL))), K(0.42, Struck(Leg::Free)), K(1.0, Be(&CLUTCHING, 0.7)), K(1.0, Near(PRESS)), K(1.0, Far(Arm::At(&BALANCE))), K(1.0, Sway(6.0)), K(1.0, Heave(1.4)), K(1.8, Far(Arm::Free)), K(3.0, Over),
    ]),
    row(SHOVE, ANY, B_, &[
        K(0.0, Be(&ARCHED, 1.3)), K(0.0, Both(Arm::Flung)), K(0.0, Struck(Leg::Swept)), K(0.42, Both(Arm::At(&FLAIL))), K(0.42, Be(&DOUBLED, 0.4)), K(1.0, Be(&STIFF_BACK, 0.8)), K(1.0, Near(Arm::At(&BEHIND))), K(1.0, Far(Arm::Free)), K(1.0, Sway(6.0)), K(3.0, Over),
    ]),
    // ---- a sting: they pick at it, and then the strings go slack one by one
    row(VENOM, HEAD | NECK | ARM, E, &[
        K(0.0, Be(&RECOIL, 0.5)), K(0.18, Look(Place)), K(0.3, Far(PLUCK)), K(0.3, Be(&OVER_ARM, 0.5)), K(1.5, Be(&SLACK, 0.8)), K(1.5, Far(Arm::Dead)), K(1.5, Sway(9.0)), K(1.5, Look(Eyes::Free)), K(2.3, Be(&SLACK, 1.2)), K(2.3, Both(Arm::Dead)), K(3.4, Near(Arm::At(&TEMPLE))), K(4.8, Over),
    ]),
    row(VENOM, ANY, E, &[
        K(0.0, Be(&RECOIL, 0.5)), K(0.18, Look(Place)), K(0.3, Near(PLUCK)), K(0.3, Be(&CLUTCHING, 0.6)), K(1.5, Be(&SLACK, 0.8)), K(1.5, Near(Arm::Dead)), K(1.5, Sway(9.0)), K(1.5, Look(Eyes::Free)), K(2.3, Be(&SLACK, 1.2)), K(2.3, Both(Arm::Dead)), K(3.4, Near(Arm::At(&TEMPLE))), K(4.8, Over),
    ]),
    // ---- all at once and everywhere
    row(BOMB, ANY, F, &[
        K(0.0, Be(&FLUNG, 1.4)), K(0.0, Both(Arm::Flung)), K(0.0, Struck(Leg::Swept)), K(0.45, Be(&COWED, 1.2)), K(0.45, Both(Arm::At(&EARS))), K(0.45, Struck(Leg::Free)), K(0.45, Sway(9.0)), K(1.7, Be(&DAZED, 1.1)), K(1.7, Deaf(1.6)), K(1.7, Far(Arm::Free)), K(4.2, Over),
    ]),
    row(BOMB, ANY, B_, &[
        K(0.0, Be(&ARCHED, 1.4)), K(0.0, Both(Arm::Flung)), K(0.0, Struck(Leg::Swept)), K(0.45, Be(&COWED, 1.2)), K(0.45, Both(Arm::At(&EARS))), K(0.45, Struck(Leg::Free)), K(0.45, Sway(9.0)), K(1.7, Be(&DAZED, 1.1)), K(1.7, Deaf(1.6)), K(1.7, Far(Arm::Free)), K(4.2, Over),
    ]),
    // ---- (everything has a row of its own; should something new be made that has none)
    row(u32::MAX, ANY, E, &[K(0.0, Be(&RECOIL, 1.0)), K(0.3, Near(PRESS)), K(0.3, Look(Place)), K(0.3, Be(&CLUTCHING, 0.8)), K(3.0, Over)]),
];

/// The same for whoever was put together, and by whom: what they do instead. `grips`: how long current has hold of them, in
/// the time of the orders. A place that has no row here is taken as anybody would take it.
struct Iron {
    who: u8,
    how: u32,
    at: u16,
    grips: f32,
    v: &'static [K],
}
const fn iron(who: u8, how: u32, at: u16, grips: f32, v: &'static [K]) -> Iron {
    Iron { who, how, at, grips, v }
}
const BASIC: u8 = 1 << Class::Basic as u8;
const FINE: u8 = 1 << Class::Fembot as u8;
const FRAIL: u8 = 1 << Class::Nandroid as u8;
const BULK: u8 = 1 << Class::Labor as u8;
const ODD: u8 = 1 << Class::Misc as u8;
const IRON: &[Iron] = &[
    // ---- porcelain over clockwork, and nothing in there to stop it. It is a long time before it lets go
    iron(FRAIL, SHOCK, ARM, 1.6, &[
        K(0.0, Be(&SNATCHED, 1.3)), K(0.0, Near(Arm::Stiff(72.0, 24.0, 4.0))), K(0.0, Far(Arm::At(&CLAWS))), K(0.0, Limb(14.0, 12.0)), K(0.0, Shake(13.0, 4.0)), K(0.0, Look(Place)),
        K(0.5, Be(&WRUNG, 0.8)), K(0.5, Near(Arm::Stiff(34.0, -30.0, 84.0))), K(0.5, Shake(16.0, 6.0)), K(0.95, Be(&UNWRUNG, 0.9)), K(0.95, Near(Arm::Stiff(96.0, 40.0, 10.0))), K(0.95, Far(Arm::Stiff(52.0, 10.0, 60.0))),
        K(1.6, Be(&NUMBED, 1.2)), K(1.6, Near(Arm::Free)), K(1.6, Far(Arm::Free)), K(1.6, Shake(6.0, 1.6)), K(1.6, Limb(8.0, 2.4)), K(1.9, Far(CLAMP)), K(3.2, Near(Arm::At(&FLAP))), K(3.2, Far(Arm::Free)), K(3.2, Shake(0.0, 0.0)),
        K(4.0, Near(Arm::At(&FLEXED))), K(4.0, Look(NearHand)), K(4.0, Limb(5.0, 1.2)), K(6.0, Over),
    ]),
    iron(FRAIL, SHOCK, LEG, 1.4, &[
        K(0.0, Be(&KICKED, 1.2)), K(0.0, Struck(Leg::Kick)), K(0.0, Both(Arm::At(&BALANCE))), K(0.0, Limb(14.0, 10.0)), K(0.0, Shake(13.0, 3.6)), K(0.0, Look(Place)),
        K(0.7, Be(&JACKKNIFED, 0.7)), K(0.7, Both(Arm::Stiff(56.0, 12.0, 30.0))), K(0.7, Shake(16.0, 6.0)), K(1.4, Be(&LAME, 1.3)), K(1.4, Struck(Leg::Give)), K(1.4, Both(Arm::Dead)), K(1.4, Shake(6.0, 1.6)), K(1.4, Limb(7.0, 2.4)),
        K(2.0, Both(PRESS)), K(3.2, Struck(Leg::Light)), K(3.2, Shake(0.0, 0.0)), K(3.8, Far(Arm::Free)), K(5.2, Over),
    ]),
    iron(FRAIL, SHOCK, ANY, 2.8, &[
        // a bow; wound up like a cloth, and unwound; folded; a bow again; and then all the strings at once
        K(0.0, Be(&BOWED, 1.15)), K(0.0, Both(Arm::Stiff(60.0, 18.0, 8.0))), K(0.0, Shake(15.0, 6.5)), K(0.0, Look(Eyes::Up)),
        K(0.55, Be(&WRUNG, 1.0)), K(0.55, Near(Arm::At(&CLAWS))), K(0.55, Far(Arm::Stiff(82.0, -12.0, 34.0))), K(0.55, Shake(11.0, 8.0)), K(0.55, Look(Eyes::Free)),
        K(1.05, Be(&UNWRUNG, 1.0)), K(1.05, Near(Arm::Stiff(88.0, 20.0, 20.0))), K(1.05, Far(Arm::At(&CLAWS))), K(1.6, Be(&JACKKNIFED, 1.0)), K(1.6, Both(Arm::At(&DRAWN))), K(1.6, Shake(17.0, 7.0)), K(1.6, Look(Eyes::Down)),
        K(2.1, Be(&BOWED, 1.3)), K(2.1, Both(Arm::Stiff(28.0, -26.0, 0.0))), K(2.1, Shake(19.0, 9.0)), K(2.1, Look(Eyes::Up)), K(2.8, Be(&SPENT, 1.1)), K(2.8, Both(Arm::Dead)), K(2.8, Shake(6.0, 2.2)), K(2.8, Look(Eyes::Down)),
        K(4.0, Be(&HOLDING_HEAD, 0.8)), K(4.0, Both(Arm::At(&TEMPLE))), K(4.0, Sway(5.0)), K(4.8, Shake(0.0, 0.0)), K(5.4, Be(&DAZED, 0.7)), K(5.4, Far(Arm::Free)), K(5.4, Near(Arm::At(&SEE))), K(5.4, Look(NearHand)), K(7.2, Over),
    ]),
    // ---- the same, in somebody who was made to look well whatever she does
    iron(FINE, SHOCK, ANY, 1.8, &[
        K(0.0, Be(&BOWED, 1.2)), K(0.0, Both(Arm::Stiff(38.0, -22.0, 10.0))), K(0.0, Shake(13.0, 5.0)), K(0.0, Look(Eyes::Up)), K(0.8, Be(&WRUNG, 0.9)), K(0.8, Near(Arm::At(&CLAWS))), K(0.8, Far(Arm::Stiff(64.0, 16.0, 26.0))), K(0.8, Shake(15.0, 6.5)),
        K(1.8, Be(&SPENT, 0.9)), K(1.8, Both(Arm::Dead)), K(1.8, Shake(6.0, 1.6)), K(1.8, Look(Eyes::Down)), K(2.8, Be(&DAZED, 0.9)), K(2.8, Near(Arm::At(&TEMPLE))), K(2.8, Far(Arm::Free)), K(2.8, Sway(4.0)), K(3.6, Shake(0.0, 0.0)), K(4.8, Over),
    ]),
    // ---- straight out from the shoulders, as they stood on the day they were tested; and then from the beginning
    iron(BASIC, SHOCK, ANY, 1.2, &[
        K(0.0, Be(&LOCKED, 1.0)), K(0.0, Both(Arm::Stiff(88.0, 0.0, 0.0))), K(0.0, Shake(19.0, 2.6)), K(0.0, Look(Eyes::Up)), K(1.2, Be(&SPENT, 0.8)), K(1.2, Both(Arm::Dead)), K(1.2, Shake(0.0, 0.0)), K(1.2, Look(Eyes::Down)),
        K(2.2, Be(&STARTING, 1.0)), K(2.2, Both(Arm::Free)), K(3.0, Be(&STARTING, 0.3)), K(3.0, Look(Eyes::Free)), K(3.4, Near(Arm::At(&FLEXED))), K(3.4, Look(NearHand)), K(4.8, Over),
    ]),
    // ---- there is so much of this one that it hardly notices. A shoulder jumps, and it thumps itself on the head
    iron(BULK, SHOCK, ARM | LEG, 0.35, &[
        K(0.0, Be(&JUMPED, 1.0)), K(0.0, Near(Arm::Stiff(40.0, 20.0, 30.0))), K(0.0, Limb(9.0, 5.0)), K(0.0, Look(Place)), K(0.35, Near(Arm::Free)), K(0.35, Limb(0.0, 0.0)), K(0.35, Be(&PEERING, 0.8)), K(1.3, Near(Arm::At(&FLEXED))), K(2.6, Over),
    ]),
    iron(BULK, SHOCK, ANY, 0.45, &[
        K(0.0, Be(&JUMPED, 1.1)), K(0.0, Both(Arm::Stiff(34.0, 16.0, 40.0))), K(0.0, Shake(8.0, 3.0)), K(0.45, Be(&DAZED, 0.5)), K(0.45, Both(Arm::Free)), K(0.45, Shake(0.0, 0.0)), K(0.9, Near(Arm::At(&THUMP))), K(1.9, Deaf(1.0)), K(1.9, Near(Arm::Free)), K(2.9, Over),
    ]),
    // ---- round and round, with whatever it has flying out
    iron(ODD, SHOCK, ANY, 1.0, &[
        K(0.0, Be(&WRUNG, 1.2)), K(0.0, Both(Arm::Stiff(80.0, 0.0, 10.0))), K(0.0, Shake(14.0, 5.0)), K(0.32, Be(&UNWRUNG, 1.3)), K(0.64, Be(&WRUNG, 1.2)), K(0.64, Both(Arm::Stiff(30.0, 40.0, 70.0))), K(1.0, Be(&SPENT, 0.7)), K(1.0, Both(Arm::Dead)), K(1.0, Shake(5.0, 1.4)),
        K(1.9, Be(&STARTING, 0.8)), K(1.9, Both(Arm::Free)), K(1.9, Shake(0.0, 0.0)), K(2.3, Deaf(1.3)), K(3.4, Over),
    ]),
    // ---- something has been done to it. It looks to see what
    iron(BASIC | BULK | ODD, !(SHOCK | FIRE | ACID | SHOVE | BOMB), ARM, 0.0, &[
        K(0.0, Be(&JUMPED, 1.0)), K(0.0, Near(Arm::Flung)), K(0.0, Look(Place)), K(0.4, Be(&PEERING, 0.9)), K(0.4, Near(Arm::At(&SEE))), K(1.2, Near(Arm::At(&FLEXED))), K(1.2, Look(NearHand)), K(2.6, Over),
    ]),
    iron(BASIC | BULK | ODD, !(SHOCK | FIRE | ACID | SHOVE | BOMB), LEG, 0.0, &[
        K(0.0, Be(&LEG_OUT, 0.7)), K(0.0, Struck(Leg::Snatch)), K(0.0, Look(Place)), K(0.4, Be(&PEERING, 0.9)), K(0.4, Struck(Leg::Light)), K(1.4, Struck(Leg::Free)), K(1.9, Over),
    ]),
    iron(BASIC | BULK | ODD, !(SHOCK | FIRE | ACID | SHOVE | BOMB), HEAD | NECK, 0.0, &[
        K(0.0, Be(&SNAPPED, 1.0)), K(0.35, Be(&DAZED, 0.5)), K(0.5, Near(Arm::At(&TEMPLE))), K(1.1, Deaf(1.2)), K(1.1, Near(Arm::Free)), K(2.2, Over),
    ]),
    iron(BASIC | BULK | ODD, !(SHOCK | FIRE | ACID | SHOVE | BOMB), TRUNK, 0.0, &[
        K(0.0, Be(&RECOIL, 0.8)), K(0.0, Look(Place)), K(0.4, Be(&PEERING, 1.0)), K(0.6, Near(PROBE)), K(2.0, Near(Arm::Free)), K(2.4, Over),
    ]),
];

/// Porcelain, for as long as it has hold of it. It does not go round and round: it comes in waves, and between one and the next she
/// stands there as if somebody had stopped a clock, and cannot even shake. By then it has been going on for longer than anybody
/// thought it would; and then it begins again.
const THROE: &[K] = &[
    K(0.0, Be(&BOWED, 1.25)), K(0.0, Both(Arm::Stiff(62.0, 18.0, 8.0))), K(0.0, Shake(15.0, 6.5)), K(0.0, Look(Eyes::Up)),
    K(0.50, Be(&WRUNG, 1.05)), K(0.50, Near(Arm::At(&CLAWS))), K(0.50, Far(Arm::Stiff(84.0, -12.0, 34.0))), K(0.50, Shake(11.0, 8.0)), K(0.50, Look(Eyes::Free)),
    K(1.0, Be(&UNWRUNG, 1.1)), K(1.0, Near(Arm::Stiff(90.0, 20.0, 20.0))), K(1.0, Far(Arm::At(&CLAWS))), K(1.5, Be(&JACKKNIFED, 1.05)), K(1.5, Both(Arm::At(&DRAWN))), K(1.5, Shake(17.0, 7.0)), K(1.5, Look(Eyes::Down)),
    K(1.95, Be(&BOWED, 1.4)), K(1.95, Both(Arm::Stiff(26.0, -28.0, 0.0))), K(1.95, Shake(19.0, 9.0)), K(1.95, Look(Eyes::Up)),
    // ---- as far as it goes
    K(2.5, Be(&RACKED, 1.0)), K(2.5, Both(Arm::Stiff(80.0, -14.0, 0.0))), K(2.5, Shake(27.0, 1.3)), K(3.1, Be(&RACKED_A, 1.0)), K(3.4, Be(&RACKED_B, 1.0)), K(3.7, Be(&RACKED_C, 1.0)),
    // ---- an arm drops off to sleep
    K(4.5, Be(&HALVED, 1.0)), K(4.5, Near(Arm::Dead)), K(4.5, Shake(13.0, 3.0)), K(4.5, Look(Eyes::Down)),
    // ---- and all of it once more, and worse
    K(5.2, Be(&BOWED, 1.2)), K(5.2, Near(Arm::Stiff(100.0, 30.0, 0.0))), K(5.2, Shake(18.0, 8.0)), K(5.2, Look(Eyes::Up)), K(5.6, Be(&WRUNG, 1.2)), K(5.6, Both(Arm::At(&CLAWS))), K(5.6, Shake(12.0, 9.0)), K(5.6, Look(Eyes::Free)),
    K(6.1, Be(&UNWRUNG, 1.2)), K(6.1, Far(Arm::Stiff(70.0, -20.0, 50.0))), K(6.6, Be(&JACKKNIFED, 1.25)), K(6.6, Both(Arm::At(&DRAWN))), K(6.6, Shake(17.0, 8.0)), K(6.6, Look(Eyes::Down)),
    K(7.1, Be(&BOWED, 1.5)), K(7.1, Both(Arm::Stiff(40.0, -30.0, 0.0))), K(7.1, Shake(20.0, 9.5)), K(7.1, Look(Eyes::Up)), K(7.7, Be(&RACKED, 1.15)), K(7.7, Both(Arm::Stiff(86.0, -10.0, 0.0))), K(7.7, Shake(30.0, 1.1)),
];
/// The other one is not having it. Twice she has got herself in hand, and has got her head down and looked at whoever it is; and twice
/// it has her again.
const STRUGGLE: &[K] = &[
    K(0.0, Be(&BOWED, 1.2)), K(0.0, Both(Arm::Stiff(38.0, -22.0, 10.0))), K(0.0, Shake(13.0, 5.0)), K(0.0, Look(Eyes::Up)), K(0.6, Be(&WRUNG, 0.9)), K(0.6, Near(Arm::At(&CLAWS))), K(0.6, Far(Arm::Stiff(64.0, 16.0, 26.0))), K(0.6, Shake(15.0, 6.5)),
    K(1.2, Be(&CLUTCHING, 0.9)), K(1.2, Near(CLAMP)), K(1.2, Far(Arm::At(&DRAWN))), K(1.2, Shake(9.0, 3.2)), K(1.2, Look(Place)),
    K(2.0, Be(&BOWED, 1.3)), K(2.0, Both(Arm::Stiff(30.0, -30.0, 0.0))), K(2.0, Shake(17.0, 7.0)), K(2.0, Look(Eyes::Up)), K(2.5, Be(&UNWRUNG, 1.0)), K(2.5, Far(Arm::At(&CLAWS))),
    K(3.0, Be(&MASTERED, 1.0)), K(3.0, Both(Arm::At(&DRAWN))), K(3.0, Shake(8.0, 2.6)), K(3.0, Look(Eyes::Free)), K(4.2, Be(&WRUNG, 1.1)), K(4.2, Near(Arm::Stiff(76.0, 8.0, 18.0))), K(4.2, Shake(16.0, 6.5)),
];

/// What somebody who runs on current goes through for as long as it has hold of them: the orders, and how long once through them
/// is. (What comes after is for when it has let go.) What is over sooner than that goes through what it does for one touch again
/// and again.
fn seizure(m: &super::servo::Make) -> Option<(&'static [K], f32)> {
    match m.class {
        Class::Nandroid => return Some((THROE, 9.3)),
        Class::Fembot => return Some((STRUGGLE, 5.0)),
        _ => {}
    }
    IRON.iter().find(|q| q.who >> m.class as u8 & 1 == 1 && q.how >> Harm::Shock as u32 & 1 == 1 && q.at == ANY).map(|q| (q.v, q.grips.max(0.35)))
}
/// How fast it goes through that.
const THROES: f32 = 0.92;

/// How each kind of harm shoves: degrees the back gives at full force, degrees the head does, texels the hips do and
/// the whole of them off the ground; how fast they swing back (times a second) and how soon that dies down.
#[derive(Clone, Copy, Debug)]
struct Push {
    back: f32,
    head: f32,
    hips: f32,
    lift: f32,
    hz: f32,
    damp: f32,
}
fn push(h: Harm) -> Push {
    let p = |back, head, hips, lift, hz, damp| Push { back, head, hips, lift, hz, damp };
    match h {
        Harm::Blunt => p(14.0, 24.0, 1.4, 0.0, 3.4, 0.42),
        Harm::Edge => p(7.0, 9.0, 0.6, 0.0, 4.2, 0.50),
        Harm::Point => p(10.0, 9.0, 0.9, 0.0, 4.2, 0.50),
        // (current does not push)
        Harm::Shock => p(3.0, 4.0, 0.0, 0.0, 6.0, 0.55),
        Harm::Gun => p(17.0, 15.0, 1.2, 0.0, 5.2, 0.42),
        Harm::Bow => p(13.0, 11.0, 1.0, 0.0, 4.8, 0.46),
        Harm::Heavy => p(27.0, 26.0, 3.4, 3.2, 3.8, 0.42),
        Harm::Shot => p(26.0, 24.0, 4.0, 2.2, 3.2, 0.46),
        Harm::Club => p(22.0, 34.0, 2.6, 0.0, 2.6, 0.38),
        Harm::Crush => p(28.0, 38.0, 4.0, 0.8, 2.1, 0.40),
        Harm::Whip => p(6.0, 7.0, 0.3, 0.6, 5.0, 0.50),
        Harm::Fire => p(4.0, 5.0, 0.3, 0.0, 4.0, 0.55),
        Harm::Cold => p(4.0, 4.0, 0.3, 0.0, 3.0, 0.60),
        Harm::Acid => p(4.0, 5.0, 0.4, 0.0, 4.0, 0.55),
        Harm::Plasma => p(16.0, 14.0, 1.8, 0.0, 4.6, 0.44),
        Harm::Beam => p(6.0, 7.0, 0.4, 0.0, 6.0, 0.50),
        Harm::Sonic => p(5.0, 12.0, 0.4, 0.0, 7.0, 0.30),
        Harm::Force => p(24.0, 26.0, 5.0, 6.0, 2.4, 0.46),
        Harm::Toxin => p(5.0, 6.0, 0.3, 0.0, 5.0, 0.50),
        Harm::Blast => p(26.0, 28.0, 5.0, 7.0, 2.5, 0.42),
    }
}
/// Does it take them off their feet, when they do go down?
fn throws(h: Harm, at: u16, force: f32) -> bool {
    matches!(h, Harm::Force | Harm::Blast) || matches!(h, Harm::Heavy | Harm::Shot | Harm::Crush) && force > 0.55 && at & (ARM | LEG) == 0
}

/// What it does to the face, so far into it: screwed up, breathless, stunned.
fn mien(b: &Busy) -> [f32; 3] {
    let u = b.u();
    // there from one moment to another, coming in a moment and going slowly
    let on = |from: f32, till: f32, late: f32| if u < from { 0.0 } else if u < till { 1.0 } else { (1.0 - (u - till) / late).max(0.0) };
    let head = b.at & HEAD != 0;
    let breath = b.at & TRUNK != 0;
    match b.how {
        // (the current has a face of its own)
        Harm::Shock => [0.7 * on(1.0, 2.0, 2.4), 0.0, if head { on(1.0, 3.0, 1.5) } else { 0.0 }],
        Harm::Blunt | Harm::Club | Harm::Crush if head => [on(0.0, 0.28, 0.2) + 0.4 * on(1.5, 2.4, 1.0), 0.0, on(0.28, 2.4, 1.2)],
        Harm::Blunt | Harm::Club | Harm::Crush if breath => [on(0.0, 0.10, 0.08) + 0.75 * on(1.5, 2.6, 1.2), on(0.10, 1.4, 0.3), 0.0],
        Harm::Blunt | Harm::Club | Harm::Crush | Harm::Whip => [on(0.0, 1.0, 2.6), 0.0, 0.0],
        Harm::Gun | Harm::Bow | Harm::Heavy | Harm::Shot | Harm::Point => [on(0.28, 1.3, 3.2), on(0.0, 0.26, 0.1), if head { on(0.4, 2.6, 1.4) } else { 0.0 }],
        Harm::Edge => [on(0.12, 1.1, 3.0), on(0.0, 0.10, 0.08), 0.0],
        Harm::Cold => [0.85 * on(0.45, 2.6, 1.6), on(0.0, 0.40, 0.1), 0.0],
        Harm::Sonic => [on(0.0, 2.2, 1.4), 0.0, 0.6 * on(2.0, 3.2, 1.0)],
        Harm::Toxin => [0.8 * on(0.08, 0.7, 0.6), on(0.0, 0.08, 0.05), on(1.4, 4.0, 1.0)],
        Harm::Force => [on(0.5, 1.2, 1.6), on(0.0, 0.46, 0.1), 0.0],
        Harm::Blast => [on(0.5, 1.4, 0.4), on(0.0, 0.42, 0.1), on(1.4, 3.6, 1.2)],
        _ => [on(0.05, 1.5, 2.4), 0.0, 0.0],
    }
}

/// Where that is, for `ROWS`, and which side of them: -1 their left, 1 their right, 0 the middle.
fn place_of(p: Part) -> (u16, f32) {
    match p {
        Part::Head => (SKULL, 0.0),
        Part::EyeR => (FACE, 1.0),
        Part::EyeL => (FACE, -1.0),
        Part::Neck => (NECK, 0.0),
        Part::Chest => (CHEST, 0.0),
        Part::Belly => (BELLY, 0.0),
        Part::Hips => (HIPS, 0.0),
        Part::UpArmR => (UPARM, 1.0),
        Part::ForeArmR => (FOREARM, 1.0),
        Part::HandR => (HAND, 1.0),
        Part::UpArmL => (UPARM, -1.0),
        Part::ForeArmL => (FOREARM, -1.0),
        Part::HandL => (HAND, -1.0),
        Part::ThighR => (THIGH, 1.0),
        Part::ShinR => (SHIN, 1.0),
        Part::FootR => (FOOT, 1.0),
        Part::ThighL => (THIGH, -1.0),
        Part::ShinL => (SHIN, -1.0),
        Part::FootL => (FOOT, -1.0),
    }
}

// ------------------------------------------------------------------------------------------ what is remembered

/// A spot on the skin, on a body standing as it was drawn.
#[derive(Clone, Copy, Debug)]
struct Spot {
    bone: B,
    p: Vec3,
    /// away from the body
    n: Vec3,
    /// the middle of the limb at that height
    mid: Vec3,
    limb: bool,
}
/// Round a trunk, a limb or a head, `u` of the way from the middle of the front by way of their own right: where that is
/// on something so wide and so deep, and which way it looks. A quarter of the way round is a side, as a box has it.
fn rim(u: f32, q: &crate::body::shape::Sec) -> (Vec3, Vec3) {
    let (s, c) = (u * TAU).sin_cos();
    let (x, z, n) = if c.abs() >= s.abs() {
        (s / c.abs() * q.hw * 0.92, if c > 0.0 { -q.hf } else { q.hb }, Vec3::new(0.0, 0.0, -c.signum()))
    } else {
        let k = c / s.abs();
        (s.signum() * q.hw, if k > 0.0 { -q.hf * k } else { -q.hb * k }, Vec3::new(s.signum(), 0.0, 0.0))
        };
    (Vec3::new(q.cx + x, q.y, q.cz + z), n)
}
fn spot_on(s: &Shape, part: Part, at: [f32; 2]) -> Spot {
    let v = at[1].clamp(0.0, 1.0);
    let down = |top: f32, rows: f32| top + rows * v;
    let side = place_of(part).1;
    let (bone, q, limb) = match part {
        Part::Head => (B::Head, s.head(down(1.0, 10.0)), false),
        Part::EyeR | Part::EyeL => (B::Head, s.head(9.4), false),
        Part::Neck => (B::Neck, s.neck(down(1.0, 2.5)), false),
        Part::Chest => (B::Chest, s.torso(down(1.0, 5.6)), false),
        Part::Belly => (B::Spine, s.torso(down(8.0, 4.6)), false),
        Part::Hips => (B::Pelvis, s.torso(down(14.0, 4.6)), false),
        Part::UpArmR | Part::UpArmL => (if side > 0.0 { B::UArmR } else { B::UArmL }, s.arm(side, down(2.0, 6.5)), true),
        Part::ForeArmR | Part::ForeArmL => (if side > 0.0 { B::FArmR } else { B::FArmL }, s.arm(side, down(10.5, 8.0)), true),
        Part::HandR | Part::HandL => {
            let q = s.arm_at(side);
            (if side > 0.0 { B::HandR } else { B::HandL }, crate::body::shape::Sec { y: q.wrist - q.hand_len * (0.15 + 0.5 * v), ..s.arm(side, 20.0) }, true)
        }
        Part::ThighR | Part::ThighL => (if side > 0.0 { B::ThighR } else { B::ThighL }, s.leg(side, down(2.0, 9.0)), true),
        Part::ShinR | Part::ShinL => (if side > 0.0 { B::ShinR } else { B::ShinL }, s.leg(side, down(14.0, 9.0)), true),
        Part::FootR | Part::FootL => {
            let (a, q) = (s.leg(side, 24.0), s.leg_at(side));
            let p = Vec3::new(a.cx, q.sole + q.ankle * 0.8, -q.foot_len * 0.30);
            return Spot { bone: if side > 0.0 { B::FootR } else { B::FootL }, p, n: Vec3::Y, mid: Vec3::new(a.cx, q.sole + q.ankle * 0.4, -q.foot_len * 0.30), limb: true };
        }
    };
    let u = match part { Part::EyeR => 0.07, Part::EyeL => 0.93, _ => at[0] };
    let (p, n) = rim(u, &q);
    Spot { bone, p, n, mid: Vec3::new(q.cx, q.y, q.cz), limb }
}

/// Everything they are told to do this instant.
#[derive(Clone, Copy, Debug)]
struct Orders {
    be: Option<(&'static Bear, f32)>,
    /// the arm on the struck side, the other; and since when each has had its order
    arm: [Arm; 2],
    since: [f32; 2],
    leg: [Leg; 2],
    leg_t: f32,
    hop: f32,
    eyes: Eyes,
    eyes_t: f32,
    shake: (f32, f32),
    limb: (f32, f32),
    sway: f32,
    heave: f32,
    deaf: f32,
}
impl Orders {
    const NONE: Orders = Orders { be: None, arm: [Arm::Free; 2], since: [0.0; 2], leg: [Leg::Free; 2], leg_t: 0.0, hop: 0.0, eyes: Eyes::Free, eyes_t: 0.0, shake: (0.0, 0.0), limb: (0.0, 0.0), sway: 0.0, heave: 0.0, deaf: 0.0 };
    /// As they stand `u` seconds into it; none, when it is over.
    fn at(v: &[K], u: f32) -> Option<Orders> {
        let mut o = Orders::NONE;
        for K(t, x) in v.iter().take_while(|k| k.0 <= u) {
            match *x {
                Be(b, k) => o.be = Some((b, k)),
                V::Near(a) => (o.arm[0], o.since[0]) = (a, *t),
                V::Far(a) => (o.arm[1], o.since[1]) = (a, *t),
                Both(a) => (o.arm, o.since) = ([a; 2], [*t; 2]),
                Struck(l) => (o.leg[0], o.leg_t) = (l, *t),
                Hop(hz) => o.hop = hz,
                Look(e) => (o.eyes, o.eyes_t) = (e, *t),
                Shake(hz, k) => o.shake = (hz, k),
                V::Limb(hz, k) => o.limb = (hz, k),
                Sway(k) => o.sway = k,
                Heave(k) => o.heave = k,
                Deaf(k) => o.deaf = k,
                Over => return None,
            }
        }
        Some(o)
    }
}

/// A blow somebody is busy with.
#[derive(Clone, Copy, Debug)]
struct Busy {
    n: u32,
    how: Harm,
    at: u16,
    /// which side of them: -1 left, 1 right
    m: f32,
    /// the way it was going, as they saw it
    dir: Vec3,
    force: f32,
    t: f32,
    v: &'static [K],
    /// how much of it they do, and how much longer it takes them
    much: f32,
    slow: f32,
    /// how long current has hold of them, if that is what it is: in the time of the orders
    grips: f32,
    spot: Spot,
    /// as near to it as the hand from the other side gets, without going through them
    across: Spot,
}
impl Busy {
    /// How far into the orders they are.
    fn u(&self) -> f32 {
        if self.t < 0.3 { self.t } else { 0.3 + (self.t - 0.3) / self.slow }
    }
}

/// An arm with nobody in it: two weights on two strings. World metres.
#[derive(Clone, Copy, Debug, Default)]
struct Flop {
    elbow: Vec3,
    wrist: Vec3,
    /// where they were a moment ago, and the shoulder
    was: [Vec3; 2],
    from: Vec3,
    live: bool,
}
impl Flop {
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, sh: Vec3, long: [f32; 2], front: Vec3, dt: f32, floor: f32, held: Option<(Vec3, f32)>, out: &dyn Fn(Vec3) -> Vec3) {
        let n = (dt * 150.0).ceil().clamp(1.0, 15.0);
        let h = dt / n;
        // (what they are walking with it does not hang back for)
        let along = ((sh - self.from) / n).clamp_length_max(0.06);
        self.from = sh;
        let keep = (-2.6 * h).exp();
        for _ in 0..n as i32 {
            for (p, q) in [&mut self.elbow, &mut self.wrist].into_iter().zip(&mut self.was) {
                let v = (*p - *q - along) * keep + along;
                *q = *p;
                *p += v.clamp_length_max(0.10) + Vec3::NEG_Y * 9.8 * h * h;
            }
            if let Some((at, k)) = held {
                self.wrist = self.wrist.lerp(at, 1.0 - (-h * 40.0 * k).exp());
            }
            for _ in 0..3 {
                self.elbow = sh + (self.elbow - sh).normalize_or(Vec3::NEG_Y) * long[0];
                let d = self.wrist - self.elbow;
                let fix = d * (1.0 - long[1] / d.length().max(1e-4));
                self.elbow = sh + (self.elbow + fix * 0.4 - sh).normalize_or(Vec3::NEG_Y) * long[0];
                self.wrist = self.elbow + (self.wrist - self.elbow).normalize_or(Vec3::NEG_Y) * long[1];
                for p in [&mut self.elbow, &mut self.wrist] {
                    *p = out(*p);
                    p.y = p.y.max(floor);
                }
            }
            // an elbow does not bend backward
            let u = (self.elbow - sh).normalize_or(Vec3::NEG_Y);
            let f = (front - u * front.dot(u)).normalize_or_zero();
            let b = (self.wrist - self.elbow).dot(f);
            if b < 0.0 {
                self.wrist -= f * b;
            }
        }
    }
}

/// What one arm is about.
#[derive(Clone, Copy, Debug)]
struct Side {
    order: Arm,
    /// how far it is rigid; how it is held then
    stiff: Follow<f32>,
    set: Vec3,
    dead: Follow<f32>,
    flop: Flop,
    /// how far the hand is where it was sent; where that is, in the space of the chest
    on: Follow<f32>,
    p: Follow<Vec3>,
    q: Quat,
    bend: Vec3,
    grip: f32,
    /// seconds since it went dead
    numb: f32,
    /// one's own: moved bodily, for want of a shoulder
    slip: Vec3,
}
impl Default for Side {
    fn default() -> Self {
        Side { order: Arm::Free, stiff: Follow::default(), set: Vec3::ZERO, dead: Follow::default(), flop: Flop::default(), on: Follow::default(), p: Follow::default(), q: Quat::IDENTITY, bend: Vec3::Z, grip: 0.0, numb: 0.0, slip: Vec3::ZERO }
    }
}
/// And one leg.
#[derive(Clone, Copy, Debug, Default)]
struct Shank {
    /// how far it does what it is told; where the ankle or the sole is sent, off the hip or off the ground
    on: Follow<f32>,
    p: Follow<Vec3>,
    pitch: Follow<f32>,
    /// no weight on it
    light: Follow<f32>,
}

/// On the way down.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fall {
    pub t: f32,
    /// off the ground first, and how fast, texels a second
    pub up: f32,
    /// how long it takes them to get there
    pub secs: f32,
    /// onto the face
    pub prone: bool,
}

/// What all of it comes to this instant, for the trunk and the legs.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Take {
    /// texels of the design body: hips down; to their right, up, back
    pub drop: f32,
    pub hips: Vec3,
    /// as clips have it: forward, right shoulder back, right side down
    pub tip: [f32; 3],
    pub back: [f32; 3],
    pub head: [f32; 3],
    /// shoulders up, left and right; and forward
    pub shrug: [f32; 2],
    pub round: f32,
    pub toes: f32,
    /// the blow itself, as a turn of the back and of the head
    pub jolt: Vec3,
    pub skull: Vec3,
    /// both feet off the ground
    pub hop: f32,
}

/// All that has to be remembered from one picture to the next.
#[derive(Clone, Debug)]
pub(super) struct Reeling {
    /// is there anything to do at all?
    on: bool,
    clock: f32,
    busy: Option<Busy>,
    orders: Orders,
    woe: Woe,
    /// down, right, back; tip; back; head; shoulders; toes
    be: [Follow<f32>; 16],
    push: Push,
    jolt: Wobble,
    skull: Wobble,
    hips: Wobble,
    lift: (f32, f32),
    /// what the weapon in their hands makes of it
    shove: Wobble,
    twist: Wobble,
    arms: [Side; 2],
    legs: [Shank; 2],
    /// bent, and down at the knees, to get a hand on something low
    stoop: Follow<f32>,
    squat: Follow<f32>,
    /// how they were before it took them off their feet, and whether they were on them when the last blow came
    stood: Stance,
    up: bool,
    pub(super) fall: Option<Fall>,
    pub(super) prone: bool,
    /// getting up again: seconds into it (of a body that is not too heavy for that)
    pub(super) rise: Option<f32>,
    /// has anybody seen them before?
    known: bool,
    /// one's own arms
    own: bool,
    /// the hand that has the grip of a weapon
    main: Option<usize>,
    /// does it take both hands?
    both: bool,
    /// how each hand was closed when they last stood: fingers and thumb
    fist: [[Quat; 2]; 2],
    /// how far each hand was being held out by somebody else (`present`), just now and the time before
    out: [f32; 2],
    held: [f32; 2],
    /// which side they turn away
    shy: f32,
    /// on fire, and minding it
    lit: bool,
    /// awake enough to mind
    minds: Follow<f32>,
    /// for how long the current has had hold of them, if it has and will not let go (`Woe::fit`)
    fitting: f32,
    pub(super) take: Take,
}
impl Default for Reeling {
    fn default() -> Self {
        Reeling {
            on: false, clock: 0.0, busy: None, orders: Orders::NONE, woe: Woe::default(), be: [Follow::default(); 16], push: push(Harm::Blunt), jolt: Wobble::default(), skull: Wobble::default(), hips: Wobble::default(), lift: (9.0, 0.0),
            shove: Wobble::default(), twist: Wobble::default(), arms: [Side::default(); 2], legs: [Shank::default(); 2], stoop: Follow::default(), squat: Follow::default(), stood: Stance::Stand, up: true, fall: None, prone: false, rise: None, known: false, own: false, main: None, both: false, fist: [[Quat::IDENTITY; 2]; 2], out: [0.0; 2], held: [0.0; 2], shy: 1.0, lit: false, minds: Follow::at(1.0), fitting: 0.0, take: Take::default(),
        }
    }
}

// ------------------------------------------------------------------------------------------ carrying it out

/// Uneven shaking, so many times a second: about -1 .. 1, everything in a time of its own.
fn jit(t: f32, hz: f32, k: f32) -> f32 {
    let w = hz * TAU;
    ((t * w + k * 1.7).sin() + 0.6 * (t * w * 1.37 + k * 2.9).sin()) * 0.7
}
/// There and gone again, now and then.
fn fits(t: f32, k: f32) -> f32 {
    (((t * 5.3 + k * 2.1).sin() + (t * 3.1 + k).sin()) * 0.9 - 0.35).clamp(0.0, 1.0)
}
fn v3(a: [f32; 3]) -> Vec3 {
    Vec3::from(a)
}

impl Reeling {
    /// Is there a blow so fresh that nobody else need say what it does?
    pub(super) fn has(&self) -> bool {
        self.busy.is_some_and(|b| b.t < 0.6)
    }
    /// Takes note of how their hands are closed, for when they are thrown down with something in them.
    pub(super) fn closed(&mut self, pose: &Pose) {
        self.fist = [-1.0f32, 1.0].map(|side| [4, 5].map(|n| pose.rot[B::arm(side)[n].i()]));
    }
    fn side(&self) -> f32 {
        self.busy.map_or(1.0, |b| b.m)
    }
    /// The leg that will not carry them, if there is one.
    pub(super) fn bad_leg(&self) -> Option<usize> {
        let l = self.woe.limp;
        if l[2].max(l[3]) > 0.25 {
            return Some((l[3] > l[2]) as usize);
        }
        self.busy.filter(|b| b.at & LEG != 0 && b.t < 9.0).map(|b| (b.m > 0.0) as usize)
    }
    /// How far a leg is off the ground, or has at least nothing on it.
    pub(super) fn loose(&self, i: usize) -> f32 {
        self.legs[i].light.x.clamp(0.0, 1.0)
    }
    /// Bent to reach something low: degrees, and texels at the knees.
    fn low(&self) -> (f32, f32) {
        (self.stoop.x.max(0.0), self.squat.x.max(0.0))
    }
    /// How far an arm is spoken for.
    pub(super) fn taken(&self, i: usize) -> f32 {
        let a = &self.arms[i];
        a.stiff.x.max(a.dead.x).max(a.on.x).clamp(0.0, 1.0)
    }
}

impl Animator {
    /// A blow arrives.
    fn struck(&mut self, r: &Reel, d: &Drive) {
        let (at, side) = place_of(r.part);
        let dir = (Quat::from_rotation_y(-d.yaw) * r.dir).normalize_or(Vec3::Z);
        let turn = (r.at[0] * TAU).sin_cos();
        let m = if side != 0.0 { side } else if turn.0.abs() > 0.14 { turn.0.signum() } else if r.n % 2 == 1 { 1.0 } else { -1.0 };
        // (what fills the whole street has no side of its own but the one it comes from)
        let behind = if matches!(r.how, Harm::Force | Harm::Blast) || at & (ARM | LEG) != 0 { dir.z < -0.3 } else { turn.1 < -0.2 };
        let v = ROWS.iter().find(|q| q.how >> r.how as u32 & 1 == 1 && q.at & at != 0 && q.side & if behind { B_ } else { F } != 0).map_or(&[][..], |q| q.v);
        // (an arm keeps most of it to itself, and a leg kicks out before it folds)
        let grips = if at & LEG != 0 { 0.48 } else if at & ARM != 0 { 0.0 } else { 0.95 };
        let (v, grips) = d.make.and_then(|m| IRON.iter().find(|q| q.who >> m.class as u8 & 1 == 1 && q.how >> r.how as u32 & 1 == 1 && q.at & at != 0)).map_or((v, grips), |q| (q.v, q.grips));
        let f = r.force.clamp(0.0, 1.4);
        let much = (0.40 + 0.65 * f).min(1.25);
        let much = match r.how { Harm::Shock => much.max(0.95), Harm::Heavy | Harm::Shot => much * 1.2, _ => much };
        let spot = spot_on(&self.shape, r.part, r.at);
        let round = if (0.12..0.5).contains(&r.at[0]) { 0.12 } else if (0.5..0.88).contains(&r.at[0]) { 0.88 } else { r.at[0] };
        let across = if at & TRUNK != 0 { spot_on(&self.shape, r.part, [round, r.at[1]]) } else { spot };
        let k = f.max(0.05).powf(0.7);
        let (hip, neck) = (self.rest.at(B::Pelvis), self.rest.at(B::Neck));
        let up = !is_special(self.last_special) || self.special.x < 0.5;
        let st = &mut self.reels;
        st.up = up;
        st.busy = Some(Busy { n: r.n, how: r.how, at, m, dir, force: f, t: r.t.max(0.0), v, much, slow: 0.55 + 0.65 * f, grips, spot, across });
        if r.t > 0.35 {
            return;
        }
        // ---- the blow itself: a push at that height turns the back about the hips, and a head about the neck
        self.clutch = None;
        (self.spine_w, self.head_w) = (Wobble::default(), Wobble::default());
        let q = push(r.how);
        let to = |x: f32| x * q.hz * TAU / 0.60;
        let (own, far) = if at & ARM != 0 { (self.rest.at(if m > 0.0 { B::UArmR } else { B::UArmL }), 0.75) } else if at & LEG != 0 { (spot.p, 0.30) } else if at & (HEAD | NECK) != 0 { (spot.p, 0.40) } else { (spot.p, 1.0) };
        let tall = (self.shape.shoulder - hip.y).max(1.0);
        let mut t = ((own - hip) / tall).cross(dir) * far;
        t.y *= 2.0;
        let st = &mut self.reels;
        st.jolt.kick(t.clamp_length_max(1.4) * to(q.back.to_radians()) * k);
        if at & (HEAD | NECK) != 0 {
            let mut t = ((spot.p - neck) / (self.shape.head_h * 0.6)).cross(dir);
            t.y *= 1.6;
            st.skull.kick(t.clamp_length_max(1.6) * to(q.head.to_radians()) * k * 1.25);
        } else {
            // the head stays where it was, and is fetched after
            st.skull.kick(-t.clamp_length_max(1.2) * to(q.head.to_radians()) * k * 0.7);
        }
        st.hips.kick(Vec3::new(dir.x, 0.0, dir.z) * to(q.hips) * k);
        if q.lift > 0.0 && f > 0.3 {
            st.lift = (0.0, q.lift * k);
        }
        // the weapon goes with whatever it is held by
        let grip = if at & ARM != 0 { 2.4 } else if at & LEG != 0 { 0.4 } else { 1.0 };
        let hard = (q.back / 20.0).clamp(0.25, 1.4) * k * grip;
        st.shove.kick((Vec3::new(dir.x, dir.y * 0.4, dir.z) * 0.10 + Vec3::NEG_Y * if at & ARM != 0 { 0.07 } else { 0.01 }) * hard * 30.0);
        st.twist.kick(Vec3::new(-0.16 * (at & ARM != 0) as i32 as f32 + dir.z * 0.10, -dir.x * 0.20 - m * 0.06, m * 0.08) * hard * 30.0);
        st.push = q;
    }

    /// Hears of the latest blow and works out what everything comes to this instant. Gives back what they are doing, as
    /// far as the body will still do it.
    pub(super) fn reeling<'a>(&mut self, dt: f32, d: &Drive<'a>) -> Drive<'a> {
        let mut e = Drive { ..*d };
        self.reels.clock += dt;
        self.reels.held = std::mem::take(&mut self.reels.out);
        if !self.reels.known {
            // whoever is on the ground when they first come into sight has been there for a while
            self.reels.known = true;
            if d.stance == Stance::Down && d.reel.is_none_or(|r| r.t > 0.8) {
                (self.special, self.last_special) = (Follow::at(1.0), Stance::Down);
            }
        }
        let fresh = d.reel.filter(|r| self.reels.busy.is_none_or(|b| b.n != r.n));
        // (nothing to be done for whoever is well, or has been lying there for a while)
        let down = d.stance == Stance::Down;
        let quiet = if down { self.special.x > 0.98 && self.reels.fall.is_none_or(|f| f.t > f.secs + 2.0) } else { self.last_special != Stance::Down || self.special.x < 0.5 || is_special(d.stance) };
        if fresh.is_none() && !self.reels.on && !d.woe.any() && d.shock < 0.02 && quiet {
            if !down {
                self.reels.stood = d.stance;
                self.reels.fall = None;
            }
            return e;
        }
        if let Some(r) = &fresh {
            self.struck(r, d);
        } else if d.reel.is_none() {
            self.reels.busy = None;
        } else if let Some(b) = &mut self.reels.busy {
            b.t += dt;
        }
        let work = [0, 1].map(|i| self.act_w > 0.3 && self.act.clip().is_some_and(|c| !self.track(c, i, false).is_empty()));
        let doing = |i: usize| work[i];
        let st = &mut self.reels;
        let t = st.clock;
        let k = self.shape.s;
        (st.on, st.own, st.woe) = (true, d.view.is_some(), d.woe);
        let speed = Vec3::new(d.vel.x, 0.0, d.vel.z).length();
        let minds = st.minds.to((!d.signs.dead && d.signs.dazed < 0.86) as i32 as f32, 0.08, dt).clamp(0.0, 1.0);
        // (while it has hold of them it is over and over again, now to the one side and now to the other)
        st.fitting = if d.woe.fit > 0.0 { st.fitting + dt } else { 0.0 };
        let held = d.make.filter(|_| st.fitting > 0.0).and_then(seizure);
        let rounds = held.map_or(0.0, |(_, long)| st.fitting * THROES / long);
        let m = if held.is_none() { st.side() } else if rounds as i32 % 2 == 0 { 1.0 } else { -1.0 };
        let since = st.busy.map_or(99.0, |b| b.t);
        let read = match held { Some((v, long)) => Orders::at(v, rounds.fract() * long), None => st.busy.and_then(|b| Orders::at(b.v, b.u())) };
        let idle = read.is_none();
        let mut o = read.unwrap_or(Orders::NONE);
        let much = if held.is_some() { 0.9 + 0.3 * d.woe.fit } else { st.busy.map_or(1.0, |b| b.much) };

        // ---- on their feet, or off them. Whoever has current in them cannot fall: every string is pulled at once;
        // and a leg kicks out before it folds
        let seized = st.busy.is_some_and(|b| b.how == Harm::Shock && b.u() < b.grips);
        if seized && st.up && !is_special(st.stood) && matches!(d.stance, Stance::Down | Stance::Kneel) {
            e.stance = st.stood;
        } else if d.stance != Stance::Down {
            st.stood = d.stance;
        }
        if e.stance == Stance::Down {
            if st.fall.is_none() && self.special.x < 0.3 {
                let b = st.busy.filter(|b| b.t < 2.4);
                let dir = b.map_or(Vec3::Z, |b| b.dir);
                let up = b.filter(|b| throws(b.how, b.at, b.force) && b.t < 0.5).map_or(0.0, |b| (30.0 + 48.0 * b.force) * k);
                let secs = if up > 0.0 { (up + (up * up + 2.0 * 313.6 * 21.0 * k).sqrt()) / 313.6 } else { 0.78 };
                st.fall = Some(Fall { t: 0.0, up, secs, prone: dir.z < -0.35 });
                st.prone = dir.z < -0.35 && d.seat < 0.2;
            }
            if let Some(f) = &mut st.fall {
                f.t += dt;
            }
        } else {
            st.fall = None;
        }
        // and up again by way of the knees
        if is_special(e.stance) {
            st.rise = None;
        } else if st.rise.is_none() && self.last_special == Stance::Down && self.special.x > 0.6 {
            st.rise = Some(0.0);
        }
        let heavy = if d.make.is_some_and(|m| m.class == Class::Labor) { 1.9 } else { 1.0 };
        st.rise = st.rise.map(|r| r + dt / heavy).filter(|r| *r < RISES);
        let lying = matches!(e.stance, Stance::Lie | Stance::Side | Stance::Down);
        let falling = st.fall.is_some_and(|f| f.t < f.secs + 0.25);

        // ---- the hands: which of them can be spared for it
        let near = (m > 0.0) as usize;
        let main = d.arm.map(grips);
        (st.main, st.both) = (main, d.arm.is_some_and(|g| !matches!(g.piece.class.hold(), bloom_arms::Hold::Pistol | bloom_arms::Hold::Fist | bloom_arms::Hold::Lash)));
        for i in 0..2 {
            // a limb that has gone dead is as good as a hurt one, for whatever goes by that
            if main != Some(i) {
                e.hurt[2 + i] = e.hurt[2 + i].max(d.woe.limp[i]);
            }
            e.hurt[4 + i] = e.hurt[4 + i].max(0.85 * d.woe.limp[2 + i]);
        }
        let mut arm = [Arm::Free; 2];
        (arm[near], arm[1 - near]) = (o.arm[0], o.arm[1]);
        let rigid = arm.map(|a| matches!(a, Arm::Stiff(..)));
        let hangs = matches!(e.stance, Stance::Climb | Stance::Hang | Stance::Held | Stance::Crawl | Stance::Swim | Stance::Haul | Stance::Trot | Stance::Head);
        let tied = matches!(e.stance, Stance::Hang | Stance::Held);
        let two = d.arm.is_some_and(|g| matches!(g.what, wield::Do::Load | wield::Do::Clear | wield::Do::Fire | wield::Do::Swing(_) | wield::Do::Block | wield::Do::Draw | wield::Do::Stow) || g.what == wield::Do::Aim && since > 1.4);
        let spare = [0, 1].map(|i| main != Some(i) && !(two && main.is_some()) && d.hold[i] == 0 && d.hurt[2 + i] < 0.97 && !hangs && !(doing(i) && since > 0.5));
        // (a lick of flame goes out by itself; and the first thing anybody does is what they do about the blow)
        st.lit = d.woe.alight > if st.lit { 0.08 } else { 0.20 } && minds > 0.5 && since > 0.32;
        if st.lit {
            // off, off, off
            arm = [Arm::On(Touch { off: 0.0, along: 0.0, hz: 3.4, lift: 6.0, grip: 0.0 }); 2];
            (o.eyes, o.be, o.sway, o.hop) = (Eyes::Free, Some((&WRITHING, 0.45)), 10.0, 0.0);
            o.leg = [Leg::Dance, Leg::Free];
        } else if idle {
            if d.woe.acid > 0.12 && st.busy.is_some_and(|b| b.how == Harm::Acid) {
                (arm[near], arm[1 - near]) = if (t * 0.5).fract() < 0.3 { (Arm::At(&FLICK), CLAW) } else { (CLAW, Arm::Free) };
                (o.be, o.eyes) = (Some((&WRITHING, 0.8)), Place);
            } else if d.woe.chill > 0.22 {
                arm = [Arm::At(&HUGGED), Arm::At(&HUGGING)];
            } else if d.woe.ring > 0.25 && (t * 0.17).fract() < 0.45 {
                // (it will not stop: a hand to the ear, and a shake of the head)
                arm[near] = Arm::At(&EARS);
                o.deaf = o.deaf.max(0.5 * d.woe.ring);
            }
        }
        let wary = (d.woe.cringe * 1.15 - 0.1).clamp(0.0, 1.0) * minds;
        if wary < 0.02 {
            st.shy = if self.shift_goal > 0.0 { 1.0 } else { -1.0 };
        }
        if wary > 0.22 && idle && !lying {
            arm = [Arm::At(&GUARD); 2];
            arm[near] = Arm::At(&WARD);
        }
        // an arm that is not one's own any more hangs, and the other hand sees to it
        for i in 0..2 {
            let (limp, a) = (d.woe.limp[i], &mut st.arms[i]);
            let dead = limp > if a.numb > 0.0 { 0.40 } else { 0.58 } && !rigid[i] && main != Some(i);
            if dead {
                a.numb = a.numb.max(0.0) + dt;
                arm[i] = Arm::Dead;
            } else if a.numb > 0.0 {
                a.numb = -3.2;
            } else if a.numb < 0.0 {
                // feeling comes back: shaken out, and the fingers tried one after another
                a.numb = (a.numb + dt).min(0.0);
                if idle && spare[i] {
                    arm[i] = Arm::At(if a.numb < -2.2 { &FLAP } else { &FLEXED });
                    o.eyes = if i == near { NearHand } else { FarHand };
                }
            }
        }
        for i in 0..2 {
            let n = st.arms[i].numb;
            if n > 0.0 && st.arms[1 - i].numb <= 0.0 && minds > 0.5 && !lying && speed < 2.6 {
                // (one that is broken is not coming back: one looks at it for a while, and after that once in a minute)
                let late = (n - 8.0).max(0.0) % 60.0;
                let round = if d.make.is_none() { n % 8.0 } else if n < 8.0 { n } else if late > 52.0 { late - 52.0 } else { 8.0 };
                let used = if d.make.is_some() && round >= 8.0 { 0.3 } else { 1.0 };
                if n > 0.38 && spare[1 - i] {
                    arm[1 - i] = if round < 5.2 { Arm::Lift } else { Arm::Free };
                }
                if idle || since > 0.6 {
                    o.be = Some((&NUMBED, if n > 0.3 { used } else { 0.4 }));
                    // (the bearing is written for the side that was struck)
                    if i != near {
                        o.be = Some((&NUMBED, 0.35));
                    }
                }
                if n > 0.25 && round < 4.4 {
                    o.eyes = if i == near { NearHand } else { FarHand };
                }
            }
        }
        // what the one cannot do, the other does
        for i in 0..2 {
            if !spare[i] && matches!(arm[i], Arm::On(_)) && spare[1 - i] && matches!(arm[1 - i], Arm::Free | Arm::At(_)) {
                arm[1 - i] = arm[i];
            }
        }
        if st.rise.is_some_and(|r| r < 0.55) && speed < 1.5 {
            // pushed off the ground with both hands
            arm = arm.map(|a| if a == Arm::Dead { a } else { Arm::At(&PROP) });
        }
        for i in 0..2 {
            let quick = matches!(arm[i], Arm::Stiff(..) | Arm::Flung | Arm::Dead);
            let runs = speed > 2.4 && match arm[i] { Arm::At(h) => *h == BALANCE || *h == FLAIL, _ => false } || speed > 1.0 && matches!(arm[i], Arm::On(_)) && !st.lit && st.busy.is_some_and(|b| b.at & (SHIN | FOOT) != 0 || b.at == THIGH && speed > 2.4);
            if main == Some(i) || tied || hangs && !quick || !quick && (!spare[i] || minds < 0.4) || runs {
                arm[i] = Arm::Free;
            }
            if falling && arm[i] != Arm::Free || falling && main != Some(i) && d.hold[i] == 0 {
                // nobody has a hand to spare on the way down
                arm[i] = Arm::Flung;
            }
            if minds < 0.4 && !lying && main != Some(i) && !tied {
                arm[i] = Arm::Dead;
            }
            // (nobody can tell an arm anything that is not there)
            if !self.plan.there[i] || self.plan.way == Way::Head {
                arm[i] = Arm::Free;
            }
            st.arms[i].order = arm[i];
        }
        if idle && !st.lit {
            o.leg = [Leg::Free; 2];
        }

        // ---- the trunk
        let mut want = [0.0f32; 16];
        {
            let sat = matches!(e.stance, Stance::Sit | Stance::Floor);
            let kneels = e.stance == Stance::Kneel;
            let going = ease(speed / 1.6);
            let hips = if sat || kneels { 0.0 } else { 1.0 - 0.6 * going };
            let tip = if sat { 0.3 } else if kneels { 0.75 } else { 1.0 - 0.55 * going };
            let back = if sat { 0.8 } else { 1.0 - 0.25 * going };
            let mut add = |b: &Bear, k: f32, m: f32| {
                let v = [b.hips[0] * hips, b.hips[1] * m * hips, b.hips[2] * hips, b.tip[0] * tip, b.tip[1] * m * tip, b.tip[2] * m * tip, b.back[0] * back, b.back[1] * m * back, b.back[2] * m * back, b.head[0], b.head[1] * m, b.head[2] * m, b.shrug[(m > 0.0) as usize], b.shrug[(m < 0.0) as usize], b.shrug[2], b.toes * hips];
                for (w, v) in want.iter_mut().zip(v) {
                    *w += v * k;
                }
            };
            if !st.own && !lying {
                // (whoever is in the middle of something straightens up for it as soon as they can)
                let busy = (d.arm.is_some_and(|g| g.what.raised()) || doing(0) || doing(1)) && since > 0.8 && !matches!(e.stance, Stance::Kneel);
                if let Some((b, k)) = o.be {
                    add(b, k * much * if busy { 0.5 } else { 1.0 }, m);
                }
                if idle && d.woe.chill > 0.05 {
                    add(&HUDDLED, d.woe.chill, 1.0);
                }
                if wary > 0.01 {
                    add(&CRINGING, wary, st.shy);
                }
            }
            // (current asks nobody, not even the dead)
            let will = if seized || held.is_some() { 1.0 } else { minds };
            for w in &mut want {
                *w *= will;
            }
            want[6] = want[6].clamp(-44.0, (74.0 - want[3].max(0.0)).max(20.0));
            want[9] = want[9].clamp(-46.0, 48.0);
        }
        let half = if since < 0.14 { 0.024 } else if since < 0.7 { 0.065 } else { 0.13 };
        for (f, w) in st.be.iter_mut().zip(want) {
            f.to(w, half, dt);
        }
        let x = st.be.map(|f| f.x);
        let mut g = Take { drop: x[0], hips: Vec3::new(x[1], 0.0, -x[2]), tip: [x[3], x[4], x[5]], back: [x[6], x[7], x[8]], head: [x[9], x[10], x[11]], shrug: [x[12], x[13]], round: x[14], toes: x[15].clamp(0.0, 1.3), ..Default::default() };
        let (hz, damp) = (st.push.hz, st.push.damp);
        g.jolt = st.jolt.step(hz, damp, dt);
        g.skull = st.skull.step(hz * 1.15, damp * 0.95, dt);
        g.hips += st.hips.step(hz * 0.8, damp + 0.1, dt);
        st.shove.step(3.6, 0.46, dt);
        st.twist.step(3.2, 0.42, dt);
        if st.lift.0 < 1.0 {
            st.lift.0 += dt / 0.24;
            let u = st.lift.0.min(1.0);
            g.hop += 4.0 * u * (1.0 - u) * st.lift.1 * k;
        }
        // on one leg
        if o.hop > 0.0 && speed < 0.8 && !lying {
            let p = (since * o.hop).fract();
            if p < 0.52 {
                let q = p / 0.52;
                g.hop += 4.0 * q * (1.0 - q) * 2.6 * k;
            } else {
                g.drop += 1.7 * (PI * (p - 0.52) / 0.48).sin();
            }
        }
        // shaking: what they are told to do, what is left of the current, cold, dread
        let left = d.shock * d.shock * 5.0 * if seized || held.is_some() { 1.0 } else { 0.35 + 0.65 * fits(t, 0.0) };
        let (hz, deg) = [o.shake, (11.0, left * 0.8 * (since > 0.1) as i32 as f32), (9.0, 2.0 * d.woe.chill * minds), (10.0, 0.9 * wary)].into_iter().fold((9.0f32, 0.0f32), |a, b| if b.1 > a.1 { b } else { a });
        if deg > 0.01 {
            for n in 0..3 {
                let j = |k: f32| jit(t, hz, k + n as f32 * 5.0) * deg;
                g.tip[n] += j(0.0) * 0.22;
                g.back[n] += j(1.0) * 0.55;
                g.head[n] += j(2.0) * 0.85;
            }
            g.drop += jit(t, hz, 9.0) * deg * 0.05;
            g.shrug[0] += jit(t, hz, 11.0) * deg * 0.5;
            g.shrug[1] += jit(t, hz, 13.0) * deg * 0.5;
        }
        let sway = (o.sway + 3.0 * d.woe.ring) * minds;
        if sway > 0.01 {
            g.back[2] += sway * (t * 2.1).sin();
            g.back[0] += sway * 0.45 * (t * 1.37).sin();
            g.hips.x += sway * 0.16 * (t * 2.1 + 0.5).sin();
            g.head[2] += sway * 0.9 * (t * 2.1 - 1.0).sin();
        }
        if st.lit {
            // round and round, as if it could be got away from
            let (a, b) = ((t * 1.55 * TAU).sin(), (t * 2.4 * TAU).sin());
            g.tip[1] += 9.0 * a;
            g.back[1] += 22.0 * a;
            g.back[0] += 9.0 * b;
            g.head[1] -= 20.0 * a;
            g.head[0] -= 8.0 + 8.0 * b;
        }
        if o.heave > 0.0 {
            let h = (t * 1.2 * TAU).sin() * o.heave;
            g.back[0] += 3.6 * h;
            g.head[0] -= 2.6 * h;
            g.shrug = g.shrug.map(|s| s + 4.0 * h.max(0.0));
        }
        if o.deaf > 0.0 {
            g.head[1] += 17.0 * o.deaf * (t * 2.3 * TAU).sin() * ((t * 1.1).sin() > -0.3) as i32 as f32;
        }
        if let Some(r) = st.rise {
            let low = 1.0 - ease((r - 0.30) / (RISES - 0.30));
            g.drop += 13.0 * low;
            g.tip[0] += 22.0 * low;
            g.back[0] += 30.0 * low;
            g.head[0] -= 16.0 * low;
        }
        let (bow, dip) = st.low();
        g.back[0] += bow * 0.65;
        g.tip[0] += bow * 0.35;
        g.drop += dip / k;
        if st.own {
            g = Take::default();
        }
        st.take = g;

        // ---- the eyes
        let place = |b: &Busy, fr: &Frames, rest: &Rest| fr.skin(rest, b.spot.bone.i()).transform_point3(b.spot.p);
        let hand = |i: usize| Vec3::from(self.frames.0[B::arm(i as f32 * 2.0 - 1.0)[3].i()].translation);
        let (h, st) = (self.shape.h, &mut self.reels);
        // (a look at it, and then up again, to see whether there is more to come)
        let long = st.busy.is_some_and(|b| b.u() - o.eyes_t > 1.15) && !idle;
        let look = match (o.eyes, &st.busy) {
            (Eyes::Free, _) => None,
            (Place, _) if long => None,
            (Place, Some(b)) => Some(place(b, &self.frames, &self.rest)),
            (NearHand, _) => Some(hand(near)),
            (FarHand, _) => Some(hand(1 - near)),
            (Eyes::Up, _) => Some(Vec3::new(0.0, h * 1.5, -h * 0.5)),
            (Eyes::Down, _) => Some(Vec3::new(0.0, h * 0.3, -h * 0.45)),
            (Behind, _) => Some(Vec3::new(m * h * 0.9, h * 0.5, h * 0.55)),
            _ => None,
        };
        if let Some(p) = look.filter(|_| minds > 0.5 && !st.own) {
            // (the eyes do most of it: a head that size hides everything when it is let down)
            let p = if matches!(o.eyes, Eyes::Up | Behind) { p } else { p.lerp(Vec3::new(p.x * 0.6, h * 0.76, -h * 0.62), 0.42) };
            e.gaze = Some(d.pos + Quat::from_rotation_y(d.yaw) * p / 32.0);
        }

        // ---- the face goes with it at once, whatever anybody has been told
        let s = &mut e.signs;
        if let Some(b) = st.busy.filter(|b| b.how == Harm::Shock && !d.signs.dead) {
            let on = if d.make.is_some() { b.grips } else if b.at & (ARM | LEG) != 0 { 0.62 } else { 0.95 };
            s.current = s.current.max((1.0 - ((b.u() - on) / 0.5).max(0.0)).clamp(0.0, 1.0) * if b.at & (ARM | LEG) != 0 { 0.8 } else { 1.0 });
        }
        if held.is_some() {
            s.current = 1.0;
        }
        if !d.signs.dead {
            s.burning = s.burning.max((d.woe.alight * 1.6).min(1.0));
            s.dread = s.dread.max(wary);
            if let Some(b) = st.busy.filter(|_| !idle) {
                let [w, g, z] = mien(&b);
                let k = (0.55 + 0.75 * b.force).min(1.0) * minds;
                (s.wince, s.gasp, s.stun) = (s.wince.max(w * k), s.gasp.max(g * k), s.stun.max(z * k));
            }
        }

        st.orders = o;
        // ---- and is that all?
        let still = st.be.iter().all(|f| f.x.abs() < 0.05) && [&st.jolt, &st.skull, &st.hips, &st.shove, &st.twist].iter().all(|w| w.x.length() < 0.004 && w.v.length() < 0.05) && [0, 1].iter().all(|i| st.taken(*i) < 0.01 && st.legs[*i].on.x < 0.01);
        if idle && still && !d.woe.any() && d.shock < 0.02 && st.fall.is_none_or(|f| f.t > f.secs + 2.0) && st.rise.is_none() && st.stoop.x.abs() < 0.05 && !(0.01..0.99).contains(&minds) {
            st.on = false;
            st.take = Take::default();
        }
        e
    }

    /// Where a hand that was to hold something out may put it, and how far it is still up to that.
    pub(super) fn spared(&mut self, i: usize, p: Vec3, w: f32) -> (Vec3, f32) {
        self.reels.out[i] = w;
        let st = &self.reels;
        if !st.on {
            return (p, w);
        }
        let (push, _) = self.weapon_jolt();
        (p + push * self.arm_len(i as f32 * 2.0 - 1.0), w * (1.0 - st.taken(i)))
    }

    /// What it makes of a weapon that is being held: by how much it is shoved, in lengths of the arm, and turned. To be
    /// added when the place for the weapon is settled and before the hands are brought to it, so that the fists stay
    /// where they are on it.
    pub(super) fn weapon_jolt(&self) -> (Vec3, Quat) {
        let st = &self.reels;
        if !st.on {
            return (Vec3::ZERO, Quat::IDENTITY);
        }
        let t = st.clock;
        // (one's own is at the end of one's nose, and has to be seen to be struck)
        let near: f32 = if st.own { 2.3 } else { 1.0 };
        let mut p = st.shove.x * near;
        let mut v = st.twist.x * near;
        let o = &st.orders;
        // the hands shake, and it with them
        let deg = (o.shake.1 * 0.8 + o.limb.1 * 0.5).max(2.4 * st.woe.chill).max(1.2 * st.woe.cringe);
        let hz = if o.shake.0 > 0.0 { o.shake.0 } else if o.limb.0 > 0.0 { o.limb.0 } else { 9.0 };
        if deg > 0.01 {
            p += Vec3::new(jit(t, hz, 1.0), jit(t, hz, 2.0), jit(t, hz, 3.0)) * deg * 0.0035 * near;
            v += Vec3::new(jit(t, hz, 4.0), jit(t, hz, 5.0), jit(t, hz, 6.0)) * deg.to_radians() * 0.7 * near.min(1.6);
        }
        // current closes every fist there is and draws it in
        if let Some(b) = st.busy.filter(|b| b.how == Harm::Shock && b.at & LEG == 0) {
            let has = ease(b.t / 0.05) * (1.0 - ease((b.u() - if self.works.is_some() { b.grips.max(0.35) } else if b.at & ARM != 0 { 0.62 } else { 0.95 }) / 0.10));
            p += Vec3::new(0.0, 0.05, 0.12) * has;
            v += Vec3::new(0.30, 0.0, b.m * -0.10) * has;
        }
        // with one hand gone from it, what was made for two hangs from the other
        if let Some(i) = st.main.filter(|_| st.both) {
            let gone = st.taken(1 - i);
            p.y -= 0.03 * gone;
            v.x -= 0.13 * gone;
        }
        // an arm that is going dead lets it down
        let sag = st.main.map_or(0.0, |i| ease((st.woe.limp[i] - 0.25) / 0.7) + 0.2 * ease((st.woe.limp[1 - i] - 0.25) / 0.7)).min(1.0);
        p += Vec3::new(0.0, -0.42, 0.10) * sag;
        v.x -= 0.75 * sag;
        (p, Quat::from_scaled_axis(v))
    }
}

impl Animator {
    /// Climbing, swimming, falling, hanging there, on all fours: the back and the head take it all the same.
    pub(super) fn jarred(&self, q: &mut Pose, st: Stance) {
        if !self.reels.on || !matches!(st, Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang | Stance::Held | Stance::Crawl | Stance::Haul | Stance::Trot) {
            return;
        }
        let g = &self.reels.take;
        let k = if matches!(st, Stance::Crawl | Stance::Haul | Stance::Trot) { 0.18 } else { 0.32 };
        for b in [B::Spine, B::Chest] {
            q.rot[b.i()] = Quat::from_scaled_axis(g.jolt * 0.42) * q.rot[b.i()] * euler(g.back.map(|v| v * k));
        }
        for b in [B::Neck, B::Head] {
            q.rot[b.i()] = q.rot[b.i()] * Quat::from_scaled_axis(g.skull * 0.5) * euler(g.head.map(|v| v * 0.35));
        }
    }

    // ------------------------------------------------------------------------------------ legs

    /// What a leg does instead of carrying them: given and taken back are where the sole goes, how it is tipped and which
    /// way the knee looks.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reel_leg(&mut self, dt: f32, i: usize, hip: Vec3, ground: f32, still: f32, sole: &mut Vec3, pitch: &mut f32, knee: &mut Vec3) {
        if !self.reels.on {
            return;
        }
        let s = &self.shape;
        let k = s.s;
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let long = (self.rest.at(B::leg(side)[0]) - self.rest.at(B::leg(side)[2])).length();
        let st = &mut self.reels;
        let near = (st.side() > 0.0) as usize;
        let (order, limb, t) = (st.orders.leg[(i != near) as usize], st.orders.limb, st.clock);
        let since = st.busy.map_or(9.0, |b| b.u() - st.orders.leg_t);
        let dir = st.busy.map_or(Vec3::Z, |b| Vec3::new(b.dir.x, 0.0, b.dir.z));
        let much = st.busy.map_or(1.0, |b| b.much);
        // (whoever is walking has no legs to spare for this)
        let order = if still < 0.55 { Leg::Free } else { order };
        let order = if order == Leg::Free && st.woe.limp[2 + i] > 0.45 { if still < 0.55 { Leg::Drag } else { Leg::Light } } else { order };
        // where, how it is tipped, which way the knee looks, how much weight is off it, and how fast it gets there
        let there = |to: Vec3| to - *sole;
        let (to, tip, bend, light, on, half): (Vec3, f32, Vec3, f32, f32, f32) = match order {
            Leg::Free => (st.legs[i].p.x, 0.0, Vec3::ZERO, 0.0, 0.0, 0.07),
            Leg::Kick => {
                let j = if limb.1 > 0.0 { limb.1 * 0.012 } else { 0.0 };
                let d = Vec3::new(side * 0.16 + jit(t, limb.0, 1.0) * j, -0.52 + jit(t, limb.0, 2.0) * j, -0.84).normalize();
                (there(hip + d * long * 0.985 - Vec3::Y * s.leg_at(side).ankle), 0.55, Vec3::new(side * 0.1, 0.6, -0.8), 1.0, 1.0, 0.022)
            }
            Leg::Swept => {
                let u = (since / 0.30).clamp(0.0, 1.0);
                (dir * 9.0 * k * much * (1.0 - ease(u) * 0.5) + Vec3::Y * 3.4 * k * (PI * u).sin(), 0.6, Vec3::ZERO, 0.8, 1.0, 0.024)
            }
            Leg::Up => (there(Vec3::new(side * 1.6 * k, hip.y - 7.4 * k, -8.6 * k)), 0.35, Vec3::new(side * 0.30, 1.0, -0.8), 1.0, 1.0, 0.06),
            Leg::Light => (Vec3::new(side * 0.5, 0.0, -1.4) * k, 0.50, Vec3::new(side * 0.25, 0.0, -0.4), 0.85, 1.0, 0.09),
            Leg::Drag => (Vec3::new(side * 1.0 * k, (ground - sole.y).min(0.0) * 0.85, 3.0 * k), 0.62, Vec3::new(side * 0.5, 0.0, 0.0), 0.5, 1.0, 0.05),
            Leg::Give => (Vec3::ZERO, 0.35, Vec3::new(-side * 0.55, 0.0, -0.3), 0.6, 1.0, 0.05),
            Leg::Snatch => {
                let u = (since / 0.26).clamp(0.0, 1.0);
                (Vec3::new(side * 0.8, 8.5 * (PI * u).sin(), -1.5) * k * much.max(0.6), 0.5, Vec3::new(side * 0.4, 0.3, -0.6), 1.0, 1.0, 0.024)
            }
            Leg::Dance => (Vec3::Y * 2.8 * k * ((t * 4.4 + i as f32 * 0.5) * TAU).sin().max(0.0), 0.65, Vec3::ZERO, 0.0, 1.0, 0.02),
            Leg::Broken => (Vec3::new(side * 2.4, 0.0, 0.8) * k, 0.15, Vec3::new(-side * 1.6, 0.0, 0.4), 0.8, 1.0, 0.03),
        };
        // the other foot has its turn as well
        let (to, tip, on) = if st.orders.leg[0] == Leg::Dance && i != near && still > 0.55 { (Vec3::Y * 2.8 * k * ((t * 4.4 + i as f32 * 0.5) * TAU).sin().max(0.0), 0.65, 1.0) } else { (to, tip, on) };
        let l = &mut st.legs[i];
        let w = l.on.to(on, half.min(0.09), dt).clamp(0.0, 1.0);
        l.light.to(light, half, dt);
        if l.on.x < 0.05 && order != Leg::Free {
            l.p = Follow::at(to);
        }
        let p = l.p.to(to, half, dt);
        let tip = l.pitch.to(tip, half, dt);
        *sole += p * w;
        *pitch += (tip - *pitch) * w;
        *knee += bend * w;
        if limb.1 > 0.0 && i == near && st.busy.is_some_and(|b| b.at & LEG != 0) && order != Leg::Kick {
            *knee += Vec3::new(jit(t, limb.0, 3.0) * 0.05 * limb.1, 0.0, 0.0);
        }
    }

    // ------------------------------------------------------------------------------------ arms

    /// The ground under a point of the body's own space, there: texels.
    pub(super) fn floor_at(&self, p: Vec3, d: &Drive) -> f32 {
        if d.view.is_some() || d.stance == Stance::Held {
            return -999.0;
        }
        if matches!(d.stance, Stance::Lie | Stance::Side) {
            return d.seat * 32.0;
        }
        let w = d.pos + Quat::from_rotation_y(d.yaw) * p / 32.0;
        ((((d.ground)(w.x, w.z, d.pos.y + 0.5).0) - d.pos.y) * 32.0).clamp(-14.0, 14.0)
    }

    /// The arms' last word, when everything else about the pose is settled: rigid, hanging, or a hand to the place.
    pub(super) fn reel_arms(&mut self, pose: &mut Pose, dt: f32, d: &Drive) {
        if !self.reels.on {
            return;
        }
        let mut fr = Frames::solve(&self.rest, pose);
        self.heads_up(pose, &mut fr, d);
        let mut st = std::mem::take(&mut self.reels);
        let near = (st.side() > 0.0) as usize;
        // the struck side first, for the other hand may have to find a place on it
        let (mut stoop, mut squat) = (0.0f32, 0.0f32);
        for i in [near, 1 - near] {
            let lift = if st.arms[i].order == Arm::Dead && st.arms[1 - i].order == Arm::Lift { st.arms[1 - i].on.x.clamp(0.0, 1.0) } else { 0.0 };
            let mut a = st.arms[i];
            let short = self.reel_arm(&mut a, &st, pose, &mut fr, i, lift, dt, d);
            st.arms[i] = a;
            if let Some((b, q)) = short {
                stoop = stoop.max(b);
                squat = squat.max(q);
            }
        }
        // short of it? the back bends by as much as is missing, and then the knees
        let up = !matches!(d.stance, Stance::Lie | Stance::Side | Stance::Down) && d.view.is_none();
        st.stoop.to(if up { stoop } else { 0.0 }, 0.10, dt);
        st.squat.to(if up && d.stance == Stance::Stand { squat } else { 0.0 }, 0.12, dt);
        self.reels = st;
    }

    /// Whoever is thrown down with a weapon in their hand has it in their hand still: `how` far they are from standing
    /// up and holding it as one does.
    pub(super) fn keep_hold(&mut self, pose: &mut Pose, d: &Drive, how: f32) {
        let (Some(g), Some(_)) = (d.arm, self.arms.shown.as_ref()) else { return };
        let i = grips(g);
        let side = i as f32 * 2.0 - 1.0;
        let [_, _, _, ha, fi, tb] = B::arm(side);
        let w = ease(how * 2.0);
        for (b, q) in [fi, tb].into_iter().zip(self.reels.fist[i]) {
            pose.rot[b.i()] = pose.rot[b.i()].slerp(q, w);
        }
        let fr = Frames::solve(&self.rest, pose);
        let f = g.piece.frame();
        let rake = if g.piece.class.flies() { f.at.rake } else { 0.0 };
        let fist = fr.0[ha.i()] * glam::Affine3A::from_translation(Vec3::new(0.0, -self.hand_len(i == 1) * 0.45, 0.0));
        let there = (fr.rot(ha) * rx(rake - 90.0), Vec3::from(fist.translation));
        if let Some(s) = &mut self.arms.shown {
            let (k, q, p) = s.at.to_scale_rotation_translation();
            s.at = glam::Affine3A::from_scale_rotation_translation(k, q.slerp(there.0, w), p.lerp(there.1, w));
        }
    }

    /// Nobody folds up so far that the head goes through the floor.
    fn heads_up(&self, pose: &mut Pose, fr: &mut Frames, d: &Drive) {
        if d.view.is_some() || matches!(d.stance, Stance::Lie | Stance::Side | Stance::Down) {
            return;
        }
        let (hh, hw) = (self.shape.head_h, self.shape.head_w * 0.5);
        for _ in 0..7 {
            let m = fr.0[B::Head.i()];
            let low = [0.6, hh].into_iter().flat_map(|y| [-hw, hw].into_iter().flat_map(move |x| [-hw, hw].map(|z| Vec3::new(x, y, z)))).map(|c| m.transform_point3(c)).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or_default();
            let under = self.floor_at(low, d) + 0.8 * self.shape.s - low.y;
            if under <= 0.0 {
                return;
            }
            let back = rx((under * 1.8).min(14.0));
            for (b, k) in [(B::Spine, 0.4), (B::Chest, 0.3), (B::Neck, 0.3)] {
                pose.rot[b.i()] = Quat::IDENTITY.slerp(back, k) * pose.rot[b.i()];
            }
            *fr = Frames::solve(&self.rest, pose);
        }
    }

    /// One arm. Gives back how far the back and the knees would have to bend for the hand to get there.
    #[allow(clippy::too_many_arguments)]
    fn reel_arm(&self, a: &mut Side, st: &Reeling, pose: &mut Pose, fr: &mut Frames, i: usize, lift: f32, dt: f32, d: &Drive) -> Option<(f32, f32)> {
        if !self.has_arm(i) {
            return None;
        }
        let s = &self.shape;
        let k = s.s;
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let hand = s.arm_at(side).hand_len;
        let [_, ua, fa, ha, fi, tb] = B::arm(side);
        let near = (st.side() > 0.0) as usize;
        let t = st.clock;
        let ch = if d.view.is_some() { Quat::IDENTITY } else { fr.rot(B::Chest) };
        let lying = matches!(d.stance, Stance::Lie | Stance::Side | Stance::Down);
        let since = st.busy.map_or(9.0, |b| b.u() - st.orders.since[(i != near) as usize]);
        let quick = st.busy.is_some_and(|b| b.t < 0.16) || matches!(a.order, Arm::Stiff(..));
        let mut need = None;
        a.slip = Vec3::ZERO;
        // (one sees one's own arms from a good deal closer than anybody else does)
        let order = a.order;
        if d.view.is_some() {
            a.order = match a.order {
                Arm::Stiff(..) => Arm::At(&MY_STIFF),
                Arm::Flung => Arm::At(&MY_FLUNG),
                Arm::On(_) if st.lit => Arm::At(&MY_BEAT),
                // (what one holds one's middle with is seen at the bottom of everything)
                Arm::On(_) if st.busy.is_some_and(|b| b.at & TRUNK != 0) => Arm::At(&MY_SIDE),
                o => o,
            };
        }
        // of what is held out as well, afterwards (`present`), and by how much: so much more has to be done here
        let out = st.held[i];
        let share = |w: f32, all: f32| if out > 0.0 { (w / (1.0 - (1.0 - all) * out).max(0.05)).min(1.0) } else { w };
        // where the arm was a moment ago
        let was = if d.view.is_some() { self.frames.clone() } else { fr.clone() };

        // (nobody gets a hand to the middle of their own back: as near as may be, then)
        if matches!(a.order, Arm::On(_)) && !st.lit && st.busy.is_some_and(|b| b.at & TRUNK != 0 && b.spot.n.z > 0.5) {
            a.order = Arm::At(&BEHIND);
        }
        // ---- a hand to the place, or to wherever it was sent
        let goal = match a.order {
            Arm::On(q) => self.touching(q, st, fr, i, d),
            Arm::At(h) => Some(self.holding(h, st, fr, i, d)),
            Arm::Lift => Some(self.lifting(fr, i, d)),
            // (whoever turns over on the ground does not hold the other arm up in the air)
            Arm::Free if d.stance == Stance::Down && st.busy.is_some_and(|b| b.t < 7.0) && st.fall.is_none_or(|f| f.t > f.secs) => Some(self.laid(fr, i, d)),
            _ => None,
        };
        let fresh = a.on.x < 0.04;
        let w = a.on.to(goal.is_some() as i32 as f32, if goal.is_none() { 0.09 } else if quick { 0.035 } else { 0.07 }, dt).clamp(0.0, 1.0);
        let w = share(w, w.max(a.dead.x));
        if let Some((p, q, grip, bend)) = goal {
            let (p, q) = (ch.inverse() * p, ch.inverse() * q);
            if fresh {
                let g = was.0[ha.i()] * glam::Affine3A::from_translation(Vec3::new(0.0, -hand * 0.45, 0.0));
                (a.p, a.q) = (Follow::at((ch.inverse() * Vec3::from(g.translation)).lerp(p, if out > 0.5 { 0.1 } else { 0.5 })), q);
            }
            let half = if quick { 0.018 } else { 0.040 };
            a.p.to(p, half, dt);
            a.q = a.q.slerp(q, 1.0 - (-dt / (half * 1.4)).exp());
            a.bend = ch.inverse() * bend;
            a.grip += (grip - a.grip) * (1.0 - (-dt / 0.05).exp());
        }
        if w > 0.01 {
            let mut p = ch * a.p.x;
            let floor = self.floor_at(p, d) + 1.0 * k;
            p.y = p.y.max(floor);
            let mut bend = ch * a.bend;
            if lying {
                bend.y = bend.y.max(0.2);
            }
            let q = ch * a.q;
            if d.view.is_none() {
                bend = self.round_the_trunk(fr, side, p + q * Vec3::Y * hand * 0.45, bend, ch);
            }
            let keep = [ua, fa, ha, fi, tb].map(|b| pose.rot[b.i()]);
            for go in 0..3 {
                a.slip = self.bring(pose, fr, side, p, q, w, a.grip, bend, d.view.is_some());
                if go == 0 && st.busy.is_some_and(|b| b.at & LEG != 0) && matches!(a.order, Arm::On(_)) {
                    // how much further down it would have to be
                    let (sh, hips) = (fr.pos(ua), fr.pos(B::Pelvis));
                    let arm = (self.rest.at(fa) - self.rest.at(ua)).length() + (self.rest.at(ha) - self.rest.at(fa)).length();
                    let wrist = p + q * Vec3::Y * hand * 0.45;
                    let short = (wrist - sh).length() - arm * 0.955;
                    let up = (sh - hips).length().max(1.0);
                    need = Some(((st.stoop.x + (short / (up * 0.8)).to_degrees() * 0.6).clamp(0.0, 34.0), if st.stoop.x > 20.0 { (st.squat.x + short * 0.5).clamp(0.0, 7.0 * k) } else { 0.0 }));
                }
                // (an elbow does not go through the floor either)
                let e = fr.pos(fa);
                if e.y >= self.floor_at(e, d) + 0.9 * k {
                    break;
                }
                for (b, r) in [ua, fa, ha, fi, tb].iter().zip(keep) {
                    pose.rot[b.i()] = r;
                }
                for b in [ua, fa, ha, fi, tb] {
                    fr.one(&self.rest, pose, b.i());
                }
                bend += Vec3::Y * 0.8;
            }
        }

        // ---- hanging, or thrown about
        let limp = matches!(a.order, Arm::Dead | Arm::Flung);
        let w = a.dead.to(limp as i32 as f32, if limp { 0.022 } else { 0.10 }, dt).clamp(0.0, 1.0);
        let w = share(w, w.max(a.on.x));
        if w > 0.01 {
            let yaw = Quat::from_rotation_y(d.yaw);
            let (world, own) = (|p: Vec3| d.pos + yaw * p / 32.0, |p: Vec3| yaw.inverse() * (p - d.pos) * 32.0);
            let long = [(self.rest.at(fa) - self.rest.at(ua)).length() / 32.0, (self.rest.at(ha) - self.rest.at(fa)).length() / 32.0];
            let sh = match d.view { Some(v) => v.eye + Vec3::new(side * 7.6, -5.4, 1.5), None => fr.pos(ua) };
            let far = (world(sh) - a.flop.elbow).length() > long[0] * 2.5;
            if !a.flop.live || far {
                // it starts from where it was, with whatever the blow gave it
                let (e, h) = (world(was.pos(fa)), world(was.pos(ha)));
                a.flop = Flop { elbow: e, wrist: h, was: [e, h], from: world(sh), live: true };
                if let Some(b) = st.busy.filter(|b| b.t < 0.2 && a.order == Arm::Flung) {
                    let hard = (0.6 + 1.5 * b.force) * if b.at & ARM != 0 && i == near { 2.2 } else { 1.0 };
                    let v = yaw * (Vec3::new(b.dir.x, 0.0, b.dir.z) * if b.at & ARM != 0 { 1.0 } else { -0.6 } + Vec3::new(side * 0.35, 0.45, 0.0)) * hard * dt;
                    a.flop.was = [e - v * 0.6, h - v];
                }
            }
            let floor = d.pos.y + (self.floor_at(sh, d) + 1.0 * k) / 32.0;
            // held up by the other hand: before the belly, where both can see it
            let held = (lift > 0.05).then(|| {
                let mid = (fr.pos(B::UArmL) + fr.pos(B::UArmR)) * 0.5;
                let shake = if since > 3.2 || t % 8.0 > 3.4 { (t * 5.0 * TAU).sin() * 0.7 } else { 0.0 };
                let at = match d.view { Some(v) => v.eye + Vec3::new(side * 2.2, -4.6 + shake, -11.0), None => mid + ch * (if s.born.is_some() { Vec3::new(side * -0.06, -0.46, -0.54) } else { Vec3::new(side * 0.12, -0.44, -0.66) } * self.arm_len(side) + Vec3::Y * shake) };
                (world(at), lift)
            });
            // (out of the trunk)
            let trunk = [(B::Chest, 0.0f32, 9.0f32), (B::Pelvis, 11.0, 20.0)].map(|(b, lo, hi)| (fr.skin(&self.rest, b.i()), lo, hi));
            let back = trunk.map(|q| (q.0.inverse(), q.1, q.2));
            let room = s.arm(side, 14.0).hw + 0.7 * k;
            let tall = s.shoulder - s.crotch;
            let apart = |p: Vec3| {
                if d.view.is_some() {
                    return p;
                }
                let m = own(p);
                for ((inv, lo, hi), (there, ..)) in back.iter().zip(&trunk) {
                    let q = inv.transform_point3(m);
                    let row = (s.shoulder - q.y) / tall * 20.0;
                    if row < *lo || row > *hi {
                        continue;
                    }
                    let c = s.torso(row);
                    let (dx, df, db) = (c.hw + room - q.x * side, c.hf + room + q.z, c.hb + room - q.z);
                    if dx > 0.0 && df > 0.0 && db > 0.0 {
                        let q = if dx < df && dx < db { Vec3::new(side * (c.hw + room), q.y, q.z) } else if df < db { Vec3::new(q.x, q.y, -c.hf - room) } else { Vec3::new(q.x, q.y, c.hb + room) };
                        return world(there.transform_point3(q));
                    }
                }
                p
            };
            a.flop.step(world(sh), long, yaw * ch * Vec3::NEG_Z, dt, floor, held, &apart);
            let slip = self.hang(pose, fr, side, sh, own(a.flop.elbow), own(a.flop.wrist), ch, w, d.view.is_some());
            a.slip = a.slip * (1.0 - w) + slip;
        } else {
            a.flop.live = false;
        }

        // ---- rigid: every muscle in it at once
        let stiff = matches!(a.order, Arm::Stiff(..));
        let w = a.stiff.to(stiff as i32 as f32, if stiff { 0.020 } else { 0.050 }, dt).clamp(0.0, 1.0);
        if let Arm::Stiff(out, ahead, bent) = a.order {
            a.set = Vec3::new(out, ahead, bent);
        }
        if w > 0.01 {
            let to = |r: &mut Quat, q: Quat| *r = r.slerp(q, w);
            to(&mut pose.rot[ua.i()], rz(side * a.set.x) * rx(a.set.y));
            to(&mut pose.rot[fa.i()], rx(a.set.z) * ry(side * 20.0));
            to(&mut pose.rot[ha.i()], rx(8.0) * rz(-side * 14.0));
            to(&mut pose.rot[fi.i()], rz(-side * 88.0));
            to(&mut pose.rot[tb.i()], rz(-side * 40.0) * ry(side * 32.0));
        }
        // ---- and shaking: the limb by itself, or along with the rest of them
        let (hz, deg) = st.orders.limb;
        let deg = if i == near && st.busy.is_some_and(|b| b.at & ARM != 0) { deg } else { 0.0 };
        let (hz, deg) = if st.orders.shake.1 * 0.7 > deg { (st.orders.shake.0, st.orders.shake.1 * 0.7) } else { (hz, deg) };
        let deg = deg.max(1.6 * st.woe.chill).max(1.2 * st.woe.cringe);
        if deg > 0.01 && main_free(d, i) {
            let hz = if hz > 0.0 { hz } else { 9.0 };
            let j = |n: f32| jit(t, hz, n + i as f32 * 7.0) * deg;
            pose.rot[ua.i()] *= rx(j(1.0)) * rz(j(2.0) * 0.8);
            pose.rot[fa.i()] *= rx(j(3.0) * 1.1);
            pose.rot[ha.i()] *= rx(j(4.0) * 0.9) * rz(j(5.0) * 0.9);
        }
        for b in [ua, fa, ha, fi, tb] {
            fr.one(&self.rest, pose, b.i());
        }
        for b in [ua, fa, ha, fi, tb] {
            fr.0[b.i()].translation += glam::Vec3A::from(a.slip);
        }
        // and no hand goes through the floor, whoever it was that sent it
        if d.view.is_none() {
            let q = fr.rot(ha);
            let p = fr.pos(ha) - q * Vec3::Y * hand * 0.45;
            let floor = self.floor_at(p, d) + 0.7 * k;
            if p.y < floor {
                let held = [fi, tb].map(|b| pose.rot[b.i()]);
                let out = ch * Vec3::new(side * 0.8, 0.0, 0.3);
                self.bring(pose, fr, side, Vec3::new(p.x, floor, p.z), q, 1.0, 0.0, Vec3::new(out.x, 0.9, out.z), false);
                for (b, q) in [fi, tb].into_iter().zip(held) {
                    pose.rot[b.i()] = q;
                    fr.one(&self.rest, pose, b.i());
                }
            }
        }
        a.order = order;
        need
    }

    /// How deep a point is inside the trunk, with as much room round it as an arm takes up: texels.
    fn in_trunk(&self, fr: &Frames, p: Vec3, room: f32) -> f32 {
        let s = &self.shape;
        let mut deep = 0.0f32;
        for (b, lo, hi) in [(B::Chest, 0.5f32, 9.0f32), (B::Pelvis, 11.0, 20.0)] {
            let q = fr.skin(&self.rest, b.i()).inverse().transform_point3(p);
            let row = (s.shoulder - q.y) / (s.shoulder - s.crotch) * 20.0;
            if row < lo || row > hi {
                continue;
            }
            let c = s.torso(row);
            deep = deep.max((c.hw + room - q.x.abs()).min(c.hf + room + q.z).min(c.hb + room - q.z));
        }
        deep
    }
    /// An elbow that lets a hand get to where it is going past the ribs and not through them: the way it was going to
    /// look, if that will do, or else further out in front.
    fn round_the_trunk(&self, fr: &Frames, side: f32, wrist: Vec3, bend: Vec3, ch: Quat) -> Vec3 {
        let [_, ua, fa, ha, ..] = B::arm(side);
        let (ru, rl) = (self.rest.at(fa) - self.rest.at(ua), self.rest.at(ha) - self.rest.at(fa));
        let sh = fr.pos(ua);
        let room = self.shape.arm(side, 14.0).hf * 0.8;
        let mut best = (f32::MAX, bend);
        for (x, y, z) in [(0.0, 0.0, 0.0), (0.35, 0.0, -0.9), (0.2, 0.2, -1.8), (1.4, 0.3, -0.6), (1.6, 0.9, 0.2)] {
            let b = bend + ch * Vec3::new(side * x, y, z);
            let l = limb(sh, wrist, b, ru, rl, false);
            let deep = [l.mid, l.mid.lerp(l.end, 0.35), l.mid.lerp(l.end, 0.7)].map(|p| self.in_trunk(fr, p, room)).into_iter().fold(0.0, f32::max);
            if deep < best.0 - 0.15 {
                best = (deep, b);
            }
            if deep < 0.2 {
                break;
            }
        }
        best.1
    }

    /// An arm drawn as it hangs, the hand on the end of it like a glove on a nail.
    #[allow(clippy::too_many_arguments)]
    fn hang(&self, pose: &mut Pose, fr: &mut Frames, side: f32, sh: Vec3, elbow: Vec3, wrist: Vec3, ch: Quat, w: f32, own: bool) -> Vec3 {
        let [_, ua, fa, ha, fi, tb] = B::arm(side);
        let (ru, rl) = (self.rest.at(fa) - self.rest.at(ua), self.rest.at(ha) - self.rest.at(fa));
        let line = (wrist - sh).normalize_or(Vec3::NEG_Y);
        let off = (elbow - sh) - line * (elbow - sh).dot(line);
        let bend = off + ch * Vec3::new(side * 0.35, 0.0, 1.0) * (1.4 - off.length()).max(0.05);
        let l = limb(sh, wrist, bend, ru, rl, false);
        if own {
            // (one's own shoulders are out of the picture, and may be where they like)
            let h = l.lower;
            return self.bring(pose, fr, side, wrist - h * Vec3::Y * self.hand_len(side > 0.0) * 0.45, h, w, 0.25, bend, true);
        }
        let clav = fr.rot(PARENT[ua.i()]);
        let to = |a: &mut Quat, b: Quat| *a = a.slerp(b, w);
        to(&mut pose.rot[ua.i()], clav.inverse() * l.upper);
        to(&mut pose.rot[fa.i()], l.upper.inverse() * l.lower);
        let fing = (l.end - l.mid).normalize_or(Vec3::NEG_Y);
        let fall = Quat::IDENTITY.slerp(Quat::from_rotation_arc(fing, Vec3::NEG_Y), 0.65);
        to(&mut pose.rot[ha.i()], clamp_rot(l.lower.inverse() * fall * l.lower, 1.1));
        to(&mut pose.rot[fi.i()], rz(-side * 26.0));
        to(&mut pose.rot[tb.i()], rz(-side * 8.0));
        for b in [ua, fa, ha, fi, tb] {
            fr.one(&self.rest, pose, b.i());
        }
        Vec3::ZERO
    }

    /// An arm brought to where the middle of the fist is to be, the hand turned like `h` and so far closed; `w`: how much of
    /// that comes true. Gives back how far one's own arm has to be moved bodily to get there.
    #[allow(clippy::too_many_arguments)]
    fn bring(&self, pose: &mut Pose, fr: &mut Frames, side: f32, p: Vec3, h: Quat, w: f32, grip: f32, bend: Vec3, own: bool) -> Vec3 {
        let [cl, ua, fa, ha, fi, tb] = B::arm(side);
        let (ru, rl) = (self.rest.at(fa) - self.rest.at(ua), self.rest.at(ha) - self.rest.at(fa));
        let wrist = p + h * Vec3::Y * self.hand_len(side > 0.0) * 0.45;
        let long = (ru.length() + rl.length()) * 0.985;
        let mut sh = fr.pos(ua);
        let short = (wrist - sh).length() - long;
        if short > 0.0 && !own {
            // a shoulder comes forward for something just out of reach
            let root = fr.pos(cl);
            let most = (short / (sh - root).length().max(1.0)).clamp(0.0, 0.44) * w;
            let turn = clamp_rot(Quat::from_rotation_arc((sh - root).normalize_or(Vec3::X), (wrist - root).normalize_or(Vec3::NEG_Z)), most);
            let par = fr.rot(PARENT[cl.i()]);
            pose.rot[cl.i()] = par.inverse() * turn * par * pose.rot[cl.i()];
            for b in [cl, ua] {
                fr.one(&self.rest, pose, b.i());
            }
            sh = fr.pos(ua);
        }
        // (one's own shoulders are out of the picture, and may be where they like)
        let slip = if own { (wrist - sh).normalize_or_zero() * ((wrist - sh).length() - long * 0.93).max(0.0) } else { Vec3::ZERO };
        let l = limb(sh + slip, wrist, bend, ru, rl, false);
        let to = |a: &mut Quat, b: Quat| *a = a.slerp(b, w);
        to(&mut pose.rot[ua.i()], fr.rot(PARENT[ua.i()]).inverse() * l.upper);
        // the forearm supplies most of the twist, the wrist the rest
        let rel = l.lower.inverse() * h;
        let twist = clamp_rot(Quat::IDENTITY.slerp(Quat::from_xyzw(0.0, rel.y, 0.0, rel.w).normalize(), 0.6), 1.6);
        to(&mut pose.rot[fa.i()], l.upper.inverse() * l.lower * twist);
        to(&mut pose.rot[ha.i()], clamp_rot(twist.inverse() * rel, 1.45));
        let g = -side * (6.0 + 80.0 * grip);
        to(&mut pose.rot[fi.i()], rz(g));
        to(&mut pose.rot[tb.i()], rz(g * 0.45) * ry(side * 30.0 * grip));
        for b in [ua, fa, ha, fi, tb] {
            fr.one(&self.rest, pose, b.i());
        }
        slip * w
    }

    /// When all is solved: one's own arm put where it was meant to be.
    pub(super) fn own_arm(&mut self, i: usize) {
        if self.reels.on && self.reels.own {
            for b in &B::arm(i as f32 * 2.0 - 1.0)[1..] {
                self.frames.0[b.i()].translation += glam::Vec3A::from(self.reels.arms[i].slip);
            }
        }
    }

    /// Half as thick as a hand is, and what it lies on is wearing.
    fn palm(&self, side: f32) -> f32 {
        (self.shape.arm(side, 20.0).hw * 0.95).max(0.6) + 0.35 * self.shape.s
    }

    /// Where a hand goes that is sent somewhere, how it is turned, how far it is closed, and which way the elbow looks.
    fn holding(&self, h: &Hold, st: &Reeling, fr: &Frames, i: usize, d: &Drive) -> (Vec3, Quat, f32, Vec3) {
        let s = &self.shape;
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let t = st.clock;
        let arm = self.arm_len(side);
        let ch = if d.view.is_some() { Quat::IDENTITY } else { fr.rot(B::Chest) };
        let shoulder = |side: f32| match d.view { Some(v) => v.eye + Vec3::new(side * 7.6, -5.4, 1.5), None => fr.pos(if side > 0.0 { B::UArmR } else { B::UArmL }) };
        let own = |a: [f32; 3]| Vec3::new(a[0] * side, a[1], -a[2]);
        let phase = t * h.hz * TAU + i as f32 * 1.3;
        let wag = Vec3::new(h.wag[0] * phase.sin(), h.wag[1] * (phase * 1.0 + 0.8).sin(), h.wag[2] * (phase + 1.6).sin());
        let at = v3(h.at) + wag;
        let (p, turn) = match h.from {
            Shoulder => (shoulder(side) + ch * (own(at.into()) * arm), ch),
            Across => (shoulder(-side) + ch * (Vec3::new(at.x * side, at.y, -at.z) * arm), ch),
            Whence::Head => {
                let hh = s.head_h / 13.0;
                let q = fr.rot(B::Head);
                // (nobody sees their own head)
                match d.view {
                    Some(v) => (v.eye + Vec3::new(at.x * side, at.y - 4.2, -at.z - 2.0) * hh, Quat::IDENTITY),
                    None => (fr.pos(B::Head) + q * (own(at.into()) * hh), q),
                }
            }
            Waist => {
                let w = s.torso(11.0);
                let q = fr.rot(B::Spine);
                (fr.pos(B::Spine) + q * (Vec3::new(at.x * side * s.s, w.y + at.y * s.s, w.hb - at.z * s.s) - Vec3::new(0.0, self.rest.at(B::Spine).y, self.rest.at(B::Spine).z)), q)
            }
        };
        let p = match (d.view, h.from) {
            // (and what is held in front of the chest has to be held up into the picture)
            (Some(v), Shoulder | Across) => {
                let q = p - v.eye;
                let z = (q.z - 3.0).min(-10.0);
                v.eye + Vec3::new((q.x * 0.9).clamp(0.85 * z, -0.85 * z), q.y.clamp(0.52 * z, -0.4 * z), z)
            }
            _ => p,
        };
        let q = turn * self.palmed(own(h.fingers), own(h.palm), side) * rz(h.wrist * (phase + 0.5).sin());
        let grip = if h.flex { 0.5 - 0.46 * (t * h.hz * TAU).cos() } else { h.grip };
        (p, q, grip, turn * own(h.elbow))
    }

    /// A hand whose fingers point along `fingers` and whose palm looks along `palm`.
    pub(super) fn palmed(&self, fingers: Vec3, palm: Vec3, side: f32) -> Quat {
        let y = -fingers.normalize_or(Vec3::NEG_Y);
        let x = palm * -side;
        let x = (x - y * x.dot(y)).normalize_or(y.any_orthonormal_vector());
        Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
    }

    /// The same for a hand on the place, wherever that has got to.
    fn touching(&self, h: Touch, st: &Reeling, fr: &Frames, i: usize, d: &Drive) -> Option<(Vec3, Quat, f32, Vec3)> {
        let s = &self.shape;
        let k = s.s;
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let near = (st.side() > 0.0) as usize;
        let t = st.clock;
        let ch = if d.view.is_some() { Quat::IDENTITY } else { fr.rot(B::Chest) };
        let sh = match d.view { Some(v) => v.eye + Vec3::new(side * 7.6, -5.4, 1.5), None => fr.pos(if side > 0.0 { B::UArmR } else { B::UArmL }) };
        // burning, it is everywhere
        let spot = if st.lit {
            let n = ((t * 2.3 + i as f32 * 0.5).floor() as i32 * 5 + i as i32 * 3).rem_euclid(7);
            let u = if i == 0 { 0.90 } else { 0.10 };
            match n {
                0 => spot_on(s, Part::Chest, [u, 0.5]),
                1 => spot_on(s, if i == 0 { Part::UpArmR } else { Part::UpArmL }, [0.0, 0.6]),
                2 => spot_on(s, Part::Belly, [u, 0.6]),
                3 => spot_on(s, if i == 0 { Part::ThighL } else { Part::ThighR }, [0.0, 0.15]),
                4 => spot_on(s, Part::Hips, [if i == 0 { 0.80 } else { 0.20 }, 0.4]),
                5 => spot_on(s, Part::Chest, [if i == 0 { 0.06 } else { 0.94 }, 0.2]),
                _ => spot_on(s, Part::Belly, [if i == 0 { 0.78 } else { 0.22 }, 0.2]),
            }
        } else {
            let b = st.busy?;
            if side * b.spot.p.x < -0.5 { b.across } else { b.spot }
        };
        // one cannot take hold of an arm with the hand at the end of it
        if spot.limb && B::arm(side).contains(&spot.bone) {
            return None;
        }
        let m = fr.skin(&self.rest, spot.bone.i());
        let (mut p, mut n) = (m.transform_point3(spot.p), m.transform_vector3(spot.n).normalize_or(Vec3::NEG_Z));
        let along = m.transform_vector3(Vec3::Y).normalize_or(Vec3::Y);
        let both = st.arms.iter().all(|a| matches!(a.order, Arm::On(_)));
        let fingers;
        if spot.limb {
            // taken hold of from the side the hand comes from, as near the place as that allows
            let c = m.transform_point3(spot.mid);
            let thick = (spot.p - spot.mid).length();
            // (an arm is reached across the front of the body: not from the armpit)
            let v = if matches!(spot.bone, B::UArmL | B::UArmR) { ch * Vec3::new(-side * 0.35, 0.0, -1.0) } else { sh - c };
            let v = (v - along * v.dot(along)).normalize_or(n);
            n = (n * 0.45 + v * 0.75).normalize_or(v);
            p = c + n * thick;
            let f = along.cross(n);
            fingers = if f.dot(c - sh) > 0.0 { f } else { -f };
            if both {
                // one above the other
                p += along * if i == near { 1.7 } else { -1.5 } * k;
            }
        } else {
            let f = p - sh;
            let f = (f - n * f.dot(n)).normalize_or(ch * Vec3::Y);
            // (fingers lie across a body, not down it)
            fingers = (f + ch * Vec3::new(-side * 0.7, 0.25, 0.0)).normalize_or(f);
            if both {
                p += ch * Vec3::new(side * 1.8, if i == near { 0.5 } else { -0.7 }, 0.0) * k;
            }
        }
        let u = t * h.hz * TAU + if i == near { 0.0 } else { PI };
        p += n * (self.palm(side) + h.off * k + h.lift * k * u.sin().max(0.0)) + along * h.along * k * u.cos();
        if h.off > 1.0 && h.grip < 0.5 {
            p += Vec3::new(jit(t, 6.0, 1.0), jit(t, 6.0, 2.0), jit(t, 6.0, 3.0)) * 0.25 * k;
        }
        // round something that sticks out, the thumb toward the body
        let q = if h.grip > 0.95 { self.palmed(fingers, -along, side) } else { self.palmed(fingers, -n, side) };
        let bend = match spot.bone {
            B::Head | B::Neck => ch * Vec3::new(side * 0.85, -0.70, 0.05),
            B::ThighL | B::ThighR | B::ShinL | B::ShinR | B::FootL | B::FootR => ch * Vec3::new(side * 0.95, 0.10, 0.30),
            _ if spot.n.z > 0.5 => ch * Vec3::new(side, 0.0, 0.5),
            _ => ch * Vec3::new(side * 0.80, -0.65, 0.20),
        };
        Some((p, q, h.grip, bend))
    }

    /// An arm that nobody has any use for: down on the ground where it points, and whatever is in the hand down there too.
    fn laid(&self, fr: &Frames, i: usize, d: &Drive) -> (Vec3, Quat, f32, Vec3) {
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let [_, ua, _, ha, ..] = B::arm(side);
        let (sh, h) = (fr.pos(ua), fr.pos(ha));
        let out = Vec3::new(h.x - sh.x, 0.0, h.z - sh.z).normalize_or(Vec3::X * side);
        let p = sh + out * self.arm_len(side) * 0.78;
        let palm = if (fr.rot(ha) * Vec3::X).y * side < 0.0 { Vec3::Y } else { Vec3::NEG_Y };
        (Vec3::new(p.x, self.floor_at(p, d) + self.palm(side), p.z), self.palmed(out, palm, side), 0.25, Vec3::new(-out.z * 0.4, 0.6, out.x * 0.4))
    }

    /// Under the other forearm, a little above the wrist.
    fn lifting(&self, fr: &Frames, i: usize, d: &Drive) -> (Vec3, Quat, f32, Vec3) {
        let side = if i == 0 { -1.0f32 } else { 1.0 };
        let [_, _, fa, ha, ..] = B::arm(-side);
        let (e, w) = (fr.pos(fa), fr.pos(ha));
        let along = (w - e).normalize_or(Vec3::NEG_Y);
        let c = e.lerp(w, 0.80);
        let sh = match d.view { Some(v) => v.eye + Vec3::new(side * 7.6, -5.4, 1.5), None => fr.pos(if side > 0.0 { B::UArmR } else { B::UArmL }) };
        let v = (sh - c).normalize_or(Vec3::Y) * 0.5 + Vec3::NEG_Y * 0.8;
        let n = (v - along * v.dot(along)).normalize_or(Vec3::NEG_Y);
        let f = along.cross(n);
        let f = if f.dot(c - sh) > 0.0 { f } else { -f };
        let ch = if d.view.is_some() { Quat::IDENTITY } else { fr.rot(B::Chest) };
        (c + n * (self.palm(side) + self.shape.arm(-side, 17.0).hw), self.palmed(f, -n, side), 0.6, ch * Vec3::new(side * 0.8, -0.7, 0.1))
    }
}
/// Is that hand anybody's but the weapon's?
fn main_free(d: &Drive, i: usize) -> bool {
    !d.arm.is_some_and(|g| grips(g) == i)
}
/// Which hand has the grip of it: left 0, right 1. (A bow is held in the other one.)
pub(super) fn grips(g: &wield::Grasp) -> usize {
    (g.left == (g.piece.class.hold() == bloom_arms::Hold::Bow)) as usize
}

// ------------------------------------------------------------------------------------------ going down, and lying there

/// How long it takes to get up again, seconds.
const RISES: f32 = 0.90;
impl Reeling {
    /// How much of them is still lying there, when they are getting up.
    pub(super) fn rising(&self) -> Option<f32> {
        self.rise.map(|r| 1.0 - ease(r / 0.50))
    }
}
impl Fall {
    /// How far along with it: 0 on their feet .. 1 on the ground for good.
    pub(super) fn share(&self) -> f32 {
        (self.t / (self.secs + 0.30)).clamp(0.01, 1.0)
    }
    /// The knees go first: texels.
    pub(super) fn give(&self) -> f32 {
        if self.up > 0.0 { 0.0 } else { (105.0 * self.t * self.t).min(12.0) }
    }
}

impl Animator {
    /// Somewhere between standing and lying, by way of the air or of the knees.
    pub(super) fn topple(&self, pose: &mut Pose, q: &Pose, f: &Fall) {
        let k = self.shape.s;
        let bend = |p: &mut Pose, b: B, e: f32| p.rot[b.i()] = p.rot[b.i()].slerp(q.rot[b.i()], e);
        if f.up <= 0.0 {
            // the strings are cut: down on the knees, and over from there; the head comes last
            let e = |late: f32| ease((f.t - 0.20 - late) / 0.44);
            let from = pose.shift;
            for i in 0..NB {
                let b = B::from_index(i);
                let late = match b { B::Pelvis => 0.0, B::Spine | B::Chest => 0.04, B::Neck | B::Head => 0.10, _ => 0.03 };
                bend(pose, b, e(late));
            }
            let to = ((f.t - 0.16) / 0.42).clamp(0.0, 1.0);
            pose.shift = from.lerp(q.shift, e(0.0));
            pose.shift.y = from.y + (q.shift.y - from.y) * to * to;
        } else {
            // off the ground, the middle of them first and the rest behind; then the ground
            let u = (f.t / f.secs).clamp(0.0, 1.0);
            let (away, home) = (ease(f.t / 0.10), ease((f.t - f.secs + 0.05) / 0.17));
            let fold = if f.prone { -1.0 } else { 1.0 };
            let mut air = q.clone();
            air.rot[B::Pelvis.i()] = pose.rot[B::Pelvis.i()].slerp(q.rot[B::Pelvis.i()], ease(u) * 0.86);
            air.rot[B::Spine.i()] = rx(-20.0 * fold);
            air.rot[B::Chest.i()] = rx(-20.0 * fold);
            air.rot[B::Neck.i()] = rx(-14.0 * fold);
            air.rot[B::Head.i()] = rx(-14.0 * fold);
            for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                let [th, sh, ft, _] = B::leg(side);
                let kick = (f.t * 11.0 + i as f32 * 2.0).sin();
                air.rot[th.i()] = rz(side * 13.0) * rx(if f.prone { -26.0 } else { 58.0 } + 11.0 * kick);
                air.rot[sh.i()] = rx(if f.prone { -48.0 } else { -36.0 } + 12.0 * kick);
                air.rot[ft.i()] = rx(-24.0);
            }
            let from = pose.shift;
            for i in 0..NB {
                pose.rot[i] = pose.rot[i].slerp(air.rot[i], away).slerp(q.rot[i], home);
            }
            pose.shift = from.lerp(q.shift, ease(u));
            pose.shift.y = (from.y + f.up * f.t - 156.8 * f.t * f.t).max(q.shift.y);
            let after = (f.t - f.secs).max(0.0);
            if after > 0.0 {
                pose.shift.y += 2.4 * k * (after * 11.0).sin().max(0.0) * (-after / 0.10).exp();
            }
        }
    }

    /// On the way down and on the way up again: over the ground, all of them.
    pub(super) fn above_ground(&self, pose: &mut Pose, d: &Drive) {
        let low = self.lowest(&Frames::solve(&self.rest, pose)) - self.floor_at(Vec3::ZERO, d) - 0.2 * self.shape.s;
        pose.shift.y -= low.min(0.0);
    }

    /// Fallen on the face: whoever was struck from behind.
    pub(super) fn face_down(&self, q: &mut Pose, d: &Drive, breath: f32) {
        let s = &self.shape;
        let k = s.s;
        let hip = self.rest.at(B::Pelvis).y;
        let deep = s.torso(4.0).hf.max(s.torso(11.0).hf);
        q.shift = Vec3::new(0.0, d.seat * 32.0 + deep + 0.5 * k - hip, 4.0 * k);
        q.rot[B::Pelvis.i()] = euler([90.0, -10.0, 7.0]);
        q.rot[B::Spine.i()] = euler([-3.0, -5.0, 0.0]);
        q.rot[B::Chest.i()] = euler([-5.0 - breath, -7.0, 0.0]);
        // (a head is thicker than a chest: it lies on its cheek, bent back a little)
        q.rot[B::Neck.i()] = euler([-20.0, 24.0, 4.0]);
        q.rot[B::Head.i()] = euler([-8.0, 44.0, 6.0]);
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            let [th, sh, ft, _] = B::leg(side);
            q.rot[th.i()] = rz(side * [7.0, 20.0][i]) * rx([2.0, 20.0][i]);
            q.rot[sh.i()] = rx([-8.0, -38.0][i]);
            q.rot[ft.i()] = rx(-52.0) * ry(side * -20.0);
        }
        let mut fr = Frames::solve(&self.rest, q);
        for i in 0..2 {
            let side = if i == 0 { -1.0f32 } else { 1.0 };
            // one flung up beside the head, one down by the hip
            let o = if i == 0 { [7.5, 9.5] } else { [6.0, -11.0] };
            let p = fr.pos(B::arm(side)[1]) + fr.rot(B::Chest) * Vec3::new(side * o[0], o[1], 0.0) * k;
            let at = Vec3::new(p.x, d.seat * 32.0 + 1.0 * k, p.z);
            self.reach(q, &mut fr, side, at, 1.0, P::Down, 0.3, A::Tgt);
        }
    }

    /// What somebody on the ground does about it: holds the place, draws up the knees, rolls the flames out, twitches.
    pub(super) fn grounded(&mut self, q: &mut Pose, d: &Drive) {
        let s = self.shape.clone();
        let k = s.s;
        let st = &self.reels;
        let t = st.clock;
        let minds = st.minds.x.clamp(0.0, 1.0);
        let down = d.stance == Stance::Down;
        let landed = st.fall.map_or(1.0, |f| ease((f.t - f.secs) / 0.35));
        let prone = down && st.prone;
        let m = st.side();
        let mut roll = 0.0f32;
        let bend = |q: &mut Pose, b: B, r: Quat| q.rot[b.i()] = r * q.rot[b.i()];
        // as long as there is current in them they are a bridge from the back of the head to the heels
        let jolted = st.busy.filter(|b| b.how == Harm::Shock && b.at & (TRUNK | NECK | HEAD) != 0);
        let lets_go = |b: &Busy| if d.make.is_some() { b.grips } else { 0.95 };
        let bridge = jolted.map_or(0.0, |b| ease(b.t / 0.06) * (1.0 - ease((b.u() - if d.make.is_some() { b.grips - 0.07 } else { 0.88 }) / 0.10))) * if d.stance == Stance::Side { 0.0 } else { landed };
        if down && st.lit {
            // over and over, and back again
            let u = st.fall.map_or(t, |f| (f.t - f.secs * 0.8).max(0.0));
            roll = TAU * (u * 1.7).sin();
            q.shift.x += roll * 2.1 * k;
            for b in [B::Spine, B::Chest] {
                q.rot[b.i()] = rx(-7.0);
            }
            q.rot[B::Neck.i()] = rx(-14.0);
            q.rot[B::Head.i()] = Quat::IDENTITY;
            for side in [-1.0f32, 1.0] {
                let [th, sh, ft, _] = B::leg(side);
                let j = (t * 9.0 + side).sin();
                q.rot[th.i()] = rx(16.0 + 9.0 * j) * rz(side * 1.0);
                q.rot[sh.i()] = rx(-26.0 - 14.0 * j);
                q.rot[ft.i()] = rx(-20.0);
            }
        } else if let Some(b) = st.busy.filter(|b| b.t < 8.0) {
            // holding it, and never lying quite still
            let from = if jolted.is_some() { lets_go(&b) * b.slow } else { 0.25 };
            let w = ease((b.t - from) / 0.6) * ease((8.0 - b.t) / 1.6) * minds * landed * if prone { 0.0 } else { 1.0 };
            let rock = (t * 2.3).sin() + 0.4 * (t * 5.1).sin();
            // (curl, how far over, each knee up: the struck side's and the other's)
            let (curl, over, up) = match b.at {
                a if a & LEG != 0 => (22.0, -26.0, [84.0, 26.0]),
                a if a & ARM != 0 => (14.0, -50.0, [46.0, 24.0]),
                a if a & (HEAD | NECK) != 0 => (16.0, 58.0, [52.0, 34.0]),
                _ => (22.0, 72.0, [80.0, 58.0]),
            };
            roll = (over * m + 6.0 * rock).to_radians() * w;
            for (b, x) in [(B::Spine, 0.8), (B::Chest, 0.8), (B::Neck, 0.6)] {
                bend(q, b, rx(-(curl + 3.0 * rock) * x * w));
            }
            for side in [-1.0f32, 1.0] {
                let [th, sh, ft, _] = B::leg(side);
                let u = up[(side != m) as usize] + 9.0 * (t * 3.1 + side * 1.3).sin();
                q.rot[th.i()] = q.rot[th.i()].slerp(rz(side * 5.0) * rx(u), w);
                q.rot[sh.i()] = q.rot[sh.i()].slerp(rx(-u * 1.22), w);
                q.rot[ft.i()] = q.rot[ft.i()].slerp(rx(-26.0), w);
            }
        }
        if roll != 0.0 {
            q.rot[B::Pelvis.i()] = Quat::from_rotation_z(roll) * q.rot[B::Pelvis.i()];
        }
        if bridge > 0.01 {
            let j = |n: f32| jit(t, 12.0, n) * 3.4 * bridge;
            for (n, (b, x)) in [(B::Spine, 17.0), (B::Chest, 17.0), (B::Neck, 16.0), (B::Head, 12.0)].into_iter().enumerate() {
                q.rot[b.i()] = q.rot[b.i()].slerp(rx(x), bridge) * rx(j(n as f32)) * rz(j(n as f32 + 4.0) * 0.6);
            }
            for side in [-1.0f32, 1.0] {
                let [th, sh, ft, _] = B::leg(side);
                q.rot[th.i()] = q.rot[th.i()].slerp(rz(side * 4.0) * rx(-19.0 + j(8.0 + side)), bridge);
                q.rot[sh.i()] = q.rot[sh.i()].slerp(rx(-3.0), bridge);
                q.rot[ft.i()] = q.rot[ft.i()].slerp(rx(-34.0), bridge);
            }
        }
        // what is left of the current
        let left = (d.shock * 1.2).min(1.0) * (1.0 - bridge);
        if left > 0.02 {
            let f = [0.0, 1.0, 2.0, 3.0].map(|n| fits(t, n) * left);
            bend(q, B::Spine, rx(13.0 * f[0] + jit(t, 11.0, 0.0) * 3.0 * left));
            bend(q, B::Chest, rx(10.0 * f[0] + jit(t, 11.0, 1.0) * 3.0 * left));
            bend(q, B::Neck, rx(12.0 * f[1] + jit(t, 11.0, 2.0) * 4.0 * left));
            for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
                let [th, sh, ..] = B::leg(side);
                bend(q, th, rx(26.0 * f[2 + i] + jit(t, 11.0, 3.0 + side) * 3.0 * left));
                bend(q, sh, rx(-22.0 * f[2 + i]));
            }
        }
        if s.born.is_some() {
            if down || roll.abs() > 0.02 || bridge > 0.01 { self.laid_out(q, d, roll, bridge, prone); }
            return;
        }
        if d.make.is_some() && down {
            // (it is the neck that gives for a head like that, and not the whole of them that lies on it)
            let (_, low) = self.lowest_of(&Frames::solve(&self.rest, q), false);
            self.rests(q, low + 0.2 * k, 1.0 - bridge, Vec3::ZERO);
        }
        if down || roll.abs() > 0.02 || bridge > 0.01 {
            // and all of it on top of the ground
            let low = self.lowest(&Frames::solve(&self.rest, q)) - (d.seat * 32.0 + 0.2 * k);
            q.shift.y -= if roll.abs() > 0.5 { low } else { low.min(0.0) + low.max(0.0) * bridge };
        }
    }

    /// The lowest point of head, trunk and legs: the body's own space.
    pub(super) fn lowest(&self, fr: &Frames) -> f32 {
        self.lowest_of(fr, true).1
    }
    /// The same, and what it is that is so low; with the head or without.
    pub(super) fn lowest_of(&self, fr: &Frames, head: bool) -> (B, f32) {
        let s = &self.shape;
        if s.born.is_some() {
            return self.lowest_flesh(fr, head, false);
        }
        let (hh, hw) = (s.head_h, s.head_w * 0.5 - 0.3);
        let mut y = (B::Root, f32::MAX);
        let mut see = |b: B, p: Vec3| {
            let v = fr.skin(&self.rest, b.i()).transform_point3(p).y;
            if v < y.1 {
                y = (b, v);
            }
        };
        for x in [-hw, hw].into_iter().filter(|_| head) {
            for z in [-hw, hw] {
                see(B::Head, Vec3::new(x, s.chin + 0.8, z));
                see(B::Head, Vec3::new(x, s.chin + hh - 0.4, z));
            }
        }
        if !self.has_trunk() {
            return y;
        }
        for (b, row) in [(B::Chest, 1.0), (B::Chest, 5.0), (B::Spine, 11.5), (B::Pelvis, 16.0), (B::Pelvis, 19.0)] {
            let q = s.torso(row);
            for x in [-0.85, 0.85] {
                see(b, Vec3::new(x * q.hw, q.y, -q.hf));
                see(b, Vec3::new(x * q.hw, q.y, q.hb));
            }
        }
        for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            // (nobody lies on a leg that is not there)
            if !self.has_leg(i) {
                continue;
            }
            let [_, sh, ft, _] = B::leg(side);
            let (knee, foot, q) = (s.leg(side, 13.0), s.leg(side, 24.0), s.leg_at(side));
            for z in [-knee.hf, knee.hb] {
                see(sh, Vec3::new(knee.cx, knee.y, z));
            }
            for z in [-q.foot_len * 0.55, q.foot_len * 0.28] {
                see(ft, Vec3::new(foot.cx, q.sole + 0.2, z));
            }
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::shape::Condition;
    use crate::genome::{Genome, Pheno, Population, HUMAN};
    use bloom_arms::{Class, Piece};

    fn somebody(male: bool, years: f32) -> Animator {
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(3)));
        Animator::new(Shape::new(&p, &Condition::natural(&p, years)), Style::default(), true, 1)
    }
    fn drive<'a>(g: Ground<'a>, stance: Stance) -> Drive<'a> {
        Drive {
            pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance, act: Act::None, rate: 1.0, tgt: None, gaze: Some(Vec3::new(0.2, 1.4, -3.0)), mood: Mood::default(), signs: Signs { light: 1.0, ..Default::default() }, talk: 0.0, hurt: [0.0; 6],
            shock: 0.0, seat: if stance == Stance::Sit { 0.45 } else { 0.0 }, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: g,
        }
    }
    /// `round`: 0 from in front, a half from behind.
    fn blow(part: Part, how: Harm, force: f32, round: f32) -> Reel {
        let (s, c) = (round * TAU).sin_cos();
        Reel { part, how, force, t: 0.0, dir: Vec3::new(-s, 0.0, c), n: 1, at: [round, 0.5] }
    }
    const FLAT: fn(f32, f32, f32) -> (f32, Vec3) = |_, _, _| (0.0, Vec3::Y);

    /// Whatever strikes them, wherever, and however they were at the time: nobody comes to pieces and nobody goes
    /// through the floor.
    #[test]
    fn every_blow_everywhere() {
        let mut bad = vec![];
        let mut look = |a: &Animator, soft: bool, what: &dyn Fn() -> String| {
            for (i, m) in a.frames.0.iter().enumerate() {
                let t: Vec3 = m.translation.into();
                assert!(t.is_finite() && t.length() < 160.0, "{} {t}: {}", NAMES[i], what());
            }
            let low = a.lowest(&a.frames);
            let hands = [false, true].map(|r| a.grip(r).translation.y);
            // (a bed gives a little under whoever drops into it)
            if low < if soft { -2.8 } else { -1.2 } || hands[0].min(hands[1]) < -0.6 {
                bad.push(format!("{}: {low:.1}, hands {:.1} and {:.1}", what(), hands[0], hands[1]));
            }
        };
        for st in [Stance::Stand, Stance::Sit, Stance::Kneel, Stance::Floor, Stance::Down, Stance::Lie] {
            for how in Harm::ALL {
                for (i, part) in Part::ALL.into_iter().enumerate() {
                    let mut a = somebody((i + how as usize) % 2 == 0, 30.0);
                    let mut d = drive(&FLAT, st);
                    for _ in 0..6 {
                        a.update(0.1, &d);
                    }
                    let round = if (i + how as usize / 2) % 2 == 0 { 0.03 } else { 0.47 };
                    let mut r = blow(part, how, [0.3, 0.7, 1.1][(i + how as usize) % 3], round);
                    let end = if st == Stance::Stand { 46 } else { 24 };
                    for f in 0..end {
                        r.t = f as f32 / 15.0;
                        d.reel = Some(r);
                        // struck hard, they are down before they know it, and up again after a while
                        d.stance = if st == Stance::Stand && r.force > 1.0 && f < 24 { Stance::Down } else { st };
                        a.update(1.0 / 15.0, &d);
                        look(&a, st == Stance::Lie, &|| format!("{how:?} on the {part:?}, {st:?}, {:.1} s", r.t));
                    }
                }
            }
        }
        // (every so many of them, so that one sees all sorts)
        let some: Vec<String> = bad.iter().step_by((bad.len() / 40).max(1)).cloned().collect();
        assert!(bad.is_empty(), "{} times, in texels:\n  {}", bad.len(), some.join("\n  "));
    }

    /// The smaller ones take it as anybody would, and get over it.
    #[test]
    fn all_sizes() {
        for years in [7.0, 13.0, 81.0] {
            for (i, part) in Part::ALL.into_iter().enumerate() {
                let mut a = somebody(i % 2 == 0, years);
                let mut d = drive(&FLAT, Stance::Stand);
                a.update(0.1, &d);
                for f in 0..30 {
                    d.reel = Some(Reel { t: f as f32 * 0.1, ..blow(part, Harm::Blunt, 0.4, 0.0) });
                    a.update(0.1, &d);
                    assert!(a.frames.0.iter().all(|m| m.translation.is_finite()) && a.lowest(&a.frames) > -1.2, "{years} years old, the {part:?}");
                }
            }
        }
    }

    /// Sooner or later there is nothing left of it, and they stand as they stood.
    #[test]
    fn it_passes() {
        for (n, row) in ROWS.iter().enumerate() {
            let how = Harm::ALL.into_iter().find(|h| row.how >> *h as u32 & 1 == 1).unwrap();
            let Some(part) = Part::ALL.into_iter().find(|p| place_of(*p).0 & row.at != 0) else { continue };
            assert!(matches!(row.v.last(), Some(K(_, Over))) && row.v.windows(2).all(|w| w[0].0 <= w[1].0 + 0.121), "row {n} is not in order, or has no end");
            let mut a = somebody(false, 30.0);
            let mut b = somebody(false, 30.0);
            let mut d = drive(&FLAT, Stance::Stand);
            for f in 0..150 {
                b.update(0.1, &d);
                a.update(0.1, &Drive { reel: Some(Reel { t: f as f32 * 0.1, ..blow(part, how, 0.8, if row.side == B_ { 0.5 } else { 0.0 }) }), ..drive(&FLAT, Stance::Stand) });
            }
            d.gaze = None;
            assert!(!a.reels.on, "{how:?} on the {part:?} never ends");
            for x in [B::Pelvis, B::Chest, B::HandL, B::HandR, B::FootL] {
                let far = (a.frames.pos(x) - b.frames.pos(x)).length();
                assert!(far < 3.5, "{how:?} on the {part:?}: {x:?} is still {far:.1} off");
            }
        }
    }

    /// So it does in whoever runs on current, however long it has them: every one of those rows is in order and comes to an
    /// end; the finer the work the longer it is about it; and afterwards there they stand.
    #[test]
    fn it_passes_in_iron_too() {
        use super::super::gait::tests::one;
        use crate::droid::{code::Cast, Class, Droid};
        let mut held = [0.0f32; 5];
        for (n, row) in IRON.iter().enumerate() {
            assert!(row.who != 0 && matches!(row.v.last(), Some(K(_, Over))) && row.v.windows(2).all(|w| w[0].0 <= w[1].0), "row {n} is not in order, or has no end");
            for class in Class::ALL.into_iter().filter(|c| row.who >> *c as u8 & 1 == 1) {
                let Some(how) = Harm::ALL.into_iter().find(|h| row.how >> *h as u32 & 1 == 1) else { continue };
                let Some(part) = Part::ALL.into_iter().find(|p| place_of(*p).0 & row.at != 0) else { continue };
                let (mut a, m) = one(&Droid::new(class, 0, &mut Rng::new(5)), &Cast::plain(), 1);
                let (mut b, _) = one(&Droid::new(class, 0, &mut Rng::new(5)), &Cast::plain(), 1);
                let mut had = 0.0f32;
                for f in 0..300 {
                    let d = Drive { make: Some(&m), ..drive(&FLAT, Stance::Stand) };
                    b.update(0.05, &d);
                    a.update(0.05, &Drive { reel: Some(Reel { t: f as f32 * 0.05, ..blow(part, how, 0.8, 0.0) }), ..d });
                    had += a.reels.busy.is_some_and(|b| b.how == Harm::Shock && b.u() < b.grips) as i32 as f32 * 0.05;
                }
                assert!(!a.reels.on, "{class:?}: {how:?} on the {part:?} never ends");
                for x in [B::Pelvis, B::Chest, B::HandL, B::HandR] {
                    let far = (a.frames.pos(x) - b.frames.pos(x)).length() / a.shape.s;
                    assert!(far < 4.5, "{class:?}: {how:?} on the {part:?}: {x:?} is still {far:.1} off");
                }
                if how == Harm::Shock && row.at == ANY {
                    held[class as usize] = had;
                }
            }
        }
        let [basic, fem, nan, labor, _] = held;
        assert!(nan > 2.4 && nan > 1.4 * fem && fem > basic && basic > 2.0 * labor, "how long it has each of them: {held:?}");
    }

    /// One look at where a hand is tells where it hurts.
    #[test]
    fn a_hand_finds_the_place() {
        for (part, round, by) in [(Part::Belly, 0.0, 1.0), (Part::Chest, 0.06, 1.3), (Part::Chest, 0.94, 1.3), (Part::Hips, 0.1, 1.0), (Part::ForeArmL, 0.0, 1.2), (Part::ForeArmR, 0.0, 1.2), (Part::UpArmL, 0.0, 1.4), (Part::ThighR, 0.0, 1.4), (Part::ShinL, 0.0, 2.2), (Part::Head, 0.06, 1.0), (Part::Neck, 0.0, 1.0)] {
            for male in [false, true] {
                let mut a = somebody(male, 30.0);
                let mut d = drive(&FLAT, Stance::Stand);
                for _ in 0..30 {
                    a.update(1.0 / 60.0, &d);
                }
                let mut t = 0.0;
                while t < by {
                    d.reel = Some(Reel { t, ..blow(part, Harm::Gun, 0.5, round) });
                    a.update(1.0 / 60.0, &d);
                    t += 1.0 / 60.0;
                }
                let s = a.reels.busy.unwrap().spot;
                let p = a.frames.skin(&a.rest, s.bone.i()).transform_point3(s.p);
                let near = [false, true].map(|r| (Vec3::from(a.grip(r).translation) - p).length()).into_iter().fold(99.0, f32::min);
                assert!(near < a.palm(1.0) + 3.6 * a.shape.s, "{part:?} ({}): the nearest hand is {near:.1} texels away", if male { "a man" } else { "a woman" });
            }
        }
    }

    /// Current in an arm: stiff and out from the side, shaking; then it hangs, and the other hand comes for it.
    #[test]
    fn current_takes_an_arm() {
        let mut a = somebody(false, 30.0);
        let mut d = drive(&FLAT, Stance::Stand);
        for _ in 0..60 {
            a.update(1.0 / 60.0, &d);
        }
        let arm = |a: &Animator| [B::UArmL, B::FArmL, B::HandL].map(|b| a.frames.pos(b));
        let straight = |v: [Vec3; 3]| (v[1] - v[0]).normalize().dot((v[2] - v[1]).normalize());
        let (mut way, mut last, mut hung) = (0.0, Vec3::ZERO, false);
        for f in 0..180 {
            let t = f as f32 / 60.0;
            d.reel = Some(Reel { t, ..blow(Part::ForeArmL, Harm::Shock, 0.6, 0.75) });
            d.woe.limp = [(1.0 - 0.055 * t).max(0.0), 0.0, 0.0, 0.0];
            a.update(1.0 / 60.0, &d);
            let v = arm(&a);
            if (0.15..0.5).contains(&t) {
                assert!(straight(v) > 0.93, "bent at {t:.2} s: {v:?}");
                assert!(v[2].x < v[0].x - 5.0, "not out from the side at {t:.2} s: {v:?}");
                way += (v[2] - last).length();
            }
            last = v[2];
            // (it swings, and is taken hold of soon enough)
            hung |= (0.7..1.1).contains(&t) && v[2].y < v[1].y - 4.0 && v[1].y < v[0].y - 4.0;
        }
        assert!(hung, "it ought to hang for a moment");
        assert!(way > 6.0, "it hardly shakes: {way:.1} texels in a third of a second");
        let (v, h) = (arm(&a), Vec3::from(a.grip(true).translation));
        let near = [0.5, 0.65, 0.8, 1.0].map(|k| (v[1].lerp(v[2], k) - h).length()).into_iter().fold(99.0, f32::min);
        assert!(near < 4.5, "the other hand is {near:.1} texels from the arm");
    }

    /// Whatever strikes them, what they hold stays in the hand that holds it.
    #[test]
    fn fists_stay_on_the_grip() {
        for (class, what) in [(Class::Rifle, wield::Do::Aim), (Class::Pistol, wield::Do::Aim), (Class::Rifle, wield::Do::Carry), (Class::Sword, wield::Do::Ready)] {
            for how in [Harm::Gun, Harm::Club, Harm::Shock, Harm::Blast, Harm::Whip] {
                for part in Part::ALL {
                    let mut a = somebody(true, 30.0);
                    let mut g = wield::Grasp::of(Piece::plain(class));
                    (g.what, g.at) = (what, Some(Vec3::new(0.0, 1.3, -8.0)));
                    for f in 0..80 {
                        g.t = f as f32 / 60.0;
                        let mut d = drive(&FLAT, Stance::Stand);
                        d.arm = Some(&g);
                        if f >= 40 {
                            d.reel = Some(Reel { t: (f - 40) as f32 / 60.0, ..blow(part, how, 0.5, 0.0) });
                        }
                        a.update(1.0 / 60.0, &d);
                        if f >= 40 {
                            let w = a.weapon().expect("in hand").at.translation;
                            let off = (w - a.grip(true).translation).length();
                            assert!(off < 1.6, "{class:?} {what:?}, {how:?} on the {part:?}: {off:.1} texels out of the hand {:.2} s after", (f - 40) as f32 / 60.0);
                        }
                    }
                }
            }
        }
    }

    /// Doubled up, bowed, shaking: the feet stay where they were put.
    #[test]
    fn feet_hold_still() {
        for (how, part) in [(Harm::Club, Part::Belly), (Harm::Gun, Part::Chest), (Harm::Shock, Part::Chest), (Harm::Shock, Part::ForeArmR), (Harm::Sonic, Part::Head), (Harm::Cold, Part::Chest), (Harm::Edge, Part::ForeArmL)] {
            let mut a = somebody(false, 30.0);
            let mut d = drive(&FLAT, Stance::Stand);
            for _ in 0..90 {
                a.update(1.0 / 60.0, &d);
            }
            let was = a.feet;
            for f in 0..150 {
                d.reel = Some(Reel { t: f as f32 / 60.0, ..blow(part, how, 0.5, 0.0) });
                a.update(1.0 / 60.0, &d);
                for (i, b) in [B::ToeL, B::ToeR].into_iter().enumerate() {
                    if a.feet[i].t < 1.0 || (a.feet[i].pos - was[i].pos).length() > 0.001 {
                        continue; // (they may take a step of their own)
                    }
                    let toe = a.frames.pos(b) / 32.0;
                    let far = Vec3::new(toe.x - was[i].pos.x, 0.0, toe.z - was[i].pos.z).length();
                    assert!(far < 0.115 && toe.y.abs() < 0.07, "{how:?} on the {part:?}: a toe is {far:.3} m from its foot and {:.3} m up after {:.2} s", toe.y, f as f32 / 60.0);
                }
            }
        }
    }

    /// One's own arms: struck, they jerk; gone dead, they drop out of sight, and what they were holding out goes too.
    #[test]
    fn ones_own_arms() {
        let mut a = somebody(false, 30.0);
        let eye = Vec3::new(0.0, a.shape.h * 0.925, 0.0);
        let hold = Vec3::new(8.6, eye.y - 14.5, -13.0);
        let run = |limp: f32, how: Harm, secs: f32, a: &mut Animator| {
            let mut t = 0.0;
            let (mut most, mut gone) = (0.0f32, false);
            while t < secs {
                let mut d = drive(&FLAT, Stance::Stand);
                d.view = Some(wield::View { eye, sight: 0.0, turn: [0.0; 2], run: 0.0 });
                d.reel = Some(Reel { t, n: how as u32 + 1, ..blow(Part::ForeArmR, how, 0.6, 0.0) });
                d.woe.limp = [0.0, if t > 0.0 { limp } else { 0.0 }, 0.0, 0.0];
                a.update(1.0 / 60.0, &d);
                a.present(true, hold, 1.0, 0.35);
                assert!(a.frames.0.iter().all(|m| m.translation.is_finite()));
                let at = Vec3::from(a.grip(true).translation);
                // (under the lower edge of what one sees)
                (most, gone) = (most.max((at - hold).length()), gone || at.y - eye.y < (at.z - eye.z).min(-2.0) * 0.62);
                t += 1.0 / 60.0;
            }
            (most, gone)
        };
        let (jerk, _) = run(0.0, Harm::Gun, 0.5, &mut a);
        assert!(jerk > 3.0, "it hardly moved: {jerk:.1}");
        // (until the other hand comes for it)
        let (_, gone) = run(1.0, Harm::Shock, 1.1, &mut a);
        assert!(gone, "a dead arm is not held out");
    }
}
