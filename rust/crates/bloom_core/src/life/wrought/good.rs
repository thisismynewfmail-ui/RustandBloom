//! What somebody is good for: which thing goes with which model, what a life has taught that a thing can use, and how good a one comes of it.

use crate::droid::Limb;
use crate::life::item::Skill;
use crate::life::person::{Deed, Id, Role};
use crate::life::society::Society;

/// One thing for every model that is sold. (Those that the scrap works puts together for itself go straight into the fire.)
const COLUMNS: [(&str, &str); 22] = [
    ("hound", "standard halberd bronwen mutt"),
    ("burden", "porter colby dorothea pitpony gutterbrush burro parcel"),
    ("scout", "pane bead"),
    ("orderly", "gurney juno plug kidney"),
    ("roadster", "t5 franks kestrel cobalt sleeper"),
    ("doorward", "prompt warden halcyon rosalind clementine binny"),
    ("nightwatch", "seraph dahlia palisade wick topiary"),
    ("journeyman", "flatpack saffron josephine henrietta grout slag"),
    ("wireless", "isolde marigold susannah philippa ottilie samovar sandwich"),
    ("helve", "jasper sower yellowback goliath timberjack basalt"),
    ("stick", "prudence graft"),
    ("lantern", "morse rime vesper ember fathom drain pathlight"),
    ("lodestar", "marlowe verity quire dewey pathfinder"),
    ("valuer", "a86 martmate numen pixel beatrix skimmer tetanus nickel"),
    ("hindsight", "mirage cordelia theodora"),
    ("sidearm", "onyx tabitha gladius"),
    ("longeye", "meridian cleaver"),
    ("shellback", "bollard bulwark hollow wilhelmina"),
    ("backbone", "proto wrecker"),
    ("latchkey", "nyx winifred rosemary millicent tallow"),
    ("stitch", "sable lavinia cinder"),
    ("brolly", "m1 calypso odette brandmeister"),
];

/// What a model is best made into.
pub fn best_for(model: &str) -> Option<&'static str> {
    COLUMNS.iter().find(|c| c.1.split(' ').any(|m| m == model)).map(|c| c.0)
}

/// Whoever can do that is worth more as this.
fn skill(kind: &str) -> Option<Skill> {
    Some(match kind {
        "hound" | "backbone" => Skill::Fight,
        "burden" | "scout" | "roadster" | "nightwatch" | "stick" | "shellback" | "lodestar" => Skill::Endure,
        "orderly" => Skill::Medicine,
        "hindsight" | "latchkey" => Skill::Stealth,
        "doorward" | "lantern" => Skill::Talk,
        "journeyman" | "brolly" => Skill::Craft,
        "stitch" => Skill::Craft,
        "wireless" => Skill::Art,
        "sidearm" | "longeye" => Skill::Aim,
        "helve" => Skill::Build,
        "valuer" => Skill::Trade,
        _ => return None,
    })
}

impl Society {
    /// What of all this somebody's life has taught them, and what the clerk says about it.
    pub fn life_has_taught(&self, id: Id) -> Vec<(&'static str, &'static str)> {
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return vec![] };
        // (what they do now, and what their model was bought for as long as they were somebody's)
        let is = |v: &[Role]| v.contains(&q.role) || q.suited.is_some_and(|r| v.contains(&r));
        let mut out: Vec<(&'static str, &'static str)> = vec![];
        let sold = d.past.iter().filter(|p| p.what == crate::droid::Change::Sold).count();
        if sold >= 2 || sold == 1 && q.home.is_some() {
            out.push(("latchkey", "Two houses, and a key to both. I should say a latchkey."));
        }
        if is(&[Role::Keeper, Role::Trader, Role::Banker, Role::Dealer, Role::Barkeep, Role::Jeweller]) {
            out.push(("valuer", "Years at a till. I should say a valuer."));
        }
        if is(&[Role::Medic, Role::Nurse, Role::Apothecary]) {
            out.extend([("orderly", "A sick-room. Then I should say an orderly."), ("stitch", "A sick-room. That means stitches.")]);
        }
        if is(&[Role::Guard, Role::Captain, Role::Soldier, Role::Gladiator]) {
            out.extend([("hound", "The watch. I should say a hound."), ("nightwatch", "The watch. The nights will be nothing new."), ("hindsight", "The watch. That kind looks round without being told."), ("sidearm", "The watch. Then it is known what one is for.")]);
        }
        if is(&[Role::Courier, Role::Porter]) {
            out.extend([("roadster", "Errands. All the streets are known already."), ("burden", "Parcels. It is the same, only more of them.")]);
        }
        if is(&[Role::Servant, Role::Clerk, Role::Scribe, Role::Librarian, Role::Waiter]) {
            out.push(("doorward", "A front hall. Best left in one."));
        }
        if is(&[Role::Smith, Role::Carpenter, Role::Potter, Role::Glazier, Role::Engineer, Role::Mechanic, Role::Builder, Role::Mason, Role::Shipwright, Role::Labourer, Role::Miner, Role::Woodcutter]) {
            out.extend([("journeyman", "A trade. It would be a pity about the hands."), ("helve", "A trade. That is a good arm.")]);
        }
        if is(&[Role::Tailor, Role::Weaver]) {
            out.push(("stitch", "Sewn for a living. Look at the thumb."));
        }
        if is(&[Role::Sailor, Role::Explorer, Role::Hunter, Role::Fisher, Role::Herder]) {
            out.extend([("scout", "Out of doors, all of it. Then she had better have air."), ("lodestar", "Found the way before, and will again."), ("longeye", "Used to looking a long way.")]);
        }
        if is(&[Role::Minstrel, Role::Actor, Role::Reporter]) {
            out.push(("wireless", "A voice. There is always somebody who wants one in the room."));
        }
        if q.rota.as_ref().is_some_and(|r| r.from >= 19.0 || r.to > 25.0) || is(&[Role::Dancer, Role::Dealer]) {
            out.push(("lantern", "Nights. A lantern, then."));
        }
        // (whoever has carried or held somebody)
        if is(&[Role::Nurse, Role::Caretaker]) || q.memory.iter().any(|m| m.by == id && matches!(m.act, Deed::Saved | Deed::Healed)) {
            out.extend([("stick", "Has held somebody up before."), ("brolly", "Has held somebody. It does not wear off.")]);
        }
        if d.all().any(|(_, l)| l.mended > 0 || l.holes > 0) {
            out.extend([("shellback", "Knocked about, and mended. That is just what one wants."), ("backbone", "Knocked about. The back is always the last to go.")]);
        }
        out
    }
    /// What the clerk would make of somebody, and why.
    pub fn clerk_would_say(&self, id: Id) -> (&'static str, &'static str) {
        let v = self.life_has_taught(id);
        let model = self.p(id).droid.as_deref().and_then(|d| best_for(d.model().id));
        // (what goes with the model as well as with the life comes first)
        v.iter().find(|q| Some(q.0) == model).or(v.first()).copied().unwrap_or(("shellback", "There is always the back."))
    }
    /// How well a thing goes with somebody, 0.35 .. 1: what the model was drawn for, what the life has taught, and the best of what they can do.
    pub fn suits(&self, id: Id, kind: &str) -> f32 {
        let q = self.p(id);
        let model = q.droid.as_deref().map_or("", |d| d.model().id);
        let life = self.life_has_taught(id).iter().any(|t| t.0 == kind);
        let does = skill(kind).map_or(0.0, |s| q.skill(s).clamp(0.0, 1.0));
        fits(model, kind) + 0.20 * life as u8 as f32 + 0.15 * does
    }
}

/// How well a thing goes with a part that is nobody's: the half that the model has to say.
pub fn fits(model: &str, kind: &str) -> f32 {
    0.35 + if best_for(model) == Some(kind) { 0.30 } else { 0.0 }
}

/// How good a thing comes out, 1 to 5.
pub fn grade(parts: &[Limb], suits: f32, fear: f32, clamp: bool, times: u8) -> u8 {
    let mean = if parts.is_empty() { 3.0 } else { parts.iter().map(|l| l.grade as f32).sum::<f32>() / parts.len() as f32 };
    // whoever was very much afraid holds on well; whoever did not know what was going on does not hold on at all
    let fear = if fear > 0.6 { 1.0 } else if fear < 0.2 { -1.0 } else { 0.0 };
    (0.6 * mean + 2.4 * suits + fear - clamp as u8 as f32 - times as f32).round().clamp(1.0, 5.0) as u8
}

#[cfg(test)]
mod tests {
    use super::super::wares::{ware, WARES};
    use super::*;
    use crate::droid::book;
    use crate::droid::{Class, Seat};

    #[test]
    fn there_is_one_thing_for_every_model_that_is_sold() {
        for c in Class::ALL {
            for (_, m) in book::sold(c) {
                let k = best_for(m.id).unwrap_or_else(|| panic!("nobody has thought of what comes of {}", m.id));
                assert!(ware(k).is_some());
                assert_eq!(COLUMNS.iter().flat_map(|c| c.1.split(' ')).filter(|x| *x == m.id).count(), 1, "{}", m.id);
            }
        }
        for (kind, models) in COLUMNS {
            assert!(ware(kind).is_some(), "{kind}");
            assert!(models.split(' ').all(|m| book::by_id(m).is_some_and(|(c, i)| book::sold(c).any(|s| s.0 == i))), "{kind}: {models}");
        }
        assert_eq!(WARES.len(), COLUMNS.len() + 1, "all of them, and a post with hours");
    }
    #[test]
    fn a_good_arm_makes_a_better_thing_and_a_clamp_a_worse_one() {
        let arm = |g| Limb { grade: g, ..Limb::new(Class::Labor, 0, Seat::ArmR, 5) };
        let s = fits("yellowback", "helve");
        let (good, bad) = (grade(&[arm(5)], s, 0.4, false, 0), grade(&[arm(1)], s, 0.4, false, 0));
        assert!(good > bad, "{good} {bad}");
        assert_eq!(grade(&[arm(5)], s, 0.4, true, 0) + 1, good);
        assert_eq!(grade(&[arm(5)], s, 0.4, false, 2) + 2, good);
        assert!(grade(&[arm(3)], s, 0.9, false, 0) > grade(&[arm(3)], s, 0.1, false, 0));
        assert!((1..=5).contains(&grade(&[], 0.35, 0.0, true, 9)) && grade(&[arm(5)], 1.0, 1.0, false, 0) == 5);
        assert!(fits("yellowback", "helve") > fits("yellowback", "lantern"));
    }
}
