//! What the things say and do that came with the androids: how one handles them, what one hears of it, what somebody
//! notices who looks at a heap for longer than is good for them, and what is wanted this week, and at what price.
//!
//! Who is in a rack or a lamp, and what becomes of parts, is not here. These are the pieces of furniture themselves
//! (`world/goods/fitter.rs`, `limbs.rs`, `heads.rs`), as `handle`, `closely` and `pen` ask about any others.

use super::pen::{Page, Paper};
use super::society::Society;
use crate::anim::Act;
use super::works::{resale, GIVES};
use crate::civ::arch::RECYCLER;
use crate::droid::{book, Class, Limb, Lump, Seat};
use crate::rng::{hash, Rng};
use crate::world::props::{p, Prop};

/// What the body does with it, and for how many seconds, where that is not what one would think.
pub(super) fn gesture(k: u16) -> Option<(Act, f32)> {
    Some(match k {
        p::CONVEYOR | p::CLIMBING_BELT | p::PAINT_BOOTH | p::GANTRY | p::CHARGING_POST | p::PLINTH | p::CELL_RACK => (Act::Operate, 3.0),
        p::STRAPPED_RIG => (Act::Fidget, 6.0),
        p::OIL_PUMP => (Act::Milk, 8.0),
        p::SOLDER_IRON | p::OPEN_HAND => (Act::Sew, 10.0),
        p::CRUSHER => (Act::Place, 2.0),
        p::PART_HEAP | p::PART_BLANKET => (Act::Gather, 6.0),
        p::DOOR_NICHE | p::HEAD_KIOSK => (Act::Explain, 5.0),
        p::WAKING_FRAME | p::DIAGNOSTIC_FRAME | p::HEAD_CRADLE => (Act::Operate, 14.0),
        p::WORKS_DESK => (Act::Operate, 6.0),
        _ => return None,
    })
}

/// What one hears of it, likewise.
pub(super) fn sound(k: u16) -> Option<&'static str> {
    Some(match k {
        p::CONVEYOR | p::CLIMBING_BELT | p::GANTRY | p::PAINT_BOOTH | p::ASSEMBLY_BENCH | p::DIAGNOSTIC_FRAME | p::WAKING_FRAME | p::PLINTH => "servo",
        p::CRUSHER | p::PART_HEAP | p::PART_BIN | p::HEAD_HEAP | p::SCRAP_BALE | p::ARM_RACK | p::LEG_RACK => "metal",
        p::HUNG_TRUNK | p::HUNG_LIMBS | p::TRUNK_RAIL | p::STRAPPED_RIG => "chain",
        p::HEAD_CRADLE | p::HEAD_TILL | p::HEAD_KIOSK | p::HEAD_SIGNAL | p::HEAD_LAMP | p::CELL_RACK => "click",
        p::OIL_PUMP => "pour",
        p::WORKS_DESK => "click",
        p::PEG_FRAME => "metal",
        p::BELONGINGS => "cloth",
        p::FORTUNE_BOX => "ding",
        _ => return None,
    })
}

/// Has it a switch, and does it stay as it was left? A belt that has been stopped stays stopped until somebody wonders why.
pub(super) fn switched(k: u16) -> bool {
    matches!(k, p::CONVEYOR | p::CLIMBING_BELT | p::GANTRY | p::PAINT_BOOTH | p::CHARGING_POST | p::PLINTH)
}

/// What somebody sees who looks for longer than they had meant to.
pub(super) fn looked_at(q: &Prop) -> Option<String> {
    let mut r = Rng::new(q.seed as u64 ^ 0xF177);
    let v: &[&str] = match q.kind {
        p::HEAD_HEAP => &[
            "You count to nine. The ninth has its eyes on you, and a lamp in them that comes and goes. Then it does not come.",
            "They have been thrown, and still most of them lie with their faces outward. There is a ring of clean floor round it, a hand's breadth wide.",
            "One of them has lipstick on. It has been put on lately, and with care, by somebody else.",
            "Somewhere at the bottom something says a number, waits, and says it again.",
        ],
        p::SCRAP_BALE => &[
            "Forty kilos, says the tag, and under that: mixed. A hand sticks out at the side as far as the wrist. It is a left one.",
            "You find a knee in it, and then you find all the others.",
            "It is tied with wire, and the wire has been tied in a bow.",
        ],
        p::HUNG_TRUNK => &[
            "It turns until its back is to you. There is a label in the small of it: do not drop.",
            "The sockets are packed with newspaper. You can read the weather for a day in March.",
            "Something in the chest of it is still going round, very slowly, like a fan in a room somebody has left.",
        ],
        p::HUNG_LIMBS => &[
            "They all turn a little, and not all the same way. One of the hands is making a fist, a finger at a time. It takes most of a minute.",
            "Each has a tag at the wrist, with a name on it. They are the names of the people who made them, you hope.",
            "They are hung up by size, like spoons.",
        ],
        _ => return None,
    };
    Some(r.pick(v).to_string())
}

/// Why a town should have one of the two houses, in the words of whoever stands up and says it.
pub(super) fn reason(a: u16, beds: u32) -> Option<&'static str> {
    use crate::civ::arch::{kin, ANDROID_FACTORY, RECYCLER};
    Some(match (kin(a), beds % 2) {
        (ANDROID_FACTORY, 0) => "there are more of them every year, and nobody within a day's walk who can put one right",
        (ANDROID_FACTORY, _) => "one has to send away for a knee, and wait, and they stand about on the other one",
        (RECYCLER, 0) => "they are lying about behind the houses, and some of them are still talking",
        (RECYCLER, _) => "there is good metal in the ditch, and children playing with the hands",
        _ => return None,
    })
}

/// What a yard is short of this week, as the board by the gate has it. The same for everybody who reads it before
/// Monday; and it is so: whoever brings one of these gets that for it (`Society::short_of`, `gives_for`). A board that hangs where
/// there is no yard says what they would like to have in the next town.
pub(super) fn wanted(s: &Society, q: &Prop) -> Page {
    let week = (s.clock.t / (7.0 * crate::time::DAY)).floor() as i64;
    let mut r = Rng::new(hash(q.seed as u64, &[week, 0xB0A2]));
    let yard = s.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).filter(|l| s.lots.get(l).is_some_and(|f| f.trade == RECYCLER));
    let short = match yard {
        Some(l) => s.short_of(l),
        None => [Seat::ArmL, Seat::LegR, Seat::ArmR, Seat::Torso, Seat::LegL].into_iter().enumerate().filter_map(|(n, seat)| {
            let class = [Class::Basic, Class::Basic, Class::Fembot, Class::Nandroid, Class::Labor, Class::Misc][r.below(6)];
            (n < 2 || !r.chance(0.42)).then_some((seat, class, 2 + r.below(3) as u8))
        }).collect(),
    };
    let mut lines = vec![];
    for (seat, class, grade) in short {
        let model = book::pick(class, q.culture, &mut r);
        let l = Limb { grade, ..Limb::new(class, model, seat, r.next_u64() as u32) };
        let x = Lump::from(l);
        // (what is given here is a good deal less than what is asked at the other end of the same counter)
        let give = yard.map_or(resale(&l) * GIVES, |y| s.gives_for(y, &x)).round().max(1.0);
        let much = r.pick(if seat.arm() { &["", ", with the hand", ", any number", ", today"] } else { &["", "", ", any number", ", today"] });
        lines.push(format!("{}, or better{much}: {give:.0} {}", capital(&l.label()), if give == 1.0 { "coin" } else { "coins" }));
    }
    let last = r.pick(&[
        "Hands by the dozen. Bring the screws.",
        "Heads only switched off. If it asks you not to, come back when it has stopped asking.",
        "We do not ask where it is from. Do not tell us.",
        "Nothing that is still on somebody.",
        "Paid by the kilo from forty kilos up, whoever it was.",
        "Whoever has lost one of these may look through the bins until six.",
        "Not wanted: left feet. We have enough left feet.",
    ]);
    let head = if q.culture == 3 { "BUYING" } else { "WANTED, for ready money" };
    Page { paper: Paper::Prices, title: "The wanted-parts board".into(), text: format!("{head}\n\n{}\n\n{last}", lines.join("\n")), when: s.clock.t, ..Default::default() }
}
/// What it costs to give somebody up in a particular way, as it hangs beside the scales (`mill::desk::BOARD`), and what has been written under it by hand since Monday.
pub(super) fn prices(s: &Society, q: &Prop) -> Page {
    let week = (s.clock.t / (7.0 * crate::time::DAY)).floor() as i64;
    let mut r = Rng::new(hash(q.seed as u64, &[week, 0x9A1C]));
    let list: Vec<String> = super::mill::desk::BOARD.iter().map(|b| format!("{}: {:.0} {}", b.1, b.2, if b.2 == 1.0 { "coin" } else { "coins" })).collect();
    let last = r.pick(&[
        "It is not necessary to say goodbye. Most do not.",
        "Please do not call after them. It holds up the lane.",
        "The scales have been tested. So has the clerk.",
        "What is in their pockets is ours. You may ask for it at the shop.",
        "If you have changed your mind, say so before the curtain.",
        "Nobody under age, not even to look.",
    ]);
    let head = if q.culture == 3 { "BY THE KILO, WHOEVER IT IS" } else { "WE PAY BY THE KILO" };
    Page { paper: Paper::Prices, title: "The list of prices".into(), text: format!("{head}\n\nOn request, and against payment:\n{}\n\n{last}", list.join("\n")), when: s.clock.t, ..Default::default() }
}
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::world::props::{Use, DEFS};

    /// There is something to be read on the board, it is about parts there are, and it is another board next week.
    #[test]
    fn the_board_says_what_a_yard_is_short_of() {
        let mut s = world(5);
        let q = |seed: u32, culture: u8| Prop { id: 9, kind: p::WANTED_BOARD, pos: [40.0, 70.0, 40.0], yaw: 0.0, culture, tier: 1, seed, fill: 1.0, owner: 0 };
        let mut seen = std::collections::HashSet::new();
        for seed in 0..40u32 {
            let g = wanted(&s, &q(seed * 71, 2 + (seed % 2) as u8));
            assert!(g.text.contains("coin") && g.text.lines().count() >= 5, "{}", g.text);
            assert!(crate::civ::phrase::whole(&g.text), "{}", g.text);
            seen.insert(g.text);
        }
        assert!(seen.len() > 35);
        let one = wanted(&s, &q(3, 2));
        assert_eq!(one, wanted(&s, &q(3, 2)));
        s.clock.t += 8.0 * crate::time::DAY;
        assert!(wanted(&s, &q(3, 2)).text != one.text, "nobody has touched it for a week");
        eprintln!("{}\n----\n{}", one.text, wanted(&s, &q(4, 3)).text);
    }

    /// A town that is older than either of the two houses asks for both of them, and can say why.
    #[test]
    fn an_old_town_asks_for_both_of_them() {
        use crate::civ::{arch::kin, own::machina, style::{KURO, METRO}};
        let s = world(5);
        let mut n = 0;
        for (ti, t) in s.land.towns.iter().enumerate().filter(|(ti, t)| matches!(t.culture, METRO | KURO) && s.mortals(*ti).count() >= 60) {
            let two = machina::both(t.culture);
            for (li, _) in t.lots.iter().enumerate().filter(|l| two.contains(&l.1.order.arch)) {
                s.land.gone.lock().insert((ti as u16, li as u16));
            }
            let v = s.wants(ti);
            for a in two {
                let at = v.iter().position(|w| w.arch == a).unwrap_or_else(|| panic!("{} does not miss its {}", s.land.history.places[ti].name, crate::civ::arch::ARCHES[a as usize].name));
                assert!(at < v.len() / 3 + 4, "it is the {at}th thing they want, of {}", v.len());
                assert_eq!(Some(v[at].why.as_str()), [0, 1].into_iter().filter_map(|k| reason(kin(a), k)).find(|r| *r == v[at].why));
            }
            n += 1;
        }
        assert!(n > 0);
    }

    /// What there is to be seen of the parts nobody wants is about the thing one is looking at, and there is more than one of it.
    #[test]
    fn whoever_looks_closely_sees_something() {
        for k in [p::HEAD_HEAP, p::SCRAP_BALE, p::HUNG_TRUNK, p::HUNG_LIMBS] {
            assert!(matches!(DEFS[k as usize].what, Use::Dread(_)), "{}", DEFS[k as usize].name);
            let v: std::collections::HashSet<_> = (0..40).filter_map(|seed| looked_at(&Prop { id: 1, kind: k, pos: [0.0; 3], yaw: 0.0, culture: 3, tier: 0, seed: seed * 991, fill: 1.0, owner: 0 })).collect();
            assert!(v.len() >= 3);
        }
        assert!((0..DEFS.len() as u16).filter(|k| switched(*k)).all(|k| sound(k).is_some() || gesture(k).is_some()));
    }
}
