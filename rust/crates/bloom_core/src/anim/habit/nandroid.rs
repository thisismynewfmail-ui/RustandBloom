//! The nandroids: at once, quick, a little too far and back again; and everybody can see what they think of it.

use super::*;
use crate::anim::clip::{A, P};
use crate::anim::own::{Look, Own, L, R};
use Effort::*;

pub(super) const ROWS: &[Habit] = &[
    Habit { id: "clementine", own: clementine, ..AS },
    Habit {
        id: "marigold", pace: [0.75, 0.45, 1.25], size: [1.05, 1.1], does: &[(Reach, 2.4), (Hush, 0.1), (Slack, 0.2), (Hark, 0.3), (Crane, 1.6)], fear: Fear::Pleads, often: 1.5, own: marigold,
        hangs: Hangs { back: [2.0, 0.0, 2.0], head: [-3.0, 0.0, 6.0], fist: [-0.2; 2], wrist: [[10.0, 0.0, 24.0]; 2], ..EASY }, eyes: Eyes { you: 2.4, next: 2.6, up: 1.4, secs: [0.4, 1.8], ..SEES },
        walk: [1.4, 1.7, 1.05, 2.0, 1.0], stands: Stands { head: [-4.0, 0.0, 2.0], arms: [2.0, 6.0, 24.0, 0.0, -6.0], fidget: 1.4, folds: 0.35, ..UPRIGHT },
        idles: &[(Act::None, 1.2, 1.6), (Act::Gesture, 1.6, 4.0), (Act::Explain, 1.2, 4.0), (Act::Dust, 0.6, 4.0), (Act::Preen, 0.5, 3.0), (Act::LookAround, 1.0, 3.6)], blink: [0.8, 1.0, 1.0], dark: Dark { late: [0.0, 0.1, 0.0, 0.3, 0.5], slow: 0.9, back: [-4.0, 0.0, 0.0], head: [-14.0, -18.0, -30.0] }, ..AS
    },
    Habit {
        id: "rosemary", pace: [1.5, 1.7, 0.7], size: [0.65, 0.6], does: &[(Shudder, 0.2), (Run, 0.1), (Kick, 0.2), (Hark, 1.4), (Slack, 1.4)], still: 0.5, fear: Fear::Calm, own: rosemary,
        hangs: Hangs { back: [-1.0, 0.0, 0.0], head: [-1.0, 0.0, -7.0], up: [-3.0; 2], fist: [0.1; 2], ..EASY }, eyes: Eyes { work: 1.6, down: 1.4, secs: [2.0, 6.0], ..SEES },
        walk: [0.8, 0.5, 1.12, 0.9, 1.3], stands: Stands { back: [-1.0, 0.0, 0.0], head: [-5.0, 0.0, -5.0], up: -2.0, toes: -0.3, fidget: 0.2, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 7.0), (Act::CrossArms, 1.0, 7.0), (Act::Sigh, 0.7, 2.8), (Act::Dust, 0.7, 5.0)], blink: [2.0, 1.8, 0.5], frame: [1.6, 0.6], dark: Dark { late: [0.5, 0.5, 0.5, 0.5, 0.2], slow: 0.9, back: [-16.0, -4.0, -5.0], head: [-20.0, -9.0, -12.0] }, ..AS
    },
    Habit {
        id: "beatrix", pace: [0.95, 0.9, 0.9], size: [0.9, 0.8], does: &[(Wrench, 1.8), (Shudder, 0.3), (Curl, 0.3), (Behind, 1.4)], fear: Fear::Fights, own: beatrix,
        hangs: Hangs { back: [-6.0, 0.0, 0.0], head: [-8.0, 0.0, 0.0], up: [-2.0; 2], ahead: -3.0, fist: [0.0; 2], ..EASY }, eyes: Eyes { you: 2.2, work: 1.6, down: 0.6, secs: [0.8, 2.4], ..SEES },
        walk: [0.8, 0.8, 1.32, 0.9, 0.9], stands: Stands { back: [-6.0, 0.0, 0.0], head: [-10.0, 0.0, -4.0], up: -1.0, open: 6.0, toes: -0.2, fidget: 0.3, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 4.0), (Act::Dust, 1.8, 4.0), (Act::HandsOnHips, 1.2, 5.0), (Act::CheckNails, 1.0, 3.0), (Act::Scan, 0.8, 4.6)], blink: [1.4, 0.9, 0.5], dark: Dark { late: [0.2, 0.2, 0.6, 0.1, 0.1], slow: 0.9, back: [-6.0, -12.0, -4.0], head: [-4.0, -26.0, -10.0] }, ..AS
    },
    Habit {
        id: "tabitha", pace: [1.1, 1.5, 0.8], size: [0.7, 0.7], does: &[(Shudder, 0.1), (Run, 0.2), (Kick, 0.5), (Hark, 2.4), (Hush, 0.4)], still: 0.7, fear: Fear::Freezes, own: tabitha,
        hangs: Hangs { back: [0.0, 0.0, 0.0], head: [2.0, 0.0, 15.0], up: [-1.0; 2], fist: [-0.1; 2], ..EASY }, eyes: Eyes { work: 3.0, you: 2.0, secs: [2.4, 8.0], ..SEES },
        walk: [0.7, 0.4, 0.96, 0.4, 0.8], stands: Stands { back: [-1.0, 0.0, 0.0], head: [0.0, 0.0, 12.0], toes: -0.3, fidget: 0.05, breath: 0.4, ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Curtsy, 0.5, 2.5), (Act::LookAround, 0.6, 3.6)], blink: [5.0, 1.0, 0.5], dark: Dark { late: [0.1, 0.2, 0.2, 0.3, 1.2], slow: 1.0, back: [-4.0, 0.0, 10.0], head: [-16.0, 0.0, 20.0] }, ..AS
    },
    Habit {
        id: "winifred", pace: [1.45, 1.2, 0.7], size: [0.7, 0.7], does: &[(Kick, 0.2), (Run, 0.2), (Reach, 1.8), (Slack, 2.4), (Wrench, 0.5)], fear: Fear::GoesOn, own: winifred,
        hangs: Hangs { back: [8.0, 0.0, 0.0], head: [8.0, 0.0, 5.0], up: [1.0; 2], ahead: 4.0, fist: [0.05; 2], ..EASY }, eyes: Eyes { down: 1.8, next: 1.6, secs: [1.4, 5.0], ..SEES },
        walk: [0.9, 0.6, 0.82, 0.8, 1.5], stands: Stands { back: [8.0, 0.0, 0.0], head: [2.0, 0.0, 3.0], open: -5.0, toes: -0.3, fidget: 0.5, ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::Dust, 1.0, 5.0), (Act::Sew, 0.9, 6.0), (Act::Sigh, 0.8, 2.8)], blink: [1.4, 1.6, 0.5], dark: Dark { late: [0.3, 0.2, 0.5, 0.2, 0.4], slow: 1.2, back: [-10.0, -14.0, -5.0], head: [-8.0, -24.0, -12.0] }, ..AS
    },
    Habit {
        id: "odette", pace: [1.4, 1.1, 0.7], size: [1.0, 1.15], does: &[(Shudder, 0.3), (Arch, 2.2), (Run, 0.3), (Wrench, 0.5), (Slack, 1.4)], fear: Fear::Freezes, own: odette,
        hangs: Hangs { back: [-6.0, 0.0, 4.0], head: [-4.0, 10.0, -7.0], up: [-7.0; 2], fist: [-0.25; 2], wrist: [[20.0, 8.0, 10.0], [-18.0, 8.0, 0.0]], feet: 26.0, ..EASY }, eyes: Eyes { up: 2.0, you: 0.6, secs: [1.6, 5.0], ..SEES },
        walk: [0.6, 0.5, 1.30, 1.4, 0.4], stands: Stands { back: [-5.0, 0.0, 0.0], head: [-6.0, 6.0, -5.0], up: -6.0, open: 7.0, toes: 0.25, arms: [3.0, 10.0, 26.0, 8.0, -8.0], fidget: 0.2, folds: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Twirl, 0.35, 1.5), (Act::Curtsy, 0.7, 2.5), (Act::Sigh, 0.6, 2.8)], blink: [1.8, 1.5, 0.5], dark: Dark { late: [0.3, 0.5, 0.6, 0.2, 0.3], slow: 1.3, back: [12.0, 0.0, 8.0], head: [6.0, 10.0, 6.0] }, ..AS
    },
    Habit {
        id: "philippa", pace: [0.95, 0.8, 1.0], size: [0.9, 0.8], does: &[(Crane, 3.4), (Reach, 0.6), (Hark, 0.6), (Curl, 1.4)], fear: Fear::GoesOn, own: philippa,
        hangs: Hangs { back: [8.0, 0.0, 0.0], head: [6.0, 0.0, 0.0], up: [4.0; 2], ahead: 5.0, fist: [0.1; 2], ..EASY }, eyes: Eyes { next: 3.4, you: 0.8, down: 1.4, secs: [1.0, 3.4], ..SEES },
        walk: [0.8, 0.8, 0.90, 0.4, 0.8], stands: Stands { back: [7.0, 0.0, 0.0], head: [6.0, 0.0, 2.0], up: 3.0, open: -8.0, fidget: 1.3, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 4.0), (Act::Read, 2.4, 7.0), (Act::Coy, 0.7, 3.0), (Act::Wring, 0.6, 3.4)], blink: [1.0, 1.0, 1.0], dark: Dark { late: [0.2, 0.0, 0.4, 0.0, 0.2], slow: 1.1, back: [10.0, -4.0, -5.0], head: [14.0, -9.0, -12.0] }, ..AS
    },
    Habit {
        id: "cordelia", pace: [1.35, 1.3, 0.7], size: [0.7, 0.6], does: &[(Hark, 4.0), (Kick, 0.2), (Run, 0.1), (Wrench, 0.3), (Shudder, 0.4)], still: 0.4, fear: Fear::Calm, sees_it_coming: true, own: cordelia,
        hangs: Hangs { back: [0.0, 0.0, 0.0], head: [6.0, 0.0, 10.0], up: [-4.0; 2], fist: [0.0; 2], ..EASY }, eyes: Eyes { you: 0.5, work: 0.6, secs: [3.0, 9.0], ..SEES },
        walk: [1.0, 0.4, 0.94, 0.5, 0.7], stands: Stands { back: [0.0, 0.0, 0.0], head: [2.0, 0.0, 9.0], up: -2.0, toes: -0.1, fidget: 0.3, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 7.0), (Act::Dust, 1.4, 6.0), (Act::Pray, 0.8, 6.0)], blink: [0.7, 6.0, 0.5], dark: Dark { late: [0.2, 0.3, 0.3, 0.1, -0.9], slow: 1.6, back: [-6.0, -8.0, -12.0], head: [-8.0, -18.0, -30.0] }, ..AS
    },
    Habit {
        id: "dorothea", pace: [0.9, 0.8, 1.0], size: [1.25, 1.3], does: &[(Kick, 1.8), (Wrench, 2.0), (Shudder, 0.4), (Curl, 0.3), (Hush, 0.2)], fear: Fear::Fights, own: dorothea,
        hangs: Hangs { back: [1.0, 0.0, 0.0], head: [-2.0, 0.0, 4.0], up: [0.0; 2], fist: [0.15; 2], knees: 3.0, ..EASY }, eyes: Eyes { you: 1.8, next: 1.6, up: 1.4, secs: [0.8, 2.8], ..SEES },
        walk: [1.3, 1.9, 1.38, 2.4, 1.9], stands: Stands { back: [0.0, 0.0, 0.0], head: [-6.0, 0.0, -2.0], open: 4.0, toes: -0.3, arms: [4.0, 0.0, 8.0, 0.0, 14.0], fidget: 0.8, folds: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 4.0), (Act::HandsOnHips, 1.8, 5.0), (Act::Stretch, 1.0, 3.2), (Act::Shade, 1.0, 4.0), (Act::KickDirt, 0.5, 1.6)], blink: [1.3, 1.0, 0.5], frame: [0.9, 1.3], dark: Dark { late: [0.1, 0.0, 0.0, 0.0, 0.1], slow: 0.7, back: [6.0, -4.0, 6.0], head: [0.0, 0.0, 8.0] }, ..AS
    },
    Habit {
        id: "henrietta", pace: [1.2, 1.2, 0.8], size: [0.75, 0.6], does: &[(Kick, 0.3), (Run, 0.2), (Behind, 1.4), (Brace, 1.6), (Reach, 0.2)], still: 0.3, fear: Fear::GoesOn, own: henrietta,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [4.0, 0.0, 0.0], up: [1.0, 4.0], fist: [0.0, 0.75], wrist: [[0.0; 3], [-16.0, 0.0, -30.0]], ..EASY }, eyes: Eyes { hands: 2.6, down: 1.2, secs: [1.4, 4.4], ..SEES },
        walk: [0.5, 0.5, 1.08, 0.3, 0.8], stands: Stands { back: [-3.0, 0.0, 0.0], head: [1.0, 0.0, -4.0], up: 1.0, toes: -0.2, fidget: 0.3, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Shelve, 1.2, 3.2), (Act::SeeHand, 1.2, 4.4), (Act::LookAround, 0.9, 3.6)], blink: [1.6, 0.9, 0.5], dark: Dark { late: [0.1, 0.1, 1.4, 0.1, 0.3], slow: 1.0, back: [2.0, -10.0, -5.0], head: [2.0, -20.0, -16.0] }, ..AS
    },
    Habit {
        id: "josephine", pace: [0.85, 0.7, 1.0], size: [0.95, 0.9], does: &[(Wrench, 1.6), (Pry, 4.0), (Shudder, 0.2), (Curl, 0.2), (Slack, 0.3), (Hush, 0.3)], fear: Fear::GoesOn, own: josephine,
        hangs: Hangs { back: [2.0, 0.0, -3.0], head: [2.0, -10.0, -5.0], up: [3.0, 0.0], fist: [0.3, 0.05], wrist: [[-8.0, 0.0, 20.0], [0.0; 3]], ..EASY }, eyes: Eyes { hands: 4.0, up: 1.6, secs: [1.0, 4.0], ..SEES },
        walk: [0.9, 1.3, 1.20, 1.5, 1.4], stands: Stands { back: [2.0, 0.0, 0.0], head: [-2.0, 0.0, -2.0], toes: -0.2, arms: [2.0, 6.0, 22.0, 0.0, 10.0], fidget: 0.9, folds: 0.25, ..UPRIGHT },
        idles: &[(Act::None, 2.6, 3.4), (Act::SeeHand, 1.2, 4.4), (Act::WristRound, 0.9, 2.4), (Act::Think, 1.0, 4.0), (Act::WipeBrow, 0.8, 1.7)], blink: [1.4, 1.0, 0.5], dark: Dark { late: [0.0, 0.1, 0.5, 0.1, 0.3], slow: 0.9, back: [-2.0, -8.0, -12.0], head: [2.0, -16.0, -20.0] }, ..AS
    },
    Habit {
        id: "lavinia", pace: [1.35, 1.1, 0.8], size: [0.85, 0.9], does: &[(Wrench, 0.4), (Slack, 2.2), (Arch, 1.6), (Shudder, 0.6)], fear: Fear::GoesOn, own: lavinia,
        hangs: Hangs { back: [-1.0, 0.0, 5.0], head: [-9.0, 6.0, 10.0], up: [-3.0, 1.0], fist: [-0.2, 0.2], wrist: [[14.0, 0.0, 20.0], [-10.0, 0.0, 0.0]], ..EASY }, eyes: Eyes { up: 4.0, you: 0.8, secs: [2.0, 7.0], ..SEES },
        walk: [1.4, 0.6, 1.02, 1.0, 0.8], stands: Stands { back: [-1.0, 0.0, 3.0], head: [-8.0, 5.0, 8.0], up: -2.0, open: 2.0, fidget: 0.7, ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.6), (Act::Write, 1.4, 4.2), (Act::Think, 1.2, 5.0), (Act::Sigh, 1.0, 2.8)], blink: [1.6, 1.8, 0.5], dark: Dark { late: [0.3, 0.4, 0.5, 0.3, 0.6], slow: 1.5, back: [-14.0, 0.0, 4.0], head: [-44.0, 8.0, 10.0] }, ..AS
    },
    Habit {
        id: "millicent", pace: [0.65, 0.55, 1.4], size: [0.7, 0.7], does: &[(Curl, 2.6), (Shudder, 2.0), (Wrench, 0.4), (Hush, 2.6), (Kick, 0.3)], fear: Fear::Shakes, own: millicent,
        hangs: Hangs { back: [9.0, 0.0, 0.0], head: [15.0, 0.0, 0.0], up: [9.0; 2], ahead: 8.0, fist: [0.3; 2], knees: 4.0, ..EASY }, eyes: Eyes { down: 3.4, you: 1.6, up: 0.3, secs: [0.3, 1.2], ..SEES },
        walk: [0.4, 1.1, 0.72, 0.2, 0.6], stands: Stands { back: [9.0, 0.0, 0.0], head: [12.0, 0.0, 0.0], up: 7.0, open: -12.0, fidget: 1.4, ..UPRIGHT },
        idles: &[(Act::None, 2.4, 2.8), (Act::Wring, 2.0, 3.4), (Act::Curtsy, 1.0, 2.5), (Act::Coy, 0.6, 3.0), (Act::LookAround, 0.9, 3.6)], blink: [0.55, 0.8, 1.5], dark: Dark { late: [-0.1, -0.2, 0.0, 0.0, -0.2], slow: 0.9, back: [10.0, -4.0, -5.0], head: [12.0, -9.0, -12.0] }, ..AS
    },
    Habit {
        id: "ottilie", pace: [0.9, 0.8, 1.0], does: &[(Twist, 1.8), (Slack, 1.8), (Shudder, 0.3), (Hush, 0.3)], fear: Fear::GoesOn, winds: 40.0, own: ottilie,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [0.0, 0.0, -4.0], up: [1.0; 2], fist: [-0.3; 2], wrist: [[34.0, 0.0, 20.0]; 2], ..EASY }, eyes: Eyes { you: 2.4, secs: [0.9, 2.6], ..SEES },
        walk: [0.6, 1.6, 0.84, 0.9, 0.9], stands: Stands { back: [-2.0, 0.0, 0.0], head: [-3.0, 0.0, -6.0], arms: [16.0, 0.0, 10.0, 40.0, -12.0], fidget: 0.4, folds: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.4), (Act::Curtsy, 1.0, 2.5), (Act::Twirl, 0.6, 1.5), (Act::Wave, 0.7, 2.4), (Act::Dust, 0.6, 4.0)], blink: [1.0, 1.0, 1.0], dark: Dark { late: [6.0, 1.2, 1.2, 1.2, 1.0], slow: 0.35, back: [-40.0, 6.0, 0.0], head: [-34.0, 10.0, -2.0] }, ..AS
    },
    Habit {
        id: "prudence", pace: [1.4, 1.5, 0.7], size: [0.7, 0.5], does: &[(Shudder, 0.1), (Run, 0.0), (Kick, 0.1), (Wrench, 0.5), (Reach, 1.8), (Brace, 1.4)], still: 0.5, fear: Fear::Calm, own: prudence,
        hangs: Hangs { back: [-4.0, 0.0, 0.0], head: [-3.0, 0.0, 0.0], up: [-3.0; 2], fist: [0.1; 2], ..EASY }, eyes: Eyes { next: 3.0, you: 1.0, up: 0.4, secs: [1.8, 5.0], ..SEES },
        walk: [0.4, 0.3, 1.06, 0.4, 0.9], stands: Stands { back: [-4.0, 0.0, 0.0], head: [-5.0, 0.0, -4.0], up: -2.0, open: 3.0, toes: -0.3, fidget: 0.05, ..UPRIGHT },
        idles: &[(Act::None, 6.0, 8.0), (Act::Curtsy, 0.5, 2.5), (Act::Dust, 0.8, 6.0)], blink: [1.7, 0.9, 0.5], frame: [2.6, 0.4], dark: Dark { late: [0.9, 0.7, 0.6, 0.6, 0.5], slow: 1.0, back: [-30.0, -4.0, -5.0], head: [-34.0, -9.0, -12.0] }, ..AS
    },
    Habit {
        id: "susannah", pace: [1.0, 0.7, 1.0], size: [1.2, 1.1], does: &[(Shudder, 0.3), (Curl, 0.2), (Twist, 2.4), (Hush, 0.1), (Reach, 1.4)], fear: Fear::GoesOn, own: susannah,
        hangs: Hangs { back: [-2.0, 0.0, 3.0], head: [-6.0, 0.0, -5.0], up: [0.0; 2], fist: [0.0; 2], ..EASY }, eyes: Eyes { next: 2.4, you: 1.6, up: 1.4, secs: [0.8, 3.0], ..SEES },
        walk: [2.4, 2.0, 1.16, 2.2, 1.6], stands: Stands { back: [-2.0, 0.0, 0.0], head: [-6.0, 0.0, -3.0], open: 4.0, arms: [4.0, 2.0, 18.0, 0.0, 0.0], fidget: 1.0, folds: 0.2, shift: 2.0, ..UPRIGHT },
        idles: &[(Act::None, 2.4, 3.0), (Act::Groove, 1.6, 5.0), (Act::Dust, 1.0, 5.0), (Act::HandOnHip, 0.9, 5.0)], blink: [1.3, 1.2, 0.5], dark: Dark { late: [0.1, 0.1, 0.1, 0.0, 0.2], slow: 1.1, back: [-4.0, 6.0, 8.0], head: [-4.0, 6.0, 10.0] }, ..AS
    },
    Habit {
        id: "theodora", pace: [0.9, 1.0, 1.0], size: [0.7, 0.6], does: &[(Behind, 1.8), (Shudder, 0.2), (Curl, 0.2), (Hark, 1.6), (Run, 0.2)], still: 0.4, fear: Fear::GoesOn, sees_it_coming: true, own: theodora,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [-2.0, 0.0, -5.0], up: [-2.0; 2], fist: [0.0; 2], ..EASY }, eyes: Eyes { work: 1.8, up: 1.4, you: 1.4, secs: [0.7, 1.6], ..SEES },
        walk: [0.5, 0.5, 1.20, 0.5, 0.8], stands: Stands { back: [-3.0, 0.0, 0.0], head: [-5.0, 0.0, -8.0], open: 2.0, toes: -0.3, fidget: 0.1, ..UPRIGHT },
        idles: &[(Act::None, 4.6, 5.0), (Act::Scan, 2.2, 4.6), (Act::Think, 1.0, 5.0), (Act::CheckNails, 0.6, 3.0)], blink: [1.6, 0.7, 0.5], dark: Dark { late: [0.4, 0.4, 0.3, 0.4, 0.6], slow: 1.0, back: [-12.0, -10.0, -5.0], head: [-10.0, -28.0, -16.0] }, ..AS
    },
    Habit {
        id: "verity", pace: [0.9, 1.1, 0.9], size: [0.95, 0.9], does: &[(Behind, 0.2), (Hark, 0.4), (Curl, 0.2), (Shudder, 0.4), (Wrench, 1.6)], still: 0.2, fear: Fear::Fights, own: verity,
        hangs: Hangs { back: [0.0, 0.0, 0.0], head: [0.0, 0.0, -4.0], up: [0.0; 2], fist: [0.2; 2], ..EASY }, eyes: Eyes { you: 8.0, next: 0.6, up: 0.2, down: 0.1, hands: 0.1, secs: [2.8, 9.0], ..SEES },
        walk: [0.6, 1.0, 1.34, 1.6, 1.4], stands: Stands { back: [-2.0, 0.0, 0.0], head: [-4.0, 0.0, -4.0], open: 5.0, toes: -0.3, arms: [0.0, -2.0, -6.0, -6.0, 2.0], fidget: 0.2, folds: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::CrossArms, 1.4, 6.0), (Act::ShakeHead, 0.6, 1.2), (Act::Nod, 0.6, 1.1)], blink: [2.6, 0.8, 0.5], dark: Dark { late: [0.2, 0.2, 0.2, 0.3, 1.6], slow: 1.2, back: [-18.0, -4.0, -5.0], head: [-34.0, -9.0, -16.0] }, ..AS
    },
    Habit {
        id: "wilhelmina", pace: [1.3, 1.1, 0.8], size: [1.25, 1.1], does: &[(Arch, 2.6), (Twist, 1.8), (Slack, 1.6), (Curl, 0.3), (Shudder, 0.4), (Hush, 0.2)], fear: Fear::Pleads, own: wilhelmina,
        hangs: Hangs { back: [-5.0, 6.0, 5.0], head: [-8.0, -9.0, -8.0], up: [-4.0, 2.0], ahead: -4.0, fist: [-0.2; 2], wrist: [[18.0, 0.0, 26.0]; 2], feet: 8.0, ..EASY }, eyes: Eyes { you: 3.0, up: 1.6, secs: [1.2, 4.4], ..SEES },
        walk: [1.8, 0.9, 1.36, 1.5, 0.8], stands: Stands { back: [-5.0, 5.0, 3.0], head: [-10.0, -6.0, -8.0], up: -2.0, open: 8.0, arms: [6.0, 4.0, 20.0, 14.0, -8.0], fidget: 0.4, folds: 0.3, shift: 2.2, ..UPRIGHT },
        idles: &[(Act::None, 3.6, 4.4), (Act::HandOnHip, 1.4, 5.0), (Act::Preen, 1.0, 4.0), (Act::Curtsy, 0.8, 2.5), (Act::Explain, 0.7, 4.0)], blink: [1.5, 1.5, 0.5], dark: Dark { late: [0.4, 0.4, 0.8, 0.2, 0.3], slow: 1.5, back: [-12.0, 10.0, 8.0], head: [-22.0, 14.0, 14.0] }, ..AS
    },
];

/// The names, along the rail, one after another; at one of them she sticks, and it will not come; and she begins again with the first.
fn clementine(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let n = o.many(3, 4);
    let at = |i: usize| Look::To(s * (-46.0 + 26.0 * i as f32), -3.0);
    o.shrugs(4.0, 0.2).fists(0.45, 0.2);
    for i in 0..n {
        let h = if i % 2 == 0 { L } else { R };
        o.looks(at(i)).face([2.0, s * (-9.0 + 5.0 * i as f32) * k, s * 4.0 * k], 0.16).lips(0.55, 0.3).fist(h, 0.1, 0.1).puts(h, A::Heart, [1.4, 0.6, 2.0], P::Me, 0.2, 0.2).nod(9.0 * k, 0.3).fist(h, 0.6, 0.15).wait(0.12);
    }
    // (and that one was)
    o.looks(at(n)).lips(0.3, 0.2).face([-3.0, s * 6.0 * k, -s * 10.0 * k], 0.2).brows(0.9, 0.12).lids(1.2, 0.08).back([-4.0, 0.0, 0.0], 0.2).shrugs(10.0, 0.2).wait(0.55).looks(Look::To(0.0, 30.0)).opens(0.25, 0.3, 0.1).wait(0.45);
    o.lids(0.0, 0.1).opens(0.0, 0.3, 0.1).shake(9.0 * k, 4, 0.10);
    for i in [L, R] { o.puts(i, A::Mouth, [1.0, -1.8, 1.6], P::Me, 0.6, 0.25).fist(i, 0.8, 0.15); }
    o.wait(0.3).lids(1.0, 0.1).brows(0.0, 0.2).back([2.0, 0.0, 0.0], 0.2).shrugs(4.0, 0.2);
    for i in 0..n { o.looks(at(i)).lips(0.5, 0.14).nod(7.0 * k, 0.22); }
    o.wait(0.2).eases(0.4);
}
/// Talks: to you, to the one before her, to a hook, to a lamp; and there is a new hand to every sentence.
fn marigold(o: &mut Own) {
    let (k, plea) = (if o.head() { 0.5 } else { 1.0 }, if o.fear > 0.3 { 0.8 } else { 0.4 });
    let to = [Look::You, Look::Before, Look::To(26.0, 38.0), Look::After, Look::To(-50.0, 6.0), Look::To(10.0, -46.0)];
    let mut n = o.dice.below(6);
    for _ in 0..o.many(4, 6) {
        n = (n + 1 + o.dice.below(4)) % 6;
        let i = if o.chance(0.5) { L } else { R };
        let s = Own::sign(i);
        let (a, b, c, d) = (o.dice.range(-9.0, 7.0), o.dice.range(-10.0, 10.0), o.dice.range(-11.0, 11.0), o.dice.range(0.35, 0.75));
        o.looks(to[n]).face([a * k, b * k, c * k], 0.18).back([2.0, s * 9.0, s * 4.0], 0.25).lips(0.75, d).fist(i, 0.0, 0.12).wrist(i, [22.0, 0.0, 58.0], 0.18).shoulder(i, 8.0, 7.0, 0.18).puts(i, A::Sh, [0.34, -0.26, 0.60], P::Up, 0.05, 0.22);
        o.wait(d * 0.55).wrist(i, [-10.0, 0.0, -10.0], 0.16).fist(i, 0.4, 0.14).puts(i, A::Sh, [0.18, -0.46, 0.48], P::In, 0.35, 0.2).shoulder(i, 0.0, 0.0, 0.25).brows(plea, 0.1).nods(a * k + 7.0, 0.14).wait(d * 0.5).brows(0.0, 0.2);
    }
    o.eases(0.35);
}
/// One brow goes up, there is one nod: as was to be expected.
fn rosemary(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.55 } else { 1.0 };
    o.looks(Look::Work).face([-3.0, s * 9.0 * k, -s * 8.0 * k], 0.7).back([-2.0, s * 7.0, 0.0], 0.8).wait(1.0).brow(R, 1.0, 0.22).brow(L, -0.25, 0.22).lids(0.72, 0.3).smiles(-0.15, 0.3).wait(1.0);
    o.nod(11.0 * k, 0.9).wait(0.25);
    // (and there is something to be seen to: a dead leaf)
    let h = o.hand();
    o.looks(Look::Hand(h)).face([7.0 * k, 0.0, 0.0], 0.5).puts(h, A::Front, [2.4, 1.6, 1.8], P::Down, 0.5, 0.5).fingers(h, 0.5, 0.3).thumb(h, 1.0, 0.3).wait(0.5).wrist(h, [0.0, 0.0, 50.0], 0.22).beat(0.3).fist(h, 0.0, 0.25).wrist(h, [-10.0, 0.0, 0.0], 0.3).wait(0.4);
    o.brows(0.0, 0.5).lids(1.0, 0.4).smiles(0.05, 0.4).eases(0.8);
}
/// Runs a finger along whatever there is, looks at the finger; and then at you.
fn beatrix(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::To(s * 40.0, 16.0)).face([-7.0 * k, s * 12.0 * k, 0.0], 0.35).back([-5.0, s * 9.0, 0.0], 0.45).fingers(h, 0.05, 0.2).thumb(h, 0.7, 0.2).wrist(h, [26.0, -22.0, 0.0], 0.35).puts(h, A::Sh, [0.02, 0.10, 0.80], P::Down, 0.05, 0.4).wait(0.4);
    // (all along)
    o.wrist(h, [30.0, 26.0, 10.0], 1.0).shoulder(h, 7.0, 8.0, 0.9).turns(s * 24.0 * k, 0.9).puts(h, A::Sh, [0.66, 0.10, 0.56], P::Down, 0.05, 1.0).wait(1.0);
    o.looks(Look::Hand(h)).puts(h, A::Eyes, [0.4, -2.6, 5.0], P::Me, 0.35, 0.4).wrist(h, [-8.0, 0.0, -48.0], 0.35).fingers(h, 0.3, 0.2).face([6.0 * k, s * 9.0 * k, 0.0], 0.3).lids(0.62, 0.15).wait(0.55);
    for _ in 0..3 { o.thumb(h, 0.3, 0.10).beat(0.13).thumb(h, 0.8, 0.10).beat(0.13); }
    // (well?)
    o.looks(Look::You).face([-7.0 * k, 0.0, -s * 5.0 * k], 0.22).lids(0.85, 0.1).brow(R, 0.9, 0.12).brow(L, -0.4, 0.12).smiles(-0.4, 0.2).back([-8.0, 0.0, 0.0], 0.3).wait(1.6);
    o.brows(0.0, 0.3).smiles(0.05, 0.3).lids(1.0, 0.2).eases(0.5);
}
/// Watches what comes of it: her head to one side, and she does not blink; and then to the other.
fn tabitha(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.55 } else { 1.0 };
    o.looks(Look::Work).lids(1.08, 0.1).breath(0.2, 0.2).face([1.0, 0.0, s * 22.0 * k], 0.28).back([0.0, 0.0, 0.0], 0.3).wait(1.7);
    o.face([3.0, 0.0, -s * 8.0 * k], 0.12).beat(0.25).tilts(-s * 24.0 * k, 0.2).wait(1.3);
    // (what if one pushes it over the edge)
    let h = o.hand();
    o.looks(Look::Hand(h)).puts(h, A::Sh, [0.12, -0.34, 0.76], P::Down, 0.3, 0.45).fingers(h, 0.12, 0.3).wrist(h, [-26.0, 0.0, 0.0], 0.4).wait(0.45);
    for n in 1..4 { o.wrist(h, [-26.0 + 14.0 * n as f32, 0.0, 0.0], 0.08).beat(0.34); }
    o.looks(Look::Feet).nods(15.0 * k, 0.2).wait(0.8).looks(Look::You).face([0.0, 0.0, s * 9.0 * k], 0.3).wait(1.1).lids(1.0, 0.3).breath(1.0, 0.3).eases(0.5);
}
/// Lays a place, on the left and on the right, puts it straight; and looks at the empty chair.
fn winifred(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.back([9.0, 0.0, 0.0], 0.5);
    for i in [L, R] {
        let s = Own::sign(i);
        o.looks(Look::To(s * 16.0, -42.0)).face([14.0 * k, s * 7.0 * k, 0.0], 0.4).back([9.0, 0.0, s * 5.0], 0.4).fingers(i, 0.55, 0.2).thumb(i, 0.9, 0.2).puts(i, A::Front, [3.6, 0.6, 1.0], P::Down, 0.6, 0.45).wrist(i, [-6.0, 0.0, 0.0], 0.3).wait(0.42);
        o.puts(i, A::Front, [3.6, -2.0, 1.6], P::Down, 0.3, 0.3).wrist(i, [-26.0, 0.0, 0.0], 0.28).shoulder(i, -4.0, 6.0, 0.3).wait(0.35).fist(i, 0.0, 0.18).wait(0.12).shoulder(i, 0.0, 0.0, 0.3);
    }
    // (a little to the left)
    o.looks(Look::To(0.0, -44.0)).face([15.0 * k, 0.0, s * 6.0 * k], 0.3);
    for i in [L, R] { o.puts(i, A::Front, [3.2, -1.8, 1.4], P::In, 0.1, 0.3).wrist(i, [-20.0, 12.0, 0.0], 0.3); }
    o.wait(0.35).back([9.0, s * 4.0, 0.0], 0.2).wait(0.3).back([9.0, 0.0, 0.0], 0.25).wait(0.3);
    // (he is late)
    o.looks(Look::To(s * 34.0, -7.0)).face([-1.0, s * 9.0 * k, s * 9.0 * k], 0.6).back([4.0, s * 6.0, 0.0], 0.6).puts(L, A::Belly, [0.2, 0.8, 1.2], P::Me, 0.25, 0.7).puts(R, A::Belly, [-0.8, 1.6, 2.2], P::In, 0.3, 0.7).lids(0.75, 0.6).smiles(0.4, 0.6).wait(1.5).smiles(-0.1, 0.8).nods(14.0 * k, 0.8).wait(0.8).lids(1.0, 0.4).eases(0.7);
}
/// Her feet are pointed, she grows long, and sinks, as one does it on a stage. If somebody looks she falls out of it.
fn odette(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let (h, g) = if s > 0.0 { (R, L) } else { (L, R) };
    let seen = o.about.you.is_some() && o.chance(0.6);
    o.looks(Look::To(s * 24.0, 30.0)).lids(0.72, 0.6).breath(1.6, 0.6).toes(L, 34.0, 0.9).toes(R, 34.0, 0.9).legs([-3.0, -5.0, 0.0, -12.0], 0.9).tiptoe(1.1, 0.9).back([-10.0, s * 5.0, s * 9.0], 1.3).face([-15.0 * k, s * 14.0 * k, -s * 10.0 * k], 1.2).shrugs(-9.0, 1.0).fists(0.05, 0.6).wrist(h, [32.0, 10.0, 30.0], 1.1).wrist(g, [-30.0, 10.0, 0.0], 1.1);
    o.puts(h, A::Sh, [0.52, 0.66, 0.20], P::In, 0.05, 1.5).puts(g, A::Sh, [0.70, -0.16, 0.34], P::Down, 0.05, 1.4).throws(0.0, s * 0.9, 1.0).beat(1.55);
    if seen {
        o.looks(Look::You).lids(1.2, 0.06).back([8.0, 0.0, 0.0], 0.14).face([10.0 * k, 0.0, 0.0], 0.12).shrugs(9.0, 0.12).fists(0.6, 0.1).toes(L, 0.0, 0.15).toes(R, 0.0, 0.15).tiptoe(0.0, 0.12).throws(0.0, 0.0, 0.1).legs([0.0; 4], 0.2).wrists([0.0; 3], 0.15);
        for i in [L, R] { o.puts(i, A::Heart, [0.8, -1.0, 1.0], P::Me, 0.5, 0.2); }
        o.wait(0.7).looks(Look::Feet).nods(20.0 * k, 0.5).lids(0.8, 0.3).wait(1.1).lids(1.0, 0.3).eases(0.6);
        return;
    }
    o.throws(0.0, -s * 0.9, 1.0).back([-6.0, -s * 6.0, -s * 10.0], 1.4).face([-6.0 * k, -s * 16.0 * k, s * 9.0 * k], 1.3).looks(Look::To(-s * 40.0, 8.0)).wrist(g, [32.0, 10.0, 30.0], 1.2).wrist(h, [-30.0, 10.0, 0.0], 1.2).puts(g, A::Sh, [0.52, 0.60, 0.24], P::In, 0.05, 1.4).puts(h, A::Sh, [0.66, -0.20, 0.36], P::Down, 0.05, 1.4).beat(1.6);
    // (and down)
    o.throws(0.0, 0.0, 0.5).back([19.0, 0.0, -s * 3.0], 1.2).face([24.0 * k, 0.0, 0.0], 1.2).lids(0.0, 0.9).sinks(2.6, 0.0, 1.2).tiptoe(0.0, 0.9).shrugs(-4.0, 0.8).wrists([-28.0, 0.0, 0.0], 1.0);
    for i in [L, R] { o.puts(i, A::Knee, [1.2, 4.6, 1.6], P::Me, 0.1, 1.2); }
    o.wait(1.7).lids(1.0, 0.5).breath(1.0, 0.5).eases(1.1);
}
/// Leans over, and reads what stands there, lips moving. When she is asked she comes up all at once.
fn philippa(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let asked = o.about.you.is_some() && o.chance(0.7);
    o.back([14.0, s * 7.0, s * 12.0], 0.5).shoulder(if s > 0.0 { L } else { R }, 9.0, 8.0, 0.4).lids(0.72, 0.2).throws(0.8, s * 1.0, 0.5);
    for i in [L, R] { o.puts(i, A::Heart, [1.4, -0.6, 1.4], P::Me, 0.5, 0.5); }
    for n in 0..o.many(2, 3) {
        for j in 0..3 { let x = s * (10.0 + 16.0 * n as f32) + (-9.0 + 9.0 * j as f32); o.looks(Look::To(x, -14.0 - 4.0 * n as f32)).face([10.0 * k, x * 0.25 * k, -s * 6.0 * k], 0.14).lips(0.32, 0.24).wait(0.24); }
        o.wait(0.1);
    }
    if asked {
        o.looks(Look::You).throws(0.0, 0.0, 0.12).back([-7.0, 0.0, 0.0], 0.18).face([-8.0 * k, 0.0, s * 9.0 * k], 0.15).lids(1.22, 0.06).brows(0.9, 0.08).smiles(0.8, 0.12).shoulder(L, 4.0, 0.0, 0.15).shoulder(R, 4.0, 0.0, 0.15).lamp(1.2, 0.08).fists(0.0, 0.12).lips(0.7, 0.9);
        for i in [L, R] { o.puts(i, A::Front, [2.4, 1.6, 1.4], P::Up, 0.05, 0.25); }
        o.wait(0.9).nod(8.0 * k, 0.28).nod(7.0 * k, 0.28).wait(0.3).lamp(1.0, 0.3).brows(0.0, 0.3).smiles(0.2, 0.4);
    } else { o.throws(0.0, 0.0, 0.4).nod(7.0 * k, 0.4).looks(Look::To(-s * 30.0, -6.0)).wait(0.6); }
    o.lids(1.0, 0.2).eases(0.5);
}
/// Hums, with her eyes shut. She opens them a second and a half before it happens; and looks at whom.
fn cordelia(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    if o.about.soon.is_some() {
        // (there)
        o.lids(1.25, 0.10).breath(0.0, 0.1).looks(Look::Work).face([-3.0, 0.0, 0.0], 0.3).back([-3.0, 0.0, 0.0], 0.3).fists(0.5, 0.3).opens(0.0, 0.3, 0.1).beat(3.0).lids(0.0, 0.7).breath(1.4, 0.4).nods(10.0 * k, 0.8).wait(0.9).lids(1.0, 0.2).breath(1.0, 0.4).eases(0.7);
        return;
    }
    o.lids(0.0, 0.35).opens(0.10, 0.15, 0.3).smiles(0.25, 0.5).looks(Look::To(0.0, -4.0));
    for i in [L, R] { o.puts(i, A::Heart, [if i == L { 0.2 } else { -0.6 }, 0.4, 0.6], P::Me, 0.2, 0.9); }
    for n in 0..o.many(4, 6) {
        let s = if n % 2 == 0 { s } else { -s };
        o.back([1.0, 0.0, s * 7.0], 1.05).face([4.0 * k, 0.0, s * 11.0 * k], 1.0).throws(0.0, s * 0.8, 0.6).beat(1.1);
    }
    o.throws(0.0, 0.0, 0.3).opens(0.0, 0.3, 0.3);
    if o.chance(0.35) { o.breath(0.0, 0.2).face([-2.0, s * 10.0 * k, 0.0], 0.3).wait(0.5).lids(1.2, 0.08).looks(Look::Work).wait(1.2).lids(0.0, 0.4).breath(1.0, 0.4).wait(0.4); }
    o.lids(1.0, 0.25).smiles(0.05, 0.4).eases(0.8);
}
/// Blows the hair out of her face, shakes herself as a horse does, and tries the cuffs, once, as one tries a halter.
fn dorothea(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::To(s * 8.0, 40.0)).face([-7.0 * k, 0.0, s * 7.0 * k], 0.25).breath(2.4, 0.1).opens(0.3, 0.05, 0.12).wait(0.25).nods(-17.0 * k, 0.10).opens(0.42, 0.0, 0.06).beat(0.35).opens(0.0, 0.3, 0.1).nods(-4.0 * k, 0.25).wait(0.3);
    // (from the ears to the heels)
    o.lids(0.0, 0.08).shrugs(6.0, 0.15);
    for n in 0..7 { let a = if n % 2 == 0 { s } else { -s } * (1.0 - 0.09 * n as f32); o.face([4.0, a * 24.0 * k, a * 9.0 * k], 0.10).back([2.0, -a * 14.0, 0.0], 0.11).hips([0.0, a * 9.0, 0.0], 0.12).throws(0.0, a * 2.4, 0.08).beat(0.115); }
    o.face([0.0; 3], 0.2).back([0.0; 3], 0.2).hips([0.0; 3], 0.2).throws(0.0, 0.0, 0.15).lids(1.0, 0.1).shrugs(0.0, 0.2).breath(1.0, 0.4).wait(0.35);
    if o.has[0] || o.has[1] {
        o.fists(0.95, 0.12).looks(Look::Hand(if s > 0.0 { R } else { L })).wait(0.2).pulls(L, 0.9, 0.12).pulls(R, 0.9, 0.12).back([-13.0, 0.0, 0.0], 0.16).throws(-3.2, 0.0, 0.12);
        for i in [L, R] { o.puts(i, A::Hip, [0.0; 3], P::In, 0.6, 0.3); }
        o.wait(0.4).pulls(L, 0.0, 0.2).pulls(R, 0.0, 0.2).throws(0.0, 0.0, 0.2).back([2.0, 0.0, 0.0], 0.3).fists(0.3, 0.3).looks(Look::You).tilts(s * 9.0 * k, 0.3).smiles(-0.2, 0.2).wait(0.6);
    }
    o.smiles(0.1, 0.3).eases(0.5);
}
/// She has something in that hand, and it has no place; and until somebody says where, she holds it. She looks whether it is still there. It is not opened.
fn henrietta(o: &mut Own) {
    let h = if o.has[R] { R } else { L };
    let s = Own::sign(h);
    let k = if o.head() { 0.45 } else { 1.0 };
    o.fist(h, 1.0, 0.2).puts(h, A::Heart, [0.6, 0.6, 1.4], P::Me, 1.0, 0.45).puts(1 - h, A::Heart, [-0.6, 1.2, 2.6], P::Me, 0.15, 0.6).looks(Look::Hand(h)).face([9.0 * k, s * 6.0 * k, 0.0], 0.3).wrist(h, [-14.0, 0.0, -44.0], 0.4).wait(0.8);
    // (not here; not there; not on that)
    for a in [-s * 48.0, s * 30.0, -s * 8.0] { o.looks(Look::To(a, if a.abs() < 20.0 { 26.0 } else { -4.0 })).face([-2.0, a * 0.24 * k, 0.0], 0.22).back([-3.0, a * 0.2, 0.0], 0.3).wait(0.4).shake(5.0 * k, 2, 0.1).wait(0.14); }
    o.looks(Look::You).face([-3.0, 0.0, -s * 6.0 * k], 0.25).back([3.0, -s * 7.0, 0.0], 0.35).shoulder(h, 4.0, 10.0, 0.35).brows(0.7, 0.15).puts(h, A::Sh, [0.02, -0.36, 0.70], P::Up, 1.0, 0.4).wrist(h, [10.0, 0.0, 40.0], 0.35).wait(1.0);
    // (nowhere, then)
    o.brows(-0.2, 0.2).puts(h, A::Heart, [0.6, 0.6, 1.0], P::Me, 1.0, 0.35).wrist(h, [-20.0, 0.0, -40.0], 0.3).shoulder(h, 7.0, 4.0, 0.3).back([2.0, 0.0, 0.0], 0.3).looks(Look::Hand(h)).nods(8.0 * k, 0.3).wait(0.7).brows(0.0, 0.3).eases(0.5);
}
/// Presses against her left cuff, turns the wrist in it, listens; a little further on, and the same again. She is the likeliest of all to get it open.
fn josephine(o: &mut Own) {
    let (h, g) = if o.has[L] { (L, R) } else { (R, L) };
    let s = Own::sign(h);
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::Hand(h)).face([2.0, s * 14.0 * k, s * 9.0 * k], 0.3).back([2.0, s * 9.0, s * 5.0], 0.4).lids(0.82, 0.2).shoulder(h, 7.0, 0.0, 0.3);
    if o.free[g] { o.puts(h, A::Front, [1.4, 1.0, 0.8], P::Me, 0.4, 0.4).puts(g, A::Front, [-0.4, 1.6, 1.4], P::Me, 0.7, 0.4); }
    for n in 0..o.many(3, 4) {
        let a = -40.0 + 30.0 * n as f32;
        o.fist(h, 0.15, 0.12).wrist(h, [0.0, 0.0, a], 0.35).wait(0.4).fist(h, 0.8, 0.12).pulls(h, 0.45, 0.12).wrist(h, [18.0, 0.0, a + 8.0], 0.14).beat(0.28).pulls(h, 0.0, 0.12).wrist(h, [-4.0, 0.0, a], 0.14);
        // (did it say anything?)
        o.looks(Look::To(s * 24.0, 26.0)).tilts(s * 23.0 * k, 0.18).breath(0.0, 0.1).wait(0.42).breath(1.0, 0.2).looks(Look::Hand(h)).tilts(s * 9.0 * k, 0.18);
        if o.free[g] { o.wrist(g, [0.0, 0.0, 40.0], 0.14).beat(0.16).wrist(g, [0.0; 3], 0.12); }
    }
    o.brow(R, 0.7, 0.1).smiles(0.5, 0.2).nod(6.0 * k, 0.3).wait(0.4).brow(R, 0.0, 0.3).smiles(0.05, 0.3).lids(1.0, 0.2).eases(0.4);
}
/// Writes in the air, with a wrist, her eyes on the highest lamp there is. That is not it: she strikes it out. And again.
fn lavinia(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.45 } else { 1.0 };
    let line = |o: &mut Own, n: usize| {
        for j in 0..n {
            let x = 5.4 - 6.0 * j as f32 / n as f32;
            let up = if j % 2 == 0 { 1.0 } else { -1.0 };
            o.wrist(h, [-8.0 + 17.0 * up, 24.0 - 48.0 * j as f32 / n as f32, 0.0], 0.13).puts(h, A::Front, [x, 2.6 + 0.7 * up, 2.0], P::Down, 0.75, 0.13).beat(0.135);
        }
    };
    o.looks(Look::To(s * 16.0, 42.0)).face([-13.0 * k, s * 6.0 * k, -s * 8.0 * k], 0.7).back([-4.0, 0.0, -s * 5.0], 0.8).fingers(h, 0.55, 0.3).thumb(h, 0.95, 0.3).lids(0.8, 0.4).wait(0.7).looks(Look::Hand(h)).nods(-2.0, 0.4);
    line(o, 9);
    o.wait(0.4).lips(0.3, 0.5).tilts(s * 9.0 * k, 0.4).wait(0.5);
    // (no)
    o.brows(-0.4, 0.15).wrist(h, [-8.0, 34.0, 0.0], 0.2).puts(h, A::Front, [5.8, 2.6, 2.0], P::Down, 0.75, 0.2).beat(0.24).wrist(h, [-8.0, -34.0, 0.0], 0.14).puts(h, A::Front, [-0.8, 2.4, 2.0], P::Down, 0.75, 0.15).turns(-s * 8.0 * k, 0.14).beat(0.3).brows(0.4, 0.3);
    o.looks(Look::To(s * 10.0, 46.0)).face([-16.0 * k, 0.0, s * 6.0 * k], 0.5).breath(1.7, 0.5).wait(1.0).looks(Look::Hand(h)).nods(-2.0, 0.4).breath(1.0, 0.4);
    line(o, 7);
    o.lids(0.4, 0.5).smiles(0.4, 0.6).fist(h, 0.1, 0.6).puts(h, A::Heart, [0.0, 0.4, 0.8], P::Me, 0.2, 0.7).wait(1.1).lids(1.0, 0.4).smiles(0.05, 0.4).brows(0.0, 0.4).eases(0.8);
}
/// Begs pardon: of the hook, of the gate, of the machine; a quick small bow to each, and each of them smaller.
fn millicent(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let to = [Look::To(s * 16.0, 38.0), Look::Before, Look::Work, Look::You, Look::To(-s * 34.0, -10.0)];
    for i in [L, R] { o.puts(i, A::Heart, [if i == L { 0.4 } else { -0.2 }, -0.6 + i as f32, 0.8], P::Me, 0.55, 0.3); }
    o.fists(0.6, 0.2).shrugs(9.0, 0.2);
    for (n, at) in to.into_iter().enumerate().take(4 + (s > 0.0) as usize) {
        let g = 1.0 - 0.17 * n as f32;
        o.looks(at).face([-3.0, 0.0, 0.0], 0.10).lids(1.2, 0.05).brows(0.9, 0.06).beat(0.2).lips(0.4, 0.2).looks(Look::Feet).lids(0.3, 0.1).back([15.0 * g, 0.0, 0.0], 0.15).hips([4.0 * g, 0.0, 0.0], 0.15).face([20.0 * g * k, 0.0, 0.0], 0.14).sinks(1.2 * g, 0.0, 0.14).throws(1.2 * g, 0.0, 0.1).beat(0.2).back([5.0 * g, 0.0, 0.0], 0.18).hips([0.0; 3], 0.18).face([6.0 * k, 0.0, 0.0], 0.18).sinks(0.0, 0.0, 0.16).throws(0.0, 0.0, 0.1).wait(0.16);
    }
    // (and of whoever that was)
    o.looks(Look::To(-s * 60.0, 4.0)).lids(1.25, 0.05).breath(0.0, 0.05).face([0.0, -s * 9.0 * k, 0.0], 0.1).shrugs(13.0, 0.1).wait(0.7).breath(1.6, 0.2).lids(1.0, 0.2).brows(0.0, 0.3).shrugs(4.0, 0.4).eases(0.5);
}
/// Goes by clockwork, a quarter at a time: to the left, to the right, a hand up, a nod. She runs down over that; and stops wherever she is, until somebody turns the key.
fn ottilie(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let (h, g) = if s > 0.0 { (R, L) } else { (L, R) };
    let n = o.many(7, 9);
    let mut long = 0.30;
    o.smiles(0.7, 0.1).lids(1.1, 0.1).fists(0.0, 0.1);
    for i in 0..n {
        let q = if i % 2 == 0 { s } else { -s };
        o.looks(Look::To(q * 26.0, 0.0)).back([-2.0, q * 13.0, 0.0], long * 0.5).face([0.0, q * 9.0 * k, -q * 9.0 * k], long * 0.5).wrist(if q > 0.0 { R } else { L }, [38.0, 0.0, 50.0], long * 0.5).wrist(if q > 0.0 { L } else { R }, [-10.0, 0.0, 0.0], long * 0.5);
        o.puts(h, A::Sh, if i % 2 == 0 { [0.40, 0.34, 0.40] } else { [0.62, 0.24, 0.30] }, P::Out, 0.0, long * 0.6).puts(g, A::Hip, [1.6, 0.4, 0.4], P::Down, 0.0, 0.3);
        o.beat(long).blinks(0.1);
        long *= 1.17;
    }
    // (tick)
    let stop = o.dice.range(1.5, 2.8);
    o.breath(0.0, 0.1).back([5.0, s * 5.0, 0.0], 1.1).face([9.0 * k, s * 3.0 * k, s * 11.0 * k], 1.2).lids(0.7, 1.0).beat(0.9);
    for _ in 0..3 { o.fist(h, 0.22, 0.04).nods(11.0 * k, 0.04).beat(0.09).fist(h, 0.0, 0.05).nods(9.0 * k, 0.05).beat(0.4); }
    o.beat(stop);
    // (there: somebody has)
    o.back([-6.0, 0.0, 0.0], 0.12).face([-6.0 * k, 0.0, 0.0], 0.1).lids(1.2, 0.05).lamp(1.25, 0.05).shrugs(8.0, 0.1).breath(1.0, 0.1).beat(0.35).lamp(1.0, 0.3).lids(1.0, 0.2).nod(8.0 * k, 0.25).smiles(0.1, 0.4).eases(0.35);
}
/// The worse it is the straighter she hangs. She turns to the one beside her and breathes, with her shoulders, so that it can be seen, until they do it together.
fn prudence(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    o.back([-6.0, s * 11.0, 0.0], 0.7).face([-3.0, s * 8.0 * k, 0.0], 0.6).looks(if s > 0.0 { Look::Before } else { Look::After }).round(s * 12.0, 1.2).fists(0.15, 0.5).wait(0.7);
    for n in 0..3 {
        // (in)
        o.shrugs(12.0 - n as f32, 1.0).back([-9.0, s * 11.0, 0.0], 1.0).nods(-7.0 * k, 1.0).breath(2.4, 0.3).fist(h, 0.0, 0.8).wrist(h, [16.0, 0.0, 40.0], 0.9).puts(h, A::Heart, [0.4, 0.6, 1.8], P::Me, 0.05, 0.9).brows(0.35, 0.6).beat(1.15);
        // (and out)
        o.shrugs(-5.0, 1.2).back([-1.0, s * 11.0, 0.0], 1.2).nods(5.0 * k, 1.1).opens(0.22, 0.1, 0.3).wrist(h, [-10.0, 0.0, 0.0], 1.1).puts(h, A::Belly, [0.0, 1.0, 1.8], P::Down, 0.1, 1.1).brows(0.0, 0.8).beat(1.0).opens(0.0, 0.3, 0.3).beat(0.2);
    }
    o.breath(1.0, 0.5).nod(6.0 * k, 0.8).eases(0.9);
}
/// Beats time with the whole of her, and the hands fall on two and on four. One swing of the frame is a bar: those next to her fall in.
fn susannah(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.55 } else { 1.0 };
    // (four beats to a swing)
    let q = 2.33 / 4.0;
    o.lids(0.7, 0.3).smiles(0.5, 0.3).looks(Look::To(s * 18.0, 14.0));
    for bar in 0..2 {
        for n in 0..4 {
            let a = if n < 2 { s } else { -s };
            o.back([-3.0 + if n % 2 == 1 { 7.0 } else { 0.0 }, 0.0, a * 11.0], q * 0.9).hips([0.0, 0.0, -a * 5.0], q * 0.9).tilts(-a * 9.0 * k, q * 0.9).nods(if n % 2 == 1 { 9.0 } else { -7.0 } * k, q * 0.45).throws(0.0, a * 2.0, q * 0.5).shoulder(L, if a < 0.0 { 6.0 } else { -4.0 }, 0.0, q * 0.6).shoulder(R, if a > 0.0 { 6.0 } else { -4.0 }, 0.0, q * 0.6);
            o.opens(if n == 3 { 0.15 } else { 0.45 + 0.1 * (bar + n) as f32 % 0.3 }, if n % 2 == 0 { 0.25 } else { 0.6 }, 0.12).sinks(if n % 2 == 1 { 0.8 } else { 0.0 }, 0.0, q * 0.4);
            if n % 2 == 1 {
                // (here)
                for i in [L, R] { o.fist(i, 0.9, 0.07).wrist(i, [-26.0, 0.0, 0.0], 0.08).puts(i, A::Front, [0.8, 1.2, 0.6], P::In, 0.0, 0.14); }
                o.beat(0.16);
                for i in [L, R] { o.fist(i, 0.1, 0.16).wrist(i, [14.0, 0.0, 10.0], 0.2).puts(i, A::Front, [3.6, 0.6, 0.6], P::In, 0.0, 0.3); }
                o.beat(q - 0.16);
            } else { o.beat(q); }
        }
    }
    o.opens(0.0, 0.3, 0.2).throws(0.0, 0.0, 0.3).looks(Look::After).lids(1.0, 0.2).nod(8.0 * k, 0.4).smiles(0.1, 0.5).eases(0.6);
}
/// Every door in turn, always in the same order, a blink for each. If somebody is just about to speak she has turned to them already.
fn theodora(o: &mut Own) {
    let k = if o.head() { 0.45 } else { 1.0 };
    if o.about.soon.is_some() { o.looks(Look::Work).face([0.0, 0.0, -7.0 * k], 0.2).lids(0.8, 0.1).back([-3.0, 0.0, 0.0], 0.25).beat(1.6).nod(6.0 * k, 0.3).wait(0.8).lids(1.0, 0.2).eases(0.4); return; }
    let h = o.hand();
    for (n, (x, y)) in [(-62.0, 0.0), (-24.0, 4.0), (8.0, -28.0), (30.0, 2.0), (66.0, 0.0), (0.0, 44.0)].into_iter().enumerate() {
        o.looks(Look::To(x, y)).face([-y * 0.12 * k, x * 0.22 * k, 0.0], 0.13).back([-2.0, x * 0.12, 0.0], 0.2).beat(0.30).blinks(0.13);
        // (and a finger for it)
        o.fingers(h, 0.12 + 0.15 * n as f32, 0.08).beat(0.26);
    }
    o.looks(Look::You).face([-2.0, 0.0, -8.0 * k], 0.2).fist(h, 1.0, 0.1).brow(L, 0.6, 0.12).wait(0.3).lips(0.3, 0.3).nod(5.0 * k, 0.3).wait(0.7).brow(L, 0.0, 0.3).fist(h, 0.1, 0.3).eases(0.4);
}
/// Looks you in the eye, and never away. Her mouth says yes; and her head, at once, that it is not so.
fn verity(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.55 } else { 1.0 };
    o.looks(Look::You).lids(1.08, 0.1).face([-4.0 * k, 0.0, 0.0], 0.2).back([-4.0, 0.0, 0.0], 0.25).fists(0.3, 0.2).drops(L, 0.3).drops(R, 0.3).wait(1.0);
    let no = o.chance(0.7);
    o.smiles(0.6, 0.12).opens(0.35, 0.8, 0.1).lips(0.5, 0.5).wait(0.12);
    if no { o.shake(17.0 * k, 5, 0.17); } else { o.nod(12.0 * k, 0.3).nod(11.0 * k, 0.3); }
    // (she has noticed; it is no use)
    o.smiles(-0.3, 0.2).opens(0.0, 0.3, 0.1).brows(-0.4, 0.15).shrugs(6.0, 0.25).fists(0.9, 0.2);
    let h = if s > 0.0 { R } else { L };
    o.puts(h, A::Mouth, [0.2, -0.2, 0.8], P::Me, 0.2, 0.28).wait(0.9).shake(9.0 * k, 3, 0.16).wait(0.3).shrugs(0.0, 0.3).brows(0.0, 0.3).nods(3.0, 0.3).wait(0.8).smiles(0.05, 0.3).lids(1.0, 0.2).fists(0.25, 0.4).eases(0.5);
}
/// Comes down the grand staircase: half a turn, a hand to the gallery; there is a stair too many; she is up again, and holds the golden seam to the light. Where something is broken in her there is only the stumble.
fn wilhelmina(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let (h, g) = if s > 0.0 { (R, L) } else { (L, R) };
    o.looks(Look::To(s * 44.0, 14.0)).back([-9.0, s * 21.0, 0.0], 0.9).hips([0.0, s * 9.0, 0.0], 0.9).face([-12.0 * k, s * 18.0 * k, -s * 9.0 * k], 0.8).round(s * 24.0, 1.1).shoulder(g, 5.0, 12.0, 0.8).shoulder(h, -4.0, -10.0, 0.8).fist(h, 0.0, 0.4).wrist(h, [34.0, 0.0, 60.0], 0.7).smiles(0.7, 0.5).lids(0.8, 0.4).puts(h, A::Sh, [0.74, 0.30, 0.34], P::Up, 0.05, 0.9).puts(g, A::Hip, [1.4, -1.4, 1.4], P::In, 0.4, 0.8).wait(1.4);
    // (that one)
    o.back([15.0, -s * 9.0, -s * 13.0], 0.13).face([13.0 * k, -s * 12.0 * k, s * 15.0 * k], 0.11).hips([6.0, 0.0, s * 9.0], 0.13).throws(2.8, -s * 3.0, 0.09).lids(1.3, 0.04).opens(0.75, 0.5, 0.05).brows(1.0, 0.05).fists(0.9, 0.07).pulls(g, 0.9, 0.08).shrugs(12.0, 0.1).sinks(3.2, 0.8, 0.12).foot(h, [1.6, 1.4, -2.0, 0.4], 0.12).wrists([0.0; 3], 0.1);
    for i in [L, R] { o.puts(i, A::Sh, [0.86, 0.12, 0.40], P::Down, 0.1, 0.14); }
    o.beat(0.42).throws(0.0, 0.0, 0.15).pulls(g, 0.0, 0.2).beat(0.2);
    // (nothing has happened)
    o.opens(0.0, 0.3, 0.12).lids(0.85, 0.2).brows(0.3, 0.2).smiles(0.75, 0.2).sinks(0.0, 0.0, 0.5).foot(h, [0.0; 4], 0.35).back([-8.0, -s * 8.0, 0.0], 0.55).hips([0.0; 3], 0.5).face([-11.0 * k, -s * 19.0 * k, s * 10.0 * k], 0.5).shrugs(-2.0, 0.4).fists(0.1, 0.3).looks(Look::To(-s * 26.0, 34.0)).puts(g, A::Cheek, [0.8, -0.6, 0.8], P::Me, 0.1, 0.6).puts(h, A::Hip, [1.4, -1.4, 1.4], P::In, 0.4, 0.6).wrist(g, [10.0, 0.0, -30.0], 0.5).wait(1.5);
    o.looks(Look::You).brows(0.0, 0.3).nod(6.0 * k, 0.6).smiles(0.15, 0.5).lids(1.0, 0.3).eases(0.8);
}
