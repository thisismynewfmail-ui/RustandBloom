//! The service machines: whatever rolls, crawls, hovers or goes on all fours. Half of them have no hands, and some hardly a trunk; what they do they do with the head, and with how they stand.

use super::*;
use crate::anim::clip::{A, P};
use crate::anim::own::{Look, Own, L, R};
use Effort::*;

pub(super) const ROWS: &[Habit] = &[
    Habit { id: "gutterbrush", own: gutterbrush, ..AS },
    Habit {
        id: "skimmer", pace: [0.7, 0.8, 1.4], size: [0.7, 0.7], does: &[(Curl, 3.0), (Hush, 9.0), (Shudder, 1.8), (Wrench, 0.4)], fear: Fear::Freezes, own: skimmer,
        hangs: Hangs { back: [6.0, 0.0, 0.0], head: [8.0, 0.0, 0.0], up: [4.0; 2], ..EASY }, eyes: Eyes { down: 2.4, you: 1.4, secs: [0.4, 1.6], ..SEES },
        walk: [0.4, 0.4, 0.9, 1.0, 1.0], stands: Stands { back: [3.0, 0.0, 0.0], head: [4.0, 0.0, -3.0], fidget: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 2.6, 3.0), (Act::Scan, 1.2, 4.6), (Act::Cower, 0.4, 1.8)], blink: [0.7, 0.8, 2.0], dark: Dark { late: [0.0, 0.1, 0.0, 0.0, 0.7], slow: 0.9, back: [0.0, 0.0, 0.0], head: [6.0, -10.0, -8.0] }, ..AS
    },
    Habit {
        id: "pathfinder", pace: [1.1, 1.0, 0.8], size: [0.9, 0.8], does: &[(Crane, 3.0), (Behind, 1.8), (Hark, 1.6), (Shudder, 0.2)], fear: Fear::GoesOn, own: pathfinder,
        hangs: Hangs { head: [-4.0, 0.0, 0.0], back: [-2.0, 0.0, 0.0], ..EASY }, eyes: Eyes { up: 2.0, next: 1.6, secs: [1.2, 2.4], ..SEES },
        walk: [0.6, 1.4, 0.9, 1.0, 1.1], stands: Stands { back: [-3.0, 0.0, 0.0], head: [-4.0, 0.0, -3.0], fidget: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 4.0), (Act::Scan, 3.4, 4.6), (Act::LookAround, 1.0, 3.6)], blink: [1.5, 0.7, 1.0], dark: Dark { late: [0.4, 0.3, 0.0, 0.8, 1.5], slow: 1.5, back: [-10.0, 0.0, -4.0], head: [-20.0, -26.0, -8.0] }, ..AS
    },
    Habit {
        id: "topiary", pace: [1.2, 1.1, 0.9], size: [0.9, 1.1], does: &[(Wrench, 0.6), (Reach, 1.8), (Hark, 1.4)], fear: Fear::GoesOn, own: topiary,
        hangs: Hangs { back: [2.0, 0.0, 3.0], head: [2.0, 0.0, 9.0], fist: [0.0, 0.3], ..EASY }, eyes: Eyes { up: 2.0, hands: 1.8, secs: [1.4, 4.4], ..SEES },
        walk: [1.4, 1.0, 0.9, 0.8, 0.9], stands: Stands { back: [1.0, 0.0, 2.0], head: [0.0, 0.0, 6.0], arms: [6.0, 8.0, 14.0, 0.0, -10.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::SeeHand, 1.0, 4.4), (Act::Think, 1.0, 5.0), (Act::Scan, 0.8, 4.6)], blink: [1.2, 1.4, 1.0], dark: Dark { late: [0.1, 0.2, 0.3, 0.1, 0.4], slow: 1.3, back: [-4.0, 0.0, -10.0], head: [-6.0, -10.0, -22.0] }, ..AS
    },
    Habit {
        id: "pane", pace: [1.0, 0.9, 1.0], size: [0.9, 1.1], does: &[(Behind, 1.8), (Curl, 1.6), (Crane, 1.6), (Kick, 1.6)], fear: Fear::Freezes, own: pane,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [0.0, 0.0, 5.0], fist: [-0.3; 2], wrist: [[20.0, 0.0, 40.0]; 2], ..EASY }, eyes: Eyes { you: 2.6, secs: [0.6, 2.0], ..SEES },
        walk: [1.4, 1.4, 1.1, 1.2, 1.4], stands: Stands { head: [-3.0, 0.0, 4.0], ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.4), (Act::LookAround, 1.6, 3.6), (Act::Wave, 0.7, 2.4), (Act::Scan, 0.7, 4.6)], blink: [0.8, 1.0, 1.0], dark: Dark { late: [0.0, 0.0, 0.2, 0.1, 0.3], slow: 0.9, back: [-4.0, 0.0, 2.0], head: [-14.0, -10.0, 12.0] }, ..AS
    },
    Habit {
        id: "mutt", pace: [0.75, 0.7, 1.2], size: [1.2, 1.2], does: &[(Wrench, 3.4), (Kick, 1.6), (Hark, 3.0), (Slack, 0.2), (Reach, 0.2)], fear: Fear::Fights, sees_it_coming: true, own: mutt,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [-6.0, 0.0, 0.0], up: [3.0; 2], fist: [0.4; 2], ..EASY }, eyes: Eyes { you: 1.6, work: 2.6, secs: [0.6, 3.0], ..SEES },
        walk: [0.8, 1.2, 1.2, 1.0, 1.2], stands: Stands { head: [2.0, 0.0, -3.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Scan, 2.0, 4.6)], blink: [1.4, 0.8, 1.0], frame: [0.8, 1.4], dark: Dark { late: [0.1, 0.1, 0.1, 0.2, 0.3], slow: 0.9, back: [4.0, 0.0, 0.0], head: [6.0, -10.0, -20.0] }, ..AS
    },
    Habit {
        id: "tetanus", pace: [0.95, 0.8, 1.0], size: [1.1, 1.1], does: &[(Pry, 3.0), (Hark, 2.4), (Wrench, 1.6), (Shudder, 0.2)], fear: Fear::GoesOn, own: tetanus,
        hangs: Hangs { back: [5.0, 0.0, -3.0], head: [2.0, 0.0, -9.0], up: [0.0, 4.0], fist: [0.2, 0.5], ..EASY }, eyes: Eyes { hands: 1.8, up: 1.6, next: 1.6, secs: [0.8, 3.0], ..SEES },
        walk: [2.0, 1.4, 0.9, 1.0, 1.0], stands: Stands { back: [4.0, 0.0, -2.0], head: [0.0, 0.0, -8.0], up: 2.0, arms: [6.0, 6.0, 10.0, 0.0, 16.0], ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.6), (Act::WristRound, 1.6, 2.4), (Act::SeeHand, 1.0, 4.4), (Act::ScratchHead, 0.8, 1.9)], dark: Dark { late: [-0.3, -0.1, 0.0, 0.1, 0.3], slow: 0.8, back: [2.0, 0.0, -10.0], head: [-2.0, -16.0, -24.0] }, ..AS
    },
    Habit {
        id: "drain", pace: [1.4, 1.3, 0.7], size: [0.9, 0.8], does: &[(Hark, 7.0), (Crane, 2.0), (Shudder, 0.3), (Slack, 1.6)], still: 0.4, fear: Fear::Calm, own: drain,
        hangs: Hangs { back: [7.0, 0.0, 0.0], head: [12.0, 0.0, 0.0], ..EASY }, eyes: Eyes { down: 3.4, up: 0.6, secs: [1.8, 6.0], ..SEES },
        walk: [0.4, 0.7, 0.8, 1.0, 1.0], stands: Stands { back: [5.0, 0.0, 0.0], head: [8.0, 0.0, -3.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::Scan, 1.2, 4.6)], blink: [1.8, 1.8, 1.0], dark: Dark { late: [0.2, 0.3, 0.1, 0.1, 1.4], slow: 1.4, back: [6.0, 0.0, -4.0], head: [12.0, -10.0, -8.0] }, ..AS
    },
    Habit {
        id: "burro", pace: [1.4, 1.5, 0.7], size: [0.9, 0.9], does: &[(Brace, 5.0), (Wrench, 0.4), (Slack, 2.4), (Hark, 2.6), (Shudder, 0.2)], still: 0.4, fear: Fear::Freezes, own: burro,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [12.0, 0.0, -4.0], fist: [0.2; 2], ..EASY }, eyes: Eyes { down: 1.8, secs: [2.0, 7.0], ..SEES },
        walk: [1.0, 0.8, 0.94, 1.0, 1.0], stands: Stands { head: [8.0, 0.0, -5.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Scan, 0.8, 4.6)], blink: [1.4, 2.0, 1.0], dark: Dark { late: [1.2, 0.5, 0.5, 0.0, 0.2], slow: 1.6, back: [0.0, 0.0, -8.0], head: [10.0, -10.0, -16.0] }, ..AS
    },
    Habit {
        id: "pathlight", pace: [1.45, 1.3, 0.7], size: [0.9, 0.8], does: &[(Reach, 2.0), (Crane, 1.6), (Wrench, 0.4), (Shudder, 0.3)], still: 0.3, fear: Fear::GoesOn, own: pathlight,
        hangs: Hangs { back: [3.0, 0.0, 0.0], head: [10.0, 0.0, 4.0], ..EASY }, eyes: Eyes { you: 2.6, down: 1.6, secs: [1.6, 5.0], ..SEES },
        walk: [1.2, 0.5, 0.8, 1.0, 0.9], stands: Stands { back: [2.0, 0.0, 0.0], head: [7.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Nod, 1.0, 1.4), (Act::LookAround, 1.0, 3.6)], blink: [1.6, 1.8, 1.0], dark: Dark { late: [0.4, 0.4, 0.2, 0.4, 1.9], slow: 1.8, back: [-6.0, 0.0, -4.0], head: [4.0, 8.0, -8.0] }, ..AS
    },
    Habit {
        id: "samovar", pace: [1.0, 0.8, 0.9], size: [1.0, 0.8], does: &[(Reach, 1.8), (Hark, 3.0), (Hush, 0.0)], fear: Fear::Pleads, own: samovar,
        hangs: Hangs { back: [5.0, 0.0, 3.0], head: [2.0, 0.0, 6.0], ..EASY }, eyes: Eyes { you: 2.0, next: 3.0, secs: [0.8, 3.0], ..SEES },
        walk: [2.0, 1.4, 0.8, 1.0, 1.0], stands: Stands { back: [3.0, 0.0, 0.0], head: [0.0, 0.0, 5.0], fidget: 1.4, ..UPRIGHT },
        idles: &[(Act::None, 2.6, 3.4), (Act::Nod, 1.2, 1.4), (Act::LookAround, 1.4, 3.6)], dark: Dark { late: [0.2, 0.3, 0.1, 0.2, 0.4], slow: 1.3, back: [-2.0, 0.0, 4.0], head: [-10.0, 0.0, 10.0] }, ..AS
    },
    Habit {
        id: "parcel", pace: [0.8, 0.8, 1.2], size: [0.8, 0.8], does: &[(Hush, 5.0), (Curl, 2.0), (Crane, 2.4), (Shudder, 1.4)], fear: Fear::Shakes, sees_it_coming: true, own: parcel,
        hangs: Hangs { back: [3.0, 0.0, 0.0], head: [4.0, 0.0, 0.0], ..EASY }, eyes: Eyes { you: 2.6, secs: [0.5, 2.0], ..SEES },
        walk: [0.6, 1.8, 1.0, 1.0, 1.0], stands: Stands { back: [2.0, 0.0, 0.0], head: [2.0, 0.0, -3.0], fidget: 1.8, ..UPRIGHT },
        idles: &[(Act::None, 2.4, 2.8), (Act::LookAround, 1.6, 3.6), (Act::Nod, 0.7, 1.1), (Act::Scan, 0.6, 4.6)], blink: [0.7, 1.0, 2.0], dark: Dark { late: [0.0, 0.1, 0.0, 0.0, 0.1], slow: 0.7, back: [2.0, 0.0, -4.0], head: [12.0, -10.0, -8.0] }, ..AS
    },
    Habit {
        id: "plug", pace: [1.0, 0.9, 1.0], size: [0.9, 1.0], does: &[(Reach, 6.0), (Wrench, 0.7), (Slack, 0.4)], fear: Fear::GoesOn, own: plug,
        hangs: Hangs { back: [2.0, 0.0, 0.0], head: [4.0, 0.0, 0.0], fist: [0.1, 0.5], ..EASY }, eyes: Eyes { next: 4.0, work: 1.4, secs: [0.8, 2.8], ..SEES },
        walk: [0.6, 0.6, 0.8, 1.0, 1.0], stands: Stands { back: [3.0, 0.0, 0.0], head: [3.0, 0.0, -3.0], arms: [2.0, 12.0, 20.0, 0.0, 18.0], ..UPRIGHT },
        idles: &[(Act::None, 3.6, 4.4), (Act::Scan, 2.0, 4.6), (Act::SeeHand, 0.6, 4.4)], dark: Dark { late: [0.2, 0.2, 0.8, 0.3, 0.9], slow: 1.1, back: [-2.0, 10.0, 0.0], head: [-6.0, 16.0, -4.0] }, ..AS
    },
    Habit {
        id: "bead", pace: [1.1, 1.6, 0.8], size: [0.8, 0.6], does: &[(Behind, 2.6), (Shudder, 0.2), (Slack, 0.1), (Hark, 0.6)], still: 0.6, fear: Fear::GoesOn, own: bead,
        hangs: EASY, eyes: Eyes { work: 6.0, you: 2.4, up: 0.2, down: 0.2, secs: [3.0, 10.0], ..SEES },
        walk: [0.6, 0.5, 1.0, 1.0, 1.0], stands: Stands { head: [2.0, 0.0, -3.0], fidget: 0.1, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Scan, 3.0, 4.6)], blink: [5.0, 0.6, 1.0], dark: Dark { late: [0.9, 0.8, 0.3, 1.2, 1.4], slow: 0.5, back: [-16.0, 0.0, -4.0], head: [-32.0, -10.0, -8.0] }, ..AS
    },
    Habit {
        id: "dewey", pace: [1.4, 1.3, 0.8], size: [0.9, 0.8], does: &[(Hark, 6.0), (Shudder, 0.2), (Wrench, 0.6), (Slack, 1.6)], still: 0.3, fear: Fear::GoesOn, own: dewey,
        hangs: Hangs { back: [6.0, 0.0, 0.0], head: [6.0, 0.0, 10.0], ..EASY }, eyes: Eyes { down: 2.6, you: 1.0, secs: [2.0, 7.0], ..SEES },
        walk: [1.0, 0.7, 0.8, 1.0, 1.0], stands: Stands { back: [4.0, 0.0, 0.0], head: [6.0, 0.0, 4.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 8.0), (Act::Nod, 0.7, 1.6), (Act::LookAround, 0.8, 3.6)], blink: [1.4, 2.0, 1.0], dark: Dark { late: [0.2, 0.2, 0.1, 0.1, 0.6], slow: 1.4, back: [2.0, 0.0, -4.0], head: [6.0, 6.0, 6.0] }, ..AS
    },
    Habit {
        id: "binny", pace: [0.8, 0.7, 1.1], size: [1.2, 1.1], does: &[(Kick, 1.4), (Crane, 2.4), (Reach, 2.0), (Shudder, 0.2)], fear: Fear::GoesOn, own: binny,
        hangs: Hangs { back: [2.0, 0.0, 0.0], head: [-5.0, 0.0, 4.0], ..EASY }, eyes: Eyes { you: 2.0, up: 2.4, next: 1.6, secs: [0.6, 2.4], ..SEES },
        walk: [2.4, 2.0, 0.9, 1.2, 1.0], stands: Stands { head: [-3.0, 0.0, 0.0], arms: [6.0, 4.0, 4.0, 0.0, 10.0], fidget: 1.6, ..UPRIGHT },
        idles: &[(Act::None, 2.6, 3.0), (Act::LookAround, 1.6, 3.6), (Act::Scan, 1.0, 4.6), (Act::WristRound, 0.6, 2.4)], dark: Dark { late: [0.0, 0.1, 0.1, 0.2, 0.1], slow: 0.8, back: [-16.0, 0.0, -6.0], head: [-44.0, -10.0, -14.0] }, ..AS
    },
    Habit {
        id: "kidney", pace: [1.4, 1.1, 0.6], size: [0.7, 0.6], does: &[(Wrench, 0.2), (Kick, 0.1), (Reach, 5.0), (Shudder, 0.1), (Slack, 1.0)], still: 0.2, fear: Fear::Calm, own: kidney,
        hangs: Hangs { back: [3.0, 0.0, 0.0], head: [6.0, 0.0, 7.0], fist: [-0.1; 2], ..EASY }, eyes: Eyes { next: 4.0, you: 1.4, secs: [1.8, 5.0], ..SEES },
        walk: [0.8, 0.4, 0.8, 0.5, 0.9], stands: Stands { back: [3.0, 0.0, 0.0], head: [4.0, 0.0, 3.0], arms: [0.0, 12.0, 24.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Nod, 0.9, 1.6), (Act::SeeHand, 0.7, 4.4)], blink: [1.4, 1.6, 1.0], frame: [1.8, 0.6], dark: Dark { late: [0.3, 0.4, 0.9, 0.2, 0.5], slow: 1.7, back: [-4.0, 6.0, 0.0], head: [-6.0, 10.0, 6.0] }, ..AS
    },
    Habit {
        id: "sandwich", pace: [0.9, 0.7, 1.0], size: [1.1, 1.0], does: &[(Run, 2.0), (Behind, 2.0), (Slack, 1.4), (Hush, 0.0)], fear: Fear::GoesOn, own: sandwich,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [-6.0, 0.0, 0.0], knees: 2.0, ..EASY }, eyes: Eyes { you: 3.0, next: 1.6, secs: [0.8, 3.0], ..SEES },
        walk: [2.0, 0.7, 0.86, 0.4, 1.5], stands: Stands { back: [-4.0, 0.0, 0.0], head: [-3.0, 0.0, -3.0], arms: [6.0, 4.0, 10.0, 0.0, 10.0], shift: 5.0, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.6), (Act::LookAround, 1.2, 3.6), (Act::Wave, 1.0, 2.4), (Act::Tap, 0.4, 1.6)], dark: Dark { late: [-0.2, 0.0, 0.0, 0.1, 0.2], slow: 0.9, back: [-4.0, 8.0, -8.0], head: [-8.0, 6.0, -12.0] }, ..AS
    },
    Habit {
        id: "nickel", pace: [0.85, 0.8, 1.1], size: [1.0, 1.1], does: &[(Wrench, 2.0), (Twist, 1.6), (Slack, 1.4)], fear: Fear::GoesOn, own: nickel,
        hangs: Hangs { back: [-1.0, 0.0, -3.0], head: [0.0, 0.0, 7.0], up: [0.0, 5.0], fist: [0.1, 0.5], ..EASY }, eyes: Eyes { you: 2.6, up: 1.6, secs: [0.6, 2.4], ..SEES },
        walk: [2.0, 1.4, 0.8, 1.0, 1.0], stands: Stands { back: [-2.0, 0.0, 0.0], head: [0.0, 0.0, 4.0], arms: [4.0, 2.0, 0.0, 0.0, 20.0], ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.6), (Act::Shrug, 1.0, 1.8), (Act::Wink, 0.7, 1.2), (Act::LookAround, 1.0, 3.6)], dark: Dark { late: [0.1, 0.1, 0.4, 0.2, 0.9], slow: 0.9, back: [-6.0, 0.0, 4.0], head: [-14.0, -10.0, 10.0] }, ..AS
    },
    Habit {
        id: "wick", pace: [1.6, 1.6, 0.6], size: [0.6, 0.5], does: &[(Wrench, 0.2), (Kick, 0.0), (Twist, 0.3), (Hush, 7.0), (Reach, 1.6), (Shudder, 0.2)], still: 0.7, fear: Fear::Calm, own: wick,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [13.0, 0.0, 0.0], fist: [-0.1; 2], ..EASY }, eyes: Eyes { down: 2.0, next: 1.6, work: 1.6, secs: [2.4, 9.0], ..SEES },
        walk: [0.4, 0.2, 0.7, 0.4, 0.9], stands: Stands { back: [4.0, 0.0, 0.0], head: [10.0, 0.0, -3.0], arms: [-3.0, 14.0, 30.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 9.0), (Act::Pray, 1.0, 6.0), (Act::Nod, 0.5, 2.0)], blink: [1.8, 2.2, 1.0], frame: [2.6, 0.4], dark: Dark { late: [0.5, 0.6, 0.7, 0.3, 1.9], slow: 2.0, back: [2.0, 0.0, -4.0], head: [2.0, -10.0, -8.0] }, ..AS
    },
    Habit {
        id: "barrow", pace: [0.9, 0.8, 1.0], size: [0.9, 1.0], does: &[(Wrench, 0.6), (Reach, 1.6), (Slack, 1.4)], fear: Fear::GoesOn, own: barrow,
        hangs: Hangs { head: [4.0, 0.0, 5.0], ..EASY }, eyes: Eyes { you: 2.4, next: 1.6, secs: [1.0, 3.4], ..SEES },
        walk: [1.0, 1.3, 1.0, 0.4, 1.0], stands: Stands { back: [-2.0, 0.0, 0.0], head: [4.0, 0.0, 6.0], arms: [4.0, 2.0, 4.0, 0.0, -10.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::LookAround, 1.4, 4.0), (Act::Tap, 0.8, 2.4)], dark: Dark { late: [0.2, 0.2, 0.4, 0.2, 0.4], slow: 1.1, back: [-4.0, 0.0, 0.0], head: [14.0, 0.0, -12.0] }, ..AS
    },
    Habit {
        id: "fetch", pace: [1.5, 1.4, 0.7], size: [1.0, 1.0], does: &[(Wrench, 0.6), (Hark, 6.0), (Kick, 0.4), (Reach, 0.1)], still: 0.9, fear: Fear::Calm, sees_it_coming: true, own: fetch,
        hangs: Hangs { head: [6.0, 0.0, 0.0], ..EASY }, eyes: Eyes { you: 2.0, down: 0.4, secs: [3.0, 10.0], ..SEES },
        walk: [0.4, 0.6, 1.24, 0.8, 0.8], stands: Stands { head: [8.0, 0.0, 0.0], fidget: 0.3, breath: 0.4, shift: 0.3, ..UPRIGHT },
        idles: &[(Act::None, 9.0, 12.0), (Act::Scan, 1.0, 4.6)], blink: [3.0, 1.4, 1.0], dark: Dark { late: [0.4, 0.4, 0.4, 0.6, 0.8], slow: 1.5, back: [6.0, 0.0, 0.0], head: [16.0, 0.0, 0.0] }, ..AS
    },
];

/// Follows an edge with its head, from one end to the other, and back; and there is something in the corner.
fn gutterbrush(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    o.back([7.0, 0.0, 0.0], 0.5).nods(9.0 * k, 0.4);
    for (s, n) in [(s, 8), (-s, 6)] {
        for i in 0..n { let a = s * (-52.0 + 104.0 * i as f32 / (n - 1) as f32); o.looks(Look::To(a, -30.0)).face([(9.0 + if i % 2 == 0 { 3.0 } else { -2.0 }) * k, a * 0.36 * k, a * 0.07 * k], 0.24).back([7.0, a * 0.16, 0.0], 0.24).beat(0.245); }
        // (out with it)
        for _ in 0..2 { o.nods(17.0 * k, 0.10).turns(s * 23.0 * k, 0.10).beat(0.13).nods(8.0 * k, 0.12).turns(s * 17.0 * k, 0.12).beat(0.15); }
    }
    o.looks(Look::To(0.0, -30.0)).wait(0.3).eases(0.5);
}
/// Draws in; and after four seconds it peeps out, first with the one eye. Something goes round and round in its tank.
fn skimmer(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.back([15.0, 0.0, 0.0], 0.14).nods(17.0 * k, 0.12).shrugs(11.0, 0.12).lids(0.0, 0.07).sinks(2.6, 0.0, 0.14).breath(0.0, 0.05).beat(1.7);
    for n in 0..4 { let a = n as f32 * std::f32::consts::FRAC_PI_2; o.face([(17.0 + 3.0 * a.cos()) * k, 6.0 * a.sin() * k, 0.0], 0.24).beat(0.24); }
    o.lid(if s > 0.0 { R } else { L }, 0.6, 0.18).looks(Look::To(s * 40.0, 10.0)).nods(8.0 * k, 0.35).sinks(1.2, 0.0, 0.35).beat(0.7).looks(Look::To(-s * 30.0, 8.0)).beat(0.4).lids(1.1, 0.12).nods(-5.0 * k, 0.3).back([2.0, 0.0, 0.0], 0.3).sinks(0.0, 0.0, 0.3).shrugs(3.0, 0.3).looks(Look::You).beat(0.6);
    // (whose is it?)
    o.tilts(s * 11.0 * k, 0.2).beat(0.5).breath(1.0, 0.2).lids(1.0, 0.2).eases(0.4);
}
/// Five stops from the left to the right, and a picture at each; and then the whole way back, to see whether it is still there.
fn pathfinder(o: &mut Own) {
    let (s, k) = (o.way, if o.head() { 0.5 } else { 1.0 });
    o.back([-3.0, 0.0, 0.0], 0.4);
    for n in 0..5 {
        let a = -64.0 + 32.0 * n as f32;
        o.looks(Look::To(a, 2.0)).face([-4.0 * k, a * 0.5 * k, 0.0], 0.22).back([-3.0, a * 0.1, 0.0], 0.25).beat(0.42).lids(0.25, 0.04).lamp(1.35, 0.04).beat(0.09).lids(1.0, 0.05).lamp(1.0, 0.1).beat(0.20);
    }
    for n in (0..4).rev() { let a = -64.0 + 32.0 * n as f32; o.looks(Look::To(a, 2.0)).turns(a * 0.5 * k, 0.16).beat(0.24); }
    // (one would only have to be asked)
    o.looks(Look::You).face([0.0, 0.0, s * 9.0 * k], 0.3).wait(1.0).nods(7.0 * k, 0.4).wait(0.4).eases(0.5);
}
/// A snip, its head to one side; and one snip more: that is a bird.
fn topiary(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    o.looks(Look::To(s * 22.0, 12.0)).back([5.0, s * 5.0, 0.0], 0.4).face([-3.0, 0.0, 0.0], 0.3);
    for n in 0..3 {
        let up = [0.34, 0.02, 0.22][n];
        o.puts(h, A::Sh, [0.18 + 0.14 * n as f32, up, 0.78], P::In, 0.1, 0.35).fist(h, 0.0, 0.2).wrist(h, [10.0 - 10.0 * n as f32, 0.0, 30.0], 0.3).wait(0.36);
        for _ in 0..2 { o.fist(h, 1.0, 0.06).beat(0.12).fist(h, 0.0, 0.12).beat(0.16); }
        // (hm)
        o.back([-3.0, 0.0, 0.0], 0.35).face([-4.0, 0.0, if n % 2 == 0 { s } else { -s } * 17.0 * k], 0.35).lids(0.8, 0.2).wait(0.75).lids(1.0, 0.15).back([5.0, s * 5.0, 0.0], 0.3).face([-3.0, 0.0, 0.0], 0.25);
    }
    o.puts(h, A::Sh, [0.30, 0.18, 0.80], P::In, 0.1, 0.25).wait(0.26).fist(h, 1.0, 0.07).beat(0.3);
    // (there it goes)
    o.drops(h, 0.6).looks(Look::To(s * 30.0, 26.0)).nods(-9.0 * k, 0.4).wait(0.4).looks(Look::To(s * 50.0, 50.0)).face([-16.0 * k, s * 10.0 * k, 0.0], 0.7).wait(1.1).eases(0.6);
}
/// Wipes a slow ring, looks through; and as soon as somebody has turned their back it waves.
fn pane(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.45 } else { 1.0 };
    o.fist(h, 0.0, 0.2).back([5.0, 0.0, 0.0], 0.3);
    for n in 0..10 {
        let a = n as f32 * std::f32::consts::TAU / 7.0;
        o.wrist(h, [28.0 * a.sin(), 26.0 * a.cos(), 54.0], 0.26).puts(h, A::Sh, [0.10 + 0.22 * a.cos(), 0.06 + 0.22 * a.sin(), 0.84], P::Out, 0.0, 0.26).looks(Look::To(s * (8.0 + 14.0 * a.cos()), 6.0 + 12.0 * a.sin())).face([-6.0 * a.sin() * k, s * 6.0 * a.cos() * k, 0.0], 0.26).beat(0.265);
    }
    // (who lives there?)
    o.looks(Look::You).back([10.0, 0.0, 0.0], 0.35).face([-4.0 * k, 0.0, s * 13.0 * k], 0.3).lids(1.2, 0.15).wait(1.2).looks(Look::To(-s * 50.0, -10.0)).turns(-s * 9.0 * k, 0.12).lids(0.8, 0.1).wait(0.6).looks(Look::You).turns(0.0, 0.25).wait(0.3);
    o.puts(h, A::Sh, [0.34, 0.40, 0.50], P::Out, 0.0, 0.3);
    for n in 0..5 { o.wrist(h, [6.0, if n % 2 == 0 { 26.0 } else { -20.0 }, 60.0], 0.16).beat(0.17); }
    o.fist(h, 0.3, 0.15).puts(h, A::Heart, [1.0, 0.0, 1.0], P::Me, 0.4, 0.2).looks(Look::To(-s * 40.0, -30.0)).lids(1.0, 0.2).eases(0.4);
}
/// To the gate, at every one that opens: exactly as far as the chain goes. Before it lies down it turns round three times.
fn mutt(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    if o.about.soon.is_none() && o.chance(0.4) {
        // (nobody. It lies down)
        for n in 0..6 { let a = if n % 2 == 0 { s } else { -s }; o.looks(Look::To(a * 70.0, -40.0)).face([14.0 * k, a * 22.0 * k, 0.0], 0.36).back([9.0, a * 17.0, 0.0], 0.38).round(s * 6.0 * (n + 1) as f32, 0.38).beat(0.37); }
        o.nods(26.0 * k, 0.6).back([14.0, 0.0, 0.0], 0.6).lids(0.4, 0.5).round(0.0, 1.2).wait(1.4).lids(1.0, 0.1).looks(Look::Work).nods(-3.0, 0.15).wait(0.8).eases(0.5);
        return;
    }
    o.looks(Look::Work).nods(-7.0 * k, 0.12).back([-3.0, 0.0, 0.0], 0.15).breath(0.0, 0.05).lamp(1.3, 0.1).beat(0.7);
    for n in 0..3 {
        o.back([19.0, 0.0, 0.0], 0.14).face([-15.0 * k, 0.0, 0.0], 0.12).shrugs(-5.0, 0.14).throws(6.0, 0.0, 0.08).pulls(L, 1.0, 0.1).pulls(R, 1.0, 0.1).fists(1.0, 0.1).opens(0.8, 0.8, 0.05).beat(0.2).opens(0.15, 0.6, 0.08).throws(-1.6, 0.0, 0.08).back([6.0, 0.0, 0.0], 0.18).pulls(L, 0.3, 0.2).pulls(R, 0.3, 0.2).beat(if n == 2 { 0.3 } else { 0.36 });
    }
    // (that far)
    o.throws(0.0, 0.0, 0.2).pulls(L, 0.0, 0.3).pulls(R, 0.0, 0.3).back([2.0, 0.0, 0.0], 0.4).opens(0.0, 0.3, 0.2).face([4.0 * k, 0.0, 0.0], 0.4).breath(2.0, 0.2).wait(1.4).lamp(1.0, 0.4).breath(1.0, 0.4).eases(0.5);
}
/// Knocks on its cuff, listens, its head to the left: iron. To the right: copper. One of its drawers jumps open, and is shut at once.
fn tetanus(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    for n in 0..2 {
        let a = if n == 0 { s } else { -s };
        o.looks(Look::Hand(h)).puts(h, A::Sh, [0.30, 0.10 - 0.24 * n as f32, 0.74], P::In, 0.9, 0.3).fist(h, 1.0, 0.12).wait(0.2);
        for _ in 0..2 { o.wrist(h, [26.0, 0.0, 0.0], 0.10).beat(0.14).wrist(h, [-22.0, 0.0, 0.0], 0.05).pulls(h, 0.6, 0.04).beat(0.09).pulls(h, 0.0, 0.08).beat(0.1); }
        o.looks(Look::To(a * 30.0, 24.0)).face([0.0, a * 9.0 * k, a * 21.0 * k], 0.22).breath(0.0, 0.1).lids(0.75, 0.15).beat(0.85).nod(7.0 * k, 0.28).lids(1.0, 0.1);
    }
    // (not that one)
    o.looks(Look::Chest).lids(1.3, 0.04).back([-9.0, 0.0, 0.0], 0.09).shrugs(11.0, 0.08).nods(16.0 * k, 0.1).beat(0.18).puts(1 - h, A::Belly, [0.6, 0.0, 0.6], P::Me, 0.2, 0.16).fist(1 - h, 0.1, 0.1).back([8.0, 0.0, 0.0], 0.12).beat(0.3).looks(Look::You).nods(0.0, 0.2).wait(0.5).looks(Look::To(-s * 40.0, 20.0)).breath(1.0, 0.3).lids(1.0, 0.2).lips(0.2, 0.6).wait(0.7).eases(0.5);
}
/// Its head goes into every hole; it knocks, and waits for the answer. There is one; it nods.
fn drain(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    for a in [s * 26.0, -s * 18.0] {
        o.looks(Look::To(a, -48.0)).back([19.0, a * 0.3, 0.0], 0.7).face([20.0 * k, a * 0.3 * k, 0.0], 0.6).sinks(1.6, 0.0, 0.6).lamp(1.4, 0.4).beat(0.8);
        for _ in 0..3 { o.nods(26.0 * k, 0.06).throws(0.9, 0.0, 0.05).beat(0.09).nods(18.0 * k, 0.12).throws(0.0, 0.0, 0.1).beat(0.22); }
        o.tilts(a.signum() * 17.0 * k, 0.4).breath(0.0, 0.2).lamp(0.8, 0.4).beat(1.4);
    }
    // (it is not an echo)
    o.lids(1.2, 0.08).lamp(1.5, 0.08).back([4.0, 0.0, 0.0], 0.3).tilts(0.0, 0.2).nods(4.0 * k, 0.25).beat(0.6).nod(10.0 * k, 0.6).nod(7.0 * k, 0.5).lids(1.0, 0.3).lamp(1.0, 0.4).breath(1.0, 0.3).eases(0.6);
}
/// Its weight goes from one foot to the other. And then it will not go on; and there is nobody who could move it.
fn burro(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    for n in 0..4 { let a = if n % 2 == 0 { s } else { -s }; o.back([4.0, 0.0, a * 9.0], 0.7).hips([0.0, 0.0, -a * 6.0], 0.7).face([(11.0 + if n % 2 == 0 { 5.0 } else { 0.0 }) * k, a * 4.0 * k, -a * 5.0 * k], 0.65).throws(0.0, a * 1.4, 0.5).pulls(if a > 0.0 { R } else { L }, 0.35, 0.4).pulls(if a > 0.0 { L } else { R }, 0.0, 0.4).beat(0.76); }
    // (no)
    o.throws(-2.4, 0.0, 0.2).pulls(L, 0.8, 0.25).pulls(R, 0.8, 0.25).back([-13.0, 0.0, 0.0], 0.3).hips([5.0, 0.0, 0.0], 0.3).face([-9.0 * k, 0.0, 0.0], 0.28).legs([0.0, 15.0, 0.0, 4.0], 0.3).fists(1.0, 0.2).lids(0.5, 0.15).sinks(1.8, 0.0, 0.3).looks(Look::To(0.0, 12.0)).breath(0.0, 0.2).beat(2.1);
    o.tilts(s * 8.0 * k, 0.5).beat(0.6).throws(0.0, 0.0, 0.4).pulls(L, 0.0, 0.5).pulls(R, 0.0, 0.5).lids(1.0, 0.4).breath(1.9, 0.3).nods(12.0 * k, 0.8).back([5.0, 0.0, 0.0], 0.8).wait(0.8).breath(1.0, 0.4).eases(0.7);
}
/// Bows its lamp before the feet of whoever goes by, and goes with them, as far as it reaches; and comes back by itself.
fn pathlight(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::You).lamp(0.8, 0.4).face([-3.0, -s * 14.0 * k, 0.0], 0.6).back([0.0, -s * 10.0, 0.0], 0.7).beat(0.8);
    o.looks(Look::To(-s * 38.0, -44.0)).back([13.0, -s * 12.0, 0.0], 0.9).face([20.0 * k, -s * 12.0 * k, 0.0], 0.9).lamp(1.55, 0.8).lids(0.85, 0.5).beat(1.0);
    for n in 1..6 { let a = -s * 38.0 + s * 17.0 * n as f32; o.looks(Look::To(a, -44.0 + 2.0 * n as f32)).back([13.0, a * 0.3, s * 2.0 * n as f32], 0.5).face([(20.0 - n as f32) * k, a * 0.32 * k, 0.0], 0.5).throws(0.0, s * 0.25 * n as f32, 0.4).beat(0.5); }
    // (there they are at home)
    o.looks(Look::To(s * 62.0, -8.0)).nods(2.0, 0.6).beat(0.9).lamp(0.6, 0.3).beat(0.25).lamp(1.3, 0.3).beat(0.35).throws(0.0, 0.0, 0.5).lamp(1.0, 1.2).lids(1.0, 0.4).eases(1.4);
}
/// Leans over with a little steam, nods, and waits, for more is coming. She has heard it before.
fn samovar(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let to = if o.chance(0.5) { Look::You } else { Look::After };
    o.looks(to).back([15.0, s * 6.0, s * 9.0], 0.8).face([5.0 * k, 0.0, s * 14.0 * k], 0.7).lids(0.85, 0.3).breath(2.0, 0.4).opens(0.18, 0.1, 0.3).wait(0.9);
    for n in 0..3 { o.nod((8.0 - n as f32) * k, 0.42).brows(if n == 1 { 0.6 } else { 0.1 }, 0.15).wait(0.35); }
    // (and then?)
    o.opens(0.0, 0.3, 0.2).brows(0.8, 0.2).tilts(-s * 11.0 * k, 0.5).back([18.0, s * 7.0, s * 11.0], 0.7).lids(1.15, 0.2).breath(0.0, 0.1).wait(1.5);
    o.lips(0.55, 0.8).shake(9.0 * k, 4, 0.17).brows(0.0, 0.3).back([6.0, 0.0, 0.0], 0.5).breath(1.0, 0.3).lids(1.0, 0.2).nod(9.0 * k, 0.4).eases(0.6);
}
/// Comes up at every gate that opens, its lid a crack: is it for here? It is not for here. It goes down again.
fn parcel(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::Work).back([-9.0, 0.0, 0.0], 0.18).face([-12.0 * k, 0.0, 0.0], 0.15).shrugs(5.0, 0.15).sinks(-1.6, 0.0, 0.16).lids(1.25, 0.08).lamp(1.35, 0.08).opens(0.3, 0.5, 0.1).throws(0.8, 0.0, 0.12).beat(0.8);
    o.looks(Look::You).face([-6.0 * k, 0.0, s * 9.0 * k], 0.2).beat(0.5).nod(5.0 * k, 0.24).beat(0.6);
    // (no)
    o.throws(0.0, 0.0, 0.3).lamp(0.75, 0.6).lids(0.55, 0.5).opens(0.0, 0.3, 0.3).back([12.0, 0.0, 0.0], 0.9).face([17.0 * k, 0.0, 0.0], 0.8).shrugs(-4.0, 0.7).sinks(1.8, 0.0, 0.8).looks(Look::Feet).beat(1.2);
    o.looks(Look::To(s * 50.0, -4.0)).turns(s * 8.0 * k, 0.4).beat(0.7).looks(Look::Feet).turns(0.0, 0.4).beat(0.6).lamp(1.0, 0.4).lids(1.0, 0.4).eases(0.6);
}
/// Turns to whoever has gone dark, and holds out a lead. For each that she loses one of her lamps goes out.
fn plug(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    o.looks(Look::After).back([5.0, s * 18.0, s * 4.0], 0.5).face([4.0, s * 20.0 * k, 0.0], 0.4).round(s * 12.0, 0.8).lids(1.1, 0.1).wait(0.7);
    o.fingers(h, 0.7, 0.2).thumb(h, 0.9, 0.2).wrist(h, [-10.0, 0.0, 40.0], 0.35).shoulder(h, 4.0, 13.0, 0.4).puts(h, A::Sh, [0.40, -0.20, 0.86], P::Up, 0.75, 0.55).pulls(h, 0.55, 0.4).throws(0.0, s * 1.2, 0.4).wait(0.8);
    // (take it. Take it)
    for _ in 0..2 { o.shoulder(h, 7.0, 19.0, 0.18).wrist(h, [16.0, 0.0, 40.0], 0.16).pulls(h, 0.8, 0.12).beat(0.28).shoulder(h, 4.0, 11.0, 0.22).wrist(h, [-6.0, 0.0, 40.0], 0.2).pulls(h, 0.4, 0.2).beat(0.4); }
    o.throws(0.0, 0.0, 0.4).pulls(h, 0.0, 0.5).wait(0.5);
    // (one less)
    o.lamp(0.45, 0.12).nods(15.0 * k, 0.8).fist(h, 0.95, 0.5).puts(h, A::Heart, [0.6, -0.6, 1.0], P::Me, 0.9, 0.8).back([7.0, s * 6.0, 0.0], 0.8).looks(Look::Feet).lids(0.7, 0.4).wait(1.4).lamp(1.0, 0.9).lids(1.0, 0.3).eases(0.7);
}
/// Is not allowed to look away. It turns so as never to lose sight of it; and once, when it is at its worst, the iris shuts, for less than half a second.
fn bead(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.6 } else { 1.0 };
    o.looks(Look::Work).lids(1.05, 0.1).breath(0.0, 0.2);
    // (it stays where it is; all the rest of it goes round that)
    for (a, b) in [(16.0, 9.0), (-13.0, -10.0), (9.0, 6.0)] { o.round(s * a, 1.0).back([0.0, -s * a * 0.7, s * b], 1.0).face([0.0, -s * a * 0.5 * k, -s * b * 0.8 * k], 1.0).throws(0.0, s * b * 0.1, 0.7).beat(1.0); }
    o.lamp(1.3, 0.1).nods(3.0, 0.2).beat(0.5);
    o.lids(0.0, 0.05).lamp(0.1, 0.05).beat(0.40).lids(1.15, 0.05).lamp(1.0, 0.1);
    // (has anybody seen that?)
    o.throws(0.0, 0.0, 0.3).beat(0.5).looks(Look::You).beat(0.55).looks(Look::Work).beat(0.8).lids(1.0, 0.2).breath(1.0, 0.3).eases(0.7);
}
/// The better ear to you, and his brows up. He has heard something else; and goes on reading.
fn dewey(o: &mut Own) {
    let s = 1.0;
    let k = if o.head() { 0.5 } else { 1.0 };
    for n in 0..5 { let a = -16.0 + 8.0 * n as f32; o.looks(Look::To(a, -26.0)).face([12.0 * k, a * 0.4 * k, 0.0], 0.24).beat(0.28); }
    o.looks(Look::You).face([3.0, -s * 9.0 * k, 0.0], 0.4).lids(0.9, 0.1).wait(0.5);
    // (eh?)
    o.face([4.0, s * 31.0 * k, s * 19.0 * k], 0.5).back([9.0, s * 9.0, s * 6.0], 0.6).throws(0.5, s * 0.8, 0.5).brows(1.0, 0.2).lids(1.15, 0.2).opens(0.2, 0.3, 0.2).breath(0.0, 0.1).wait(1.7);
    o.nod(9.0 * k, 0.5).opens(0.0, 0.3, 0.2).lips(0.5, 0.8).brows(0.1, 0.4).wait(0.9);
    // (the second volume)
    o.throws(0.0, 0.0, 0.4).breath(1.0, 0.4).back([5.0, 0.0, 0.0], 0.7).looks(Look::To(-16.0, -28.0)).face([12.0 * k, -5.0 * k, 0.0], 0.6).shake(4.0 * k, 3, 0.25).lids(1.0, 0.2).brows(0.0, 0.3).eases(0.7);
}
/// The lid open under anything that falls. A tilt; it tastes it; and there is a judgement on whoever that was.
fn binny(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::To(s * 16.0, 48.0)).back([-9.0, 0.0, s * 5.0], 0.35).face([-17.0 * k, s * 6.0 * k, 0.0], 0.3).opens(0.9, 0.9, 0.2).lids(1.2, 0.1);
    for i in [L, R] { o.puts(i, A::Sh, [0.40, 0.20, 0.60], P::Up, 0.1, 0.4); }
    for n in 0..3 { let a = if n % 2 == 0 { s } else { -s }; o.back([-9.0, 0.0, a * 7.0], 0.28).throws(0.0, a * 1.4, 0.2).tilts(-a * 6.0 * k, 0.26).beat(0.32); }
    // (got it)
    o.throws(0.0, 0.0, 0.1).opens(0.0, 0.5, 0.06).nods(9.0 * k, 0.08).back([6.0, 0.0, 0.0], 0.14).sinks(1.8, 0.0, 0.1).lids(0.6, 0.08).beat(0.3).sinks(0.0, 0.0, 0.2);
    for n in 0..5 { o.opens(if n % 2 == 0 { 0.22 } else { 0.0 }, 0.6, 0.10).tilts(if n % 2 == 0 { 5.0 } else { -4.0 } * k, 0.14).beat(0.16); }
    o.looks(Look::To(s * 30.0, 20.0)).face([-4.0, 0.0, s * 13.0 * k], 0.3).beat(0.6);
    // (number nine)
    if o.chance(0.6) { o.looks(Look::You).lids(1.0, 0.1).smiles(0.7, 0.2).nod(11.0 * k, 0.32).nod(8.0 * k, 0.3); } else { o.looks(Look::You).lids(0.7, 0.1).smiles(-0.6, 0.2).shake(12.0 * k, 4, 0.16); }
    o.wait(0.5).smiles(0.05, 0.3).lids(1.0, 0.2).eases(0.5);
}
/// Both her hands pump, a turn in four seconds; and she nods to the one beside her, and tells them about a ferry.
fn kidney(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(if s > 0.0 { Look::After } else { Look::Before }).face([4.0, s * 9.0 * k, s * 8.0 * k], 0.8).back([4.0, s * 9.0, 0.0], 0.8).smiles(0.35, 0.6).lids(0.85, 0.5);
    for n in 0..4 {
        let a = if n % 2 == 0 { L } else { R };
        o.fist(a, 0.85, 0.9).wrist(a, [-14.0, 0.0, 20.0], 0.9).shoulder(a, -4.0, 5.0, 0.9).puts(a, A::Front, [2.6, 0.8, 1.0], P::In, 0.9, 0.9).fist(1 - a, 0.05, 0.9).wrist(1 - a, [10.0, 0.0, 20.0], 0.9).shoulder(1 - a, 5.0, 0.0, 0.9).puts(1 - a, A::Front, [2.6, -1.6, 1.0], P::In, 0.05, 0.9).lamp(if n % 2 == 0 { 1.2 } else { 0.85 }, 0.9);
        o.lips(0.35, 0.6).beat(0.55);
        if n % 2 == 1 { o.nod(7.0 * k, 0.42); } else { o.beat(0.42); }
    }
    o.lamp(1.0, 0.5).lids(1.0, 0.4).smiles(0.1, 0.5).eases(0.9);
}
/// Half a turn, so that both boards can be read; and he calls it out. Everything must go.
fn sandwich(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    let calls = |o: &mut Own| {
        o.face([-13.0 * k, 0.0, 0.0], 0.15).back([-8.0, 0.0, 0.0], 0.2).puts(h, A::Mouth, [2.0, -0.4, 1.6], P::Me, 0.2, 0.25).lamp(1.25, 0.1);
        for n in 0..4 { o.opens(if n == 3 { 0.9 } else { 0.6 }, 0.8, 0.07).beat(if n == 3 { 0.42 } else { 0.15 }).opens(0.1, 0.4, 0.07).beat(0.09); }
        o.lamp(1.0, 0.2);
    };
    o.looks(Look::To(-s * 30.0, 8.0));
    calls(o);
    // (and the other side)
    o.looks(Look::To(s * 70.0, 6.0)).face([-4.0, s * 10.0 * k, 0.0], 0.6).round(s * 46.0, 1.2).hips([0.0, s * 9.0, 0.0], 1.0).back([-3.0, s * 13.0, 0.0], 1.0);
    for n in 0..4 { let a = if n % 2 == 0 { L } else { R }; o.foot(a, [0.4, 1.8, 0.4, 0.2], 0.16).beat(0.17).foot(a, [0.0; 4], 0.14).beat(0.15); }
    calls(o);
    // (is somebody coming round that corner?)
    o.drops(h, 0.4).looks(Look::To(s * 88.0, 0.0)).nods(0.0, 0.3).tilts(s * 7.0 * k, 0.3).wait(1.1).round(0.0, 1.0).looks(Look::To(0.0, 0.0)).nods(10.0 * k, 0.6).wait(0.6).eases(0.8);
}
/// Somebody has pulled her arm: her eyes roll, and come to a stand one after another, three clacks. Not this time.
fn nickel(o: &mut Own) {
    let h = if o.has[R] { R } else { L };
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::You).fist(h, 0.95, 0.15).puts(h, A::Sh, [0.46, 0.50, 0.40], P::In, 1.0, 0.35).wait(0.35);
    // (down with it)
    o.puts(h, A::Sh, [0.46, -0.56, 0.44], P::In, 1.0, 0.24).shoulder(h, -9.0, 0.0, 0.22).back([5.0, 0.0, s * 9.0], 0.24).pulls(h, 0.9, 0.16).throws(0.0, s * 2.4, 0.12).beat(0.36).pulls(h, 0.0, 0.3).shoulder(h, 0.0, 0.0, 0.4).back([0.0; 3], 0.4).throws(0.0, 0.0, 0.3).lids(1.2, 0.08);
    for n in 0..9 { o.looks(Look::To(if n % 2 == 0 { 6.0 } else { -6.0 }, if n % 2 == 0 { 34.0 } else { -34.0 })).nods(if n % 2 == 0 { -3.0 } else { 3.0 } * k, 0.09).beat(0.10); }
    // (clack, clack, clack)
    for n in 0..3 { o.looks(Look::To(-12.0 + 12.0 * n as f32, 0.0)).turns((-6.0 + 6.0 * n as f32) * k, 0.06).nods(5.0 * k, 0.05).lamp(1.35, 0.04).beat(0.12).nods(0.0, 0.1).lamp(1.0, 0.1).beat(0.32); }
    if o.chance(0.16) {
        // (well!)
        o.smiles(1.0, 0.05).opens(0.7, 0.9, 0.05).back([-9.0, 0.0, 0.0], 0.15);
        for n in 0..8 { o.lamp(if n % 2 == 0 { 1.7 } else { 0.5 }, 0.05).fist(1 - h, if n % 2 == 0 { 0.0 } else { 0.6 }, 0.07).beat(0.13); }
        o.lamp(1.0, 0.2).opens(0.0, 0.3, 0.2);
    } else { o.looks(Look::You).face([5.0 * k, 0.0, s * 13.0 * k], 0.35).shrugs(9.0, 0.3).fists(0.0, 0.25).wrists([6.0, 0.0, 56.0], 0.3).puts(1 - h, A::Sh, [0.44, -0.40, 0.44], P::Up, 0.0, 0.35).smiles(-0.4, 0.3).lids(0.8, 0.2).wait(1.0); }
    o.smiles(0.05, 0.4).lids(1.0, 0.2).fists(0.3, 0.3).eases(0.5);
}
/// A hand round the flames when the frame swings. One of them goes out for each that is taken; it is lit again from the next.
fn wick(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::To(s * 8.0, -20.0)).back([8.0, 0.0, 0.0], 0.9).face([12.0 * k, 0.0, s * 5.0 * k], 0.9).fist(h, 0.3, 0.5).wrist(h, [-12.0, 0.0, -40.0], 0.8).puts(h, A::Crown, [1.0, 1.6, 2.6], P::In, 0.3, 1.0).shoulder(h, 5.0, 8.0, 0.8).breath(0.0, 0.3).beat(1.0);
    for v in [0.8, 1.2, 0.6, 1.1, 0.9] { o.lamp(v, 0.16).beat(0.21); }
    // (that was one)
    o.looks(Look::Work).nods(3.0, 0.7).lamp(0.35, 0.14).lids(0.6, 0.5).beat(1.2).lips(0.2, 0.7).beat(0.8);
    // (from the next)
    o.looks(Look::To(-s * 10.0, -14.0)).tilts(-s * 14.0 * k, 0.9).lamp(0.6, 0.7).beat(1.0).lamp(1.0, 0.8).lids(1.0, 0.5).breath(1.0, 0.5).nods(9.0 * k, 0.8).eases(1.2);
}
/// Two fingers to the cap; a hand out to one side: this way, please, and mind the joint in the floor. And back, for whoever has not come yet.
fn barrow(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::You).puts(h, A::Crown, [0.9, 0.2, 0.8], P::Down, 0.5, 0.4).face([6.0 * k, 0.0, s * 6.0 * k], 0.4).beat(0.7).puts(h, A::Sh, [1.0, -0.30, 0.50], P::Up, 0.0, 0.7).back([6.0, s * 14.0, 0.0], 0.8).looks(Look::To(s * 60.0, -14.0)).beat(1.0);
    for n in 0..2 { o.throws(0.25, 0.0, 0.10).nods(9.0 * k, 0.10).beat(0.14).throws(0.0, 0.0, 0.2).nods(2.0 * k, 0.2).beat(0.36 + 0.1 * n as f32); }
    o.looks(Look::You).tilts(-s * 14.0 * k, 0.4).lamp(1.35, 0.2).wait(1.1).lamp(1.0, 0.3).drops(h, 0.6).eases(0.7);
}
/// Lies down across whatever there is to cross; puts its head on its feet; and only its ears are still up. Then it has heard something, and is not surprised.
fn fetch(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    let low = if o.stands() { 3.0 } else { 0.6 };
    o.looks(Look::To(s * 20.0, -8.0)).back([10.0, 0.0, 0.0], 1.4).nods(20.0 * k, 1.4).sinks(low, 0.0, 1.4).lids(0.5, 1.2).breath(0.3, 0.6).wait(2.4);
    o.lids(1.0, 0.08).turns(s * 26.0 * k, 0.16).nods(-6.0 * k, 0.16).breath(0.0, 0.1).looks(Look::To(s * 64.0, 4.0)).wait(1.8);
    // (forty. Thirty-eight)
    for n in 0..4 { o.lamp(1.5, 0.06).beat(0.10).lamp(1.0, 0.2).turns(s * (26.0 - 5.0 * n as f32) * k, 0.3).beat(0.62); }
    o.sinks(0.0, 0.0, 0.6).back([0.0; 3], 0.6).nods(4.0 * k, 0.6).breath(1.0, 0.6).eases(0.8);
}
