//! Everything comes apart.
//!
//! Whoever keeps at a thing has it in pieces in the end, with nothing but their fists if need be: a washing line, a wardrobe, a
//! marble bust, a cart. How long it holds out goes by what it is made of and how much of that there is, and both are read off
//! its own faces (`props::model`): there is no second table that could be wrong about it. What it was made of lies about
//! afterwards, with whatever was in it; what stood on it falls, and whoever sat on it is on their feet.
//!
//! A single blow is `Stage::knock` (`handle.rs`): a cup is gone with that, a ball goes down the street, and some lamps bleed.
//! Blocks have their own figures (`Stage::toughness`, `Stage::smash` in `hands.rs`).

use super::hands::*;
use super::handle::rest_on;
use super::item::*;
use super::person::{Id, PLAYER};
use super::space;
use super::stage::*;
use crate::rng::Rng;
use crate::world::block::*;
use crate::world::chunk::Reader;
use crate::world::props::{self, p, Prop, Use, AWAY};
use crate::world::tex;
use glam::Vec3;

/// What things are made of, as far as whoever hits them can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stuff { Wood, Metal, Stone, Clay, Glass, Cloth, Hide, Paper, Straw, Wax, Works, Plastic, Flesh, Earth, Leaf, Soft }

impl Stuff {
    /// How long a square metre of it holds out against bare hands, in seconds.
    fn holds(self) -> f32 {
        match self {
            Stuff::Stone => 1.2,
            Stuff::Metal => 1.0,
            Stuff::Wood => 0.55,
            Stuff::Flesh => 0.5,
            Stuff::Works => 0.4,
            Stuff::Plastic | Stuff::Clay | Stuff::Hide => 0.3,
            Stuff::Straw | Stuff::Earth => 0.18,
            Stuff::Cloth | Stuff::Glass => 0.12,
            Stuff::Wax | Stuff::Paper => 0.06,
            Stuff::Leaf | Stuff::Soft => 0.03,
        }
    }
    /// What one hears, and what the splinters look like (`TINTS` in `godot/scripts/fx.gd`).
    pub fn sound(self) -> &'static str {
        match self {
            Stuff::Wood | Stuff::Straw | Stuff::Wax | Stuff::Plastic => "wood",
            Stuff::Metal | Stuff::Works => "metal",
            Stuff::Stone => "stone",
            Stuff::Glass | Stuff::Clay => "glass",
            Stuff::Cloth | Stuff::Hide | Stuff::Paper => "cloth",
            Stuff::Flesh | Stuff::Soft => "flesh",
            Stuff::Earth => "soil",
            Stuff::Leaf => "leaves",
        }
    }
    /// How much sooner it gives to what is in the hand.
    fn gives(self, tool: Option<&Stack>) -> f32 {
        let Some(s) = tool else { return 1.0 };
        let good = match s.def().kind {
            What::Use(Tool::Axe | Tool::Saw) => matches!(self, Stuff::Wood | Stuff::Straw | Stuff::Plastic | Stuff::Leaf),
            What::Use(Tool::Pick | Tool::Hammer) => matches!(self, Stuff::Stone | Stuff::Metal | Stuff::Clay | Stuff::Glass | Stuff::Works | Stuff::Plastic),
            What::Use(Tool::Shears | Tool::Sickle) => matches!(self, Stuff::Cloth | Stuff::Hide | Stuff::Paper | Stuff::Straw | Stuff::Leaf),
            What::Use(Tool::Shovel | Tool::Hoe) => self == Stuff::Earth,
            // (anything with some weight to it is better than nothing)
            What::Weapon(_) => return 1.6,
            _ => false,
        };
        if good { 7.0 - s.q as f32 * 0.6 } else { 1.0 }
    }
}

/// What is a texture a picture of?
pub fn stuff(texture: &str) -> Option<Stuff> {
    let t = texture;
    let any = |v: &[&str]| v.contains(&t);
    let on = |v: &[&str]| v.iter().any(|k| t.starts_with(k));
    let has = |v: &[&str]| v.iter().any(|k| t.contains(k));
    Some(if on(&["bio_"]) || any(&["hide", "meat", "skull", "crust", "crumb", "cooked", "fish"]) {
        if any(&["crust", "crumb", "cooked", "fish", "meat"]) { Stuff::Soft } else if t == "hide" { Stuff::Hide } else { Stuff::Flesh }
    } else if on(&["fruit_", "veg_"]) || any(&["cake", "cheese", "coffee", "tea", "beer", "wine", "milk", "water", "ichor", "lava", "peel", "steam", "fire", "ember", "holo"]) {
        Stuff::Soft
    } else if on(&["glass", "crystal", "lamp_", "ore_ruby", "ore_sapphire"]) || any(&["ice", "packed_ice"]) {
        Stuff::Glass
    } else if any(&["screen", "oled", "circuit", "dial", "burner", "reel", "police_blue"]) || on(&["neon_"]) {
        Stuff::Works
    } else if any(&["iron", "steel", "steel_dark", "brushed", "tread_plate", "wrought", "rust_plate", "rust_heavy", "copper", "verdigris", "brass", "gold", "grate", "bars", "vent", "pipes", "tin", "chain", "coin", "sluice", "hazard", "roof_copper", "roof_gold", "clock", "engraved"]) || on(&["corrugated", "cladding"]) {
        Stuff::Metal
    } else if on(&["greeble_"]) {
        // (pressed so hard that nobody can say what it was)
        Stuff::Metal
    } else if t == "wrought" {
        Stuff::Metal
    } else if has(&["porcelain", "terracotta", "ceramic", "delft", "zellige", "crackle", "clay"]) {
        Stuff::Clay
    } else if on(&["cloth", "awning", "carpet", "gingham", "velvet", "damask", "ticking", "sackcloth", "patchwork", "knit", "wool", "fleece", "plume", "kilim", "medallion", "tapestry", "hanging", "sampler"]) {
        Stuff::Cloth
    } else if any(&["leather", "fur"]) {
        Stuff::Hide
    } else if any(&["rubber", "plastic"]) || on(&["plaster"]) {
        // (on a thing it is paint, over whatever is cheapest)
        Stuff::Plastic
    } else if on(&["art_", "scroll_", "ledger_", "bill_", "crayon_", "sketch_", "scrawl_"]) || any(&["paper", "books", "map", "menu", "sign", "label", "stave", "saint", "seachart", "playbill", "poster_neon", "shoji"]) {
        Stuff::Paper
    } else if any(&["hay", "thatch", "rush", "rope", "wicker", "tatami", "cork", "hair", "dry_grass"]) {
        Stuff::Straw
    } else if t == "wax" {
        Stuff::Wax
    } else if any(&["dirt", "coarse_dirt", "mud", "farmland", "path_top", "sand", "red_sand", "gravel", "snow", "grass_top", "grass_side"]) {
        Stuff::Earth
    } else if on(&["leaves_", "wheat_", "leafcrop_", "corn_", "vinecrop_", "mushroom_"]) || any(&["moss", "short_grass", "tall_grass", "fern", "reed", "dead_bush", "lavender", "poppy", "daisy", "cornflower", "tulip", "sunflower", "goldenrod", "berry_bush", "vine", "lily", "sapling", "hedge", "flower_box"]) {
        Stuff::Leaf
    } else if has(&["planks", "_log", "door_", "panel_oak", "panel_dark", "wainscot"]) || on(&["frame_", "lacquer"]) || any(&["beam", "parquet", "roof_wood", "log_top", "dark_top", "barrel", "crate", "piano", "keys", "inlay", "red_lacquer", "goban", "panel_white"]) {
        Stuff::Wood
    } else if has(&["stone", "brick", "marble", "granite", "basalt", "chalk", "cobble", "slate", "concrete", "asphalt", "paver", "tile", "terrazzo", "mosaic", "obsidian", "salt"]) || on(&["ore_", "roof_", "gothic", "column", "curb", "plaza", "crosswalk", "tactile", "tram_rail"]) {
        Stuff::Stone
    } else {
        return None;
    })
}

/// How many square metres of what there are to a thing, the most first, and the picture on the most of each.
pub fn made_of(q: &Prop) -> Vec<(Stuff, f32, &'static str)> {
    let mut by: Vec<(Stuff, f32, Vec<(u16, f32)>)> = vec![];
    let name: Vec<&'static str> = tex::names().collect();
    for f in props::model(q.kind, q.culture, q.tier, q.seed, q.fill.max(0.0)) {
        let of = stuff(name[f.layer as usize]).unwrap_or(Stuff::Wood);
        let a = ((f.p[1] - f.p[0]).cross(f.p[2] - f.p[0]).length() + (f.p[2] - f.p[0]).cross(f.p[3] - f.p[0]).length()) * 0.5 / 1024.0;
        let k = by.iter().position(|x| x.0 == of).unwrap_or_else(|| { by.push((of, 0.0, vec![])); by.len() - 1 });
        by[k].1 += a;
        match by[k].2.iter_mut().find(|x| x.0 == f.layer) {
            Some(x) => x.1 += a,
            None => by[k].2.push((f.layer, a)),
        }
    }
    by.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    by.into_iter().map(|(s, a, v)| (s, a, v.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or("", |x| name[x.0 as usize]))).collect()
}

/// The boards somebody could still get out of it.
fn boards(texture: &str) -> u16 {
    [("birch", BIRCH), ("spruce", SPRUCE), ("dark", DARK_OAK), ("cherry", CHERRY), ("teak", TEAK), ("grey", GREY_WOOD)].iter().find(|x| texture.starts_with(x.0) || texture.ends_with(x.0)).map_or(OAK, |x| x.1)
}

/// What is left of it that anybody would pick up.
pub fn salvage(q: &Prop, r: &mut Rng) -> Vec<Stack> {
    let mut v: Vec<Stack> = vec![];
    let mut some = |id: u16, n: f32, most: u16| {
        let n = (n.max(0.0).round() as u16).min(most);
        if n > 0 { v.push(Stack::new(id, n)) }
    };
    for (s, a, t) in made_of(q) {
        match s {
            Stuff::Wood if a > 2.4 => some(boards(t), a / 2.4 - 0.5, 4),
            Stuff::Wood => some(STICK, a / 0.45, 4),
            Stuff::Metal => some(SCRAP, a / 0.8, 5),
            Stuff::Stone => some(COBBLE, a / 2.2 - 0.3, 3),
            Stuff::Cloth => some(CLOTH, a / 1.3, 4),
            Stuff::Hide => some(LEATHER, a / 1.8, 3),
            Stuff::Paper => some(PAPER_SHEET, a / 0.35, 5),
            Stuff::Straw => some(THREAD, a / 0.9, 3),
            Stuff::Wax => some(WAX, a / 0.05, 2),
            Stuff::Plastic if t == "rubber" => some(RUBBER, a / 0.6, 3),
            Stuff::Works => some(WIRE, a / 0.25, 3),
            Stuff::Flesh => some(BONE, a / 0.6, 4),
            _ => {}
        }
    }
    if q.def().tags.contains(&"odd") {
        v.insert(0, Stack::new(if r.chance(0.5) { AMBER } else { MARROW }, 1));
    }
    // (nobody grows rich by breaking up chairs)
    let most = (q.def().value * 0.6).max(4.0);
    let mut worth = 0.0;
    v.retain_mut(|s| {
        while s.n > 0 && worth + s.value() * s.n as f32 > most && !matches!(s.id, AMBER | MARROW) { s.n -= 1 }
        worth += s.value() * s.n as f32;
        s.n > 0
    });
    v
}

impl Stage {
    /// Seconds until it gives, with what is in the hand. Nothing for what does not come apart: people, animals, the air.
    pub fn holds_out(&self, a: &Aim, tool: Option<&Stack>) -> Option<f32> {
        let me = self.soc.p(PLAYER);
        let arm = (0.75 + 0.5 * me.muscle) * (1.0 + 0.3 * me.skill(Skill::Build));
        let t = match a {
            Aim::Block { state, .. } => return Some(self.toughness(*state, tool)),
            Aim::Prop { prop: q, .. } if q.kind == p::BLOSSOM => 0.12,
            Aim::Prop { prop: q, .. } => (0.3 + made_of(q).iter().map(|(s, a, _)| s.holds() * a / s.gives(tool)).sum::<f32>()).min(14.0) / arm,
            Aim::Wheels { id, .. } => {
                let v = self.soc.fleet.get(*id)?;
                let of = if v.spec().power == super::drive::Power::Legs { Stuff::Metal } else { Stuff::Wood };
                (v.spec().mass / 45.0).clamp(1.5, 16.0) / of.gives(tool) / arm
            }
            _ => return None,
        };
        Some(if self.god { 0.04 } else { t.max(0.08) })
    }

    /// What a blow at it sounds like.
    pub fn rings(&self, a: &Aim) -> &'static str {
        match a {
            Aim::Block { state, .. } => dig_sound(*state),
            Aim::Prop { prop, .. } if prop.kind == p::BLOSSOM => "leaves",
            Aim::Prop { prop, .. } => made_of(prop).first().map_or("wood", |x| x.0.sound()),
            Aim::Wheels { id, .. } => if self.soc.fleet.get(*id).is_some_and(|v| v.spec().power == super::drive::Power::Legs) { "metal" } else { "wood" },
            _ => "swish",
        }
    }

    /// It has given. False if there was nothing there any more.
    pub fn undo(&mut self, a: &Aim) -> bool {
        match a {
            Aim::Block { cell, .. } => self.smash(*cell, PLAYER, true),
            Aim::Prop { prop, .. } => self.wreck(prop),
            Aim::Wheels { id, .. } => self.wreck_wheels(*id),
            _ => false,
        }
    }

    /// Furniture, goods, whatever hangs on a wall: in pieces, by the player.
    pub fn wreck(&mut self, q: &Prop) -> bool {
        let mut r = Rng::new(q.seed as u64 ^ (q.id as u64) << 20).fork("pieces");
        if q.kind == p::BLOSSOM {
            let at = Vec3::from(q.pos);
            let Some(s) = self.cut(q.id) else { return false };
            self.events.push(Event::Sound { name: "leaves", at, loud: 0.5 });
            self.drop_at(s, at + Vec3::Y * 0.3, Vec3::Y * 1.6);
            return true;
        }
        let owner = self.whose(q);
        let (cx, cz) = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        let Some(q) = self.lift_prop(q.id, cx, cz) else { return false };
        let b = space::prop_box(&q);
        let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
        let mid = (lo + hi) * 0.5;
        let of = made_of(&q);
        // the loudest of it, and a second voice where there is enough of something else
        for (k, (s, a, _)) in of.iter().take(2).enumerate() {
            if k == 0 || *a > 0.5 {
                self.events.push(Event::Sound { name: s.sound(), at: mid, loud: if k == 0 { 0.9 } else { 0.5 } });
            }
        }
        if matches!(q.def().what, Use::Drink(..) | Use::Pail | Use::Spout) && q.fill > 0.1 {
            self.events.push(Event::Sound { name: "splash", at: mid, loud: 0.3 });
        }
        if q.def().tags.contains(&"odd") {
            // it was never only a lamp
            let dir = (self.you.eye - mid).normalize_or(Vec3::Y);
            self.events.push(Event::Blood { at: mid, dir, amount: 0.9 });
            self.events.push(Event::Sound { name: "scream", at: mid, loud: 0.5 });
        }
        self.noises.push(Noise { at: mid, loud: 12.0, by: PLAYER, dire: false, plea: Plea::None });
        // whatever was in it
        let c = (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32);
        let mut out: Vec<Stack> = if matches!(q.def().what, Use::Store(_)) { self.chests.remove(&c).map_or(vec![], |b| b.slots.into_iter().flatten().collect()) } else { vec![] };
        out.extend(salvage(&q, &mut r));
        for s in out {
            let at = Vec3::new(r.range(lo.x, hi.x) * 0.7 + mid.x * 0.3, mid.y.min(lo.y + 1.0), r.range(lo.z, hi.z) * 0.7 + mid.z * 0.3);
            self.drop_at(s, at, Vec3::new(r.range(-1.0, 1.0), r.range(1.2, 2.4), r.range(-1.0, 1.0)));
        }
        self.tumble(&q, &mut r);
        // whoever sat on it, or lay in it
        for i in 0..self.live.len() {
            let on = self.live[i].as_ref().is_some_and(|a| a.anchored && a.ride.is_none() && a.pos.x > lo.x - 0.15 && a.pos.x < hi.x + 0.15 && a.pos.z > lo.z - 0.15 && a.pos.z < hi.z + 0.15 && a.pos.y > lo.y - 0.3 && a.pos.y < hi.y + 0.3);
            if !on {
                continue;
            }
            let Some(mut a) = self.live[i].take() else { continue };
            self.dismount(&mut a);
            a.plan.clear();
            a.feel("surprise", 0.9);
            a.feel("anger", 0.3);
            self.utter(&mut a, PLAYER, &super::talk::Topic::Shock);
            self.live[i] = Some(a);
        }
        self.me().mood.anger *= 0.8;
        if owner != 0 {
            self.caught(owner, q.def().value);
        }
        true
    }

    /// What stood on a thing that is gone comes down, and some of it does not survive that.
    fn tumble(&mut self, was: &Prop, r: &mut Rng) {
        let store = self.store.clone();
        let b = space::prop_box(was);
        let mut near: Vec<Prop> = vec![];
        for cx in ((b[0] - 1.0).floor() as i32) >> 5..=((b[3] + 1.0).floor() as i32) >> 5 {
            for cz in ((b[2] - 1.0).floor() as i32) >> 5..=((b[5] + 1.0).floor() as i32) >> 5 {
                if let Some(c) = store.col(cx, cz) {
                    near.extend(c.read().props.iter().filter(|x| x.fill > AWAY && x.pos[0] > b[0] - 1.0 && x.pos[0] < b[3] + 1.0 && x.pos[2] > b[2] - 1.0 && x.pos[2] < b[5] + 1.0).cloned());
                }
            }
        }
        near.sort_by_key(|x| x.id);
        let bears = |t: &Prop, x: &Prop| rest_on(t, x.pos.into(), 0.0).is_some_and(|s| (s - Vec3::from(x.pos)).length() < 0.09);
        let loose: Vec<Prop> = near.iter().filter(|x| x.id != was.id && (bears(was, x) || x.def().carry && x.pos[1] > b[1] + 0.12 && x.pos[1] < b[4] + 0.06 && x.pos[0] > b[0] && x.pos[0] < b[3] && x.pos[2] > b[2] && x.pos[2] < b[5])).filter(|x| !near.iter().any(|t| t.id != x.id && bears(t, x))).cloned().collect();
        let mut rd = Reader::new(&store);
        for x in loose {
            let (h, _) = space::footing(&mut rd, x.pos[0], x.pos[1], x.pos[2]);
            let falls = x.pos[1] - h;
            if falls < 0.05 {
                continue;
            }
            let Some(x) = self.lift_prop(x.id, (x.pos[0].floor() as i32) >> 5, (x.pos[2].floor() as i32) >> 5) else { continue };
            if props::brittle(x.kind) && falls > 0.3 && r.chance(0.7) {
                self.events.push(Event::Sound { name: "glass", at: Vec3::new(x.pos[0], h, x.pos[2]), loud: 0.6 });
                continue;
            }
            self.stand_prop(Prop { pos: [x.pos[0], h, x.pos[2]], yaw: x.yaw + r.range(-0.8, 0.8), ..x });
        }
    }

    /// A cart, a boat or a bicycle, with whoever is on it and whatever is in it.
    fn wreck_wheels(&mut self, id: u32) -> bool {
        let Some(v) = self.soc.fleet.get(id) else { return false };
        let (at, spec, owner, legs) = (v.pos + Vec3::Y * 0.6, v.spec(), v.owner, v.spec().power == super::drive::Power::Legs);
        let crew: Vec<Id> = v.crew.iter().copied().filter(|i| *i > PLAYER).collect();
        for who in crew {
            let Some(i) = self.at.get(&who).copied() else { continue };
            let Some(mut a) = self.live[i].take() else { continue };
            self.alight(&mut a);
            a.plan.clear();
            a.feel("surprise", 0.9);
            a.feel("anger", 0.5);
            self.utter(&mut a, PLAYER, &super::talk::Topic::Shock);
            self.live[i] = Some(a);
        }
        self.events.push(Event::Sound { name: if legs { "metal" } else { "wood" }, at, loud: 1.0 });
        self.noises.push(Noise { at, loud: 14.0, by: PLAYER, dire: false, plea: Plea::None });
        let mut r = self.rng.fork("wheels");
        let bag = self.soc.fleet.get_mut(id).map(|v| std::mem::take(&mut v.cargo));
        let n = (spec.mass / 80.0).clamp(1.0, 8.0) as u16;
        let left = if legs { vec![Stack::new(SCRAP, n)] } else { vec![Stack::new(OAK, n), Stack::new(SCRAP, (n / 3).max(1))] };
        for s in bag.into_iter().flat_map(|b| b.slots).flatten().chain(left) {
            self.drop_at(s, at, Vec3::new(r.range(-1.2, 1.2), r.range(1.2, 2.4), r.range(-1.2, 1.2)));
        }
        self.stir(id);
        // (whatever pulled it is free to go)
        self.herd.iter_mut().filter(|b| b.hitch == id).for_each(|b| b.hitch = 0);
        self.soc.fleet.scrap(id);
        if owner > PLAYER {
            self.caught(owner, spec.price);
        }
        true
    }

    /// The shape of what is aimed at, for whoever draws its edges or the cracks in it: where it stands, and its faces in metres
    /// from there, each with the way it looks.
    pub fn shell(&self, a: &Aim) -> Option<(Vec3, Vec<([Vec3; 4], Vec3)>)> {
        match a {
            Aim::Block { cell, state, .. } => {
                let at = Vec3::new(cell.0 as f32, cell.1 as f32, cell.2 as f32);
                // (what grows has no faces to crack)
                if matches!(fast()[id(*state) as usize].kind, Kind::Plant | Kind::Crop | Kind::Vine | Kind::Leaves) {
                    return None;
                }
                if fast()[id(*state) as usize].kind == Kind::Model {
                    let (yaw, q) = crate::world::mesh::stands_so(*state);
                    let mid = Vec3::new(0.5, 0.0, 0.5);
                    return Some((at, q.iter().map(|f| (f.p.map(|v| mid + yaw * (v / 32.0)), yaw * f.n)).collect()));
                }
                let mut out = vec![];
                for b in self.shape_of(*cell, *state) {
                    let (lo, hi) = (Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
                    let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
                    for (n, r, u) in [
                        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y), (Vec3::Z, Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Z, Vec3::Y),
                        (Vec3::X, Vec3::NEG_Z, Vec3::Y), (Vec3::Y, Vec3::NEG_X, Vec3::Z), (Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z),
                    ] {
                        let (o, r, u) = (c + n * h, r * h, u * h);
                        out.push(([o - r + u, o - r - u, o + r - u, o + r + u], n));
                    }
                }
                Some((at, out))
            }
            Aim::Prop { prop: q, .. } => {
                let yaw = glam::Quat::from_rotation_y(q.yaw);
                let v = props::posed(q.kind, q.culture, q.tier, q.seed, q.fill);
                Some((q.pos.into(), v.iter().map(|f| (f.p.map(|v| yaw * (v / 32.0)), yaw * f.n)).collect()))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::stage::{Stage, You};
    use super::*;
    use crate::world::props::DEFS;

    fn stage() -> Stage {
        let mut st = Stage::new(world(5), floor());
        let p = st.soc.p_mut(PLAYER);
        (p.died, p.muscle) = (None, 0.4);
        st.you = You { pos: Vec3::new(2.0, 64.0, 2.0), eye: Vec3::new(2.0, 65.6, 2.0), here: true, ..Default::default() };
        st
    }
    fn aim(st: &Stage, id: u32) -> Aim {
        let c = st.store.col(0, 0).expect("here");
        let q = c.read().props.iter().find(|q| q.id == id).cloned().expect("it stands there");
        Aim::Prop { at: Vec3::from(q.pos) + Vec3::Y * 0.2, prop: Box::new(q), dist: 1.0 }
    }
    fn put(st: &mut Stage, kind: u16, culture: u8, tier: u8, at: [f32; 3]) -> u32 {
        st.next_prop += 1;
        let id = st.next_prop;
        assert!(st.stand_prop(Prop { id, kind, pos: at, yaw: 0.0, culture, tier, seed: 3, fill: 1.0, owner: 0 }));
        id
    }

    /// Every sort of thing there is, as every people has it: it gives to bare hands in a time one has patience for, it is gone, and
    /// it is made of something that somebody has thought of.
    #[test]
    fn everything_comes_apart() {
        let mut st = stage();
        let name: Vec<&str> = tex::names().collect();
        let mut strange = std::collections::BTreeSet::new();
        let (mut n, mut long, mut left) = (0, (0.0f32, ""), 0);
        for (k, d) in DEFS.iter().enumerate() {
            if super::super::drive::is_vehicle(k as u16) || k as u16 == p::BLOSSOM {
                continue;
            }
            for c in (0..10u8).filter(|c| d.who >> c & 1 == 1).step_by(3) {
                for f in props::model(k as u16, c, d.tier.0, 3, 1.0) {
                    if stuff(name[f.layer as usize]).is_none() {
                        strange.insert(name[f.layer as usize]);
                    }
                }
            }
            let c = d.who.trailing_zeros() as u8;
            let id = put(&mut st, k as u16, c, d.tier.1, [4.5, 64.0, 4.5]);
            let a = aim(&st, id);
            let t = st.holds_out(&a, None).unwrap_or_else(|| panic!("{} cannot be broken", d.name));
            assert!((0.05..=16.0).contains(&t), "{}: {t} s", d.name);
            if t > long.0 { long = (t, d.name) }
            let was = st.things.len();
            assert!(st.undo(&a), "{} is still there", d.name);
            assert!(!st.store.col(0, 0).expect("here").read().props.iter().any(|q| q.id == id), "{} is still there", d.name);
            left += (st.things.len() > was) as usize;
            n += 1;
            st.things.clear();
            st.events.clear();
            st.noises.clear();
        }
        eprintln!("{n} sorts of things, {left} of them leave something; the {} holds out longest: {:.1} s", long.1, long.0);
        assert!(strange.is_empty(), "made of what? {strange:?}");
        assert!(n > 550 && left * 2 > n);
    }

    /// The washing line: hit once it only rattles, and whoever keeps at it has it down.
    #[test]
    fn the_washing_line() {
        let mut st = stage();
        let id = put(&mut st, p::LAUNDRY, 0, 1, [4.5, 64.0, 4.5]);
        let a = aim(&st, id);
        st.knock(&a);
        let a = aim(&st, id);
        let t = st.holds_out(&a, None).expect("it can be broken");
        assert!(t < 5.0, "{t} s");
        assert!(st.undo(&a) && !st.things.is_empty(), "it leaves its posts, or its washing");
        // with an axe it is sooner over
        let id = put(&mut st, p::WARDROBE, 0, 2, [4.5, 64.0, 4.5]);
        let a = aim(&st, id);
        let (bare, axe) = (st.holds_out(&a, None).expect("s"), st.holds_out(&a, Some(&Stack::new(AXE, 1))).expect("s"));
        assert!(axe * 2.0 < bare && st.holds_out(&a, Some(&Stack::new(SHOVEL, 1))).expect("s") == bare, "{axe} against {bare}");
        assert!(st.holds_out(&Aim::None, None).is_none() && st.holds_out(&Aim::Thing { id: 1, dist: 1.0 }, None).is_none());
    }

    /// The table goes, and the cups on it are on the floor, or in pieces there; a picture on the wall behind it hangs where it hung.
    #[test]
    fn what_stood_on_it() {
        let mut st = stage();
        let table = put(&mut st, p::TABLE, 0, 2, [4.5, 64.0, 4.5]);
        let (h, _) = props::top(p::TABLE, 0, 2).expect("a table has a top");
        let cups: Vec<u32> = (0..4).map(|k| put(&mut st, p::BOOK, 0, 2, [4.2 + k as f32 * 0.2, 64.0 + h, 4.5])).collect();
        let other = put(&mut st, p::PAINTING, 0, 2, [4.5, 65.6, 4.9]);
        let a = aim(&st, table);
        assert!(st.undo(&a));
        let c = st.store.col(0, 0).expect("here");
        let c = c.read();
        for id in cups {
            let q = c.props.iter().find(|q| q.id == id).expect("a book does not break");
            assert!((q.pos[1] - 64.0).abs() < 0.05, "it hangs in the air at {}", q.pos[1]);
        }
        assert!(c.props.iter().any(|q| q.id == other && (q.pos[1] - 65.6).abs() < 0.01));
    }

    /// A panel comes off the wall as a panel, and goes back as it was. In a corner there are two of them, and two is what comes off.
    #[test]
    fn a_panel_stays_a_panel() {
        let mut st = stage();
        // two walls, and a corner between them
        for y in 64..67 {
            for (x, z) in [(3, 7), (4, 7), (5, 7), (6, 7), (6, 8), (6, 9)] {
                space::put(&st.store, x, y, z, STONE);
            }
        }
        let c = (5, 64, 8);
        space::put(&st.store, c.0, c.1, c.2, crate::world::block::st(PANEL_OAK, shape::PLATE + N as u16));
        assert!(st.smash(c, PLAYER, true) && st.store.get(c.0, c.1, c.2) == Some(AIR));
        let s = st.things.pop().expect("it lies there").stack;
        assert!(s.id == PANEL_OAK && s.cut == SHEET && s.n == 1 && s.name() == "oak panelling sheet" && s.look() != PANEL_OAK as u32, "{s:?}");
        // it is known by its cut from a whole block, in the bag and in a save
        let mut b = Bag::sized(4);
        b.give(PANEL_OAK, 3);
        assert!(b.add(s.clone()).is_none() && b.slots.iter().flatten().count() == 2);
        let t = serde_json::to_string(&b).expect("text");
        assert!(serde_json::from_str::<Bag>(&t).expect("a bag") == b && t.matches("cut").count() == 1);
        // against the wall to the north, and it is just as it was; whichever way one happens to face
        let wall = |cell: (i32, i32, i32), n: (i32, i32)| Aim::Block { cell, next: (cell.0 + n.0, cell.1, cell.2 + n.1), state: STONE, at: Vec3::new(cell.0 as f32 + 0.5, 64.5, cell.2 as f32 + 0.5), normal: Vec3::new(n.0 as f32, 0.0, n.1 as f32), dist: 2.0 };
        st.you.pos = Vec3::new(1.0, 64.0, 12.0);
        assert!(st.build(&wall((5, 64, 7), (0, 1)), s.id, s.cut as u16, 1.3));
        let now = st.store.get(c.0, c.1, c.2).expect("here");
        assert_eq!(meta(now) & 31, shape::PLATE + N as u16);
        // not another in the air in front of it
        let on = Aim::Block { cell: c, next: (5, 64, 9), state: now, at: Vec3::new(5.5, 64.5, 8.1), normal: Vec3::Z, dist: 2.0 };
        assert!(!st.build(&on, s.id, s.cut as u16, 0.0));
        // and one on the other wall of the corner
        assert!(st.build(&wall((6, 64, 8), (-1, 0)), s.id, s.cut as u16, 1.3));
        assert_eq!(meta(st.store.get(c.0, c.1, c.2).expect("here")) & 31, shape::PLATE_L + N as u16);
        assert!(st.smash(c, PLAYER, true));
        let s = st.things.pop().expect("they lie there").stack;
        assert!(s.cut == SHEET && s.n == 2);
        // whatever way a block is cut, that is how it comes off and how it goes down
        for form in 1..FORMS.len() as u16 {
            let floor = Aim::Block { cell: (9, 63, 9), next: (9, 64, 9), state: STONE, at: Vec3::new(9.5, 64.0, 9.5), normal: Vec3::Y, dist: 2.0 };
            assert!(st.build(&floor, OAK, form, 0.0), "{}", FORMS[form as usize]);
            assert_eq!(cut(st.store.get(9, 64, 9).expect("here")) as u16, form, "{}", FORMS[form as usize]);
            assert!(st.smash((9, 64, 9), PLAYER, true) && st.things.pop().expect("it lies there").stack.cut as u16 == form);
        }
    }

    /// A line round a cell never runs through a piece of furniture; and what is taller than its cell is itself all the way up.
    #[test]
    fn no_box_round_furniture() {
        let mut st = stage();
        assert!(!st.crowded((4, 64, 4)));
        put(&mut st, p::WARDROBE, 0, 2, [4.5, 64.0, 4.5]);
        assert!(st.crowded((4, 64, 4)) && st.crowded((4, 65, 4)), "both halves of it");
        assert!(!st.crowded((4, 63, 4)) && !st.crowded((4, 67, 4)) && !st.crowded((7, 64, 4)));
        // the upper half of a thing two cells high is the same thing
        let look = |st: &Stage, y: f32| { let (eye, at) = (Vec3::new(4.5, y, 1.5), Vec3::new(4.5, y, 4.5)); st.aim(eye, (at - eye).normalize(), 4.6) };
        for y in [64.3, 65.7] {
            assert!(matches!(look(&st, y), Aim::Prop { prop, .. } if prop.kind == p::WARDROBE), "at {y}");
        }
        let mut st = stage();
        let tall = (0..COUNT as u16).filter(|b| BLOCKS[*b as usize].kind == Kind::Model).find(|b| st.shape_of((4, 64, 4), *b)[0][4] > 1.3).expect("a bench taller than a man's chest");
        space::put(&st.store, 4, 64, 4, tall);
        let a = look(&st, 65.15);
        assert!(matches!(&a, Aim::Block { cell: (4, 64, 4), state, .. } if *state == tall), "one looks through the top of the {}: {a:?}", BLOCKS[tall as usize].name);
        let (lo, hi) = st.extent(&a).expect("it takes up room");
        assert!(hi.y > 65.2 && lo.y < 64.1);
        // a panel takes up an eighth of a cell and no more
        space::put(&st.store, 4, 64, 4, crate::world::block::st(PANEL_OAK, shape::PLATE + 2));
        let (lo, hi) = st.extent(&look(&st, 64.5)).expect("it takes up room");
        assert!((hi.z - lo.z - 0.125).abs() < 1e-3 && (hi.x - lo.x - 1.0).abs() < 1e-3);
        let (_, q) = st.shell(&look(&st, 64.5)).expect("it has faces");
        assert!(q.len() == 6 && q.iter().all(|f| f.0.iter().all(|p| p.z > 0.874)));
    }

    /// A cart, with somebody's things in it.
    #[test]
    fn a_cart_comes_apart_too() {
        let mut st = stage();
        let id = *st.soc.fleet.all.keys().min().expect("somebody has a cart");
        let v = st.soc.fleet.get_mut(id).expect("it");
        v.pos = Vec3::new(4.0, 64.0, 4.0);
        let a = Aim::Wheels { id, side: super::super::drive::Side::Back, at: v.pos, dist: 1.0 };
        assert!((0.5..20.0).contains(&st.holds_out(&a, None).expect("it can be broken")));
        assert!(st.undo(&a) && st.soc.fleet.get(id).is_none() && !st.things.is_empty() && !st.undo(&a));
    }

    /// A box somebody has put things in: they are on the ground afterwards, all of them.
    #[test]
    fn what_was_in_it() {
        let mut st = stage();
        let kind = (0..DEFS.len()).find(|k| matches!(DEFS[*k].what, Use::Store(_)) && !DEFS[*k].carry).expect("something to keep things in") as u16;
        let id = put(&mut st, kind, DEFS[kind as usize].who.trailing_zeros() as u8, DEFS[kind as usize].tier.1, [4.5, 64.0, 4.5]);
        let mut b = Bag::sized(9);
        b.give(RUBY, 3);
        st.chests.insert((4, 64, 4), b);
        let a = aim(&st, id);
        assert!(st.undo(&a));
        assert!(st.things.iter().any(|t| t.stack.id == RUBY && t.stack.n == 3) && st.chests.is_empty());
    }
}
