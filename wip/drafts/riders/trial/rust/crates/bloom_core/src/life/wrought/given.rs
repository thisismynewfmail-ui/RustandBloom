//! It is theirs now, and they have it.
//!
//! What can be carried goes into a bag, and whatever there is no room for lies before their feet. Whoever goes about on another body stands beside them, and goes along. Whoever is on wheels leans there; and
//! of townspeople who are fetching theirs somewhere where nobody sees it, at the kerb before their own door. There is one door for all of them (`Stage::is_given`, `Society::is_handed`), for the counter of
//! the great works as well as for whoever has everything there is.
//!
//! And because one cannot have in a bag what goes about by itself, there is a slip for each of those, that lies in its place wherever things are laid out to be chosen from ([`slip`]).

use super::wares::Way;
use super::*;
use crate::life::drive::{Fleet, Make};
use crate::life::item::PAPER_SHEET;
use crate::life::live::yaw_of;
use crate::life::stage::Stage;
use glam::{Vec2, Vec3};

/// How somebody has got what they were given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    /// in their bag; or there was no room, and it lies there
    Bag,
    Ground,
    /// it stands beside them, on its own feet or on whatever it has for feet
    Beside,
    /// it leans there, on two wheels
    Leans,
}

/// What stands on a slip in the place of its making.
const SLIP: u32 = 0xCA2D;
/// A slip on which it stands, for what is not carried in any bag: out of such a limb, and this good.
pub fn slip(w: &'static Ware, print: u32, grade: u8) -> Stack {
    let k = wares::WARES.iter().position(|x| std::ptr::eq(x, w)).unwrap_or(0) as u32;
    Stack { data: print, q: scales(grade).q, make: Some([SLIP, k, grade as u32]), ..Stack::new(PAPER_SHEET, 1) }
}
/// What stands on a slip, if it is one: which row, out of what limb, how good.
pub fn on_the_slip(s: &Stack) -> Option<(&'static Ware, u32, u8)> {
    let [_, k, grade] = s.make.filter(|m| s.id == PAPER_SHEET && m[0] == SLIP)?;
    Some((wares::WARES.get(k as usize)?, s.data, grade.clamp(1, 5) as u8))
}
/// Is that something that nobody carries about?
pub fn goes_by_itself(w: &Ware) -> bool {
    matches!(w.goes, Goes::Walks(_) | Goes::Rolls(_))
}
/// Is there anybody yet who knows how to be that?
pub fn can_be_had(w: &Ware) -> bool {
    matches!(w.goes, Goes::Rolls(_) | Goes::Walks(_))
}

impl Society {
    /// It is theirs from now on, and is where they are, or there. What there was no room for comes back.
    pub fn is_handed(&mut self, no: u32, shape: u8, to: Id, at: Vec3, yaw: f32) -> Result<(Given, Vec<Stack>), &'static str> {
        if self.too_young(to) {
            return Err(NOT_FOR_YOU);
        }
        let Some((who, goes, way)) = self.page(no).map(|w| (w.who, w.ware().goes, w.ware().way)) else { return Err(refused::NO_SUCH) };
        if who != 0 {
            if let Some(d) = self.p_mut(who).droid.as_deref_mut() { (d.owner, d.price) = (to, None) }
            let now = self.clock.t;
            let t = self.p_mut(who).tie_mut(to, now);
            t.known = t.known.max(0.03);
        }
        match goes {
            Goes::Rolls(_) => {
                self.a_roadster(no, to, at, yaw).ok_or(refused::NO_SUCH)?;
                Ok((Given::Leans, vec![]))
            }
            Goes::Walks(_) => {
                debug_assert!(way == Way::Body);
                // (of the house from now on, like anybody whom somebody has bought; and whoever plays has them behind them at once)
                self.give_android(who, to);
                self.p_mut(who).follows = if to == PLAYER { to } else { 0 };
                self.put_android(who, Berth::Free, at.into());
                Ok((Given::Beside, vec![]))
            }
            _ => {
                let mut left = vec![];
                for s in self.goods_of(no, shape) {
                    let s = Stack { owner: 0, ..s };
                    let bag = &mut self.p_mut(to).bag;
                    if to == PLAYER && bag.slots.len() < crate::life::hands::BAG { bag.slots.resize(crate::life::hands::BAG, None) }
                    left.extend(bag.add(s));
                }
                if let Some(w) = self.page_mut(no) { w.last = (at.into(), to) }
                Ok((if left.is_empty() { Given::Bag } else { Given::Ground }, left))
            }
        }
    }
    /// The same for townspeople whom nobody sees doing it: whatever has wheels is at the kerb before their door.
    pub fn is_fetched_home(&mut self, no: u32, shape: u8, to: Id) -> Result<Given, &'static str> {
        let here = Vec3::from(self.whereabouts(to));
        let (at, yaw) = if self.page(no).is_some_and(|w| w.ware().way == Way::Wheels) { self.a_kerb_for(to).unwrap_or((here, 0.0)) } else { (here, 0.0) };
        let (g, left) = self.is_handed(no, shape, to, at, yaw)?;
        // (whatever there was no room for goes among the goods of the house)
        let home = self.p(to).home.map(|h| (h.town, h.lot));
        for s in left {
            match home.and_then(|l| self.lots.get_mut(&l)) { Some(f) => f.stock.slots.push(Some(s)), None => self.pack.push(s) }
        }
        Ok(g)
    }
    /// A stretch of kerb near where somebody lives that is long enough, and which way one stands there.
    fn a_kerb_for(&mut self, who: Id) -> Option<(Vec3, f32)> {
        let h = self.p(who).home?;
        let land = self.land.clone();
        let e = self.entry((h.town, h.lot));
        let door = Vec2::new(e[0], e[2]);
        let full = self.fleet.about(door, 44.0, 0);
        let long = Make::Roadster.spec().fore();
        let s = self.fleet.roads(&land, h.town).kerbs(door, 40.0).into_iter().find(|s| Fleet::room(&full, s.at, long))?;
        Some((Vec3::new(s.at.x, land.level(s.at.x, s.at.y), s.at.y), yaw_of(Vec3::new(s.dir.x, 0.0, s.dir.y))))
    }
}

impl Stage {
    /// It is handed to somebody who is there to take it: across a counter at `at`, or out of nothing, for whoever has everything there is.
    pub fn is_given(&mut self, no: u32, shape: u8, to: Id, at: Vec3, yaw: f32) -> Result<Given, &'static str> {
        let (g, left) = self.soc.is_handed(no, shape, to, at, yaw)?;
        for s in left { self.drop_at(s, at + Vec3::Y * 0.6, Vec3::ZERO) }
        if g == Given::Beside {
            if let Some(who) = self.soc.soul_of(no) {
                self.put_android(who, Berth::Free, at);
                self.on_stage(who);
            }
        }
        Ok(g)
    }
    /// One of them for whoever has everything there is, out of what stands on a slip: it stands before them.
    pub fn has_one_made(&mut self, w: &'static Ware, print: u32, grade: u8) -> Result<Given, &'static str> {
        let of = of_print(print).unwrap_or((crate::droid::Class::Basic, 3, 7));
        let no = self.soc.one_for_nothing(w.id, of, grade, PLAYER)?;
        let ahead = Vec3::new(self.you.look.x, 0.0, self.you.look.z).normalize_or(Vec3::NEG_Z);
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        // (across one's way, so that one sees whose arms those are)
        self.is_given(no, 0, PLAYER, self.you.pos + ahead * 2.0, yaw_of(side))
    }
}
