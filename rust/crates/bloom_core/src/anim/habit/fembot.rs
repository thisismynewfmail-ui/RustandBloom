//! The fembots: in no hurry to leave one thing for the next, and all of a piece when they do. Every one of them has been in service somewhere, and goes on with it.

use super::*;
use crate::anim::clip::{A, P};
use crate::anim::own::{Look, Own, L, R};
use Effort::*;

pub(super) const ROWS: &[Habit] = &[
    Habit { id: "vesper", own: vesper, ..AS },
    Habit {
        id: "halcyon", pace: [0.95, 0.9, 1.0], does: &[(Behind, 1.4), (Slack, 0.4), (Brace, 2.0), (Arch, 0.6)], fear: Fear::GoesOn, own: halcyon,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [-2.0, 0.0, 0.0], fist: [-0.3; 2], ..EASY }, eyes: Eyes { you: 1.8, up: 1.4, secs: [0.9, 3.0], ..SEES },
        walk: [0.62, 0.8, 1.05, 0.7, 0.9], stands: Stands { hips: [2.0, 0.0, 0.0], head: [2.0, -4.0, -4.0], open: 2.0, arms: [-6.0, 6.0, 18.0, -16.0, 0.0], shift: 0.3, ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::LookAround, 1.6, 3.6), (Act::Nod, 0.5, 1.2)], blink: [1.2, 0.8, 1.0], dark: Dark { late: [0.5, 0.6, 0.2, 0.9, 0.3], slow: 0.9, back: [-6.0, -10.0, -17.0], head: [-4.0, -12.0, -26.0] }, ..AS
    },
    Habit {
        id: "rosalind", pace: [0.8, 0.9, 1.4], size: [0.75, 0.8], does: &[(Hark, 2.6), (Arch, 0.4), (Wrench, 0.6), (Shudder, 0.6)], fear: Fear::GoesOn, skirted: true, own: rosalind,
        hangs: Hangs { back: [5.0, 0.0, 0.0], head: [8.0, 0.0, -4.0], up: [2.0; 2], fist: [0.1; 2], wrist: [[-16.0, 0.0, 0.0]; 2], ..EASY }, eyes: Eyes { down: 1.8, hands: 1.4, you: 0.7, secs: [0.8, 2.8], ..SEES },
        walk: [0.55, 0.6, 0.90, 0.5, 0.9], stands: Stands { back: [6.0, 0.0, 0.0], head: [8.0, -4.0, -6.0], up: 3.0, open: -8.0, arms: [-6.0, 14.0, 52.0, -14.0, 8.0], shift: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::Think, 1.0, 5.0), (Act::CheckNails, 0.5, 3.0), (Act::Write, 0.9, 4.2)], dark: Dark { late: [0.0, 0.0, -0.3, -0.1, 0.0], slow: 0.8, back: [8.0, -10.0, -10.0], head: [22.0, -12.0, -22.0] }, ..AS
    },
    Habit {
        id: "kestrel", pace: [0.6, 0.45, 1.7], size: [0.95, 1.2], does: &[(Run, 6.0), (Kick, 3.0), (Slack, 0.2), (Crane, 1.8), (Arch, 0.4)], fear: Fear::Fights, own: kestrel,
        hangs: Hangs { back: [9.0, 0.0, 0.0], head: [-8.0, 0.0, 0.0], fist: [0.2; 2], feet: -8.0, knees: 7.0, ..EASY }, eyes: Eyes { next: 1.6, work: 1.6, secs: [0.4, 1.4], ..SEES },
        walk: [0.6, 1.8, 1.05, 1.4, 0.9], stands: Stands { hips: [4.0, 0.0, 0.0], back: [9.0, 0.0, 0.0], head: [0.0, -4.0, -5.0], toes: 0.35, open: -2.0, arms: [-3.0, 4.0, 40.0, -20.0, 12.0], fidget: 4.0, shift: 0.7, ..UPRIGHT },
        idles: &[(Act::None, 1.6, 1.8), (Act::Tap, 1.6, 2.4), (Act::LookAround, 1.2, 3.6), (Act::Bounce, 0.5, 1.9), (Act::Stretch, 0.5, 3.2)], blink: [0.8, 0.6, 1.0], frame: [0.8, 1.3], dark: Dark { late: [-0.3, -0.4, 0.0, 0.0, 0.3], slow: 0.7, back: [10.0, 0.0, -17.0], head: [10.0, -12.0, -10.0] }, ..AS
    },
    Habit {
        id: "mirage", pace: [1.35, 1.3, 0.8], does: &[(Reach, 2.6), (Wrench, 0.4), (Kick, 0.2), (Twist, 0.7)], still: 0.5, fear: Fear::Freezes, own: mirage,
        hangs: Hangs { back: [-5.0, 0.0, 5.0], head: [-3.0, 12.0, -8.0], up: [-4.0, 1.0], fist: [-0.3; 2], wrist: [[20.0, 0.0, 10.0], [-12.0, 0.0, 0.0]], feet: 10.0, ..EASY }, eyes: Eyes { next: 4.0, you: 0.8, secs: [2.4, 8.0], ..SEES },
        walk: [0.9, 0.4, 1.06, 0.6, 0.9], stands: Stands { hips: [0.0, 6.0, 0.0], back: [-3.0, 8.0, 3.0], head: [-2.0, -18.0, 4.0], open: 5.0, arms: [4.0, 0.0, 14.0, 10.0, -8.0], shift: 0.8, ..UPRIGHT },
        idles: &[(Act::None, 6.0, 8.0), (Act::HandOnHip, 1.2, 8.0), (Act::SeeHand, 0.8, 4.4)], blink: [2.4, 1.4, 1.0], dark: Dark { late: [0.2, 0.3, 0.2, 0.4, 0.6], slow: 1.2, back: [-2.0, 14.0, 0.0], head: [-4.0, 20.0, -4.0] }, ..AS
    },
    Habit {
        id: "saffron", pace: [0.85, 0.7, 1.2], size: [1.1, 1.1], does: &[(Wrench, 1.5), (Reach, 1.5), (Slack, 0.4)], fear: Fear::Fights, own: saffron,
        hangs: Hangs { back: [0.0, 0.0, 0.0], head: [-7.0, 0.0, 4.0], up: [1.0; 2], fist: [0.1, 0.45], ..EASY }, eyes: Eyes { you: 2.0, next: 2.2, secs: [0.6, 2.4], ..SEES },
        walk: [0.8, 1.8, 0.92, 1.1, 1.8], stands: Stands { hips: [2.0, 0.0, 0.0], back: [3.0, 0.0, 0.0], head: [0.0, -4.0, -2.0], open: -3.0, arms: [4.0, 6.0, 34.0, -16.0, 20.0], shift: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.6), (Act::HandsOnHips, 1.8, 6.0), (Act::WipeBrow, 1.0, 1.7), (Act::LookAround, 1.0, 3.6)], dark: Dark { late: [0.2, 0.2, 0.4, 0.2, 0.2], slow: 1.0, back: [2.0, 0.0, -28.0], head: [8.0, -24.0, -44.0] }, ..AS
    },
    Habit {
        id: "juno", pace: [1.2, 1.3, 0.8], size: [0.75, 0.7], does: &[(Wrench, 0.4), (Kick, 0.1), (Shudder, 0.1), (Reach, 2.0), (Hark, 1.8)], still: 0.4, fear: Fear::Calm, skirted: true, own: juno,
        hangs: Hangs { back: [-1.0, 0.0, 0.0], head: [4.0, 0.0, 0.0], up: [-3.0; 2], fist: [-0.05; 2], ..EASY }, eyes: Eyes { next: 3.0, you: 1.2, up: 0.3, secs: [1.8, 4.2], ..SEES },
        walk: [0.45, 0.5, 1.04, 0.55, 1.4], stands: Stands { hips: [2.0, 0.0, 0.0], back: [3.0, 0.0, 0.0], head: [4.0, -4.0, -5.0], open: -4.0, arms: [-5.0, 8.0, 38.0, -20.0, 8.0], shift: 0.25, ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::CrossArms, 1.2, 7.0), (Act::LookAround, 1.4, 3.6)], blink: [1.2, 0.8, 1.0], frame: [1.8, 0.6], dark: Dark { late: [0.3, 0.2, 0.1, 0.5, 0.4], slow: 1.0, back: [0.0, -20.0, -17.0], head: [4.0, -18.0, -26.0] }, ..AS
    },
    Habit {
        id: "onyx", pace: [1.5, 1.8, 0.7], size: [0.7, 0.6], does: &[(Wrench, 0.3), (Kick, 0.0), (Twist, 0.4), (Slack, 1.4), (Hush, 2.4), (Shudder, 0.4)], still: 0.7, fear: Fear::Calm, own: onyx,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [17.0, 0.0, 0.0], up: [-4.0; 2], fist: [0.5; 2], ..EASY }, eyes: Eyes { down: 3.0, up: 0.1, you: 0.6, secs: [3.0, 9.0], ..SEES },
        walk: [0.4, 0.2, 0.80, 0.25, 0.9], stands: Stands { hips: [2.0, 0.0, 0.0], back: [4.0, 0.0, 0.0], head: [18.0, -4.0, -5.0], open: -4.0, arms: [-7.0, 12.0, 44.0, -22.0, 24.0], shift: 0.2, ..UPRIGHT },
        idles: &[(Act::None, 8.0, 10.0), (Act::Bow, 0.7, 2.2), (Act::Pray, 0.8, 6.0)], blink: [1.5, 1.8, 1.0], frame: [2.0, 0.5], dark: Dark { late: [0.6, 0.1, 0.5, 0.0, -0.4], slow: 1.5, back: [22.0, -10.0, -17.0], head: [20.0, -12.0, -26.0] }, ..AS
    },
    Habit {
        id: "tallow", pace: [0.8, 0.8, 1.2], does: &[(Shudder, 3.0), (Behind, 1.4), (Curl, 2.0), (Arch, 0.3), (Crane, 1.6)], fear: Fear::Shakes, own: tallow,
        hangs: Hangs { hips: [0.0, 0.0, -4.0], back: [4.0, -8.0, 6.0], head: [7.0, 10.0, -6.0], up: [6.0, -1.0], fist: [0.15, 0.3], ..EASY }, eyes: Eyes { next: 2.4, you: 1.6, secs: [0.5, 1.7], ..SEES },
        walk: [1.2, 1.4, 0.84, 0.8, 1.9], stands: Stands { hips: [2.0, 0.0, 3.0], back: [8.0, -8.0, 4.0], head: [8.0, 8.0, -8.0], up: 5.0, open: -12.0, arms: [-4.0, 8.0, 36.0, -18.0, 16.0], fidget: 5.0, shift: 1.2, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.4), (Act::Fidget, 1.6, 3.6), (Act::FixHair, 0.8, 2.0), (Act::HugSelf, 0.7, 4.0)], blink: [0.6, 0.7, 2.0], dark: Dark { late: [0.1, 0.2, 0.1, 0.1, 0.3], slow: 1.4, back: [4.0, 6.0, 6.0], head: [6.0, 24.0, 6.0] }, ..AS
    },
    Habit {
        id: "isolde", pace: [1.35, 0.9, 0.7], size: [1.05, 1.0], does: &[(Hark, 4.0), (Arch, 1.6), (Kick, 0.1), (Slack, 1.4)], fear: Fear::GoesOn, own: isolde,
        hangs: Hangs { back: [-5.0, 0.0, 0.0], head: [-12.0, 0.0, 9.0], up: [-2.0; 2], fist: [-0.15; 2], wrist: [[16.0, 0.0, 20.0]; 2], ..EASY }, eyes: Eyes { up: 3.0, you: 0.7, secs: [2.0, 7.0], ..SEES },
        walk: [0.9, 0.7, 0.96, 0.9, 0.9], stands: Stands { back: [-1.0, 0.0, 0.0], head: [-6.0, -4.0, 4.0], open: 4.0, arms: [2.0, 4.0, 20.0, -4.0, 0.0], breath: 2.0, ..UPRIGHT },
        idles: &[(Act::None, 3.6, 5.0), (Act::Sigh, 1.0, 2.8), (Act::Call, 1.4, 5.0)], blink: [1.6, 2.0, 1.0], dark: Dark { late: [0.3, 0.5, 0.5, 0.3, 1.1], slow: 1.5, back: [-4.0, 0.0, 8.0], head: [-10.0, 0.0, 6.0] }, ..AS
    },
    Habit {
        id: "pixel", pace: [0.65, 0.6, 1.6], size: [1.15, 1.1], does: &[(Twist, 2.0), (Kick, 1.6), (Crane, 1.4), (Hush, 0.3)], fear: Fear::GoesOn, own: pixel,
        hangs: Hangs { back: [2.0, 0.0, 0.0], head: [2.0, 0.0, -6.0], up: [3.0; 2], fist: [0.35; 2], wrist: [[-10.0, 0.0, -24.0]; 2], knees: 4.0, ..EASY }, eyes: Eyes { up: 2.4, you: 2.0, secs: [0.4, 1.6], ..SEES },
        walk: [0.8, 2.6, 0.88, 1.4, 1.4], stands: Stands { hips: [2.0, 0.0, 0.0], back: [6.0, 0.0, 0.0], head: [2.0, -4.0, 4.0], open: -4.0, arms: [-2.0, 10.0, 44.0, -18.0, 22.0], fidget: 4.0, ..UPRIGHT },
        idles: &[(Act::None, 2.0, 2.2), (Act::Bounce, 0.9, 1.9), (Act::Groove, 0.8, 4.0), (Act::LookAround, 1.2, 3.6), (Act::Twirl, 0.3, 1.5)], blink: [0.6, 0.5, 2.0], dark: Dark { late: [-0.2, -0.5, -0.4, 0.0, -0.8], slow: 0.55, back: [12.0, -10.0, -8.0], head: [14.0, -12.0, -18.0] }, ..AS
    },
    Habit {
        id: "marlowe", pace: [1.3, 1.2, 0.8], size: [0.8, 0.8], does: &[(Behind, 2.2), (Crane, 1.8), (Slack, 1.4), (Shudder, 0.0), (Arch, 0.4)], still: 0.3, fear: Fear::Calm, own: marlowe,
        hangs: Hangs { back: [6.0, 0.0, 4.0], head: [5.0, 0.0, -9.0], up: [1.0, -3.0], fist: [0.2, 0.2], ..EASY }, eyes: Eyes { work: 2.2, you: 1.8, next: 1.6, secs: [2.0, 6.0], ..SEES },
        walk: [0.6, 0.4, 0.96, 0.6, 1.3], stands: Stands { hips: [0.0, 0.0, 3.0], back: [9.0, 0.0, 3.0], head: [4.0, -4.0, -12.0], up: 2.0, open: -7.0, arms: [-4.0, 4.0, 22.0, -20.0, 30.0], shift: 0.9, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Slouch, 1.4, 7.0), (Act::CrossArms, 1.4, 7.0), (Act::LookAround, 1.0, 3.6)], blink: [1.4, 1.6, 1.0], dark: Dark { late: [0.2, 0.2, 0.1, 0.4, 1.5], slow: 1.1, back: [0.0, -10.0, -25.0], head: [2.0, -12.0, -40.0] }, ..AS
    },
    Habit {
        id: "calypso", pace: [0.95, 0.65, 1.0], size: [1.2, 1.25], does: &[(Wrench, 1.8), (Run, 3.0), (Kick, 2.4), (Hush, 3.0), (Reach, 1.8)], fear: Fear::Fights, own: calypso,
        hangs: Hangs { back: [-3.0, 0.0, 0.0], head: [-5.0, 0.0, 0.0], up: [-2.0; 2], ahead: -4.0, fist: [0.1; 2], ..EASY }, eyes: Eyes { up: 1.8, next: 1.6, secs: [0.8, 3.0], ..SEES },
        walk: [0.7, 1.7, 1.14, 1.5, 2.2], stands: Stands { back: [1.0, 0.0, 0.0], head: [0.0, -4.0, -5.0], open: 4.0, arms: [6.0, 2.0, 12.0, -16.0, 12.0], breath: 2.4, shift: 0.5, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 4.0), (Act::Shade, 1.6, 4.0), (Act::HandsOnHips, 1.4, 6.0), (Act::Stretch, 0.8, 3.2)], dark: Dark { late: [0.4, 0.3, 0.6, 0.2, 0.4], slow: 1.8, back: [-14.0, 0.0, -6.0], head: [-30.0, 0.0, -10.0] }, ..AS
    },
    Habit {
        id: "dahlia", pace: [1.4, 1.2, 0.8], size: [0.8, 0.8], does: &[(Wrench, 0.5), (Hark, 2.0), (Reach, 1.4), (Slack, 1.4)], fear: Fear::GoesOn, own: dahlia,
        hangs: Hangs { back: [3.0, 0.0, -5.0], head: [5.0, -9.0, -8.0], up: [8.0, -3.0], fist: [0.0, 0.1], ..EASY }, eyes: Eyes { up: 1.6, down: 1.6, secs: [1.6, 5.0], ..SEES },
        walk: [0.7, 0.8, 0.88, 0.7, 1.4], stands: Stands { back: [6.0, 0.0, -4.0], head: [5.0, -12.0, -12.0], up: 0.0, open: -4.0, arms: [-3.0, 6.0, 26.0, -14.0, 4.0], shift: 0.8, ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::Gather, 0.5, 1.8), (Act::SeeHand, 0.8, 4.4), (Act::FixHair, 0.6, 2.0)], blink: [1.2, 1.6, 1.0], dark: Dark { late: [0.2, 0.3, 0.3, 0.0, 0.4], slow: 1.6, back: [0.0, -16.0, -30.0], head: [4.0, -18.0, -50.0] }, ..AS
    },
    Habit {
        id: "ember", pace: [1.0, 0.9, 0.9], size: [1.1, 1.0], does: &[(Wrench, 1.4), (Reach, 1.4), (Shudder, 0.6)], fear: Fear::GoesOn, own: ember,
        hangs: Hangs { back: [1.0, 0.0, 0.0], head: [0.0, 14.0, 4.0], up: [0.0; 2], fist: [-0.1; 2], wrist: [[8.0, 0.0, 36.0]; 2], ..EASY }, eyes: Eyes { next: 1.8, you: 1.6, secs: [1.0, 3.4], ..SEES },
        walk: [0.75, 1.4, 1.0, 1.0, 2.2], stands: Stands { hips: [2.0, 0.0, 0.0], back: [4.0, 0.0, 0.0], head: [2.0, 0.0, -3.0], open: 0.0, arms: [6.0, 4.0, 26.0, -10.0, 14.0], shift: 0.5, ..UPRIGHT },
        idles: &[(Act::None, 3.6, 4.4), (Act::WarmHands, 1.8, 5.0), (Act::HandsOnHips, 1.4, 6.0), (Act::WipeBrow, 0.8, 1.7)], dark: Dark { late: [0.5, 0.6, 0.9, 0.5, 0.8], slow: 1.2, back: [4.0, -16.0, -17.0], head: [2.0, -20.0, -26.0] }, ..AS
    },
    Habit {
        id: "seraph", pace: [1.7, 2.0, 0.6], size: [0.6, 0.5], does: &[(Wrench, 0.2), (Kick, 0.0), (Twist, 0.3), (Reach, 1.8), (Slack, 0.8), (Arch, 0.4)], still: 0.85, fear: Fear::GoesOn, own: seraph,
        hangs: Hangs { back: [5.0, 0.0, 0.0], head: [13.0, 0.0, 7.0], up: [-4.0; 2], fist: [-0.4; 2], wrist: [[18.0, 0.0, 64.0]; 2], feet: 10.0, ..EASY }, eyes: Eyes { down: 2.6, you: 1.0, secs: [3.0, 10.0], ..SEES },
        walk: [0.35, 0.2, 0.84, 0.2, 1.0], stands: Stands { hips: [2.0, 0.0, 0.0], back: [8.0, 0.0, 0.0], head: [14.0, -4.0, 2.0], open: 0.0, arms: [4.0, 10.0, 24.0, -34.0, -9.0], shift: 0.15, ..UPRIGHT },
        idles: &[(Act::None, 8.0, 10.0), (Act::Pray, 2.2, 8.0)], blink: [1.8, 2.2, 1.0], frame: [2.4, 0.4], dark: Dark { late: [0.9, 0.5, 1.2, -0.1, 0.5], slow: 1.6, back: [2.0, -10.0, -17.0], head: [18.0, -12.0, -26.0] }, ..AS
    },
    Habit {
        id: "cobalt", pace: [0.75, 0.8, 1.2], does: &[(Brace, 3.6), (Slack, 0.3), (Behind, 1.6), (Arch, 0.4)], fear: Fear::GoesOn, sees_it_coming: true, own: cobalt,
        hangs: Hangs { back: [-2.0, 0.0, -3.0], head: [-3.0, 0.0, -4.0], up: [5.0, -1.0], fist: [0.6, 0.0], knees: 3.0, ..EASY }, eyes: Eyes { next: 3.0, work: 1.4, secs: [0.6, 2.2], ..SEES },
        walk: [0.7, 1.6, 1.0, 0.6, 2.4], stands: Stands { back: [2.0, 0.0, 0.0], head: [0.0, -4.0, -5.0], open: 2.0, arms: [-2.0, 6.0, 40.0, -14.0, 30.0], shift: 0.6, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.6), (Act::LookAround, 1.4, 3.6), (Act::HandOnHip, 1.0, 5.0), (Act::CheckNails, 0.6, 3.0)], frame: [1.2, 0.8], dark: Dark { late: [0.0, 0.1, 0.1, 0.3, 0.2], slow: 0.9, back: [2.0, -10.0, -8.0], head: [0.0, -12.0, -12.0] }, ..AS
    },
    Habit {
        id: "nyx", pace: [1.1, 1.4, 0.8], size: [0.6, 0.6], does: &[(Wrench, 0.3), (Kick, 0.0), (Hush, 4.0), (Hark, 2.6), (Behind, 1.8)], still: 0.6, fear: Fear::Freezes, own: nyx,
        hangs: Hangs { back: [5.0, 0.0, 0.0], head: [9.0, 0.0, 0.0], up: [3.0; 2], ahead: 4.0, fist: [0.55; 2], ..EASY }, eyes: Eyes { you: 1.6, down: 1.6, secs: [0.5, 2.0], ..SEES },
        walk: [0.45, 0.15, 0.92, 0.3, 0.8], stands: Stands { back: [8.0, 0.0, 0.0], head: [10.0, -4.0, -5.0], up: 3.0, open: -9.0, arms: [-7.0, 6.0, 30.0, -20.0, 20.0], shift: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Dust, 1.0, 4.0), (Act::LookAround, 1.2, 3.6), (Act::Yawn, 0.7, 2.8)], blink: [1.0, 1.4, 1.0], frame: [2.6, 0.3], dark: Dark { late: [0.1, 0.2, 1.3, 0.1, 0.2], slow: 1.1, back: [6.0, -10.0, -17.0], head: [14.0, -12.0, -20.0] }, ..AS
    },
    Habit {
        id: "bronwen", pace: [1.3, 1.1, 0.8], size: [1.0, 1.2], does: &[(Wrench, 1.5), (Slack, 1.5), (Behind, 0.4), (Hush, 0.2)], fear: Fear::GoesOn, own: bronwen,
        hangs: Hangs { back: [4.0, 0.0, 3.0], head: [6.0, 0.0, 13.0], up: [0.0; 2], fist: [0.35; 2], knees: 3.0, ..EASY }, eyes: Eyes { down: 1.6, next: 1.6, secs: [1.6, 5.0], ..SEES },
        walk: [0.9, 1.6, 0.96, 1.2, 2.6], stands: Stands { hips: [2.0, 0.0, 0.0], back: [6.0, 0.0, 0.0], head: [3.0, -4.0, 0.0], open: -2.0, arms: [6.0, 2.0, 16.0, -14.0, 26.0], shift: 0.7, ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::Stretch, 1.0, 3.2), (Act::HandsOnHips, 1.4, 6.0), (Act::Yawn, 0.7, 2.8)], blink: [1.2, 1.4, 1.0], dark: Dark { late: [0.2, 0.0, 0.6, -0.1, -0.3], slow: 1.2, back: [12.0, -10.0, -27.0], head: [16.0, -18.0, -38.0] }, ..AS
    },
    Habit {
        id: "sable", pace: [1.35, 1.3, 0.8], size: [0.75, 0.7], does: &[(Wrench, 0.4), (Kick, 0.1), (Slack, 0.8), (Reach, 1.2)], still: 0.4, fear: Fear::Shakes, own: sable,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [7.0, 0.0, 5.0], up: [-2.0; 2], fist: [0.05, 0.25], wrist: [[10.0, 0.0, -34.0], [0.0; 3]], ..EASY }, eyes: Eyes { hands: 4.0, next: 1.6, secs: [1.6, 5.0], ..SEES },
        walk: [0.7, 0.4, 0.90, 0.35, 0.8], stands: Stands { hips: [1.0, 0.0, 0.0], back: [2.0, 0.0, 0.0], head: [5.0, -4.0, -2.0], open: 1.0, arms: [-3.0, 10.0, 46.0, -8.0, 10.0], shift: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Sew, 1.6, 6.0), (Act::SeeHand, 1.4, 4.4)], blink: [1.4, 1.4, 1.0], dark: Dark { late: [0.3, 0.2, 0.8, 0.3, 0.6], slow: 1.4, back: [6.0, -4.0, -10.0], head: [10.0, -6.0, -14.0] }, ..AS
    },
];

/// Leans to whoever stands there, as over the back of a chair, and is pleased for them; and the lamp goes slowly up and down.
fn vesper(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    o.looks(Look::You).back([11.0, s * 6.0, s * 8.0], 0.8).face([8.0 * k, 0.0, s * 17.0 * k], 0.8).shoulder(if s > 0.0 { L } else { R }, 7.0, 6.0, 0.8).smiles(0.45, 0.8).lids(0.72, 0.6);
    let h = if s > 0.0 { L } else { R };
    o.puts(h, A::Front, [2.4, -0.6, 0.2], P::Down, 0.25, 0.8).puts(1 - h, A::Front, [1.6, -1.2, 0.0], P::Down, 0.25, 0.8);
    for _ in 0..2 { o.lamp(1.35, 1.0).beat(1.0).lamp(0.6, 1.0).beat(1.0); }
    o.lamp(1.0, 0.6).nod(5.0, 0.7).smiles(0.1, 0.6).lids(1.0, 0.5).eases(0.9);
}
/// The exits: there, there, and straight ahead. When she is afraid it is only the one that is a door, quicker and quicker.
fn halcyon(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    let shows = |o: &mut Own, s: f32, secs: f32| {
        let (near, far) = if s > 0.0 { (R, L) } else { (L, R) };
        o.looks(Look::To(s * 72.0, -4.0)).face([0.0, s * 16.0 * k, 0.0], secs).back([-2.0, s * 15.0, 0.0], secs).fists(0.0, 0.15).wrist(near, [0.0, 34.0, 24.0], secs).wrist(far, [0.0, -34.0, -20.0], secs);
        o.puts(near, A::Sh, [0.94, 0.02, 0.22], P::Down, 0.0, secs).puts(far, A::Sh, [-0.62, -0.02, 0.60], P::Down, 0.0, secs);
    };
    if o.fear > 0.35 {
        let mut long = 0.5;
        for _ in 0..5 { shows(o, s, 0.24); o.beat(long).back([0.0; 3], 0.2).face([0.0; 3], 0.2).looks(Look::You).beat(0.26); long *= 0.72; }
        o.eases(0.4);
        return;
    }
    o.smiles(0.4, 0.3);
    shows(o, s, 0.45);
    o.beat(0.85);
    shows(o, -s, 0.55);
    o.beat(0.95);
    // (and one behind you)
    o.looks(Look::You).face([0.0; 3], 0.35).back([5.0, 0.0, 0.0], 0.4).wrists([-38.0, 0.0, 0.0], 0.35);
    for i in [L, R] { o.puts(i, A::Sh, [0.02, -0.02, 0.94], P::In, 0.0, 0.4); }
    o.beat(0.75).nod(8.0, 0.45).smiles(0.1, 0.4).eases(0.6);
}
/// Takes down whatever is said, eleven strokes a second; at the end of the line her head goes back to the beginning of the next. An arm of hers that hangs by itself goes on.
fn rosalind(o: &mut Own) {
    let k = if o.head() { 0.5 } else { 1.0 };
    for i in [L, R] { o.puts(i, A::Front, [2.6, -1.4, 1.0], P::Down, 0.3, 0.4).wrist(i, [-20.0, 0.0, 0.0], 0.3).fist(i, 0.25, 0.2); }
    o.back([7.0, 0.0, 0.0], 0.4).nods(9.0 * k, 0.3).shrugs(3.0, 0.3).wait(0.3);
    for _ in 0..o.many(2, 3) {
        let n = o.many(11, 17);
        for j in 0..n {
            let x = -20.0 + 40.0 * j as f32 / n as f32;
            if j % 3 == 0 { o.looks(Look::To(x, -20.0)).turns(x * 0.45 * k, 0.3); }
            let i = if o.chance(0.5) { L } else { R };
            if o.head() { o.lid(i, if j % 2 == 0 { 0.8 } else { 1.0 }, 0.05).beat(0.095); } else { o.fingers(i, 0.62, 0.035).beat(0.05).fingers(i, 0.2, 0.035).beat(0.045); }
        }
        // (the bell, and back)
        o.wait(0.12).looks(Look::To(-20.0, -22.0)).turns(-10.0 * k, 0.11).wrist(L, [-10.0, 30.0, 0.0], 0.1).beat(0.16).wrist(L, [-20.0, 0.0, 0.0], 0.12).beat(0.06);
    }
    o.fists(0.35, 0.3).looks(Look::You).lid(L, 1.0, 0.1).lid(R, 1.0, 0.1).face([2.0, 0.0, 5.0], 0.3).wait(0.7).eases(0.5);
}
/// Runs: her heels go in the loops, she leans the way the rail goes, and pulls when it stops, to get it over.
fn kestrel(o: &mut Own) {
    let s = o.way;
    if o.head() { for n in 0..7 { o.face([if n % 2 == 0 { 5.0 } else { 1.0 }, s * 3.0, if n % 2 == 0 { 3.0 } else { -3.0 }], 0.12).beat(0.17); } o.looks(Look::To(s * 40.0, 2.0)).wait(0.25).looks(Look::To(-s * 40.0, 2.0)).wait(0.3); return; }
    o.looks(Look::To(0.0, 0.0)).back([14.0, 0.0, 0.0], 0.25).face([-10.0, 0.0, 0.0], 0.25).fists(0.7, 0.15).lids(1.1, 0.1).throws(1.4, 0.0, 0.3);
    if o.stands() { o.tiptoe(0.7, 0.2); }
    for n in 0..o.many(9, 13) {
        let (a, b) = if n % 2 == 0 { (L, R) } else { (R, L) };
        let q = if n % 2 == 0 { 1.0 } else { -1.0 };
        o.leg(a, [0.0, 16.0, 0.0, 34.0], 0.12).leg(b, [0.0, -10.0, 0.0, 10.0], 0.12).toes(a, 20.0, 0.1).toes(b, -14.0, 0.1).back([14.0, q * 7.0, 0.0], 0.13).shoulder(a, -3.0, -6.0, 0.13).shoulder(b, 5.0, 9.0, 0.13).foot(a, [0.0, 1.9, 0.2, 0.55], 0.10).foot(b, [0.0; 4], 0.08).arm(a, [2.0, -26.0, 0.0, 44.0], 0.13).arm(b, [2.0, 26.0, 0.0, 60.0], 0.13).beat(0.145);
    }
    // (come on)
    o.pulls(L, 0.7, 0.1).pulls(R, 0.7, 0.1).throws(2.6, 0.0, 0.12).back([18.0, 0.0, 0.0], 0.14).beat(0.2).pulls(L, 0.0, 0.2).pulls(R, 0.0, 0.2).throws(0.0, 0.0, 0.2).looks(Look::To(s * 46.0, 0.0)).wait(0.3).looks(Look::To(-s * 46.0, 0.0)).wait(0.3).eases(0.4);
}
/// Turns herself round, frame and all, until she and the next one face each other, as she did it with those in the window. A head looks for itself in the glass.
fn mirage(o: &mut Own) {
    let s = o.way;
    if o.head() { o.looks(Look::To(s * 70.0, 2.0)).face([-2.0, s * 9.0, -s * 6.0], 0.9).wait(1.4).tilts(s * 7.0, 0.8).smiles(0.35, 0.8).wait(1.2).smiles(0.0, 0.5).face([0.0; 3], 0.8).looks(Look::Own); return; }
    let h = if s > 0.0 { R } else { L };
    o.looks(Look::After).round(s * 62.0, 1.8).hips([0.0, s * 9.0, 0.0], 1.2).back([-3.0, s * 17.0, 0.0], 1.4).face([-2.0, s * 16.0, 0.0], 1.0).fists(0.05, 0.6).wait(1.7);
    // (a little more to the light; there)
    o.tilts(-s * 11.0, 0.7).fist(h, 0.0, 0.4).wrist(h, [18.0, 0.0, 40.0], 0.8).puts(h, A::Sh, [0.30, -0.20, 0.72], P::In, 0.05, 1.0).shoulder(h, 4.0, 9.0, 0.8).smiles(0.4, 0.8).wait(1.5).nod(4.0, 0.7).wait(0.6);
    o.smiles(0.0, 0.8).round(0.0, 1.6).eases(1.3);
}
/// Stirs: a wide slow ring with a whole wrist. Chin up; she tastes it, thinks about it, and nods.
fn saffron(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    if o.head() { o.lips(0.35, 0.5).wait(0.6).looks(Look::To(s * 24.0, 28.0)).face([-6.0, 0.0, 4.0], 0.35).wait(0.8).nod(7.0, 0.3).nod(5.0, 0.3).smiles(0.5, 0.3).wait(0.5); return; }
    o.fist(h, 0.8, 0.25).face([10.0, s * 8.0, 0.0], 0.4).looks(Look::To(s * 12.0, -40.0));
    let n = o.many(11, 15);
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / 5.0;
        o.wrist(h, [30.0 * a.cos(), 30.0 * a.sin(), 14.0], 0.17).puts(h, A::Front, [1.6 + 1.9 * a.cos(), -1.6, 1.2 + 1.9 * a.sin()], P::Down, 0.8, 0.17).shoulder(h, 3.0 * a.sin(), 6.0 * a.cos(), 0.17).back([5.0 + 2.0 * a.sin(), 3.0 * a.cos(), 0.0], 0.17).beat(0.175);
    }
    o.puts(h, A::Mouth, [0.6, -1.0, 1.6], P::Me, 0.8, 0.35).wrist(h, [-18.0, 0.0, -30.0], 0.3).looks(Look::To(-s * 18.0, 24.0)).face([-13.0, 0.0, s * 6.0], 0.35).back([-3.0, 0.0, 0.0], 0.4).wait(0.25).lips(0.4, 0.4).wait(0.8).brows(0.5, 0.2).nod(10.0, 0.32).nod(7.0, 0.32).smiles(0.4, 0.2).wait(0.3).eases(0.5);
}
/// The round: to the left, to the right, two seconds for each, and a nod. She has done it with forty of them.
fn juno(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    for (n, (s, to)) in [(s, Look::Before), (-s, Look::After)].into_iter().enumerate() {
        let h = if s > 0.0 { R } else { L };
        o.looks(if o.head() { Look::To(s * 60.0, -6.0) } else { to }).face([6.0 * k, s * 12.0 * k, s * 7.0 * k], 0.6).back([4.0, s * 12.0, s * 3.0], 0.7).lids(0.85, 0.3).wait(0.7);
        // (how is the pulse)
        o.puts(h, A::Sh, [0.34, -0.34, 0.60], P::Up, 0.2, 0.5).wrist(h, [10.0, 0.0, 40.0], 0.5).fingers(h, 0.45, 0.4).thumb(h, 0.8, 0.4).beat(1.15).nod(8.0 * k, 0.6).fist(h, 0.2, 0.4).wrist(h, [0.0; 3], 0.4).drops(h, 0.5);
        if n == 1 { o.breath(1.5, 0.4).wait(0.3); }
    }
    o.looks(Look::To(0.0, -6.0)).lids(1.0, 0.3).breath(1.0, 0.4).eases(0.8);
}
/// Bows, a hand's breadth, for whoever goes through a gate; and stays down for as long as is right.
fn onyx(o: &mut Own) {
    let k = if o.head() { 0.4 } else { 1.0 };
    o.looks(Look::Work).lids(0.9, 0.3).nods(-4.0 * k, 0.6).wait(0.9).looks(Look::Feet).fists(0.75, 0.6).back([17.0, 0.0, 0.0], 1.3).hips([5.0, 0.0, 0.0], 1.3).nods(27.0 * k, 1.2).lids(0.0, 0.9).shrugs(-5.0, 0.9);
    for i in [L, R] { o.puts(i, A::Belly, [if i == L { 0.2 } else { -0.8 }, 1.4, 1.6], P::Me, 0.7, 1.0); }
    o.breath(0.3, 0.6).wait(2.6);
    o.lids(0.8, 0.8).back([4.0, 0.0, 0.0], 1.4).hips([0.0; 3], 1.3).nods(9.0 * k, 1.2).breath(1.4, 0.5).wait(1.6).breath(1.0, 0.5).lids(1.0, 0.4).eases(0.9);
}
/// One of her eyes comes a third of a second after the other. When one looks at her she turns the seam away that is worst; and looks whether one still does.
fn tallow(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    for a in [s * 34.0, -s * 26.0, s * 12.0] {
        o.looks(Look::To(a, 0.0)).turns(a * 0.3 * k, 0.16).lid(L, 0.42, 0.05).beat(0.33).lid(L, 1.1, 0.10).wait(0.32);
    }
    o.looks(Look::You).face([0.0, 0.0, 0.0], 0.2).wait(0.35);
    // (it is on the left)
    o.looks(Look::To(58.0, -26.0)).face([13.0 * k, 26.0 * k, 9.0 * k], 0.28).back([6.0, 19.0, 0.0], 0.35).shoulder(L, 14.0, 10.0, 0.3).round(12.0, 0.6).lid(R, 0.7, 0.2).fists(0.6, 0.3).puts(L, A::Cheek, [0.6, -1.0, 0.6], P::Me, 0.25, 0.45).wait(1.1);
    o.looks(Look::You).turns(14.0 * k, 0.2).lid(R, 1.1, 0.1).wait(0.45).looks(Look::To(60.0, -30.0)).turns(27.0 * k, 0.16).wait(0.7);
    o.lids(1.0, 0.2).fists(0.3, 0.3).eases(0.6);
}
/// Sways to what she receives; stops in the middle of a bar, and listens, for that was not one of the eleven; and goes on to another beat. By heart.
fn isolde(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let sways = |o: &mut Own, s: f32, n: usize, beat: f32| for i in 0..n {
        let s = if i % 2 == 0 { s } else { -s };
        o.back([-4.0, 0.0, s * 10.0], beat).face([-8.0 * k, 0.0, -s * 9.0 * k], beat).throws(0.0, s * 1.2, beat * 0.6).wrists([16.0, s * 12.0, 24.0], beat).opens(if i % 2 == 0 { 0.4 } else { 0.2 }, 0.5, 0.25).beat(beat);
    };
    o.fists(0.1, 0.4).lids(0.6, 0.4).looks(Look::To(s * 10.0, 24.0));
    for i in [L, R] { o.puts(i, A::Sh, [0.42, -0.30, 0.44], P::Up, 0.1, 0.8); }
    sways(o, s, 3, 0.80);
    // (there)
    o.throws(0.0, 0.0, 0.2).opens(0.0, 0.3, 0.1).breath(0.0, 0.1).lids(1.15, 0.12).face([-6.0 * k, s * 16.0 * k, s * 15.0 * k], 0.22).looks(Look::To(-s * 30.0, 38.0)).puts(if s > 0.0 { R } else { L }, A::Ear, [1.2, 0.0, 0.6], P::In, 0.3, 0.45).wait(1.5);
    o.breath(1.0, 0.3).lids(0.0, 0.5).looks(Look::To(0.0, 20.0));
    for i in [L, R] { o.puts(i, A::Heart, [1.4, -0.4, 0.8], P::Me, 0.2, 0.7); }
    sways(o, -s, 3, 0.58);
    o.throws(0.0, 0.0, 0.3).opens(0.0, 0.3, 0.2).lids(1.0, 0.5).eases(0.9);
}
/// Both thumbs on two buttons, and all of her goes into the bend; and then she has won, or has not. A head follows a ball that bounces.
fn pixel(o: &mut Own) {
    let s = o.way;
    if o.head() {
        let mut high = 34.0;
        for n in 0..5 { let x = s * (-32.0 + 16.0 * n as f32); o.looks(Look::To(x, high)).face([-high * 0.12, x * 0.2, 0.0], 0.18).beat(0.24).looks(Look::To(x + s * 6.0, -30.0)).face([5.0, x * 0.2, 0.0], 0.13).beat(0.17); high *= 0.72; }
        o.wait(0.4).looks(Look::You).smiles(0.6, 0.1).wait(0.6);
        return;
    }
    for i in [L, R] { o.puts(i, A::Front, [2.2, 0.2, 1.4], P::Me, 0.55, 0.3).fingers(i, 0.6, 0.2).wrist(i, [0.0, 0.0, -30.0], 0.2); }
    o.back([8.0, 0.0, 0.0], 0.25).nods(6.0, 0.2).looks(Look::To(0.0, -12.0)).lids(1.12, 0.1).shrugs(5.0, 0.2).wait(0.2);
    let mut a = 0.0;
    for n in 0..o.many(5, 7) {
        let to = if n % 2 == 0 { s } else { -s } * o.dice.range(9.0, 21.0);
        o.back([8.0, -to * 0.3, to], 0.26).tilts(to * 0.7, 0.24).hips([0.0, 0.0, -to * 0.4], 0.26).throws(0.0, to * 0.12, 0.2).looks(Look::To(to * 1.4, -12.0));
        for _ in 0..3 { let i = if o.chance(0.5) { L } else { R }; o.thumb(i, 0.95, 0.04).beat(0.06).thumb(i, 0.2, 0.05).beat(0.07); }
        a = to;
    }
    if o.chance(0.45) {
        o.back([-16.0, 0.0, 0.0], 0.16).face([-18.0, 0.0, 0.0], 0.16).throws(-2.0, 0.0, 0.15).fists(1.0, 0.08).smiles(1.0, 0.08).opens(0.6, 0.7, 0.08).lamp(1.4, 0.05).tiptoe(0.8, 0.12);
        for i in [L, R] { o.puts(i, A::Sh, [0.36, 0.66, 0.10], P::In, 1.0, 0.2); }
        o.wait(0.9).lamp(1.0, 0.3).smiles(0.4, 0.4).opens(0.0, 0.3, 0.2);
    } else {
        o.back([17.0, 0.0, a * 0.3], 0.35).face([25.0, 0.0, 6.0], 0.35).shrugs(-6.0, 0.3).fists(0.1, 0.2).wrists([-20.0, 0.0, 0.0], 0.3).lids(0.6, 0.2).drops(L, 0.4).drops(R, 0.4).wait(1.2).lids(1.0, 0.2);
    }
    o.eases(0.4);
}
/// One lid is down, for she would sooner not. It comes up exactly when something is done to somebody; that eye keeps it.
fn marlowe(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.lid(L, 0.0, 0.3).lid(R, 0.8, 0.3).looks(Look::To(-s * 50.0, -4.0)).face([3.0, -s * 10.0 * k, -s * 7.0 * k], 0.8).back([5.0, -s * 6.0, 0.0], 0.9).wait(1.3);
    o.looks(Look::Work).face([4.0 * k, s * 6.0 * k, s * 5.0 * k], 0.5).back([5.0, s * 6.0, 0.0], 0.6).wait(0.6);
    // (that)
    o.breath(0.0, 0.1).lid(L, 1.25, 0.06).lid(R, 0.0, 0.08).brow(L, 0.8, 0.1).lamp(1.3, 0.05).wait(1.1).lamp(1.0, 0.2);
    o.lid(L, 0.0, 0.12).brow(L, 0.0, 0.3).wait(0.3).lid(R, 0.8, 0.3).breath(1.8, 0.3).nods(15.0 * k, 0.7).shrugs(-4.0, 0.6).puts(R, A::Brow, [-1.0, -0.4, 0.8], P::Me, 0.2, 0.7).wait(1.3);
    o.breath(1.0, 0.4).lid(L, 1.0, 0.4).lid(R, 1.0, 0.4).eases(0.8);
}
/// Swims: one shoulder and then the other, and air at every third.
fn calypso(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    if o.about.soon.is_some() { o.breath(2.6, 0.2).opens(0.6, 0.5, 0.1).shrugs(10.0, 0.5).back([-9.0, 0.0, 0.0], 0.5).beat(0.6).opens(0.0, 0.3, 0.08).breath(0.0, 0.1).lids(0.4, 0.2).beat(2.4).breath(2.0, 0.2).opens(0.5, 0.4, 0.1).eases(0.6).beat(0.6).opens(0.0, 0.3, 0.2).lids(1.0, 0.2); return; }
    o.back([9.0, 0.0, 0.0], 0.4).nods(7.0 * k, 0.4).fists(0.05, 0.3).looks(Look::To(0.0, -14.0));
    for n in 0..6 {
        let q = if n % 2 == 0 { s } else { -s };
        let (a, b) = if q > 0.0 { (R, L) } else { (L, R) };
        o.back([9.0, -q * 21.0, -q * 5.0], 0.5).shoulder(a, 13.0, 15.0, 0.45).shoulder(b, -5.0, -10.0, 0.45).wrist(a, [-30.0, 0.0, 10.0], 0.3).wrist(b, [18.0, 0.0, 0.0], 0.4).throws(0.0, -q * 1.4, 0.3).leg(a, [0.0, -8.0, 0.0, 8.0], 0.4).leg(b, [0.0, 12.0, 0.0, 6.0], 0.4).toes(a, 24.0, 0.3).toes(b, 24.0, 0.3);
        o.puts(a, A::Sh, [0.10, 0.60, 0.74], P::Down, 0.05, 0.34).puts(b, A::Sh, [0.34, -0.74, 0.10], P::In, 0.1, 0.40);
        if n % 3 == 2 { o.face([2.0, q * 34.0 * k, q * 12.0 * k], 0.22).opens(0.65, 0.4, 0.12).breath(2.4, 0.1).beat(0.30).opens(0.0, 0.3, 0.1).face([7.0 * k, 0.0, 0.0], 0.2).breath(0.4, 0.2).beat(0.22); } else { o.beat(0.50); }
    }
    o.throws(0.0, 0.0, 0.3).looks(Look::To(0.0, 26.0)).face([-8.0 * k, 0.0, 0.0], 0.4).breath(1.0, 0.5).wait(0.5).eases(0.7);
}
/// Lifts her left shoulder to her cheek, and listens to what grows there; and turns it to the light.
fn dahlia(o: &mut Own) {
    if o.head() { o.looks(Look::To(-52.0, -34.0)).face([4.0, -9.0, -9.0], 0.9).lids(0.4, 0.7).wait(1.8).smiles(0.4, 0.6).wait(0.9).looks(Look::To(-30.0, 40.0)).face([-6.0, -6.0, 0.0], 0.9).lids(1.0, 0.4).wait(1.0); return; }
    o.looks(Look::To(-62.0, -30.0)).shoulder(L, 16.0, 7.0, 0.9).face([8.0, -30.0, -21.0], 0.9).back([3.0, 6.0, -7.0], 0.9).lids(0.35, 0.8).puts(R, A::Sh, [-0.80, 0.10, 0.26], P::Me, 0.1, 1.0).wait(1.5);
    o.smiles(0.4, 0.6).lips(0.18, 0.8).nod(4.0, 0.8).wait(0.6);
    // (there is hardly any in here; as much as there is)
    o.looks(Look::To(-40.0, 46.0)).lids(1.0, 0.4).round(16.0, 1.4).back([-5.0, 17.0, 3.0], 1.1).face([-14.0, -18.0, 0.0], 0.9).shoulder(L, 9.0, 13.0, 0.9).wait(1.9);
    o.smiles(0.05, 0.5).eases(1.0);
}
/// Turns her face and both open hands to the fire, and is at her ease there, she alone of all of them.
fn ember(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    o.looks(Look::Fire).back([6.0, s * 13.0, 0.0], 0.8).face([2.0, s * 10.0 * k, 0.0], 0.7).round(s * 20.0, 1.2).fists(0.0, 0.5).wrists([34.0, 0.0, 50.0], 0.7).lids(0.55, 0.6).smiles(0.4, 0.6);
    for i in [L, R] { o.puts(i, A::Sh, [0.06, -0.18, 0.84], P::Out, 0.0, 0.8); }
    o.wait(1.4);
    // (first the backs, then the palms)
    o.wrists([20.0, 0.0, -30.0], 0.6).breath(1.6, 0.5).shrugs(-4.0, 0.6).wait(0.9).wrists([34.0, 0.0, 50.0], 0.6).wait(0.9);
    // (come nearer, there is room)
    o.looks(Look::After).face([0.0, -s * 6.0 * k, s * 8.0 * k], 0.4).lids(1.0, 0.2).fist(1 - h, 0.5, 0.3).wrist(1 - h, [-20.0, 0.0, -20.0], 0.3).wait(0.3).nod(8.0 * k, 0.4).fist(1 - h, 0.1, 0.3).wait(0.4);
    o.looks(Look::Fire).smiles(0.1, 0.5).breath(1.0, 0.5).eases(0.9);
}
/// Palms out, her head bowed, as she was put out; and does not stir. If somebody cries she looks up.
fn seraph(o: &mut Own) {
    let (s, k) = (o.way, if o.head() { 0.4 } else { 1.0 });
    let cried = o.about.voice.is_some();
    o.looks(Look::Feet).nods(12.0 * k, 1.4).back([4.0, 0.0, 0.0], 1.4).fists(0.0, 0.9).wrists([14.0, 0.0, 34.0], 1.1).lids(0.45, 1.0).breath(0.2, 0.8);
    for i in [L, R] { o.puts(i, A::Hip, [6.0, -2.2, 2.4], P::Out, 0.0, 1.4); }
    if !cried { let long = o.dice.range(3.2, 4.6); o.beat(long); }
    o.looks(if cried { Look::Work } else { Look::You }).lids(1.1, 0.5).nods(-13.0 * k, 0.8).tilts(s * 7.0 * k, 0.8).breath(1.0, 0.5).brows(0.6, 0.6).wait(1.7);
    if o.fear > 0.35 { for n in 0..6 { o.wrists([14.0 + if n % 2 == 0 { 7.0 } else { -7.0 }, 0.0, 34.0], 0.12).beat(0.13); } }
    o.brows(0.0, 0.5).lids(0.6, 0.6).eases(1.2);
}
/// Fares, please: her left hand clicks twice for each of them that goes by. She calls the stop before it comes, and holds tight.
fn cobalt(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    for n in 0..o.many(2, 3) {
        let s = if n % 2 == 0 { s } else { -s };
        o.looks(if n == 0 { Look::Before } else { Look::To(s * 48.0, -6.0) }).face([4.0, s * 6.0 * k, s * 4.0 * k], 0.22).back([3.0, s * 7.0, 0.0], 0.3).puts(L, A::Front, [2.0, 0.4, 0.8], P::In, 0.4, 0.3).wait(0.32);
        for _ in 0..2 { o.fist(L, 1.0, 0.05).wrist(L, [-16.0, 0.0, 0.0], 0.05).beat(0.09).fist(L, 0.35, 0.06).wrist(L, [0.0; 3], 0.06).beat(0.10); }
        o.nod(7.0 * k, 0.3);
    }
    // (hold tight)
    o.looks(Look::To(0.0, 10.0)).face([-9.0 * k, 0.0, 0.0], 0.25).lips(0.8, 0.8).puts(R, A::Crown, [1.4, 3.6, 0.0], P::In, 0.9, 0.35).fist(R, 0.9, 0.15).shoulder(R, 11.0, 0.0, 0.25).wait(0.4);
    for _ in 0..2 { o.pulls(R, 0.7, 0.06).wrist(R, [-22.0, 0.0, 0.0], 0.07).beat(0.13).pulls(R, 0.0, 0.08).wrist(R, [0.0; 3], 0.08).beat(0.15); }
    o.fists(0.95, 0.15).shrugs(8.0, 0.2).legs([0.0, 9.0, 0.0, 15.0], 0.25).back([-5.0, 0.0, s * 5.0], 0.25).throws(-0.8, 0.0, 0.2).beat(1.0).throws(0.0, 0.0, 0.3).fists(0.3, 0.4).eases(0.5);
}
/// Has hold of her own cuffs, so that nothing rattles; and looks at people only as long as they look elsewhere.
fn nyx(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.fists(0.95, 0.5).wrists([-26.0, 0.0, 0.0], 0.5).shrugs(4.0, 0.5).back([6.0, 0.0, 0.0], 0.6).breath(0.2, 0.3).looks(Look::To(-s * 52.0, -28.0)).face([13.0 * k, -s * 16.0 * k, 0.0], 0.5).lids(0.55, 0.3).wait(1.2);
    for n in 0..2 {
        o.looks(Look::You).lids(0.85, 0.2).turns(s * 5.0 * k, 0.6).wait(if n == 0 { 1.0 } else { 0.6 });
        // (no, nobody)
        o.looks(Look::To(-s * 56.0, -30.0)).lids(0.4, 0.08).turns(-s * 17.0 * k, 0.12).wait(0.75);
    }
    let h = if s > 0.0 { R } else { L };
    o.puts(h, A::Mouth, [0.2, -0.4, 1.4], P::In, 0.55, 0.5).fist(h, 0.6, 0.3).wait(0.9);
    o.lids(1.0, 0.4).fists(0.5, 0.5).breath(1.0, 0.4).eases(0.8);
}
/// Milks, one hand after the other, slow and strong, her forehead against her own arm. An arm of hers by itself goes on with it.
fn bronwen(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::To(s * 10.0, -30.0)).face([9.0 * k, s * 8.0 * k, s * 24.0 * k], 0.6).back([8.0, 0.0, s * 5.0], 0.6).lids(0.3, 0.6).breath(0.8, 0.4);
    for i in [L, R] { o.puts(i, A::Sh, [0.02, -0.36, 0.86], P::In, 0.4, 0.6); }
    o.wait(0.4);
    for n in 0..o.many(7, 9) {
        let i = if n % 2 == 0 { L } else { R };
        o.fist(i, 1.0, 0.24).wrist(i, [-24.0, 0.0, 0.0], 0.28).pulls(i, 0.55, 0.26).shoulder(i, -7.0, 0.0, 0.28).fist(1 - i, 0.1, 0.24).wrist(1 - i, [8.0, 0.0, 0.0], 0.26).pulls(1 - i, 0.0, 0.2).shoulder(1 - i, 5.0, 0.0, 0.28);
        o.puts(i, A::Sh, [0.02, -0.52, 0.80], P::In, 1.0, 0.28).puts(1 - i, A::Sh, [0.02, -0.26, 0.88], P::In, 0.1, 0.28).throws(0.0, Own::sign(i) * 0.7, 0.25).beat(0.40);
    }
    // (there, girl)
    o.throws(0.0, 0.0, 0.3).fists(0.2, 0.4).pulls(L, 0.0, 0.2).pulls(R, 0.0, 0.2).looks(Look::After).lids(0.9, 0.4).face([2.0, -s * 4.0, s * 8.0 * k], 0.6).lips(0.25, 0.6).wait(0.9).eases(0.8).lids(1.0, 0.3);
}
/// Turns her hands over, and looks at them: first the backs. She asked for those. And there is a thread, that she draws through.
fn sable(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    if o.head() { o.looks(Look::To(-s * 22.0, -40.0)).face([6.0, -s * 5.0, 5.0], 0.8).wait(1.2).looks(Look::To(s * 22.0, -40.0)).turns(s * 5.0, 0.8).wait(1.2).looks(Look::To(s * 40.0, 4.0)).face([-3.0, s * 6.0, 0.0], 0.8).lids(0.7, 0.4).wait(0.9).lids(1.0, 0.3); return; }
    if o.fear > 0.3 && o.about.work.is_some() { o.fists(1.0, 0.18).wrists([-30.0, 0.0, -30.0], 0.25).shrugs(8.0, 0.3).back([7.0, 0.0, 0.0], 0.4).looks(Look::Work).wait(1.4).looks(Look::Hand(h)).wait(1.0).eases(0.7); return; }
    for i in [L, R] { o.puts(i, A::Front, [2.6, 0.8, 1.2], P::Down, 0.05, 0.8); }
    o.fists(0.0, 0.5).wrists([12.0, 0.0, -56.0], 0.8).looks(Look::Hand(h)).face([9.0, 0.0, s * 6.0], 0.7).wait(1.1).looks(Look::Hand(1 - h)).tilts(-s * 6.0, 0.6).wait(0.9).wrists([12.0, 0.0, 58.0], 1.0);
    for i in [L, R] { o.puts(i, A::Front, [2.6, 0.8, 1.2], P::Up, 0.05, 1.0); }
    o.wait(1.2);
    // (a small pull, and it lies flat)
    o.looks(Look::Hand(h)).fingers(h, 0.5, 0.3).thumb(h, 1.0, 0.3).wrist(h, [-14.0, 0.0, 0.0], 0.4).puts(h, A::Front, [1.0, 0.6, 1.0], P::Down, 0.7, 0.4).wait(0.5).puts(h, A::Front, [5.4, 2.6, 0.6], P::In, 0.7, 0.8).wrist(h, [16.0, 24.0, 0.0], 0.7).shoulder(h, 7.0, -4.0, 0.7).wait(0.8).pulls(h, 0.3, 0.1).beat(0.14).pulls(h, 0.0, 0.2).nod(6.0, 0.6).eases(0.8);
}
