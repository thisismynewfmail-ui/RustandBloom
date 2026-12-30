//! The basic humanoids, and the two that the scrap works has put together for itself: one thing after another, each at one speed.

use super::*;
use crate::anim::clip::{A, P};
use crate::anim::own::{Look, Own, L, R};
use Effort::*;

pub(super) const ROWS: &[Habit] = &[
    Habit { id: "prompt", own: prompt, ..AS },
    Habit {
        id: "a86", pace: [0.95, 0.90, 1.0], does: &[(Behind, 0.5), (Hark, 0.6), (Twist, 0.7)], own: a86,
        hangs: Hangs { back: [2.0, 0.0, 0.0], head: [7.0, 0.0, 0.0], fist: [0.0, 0.32], wrist: [[0.0; 3], [-14.0, 0.0, -20.0]], ..EASY },
        eyes: Eyes { hands: 1.5, down: 1.4, secs: [0.7, 2.2], ..SEES },
        walk: [1.0, 0.8, 0.90, 0.70, 0.90], stands: Stands { back: [3.0, 0.0, 0.0], head: [4.0, 0.0, 0.0], arms: [-1.0, 5.0, 26.0, 0.0, 14.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::SeeHand, 0.9, 4.4), (Act::Scan, 1.2, 4.6), (Act::SelfTest, 0.8, 5.2)], blink: [0.8, 1.0, 1.0], dark: Dark { late: [0.0, 0.0, 0.3, 0.5, 1.2], slow: 1.0, back: [-4.0, 0.0, 0.0], head: [-20.0, 0.0, 0.0] }, ..AS
    },
    Habit {
        id: "proto", pace: [1.25, 1.15, 0.8], size: [0.8, 0.9], does: &[(Kick, 1.8), (Brace, 1.6), (Wrench, 0.6)], fear: Fear::Freezes, own: proto,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [9.0, 0.0, 0.0], feet: -14.0, knees: 5.0, ..EASY }, eyes: Eyes { down: 3.0, secs: [1.4, 5.0], ..SEES },
        walk: [2.0, 0.5, 0.72, 0.45, 1.45], stands: Stands { back: [2.0, 0.0, 0.0], head: [6.0, 0.0, 0.0], open: -3.0, arms: [7.0, 6.0, 16.0, -4.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 5.0), (Act::SelfTest, 1.6, 5.2), (Act::Scan, 1.0, 4.6)], dark: Dark { late: [0.6, 0.6, 0.2, 0.0, 0.0], slow: 1.6, back: [-8.0, 0.0, 0.0], head: [-16.0, 0.0, 0.0] }, ..AS
    },
    Habit {
        id: "standard", pace: [0.9, 1.3, 1.0], size: [1.05, 1.0], does: &[(Wrench, 1.3), (Shudder, 0.1), (Slack, 0.5), (Hark, 2.0)], fear: Fear::GoesOn, own: standard,
        hangs: Hangs { back: [-5.0, 0.0, 0.0], head: [-4.0, 0.0, 0.0], fist: [-0.2; 2], ..EASY }, eyes: Eyes { you: 2.0, secs: [1.6, 6.0], ..SEES },
        walk: [1.0, 0.7, 1.12, 1.15, 1.0], stands: Stands { back: [-4.0, 0.0, 0.0], head: [-3.0, 0.0, 0.0], up: -1.0, open: 6.0, arms: [-1.0, 0.0, -3.0, 0.0, -16.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Scan, 2.0, 4.6)], blink: [1.4, 1.0, 1.0], dark: Dark { late: [0.3, 0.4, 0.0, -0.3, 0.0], slow: 0.8, back: [6.0, 0.0, 0.0], head: [6.0, 0.0, 0.0] }, ..AS
    },
    Habit {
        id: "martmate", pace: [0.75, 0.6, 1.3], does: &[(Reach, 2.4), (Crane, 1.8), (Slack, 0.3)], fear: Fear::Pleads, own: martmate,
        hangs: Hangs { back: [2.0, 0.0, 0.0], head: [0.0, 0.0, 8.0], up: [2.0; 2], fist: [-0.25; 2], wrist: [[6.0, 0.0, 34.0]; 2], ..EASY }, eyes: Eyes { you: 3.0, next: 1.8, down: 0.4, secs: [0.6, 2.2], ..SEES },
        walk: [2.0, 2.2, 0.86, 1.2, 0.8], stands: Stands { back: [3.0, 0.0, 0.0], head: [0.0, 0.0, 7.0], arms: [2.0, 12.0, 40.0, 0.0, -12.0], ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.0), (Act::Shelve, 0.7, 3.2), (Act::LookAround, 1.2, 3.6), (Act::Nod, 0.6, 1.1)], blink: [0.6, 1.0, 1.0], dark: Dark { late: [0.0, 0.0, 0.2, 0.1, 1.6], slow: 1.0, back: [0.0, 0.0, 6.0], head: [-22.0, 0.0, 16.0] }, ..AS
    },
    Habit {
        id: "jasper", pace: [1.6, 1.4, 0.7], size: [0.85, 0.7], does: &[(Shudder, 0.2), (Slack, 1.8), (Twist, 0.5), (Kick, 0.5)], fear: Fear::GoesOn, own: jasper,
        hangs: Hangs { back: [8.0, 0.0, 3.0], head: [11.0, 0.0, -5.0], up: [-3.0, -1.0], fist: [0.2, 0.3], ..EASY }, eyes: Eyes { hands: 2.2, down: 1.8, up: 0.6, secs: [2.0, 7.0], ..SEES },
        walk: [2.2, 1.6, 0.78, 0.7, 1.35], stands: Stands { back: [9.0, 0.0, 2.0], head: [3.0, 0.0, -4.0], up: 2.0, open: -4.0, arms: [4.0, 4.0, 14.0, 0.0, 26.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 7.0), (Act::SeeHand, 1.0, 4.4), (Act::Sigh, 0.7, 2.8), (Act::RubNeck, 0.6, 3.6)], blink: [1.2, 2.2, 1.0], dark: Dark { late: [0.4, 0.5, 0.3, 0.4, 0.8], slow: 1.5, back: [4.0, 0.0, -3.0], head: [4.0, 0.0, -6.0] }, ..AS
    },
    Habit {
        id: "t5", pace: [0.8, 1.0, 1.0], does: &[(Brace, 4.0), (Hush, 3.0), (Wrench, 0.6), (Arch, 0.5)], fear: Fear::Freezes, sees_it_coming: true, own: t5,
        hangs: Hangs { back: [-4.0, 0.0, 0.0], head: [-7.0, 0.0, 0.0], up: [5.0; 2], fist: [0.35; 2], knees: 5.0, ..EASY }, eyes: Eyes { work: 1.8, you: 0.8, secs: [0.6, 2.4], ..SEES },
        walk: [1.4, 0.6, 0.80, 0.55, 1.2], stands: Stands { back: [-3.0, 0.0, 0.0], head: [-4.0, 0.0, 0.0], up: 4.0, arms: [5.0, 3.0, 12.0, 0.0, 30.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 5.0), (Act::Scan, 1.6, 4.6), (Act::RubNeck, 0.8, 3.6)], blink: [0.7, 1.0, 2.0], dark: Dark { late: [0.0, 0.0, 0.0, 0.0, 0.0], slow: 0.4, back: [-6.0, 0.0, 10.0], head: [-30.0, 0.0, 22.0] }, ..AS
    },
    Habit {
        id: "m1", pace: [1.0, 2.2, 1.0], size: [0.6, 0.6], does: &[(Wrench, 0.3), (Twist, 0.2), (Kick, 0.0), (Arch, 0.4), (Shudder, 0.0), (Hark, 0.4)], still: 1.0, fear: Fear::Freezes, often: 2.2, own: m1,
        hangs: Hangs { back: [-3.0, 9.0, -4.0], head: [-3.0, -16.0, 6.0], up: [-2.0, 2.0], fist: [-0.4; 2], wrist: [[24.0, 0.0, 14.0], [-16.0, 6.0, 0.0]], feet: 12.0, ..EASY }, eyes: Eyes { you: 0.5, secs: [4.0, 12.0], ..SEES },
        walk: [2.4, 0.3, 1.10, 0.5, 0.4], stands: Stands { back: [-4.0, 7.0, -3.0], head: [-3.0, -12.0, 5.0], open: 8.0, arms: [8.0, 4.0, 26.0, 26.0, -22.0], breath: 0.0, ..UPRIGHT },
        idles: &[(Act::None, 9.0, 10.0), (Act::HandOnHip, 1.4, 8.0)], blink: [20.0, 1.0, 1.0], frame: [2.0, 0.5], dark: Dark { late: [0.8, 0.8, 0.6, 0.8, 0.0], slow: 0.5, back: [-14.0, 0.0, 0.0], head: [-38.0, 0.0, -3.0] }, ..AS
    },
    Habit {
        id: "porter", pace: [1.1, 0.8, 0.9], does: &[(Slack, 0.4), (Wrench, 1.2), (Crane, 0.6)], fear: Fear::GoesOn, own: porter,
        hangs: Hangs { back: [-3.0, 0.0, 0.0], head: [-2.0, 0.0, 0.0], up: [-6.0; 2], fist: [0.6; 2], ..EASY }, eyes: Eyes { you: 1.4, hands: 0.5, secs: [1.6, 5.0], ..SEES },
        walk: [1.6, 0.8, 1.08, 0.22, 1.1], stands: Stands { back: [-3.0, 0.0, 0.0], up: -4.0, open: 5.0, arms: [5.0, 0.0, -3.0, 0.0, 48.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 7.0), (Act::Bow, 0.7, 2.0), (Act::Scan, 1.0, 4.6)], dark: Dark { late: [0.2, 0.2, 0.0, 0.1, 0.4], slow: 1.1, back: [6.0, 0.0, -9.0], head: [0.0, 0.0, -11.0] }, ..AS
    },
    Habit {
        id: "warden", pace: [1.2, 1.4, 0.8], size: [1.1, 0.7], does: &[(Wrench, 1.5), (Behind, 0.2), (Shudder, 0.0), (Reach, 0.1), (Crane, 0.3)], still: 0.5, fear: Fear::Calm, own: warden,
        hangs: Hangs { back: [-4.0, 0.0, 0.0], head: [3.0, 0.0, 0.0], up: [4.0; 2], ahead: -4.0, fist: [0.4; 2], ..EASY }, eyes: Eyes { you: 3.4, next: 1.4, up: 0.2, hands: 0.0, secs: [2.4, 8.0], ..SEES },
        walk: [0.8, 1.6, 0.86, 0.5, 1.6], stands: Stands { back: [-3.0, 0.0, 0.0], head: [3.0, 0.0, 0.0], up: 3.0, open: 7.0, arms: [9.0, 0.0, 4.0, 0.0, 34.0], ..UPRIGHT },
        idles: &[(Act::None, 9.0, 9.0), (Act::Scan, 2.6, 4.6)], blink: [1.8, 1.0, 1.0], dark: Dark { late: [0.5, 0.9, 0.4, 0.9, 0.2], slow: 0.7, back: [-10.0, 0.0, 0.0], head: [-28.0, 0.0, -3.0] }, ..AS
    },
    Habit {
        id: "morse", pace: [1.0, 1.1, 1.0], does: &[(Hark, 2.6), (Crane, 1.6), (Behind, 0.6)], fear: Fear::GoesOn, own: morse,
        hangs: Hangs { back: [-2.0, 0.0, 0.0], head: [-9.0, 0.0, 0.0], fist: [0.1; 2], ..EASY }, eyes: Eyes { up: 3.0, next: 1.6, secs: [1.8, 6.0], ..SEES },
        walk: [1.0, 0.6, 1.0, 0.8, 0.8], stands: Stands { back: [-3.0, 0.0, 0.0], head: [-6.0, 0.0, 0.0], arms: [-2.0, 2.0, 8.0, 0.0, 0.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::Shade, 1.8, 5.0)], blink: [1.6, 1.0, 1.0], dark: Dark { late: [0.2, 0.3, 0.0, 0.3, 1.4], slow: 1.0, back: [0.0, 0.0, 0.0], head: [-34.0, 12.0, 3.0] }, ..AS
    },
    Habit {
        id: "numen", pace: [0.8, 0.8, 1.2], size: [0.8, 0.8], does: &[(Shudder, 1.0), (Hush, 3.0), (Kick, 0.2)], fear: Fear::GoesOn, own: numen,
        hangs: Hangs { back: [0.0, 0.0, 0.0], head: [8.0, 0.0, 0.0], up: [2.0; 2], fist: [0.45, 0.1], wrist: [[0.0; 3], [6.0, 0.0, 46.0]], ..EASY }, eyes: Eyes { hands: 2.6, you: 1.4, secs: [0.8, 2.6], ..SEES },
        walk: [1.0, 0.7, 0.80, 0.4, 0.7], stands: Stands { back: [1.0, 0.0, 0.0], head: [5.0, 0.0, 0.0], arms: [0.0, 16.0, 62.0, 0.0, 10.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 5.0), (Act::CheckNails, 1.0, 3.0), (Act::Scan, 1.2, 4.6)], blink: [0.7, 1.0, 1.0], dark: Dark { late: [0.0, 0.0, 0.4, -0.2, 0.3], slow: 0.9, back: [2.0, 0.0, 0.0], head: [8.0, 0.0, -3.0] }, ..AS
    },
    Habit {
        id: "quire", pace: [1.25, 1.2, 0.8], size: [0.8, 0.8], does: &[(Wrench, 0.4), (Kick, 0.2), (Hark, 1.8), (Curl, 2.0)], fear: Fear::Freezes, own: quire,
        hangs: Hangs { back: [7.0, 0.0, -2.0], head: [15.0, 0.0, 5.0], up: [2.0, 0.0], ahead: 5.0, fist: [-0.1; 2], ..EASY }, eyes: Eyes { hands: 2.0, down: 2.0, up: 0.2, you: 0.7, secs: [1.4, 6.0], ..SEES },
        walk: [1.2, 0.4, 0.88, 0.5, 0.6], stands: Stands { back: [6.0, 0.0, 0.0], head: [10.0, 0.0, 4.0], up: 1.0, open: -7.0, arms: [-1.0, 14.0, 48.0, 0.0, -4.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 7.0), (Act::Read, 2.0, 7.0), (Act::SeeHand, 0.5, 4.4)], dark: Dark { late: [0.2, 0.2, 0.2, 0.0, 0.5], slow: 1.5, back: [8.0, 0.0, 0.0], head: [14.0, -10.0, -3.0] }, ..AS
    },
    Habit {
        id: "franks", pace: [0.75, 0.65, 1.25], does: &[(Reach, 2.6), (Crane, 1.5), (Run, 2.0)], fear: Fear::GoesOn, own: franks,
        hangs: Hangs { back: [5.0, 0.0, 0.0], head: [-3.0, 0.0, 4.0], knees: 4.0, fist: [0.1, 0.35], ..EASY }, eyes: Eyes { you: 1.8, next: 2.4, secs: [0.5, 1.9], ..SEES },
        walk: [1.8, 2.0, 1.12, 1.4, 0.9], stands: Stands { back: [3.0, 0.0, 0.0], head: [-2.0, 0.0, 3.0], arms: [1.0, 8.0, 20.0, 0.0, 6.0], ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.0), (Act::LookAround, 1.6, 3.6), (Act::Shade, 0.6, 3.6), (Act::Tap, 0.6, 2.4)], blink: [0.7, 1.0, 1.0], dark: Dark { late: [0.0, 0.0, 0.7, 0.2, 0.4], slow: 1.1, back: [4.0, -4.0, 0.0], head: [0.0, -14.0, 3.0] }, ..AS
    },
    Habit {
        id: "gurney", pace: [1.5, 1.6, 0.7], size: [0.7, 0.7], does: &[(Wrench, 0.3), (Kick, 0.1), (Twist, 0.4), (Reach, 2.4), (Slack, 1.6)], still: 0.6, fear: Fear::Calm, own: gurney,
        hangs: Hangs { back: [-8.0, 0.0, 0.0], head: [-15.0, 0.0, 0.0], up: [-3.0; 2], fist: [-0.1; 2], ..EASY }, eyes: Eyes { up: 4.0, down: 0.3, next: 1.6, secs: [2.4, 9.0], ..SEES },
        walk: [1.0, 0.3, 0.92, 0.35, 0.9], stands: Stands { back: [-2.0, 0.0, 0.0], head: [2.0, 0.0, 0.0], arms: [0.0, 14.0, 44.0, 0.0, 8.0], ..UPRIGHT },
        idles: &[(Act::None, 7.0, 8.0), (Act::Think, 0.8, 5.0)], blink: [1.4, 1.8, 1.0], frame: [2.4, 0.6], dark: Dark { late: [0.2, 0.2, 0.5, 0.2, 1.0], slow: 1.4, back: [-18.0, 0.0, 0.0], head: [-52.0, 0.0, -3.0] }, ..AS
    },
    Habit {
        id: "colby", pace: [0.85, 0.7, 1.2], size: [1.15, 0.9], does: &[(Twist, 2.2), (Hark, 1.6), (Reach, 1.6)], fear: Fear::Shakes, own: colby,
        hangs: Hangs { back: [0.0, 0.0, 0.0], head: [3.0, 0.0, 6.0], up: [3.0; 2], fist: [-0.2, 0.3], ..EASY }, eyes: Eyes { you: 3.0, secs: [0.8, 3.0], ..SEES },
        walk: [2.6, 1.8, 0.78, 0.5, 1.4], stands: Stands { back: [-1.0, 0.0, 0.0], arms: [8.0, 10.0, 30.0, 0.0, 4.0], ..UPRIGHT },
        idles: &[(Act::None, 4.0, 4.0), (Act::Shrug, 0.9, 1.8), (Act::Wave, 0.7, 2.4)], dark: Dark { late: [0.0, 0.2, 0.0, 0.2, 0.0], slow: 0.7, back: [-4.0, 0.0, 5.0], head: [-6.0, 0.0, 6.0] }, ..AS
    },
    Habit {
        id: "sower", pace: [1.4, 1.1, 0.8], size: [0.9, 1.2], does: &[(Run, 3.0), (Kick, 1.6), (Slack, 1.4), (Behind, 0.5)], fear: Fear::GoesOn, own: sower,
        hangs: Hangs { back: [4.0, 0.0, 0.0], head: [2.0, 0.0, 0.0], fist: [0.25; 2], feet: -10.0, knees: 3.0, ..EASY }, eyes: Eyes { up: 1.6, down: 1.6, secs: [2.0, 6.0], ..SEES },
        walk: [2.4, 1.0, 1.18, 1.1, 1.3], stands: Stands { back: [4.0, 0.0, 0.0], head: [-3.0, 0.0, 0.0], arms: [5.0, 2.0, 10.0, 0.0, 20.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Shade, 1.6, 5.0), (Act::KickDirt, 0.6, 1.6)], blink: [1.2, 1.2, 1.0], dark: Dark { late: [0.9, 0.6, 0.1, 0.3, 0.7], slow: 1.6, back: [2.0, 8.0, 0.0], head: [4.0, 8.0, 0.0] }, ..AS
    },
    Habit {
        id: "rime", pace: [1.1, 1.2, 0.9], size: [0.8, 0.8], does: &[(Shudder, 3.0), (Curl, 2.0), (Reach, 0.4)], fear: Fear::Shakes, own: rime,
        hangs: Hangs { back: [7.0, 0.0, 0.0], head: [14.0, 0.0, 0.0], up: [8.0; 2], ahead: 7.0, fist: [0.5; 2], ..EASY }, eyes: Eyes { down: 2.0, you: 0.7, secs: [1.4, 5.0], ..SEES },
        walk: [1.4, 1.0, 0.76, 0.4, 1.2], stands: Stands { back: [6.0, 0.0, 0.0], head: [8.0, 0.0, 0.0], up: 7.0, open: -8.0, arms: [-3.0, 10.0, 30.0, 0.0, 40.0], ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::WarmHands, 1.6, 4.0), (Act::HugSelf, 1.2, 5.0)], dark: Dark { late: [0.1, 0.1, 0.0, -0.4, 0.2], slow: 1.2, back: [8.0, 0.0, 0.0], head: [16.0, 0.0, -3.0] }, ..AS
    },
    Habit {
        id: "flatpack", pace: [0.8, 0.65, 1.1], size: [0.9, 0.9], does: &[(Shudder, 2.0), (Hush, 3.0), (Behind, 1.6), (Wrench, 0.5)], fear: Fear::Shakes, own: flatpack,
        hangs: Hangs { hips: [0.0, 0.0, 5.0], back: [1.0, 0.0, -5.0], head: [4.0, 0.0, 6.0], up: [4.0, -3.0], fist: [0.1, 0.45], ..EASY }, eyes: Eyes { hands: 3.4, down: 1.4, secs: [0.5, 1.8], ..SEES },
        walk: [3.0, 1.4, 0.82, 0.8, 1.35], stands: Stands { hips: [0.0, 0.0, 3.0], back: [1.0, 0.0, -4.0], head: [3.0, 0.0, 5.0], up: 2.0, arms: [4.0, 6.0, 18.0, 0.0, 18.0], ..UPRIGHT },
        idles: &[(Act::None, 3.0, 3.0), (Act::SelfTest, 1.8, 5.2), (Act::SeeHand, 1.2, 4.4), (Act::WristRound, 0.9, 2.4)], blink: [0.6, 1.0, 2.0], dark: Dark { late: [0.0, 0.0, 0.0, 0.0, 0.5], slow: 0.6, back: [4.0, 0.0, -14.0], head: [6.0, 16.0, -20.0] }, ..AS
    },
    Habit {
        id: "meridian", pace: [0.9, 1.8, 1.0], size: [0.6, 0.6], does: &[(Wrench, 0.3), (Shudder, 0.0), (Slack, 0.1), (Kick, 0.0), (Behind, 0.4), (Crane, 0.4)], still: 0.9, fear: Fear::Calm, own: meridian,
        hangs: Hangs { back: [-3.0, 0.0, 0.0], head: [-3.0, 0.0, 0.0], up: [-4.0; 2], fist: [-0.3; 2], feet: 6.0, ..EASY }, eyes: Eyes { hands: 0.3, up: 0.3, down: 0.2, secs: [3.0, 9.0], ..SEES },
        walk: [0.6, 0.2, 1.16, 0.7, 0.5], stands: Stands { back: [-3.0, 0.0, 0.0], head: [-2.0, 0.0, 0.0], up: -2.0, open: 5.0, arms: [-3.0, 0.0, -2.0, 0.0, -18.0], ..UPRIGHT },
        idles: &[(Act::None, 9.0, 9.0), (Act::Scan, 0.8, 4.6)], blink: [2.0, 0.8, 1.0], frame: [5.0, 0.3], dark: Dark { late: [1.1, 0.8, 0.4, 0.5, 0.0], slow: 1.6, back: [-12.0, 0.0, 0.0], head: [-30.0, 0.0, -3.0] }, ..AS
    },
    // ---- the works' own
    Habit {
        id: "remnant", pace: [1.2, 1.0, 0.8], does: &[(Reach, 2.0), (Shudder, 0.0), (Slack, 0.4)], still: 0.4, fear: Fear::Calm, own: remnant,
        hangs: Hangs { back: [3.0, 0.0, 3.0], head: [3.0, 0.0, 13.0], up: [0.0, 3.0], fist: [0.3; 2], ..EASY }, eyes: Eyes { you: 4.0, hands: 1.0, secs: [2.4, 8.0], ..SEES },
        walk: [1.8, 0.3, 1.0, 0.25, 0.4], stands: Stands { back: [5.0, 0.0, 2.0], head: [2.0, 0.0, 12.0], up: 1.0, arms: [-3.0, 14.0, 60.0, 0.0, 20.0], ..UPRIGHT },
        idles: &[(Act::None, 6.0, 7.0), (Act::Bow, 0.6, 2.0), (Act::SeeHand, 0.8, 4.4)], blink: [2.4, 2.0, 1.0], dark: Dark { late: [0.3, 0.5, 0.5, 0.6, 0.9], slow: 1.7, back: [6.0, 0.0, 8.0], head: [4.0, 10.0, 10.0] }, ..AS
    },
    Habit {
        id: "gleaner", pace: [0.7, 0.6, 1.4], size: [1.1, 1.2], does: &[(Crane, 2.6), (Reach, 2.0), (Pry, 2.0), (Hark, 0.4)], fear: Fear::GoesOn, own: gleaner,
        hangs: Hangs { back: [12.0, 0.0, 0.0], head: [-8.0, 0.0, 0.0], up: [5.0; 2], ahead: 8.0, fist: [0.4; 2], wrist: [[-26.0, 0.0, 0.0]; 2], ..EASY }, eyes: Eyes { down: 2.4, hands: 2.4, next: 2.0, secs: [0.3, 1.0], ..SEES },
        walk: [2.0, 1.2, 0.80, 0.4, 1.0], stands: Stands { back: [14.0, 0.0, 0.0], head: [-6.0, 0.0, 0.0], up: 5.0, open: -9.0, arms: [2.0, 18.0, 66.0, -20.0, 24.0], ..UPRIGHT },
        idles: &[(Act::None, 2.0, 2.4), (Act::SeeHand, 1.6, 4.4), (Act::Scan, 1.4, 4.6)], blink: [0.8, 0.8, 1.0], dark: Dark { late: [0.0, 0.0, 0.2, 0.0, 0.6], slow: 0.8, back: [2.0, 0.0, -5.0], head: [-4.0, -12.0, -11.0] }, ..AS
    },
    Habit {
        id: "notary", pace: [1.4, 1.3, 0.7], size: [0.7, 0.7], does: &[(Wrench, 0.3), (Kick, 0.1), (Reach, 2.4), (Slack, 1.6)], still: 0.5, fear: Fear::Calm, own: notary,
        hangs: Hangs { back: [8.0, 0.0, 0.0], head: [8.0, 0.0, 0.0], fist: [0.4; 2], ..EASY }, eyes: Eyes { you: 2.0, hands: 2.4, secs: [2.0, 6.0], ..SEES },
        walk: [0.8, 0.5, 0.66, 0.3, 1.1], stands: Stands { back: [9.0, 0.0, 0.0], head: [8.0, 0.0, 0.0], up: 3.0, arms: [0.0, 14.0, 52.0, 0.0, 30.0], fidget: 0.7, ..UPRIGHT },
        idles: &[(Act::None, 5.0, 6.0), (Act::Write, 2.4, 6.0), (Act::Think, 1.0, 5.0)], blink: [1.6, 1.8, 1.0], dark: Dark { late: [0.3, 0.3, 0.6, 0.2, 0.6], slow: 1.3, back: [14.0, 0.0, 0.0], head: [18.0, -6.0, 4.0] }, ..AS
    },
];

/// Types: people like to type. There is a keyboard in its chest; and when it has said what it had to it looks at that, and waits.
fn prompt(o: &mut Own) {
    if o.head() {
        // (a cursor)
        for _ in 0..o.many(4, 6) { o.lids(0.0, 0.04).beat(0.5).lids(1.0, 0.04).beat(0.5); }
        return;
    }
    let h = o.hand();
    for i in [L, R] { o.puts(i, A::Heart, [1.6, -1.0, 1.0], P::Me, 0.25, 0.5).fist(i, 0.2, 0.3).wrist(i, [-22.0, 0.0, -10.0], 0.3); }
    o.nods(12.0, 0.4).wait(0.45);
    for _ in 0..o.many(2, 3) {
        for _ in 0..o.many(3, 7) { let i = if o.chance(0.65) { h } else { 1 - h }; o.taps(i, 0.17); }
        o.wait(0.3);
    }
    o.looks(Look::Chest).face([27.0, 0.0, 0.0], 0.4).back([7.0, 0.0, 0.0], 0.4).fists(0.0, 0.3).wait(1.5).eases(0.5);
}
/// Goes along something in four steps, and nods once: that is what it comes to. It is written down.
fn a86(o: &mut Own) {
    let s = o.way;
    let h = if s > 0.0 { R } else { L };
    for n in 0..4 {
        let at = -33.0 + 22.0 * n as f32;
        o.looks(Look::To(s * at, -9.0)).face([4.0, s * at * 0.22, 0.0], 0.18).taps(h, 0.16).wait(0.28);
    }
    o.looks(Look::To(0.0, -2.0)).turns(0.0, 0.2).wait(0.25).nod(16.0, 0.5).wait(0.15);
    // (a stroke under it)
    o.looks(Look::Hand(h)).puts(h, A::Front, [2.6, 0.4, 0.0], P::Down, 0.7, 0.35).fist(h, 0.75, 0.15).wrist(h, [-20.0, 24.0, 0.0], 0.2).wait(0.35).puts(h, A::Front, [-0.6, 0.4, 0.0], P::Down, 0.7, 0.3).wrist(h, [-20.0, -26.0, 0.0], 0.26).wait(0.4);
    if o.fear > 0.25 { o.looks(Look::Chest).nods(24.0, 0.3).wait(0.9); }
    o.eases(0.4);
}
/// A foot feels for the ground, finds none there, and is put back beside the other. On the ground it puts each of them down twice.
fn proto(o: &mut Own) {
    let (s, i) = (o.way, if o.way > 0.0 { R } else { L });
    if o.head() {
        // (one can fall over on a neck as well)
        o.face([6.0, 0.0, 0.0], 0.7).wait(0.8).face([-1.0, 0.0, s * 5.0], 0.6).wait(0.7).face([0.0; 3], 0.4).lids(0.6, 0.2).wait(0.3).lids(1.0, 0.2);
        return;
    }
    if o.stands() {
        for i in [i, 1 - i] {
            for n in 0..2 { o.looks(Look::Feet).nods(14.0, 0.3).foot(i, [0.6, 3.4, 2.2, -0.15], 0.35).sinks(0.6, 0.0, 0.3).wait(0.45).foot(i, [0.4, 0.0, if n == 0 { 1.6 } else { 0.0 }, 0.0], 0.3).wait(0.45); }
        }
        o.nods(0.0, 0.4).looks(Look::You).wait(0.5);
        return;
    }
    o.looks(Look::Feet).face([24.0, s * 6.0, 0.0], 0.5).back([7.0, 0.0, s * 4.0], 0.5).wait(0.5);
    for n in 0..o.many(2, 3) {
        o.leg(i, [3.0 + 2.0 * n as f32, 17.0, 0.0, -4.0], 0.5).toes(i, 24.0, 0.4).wait(0.55).toes(i, -18.0, 0.2).wait(0.3);
    }
    o.leg(i, [0.0; 4], 0.5).toes(i, 0.0, 0.4).fists(0.7, 0.3).wait(0.6).looks(Look::You).face([0.0; 3], 0.4).back([0.0; 3], 0.4).wait(0.6);
}
/// There was a voice: it comes up straight, hands flat, and waits to be told. Nobody tells it. It sinks.
fn standard(o: &mut Own) {
    o.looks(Look::You).back([-13.0, 0.0, 0.0], 0.28).face([-9.0, 0.0, 0.0], 0.28).shoulder(L, 2.0, -9.0, 0.28).shoulder(R, 2.0, -9.0, 0.28).fists(0.0, 0.15).wrists([0.0; 3], 0.2).lids(1.15, 0.1).lamp(1.25, 0.1).breath(0.0, 0.1);
    let h = o.hand();
    if o.stands() && o.chance(0.6) { o.puts(h, A::Brow, [2.4, 0.4, 0.3], P::Down, 0.0, 0.3); }
    o.beat(2.1);
    o.back([9.0, 0.0, 0.0], 1.1).face([19.0, 0.0, 0.0], 1.1).shrugs(-5.0, 1.0).fists(0.3, 0.8).lids(0.75, 0.7).lamp(0.8, 0.8).drops(h, 0.6).breath(1.0, 0.5).wait(1.7).eases(0.7).lids(1.0, 0.4).lamp(1.0, 0.5);
}
/// Is there anything else? The head to one side, both hands open, and a smile that goes out like a lamp. When it is afraid it stays on.
fn martmate(o: &mut Own) {
    let s = o.way;
    o.looks(Look::You).face([2.0, 0.0, s * 19.0], 0.22).back([7.0, 0.0, s * 5.0], 0.25).shrugs(9.0, 0.22).fists(0.0, 0.15).wrists([18.0, 0.0, 72.0], 0.25).smiles(1.0, 0.05).opens(0.35, 0.8, 0.05).lids(1.15, 0.1);
    for i in [L, R] { o.puts(i, A::Sh, [0.52, -0.40, 0.42], P::Up, 0.0, 0.3); }
    o.wait(0.6).nod(6.0, 0.3).wait(0.8);
    if o.fear > 0.3 {
        for n in 0..3 { o.shrugs(if n % 2 == 0 { 12.0 } else { 9.0 }, 0.12).wait(0.35); }
        o.eases(0.5).wait(1.6).smiles(1.0, 0.1);
        return;
    }
    o.smiles(-0.05, 0.05).opens(0.0, 0.3, 0.05).face([13.0, 0.0, 0.0], 0.3).back([5.0, 0.0, 0.0], 0.3).shrugs(-3.0, 0.3).fists(0.35, 0.2).wrists([0.0; 3], 0.2).lids(0.8, 0.2);
    for i in [L, R] { o.drops(i, 0.3); }
    o.wait(1.0).eases(0.4).lids(1.0, 0.2);
}
/// Crumbles earth between a thumb and its fingers, and nods to it, very slowly.
fn jasper(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    if o.head() {
        for _ in 0..3 { o.nods(6.0, 0.9).wait(1.0).nods(-1.0, 0.8).wait(0.9); }
        return;
    }
    o.looks(Look::Hand(h)).puts(h, A::Front, [1.2, -1.4, 1.4], P::Up, 0.6, 0.8).back([5.0, -s * 6.0, 0.0], 0.8).face([9.0, 0.0, -s * 6.0], 0.8).wrist(h, [14.0, 0.0, 48.0], 0.8).fist(h, 0.62, 0.4).wait(0.6);
    for n in 0..o.many(6, 9) {
        o.fingers(h, if n % 2 == 0 { 0.78 } else { 0.5 }, 0.24).thumb(h, if n % 2 == 0 { 0.35 } else { 0.95 }, 0.24).wrist(h, [14.0, 0.0, if n % 2 == 0 { 38.0 } else { 58.0 }], 0.26);
        if n % 3 == 1 { o.nods(18.0, 0.7); } else if n % 3 == 0 { o.nods(8.0, 0.7); }
        o.wait(0.27);
    }
    // (and lets it fall)
    o.fist(h, 0.0, 0.5).wrist(h, [-20.0, 0.0, -20.0], 0.5).looks(Look::Feet).wait(0.9).eases(0.8);
}
/// Makes itself fast a second before it comes; and lets go a second after. When it is afraid it does not let go.
fn t5(o: &mut Own) {
    let (s, long) = (o.way, o.dice.range(1.5, 2.1));
    if o.head() { o.face([-7.0, 0.0, 0.0], 0.15).lids(0.0, 0.08).beat(long).lids(1.2, 0.15).wait(0.3).looks(Look::To(s * 40.0, 0.0)).lids(1.0, 0.3).face([0.0; 3], 0.4).wait(0.6); return; }
    // (as in a seat, with a belt on)
    o.back([-13.0, 0.0, 0.0], 0.16).face([-20.0, 0.0, 0.0], 0.14).shrugs(14.0, 0.16).fists(1.0, 0.1).wrists([24.0, 0.0, 0.0], 0.14).lids(0.0, 0.08).brows(-0.8, 0.1).breath(0.0, 0.1).legs([0.0, 17.0, 0.0, 6.0], 0.18).toes(L, -26.0, 0.16).toes(R, -26.0, 0.16).pulls(L, 0.55, 0.12).pulls(R, 0.55, 0.12).foot(L, [0.8, 0.0, 1.8, 0.0], 0.25);
    for i in [L, R] { o.puts(i, A::Hip, [1.0, -1.0, 3.6], P::Down, 0.9, 0.22); }
    o.beat(long);
    if o.fear > 0.32 { o.wait(1.6); }
    o.eases(0.55).fists(0.2, 0.4).lids(1.2, 0.12).brows(0.3, 0.2).breath(1.6, 0.2).looks(Look::To(-s * 55.0, 0.0)).wait(0.55).looks(Look::To(s * 55.0, 0.0)).wait(0.6).looks(Look::Chest).lids(1.0, 0.3).breath(1.0, 0.4).wait(0.6);
}
/// Stands in a window: one way for a long time, without a blink; and then another, all in one go.
fn m1(o: &mut Own) {
    let mut last = 9;
    o.lids(1.0, 0.05).breath(0.0, 0.05);
    for _ in 0..o.many(2, 3) {
        let mut n = o.dice.below(4);
        if n == last { n = (n + 1) % 4; }
        last = n;
        let s = if n % 2 == 0 { o.way } else { -o.way };
        let (h, k) = if s > 0.0 { (R, L) } else { (L, R) };
        let ways: [[[f32; 3]; 3]; 4] = [[[-5.0, s * 16.0, -s * 9.0], [-4.0, -s * 34.0, s * 9.0], [0.0, 0.0, s * 7.0]], [[-9.0, 0.0, s * 8.0], [-14.0, s * 12.0, 0.0], [0.0, s * 8.0, -s * 6.0]], [[4.0, -s * 18.0, s * 5.0], [7.0, s * 46.0, s * 5.0], [0.0; 3]], [[-7.0, s * 9.0, s * 10.0], [3.0, -s * 20.0, -s * 14.0], [0.0, 0.0, -s * 8.0]]];
        let [back, head, hips] = ways[n];
        o.back(back, 0.3).face(head, 0.26).hips(hips, 0.3).wrist(h, [38.0, 0.0, 52.0], 0.26).wrist(k, [-24.0, -8.0, -16.0], 0.26).fist(h, 0.0, 0.2).fist(k, 0.12, 0.2).shoulder(h, 6.0, 0.0, 0.3).shoulder(k, -6.0, 0.0, 0.3);
        match n {
            0 => { o.puts(h, A::Hip, [0.0; 3], P::In, 0.4, 0.34).puts(k, A::Sh, [0.30, -0.72, 0.30], P::In, 0.1, 0.34); }
            1 => { o.puts(h, A::Sh, [0.62, 0.10, 0.30], P::Out, 0.05, 0.34).drops(k, 0.34); }
            2 => { o.puts(h, A::Chin, [1.0, -1.0, 0.8], P::Me, 0.3, 0.34).puts(k, A::Elbow, [0.0, -1.0, 0.4], P::Up, 0.2, 0.34); }
            _ => { o.puts(h, A::Sh, [0.42, -0.50, 0.46], P::Up, 0.05, 0.34).puts(k, A::Hip, [0.6, -1.6, 0.0], P::In, 0.2, 0.34); }
        }
        let long = o.dice.range(2.4, 3.6);
        o.beat(long);
    }
    o.eases(0.28);
}
/// Weighs one cuff against the other, like two trunks that are to go up at once.
fn porter(o: &mut Own) {
    let s = o.way;
    if o.head() { for n in 0..4 { let s = if n % 2 == 0 { s } else { -s }; o.face([0.0, 0.0, s * 8.0], 0.4).wait(0.75); } o.looks(Look::You).nod(5.0, 0.5); return; }
    o.fists(0.95, 0.2).wrists([-8.0, 0.0, 0.0], 0.3).looks(Look::To(0.0, -4.0));
    for n in 0..o.many(3, 4) {
        let s = if n % 2 == 0 { s } else { -s };
        let i = if s > 0.0 { R } else { L };
        o.back([-3.0, 0.0, s * 15.0], 0.5).hips([0.0, 0.0, -s * 7.0], 0.5).tilts(-s * 9.0, 0.5).shoulder(i, -9.0, 0.0, 0.5).shoulder(1 - i, 12.0, 0.0, 0.5).pulls(i, 0.6, 0.35).pulls(1 - i, 0.0, 0.3).throws(0.0, s * 2.0, 0.45).sinks(0.5, 0.0, 0.3).arm(i, [6.0, 0.0, 0.0, -4.0], 0.4).arm(1 - i, [2.0, 0.0, 0.0, 16.0], 0.4);
        o.wait(0.95).sinks(0.0, 0.0, 0.2);
    }
    // (one can manage)
    o.eases(0.45).looks(Look::You).wait(0.4).nod(9.0, 0.5).fists(0.5, 0.4);
}
/// Turns to whoever comes, all of it at once, as a door does; nods when it has read the number; and shuts again.
fn warden(o: &mut Own) {
    let s = o.way;
    o.looks(Look::You).lids(0.7, 0.2).round(s * 26.0, 0.8).face([2.0, 0.0, 0.0], 0.2).fists(0.8, 0.3).shrugs(4.0, 0.4).hips([0.0, s * 7.0, 0.0], 0.8).back([-5.0, s * 7.0, 0.0], 0.8);
    if o.head() { o.face([0.0, s * 9.0, 0.0], 0.6); }
    o.beat(1.5).nod(12.0, 0.5).beat(0.8);
    o.round(-s * 4.0, 0.7).back([-4.0, 0.0, 0.0], 0.7).hips([0.0; 3], 0.7).face([0.0; 3], 0.6).looks(Look::To(0.0, 0.0)).beat(0.9).lids(1.0, 0.2).eases(0.3);
}
/// Says who it is, in lamps, to whoever is on the other roof; and then it looks up there and waits.
fn morse(o: &mut Own) {
    // (a word, and over)
    let word = *o.dice.pick(&["-.-. --.-", "-- --- .-. ... .", "... --- ...", "--.- - ....", ".- -."]);
    let (s, up, down) = (o.way, if o.head() { 5.0 } else { 14.0 }, if o.head() { 6.0 } else { 15.0 });
    o.looks(Look::To(s * 14.0, 16.0)).face([-up, 0.0, 0.0], 0.4).back([-5.0, 0.0, 0.0], 0.4).lamp(0.12, 0.05).lids(1.1, 0.1).wait(0.35);
    let one = 0.125;
    for c in word.chars() {
        if c == ' ' { o.beat(2.0 * one); continue; }
        o.lamp(1.7, 0.02).fists(0.05, 0.05).beat(if c == '-' { 3.0 * one } else { one }).lamp(0.12, 0.02).fists(0.45, 0.05).beat(one);
    }
    o.beat(0.3).lamp(1.0, 0.3).fists(0.2, 0.3).looks(Look::To(-s * 20.0, 32.0)).face([-up * 1.5, 0.0, 0.0], 0.6).breath(0.0, 0.2).wait(2.4);
    // (no)
    o.breath(1.0, 0.4).nods(down, 0.9).lids(0.7, 0.6).looks(Look::Own).wait(1.0).lids(1.0, 0.4).eases(0.5);
}
/// Pays out: ten coins off the flat of a hand, one nod, and the bell on its head.
fn numen(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    if o.head() { for _ in 0..5 { o.lids(0.35, 0.08).beat(0.18).lids(1.0, 0.08).beat(0.22); } o.wait(0.2).nod(8.0, 0.25).lamp(1.5, 0.05).beat(0.12).lamp(1.0, 0.3).wait(0.4); return; }
    o.looks(Look::Hand(h)).puts(h, A::Front, [1.6, 0.4, 0.8], P::Up, 0.35, 0.4).puts(1 - h, A::Front, [2.4, -1.6, 0.2], P::Up, 0.2, 0.4).fingers(h, 0.35, 0.25).thumb(h, 0.0, 0.2).wrist(h, [8.0, 0.0, 66.0], 0.35).face([10.0, 0.0, -s * 4.0], 0.35).wait(0.35);
    let n = if o.chance(0.8) { 10 } else { 9 };
    for i in 0..n { o.thumb(h, 0.95, 0.10).nods(if i % 2 == 0 { 13.0 } else { 9.0 }, 0.12).beat(0.13).thumb(h, 0.0, 0.10).beat(0.13); }
    if n == 9 { o.shake(9.0, 3, 0.14).wait(0.3).looks(Look::Feet).wait(0.6).thumb(h, 0.95, 0.12).beat(0.2); }
    o.looks(Look::You).fist(h, 0.0, 0.2).wait(0.2).nods(14.0, 0.18).beat(0.22).nods(-7.0, 0.07).lamp(1.35, 0.04).beat(0.16).nods(0.0, 0.3).lamp(1.0, 0.4).wait(0.6).eases(0.4);
}
/// Reads: along a line and back, line after line; and turns the page.
fn quire(o: &mut Own) {
    let (s, h) = (o.way, o.hand());
    let k = if o.head() { 0.4 } else { 1.0 };
    if o.about.warm.is_some_and(|w| w.1 > 0.5) {
        // (whatever is under what stands on its face now can be read against a light: it would rather not)
        o.looks(Look::Feet).face([32.0 * k, s * 40.0 * k, 0.0], 0.4).shrugs(10.0, 0.4).back([9.0, s * 10.0, 0.0], 0.4).wait(2.0).eases(0.7);
        return;
    }
    o.back([6.0, 0.0, 0.0], 0.4).nods(16.0 * k, 0.4);
    for i in [L, R] { o.puts(i, A::Front, [2.6, -0.6, 0.6], P::Up, 0.3, 0.5); }
    for page in 0..2 {
        for _ in 0..o.many(2, 3) {
            for n in 0..4 { let x = -19.0 + 12.0 * n as f32; o.looks(Look::To(x, -20.0)).turns(x * 0.5 * k, 0.14).wait(0.2); }
            // (back to the beginning of the next)
            o.looks(Look::To(-19.0, -21.0)).turns(-9.0 * k, 0.07).beat(0.12);
        }
        if page == 0 { o.fist(h, 0.6, 0.15).thumb(h, 0.8, 0.15).wrist(h, [0.0, 0.0, -34.0], 0.2).wait(0.2).puts(h, A::Front, [-1.8, 1.4, 0.8], P::Me, 0.6, 0.4).wrist(h, [18.0, 0.0, 74.0], 0.45).wait(0.45).fist(h, 0.1, 0.2).puts(h, A::Front, [2.6, -0.6, 0.6], P::Up, 0.3, 0.4).wrist(h, [0.0; 3], 0.35).wait(0.2); }
    }
    o.eases(0.6);
}
/// Is it for you? Half a nod and an open hand to each who goes by. It is not; the hand shuts.
fn franks(o: &mut Own) {
    let s = o.way;
    let h = if s > 0.0 { R } else { L };
    for n in 0..o.many(2, 3) {
        let s = if n % 2 == 0 { s } else { -s };
        let far = o.dice.range(24.0, 58.0);
        o.looks(if n == 0 { Look::You } else { Look::To(s * far, -4.0) }).face([0.0, s * 6.0, s * 5.0], 0.2).back([7.0, s * 6.0, 0.0], 0.28).fist(h, 0.0, 0.18).wrist(h, [22.0, 0.0, 64.0], 0.24).puts(h, A::Sh, [0.26, -0.26, 0.74], P::Up, 0.05, 0.3).shoulder(h, 5.0, 8.0, 0.25).wait(0.3).nod(8.0, 0.32).brows(0.7, 0.1).wait(0.45);
        o.shake(6.0, 2, 0.12).fist(h, 0.8, 0.35).wrist(h, [0.0, 0.0, 0.0], 0.35).puts(h, A::Heart, [0.8, 0.0, 1.4], P::Me, 0.8, 0.35).brows(0.0, 0.2).back([3.0, 0.0, 0.0], 0.3).wait(0.4);
    }
    o.looks(Look::Hand(h)).nods(14.0, 0.4).wait(0.8).eases(0.5);
}
/// Lies back as straight as a board, its eyes on the ceiling, and one hand slowly open, for somebody to hold.
fn gurney(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    if o.head() { o.looks(Look::To(0.0, 60.0)).face([-6.0, 0.0, 0.0], 0.8).lids(0.75, 0.8).wait(2.8).lids(1.0, 0.5).face([0.0; 3], 0.8).wait(0.4); return; }
    o.looks(Look::To(0.0, 78.0)).back([-9.0, 0.0, 0.0], 0.9).face([-16.0, 0.0, 0.0], 0.9).shrugs(-5.0, 0.7).legs([0.0, -6.0, 0.0, -10.0], 0.8).toes(L, 12.0, 0.7).toes(R, 12.0, 0.7).fist(1 - h, 0.15, 0.6).fist(h, 0.55, 0.4).breath(0.5, 0.6).wait(0.9);
    o.fist(h, 0.0, 1.3).wrist(h, [22.0, 0.0, 62.0], 1.3).shoulder(h, 2.0, 5.0, 1.2).arm(h, [24.0, 10.0, 0.0, 12.0], 1.3).wait(2.4);
    if o.about.next[1].is_some() || o.chance(0.4) { o.looks(Look::To(s * 62.0, 0.0)).tilts(s * 6.0, 0.6).wait(1.0); }
    // (nobody has taken it)
    o.fist(h, 0.45, 1.2).wrist(h, [0.0; 3], 1.2).wait(1.0).eases(0.9);
}
/// There is a tin stuck in its third row. It shakes itself, twice, listens whether it has come, and holds out a hand.
fn colby(o: &mut Own) {
    let s = o.way;
    let h = o.hand();
    let k = if o.head() { 0.35 } else { 1.0 };
    for _ in 0..2 {
        for n in 0..4 { let s = if n % 2 == 0 { s } else { -s }; o.back([0.0, s * 15.0, s * 5.0], 0.11).face([2.0, -s * 9.0 * k, 0.0], 0.11).hips([0.0, -s * 6.0, 0.0], 0.11).throws(0.0, s * 2.6, 0.08).pulls(if s > 0.0 { R } else { L }, 0.4, 0.08).beat(0.13); }
        o.back([0.0; 3], 0.12).hips([0.0; 3], 0.12).face([0.0; 3], 0.12).throws(0.0, 0.0, 0.1).pulls(L, 0.0, 0.1).pulls(R, 0.0, 0.1).wait(0.32);
    }
    o.looks(Look::Chest).face([15.0 * k, 0.0, s * 21.0 * k], 0.3).lids(0.8, 0.2).breath(0.0, 0.1).wait(1.1);
    o.looks(Look::You).face([0.0, 0.0, 0.0], 0.25).smiles(0.8, 0.12).lids(1.15, 0.1).breath(1.0, 0.2).fist(h, 0.0, 0.2).wrist(h, [14.0, 0.0, 68.0], 0.3).puts(h, A::Sh, [0.18, -0.34, 0.66], P::Up, 0.05, 0.35).wait(1.2).smiles(0.0, 0.3).nods(8.0 * k, 0.4).fist(h, 0.5, 0.4).wait(0.5).eases(0.5);
}
/// Walks a furrow with its toes, its eyes on the end of it; turns in the hips, and walks back.
fn sower(o: &mut Own) {
    let s = o.way;
    if o.head() { for s in [s, -s] { for n in 0..4 { o.looks(Look::To(s * 30.0, -6.0)).face([if n % 2 == 0 { 2.0 } else { -1.0 }, s * 5.0, if n % 2 == 0 { 3.0 } else { -3.0 }], 0.36).wait(0.42); } } return; }
    for s in [s, -s] {
        o.looks(Look::To(s * 36.0, -5.0)).hips([0.0, s * 13.0, 0.0], 0.5).back([4.0, s * 6.0, 0.0], 0.5).face([0.0, 0.0, 0.0], 0.4).wait(0.3);
        for n in 0..o.many(4, 5) {
            let (a, b) = if n % 2 == 0 { (L, R) } else { (R, L) };
            let q = if n % 2 == 0 { 1.0 } else { -1.0 };
            o.leg(a, [0.0, 15.0, 0.0, 15.0], 0.36).leg(b, [0.0, -9.0, 0.0, 5.0], 0.36).toes(a, -16.0, 0.3).toes(b, 12.0, 0.3).hips([0.0, s * 13.0, q * 4.0], 0.36).throws(0.4 * q, 0.0, 0.3).foot(a, [0.0, 2.6, 0.6, 0.2], 0.2).wait(0.21).foot(a, [0.0; 4], 0.17).wait(0.19);
            // (a handful, every other step)
            if n % 2 == 1 && o.free[R] { o.puts(R, A::Sh, [0.5, -0.4, 0.5], P::Down, 0.1, 0.25); } else { o.puts(R, A::Belly, [1.0, 0.4, 0.8], P::In, 0.7, 0.25); }
        }
    }
    o.eases(0.6);
}
/// Works its fingers warm, its chin well in. By a fire they stand out stiff, and it does not know where to put them.
fn rime(o: &mut Own) {
    let k = if o.head() { 0.4 } else { 1.0 };
    if o.about.warm.is_some_and(|w| w.1 > 0.35) {
        let h = o.dice.below(2);
        o.looks(Look::Hand(h)).fists(0.0, 0.25).wrists([36.0, 0.0, 10.0], 0.3).shrugs(4.0, 0.3).back([-6.0, 0.0, 0.0], 0.4).nods(8.0 * k, 0.3);
        for i in [L, R] { o.puts(i, A::Sh, [0.44, -0.30, 0.46], P::Down, 0.0, 0.4); }
        o.wait(1.4).looks(Look::Fire).wait(0.7).looks(Look::Hand(L)).wait(0.7).looks(Look::Hand(R)).wait(0.8).eases(0.6);
        return;
    }
    o.back([9.0, 0.0, 0.0], 0.4).face([19.0 * k, 0.0, 0.0], 0.4).shoulder(L, 13.0, 12.0, 0.4).shoulder(R, 13.0, 12.0, 0.4).lids(0.7, 0.3).looks(Look::Chest);
    for i in [L, R] { o.puts(i, A::Mouth, [1.2, -2.2, 1.2], P::Me, 0.6, 0.5); }
    o.wait(0.4);
    for n in 0..o.many(5, 7) { o.fists(if n % 2 == 0 { 1.0 } else { 0.05 }, 0.22).wrists([if n % 2 == 0 { -18.0 } else { 14.0 }, 0.0, 0.0], 0.24).wait(0.29); }
    o.opens(0.45, 0.2, 0.15).breath(2.2, 0.1).wait(0.7).opens(0.0, 0.3, 0.2).breath(1.0, 0.4).wait(0.3).lids(1.0, 0.3).eases(0.5);
}
/// Goes over itself, always in the same order, stops at one joint, and turns that a little tighter.
fn flatpack(o: &mut Own) {
    let h = o.hand();
    if o.head() { for (x, y) in [(-26.0, -30.0), (26.0, -30.0), (0.0, -50.0), (0.0, 28.0)] { o.looks(Look::To(x, y)).wait(0.45); } o.face([0.0, 9.0, 0.0], 0.14).wait(0.2).face([0.0, -2.0, 0.0], 0.1).wait(0.3).face([0.0, 9.0, 0.0], 0.14).wait(0.5); return; }
    for at in [Look::Hand(L), Look::Hand(R), Look::Chest, Look::Feet] {
        o.looks(at).nods(if at == Look::Feet { 22.0 } else if at == Look::Chest { 16.0 } else { 0.0 }, 0.2).wait(0.44);
        match at { Look::Hand(i) => { o.fist(i, 0.0, 0.12).wait(0.12).fist(i, 0.4, 0.12); } _ => {} }
    }
    // (there)
    let s = Own::sign(h);
    o.looks(Look::Hand(h)).nods(0.0, 0.2).face([4.0, 0.0, -s * 9.0], 0.25).brows(-0.4, 0.2).puts(h, A::Front, [1.4, 1.0, 1.0], P::Me, 0.5, 0.4).puts(1 - h, A::Front, [0.6, 0.2, 0.4], P::Up, 0.8, 0.4).wait(0.5);
    for _ in 0..o.many(3, 4) { o.wrist(h, [0.0, 0.0, 66.0], 0.22).fist(h, 0.6, 0.15).wait(0.26).wrist(h, [0.0, 0.0, -10.0], 0.12).wait(0.18); }
    o.pulls(h, 0.4, 0.1).fist(h, 0.95, 0.12).wait(0.3).pulls(h, 0.0, 0.2).fist(h, 0.2, 0.2).brows(0.0, 0.3).nod(7.0, 0.35).eases(0.5);
}
/// Hangs plumb. Everything about it is brought to where it ought to be, and stays there; only the line on its face moves.
fn meridian(o: &mut Own) {
    o.looks(Look::To(0.0, 0.0)).back([-4.0, 0.0, 0.0], 0.5).face([-5.0, 0.0, 0.0], 0.5).shoulder(L, -4.0, -6.0, 0.5).shoulder(R, -4.0, -6.0, 0.5).lids(1.0, 0.1).breath(0.0, 0.2);
    // (first the one, and then the other, by the same amount)
    let h = o.hand();
    for i in [h, 1 - h] { o.fist(i, 0.0, 0.18).wrist(i, [6.0, 0.0, 0.0], 0.22).beat(0.34); }
    for i in [h, 1 - h] { o.toes(i, 10.0, 0.25).beat(0.28); }
    o.beat(0.5);
    for (v, w) in [(0.5, 0.7), (-0.45, 0.4), (0.25, 0.9), (0.0, 0.5)] { o.smiles(v, 0.2).opens(0.22 * v.abs(), w, 0.2).beat(0.38); }
    o.beat(1.4).eases(0.5);
}
/// Closes one hand round its own wrist, for the feel of it, and looks at yours.
fn remnant(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.5 } else { 1.0 };
    o.looks(Look::To(-s * 14.0, -20.0)).face([5.0 * k, 0.0, s * 17.0 * k], 0.7).back([6.0, 0.0, s * 4.0], 0.7).smiles(0.55, 0.8).lids(0.8, 0.5);
    o.puts(1 - h, A::Front, [-0.2, 0.0, 0.6], P::Down, 0.3, 0.6).puts(h, A::Front, [-0.6, 1.0, 1.2], P::Down, 0.15, 0.7).fist(h, 0.05, 0.4).wrist(h, [-14.0, 0.0, 30.0], 0.6).wait(0.9);
    o.puts(h, A::Front, [-1.4, 0.2, 0.9], P::In, 0.75, 0.4).fingers(h, 0.35, 0.25).wait(0.3).fingers(h, 0.62, 0.25).thumb(h, 0.8, 0.3).wait(0.35).fist(h, 0.8, 0.3).wait(1.2);
    // (as large as that)
    o.looks(Look::You).tilts(-s * 9.0 * k, 0.8).nod(5.0, 0.6).wait(0.8).smiles(0.2, 0.6).eases(0.8).lids(1.0, 0.4);
}
/// Five eyes go five ways, and all at once meet on one thing; and a hand has it.
fn gleaner(o: &mut Own) {
    let h = o.hand();
    let s = o.way;
    let k = if o.head() { 0.35 } else { 1.0 };
    let (x, y) = (o.dice.range(8.0, 30.0) * s, o.dice.range(-34.0, -12.0));
    for (a, b) in [(-44.0, 10.0), (38.0, -18.0), (-12.0, 30.0), (50.0, 6.0), (-30.0, -34.0)] { let j = o.dice.range(-8.0, 8.0); o.looks(Look::To(s * a + j, b)).face([b * -0.12 * k, s * a * 0.28 * k, s * a * 0.12 * k], 0.12).beat(0.17); }
    o.looks(Look::To(x, y)).face([12.0 * k, x * 0.3 * k, s * 10.0 * k], 0.14).back([14.0, x * 0.3, 0.0], 0.3).shrugs(7.0, 0.2).lids(0.75, 0.1).breath(0.0, 0.1).wait(0.6);
    for n in 0..o.many(2, 3) {
        o.puts(h, A::Sh, [0.10, -0.34, 0.92], P::Down, 0.25, 0.13).fist(h, 0.15, 0.08).wrist(h, [-30.0, 0.0, 0.0], 0.1).pulls(h, 0.35, 0.1).beat(0.17).fingers(h, 0.7, 0.07).thumb(h, 1.0, 0.07).beat(0.12).puts(h, A::Chin, [0.6, -2.6, 2.0], P::Me, 0.8, 0.2).wrist(h, [18.0, 0.0, -34.0], 0.18).pulls(h, 0.0, 0.1);
        o.looks(Look::Hand(h)).wait(if n == 0 { 0.5 } else { 0.35 }).looks(Look::To(x, y)).beat(0.1);
    }
    o.looks(Look::You).face([0.0, 0.0, -s * 12.0 * k], 0.3).lids(1.1, 0.2).breath(1.0, 0.3).wait(0.7).eases(0.5).lids(1.0, 0.2);
}
/// Dips, and strikes off the drop; writes a line across his own chest; holds it away from him to read it; and puts in one comma more.
fn notary(o: &mut Own) {
    let h = o.hand();
    let s = Own::sign(h);
    let k = if o.head() { 0.4 } else { 1.0 };
    o.looks(Look::Hand(h)).face([10.0 * k, s * 8.0 * k, 0.0], 0.6).puts(h, A::Chin, [1.3, -1.0, 1.2], P::Down, 0.8, 0.8).beat(0.8);
    for _ in 0..2 { o.wrist(h, [22.0, 0.0, 0.0], 0.14).beat(0.16).wrist(h, [0.0; 3], 0.16).beat(0.2); }
    for n in 0..o.many(5, 7) { o.puts(h, A::Belly, [-1.6 + 0.6 * n as f32, 1.4, 3.6], P::Down, 0.8, 0.22).turns(s * (-8.0 + 2.6 * n as f32) * k, 0.24).beat(0.28); }
    o.looks(Look::To(0.0, -30.0)).face([-6.0 * k, 0.0, 0.0], 0.9).back([-2.0, 0.0, 0.0], 0.9).lids(0.7, 0.4).lips(0.3, 1.6).wait(1.8);
    o.nods(12.0 * k, 0.3).puts(h, A::Belly, [1.9, 0.9, 3.6], P::Down, 0.8, 0.2).beat(0.3).lids(1.0, 0.3).looks(Look::You).eases(0.9);
}
