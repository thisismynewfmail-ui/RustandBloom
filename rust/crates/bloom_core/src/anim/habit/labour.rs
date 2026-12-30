//! The labour robots: late to begin and late to stop, and whatever they do they do with all they weigh. Most of it nobody sees, for it is done with the back.

use super::*;
use crate::anim::clip::{A, P};
use crate::anim::own::{Look, Own, L, R};
use Effort::*;

pub(super) const ROWS: &[Habit] = &[
    Habit { id: "yellowback", own: yellowback, ..AS },
    Habit {
        id: "goliath", pace: [1.35, 1.4, 0.7], size: [0.8, 0.6], does: &[(Wrench, 0.5), (Kick, 0.2), (Twist, 0.5), (Slack, 1.5)], still: 0.6, fear: Fear::Calm, own: goliath,
        hangs: Hangs { back: [-4.0, 0.0, 0.0], head: [9.0, 0.0, 0.0], up: [-5.0; 2], fist: [-0.3; 2], wrist: [[0.0, 0.0, 40.0]; 2], ..EASY }, eyes: Eyes { down: 2.4, hands: 1.8, up: 0.2, secs: [2.4, 8.0], ..SEES },
        walk: [0.8, 0.8, 0.74, 0.6, 1.2], stands: Stands { back: [-4.0, 0.0, 0.0], head: [10.0, 0.0, 0.0], up: -4.0, open: 4.0, arms: [5.0, 4.0, 4.0, 0.0, -24.0], ..UPRIGHT },
        idles: &[(Act::None, 8.0, 9.0), (Act::Scan, 1.0, 4.6)], blink: [1.4, 1.6, 1.0], frame: [4.0, 0.4], dark: Dark { late: [0.6, 0.8, 0.6, 0.4, 0.6], slow: 1.6, back: [-8.0, 0.0, -5.0], head: [0.0, 0.0, -8.0] }, ..AS
    },
    Habit {
        id: "bollard", pace: [1.1, 1.8, 0.8], size: [0.7, 0.6], does: &[(Wrench, 0.7), (Brace, 1.8), (Slack, 0.2), (Behind, 1.4), (Kick, 0.4)], still: 0.9, fear: Fear::Calm, own: bollard,
        hangs: Hangs { back: [-6.0, 0.0, 0.0], head: [0.0, 0.0, 0.0], up: [2.0; 2], fist: [0.3; 2], ..EASY }, eyes: Eyes { you: 2.0, next: 2.0, down: 0.5, secs: [2.0, 5.0], ..SEES },
        walk: [0.5, 0.7, 0.80, 0.6, 1.3], stands: Stands { back: [-7.0, 0.0, 0.0], head: [3.0, 0.0, 0.0], arms: [2.0, 0.0, -8.0, 0.0, 10.0], ..UPRIGHT },
        idles: &[(Act::None, 9.0, 10.0), (Act::HandsUp, 0.4, 3.0), (Act::Scan, 0.9, 4.6)], blink: [1.6, 1.0, 1.0], frame: [2.0, 0.2], dark: Dark { late: [0.2, 0.2, 0.2, 0.8, 0.9], slow: 0.8, back: [-34.0, 0.0, -5.0], head: [-22.0, 0.0, -8.0] }, ..AS
    },
    Habit {
        id: "pitpony", pace: [1.0, 0.9, 1.0], size: [0.9, 0.9], does: &[(Curl, 2.4), (Hark, 3.0), (Slack, 1.4), (Arch, 0.2)], fear: Fear::Freezes, sees_it_coming: true, own: pitpony,
        hangs: Hangs { back: [9.0, 0.0, 0.0], head: [14.0, 0.0, 0.0], up: [3.0; 2], ahead: 6.0, knees: 6.0, ..EASY }, eyes: Eyes { down: 3.0, up: 1.4, secs: [1.2, 4.0], ..SEES },
        walk: [0.8, 0.5, 0.86, 0.6, 0.9], stands: Stands { back: [9.0, 0.0, 0.0], head: [6.0, 0.0, 0.0], up: 2.0, arms: [-4.0, 6.0, 8.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::Shade, 0.6, 4.0), (Act::Droop, 0.8, 5.0)], dark: Dark { late: [0.1, 0.0, 0.0, 0.0, 0.9], slow: 1.0, back: [6.0, 0.0, -3.0], head: [12.0, 0.0, -6.0] }, ..AS
    },
    Habit {
        id: "bulwark", pace: [0.95, 1.2, 0.9], size: [1.15, 0.8], does: &[(Wrench, 2.2), (Twist, 0.5), (Slack, 0.3), (Brace, 1.6), (Reach, 0.3)], still: 0.3, fear: Fear::Fights, own: bulwark,
        hangs: Hangs { back: [-2.0, -12.0, 5.0], head: [6.0, 10.0, 0.0], up: [2.0, 9.0], fist: [0.4; 2], ..EASY }, eyes: Eyes { work: 1.8, you: 1.4, up: 0.2, secs: [1.8, 5.0], ..SEES },
        walk: [0.5, 1.2, 1.0, 0.8, 1.1], stands: Stands { back: [-4.0, -8.0, 0.0], head: [5.0, 7.0, 0.0], up: 5.0, arms: [0.0, 4.0, 14.0, 0.0, 30.0], ..UPRIGHT },
        idles: &[(Act::None, 8.0, 9.0), (Act::Guard, 0.8, 5.0), (Act::Scan, 1.4, 4.6)], blink: [1.6, 1.0, 1.0], dark: Dark { late: [0.0, 0.0, 0.2, 0.0, 0.0], slow: 0.8, back: [0.0, -14.0, 8.0], head: [0.0, -8.0, 6.0] }, ..AS
    },
    Habit {
        id: "halberd", pace: [0.75, 1.1, 1.1], size: [0.85, 0.7], does: &[(Behind, 5.0), (Hark, 3.0), (Slack, 0.1), (Wrench, 0.7), (Crane, 2.0)], still: 0.5, fear: Fear::GoesOn, own: halberd,
        hangs: Hangs { back: [-9.0, 0.0, 0.0], head: [0.0, 0.0, 0.0], up: [-2.0; 2], ahead: -5.0, fist: [0.35; 2], feet: -12.0, ..EASY }, eyes: Eyes { next: 1.8, work: 1.6, down: 0.3, secs: [0.9, 2.4], ..SEES },
        walk: [0.2, 0.7, 1.12, 1.4, 0.55], stands: Stands { hips: [-3.0, 0.0, 0.0], back: [-11.0, 0.0, 0.0], head: [5.0, 0.0, 0.0], up: -3.0, open: 8.0, arms: [-10.0, -6.0, -22.0, 0.0, 30.0], shift: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Scan, 2.4, 4.6), (Act::Salute, 0.4, 2.0)], blink: [1.2, 0.8, 1.0],
        dark: Dark { late: [0.8, 0.9, 0.7, 0.6, 0.5], slow: 0.9, back: [-28.0, 0.0, -5.0], head: [-22.0, 0.0, -8.0] }, ..AS
    },
    Habit {
        id: "wrecker", pace: [0.95, 0.65, 1.0], size: [1.3, 1.2], does: &[(Kick, 2.2), (Arch, 2.0), (Twist, 1.4), (Brace, 0.3), (Slack, 0.4)], fear: Fear::Fights, own: wrecker,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [-2.0, 0.0, 0.0], up: [2.0; 2], fist: [0.5; 2], knees: 3.0, ..EASY }, eyes: Eyes { work: 1.4, up: 1.6, secs: [0.8, 2.8], ..SEES },
        walk: [1.4, 1.5, 1.06, 1.6, 1.1], stands: Stands { back: [3.0, 0.0, 0.0], arms: [7.0, 2.0, 6.0, 0.0, 30.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::Fume, 0.4, 2.0), (Act::WristRound, 1.2, 2.4), (Act::SeeHand, 0.6, 4.4)], frame: [0.5, 2.4], dark: Dark { late: [-0.5, -0.3, 0.0, 0.0, 0.0], slow: 0.6, back: [4.0, 0.0, -15.0], head: [6.0, 0.0, -16.0] }, ..AS
    },
    Habit {
        id: "slag", pace: [1.3, 1.1, 0.7], size: [0.95, 0.8], does: &[(Shudder, 9.0), (Slack, 1.6), (Wrench, 0.8), (Reach, 1.4)], fear: Fear::Shakes, own: slag,
        hangs: Hangs { back: [7.0, 9.0, 3.0], head: [5.0, 8.0, 0.0], up: [6.0; 2], ahead: 6.0, fist: [0.2; 2], ..EASY }, eyes: Eyes { up: 0.6, secs: [2.0, 7.0], ..SEES },
        walk: [0.9, 0.7, 0.78, 0.5, 1.1], stands: Stands { back: [6.0, 0.0, 0.0], head: [4.0, 0.0, 0.0], up: 4.0, arms: [-3.0, 8.0, 26.0, 0.0, -10.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::WarmHands, 2.0, 5.0), (Act::HugSelf, 0.7, 5.0)], blink: [1.2, 1.6, 1.0], dark: Dark { late: [0.3, 0.4, 0.4, 0.6, 1.6], slow: 1.5, back: [-4.0, 0.0, -5.0], head: [-4.0, 0.0, 0.0] }, ..AS
    },
    Habit {
        id: "brandmeister", pace: [0.8, 0.8, 1.1], size: [1.05, 1.0], does: &[(Crane, 4.0), (Behind, 3.0), (Reach, 5.0), (Slack, 0.2)], fear: Fear::GoesOn, own: brandmeister,
        hangs: Hangs { back: [3.0, 0.0, 0.0], head: [-5.0, 0.0, 0.0], up: [1.0; 2], fist: [0.2; 2], ..EASY }, eyes: Eyes { next: 4.0, work: 1.6, secs: [0.6, 2.0], ..SEES },
        walk: [0.7, 1.2, 1.18, 1.4, 1.0], stands: Stands { back: [1.0, 0.0, 0.0], head: [-3.0, 0.0, 0.0], arms: [-1.0, 4.0, 4.0, 0.0, 6.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::Scan, 2.0, 4.6), (Act::LookAround, 1.4, 3.6), (Act::Shade, 0.6, 3.6)], blink: [0.9, 0.9, 1.0], dark: Dark { late: [0.4, 0.3, 0.6, 0.5, 0.5], slow: 1.0, back: [-12.0, 8.0, 0.0], head: [-16.0, 14.0, -2.0] }, ..AS
    },
    Habit {
        id: "timberjack", pace: [1.5, 1.3, 0.6], size: [1.1, 0.8], does: &[(Slack, 1.8), (Twist, 0.6), (Hark, 2.4), (Kick, 0.4)], still: 0.3, fear: Fear::Calm, own: timberjack,
        hangs: Hangs { back: [-3.0, 0.0, -7.0], hips: [0.0, 0.0, 3.0], head: [-4.0, 0.0, 6.0], up: [0.0; 2], fist: [0.3; 2], ..EASY }, eyes: Eyes { up: 2.4, secs: [2.4, 8.0], ..SEES },
        walk: [1.2, 0.9, 1.10, 0.9, 1.0], stands: Stands { back: [-3.0, 0.0, -4.0], head: [-2.0, 0.0, 5.0], arms: [4.0, 0.0, -4.0, 0.0, 16.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 9.0), (Act::Shade, 0.9, 5.0), (Act::HandsOnHips, 0.8, 6.0)], blink: [1.5, 1.6, 1.0],
        dark: Dark { late: [0.6, 1.2, 0.4, 1.4, 1.2], slow: 1.3, back: [-20.0, 0.0, 26.0], head: [-10.0, 0.0, 20.0] }, ..AS
    },
    Habit {
        id: "cleaver", pace: [1.4, 1.5, 0.7], size: [0.7, 0.5], does: &[(Wrench, 0.3), (Kick, 0.1), (Twist, 0.3), (Reach, 5.0), (Slack, 1.2)], still: 0.6, fear: Fear::Calm, own: cleaver,
        hangs: Hangs { back: [6.0, 0.0, 3.0], head: [15.0, 0.0, 6.0], up: [-3.0; 2], fist: [-0.35; 2], ..EASY }, eyes: Eyes { next: 4.0, down: 1.6, you: 0.6, secs: [2.4, 8.0], ..SEES },
        walk: [0.7, 0.4, 0.84, 0.4, 0.9], stands: Stands { back: [4.0, 0.0, 0.0], head: [12.0, 0.0, 3.0], up: -2.0, arms: [-4.0, 8.0, 10.0, 0.0, -36.0], ..UPRIGHT },
        idles: &[(Act::None, 8.0, 9.0), (Act::SeeHand, 0.8, 4.4)], blink: [1.3, 1.8, 1.0], frame: [2.4, 0.5], dark: Dark { late: [0.2, 0.3, 0.5, 0.0, 0.3], slow: 1.3, back: [6.0, -6.0, -5.0], head: [10.0, -8.0, -8.0] }, ..AS
    },
    Habit {
        id: "grout", pace: [1.05, 1.0, 0.9], size: [0.8, 0.8], does: &[(Wrench, 1.2), (Hark, 2.0), (Crane, 2.6), (Slack, 0.5)], still: 0.3, fear: Fear::GoesOn, own: grout,
        hangs: Hangs { back: [1.0, 0.0, 0.0], head: [0.0, 0.0, 10.0], up: [0.0; 2], fist: [0.2, 0.4], ..EASY }, eyes: Eyes { up: 2.4, work: 1.4, secs: [1.6, 4.4], ..SEES },
        walk: [0.8, 1.0, 0.88, 0.7, 1.2], stands: Stands { back: [1.0, 0.0, 0.0], head: [0.0, 0.0, 8.0], arms: [-2.0, 6.0, 16.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::Shade, 1.0, 4.0), (Act::CrossArms, 1.0, 7.0), (Act::HandsOnHips, 0.7, 5.0)], dark: Dark { late: [0.1, 0.1, 0.2, 0.2, 0.4], slow: 1.1, back: [-8.0, 0.0, -12.0], head: [-10.0, -6.0, -20.0] }, ..AS
    },
    Habit {
        id: "palisade", pace: [0.85, 1.2, 1.0], size: [0.9, 1.0], does: &[(Behind, 3.0), (Wrench, 0.8), (Slack, 1.0), (Hark, 2.0)], still: 0.4, fear: Fear::Freezes, own: palisade,
        hangs: Hangs { back: [-5.0, 0.0, 0.0], head: [6.0, 0.0, 0.0], up: [0.0; 2], fist: [0.0, -0.2], ..EASY }, eyes: Eyes { you: 3.4, next: 1.4, secs: [1.4, 5.0], ..SEES },
        walk: [0.5, 0.8, 1.02, 0.5, 0.8], stands: Stands { back: [-8.0, 0.0, 0.0], head: [6.0, 0.0, 0.0], arms: [-6.0, 0.0, -10.0, 0.0, 0.0], shift: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Scan, 1.8, 4.6), (Act::Shrug, 0.4, 1.8)], blink: [1.2, 1.0, 1.0], dark: Dark { late: [0.6, 0.7, 1.6, 0.6, 0.2], slow: 1.0, back: [-26.0, 0.0, -5.0], head: [-20.0, 0.0, -8.0] }, ..AS
    },
    Habit {
        id: "hollow", pace: [1.2, 1.1, 0.8], size: [1.3, 1.3], does: &[(Slack, 3.0), (Wrench, 0.7), (Hark, 2.0), (Brace, 0.3)], still: 0.5, fear: Fear::GoesOn, own: hollow,
        hangs: Hangs { back: [10.0, 0.0, 0.0], head: [12.0, 0.0, 0.0], up: [-6.0; 2], fist: [-0.1; 2], wrist: [[-18.0, 0.0, 0.0]; 2], feet: 8.0, ..EASY }, eyes: Eyes { next: 4.0, down: 1.6, secs: [2.0, 6.0], ..SEES },
        walk: [1.0, 1.1, 0.92, 0.3, 1.0], stands: Stands { back: [6.0, 0.0, 0.0], head: [10.0, 0.0, 0.0], up: -6.0, arms: [2.0, 6.0, -10.0, 0.0, -20.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 8.0), (Act::Droop, 1.2, 6.0), (Act::Slouch, 0.8, 7.0)], blink: [1.6, 1.4, 1.0], dark: Dark { late: [1.0, 1.0, 1.0, 1.0, 0.0], slow: 1.0, back: [-16.0, 0.0, -5.0], head: [-4.0, 0.0, -12.0] }, ..AS
    },
    Habit {
        id: "fathom", pace: [2.6, 2.0, 0.35], size: [1.0, 1.3], does: &[(Wrench, 0.3), (Run, 2.0), (Slack, 1.4), (Hark, 2.0), (Brace, 0.2)], still: 0.0, fear: Fear::Calm, own: fathom,
        hangs: Hangs { back: [-2.0, 0.0, 4.0], head: [-10.0, 0.0, 6.0], up: [3.0; 2], fist: [-0.25; 2], feet: 6.0, knees: 6.0, ..EASY }, eyes: Eyes { up: 4.0, secs: [3.0, 12.0], ..SEES },
        walk: [1.8, 0.7, 0.70, 0.6, 1.0], stands: Stands { back: [0.0, 0.0, 0.0], head: [-6.0, 0.0, 4.0], up: 3.0, arms: [12.0, 8.0, 10.0, 0.0, -28.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 10.0), (Act::Dizzy, 0.4, 4.0)], blink: [1.8, 4.0, 1.0], frame: [2.8, 0.8], dark: Dark { late: [0.6, 0.6, 1.4, 0.4, 0.8], slow: 1.9, back: [-30.0, 0.0, -12.0], head: [-46.0, 6.0, -14.0] }, ..AS
    },
    Habit {
        id: "sleeper", pace: [1.1, 1.0, 1.0], size: [0.9, 0.9], does: &[(Run, 3.0), (Kick, 0.6), (Slack, 0.5), (Shudder, 0.5)], still: 0.3, fear: Fear::GoesOn, own: sleeper,
        hangs: Hangs { back: [1.0, 0.0, 0.0], head: [0.0, 0.0, 0.0], up: [2.0; 2], fist: [0.35; 2], ..EASY }, eyes: Eyes { up: 1.6, next: 0.8, secs: [2.0, 5.0], ..SEES },
        walk: [0.3, 0.8, 1.0, 1.3, 0.8], stands: Stands { back: [-3.0, 0.0, 0.0], head: [2.0, 0.0, 0.0], arms: [-6.0, 4.0, 20.0, 0.0, 20.0], shift: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Scan, 1.2, 4.6), (Act::Salute, 0.4, 2.0)], blink: [1.0, 0.8, 1.0], dark: Dark { late: [0.5, 0.6, 0.7, 0.3, 0.1], slow: 1.7, back: [-6.0, 0.0, 0.0], head: [-2.0, 0.0, -4.0] }, ..AS
    },
    Habit {
        id: "basalt", pace: [1.5, 2.6, 0.6], size: [1.3, 0.6], does: &[(Wrench, 0.3), (Twist, 0.0), (Kick, 0.0), (Slack, 0.0), (Hark, 0.0), (Behind, 0.0), (Arch, 0.0), (Brace, 0.3), (Reach, 0.0), (Crane, 0.0)], still: 1.0, fear: Fear::Calm, often: 1.6, own: basalt,
        hangs: Hangs { back: [3.0, 0.0, 0.0], head: [12.0, 0.0, 0.0], up: [5.0; 2], fist: [0.7; 2], ..EASY }, eyes: Eyes { down: 2.0, hands: 0.1, up: 0.1, secs: [6.0, 16.0], ..SEES },
        walk: [0.8, 1.3, 0.66, 0.4, 1.3], stands: Stands { back: [4.0, 0.0, 0.0], head: [12.0, 0.0, 0.0], up: 4.0, arms: [3.0, 2.0, 0.0, 0.0, 36.0], shift: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 10.0, 14.0)], blink: [4.0, 3.0, 1.0], frame: [4.0, 0.2], dark: Dark { late: [1.6, 1.4, 1.0, 1.2, 0.4], slow: 1.9, back: [-10.0, 0.0, -5.0], head: [0.0, 0.0, -8.0] }, ..AS
    },
    Habit {
        id: "gladius", pace: [0.75, 0.6, 1.2], size: [1.35, 1.4], does: &[(Arch, 3.0), (Kick, 2.0), (Wrench, 1.4), (Slack, 0.2), (Hush, 0.0)], fear: Fear::Fights, own: gladius,
        hangs: Hangs { back: [-8.0, 0.0, 0.0], head: [-8.0, 0.0, 0.0], up: [2.0; 2], ahead: -8.0, fist: [0.7; 2], ..EASY }, eyes: Eyes { you: 3.0, up: 1.6, secs: [0.6, 2.4], ..SEES },
        walk: [1.4, 1.4, 1.10, 1.7, 1.2], stands: Stands { back: [-9.0, 0.0, 0.0], head: [0.0, 0.0, 0.0], up: 1.0, open: 12.0, arms: [9.0, 6.0, 20.0, 0.0, 40.0], ..UPRIGHT },
        idles: &[(Act::None, 3.6, 4.4), (Act::Guard, 1.4, 4.0), (Act::FistPump, 0.7, 1.2), (Act::WristRound, 0.9, 2.4), (Act::Pound, 0.3, 1.8)], blink: [0.9, 0.8, 1.0], frame: [0.7, 1.8], dark: Dark { late: [-0.4, 0.3, 0.6, 0.5, 0.6], slow: 0.9, back: [-34.0, 10.0, 4.0], head: [-52.0, 8.0, 6.0] }, ..AS
    },
    Habit {
        id: "cinder", pace: [1.55, 1.5, 0.7], size: [0.65, 0.5], does: &[(Wrench, 0.2), (Kick, 0.0), (Twist, 0.3), (Reach, 5.0), (Slack, 1.6), (Arch, 0.2)], still: 0.5, fear: Fear::Calm, own: cinder,
        hangs: Hangs { back: [7.0, 0.0, 0.0], head: [17.0, 0.0, 4.0], up: [-4.0; 2], fist: [-0.3; 2], ..EASY }, eyes: Eyes { next: 2.6, down: 2.0, work: 1.6, secs: [2.4, 8.0], ..SEES },
        walk: [0.5, 0.3, 0.78, 0.35, 0.85], stands: Stands { back: [5.0, 0.0, 0.0], head: [15.0, 0.0, 3.0], up: -4.0, arms: [-8.0, 14.0, 34.0, 0.0, -30.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 9.0), (Act::Bow, 0.6, 2.4), (Act::SeeHand, 1.0, 4.4), (Act::Pray, 0.5, 6.0)], blink: [1.4, 2.0, 1.0], dark: Dark { late: [0.3, 0.2, 0.4, 0.0, 0.2], slow: 1.4, back: [0.0, 0.0, -5.0], head: [10.0, 0.0, -8.0] }, ..AS
    },
    Habit {
        id: "graft", pace: [0.9, 0.7, 1.1], size: [1.1, 1.2], does: &[(Twist, 2.0), (Kick, 2.0), (Shudder, 6.0), (Behind, 2.4), (Hark, 3.0)], fear: Fear::Shakes, own: graft,
        hangs: Hangs { hips: [0.0, 5.0, -4.0], back: [5.0, -10.0, 7.0], head: [4.0, 8.0, -9.0], up: [9.0, -5.0], fist: [0.6, -0.3], wrist: [[-20.0, 0.0, -20.0], [24.0, 0.0, 40.0]], ..EASY }, eyes: Eyes { hands: 4.0, secs: [0.5, 2.6], ..SEES },
        walk: [1.8, 1.2, 0.82, 1.2, 1.1], stands: Stands { hips: [0.0, 4.0, -3.0], back: [4.0, -8.0, 5.0], head: [3.0, 6.0, -7.0], up: 1.0, arms: [2.0, 4.0, 6.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 3.6, 4.0), (Act::SeeHand, 1.6, 4.4), (Act::WristRound, 1.0, 2.4), (Act::SelfTest, 0.8, 5.2), (Act::ScratchHead, 0.7, 1.9)], blink: [0.6, 1.0, 2.0], dark: Dark { late: [-0.3, 0.4, -0.6, 0.5, 0.9], slow: 0.8, back: [-6.0, -14.0, 12.0], head: [-8.0, -18.0, -20.0] }, ..AS
    },
    // ---- the works' own
    Habit {
        id: "knacker", pace: [0.9, 0.7, 1.0], size: [1.1, 1.1], does: &[(Wrench, 1.4), (Kick, 1.4), (Slack, 0.4), (Reach, 2.0)], fear: Fear::Fights, own: knacker,
        hangs: Hangs { back: [2.0, 0.0, 4.0], head: [-3.0, 0.0, 5.0], up: [2.0; 2], fist: [0.3; 2], ..EASY }, eyes: Eyes { you: 3.0, next: 2.4, secs: [0.8, 3.0], ..SEES },
        walk: [1.6, 1.0, 0.98, 1.2, 1.2], stands: Stands { back: [-3.0, 0.0, 3.0], head: [2.0, 0.0, 5.0], open: 6.0, arms: [9.0, 2.0, 8.0, 0.0, 10.0], ..UPRIGHT },
        idles: &[(Act::None, 3.6, 4.4), (Act::HandsOnHips, 1.2, 5.0), (Act::WristRound, 1.0, 2.4), (Act::Pound, 0.4, 1.8)], dark: Dark { late: [0.0, 0.0, 0.0, 0.0, 0.5], slow: 1.0, back: [-4.0, 0.0, -14.0], head: [-8.0, 8.0, -18.0] }, ..AS
    },
    Habit {
        id: "glassman", pace: [1.7, 1.5, 0.6], size: [0.9, 0.8], does: &[(Wrench, 0.2), (Kick, 0.1), (Reach, 5.0), (Slack, 1.4)], still: 0.9, fear: Fear::Calm, own: glassman,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [10.0, 0.0, 0.0], ..EASY }, eyes: Eyes { you: 4.0, secs: [3.0, 9.0], ..SEES },
        walk: [0.5, 0.4, 1.06, 0.4, 0.7], stands: Stands { back: [6.0, 0.0, 0.0], head: [14.0, 0.0, 0.0], arms: [2.0, 4.0, 6.0, 0.0, 10.0], fidget: 0.4, breath: 0.2, shift: 0.3, ..UPRIGHT },
        idles: &[(Act::None, 8.0, 9.0), (Act::Behold, 1.0, 6.0)], blink: [3.0, 1.0, 1.0], dark: Dark { late: [0.9, 0.8, 1.0, 1.2, 0.2], slow: 1.6, back: [18.0, 0.0, 0.0], head: [24.0, 0.0, 6.0] }, ..AS
    },
];

/// Lifts itself, and whatever hangs on it, a hand's breadth; holds it a little longer than one has to; and sets it down without a sound.
fn yellowback(o: &mut Own) {
    if o.head() { o.lids(0.7, 0.4).face([5.0, 0.0, 0.0], 0.6).wait(0.9).face([-4.0, 0.0, 0.0], 0.8).lamp(1.3, 0.5).wait(1.4).lamp(1.0, 0.6).face([0.0; 3], 0.9).lids(1.0, 0.4).wait(0.4); return; }
    // (from the knees)
    let low = if o.stands() { 5.0 } else { 0.8 };
    o.looks(Look::To(0.0, -10.0)).fists(0.95, 0.3).wrists([-14.0, 0.0, 0.0], 0.35).back([13.0, 0.0, 0.0], 0.55).face([8.0, 0.0, 0.0], 0.5).legs([0.0, 14.0, 0.0, 26.0], 0.6).sinks(low, 0.0, 0.6);
    for i in [L, R] { o.puts(i, A::Knee, [1.6, 1.0, 2.0], P::Up, 0.9, 0.6); }
    o.wait(0.65);
    o.pulls(L, 1.0, 0.5).pulls(R, 1.0, 0.5).back([-9.0, 0.0, 0.0], 1.1).face([-10.0, 0.0, 0.0], 1.0).shrugs(-9.0, 0.9).legs([0.0, 3.0, 0.0, 6.0], 0.9).sinks(-2.6, 0.0, 1.2).lamp(1.3, 0.8).breath(0.0, 0.3);
    for i in [L, R] { o.puts(i, A::Belly, [3.4, 0.6, 3.4], P::Up, 0.9, 1.2); }
    o.wait(1.2);
    for n in 0..o.many(3, 5) { o.sinks(-2.6 + if n % 2 == 0 { 0.22 } else { -0.12 }, 0.0, 0.14).beat(0.18); }
    o.wait(0.6);
    // (there. There)
    o.sinks(0.0, 0.0, 1.5).back([6.0, 0.0, 0.0], 1.5).face([12.0, 0.0, 0.0], 1.4).pulls(L, 0.0, 1.2).pulls(R, 0.0, 1.2).lamp(1.0, 1.0).breath(1.0, 0.5).looks(Look::Feet);
    for i in [L, R] { o.puts(i, A::Knee, [1.6, 1.0, 2.0], P::Up, 0.6, 1.4); }
    o.wait(1.6).fists(0.2, 0.6).wait(0.4).eases(0.8);
}
/// Sinks until nothing swings any more; lays its hands level, like two pans; and knows what hangs on the left and on the right of it, to the gram.
fn goliath(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.shrugs(-8.0, 1.0).back([-3.0, 0.0, 0.0], 1.0).breath(0.0, 0.4).fists(0.02, 0.6).wrists([4.0, 0.0, 74.0], 0.9).looks(Look::To(0.0, -16.0)).nods(6.0 * k, 0.8);
    for i in [L, R] { o.puts(i, A::Sh, [0.42, -0.34, 0.56], P::Up, 0.02, 1.1); }
    o.beat(1.2);
    // (there is more on this side)
    for (n, a) in [15.0f32, -11.0, 6.5, -3.0, 0.0].into_iter().enumerate() {
        let a = a * s;
        let long = 0.95 - 0.12 * n as f32;
        o.back([-3.0, 0.0, a], long).tilts(-a * 0.7 * k, long).shoulder(L, -8.0 - a * 0.6, 0.0, long).shoulder(R, -8.0 + a * -0.6 * -1.0, 0.0, long).throws(0.0, a * 0.12, long * 0.7).beat(long * 0.92);
    }
    o.throws(0.0, 0.0, 0.3).looks(Look::Hand(if s > 0.0 { R } else { L })).turns(s * 10.0 * k, 0.5).beat(0.55).nod(8.0 * k, 0.7).looks(Look::Hand(if s > 0.0 { L } else { R })).turns(-s * 10.0 * k, 0.6).beat(0.65).nod(5.0 * k, 0.6);
    o.breath(1.0, 0.6).eases(1.0);
}
/// Reads the number, from the left to the right, and again; it does not forget one. Nothing else of it stirs.
fn bollard(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.6 } else { 1.0 };
    o.shrugs(3.0, 0.4).fists(0.9, 0.4).back([-7.0, 0.0, 0.0], 0.5).looks(Look::You).beat(0.5);
    for _ in 0..2 {
        for n in 0..6 { let x = s * 8.0 + (-15.0 + 6.0 * n as f32); o.looks(Look::To(x, -11.0)).face([3.0, x * 0.75 * k, 0.0], 0.13).lids(0.8, 0.05).beat(0.21); }
        o.beat(0.18);
    }
    o.lids(1.0, 0.2).face([0.0; 3], 0.3).beat(0.25).nod(14.0 * k, 0.6).lamp(1.35, 0.06).beat(0.12).lamp(1.0, 0.3).beat(0.9).fists(0.6, 0.4).eases(0.5);
}
/// Ducks: there is a beam. The lamp goes on to where the next step is. When it is afraid it looks at the bird.
fn pitpony(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    if o.fear > 0.22 && o.about.soon.is_none() {
        // (it is still sitting up)
        o.looks(Look::Chest).face([19.0 * k, s * 8.0 * k, s * 12.0 * k], 0.6).back([8.0, 0.0, 0.0], 0.7).breath(0.0, 0.2).fists(0.3, 0.5).wait(2.4).breath(1.6, 0.4).nods(9.0 * k, 0.6).wait(0.9).breath(1.0, 0.5).eases(0.8);
        return;
    }
    for n in 0..o.many(1, 2) {
        o.looks(Look::To(0.0, 22.0)).nods(-5.0, 0.3).lamp(1.1, 0.2).wait(0.45);
        o.back([20.0, 0.0, 0.0], 0.26).nods(27.0 * k, 0.24).shrugs(9.0, 0.24).legs([0.0, 16.0, 0.0, 30.0], 0.3).sinks(6.0, 0.6, 0.3).throws(1.2, 0.0, 0.2).looks(Look::Feet).lids(0.7, 0.1);
        for i in [L, R] { o.puts(i, A::Crown, [0.6, 1.4, 1.0], P::Down, 0.4, 0.34); }
        o.wait(1.0);
        // (and up, when it is past; and where is the ground)
        o.throws(0.0, 0.0, 0.3).back([10.0, 0.0, 0.0], 0.7).nods(17.0 * k, 0.6).shrugs(3.0, 0.6).sinks(1.6, 0.0, 0.7).legs([0.0, 8.0, 0.0, 14.0], 0.7).lamp(1.4, 0.3).lids(1.0, 0.2).looks(Look::To(if n % 2 == 0 { s * 16.0 } else { -s * 16.0 }, -44.0)).drops(L, 0.7).drops(R, 0.7).wait(0.9).nod(5.0 * k, 0.5);
    }
    o.lamp(1.0, 0.5).eases(0.8);
}
/// Shoulder first, with all it weighs; and again, at the same place. There is a door there.
fn bulwark(o: &mut Own) {
    // (always with the right one)
    let k = if o.head() { 0.45 } else { 1.0 };
    let s = 1.0;
    for n in 0..2 {
        o.looks(Look::To(s * 62.0, -2.0)).back([-4.0, s * 9.0, -s * 11.0], 0.75).hips([0.0, s * 4.0, 0.0], 0.75).face([10.0 * k, s * 14.0 * k, 0.0], 0.6).shoulder(R, 8.0, 4.0, 0.6).throws(0.0, -s * 1.6, 0.5).fists(0.9, 0.4).sinks(0.8, 0.0, 0.5).puts(R, A::Belly, [0.6, 1.6, 1.4], P::In, 0.95, 0.5).beat(0.95);
        o.back([9.0, -s * 17.0, s * 21.0], 0.17).hips([3.0, -s * 6.0, -s * 6.0], 0.18).shoulder(R, 15.0, 15.0, 0.13).face([15.0 * k, -s * 5.0 * k, -s * 9.0 * k], 0.18).throws(0.9, s * 6.0, 0.11).pulls(L, 0.8, 0.12).lids(0.3, 0.08).sinks(1.6, 0.0, 0.14).beat(0.30);
        // (it holds)
        o.throws(0.0, -s * 1.2, 0.10).back([5.0, -s * 9.0, s * 8.0], 0.16).pulls(L, 0.0, 0.3).lids(1.0, 0.15).beat(0.30).throws(0.0, 0.0, 0.3).back([0.0, -s * 3.0, s * 2.0], 0.7).face([6.0 * k, s * 6.0 * k, 0.0], 0.6).shoulder(R, 5.0, 4.0, 0.7).sinks(0.0, 0.0, 0.5).wait(if n == 0 { 0.7 } else { 0.4 });
    }
    o.looks(Look::To(s * 62.0, -2.0)).wait(0.6).eases(0.8);
}
/// The watch: left, ahead, right, and each time the heels are put together. If there is a step behind it, it is round at once.
fn halberd(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.6 } else { 1.0 };
    o.back([-10.0, 0.0, 0.0], 0.25).shoulder(L, -3.0, -8.0, 0.25).shoulder(R, -3.0, -8.0, 0.25).fists(0.8, 0.2).toes(L, -18.0, 0.2).toes(R, -18.0, 0.2);
    for a in [-s * 58.0, 0.0, s * 58.0, 0.0] { o.looks(Look::To(a, 0.0)).turns(a * 0.42 * k, 0.2).back([-10.0, a * 0.06, 0.0], 0.2).beat(0.95); }
    if o.about.voice.is_some() || o.chance(0.55) {
        // (halt, who goes there)
        o.looks(Look::To(s * 140.0, 0.0)).back([-6.0, s * 25.0, 0.0], 0.22).hips([0.0, s * 9.0, 0.0], 0.24).turns(s * 34.0 * k, 0.2).round(s * 14.0, 0.35).pulls(if s > 0.0 { L } else { R }, 0.7, 0.15).lamp(1.45, 0.08).puts(if s > 0.0 { R } else { L }, A::Sh, [0.24, -0.10, 0.72], P::In, 0.95, 0.25).beat(1.5);
        o.lamp(1.0, 0.4).pulls(L, 0.0, 0.3).pulls(R, 0.0, 0.3).round(0.0, 0.7).back([-10.0, 0.0, 0.0], 0.5).hips([0.0; 3], 0.5).turns(0.0, 0.4).looks(Look::To(0.0, 0.0)).drops(L, 0.5).drops(R, 0.5).beat(0.8);
    }
    // (heels)
    o.legs([-1.0, 0.0, 0.0, 0.0], 0.08).foot(if s > 0.0 { R } else { L }, [0.8, 0.8, 0.0, 0.0], 0.12).beat(0.14).foot(if s > 0.0 { R } else { L }, [0.0; 4], 0.07).beat(0.3).eases(0.4);
}
/// Swings itself up, in time, as one does on a rope; and when it is high enough the frame strikes something.
fn wrecker(o: &mut Own) {
    let (s, k) = (o.way, if o.head() { 0.4 } else { 1.0 });
    let half = 1.165;
    o.fists(1.0, 0.3).looks(Look::To(s * 6.0, 12.0));
    for n in 0..4 {
        let g = 0.55 + 0.22 * n as f32;
        o.throws(4.2 * g, 0.0, 0.35).back([15.0 * g, 0.0, 0.0], half * 0.85).face([8.0 * g * k, 0.0, 0.0], half * 0.8).hips([-7.0 * g, 0.0, 0.0], half * 0.85).legs([0.0, 16.0 * g, 0.0, 12.0 * g], half * 0.8).sinks(1.8 * g, 0.0, half * 0.5).pulls(L, 0.3 * g, 0.4).pulls(R, 0.3 * g, 0.4).arm(L, [6.0, 34.0 * g, 0.0, 10.0], half * 0.8).arm(R, [6.0, 34.0 * g, 0.0, 10.0], half * 0.8).beat(half);
        o.throws(-4.2 * g, 0.0, 0.35).back([-16.0 * g, 0.0, 0.0], half * 0.85).face([-10.0 * g * k, 0.0, 0.0], half * 0.8).hips([8.0 * g, 0.0, 0.0], half * 0.85).legs([0.0, -13.0 * g, 0.0, 26.0 * g], half * 0.8).sinks(0.0, 0.0, half * 0.5).pulls(L, 0.8 * g, 0.4).pulls(R, 0.8 * g, 0.4).arm(L, [8.0, -24.0 * g, 0.0, 6.0], half * 0.8).arm(R, [8.0, -24.0 * g, 0.0, 6.0], half * 0.8).beat(half);
    }
    // (there. What was behind the paper?)
    o.throws(0.0, 0.0, 0.3).pulls(L, 0.0, 0.3).pulls(R, 0.0, 0.3).back([9.0, 0.0, 0.0], 0.5).hips([0.0; 3], 0.5).legs([0.0; 4], 0.6).face([12.0 * k, s * 9.0 * k, 0.0], 0.5).lids(1.1, 0.2).wait(1.0).lids(1.0, 0.2).eases(0.7);
}
/// Leans to where it is warm. Away from it, it shudders, and its lamp goes low.
fn slag(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.4 } else { 1.0 };
    let warm = o.about.warm.is_none_or(|w| w.1 > 0.12);
    if !warm || o.chance(0.35) {
        o.lamp(0.4, 0.5).shoulder(L, 12.0, 12.0, 0.5).shoulder(R, 12.0, 12.0, 0.5).back([12.0, 0.0, 0.0], 0.6).face([17.0 * k, 0.0, 0.0], 0.6).fists(0.8, 0.4).puts(L, A::Elbow, [0.0, 0.0, 0.6], P::In, 0.5, 0.6).puts(R, A::Elbow, [0.0, 0.6, 1.2], P::In, 0.5, 0.6).wait(0.5);
        for n in 0..9 { let a = if n % 2 == 0 { 3.4 } else { -3.0 }; o.back([12.0 + a, a * 0.8, 0.0], 0.09).nods((17.0 - a) * k, 0.09).beat(0.095); }
        o.wait(0.4);
    }
    o.looks(Look::Fire).back([13.0, s * 14.0, s * 9.0], 1.3).hips([0.0, s * 6.0, 0.0], 1.3).face([1.0, s * 9.0 * k, 0.0], 1.0).round(s * 22.0, 1.6).throws(0.6, s * 1.3, 1.0).shoulder(L, 0.0, 9.0, 1.0).shoulder(R, 0.0, 9.0, 1.0).fists(0.05, 0.8).wrists([30.0, 0.0, 44.0], 1.0).lamp(1.4, 1.2).lids(0.7, 0.9);
    for i in [L, R] { o.puts(i, A::Sh, [0.22, -0.30, 0.78], P::Out, 0.02, 1.2); }
    o.wait(2.4).lamp(1.0, 0.8).throws(0.0, 0.0, 0.7).lids(1.0, 0.5).eases(1.1);
}
/// Counts heads, with its chin. It does not agree. It counts them again; and then it pulls to where somebody is missing.
fn brandmeister(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.55 } else { 1.0 };
    let n = o.many(5, 6);
    for round in 0..2 {
        for i in 0..n { let a = s * (-50.0 + 100.0 * i as f32 / (n - 1) as f32); o.looks(Look::To(a, -3.0)).turns(a * 0.3 * k, 0.12).beat(0.10).nods(11.0 * k, 0.09).beat(0.11).nods(0.0, 0.11).beat(if round == 0 { 0.09 } else { 0.05 }); }
        // (one short)
        o.looks(Look::You).face([-3.0, 0.0, -s * 8.0 * k], 0.15).lamp(1.3, 0.05).wait(if round == 0 { 0.5 } else { 0.25 }).lamp(1.0, 0.2);
    }
    let (h, g) = if s > 0.0 { (R, L) } else { (L, R) };
    o.looks(Look::After).back([4.0, s * 24.0, 0.0], 0.3).hips([0.0, s * 9.0, 0.0], 0.3).turns(s * 26.0 * k, 0.25).fists(1.0, 0.15).pulls(h, 1.0, 0.2).pulls(g, 0.5, 0.2).throws(-2.6, s * 2.4, 0.2).puts(h, A::Sh, [0.60, 0.12, 0.60], P::Down, 0.1, 0.35).puts(g, A::Mouth, [1.0, 0.0, 1.4], P::In, 0.3, 0.35).opens(0.7, 0.6, 0.15).beat(0.8);
    o.throws(-2.2, s * 3.0, 0.15).back([2.0, s * 28.0, 0.0], 0.15).beat(0.6).opens(0.0, 0.3, 0.2).throws(0.0, 0.0, 0.3).pulls(L, 0.0, 0.3).pulls(R, 0.0, 0.3).fists(0.4, 0.4).wait(0.4).eases(0.6);
}
/// Leans, very slowly, and creaks; and stops where it would only just not fall. It looks where that would be.
fn timberjack(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::To(s * 10.0, 50.0)).nods(-13.0 * k, 0.9).wait(1.0).looks(Look::To(0.0, 0.0)).nods(-3.0, 0.5);
    // (in four goes, each with a crack in it)
    for n in 1..5 {
        let a = s * 5.6 * n as f32;
        o.back([-2.0, 0.0, a * 0.95], 0.62).hips([0.0, 0.0, a * 0.42], 0.62).tilts(a * 0.35 * k, 0.6).throws(0.0, s * 0.75 * n as f32, 0.5).arm(L, [if s < 0.0 { -4.0 } else { 9.0 * n as f32 }, 0.0, 0.0, 0.0], 0.6).arm(R, [if s > 0.0 { -4.0 } else { 9.0 * n as f32 }, 0.0, 0.0, 0.0], 0.6).beat(0.66).back([-2.0, 0.0, a * 0.95 + s * 1.7], 0.05).beat(0.14 + 0.05 * n as f32);
    }
    // (there)
    o.looks(Look::To(s * 40.0, -48.0)).face([12.0 * k, s * 14.0 * k, s * 11.0 * k], 0.7).beat(1.7);
    o.throws(0.0, 0.0, 0.9).back([0.0; 3], 1.6).hips([0.0; 3], 1.6).tilts(0.0, 1.2).beat(1.2).nod(7.0 * k, 0.7).eases(1.0);
}
/// Lowers its head to the next one, its hands flat, and stays like that; and whoever that is fights less.
fn cleaver(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    o.looks(if s > 0.0 { Look::After } else { Look::Before }).back([9.0, s * 15.0, s * 8.0], 1.2).round(s * 16.0, 1.5).face([19.0 * k, s * 11.0 * k, s * 10.0 * k], 1.1).shrugs(-7.0, 1.0).fists(0.0, 0.7).wrists([-20.0, 0.0, 0.0], 0.9).wrist(h, [10.0, 0.0, -20.0], 0.9).lamp(0.75, 0.9).lids(0.6, 0.9).puts(h, A::Sh, [0.30, -0.30, 0.74], P::Down, 0.0, 1.2).puts(1 - h, A::Belly, [0.4, -0.6, 1.2], P::Me, 0.1, 1.0).breath(0.4, 0.6).wait(1.4);
    // (nobody has been told what it says)
    o.lips(0.22, 1.4).wrist(h, [18.0, 0.0, -20.0], 0.9).beat(1.0).wrist(h, [4.0, 0.0, -20.0], 0.9).beat(1.0).lips(0.2, 0.9).nod(4.0 * k, 1.2).wait(1.0);
    o.lamp(1.0, 0.8).lids(1.0, 0.6).breath(1.0, 0.5).eases(1.2);
}
/// Shuts one eye and sights along the rail, and along the wall. That is not straight. It knocks on it, twice.
fn grout(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    let (h, g) = if s > 0.0 { (R, L) } else { (L, R) };
    o.lid(L, 0.0, 0.15).looks(Look::To(s * 4.0, 24.0)).face([-9.0 * k, 0.0, s * 19.0 * k], 0.6).back([5.0, 0.0, -s * 6.0], 0.6).puts(h, A::Sh, [0.0, 0.06, 0.90], P::In, 0.1, 0.6).fingers(h, 0.0, 0.3).thumb(h, 0.0, 0.3).wrist(h, [20.0, 0.0, 0.0], 0.4).wait(1.2);
    o.looks(Look::To(s * 48.0, 6.0)).face([-3.0, s * 10.0 * k, -s * 6.0 * k], 0.7).back([4.0, s * 9.0, 0.0], 0.7).puts(h, A::Sh, [0.62, 0.02, 0.62], P::In, 0.1, 0.6).wait(1.3);
    // (hm)
    o.lid(L, 1.0, 0.2).face([4.0, s * 10.0 * k, -s * 12.0 * k], 0.3).wait(0.4).fist(h, 1.0, 0.2);
    for _ in 0..2 { o.wrist(h, [32.0, 0.0, 0.0], 0.16).pulls(h, 0.0, 0.1).beat(0.2).wrist(h, [-26.0, 0.0, 0.0], 0.07).pulls(h, 0.7, 0.05).throws(0.0, s * 1.2, 0.05).beat(0.13).throws(0.0, 0.0, 0.1).beat(0.2); }
    o.pulls(h, 0.0, 0.2).looks(Look::You).face([0.0; 3], 0.4).shake(8.0 * k, 3, 0.24).fists(0.3, 0.4).fist(g, 0.3, 0.3).wait(0.3).eases(0.7);
}
/// Halt. The palm is out, to each who comes. Nobody has told it what comes after that; and the hand sinks.
fn palisade(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let h = o.hand();
    o.looks(Look::You).back([-9.0, -Own::sign(h) * 10.0, 0.0], 0.2).face([4.0, 0.0, 0.0], 0.15).fist(h, 0.0, 0.1).wrist(h, [44.0, 0.0, 74.0], 0.18).shoulder(h, 7.0, 13.0, 0.18).puts(h, A::Sh, [0.10, 0.10, 0.94], P::Out, 0.0, 0.24).lamp(1.55, 0.05).opens(0.6, 0.6, 0.06).throws(-1.2, 0.0, 0.1).beat(0.35).opens(0.0, 0.3, 0.1).throws(0.0, 0.0, 0.2).beat(1.5);
    // (and?)
    o.lamp(1.0, 0.5).face([0.0, s * 9.0 * k, s * 11.0 * k], 0.5).wait(0.9).looks(Look::Hand(h)).face([5.0 * k, 0.0, 0.0], 0.4).wait(0.7);
    o.fist(h, 0.25, 0.9).wrist(h, [-18.0, 0.0, 0.0], 1.2).shoulder(h, -6.0, 0.0, 1.2).puts(h, A::Hip, [3.0, -4.0, 2.0], P::In, 0.2, 1.4).back([6.0, 0.0, 0.0], 1.3).face([13.0 * k, 0.0, 0.0], 1.2).lamp(0.75, 1.0).looks(Look::To(-s * 30.0, -14.0)).wait(1.9).lamp(1.0, 0.5).eases(0.8);
}
/// Looks at what the one before it does; and does that, a second later, and larger. There is nobody in it.
fn hollow(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let h = if s > 0.0 { R } else { L };
    o.looks(Look::Before).nods(-9.0 * k, 0.6).wait(1.3);
    match o.dice.below(4) {
        // (it looked round)
        0 => { o.looks(Look::To(s * 110.0, 0.0)).back([0.0, s * 28.0, 0.0], 0.8).turns(s * 26.0 * k, 0.7).shoulder(1 - h, 10.0, 12.0, 0.8).round(s * 12.0, 0.9).wait(1.2); }
        // (it reached for something)
        1 => { o.back([10.0, -s * 24.0, s * 6.0], 0.8).shoulder(h, 12.0, 20.0, 0.8).fist(h, 0.0, 0.4).wrist(h, [-34.0, 0.0, 30.0], 0.7).puts(h, A::Sh, [0.06, 0.10, 1.0], P::Up, 0.0, 0.9).pulls(h, 0.7, 0.6).wait(1.0).fist(h, 1.0, 0.6).pulls(h, 0.0, 0.5).wait(0.4); }
        // (it threw itself about)
        2 => for n in 0..4 { let a = if n % 2 == 0 { s } else { -s }; o.back([-4.0, a * 26.0, a * 10.0], 0.55).turns(-a * 14.0 * k, 0.5).throws(0.0, a * 3.0, 0.35).pulls(if a > 0.0 { L } else { R }, 0.7, 0.3).pulls(if a > 0.0 { R } else { L }, 0.0, 0.3).fists(0.9, 0.3).beat(0.62); },
        // (it bowed its head)
        _ => { o.back([19.0, 0.0, 0.0], 1.0).nods(27.0 * k, 0.9).shrugs(-9.0, 0.8).fists(0.0, 0.6).wait(1.4); }
    }
    // (was that it?)
    o.throws(0.0, 0.0, 0.4).pulls(L, 0.0, 0.3).pulls(R, 0.0, 0.3).looks(Look::Before).back([9.0, 0.0, 0.0], 0.9).face([4.0 * k, 0.0, s * 9.0 * k], 0.8).wait(1.3).nods(16.0 * k, 0.9).wait(0.6).eases(1.0);
}
/// As under water: arms and legs drift up, and it looks to where the light would be, a long way over it. Something goes by.
fn fathom(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let (h, g) = if s > 0.0 { (R, L) } else { (L, R) };
    o.breath(0.3, 0.5).looks(Look::To(s * 12.0, 62.0)).face([-19.0 * k, s * 6.0 * k, s * 9.0 * k], 1.1).back([-8.0, s * 6.0, s * 6.0], 1.2).fists(0.02, 0.7).shrugs(10.0, 1.1).legs([6.0, 13.0, 0.0, 20.0], 1.2).leg(h, [9.0, 20.0, 0.0, 12.0], 1.3).toes(L, 18.0, 1.0).toes(R, 18.0, 1.0).wrist(h, [-34.0, 0.0, 10.0], 0.8).wrist(g, [26.0, 0.0, 10.0], 0.8).throws(0.0, s * 0.6, 0.9).arm(h, [52.0, 34.0, 0.0, 26.0], 1.4).arm(g, [36.0, 48.0, 0.0, 34.0], 1.5).beat(1.0);
    o.wrist(h, [30.0, 0.0, 10.0], 0.9).wrist(g, [-34.0, 0.0, 10.0], 0.9).back([-6.0, -s * 5.0, -s * 6.0], 1.1).throws(0.0, -s * 0.6, 0.9).arm(h, [44.0, 46.0, 0.0, 34.0], 1.2).arm(g, [54.0, 30.0, 0.0, 22.0], 1.2).beat(1.0);
    // (that one)
    o.looks(Look::To(-s * 64.0, 20.0)).lids(1.2, 0.3).face([-10.0 * k, -s * 17.0 * k, 0.0], 0.8).beat(0.6).looks(Look::To(s * 30.0, 30.0)).turns(s * 8.0 * k, 1.1).beat(1.0).lips(0.25, 0.3).lids(1.0, 0.3);
    o.throws(0.0, 0.0, 0.5).breath(1.0, 0.5).eases(1.3);
}
/// Its shoulders go round like coupling rods, slowly at first, and then evenly; and stop, to the second.
fn sleeper(o: &mut Own) {
    let (s, k) = (o.way, if o.head() { 0.4 } else { 1.0 });
    o.fists(0.95, 0.3).looks(Look::To(0.0, 4.0)).back([4.0, 0.0, 0.0], 0.4).lamp(1.2, 0.3).beat(0.2);
    let mut long = 0.62f32;
    let mut a = 0.0f32;
    for n in 0..15 {
        // (a quarter of the way round at a time; the one side a quarter ahead of the other)
        a += std::f32::consts::FRAC_PI_2;
        let on = |x: f32| (13.0 * x.sin(), 14.0 * x.cos());
        let ((ul, al), (ur, ar)) = (on(a), on(a + std::f32::consts::FRAC_PI_2));
        o.shoulder(L, ul, al, long).shoulder(R, ur, ar, long).back([4.0, (ar - al) * 0.32, 0.0], long).nods(if n % 2 == 0 { 3.0 } else { 0.0 } * k, long).throws(if n % 2 == 0 { 0.9 } else { -0.5 }, 0.0, long * 0.6).sinks(0.3 + 0.3 * a.sin(), 0.0, long).arm(L, [0.0, al * 1.6, 0.0, 14.0 + ul], long).arm(R, [0.0, ar * 1.6, 0.0, 14.0 + ur], long).beat(long);
        long = (long * 0.84).max(0.24);
    }
    // (on the minute)
    o.throws(0.0, 0.0, 0.12).shoulder(L, 0.0, 0.0, 0.14).shoulder(R, 0.0, 0.0, 0.14).back([-4.0, 0.0, 0.0], 0.2).sinks(0.0, 0.0, 0.15).beat(0.5).looks(Look::To(s * 20.0, 34.0)).nods(-8.0 * k, 0.4).beat(0.9).lamp(1.0, 0.3).nods(4.0 * k, 0.4).beat(0.5).fists(0.5, 0.4).eases(0.5);
}
/// Nothing. And then one heave, that the whole rail hears of; and nothing.
fn basalt(o: &mut Own) {
    let k = if o.head() { 0.45 } else { 1.0 };
    o.breath(0.0, 0.1).beat(1.0).back([15.0, 0.0, 0.0], 1.3).nods(15.0 * k, 1.2).shrugs(8.0, 1.1).fists(1.0, 0.6).legs([0.0, 11.0, 0.0, 22.0], 1.2).sinks(2.2, 0.0, 1.2).beat(1.5);
    for i in [L, R] { o.puts(i, A::Knee, [1.6, 2.0, 1.6], P::In, 1.0, 0.4); }
    o.pulls(L, 1.0, 0.4).pulls(R, 1.0, 0.4).back([-21.0, 0.0, 0.0], 0.5).nods(-15.0 * k, 0.5).shrugs(-9.0, 0.45).legs([0.0, -9.0, 0.0, 4.0], 0.5).sinks(-2.8, 0.0, 0.5).throws(-6.5, 0.0, 0.3).lamp(1.7, 0.25).beat(0.95);
    // (no)
    o.throws(1.5, 0.0, 0.2).pulls(L, 0.0, 0.5).pulls(R, 0.0, 0.5).back([3.0, 0.0, 0.0], 0.9).nods(9.0 * k, 0.9).shrugs(0.0, 0.8).sinks(0.0, 0.0, 0.7).legs([0.0; 4], 0.8).lamp(1.0, 0.9).beat(0.4).throws(0.0, 0.0, 0.4).beat(1.6).fists(0.8, 0.5).breath(1.0, 0.5).eases(0.6);
}
/// Its head thrown back, both fists shaken at the galleries; and then it stands and waits for the shout.
fn gladius(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.5 } else { 1.0 };
    let more = if o.about.you.is_some() { 2 } else { 0 };
    o.back([-15.0, 0.0, 0.0], 0.35).face([-19.0 * k, 0.0, 0.0], 0.35).shoulder(L, 4.0, -13.0, 0.3).shoulder(R, 4.0, -13.0, 0.3).fists(1.0, 0.15).looks(Look::To(s * 24.0, 34.0)).opens(0.8, 0.7, 0.2).lamp(1.4, 0.2);
    for i in [L, R] { o.puts(i, A::Sh, [0.42, 0.58, 0.24], P::In, 1.0, 0.4); }
    o.beat(0.45);
    for n in 0..o.many(4, 6) + more {
        let a = if n % 2 == 0 { 1.0 } else { -1.0 };
        o.wrists([26.0 * a, 0.0, 12.0], 0.10).pulls(L, if a > 0.0 { 0.7 } else { 0.1 }, 0.09).pulls(R, if a > 0.0 { 0.1 } else { 0.7 }, 0.09).turns(a * 9.0 * k, 0.12).back([-15.0, a * 8.0, 0.0], 0.13).throws(0.5, a * 1.6, 0.09).sinks(if a > 0.0 { 0.6 } else { 0.0 }, 0.0, 0.1);
        for i in [L, R] { o.puts(i, A::Sh, [0.42, if (a > 0.0) == (i == L) { 0.70 } else { 0.48 }, 0.24], P::In, 1.0, 0.12); }
        o.beat(0.155);
    }
    // (well?)
    o.throws(0.0, 0.0, 0.15).pulls(L, 0.0, 0.2).pulls(R, 0.0, 0.2).wrists([0.0; 3], 0.2).opens(0.0, 0.3, 0.15).back([-13.0, 0.0, 0.0], 0.2).turns(0.0, 0.2).breath(2.2, 0.2).looks(Look::To(-s * 34.0, 26.0)).beat(1.0).looks(Look::To(s * 40.0, 22.0)).turns(s * 8.0 * k, 0.3).beat(0.9);
    // (they are shouting for the other one)
    o.lamp(0.8, 0.5).back([5.0, 0.0, 0.0], 0.8).nods(9.0 * k, 0.7).shrugs(-4.0, 0.6).fists(0.4, 0.5).breath(1.0, 0.4).drops(L, 0.7).drops(R, 0.7).wait(0.9).lamp(1.0, 0.4).eases(0.6);
}
/// His thumb goes to and fro over an open hand, as over a brow; and he bows his head to each of them that is taken.
fn cinder(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    if o.about.work.is_some() && o.chance(0.45) {
        o.looks(Look::Work).wait(0.8).shrugs(-7.0, 0.8).back([13.0, 0.0, 0.0], 1.3).nods(22.0 * k, 1.2).lids(0.0, 1.0).fists(0.05, 0.6);
        for i in [L, R] { o.puts(i, A::Belly, [if i == L { 0.6 } else { -0.4 }, 0.0, 1.6], P::Me, 0.2, 1.0); }
        o.lips(0.2, 1.0).wait(2.4).lids(1.0, 0.7).eases(1.2);
        return;
    }
    if o.stands() && o.chance(0.5) {
        // (whoever is off has their lids shut)
        o.looks(Look::To(s * 6.0, -40.0)).face([16.0 * k, 0.0, 0.0], 0.8).back([12.0, 0.0, 0.0], 0.9).puts(h, A::Front, [0.2, 0.4, 3.0], P::Down, 0.05, 1.0).wrist(h, [-10.0, 0.0, 0.0], 0.6).wait(1.0).puts(h, A::Front, [0.2, -1.4, 3.0], P::Down, 0.05, 1.3).wait(1.4).eases(1.0);
        return;
    }
    o.looks(Look::Hand(h)).face([11.0 * k, 0.0, s * 7.0 * k], 0.8).puts(h, A::Front, [0.8, 0.4, 1.6], P::Up, 0.1, 0.9).fist(h, 0.12, 0.6).wrist(h, [4.0, 0.0, 52.0], 0.9).lids(0.7, 0.6).wait(0.7);
    for n in 0..o.many(5, 7) { o.thumb(h, if n % 2 == 0 { 0.9 } else { 0.0 }, 0.42).wrist(h, [4.0, if n % 2 == 0 { -9.0 } else { 9.0 }, 52.0], 0.44).beat(0.44); }
    o.lips(0.18, 0.7).fist(h, 0.4, 0.9).wait(0.9).lids(1.0, 0.5).eases(0.9);
}
/// Each of its limbs does what it did on whoever had it before, and one against the other. Then for two seconds all of it is of one mind; and that frightens it.
fn graft(o: &mut Own) {
    let s = o.way;
    let k = if o.head() { 0.45 } else { 1.0 };
    o.looks(Look::Hand(L));
    for n in 0..9 {
        // (the left hand types; the right one stirs; a shoulder works; a foot marches; the head says no)
        let a = n as f32 * 1.25;
        o.fist(L, if n % 2 == 0 { 0.8 } else { 0.2 }, 0.08).puts(L, A::Front, [2.6, if n % 2 == 0 { -1.6 } else { -0.8 }, 1.0], P::Down, 0.4, 0.1).fist(R, 0.7, 0.2).wrist(R, [26.0 * a.cos(), 26.0 * a.sin(), 20.0], 0.24).puts(R, A::Front, [3.0 + 1.6 * a.cos(), 1.0 + 1.4 * a.sin(), 1.4], P::Down, 0.8, 0.24);
        if n % 3 == 0 { let up = if n % 2 == 0 { 14.0 } else { -7.0 }; o.shoulder(L, up, 8.0, 0.4).leg(R, [0.0, if n % 2 == 0 { 15.0 } else { -9.0 }, 0.0, 14.0], 0.4).foot(R, [0.0, if n % 2 == 0 { 2.4 } else { 0.0 }, 0.0, 0.2], 0.3).back([4.0, if n % 2 == 0 { 11.0 } else { -13.0 }, if n % 2 == 0 { -9.0 } else { 7.0 }], 0.45); }
        o.turns(if n % 2 == 0 { 8.0 } else { -8.0 } * k, 0.25).beat(0.25);
        if n == 4 { o.looks(Look::Hand(R)); }
    }
    // (and now all together)
    o.back([-3.0, 0.0, 0.0], 0.2).face([0.0; 3], 0.2).shoulder(L, 0.0, 0.0, 0.2).fists(0.0, 0.15).wrists([10.0, 0.0, 30.0], 0.2).leg(R, [0.0; 4], 0.2).foot(R, [0.0; 4], 0.2).looks(Look::To(0.0, 0.0)).lamp(1.25, 0.1).breath(0.0, 0.1);
    for i in [L, R] { o.puts(i, A::Sh, [0.30, -0.30, 0.60], P::Up, 0.0, 0.25); }
    for a in [1.0f32, -1.0, 1.0] { o.nods(10.0 * a.max(0.0) * k, 0.26).back([-3.0, 0.0, a * 6.0], 0.3).fists(if a > 0.0 { 0.8 } else { 0.0 }, 0.2).beat(0.52); }
    // (who was that?)
    o.lids(1.25, 0.05).lamp(1.6, 0.05).back([-11.0, s * 8.0, 0.0], 0.14).face([-9.0 * k, s * 14.0 * k, 0.0], 0.12).shrugs(13.0, 0.12).fists(1.0, 0.08).throws(-2.4, 0.0, 0.1).looks(Look::To(s * 80.0, 0.0)).beat(0.4).throws(0.0, 0.0, 0.2).looks(Look::To(-s * 80.0, 0.0)).turns(-s * 14.0 * k, 0.15).beat(0.5).lids(1.0, 0.2).lamp(1.0, 0.3).breath(1.8, 0.2).eases(0.6);
}
/// Hefts somebody by the chin, nods at the weight; slaps the frame as one slaps a flank; and laughs, with the shoulders only.
fn knacker(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::You).puts(h, A::Sh, [0.12, 0.02, 0.86], P::Up, 0.45, 0.5).fist(h, 0.4, 0.3).wrist(h, [10.0, 0.0, 70.0], 0.4).face([0.0, 0.0, s * 9.0 * k], 0.4).back([3.0, 0.0, 0.0], 0.4).wait(0.5);
    for _ in 0..2 { o.puts(h, A::Sh, [0.12, 0.12, 0.86], P::Up, 0.45, 0.3).shoulder(h, 8.0, 5.0, 0.3).pulls(h, 0.4, 0.2).beat(0.36).puts(h, A::Sh, [0.12, 0.02, 0.86], P::Up, 0.45, 0.22).shoulder(h, 0.0, 5.0, 0.22).pulls(h, 0.0, 0.2).beat(0.3); }
    o.nod(11.0 * k, 0.5);
    // (good)
    o.puts(h, A::Sh, [0.80, 0.10, 0.44], P::In, 0.0, 0.32).wrist(h, [36.0, 0.0, 40.0], 0.25).fist(h, 0.0, 0.1).back([-3.0, s * 13.0, 0.0], 0.3).beat(0.38).puts(h, A::Sh, [0.42, -0.16, 0.80], P::In, 0.0, 0.10).wrist(h, [-22.0, 0.0, 20.0], 0.08).back([2.0, -s * 7.0, 0.0], 0.12).pulls(h, 0.8, 0.06).throws(0.0, -s * 2.2, 0.06).beat(0.16).pulls(h, 0.0, 0.2).throws(0.0, 0.0, 0.2).beat(0.3);
    o.drops(h, 0.5).smiles(0.9, 0.2).nods(-9.0 * k, 0.3).back([-6.0, 0.0, 0.0], 0.4);
    for n in 0..7 { o.shrugs(if n % 2 == 0 { 12.0 } else { 2.0 }, 0.10).nods(if n % 2 == 0 { -11.0 } else { -7.0 } * k, 0.1).beat(0.125); }
    o.smiles(0.4, 0.4).eases(0.5);
}
/// Comes down with its glass, slowly, from very high; turns the nut with two fingers until one is in it; and waits. When one has looked it takes the leather, and wipes.
fn glassman(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.4 } else { 1.0 };
    o.looks(Look::You).breath(0.0, 0.3).back([34.0, 0.0, 0.0], 2.2).face([-14.0 * k, 0.0, 0.0], 2.0).beat(2.0).puts(h, A::Crown, [1.5, -1.2, 0.4], P::In, 0.7, 1.1).beat(1.1);
    for a in [9.0f32, -6.0, 3.0, 0.0] { o.tilts(s * a * k, 0.5).wrist(h, [0.0, 0.0, a * 3.0], 0.4).beat(0.62); }
    o.drops(h, 1.0).wait(2.4).nods(-20.0 * k, 0.5).wait(1.2);
    // (thank you)
    o.back([8.0, 0.0, 0.0], 1.8).face([12.0 * k, 0.0, 0.0], 1.6).beat(1.3).puts(h, A::Crown, [0.5, -1.6, 1.5], P::Me, 0.2, 0.8).beat(0.8);
    for n in 0..o.many(3, 4) { o.wrist(h, [0.0, 0.0, if n % 2 == 0 { 26.0 } else { -20.0 }], 0.3).beat(0.34); }
    o.breath(1.0, 0.5).eases(1.4);
}
