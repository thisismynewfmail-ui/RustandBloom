//! What only the Saltmarch builds: a chapel in a whale, a rope a street long, white hills beside grey water, a
//! house that walked up the beach and was taken in as a tavern.

use super::kit::{cast, cast_model, lumps, v, Line, Lump, Work};
use super::own;
use crate::civ::canvas::*;
use crate::civ::mover::{Motion, Mover};
use crate::civ::shell::{Front, Wing};
use crate::civ::style::*;
use crate::world::block::*;
use crate::world::props::{p, Prop};
use glam::Vec3;

own! {
    super::deep::END, SALT;
    WHALE_CHAPEL "whale-rib chapel" Faith (25, 25) (32, 32) (1, 1) (0, 4) "one:chapel", "priest,gravedigger", "", CHAPEL (30, 320) Inner whale;
    LIFEBOAT "lifeboat station" Civic (21, 21) (38, 38) (2, 2) (1, 4) "one:enginebay", "firefighter*4,captain", "bell", FIRE_STATION (100, 600) Quay lifeboat;
    ROPE_WALK "rope walk" Craft (15, 15) (46, 46) (1, 1) (0, 3) "one:weaving", "labourer*3,foreman", "", BOATYARD (70, 420) Outer ropewalk;
    SALT_PANS "salt pans" Farm (31, 31) (30, 30) (1, 1) (0, 2) "one:brewhouse", "labourer*3", "", FISHERY (24, 170) Shore pans;
    CRAB_HOUSE "crab house" Table (27, 27) (23, 23) (2, 2) (0, 4) "one:restaurant", "waiter*2", "", RESTAURANT (44, 240) Middle crab;
    NET_TOWERS "net towers" Works (25, 25) (18, 18) (4, 4) (0, 2) "one:fishery", "fisher*4", "", FISHERY (28, 190) Middle towers;
    HOUSEBOATS "houseboat row" Home (27, 27) (36, 36) (1, 1) (0, 2) "one:garret", "", "", LODGING (40, 160) Quay houseboats;
    FIGUREHEADS "figurehead carver" Craft (23, 23) (28, 28) (2, 2) (1, 4) "one:joinery", "apprentice,painter", "", JOINERY (120, 520) Inner figureheads;
    FOG_SIGNAL "fog signal" Works (21, 21) (21, 21) (2, 2) (0, 4) "one:boiler", "keeper", "", RADIO_MAST (90, 700) Height fog_signal;
    CANNERY "cannery" Craft (31, 31) (34, 34) (1, 1) (0, 3) "one:factory", "labourer*5,foreman", "", FACTORY (140, 600) Quay cannery;
    STERNCASTLE "sterncastle inn" Table (23, 23) (32, 32) (4, 4) (1, 4) "one:tavern", "waiter*2,minstrel", "", TAVERN (60, 280) Inner sterncastle;
    DIVERS_GUILD "divers' guild" Civic (23, 23) (25, 25) (2, 2) (1, 4) "one:guild", "guildmaster,sailor*4", "", GUILDHALL (150, 700) Inner divers;
    SEA_BATHS "sea baths" Play (33, 33) (31, 31) (1, 1) (1, 4) "one:bathhall", "attendant*3", "", BATHHOUSE (160, 700) Shore sea_baths;
    TIDE_BELL "tide bell" Faith (21, 21) (33, 33) (1, 1) (0, 4) "one:shrine", "priest,keeper", "bell", SHRINE (26, 600) Quay tide_bell;
    WRECKERS_YARD "wreckers' yard" Shop (34, 34) (27, 27) (2, 2) (0, 2) "one:pawn", "seller,labourer*2", "", PAWN (54, 380) Outer wreckers;
    PLEASURE_PIER "the Pleasure Pier" Mega (58, 58) (92, 92) (3, 3) (2, 4) "one:concert", "ruler,minstrel*4,actor*3,attendant*5,usher*2", "", MUSIC_HALL (0, 1) Quay pier;
    STORM_WALL "the Storm Wall" Mega (78, 78) (74, 74) (11, 11) (2, 4) "one:barracks", "ruler,guard*8,sailor*8,cook*3,keeper*2", "bell", MEGA_HULK (0, 1) Crown storm_wall;
}

/// What has come since. The numbers of all the others are in saved worlds, so these have theirs behind everybody's.
pub mod since {
    use super::*;
    own! {
        super::super::deep::since::END, SALT;
        BEACHED_CUTTER "beached cutter" Civic (29, 29) (21, 21) (3, 3) (0, 4) "one:police", "guard*2", "bell", WATCH_HOUSE (24, 230) Shore hulk;
        PRISON_HULK "prison hulk" Civic (49, 49) (28, 28) (3, 3) (0, 4) "one:police", "guard*7,captain,clerk,cook", "bell", WATCH_HOUSE (130, 2000) Shore hulk;
        CONCH_HALL "hall of the conch" Civic (51, 51) (49, 49) (3, 3) (2, 4) "one:council", "mayor,captain,clerk*2,scribe,guard*2,caretaker", "", TOWN_HALL (250, 2000) Height conch;
    }
}

/// What a whale is made of once the weather has finished with it.
const BONE: Id = BIO_BONE;

/// The lines of a boat: the middle of the bottom of its keel, which way the bow points, how long, wide and
/// deep it is, how much the ends rise, and whether the stern is cut off square.
#[derive(Clone, Copy)]
struct Hull {
    at: Vec3,
    dir: usize,
    long: f32,
    beam: f32,
    deep: f32,
    sheer: f32,
    square: bool,
}
impl Hull {
    /// Share of the way from bow to stern, how far off the middle line, how high above the keel.
    fn local(&self, p: Vec3) -> (f32, f32, f32) {
        let (dx, dz) = (DIR[self.dir].0 as f32, DIR[self.dir].1 as f32);
        let q = p - self.at;
        (0.5 - (q.x * dx + q.z * dz) / self.long, (q.x * dz - q.z * dx).abs(), q.y)
    }
    fn rim(&self, t: f32) -> f32 {
        self.deep + self.sheer * ((t - 0.56).abs() * 2.0).powi(2)
    }
    fn half(&self, t: f32, y: f32) -> f32 {
        let fore = ((t / 0.42).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin().powf(0.8);
        let aft = ((t - 0.70) / 0.30).clamp(0.0, 1.0);
        let k = (y / self.rim(t)).clamp(0.0, 1.0);
        self.beam * 0.5 * fore * (1.0 - aft * aft * if self.square { 0.3 } else { 0.98 }) * (0.3 + 0.7 * k.powf(0.55))
    }
    /// How far a place is from the outside of it, less than nought within.
    fn far(&self, p: Vec3) -> f32 {
        let (t, side, y) = self.local(p);
        let t1 = t.clamp(0.0, 1.0);
        (side - self.half(t1, y)).max(-y).max(y - self.rim(t1)).max((-t).max(t - 1.0) * self.long)
    }
    /// The same for the hollow in it.
    fn hold(&self, p: Vec3) -> f32 {
        let (t, side, y) = self.local(p);
        (side - self.half(t.clamp(0.0, 1.0), y) + 1.0).max(1.0 - y).max((-t).max(t - 1.0) * self.long + 1.0)
    }
    fn span(&self) -> (Vec3, Vec3) {
        let (l, b) = (self.long * 0.5 + 1.0, self.beam * 0.5 + 1.0);
        let r = if self.dir % 2 == 0 { v(b, 0.0, l) } else { v(l, 0.0, b) };
        (self.at - r, self.at + r + Vec3::Y * (self.deep + self.sheer + 1.0))
    }
}

/// A roof on nothing, without the chimneys a house of theirs would have.
fn lid(k: &mut Work, q: (i32, i32, i32, i32), y: i32, kind: Roof, m: Id) {
    let c = std::mem::replace(&mut k.s.culture, METRO);
    k.roof(q, y, kind, m, 1);
    k.s.culture = c;
}

/// Close a wall upward from `y` until it meets whatever roof is over it.
fn close(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, m: impl Fn(i32, i32) -> State) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            let top = (y..k.c.h).find(|h| !k.free(x, *h, z)).unwrap_or(y);
            for h in y..top {
                k.put(x, h, z, m(x, h));
            }
        }
    }
}

/// A ring to throw to somebody, as large as a cartwheel, looking toward the street: red and white, with the
/// rope that goes round it.
fn life_ring(k: &mut Work, c: Vec3, r: f32) {
    let band = |p: Vec3| ((p.y - c.y).atan2(p.x - c.x) / std::f32::consts::TAU * 4.0 + 0.5).rem_euclid(1.0) < 0.4;
    k.sculpt(c - r - 1.5, c + r + 1.5, |p| ((p.x - c.x).hypot(p.y - c.y) - r).hypot(p.z - c.z) - 0.95, |p| if band(p) { SIDING_RED } else { PLASTER_WHITE });
}

/// A canvas sail on every spoke of a small wheel, for anything that pumps.
fn sails(r: i16, cloth: Id) -> Vec<([i16; 3], State)> {
    let mut b = vec![([0, 0, 0], IRON)];
    for (dx, dy) in [(1i16, 0i16), (0, 1), (-1, 0), (0, -1)] {
        for i in 1..=r {
            b.push(([dx * i, dy * i, 0], st(GREY_WOOD, if dx == 0 { shape::THIN } else { shape::BEAM_X })));
            // the cloth hangs back from the spar, widest at the tip
            for q in 1..=(i + 1) / 2 {
                b.push(([dx * i - dy * q, dy * i + dx * q, 0], st(cloth, shape::PLATE + N as u16)));
            }
        }
    }
    b
}

fn whale(k: &mut Work) {
    k.sheet(26, 4);
    let cx = k.w / 2;
    let mx = cx as f32 + 0.5;
    let (z0, z1) = (8, 27);
    let planks = if k.o.tier == 0 { DRIFTWOOD } else { TARRED };
    let hide = [SAILCLOTH, ROOF_SCALE, ROOF_SCALE, ROOF_SCALE, ROOF_PATINA][k.o.tier as usize];
    let line = Line::new(&[(5.7, 0.0), (6.9, 2.6), (7.1, 5.2), (6.1, 8.4), (3.8, 11.2), (0.0, 13.0)]);
    k.footing((cx - 6, z0, cx + 6, z1), 0, FIELD_STONE);
    k.floor((cx - 6, z0, cx + 6, z1), 0, |x, _| if (x - cx).abs() <= 1 { DRIFTWOOD } else { planks });
    k.vault(v(mx, 1.0, z0 as f32), v(mx, 1.0, z1 as f32 + 1.0), &line, Some(1.0), |p| if p.y < 5.0 { planks } else { hide });
    // the ends are boarded up, with what light there is let in high
    for (z, front) in [(z0, true), (z1, false)] {
        for y in 1..15 {
            for x in cx - 7..=cx + 7 {
                let q = line.far((x as f32 + 0.5 - mx).abs(), y as f32 - 0.5, false);
                if q > -0.6 {
                    continue;
                }
                let r = (x as f32 + 0.5 - mx).hypot(y as f32 + 0.5 - if front { 7.0 } else { 8.0 });
                let s = if r < 2.4 { if front { GLASS_AMBER } else { STAINED } } else if r < 3.3 { BONE } else { planks };
                k.put(x, y, z, s);
            }
        }
    }
    for s in [-1, 1] {
        for z in z0 + 1..z1 {
            let Some(x) = (4..9).map(|q| cx + s * q).find(|x| !k.free(*x, 3, z)) else { continue };
            if (z - z0) % 3 == 0 {
                k.put(x, 3, z, GLASS_AMBER);
                k.put(x, 4, z, GLASS_AMBER);
            } else if !k.free(x, 2, z) {
                // a tablet for everybody it did not bring back. There is always one more than there were boats
                k.soft(x - s, 2, z, st(BONE_INLAY, shape::PLATE + if s > 0 { E } else { W } as u16));
            }
        }
    }
    // the ribs, the spine on top of them, and the tail going down behind
    for i in 0..6 {
        let rz = z0 as f32 + 0.6 + i as f32 * 3.8;
        k.sculpt(v(0.0, -1.0, rz - 1.5), v(k.w as f32, 16.0, rz + 1.5), |p| (line.far((p.x - mx).abs(), p.y - 1.0, false) - 0.45).hypot(p.z - rz) - 0.74, |_| BONE);
    }
    let mut spine: Vec<Lump> = lumps(&[(v(mx, 14.6, z0 as f32 - 2.0), 0.95), (v(mx, 14.4, z1 as f32 - 4.0), 0.9), (v(mx, 13.6, z1 as f32 + 1.5), 0.8), (v(mx + 0.4, 10.0, z1 as f32 + 3.6), 0.7), (v(mx + 1.2, 5.4, z1 as f32 + 3.9), 0.6), (v(mx + 2.6, 1.6, z1 as f32 + 3.2), 0.5)], BONE).collect();
    k.model(&spine, 0.3);
    for z in (z0 - 1..=z1).step_by(2) {
        k.put(cx, 15, z, BONE);
        k.put(cx, 16, z, st(BONE, shape::POST));
    }
    // the skull over the door, and the jaw one goes in between
    spine.clear();
    spine.push(Lump::egg(v(mx, 15.0, 6.2), v(4.7, 3.3, 3.8), BONE));
    spine.push(Lump::limb(v(mx, 14.6, 5.0), v(mx, 13.0, 1.4), 2.7, 1.1, BONE));
    spine.push(Lump::limb(v(mx - 4.4, 15.8, 4.6), v(mx + 4.4, 15.8, 4.6), 1.0, 1.0, BONE));
    k.model(&spine, 1.4);
    for s in [-1.0f32, 1.0] {
        let at = v(mx + s * 3.7, 14.6, 3.4);
        k.carve(at - 2.5, at + 2.5, |p| (p - at).length() < 1.75, |_| AIR);
        k.put((mx + s * 3.0) as i32, 14, 5, LAMP_WARM);
        let jaw: Vec<Lump> = lumps(&[(v(mx + s * 6.4, -0.6, 4.4), 1.05), (v(mx + s * 7.2, 4.0, 3.4), 1.0), (v(mx + s * 5.6, 8.8, 2.3), 0.95), (v(mx + s * 2.6, 11.6, 1.7), 0.8), (v(mx + s * 0.4, 12.4, 1.5), 0.65)], BONE).collect();
        k.model(&jaw, 0.4);
        // it had hands. They all do, inside
        let wrist = v(mx + s * 10.6, 1.5, 10.0);
        let mut hand = vec![Lump::limb(v(mx + s * 7.6, 6.4, 14.0), wrist, 0.9, 0.7, BONE)];
        for (f, long) in [6.0f32, 7.8, 8.2, 6.6].into_iter().enumerate() {
            let a = f as f32 - 1.5;
            let tip = wrist + v(s * a * 0.95, -0.6, -long);
            let bend = wrist.lerp(tip, 0.5) + Vec3::Y * 0.9;
            hand.push(Lump::limb(wrist, bend, 0.55, 0.42, BONE));
            hand.push(Lump::limb(bend, tip, 0.42, 0.3, BONE));
        }
        k.model(&hand, 0.15);
        // baleen
        for z in 2..z0 {
            for q in 2..=3 {
                let x = cx + s as i32 * q;
                let Some(top) = (9..14).find(|y| !k.free(x, *y, z)) else { continue };
                for y in (top - 2 - (z + q) % 2..top).filter(|y| *y > 7) {
                    k.soft(x, y, z, st(DARK_OAK, shape::THIN));
                }
            }
        }
    }
    for i in [cx - 1, cx] {
        k.door(i, 1, z0, N, DOOR_BLUE);
    }
    k.floor((cx - 4, 1, cx + 4, z0 - 1), 0, |x, z| if (x - cx).abs() <= 1 { DRIFTWOOD } else if (x * 3 + z) % 4 == 0 { GRAVEL } else { SAND });
    k.floor((cx - 1, 0, cx + 1, 0), 0, |_, _| DRIFTWOOD);
    k.room("chapel", (cx - 5, z0 + 1, cx + 5, z1 - 1), 1, 13);
    for z in [z0 + 4, z0 + 10, z0 + 16] {
        for s in [-3, 3] {
            let top = (8..14).find(|y| !k.free(cx + s, *y, z)).unwrap_or(11);
            k.hang(cx + s, top - 1, z, 2, st(LANTERN, 1));
        }
    }
    // the ship every such place has, for the ones still out: it swings when there is wind, and when there is none
    let mut ship = vec![];
    for z in -2..=2i16 {
        ship.push(([0, 0, z], st(HULL_RED, if z.abs() == 2 { shape::STAIR_TOP + if z < 0 { S } else { N } as u16 } else { shape::CUBE })));
    }
    for (z, h) in [(-1i16, 3i16), (1, 2)] {
        for y in 1..=h {
            ship.push(([0, y, z], st(OAK, shape::THIN)));
            for x in [-1, 1] {
                ship.push(([x, y, z], st(SAILCLOTH, shape::PLATE + N as u16)));
            }
        }
    }
    for y in 4..=6 {
        ship.push(([0, y, 0], CHAIN));
    }
    k.mover(v(mx, 6.5, z0 as f32 + 13.5), Motion::Swing { axis: 2, far: 0.16, every: 7.0, late: 0.0 }, ship);
    k.focus(cx, 1, z1 - 3, N);
    k.entry(cx, 0);
    k.far([cx - 7, 0, z0], [cx + 8, 8, z1 + 1], 0.0, hide, hide, false);
    k.far([cx - 7, 8, z0], [cx + 8, 15, z1 + 1], 0.75, hide, hide, false);
    k.far([cx - 5, 11, 2], [cx + 6, 18, 9], 0.3, BONE, BONE, false);
}

/// The boat itself, twelve long, looking toward the sea.
fn rescue_boat() -> Vec<([i16; 3], State)> {
    let h = Hull { at: v(0.5, -1.5, 0.5), dir: S, long: 12.0, beam: 4.6, deep: 2.6, sheer: 1.0, square: false };
    let (lo, hi) = h.span();
    let mut b = cast(lo, hi, |p| h.far(p).max(-h.hold(p)), |p| if p.y > 0.6 { SIDING_WHITE } else if p.y > -0.4 { SIDING_BLUE } else { HULL_RED });
    for z in [-1i16, 1] {
        for x in -1..=1i16 {
            b.push(([x, 1, z], st(OAK, shape::BEAM_X)));
        }
    }
    for y in 2..=5i16 {
        b.push(([0, y, 1], st(OAK, shape::THIN)));
    }
    b
}

fn lifeboat(k: &mut Work) {
    k.sheet(32, 12);
    let cx = 8;
    let (x0, x1, z0, z1) = (2, 14, 5, 23);
    let red = SIDING_RED;
    let coat = if k.o.tier >= 3 { SIDING_WHITE } else { SIDING_BLUE };
    k.family(0);
    (k.s.wall, k.s.upper, k.s.gable) = (coat, coat, coat);
    // the bank, then a house on legs
    k.floor((0, 0, k.w - 1, 5), 0, |x, z| if (x + z) % 5 == 0 { GRAVEL } else { FIELD_STONE });
    k.floor((x0 - 1, 6, x1 + 1, z1 + 1), 0, |_, _| GREY_WOOD);
    for z in (6..=36).step_by(5) {
        for x in [x0, cx - 3, cx + 3, x1] {
            if z <= z1 + 1 || (x - cx).abs() == 3 {
                k.post(x, z, -12, -1, st(DEAD_LOG, shape::POST));
                k.put(x, -1, z, BARNACLES);
            }
        }
    }
    k.fill((x0, 1, z0), (x1, 8, z1), AIR);
    for y in 1..=8 {
        for z in z0..=z1 {
            for x in [x0, x1] {
                let corner = z == z0 || z == z1;
                k.put(x, y, z, if corner { SIDING_WHITE } else if y == 1 { TARRED } else if (z - z0) % 4 == 2 && (3..=5).contains(&y) { WINDOW } else { coat });
            }
        }
        for x in x0..=x1 {
            k.put(x, y, z0, if x == x0 || x == x1 { SIDING_WHITE } else if y == 1 { TARRED } else { coat });
            // the sea side is all door, and it is never shut
            k.put(x, y, z1, if (x - cx).abs() <= 3 && y <= 6 { AIR } else { coat });
        }
    }
    lid(k, (x0, z0, x1, z1), 8, Roof::Gable, ROOF_RED);
    close(k, (x0, z0, x1, z0), 9, |_, _| coat);
    close(k, (x0, z1, x1, z1), 9, |_, _| coat);
    // a slot down the middle of the floor and two rails running out of it over the water. Nobody can stand in the
    // way of the boat, because there is nothing there to stand on
    let end = 36;
    for z in 9..=end {
        for x in cx - 2..=cx + 2 {
            k.put(x, 0, z, AIR);
        }
        for x in [cx - 1, cx + 1] {
            k.put(x, 0, z, st(DARK_OAK, shape::BEAM_Z));
        }
        for x in [cx - 3, cx + 3] {
            k.put(x, 0, z, GREY_WOOD);
            if z > z1 + 1 {
                k.put(x + (x - cx) / 3, 0, z, GREY_WOOD);
                k.put(x + (x - cx) / 3, 1, z, st(SIDING_WHITE, shape::FENCE));
            }
        }
        if z % 5 == 1 {
            for x in cx - 2..=cx + 2 {
                k.soft(x, -1, z, st(DARK_OAK, shape::BEAM_X));
            }
        }
    }
    k.mover(v(cx as f32 + 0.5, 2.5, 15.5), Motion::Slide { axis: 2, far: 14.0, every: 80.0, rest: 0.34, late: 0.0 }, rescue_boat());
    // the front: a door, a ring as large as a cart, and two oars nobody will need again
    life_ring(k, v(cx as f32 + 0.5, 9.4, z0 as f32 - 0.2), 3.2);
    for x in [cx - 5, cx + 5] {
        k.post(x, z0 - 1, 1, 7, st(OAK, shape::THIN));
        k.put(x, 7, z0 - 1, st(SIDING_WHITE, shape::PLATE + S as u16));
        k.put(x, 8, z0 - 1, st(SIDING_WHITE, shape::PLATE + S as u16));
    }
    k.door(cx, 1, z0, N, DOOR_RED);
    for x in cx - 1..=cx + 1 {
        k.put(x, 3, z0 - 1, st(ROOF_RED, shape::STAIR + S as u16));
    }
    for x in [cx - 4, cx + 4] {
        k.put(x, 2, z0, WINDOW);
        k.put(x, 3, z0, WINDOW);
        k.put(x, 4, z0 - 1, LANTERN);
    }
    k.sign(cx, 4, z0 - 1, N);
    // the crew: along the walls, behind the boat, with their coats where they can find them in the dark
    for (i, z) in [7, 11, 15, 19].into_iter().enumerate() {
        k.prop(p::LOCKER, x0 as f32 + 1.4, 1.0, z as f32 + 0.5, 1.0);
        k.prop(if i % 2 == 0 { p::COAT_RACK } else { p::BARREL }, x1 as f32 - 0.4, 1.0, z as f32 + 0.5, 3.0);
        k.prop(p::BENCH, x0 as f32 + 1.4, 1.0, z as f32 + 2.5, 1.0);
        for x in [x0 + 1, x1 - 1] {
            k.hang(x, 8, z, 3, st(LANTERN, 1));
        }
    }
    k.bench(ST_DESK, x1 - 1, 1, 9, W);
    k.prop(p::LONGCASE, x1 as f32 - 2.4, 1.0, 6.4, 2.0);
    k.place("enginebay", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    // the lookout, and a bell on the roof
    let (tx, tz) = (17i32, 8i32);
    let top = 15;
    for y in -4..=top {
        for z in tz - 2..=tz + 2 {
            for x in tx - 2..=tx + 2 {
                let (a, b) = ((x - tx).abs(), (z - tz).abs());
                k.put(x, y, z, if y <= 0 { FIELD_STONE } else if a.max(b) == 2 { if a == b || (y / 3) % 2 == 1 { SIDING_WHITE } else { red } } else { AIR });
            }
        }
    }
    for y in [5, 10] {
        k.put(tx, y, tz - 2, WINDOW);
        k.put(tx, y + 1, tz - 2, WINDOW);
    }
    k.door(tx, 1, tz - 2, N, DOOR_WHITE);
    k.fill((tx - 3, top, tz - 3), (tx + 3, top, tz + 3), GREY_WOOD);
    k.winding((tx, tz), 0, 0, top, GREY_WOOD, DARK_OAK);
    for y in top + 1..=top + 4 {
        for z in tz - 3..=tz + 3 {
            for x in tx - 3..=tx + 3 {
                let (a, b) = ((x - tx).abs(), (z - tz).abs());
                if a.max(b) == 3 {
                    k.put(x, y, z, if a == b { SIDING_WHITE } else if y == top + 1 || y == top + 4 { red } else { WINDOW });
                }
            }
        }
    }
    lid(k, (tx - 3, tz - 3, tx + 3, tz + 3), top + 4, Roof::Hip, ROOF_RED);
    let peak = (top + 5..k.c.h).rev().find(|y| !k.free(tx, *y, tz)).unwrap_or(top + 8);
    k.put(tx, peak, tz, SIDING_WHITE);
    k.put(tx, peak + 1, tz, LAMP_WARM);
    k.put(tx, peak + 2, tz, st(ROOF_RED, shape::SLAB));
    k.put(tx, top + 4, tz, LAMP_WARM);
    k.prop(p::TELESCOPE, tx as f32 + 2.0, top as f32 + 1.0, tz as f32 + 2.2, 2.0);
    k.place("guardpost", (tx - 2, tz - 2, tx + 2, tz + 2), top + 1);
    for x in [cx - 1, cx + 1] {
        k.post(x, z0 + 1, 15, 18, st(SIDING_WHITE, shape::POST));
    }
    for x in cx - 2..=cx + 2 {
        k.put(x, 19, z0 + 1, st(ROOF_RED, if (x - cx).abs() == 2 { shape::SLAB } else { shape::CUBE }));
    }
    k.prop(p::BELL, cx as f32 + 0.5, 17.6, z0 as f32 + 1.5, 0.0);
    k.prop(p::ANCHOR, 3.0, 1.0, 2.5, 0.3);
    k.prop(p::NET, 12.5, 1.0, 2.2, 0.0);
    // out at the end, where one waits for them
    k.floor((cx - 4, end + 1, cx + 4, end + 1), 0, |_, _| GREY_WOOD);
    for x in cx - 4..=cx + 4 {
        k.soft(x, 1, end + 1, st(SIDING_WHITE, shape::FENCE));
    }
    for x in [cx - 4, cx + 4] {
        k.post(x, end + 1, 1, 4, st(DEAD_LOG, shape::POST));
        k.put(x, 5, end + 1, LANTERN);
    }
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([x0, 0, z0], [x1 + 1, 9, z1 + 1], 0.0, coat, ROOF_RED, true);
    k.far([x0 - 1, 9, z0 - 1], [x1 + 2, 16, z1 + 2], 0.8, ROOF_RED, ROOF_RED, false);
    k.far([tx - 2, 0, tz - 2], [tx + 3, 20, tz + 3], 0.0, red, ROOF_RED, true);
}

fn ropewalk(k: &mut Work) {
    k.sheet(24, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let (x0, x1, z0, z1) = (3, w - 4, 6, d - 2);
    let planks = if k.o.tier == 0 { GREY_WOOD } else { TARRED };
    let tiles = k.pick(&[ROOF_WOOD, ROOF_SLATE, ROOF_BARREL_OLD]);
    let hz = z0 + 11;
    k.footing((x0, z0, x1, z1), 0, COBBLE);
    k.floor((x0, z0, x1, z1), 0, |_, _| GREY_WOOD);
    k.fill((x0, 1, z0), (x1, 4, z1), AIR);
    for z in z0..=z1 {
        for x in [x0, x1] {
            for y in 1..=4 {
                // a small window for every pace a man takes backwards
                k.put(x, y, z, if (z - z0) % 3 == 1 && y == 3 { WINDOW } else if (z - z0) % 9 == 0 { SIDING_WHITE } else { planks });
            }
        }
    }
    // at the street the hemp house, tall, black, with white corners
    k.footing((x0 - 1, z0, x1 + 1, hz), 0, COBBLE);
    k.floor((x0, z0 + 1, x1, hz - 1), 0, |_, _| GREY_WOOD);
    for y in 1..=9 {
        for z in z0..=hz {
            for x in x0 - 1..=x1 + 1 {
                let (a, b) = (x == x0 - 1 || x == x1 + 1, z == z0 || z == hz);
                k.put(x, y, z, if a && b { SIDING_WHITE } else if a || b { planks } else if y == 5 { GREY_WOOD } else { AIR });
            }
        }
    }
    lid(k, (x0 - 1, z0, x1 + 1, hz), 9, Roof::Steep, tiles);
    close(k, (x0 - 1, z0, x1 + 1, z0), 10, |x, y| if (x - cx).abs() <= 1 && (12..=14).contains(&y) { WINDOW } else { planks });
    close(k, (x0 - 1, hz, x1 + 1, hz), 10, |_, _| planks);
    lid(k, (x0, hz + 1, x1, z1), 4, Roof::Low, tiles);
    close(k, (x0, z1, x1, z1), 5, |_, _| planks);
    // the beam it comes in by, and a bale that is always on its way up
    k.strut((cx, 16, z0), (cx, 16, z0 - 3), DARK_OAK);
    k.mover(v(cx as f32 + 0.5, 11.5, z0 as f32 - 2.5), Motion::Slide { axis: 1, far: 2.6, every: 22.0, rest: 0.1, late: 0.0 }, vec![([0, 0, 0], ROPE_BALE), ([0, 1, 0], CHAIN)]);
    // through to the walk
    for x in x0 + 1..x1 {
        for y in 1..=4 {
            k.put(x, y, hz, AIR);
        }
    }
    // hemp above, and the way up to it
    k.flight((x1, 1, z0 + 7), N, 5, 1, GREY_WOOD, KEEP);
    for (x, z) in [(x0 + 1, z0 + 3), (x0 + 3, z0 + 3), (x0 + 1, z0 + 6), (x0 + 3, z0 + 6), (x0 + 2, z0 + 3)] {
        k.put(x, 6, z, ROPE_BALE);
        if (x + z) % 2 == 0 {
            k.put(x, 7, z, st(ROPE_BALE, shape::SLAB));
        }
    }
    k.bench(ST_LOOM, x0 + 1, 6, z0 + 1, S);
    k.place("store", (x0, z0 + 1, x1, hz - 1), 6);
    for x in [cx - 3, cx + 3] {
        k.put(x, 7, z0, WINDOW);
        k.put(x, 8, z0, WINDOW);
    }
    // three strands the length of the street, turning all day. The hair in the third is not hemp
    let long = z1 - hz - 7;
    for (i, m) in [ROPE_BALE, SAILCLOTH, BIO_SINEW].into_iter().enumerate() {
        let x = (cx - 1 + i as i32) as f32 + 0.5;
        let b = (0..long as i16).map(|z| ([0, 0, z], st(m, shape::BEAM_Z))).collect();
        k.mover(v(x, 2.5, hz as f32 + 2.5), Motion::Spin { axis: 2, rate: if i == 1 { -0.9 } else { 0.9 } }, b);
    }
    for z in hz + 2..=hz + 2 + long {
        for x in cx - 1..=cx + 1 {
            k.put(x, 1, z, st(DARK_OAK, if (z - z0) % 5 != 1 { shape::SLAB } else if x == cx { shape::CUBE } else { shape::FENCE }));
        }
    }
    // the wheel that turns the hooks at one end, and at the other the sledge that is dragged in as it tightens
    k.gear(v(cx as f32 + 0.5, 2.5, hz as f32 + 1.5), 1, 2, 0.45, IRON, BRASS);
    let sledge: Vec<([i16; 3], State)> = (-1..=1i16).flat_map(|x| (0..=1i16).map(move |y| ([x, y, 0], if y == 0 { DARK_OAK } else { st(IRON, shape::POST) }))).collect();
    k.mover(v(cx as f32 + 0.5, 1.5, (hz + 3 + long) as f32 + 0.5), Motion::Slide { axis: 5, far: 0.8, every: 34.0, rest: 0.05, late: 0.0 }, sledge);
    for (z, dir) in [(hz + 9, E), (hz + 17, W)] {
        k.bench(ST_WORKBENCH, if dir == E { x0 + 1 } else { x1 - 1 }, 1, z, dir);
        k.prop(p::STOOL, if dir == E { x1 as f32 - 0.5 } else { x0 as f32 + 1.5 }, 1.0, z as f32 + 2.5, 0.0);
    }
    k.place("weaving", (x0 + 1, hz + 1, x1 - 1, z1 - 1), 1);
    for z in (hz + 3..z1).step_by(8) {
        for x in [x0 + 1, x1 - 1] {
            k.put(x, 4, z, st(LANTERN, 1));
        }
    }
    k.put(cx, 4, z0 + 4, st(LANTERN, 1));
    k.put(cx, 9, z0 + 4, st(LANTERN, 1));
    // finished rope, in cheeses
    for x in [x0 + 2, x1 - 2] {
        k.lathe(v(x as f32 + 0.5, 1.0, z1 as f32 - 1.5), 1, &Line::new(&[(1.5, 0.0), (1.5, 2.0)]), None, |_| ROPE_BALE);
    }
    // and in front of the house the reel, as high as the house, so that nobody asks what is made here
    let hub = v(cx as f32 + 0.5, 5.5, 3.5);
    let r = 4.6f32;
    let mut reel = vec![];
    for x in -2..=2i16 {
        for y in -5..=5i16 {
            for z in -5..=5i16 {
                let q = (y as f32).hypot(z as f32);
                let cheek = x.abs() == 2;
                let s = if cheek && q <= r + 0.3 && (q > r - 1.0 || y == 0 || z == 0 || y.abs() == z.abs() || q < 1.3) { if q > r - 1.0 { DARK_OAK } else { OAK } } else if !cheek && q <= 3.2 && q > 1.8 { ROPE_BALE } else { continue };
                reel.push(([x, y, z], s));
            }
        }
    }
    k.mover(hub, Motion::Spin { axis: 0, rate: 0.03 }, reel);
    for x in [cx - 3, cx + 3] {
        k.post(x, 3, 1, 5, DARK_OAK);
        for z in [1, 2, 4, 5] {
            k.put(x, if z == 1 || z == 5 { 1 } else { 3 }, z, st(DARK_OAK, shape::STAIR + if z < 3 { S } else { N } as u16));
            if z == 2 || z == 4 {
                k.fill((x, 1, z), (x, 2, z), DARK_OAK);
            }
        }
    }
    k.fill((cx - 3, 0, 1), (cx + 3, 0, 5), COBBLE);
    for x in [cx - 3, cx + 3] {
        k.put(x, 6, 3, LANTERN);
    }
    k.put(cx, 8, 5, st(ROPE_BALE, shape::BEAM_Z));
    k.put(cx, 8, z0, ROPE_BALE);
    // one goes in beside it
    let ex = x1;
    k.door(ex, 1, z0, N, DOOR_PLANK);
    k.put(ex, 3, z0 - 1, st(tiles, shape::STAIR + S as u16));
    k.put(ex + 1, 2, z0 - 1, LANTERN);
    k.floor((ex - 1, 0, ex + 1, z0 - 1), 0, |_, _| GRAVEL);
    k.sign(cx, 9, z0 - 1, N);
    k.entry(ex, 0);
    k.far([x0, 0, z0], [x1 + 1, 5, z1 + 1], 0.0, planks, tiles, true);
    k.far([x0, 5, hz + 1], [x1 + 1, 8, z1 + 1], 0.8, tiles, tiles, false);
    k.far([x0 - 1, 0, z0], [x1 + 2, 10, hz + 1], 0.0, planks, tiles, true);
    k.far([x0 - 1, 10, z0], [x1 + 2, 19, hz + 1], 0.9, tiles, tiles, false);
}

fn pans(k: &mut Work) {
    k.sheet(20, 4);
    let (w, d) = (k.w, k.d);
    // shallow squares of sea, each a little nearer to being salt than the last
    k.floor((0, 1, w - 1, d - 1), 0, |x, z| if (x * 5 + z * 3) % 11 == 0 { SAND } else { CLAY });
    let back = 20;
    for j in 0..2 {
        for i in 0..3 {
            let (x0, z0) = (2 + i * 9, 3 + j * 9);
            let dry = j == 0 && i != 1;
            for z in z0..=z0 + 6 {
                for x in x0..=x0 + 6 {
                    let rim = x == x0 || x == x0 + 6 || z == z0 || z == z0 + 6;
                    k.put(x, -1, z, SALT_CRUST);
                    let crust = dry || rim && k.r.chance(0.4);
                    k.put(x, 0, z, if crust { SALT_CRUST } else { WATER });
                }
            }
            if dry {
                for (a, b, h) in [(2, 2, 3), (4, 4, 2)] {
                    let t = h as f32 + k.r.f32();
                    k.lathe(v((x0 + a) as f32 + 0.5, 1.0, (z0 + b) as f32 + 0.5), 1, &Line::new(&[(1.9, 0.0), (1.2, t * 0.5), (0.0, t)]), None, |_| SALT_CRUST);
                }
                k.prop(p::BASKET, x0 as f32 + 5.3, 1.0, z0 as f32 + 1.5, 0.0);
            }
        }
    }
    // boards to walk on, between them
    for z in 1..back {
        for x in [1, 10, 19, 28] {
            k.put(x, 0, z, DRIFTWOOD);
        }
    }
    for x in 1..w - 2 {
        for z in [2, 11, 19] {
            k.put(x, 0, z, DRIFTWOOD);
        }
    }
    for (x, z) in [(1, 2), (19, 2), (1, 19), (19, 11)] {
        k.post(x, z, 1, 2, st(DEAD_LOG, shape::POST));
        k.put(x, 3, z, LANTERN);
    }
    // the wind does the lifting
    for (i, (x, z)) in [(10, 11), (28, 4), (28, 13)].into_iter().enumerate() {
        let h = 8 + i as i32 % 2;
        for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            k.post(x + a, z + b, 1, h - 2, st(GREY_WOOD, shape::POST));
        }
        for a in -1..=1i32 {
            for b in -1..=1i32 {
                k.put(x + a, h - 1, z + b, st(GREY_WOOD, shape::SLAB_TOP));
                if a.abs() + b.abs() == 1 {
                    k.put(x + a, 4, z + b, st(GREY_WOOD, if a == 0 { shape::BEAM_X } else { shape::BEAM_Z }));
                }
            }
        }
        k.put(x, h, z, DARK_OAK);
        k.put(x, h, z - 1, st(DARK_OAK, shape::BEAM_Z));
        k.put(x, h + 1, z, st(ROOF_WOOD, shape::SLAB));
        k.post(x, z, 0, h - 2, st(IRON, shape::THIN));
        let cloth = [SAILCLOTH, AWNING_RED, SAILCLOTH][i];
        k.mover(v(x as f32 + 0.5, h as f32 + 0.5, z as f32 - 1.5), Motion::Wind { axis: 2, rate: 0.16 + 0.03 * i as f32 }, sails(4, cloth));
    }
    // the boiling house: a roof, a fire, and what is left in the pans
    let (x0, x1, z0, z1) = (3, 17, back + 1, d - 2);
    k.footing((x0, z0, x1, z1), 0, COBBLE);
    k.fill((x0, 1, z0), (x1, 4, z1), AIR);
    for x in x0..=x1 {
        for y in 1..=4 {
            for z in [z0, z1] {
                let post = (x - x0) % 7 == 0;
                k.put(x, y, z, if post { SPRUCE_LOG } else if z == z0 && y > 1 && y < 4 && (x - x0) % 7 != 3 { AIR } else if y == 4 { GREY_WOOD } else { DRIFTWOOD });
            }
        }
    }
    for z in z0..=z1 {
        for y in 1..=4 {
            for x in [x0, x1] {
                k.put(x, y, z, if z == z0 || z == z1 { SPRUCE_LOG } else { DRIFTWOOD });
            }
        }
    }
    k.roof((x0, z0, x1, z1), 4, Roof::Steep, THATCH, 1);
    for x in [x0, x1] {
        close(k, (x, z0, x, z1), 5, |_, _| GREY_WOOD);
    }
    k.gap((x0 + 7, 1, z0), N, 3, 3);
    for (i, x) in [x0 + 5, x0 + 8, x0 + 11].into_iter().enumerate() {
        k.bench(ST_BREWER, x, 1, z1 - 2, N);
        k.prop(if i == 1 { p::BUCKET } else { p::SACK }, x as f32 + 1.6, 1.0, z1 as f32 - 0.5, 0.0);
        k.put(x, 4, z0 + 2, st(LANTERN, 1));
    }
    k.bench(ST_STALL, x0 + 1, 1, z0 + 2, E);
    k.prop(p::BARROW, x1 as f32 - 1.0, 1.0, z0 as f32 + 2.0, 0.6);
    k.place("brewhouse", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    k.smoke(x0 + 8, 13, (z0 + z1) / 2);
    // what they made last year, under a roof of its own
    let (sx, sz) = (24, back + 5);
    k.lathe(v(sx as f32 + 0.5, 1.0, sz as f32 + 0.5), 1, &Line::new(&[(3.6, 0.0), (2.6, 2.2), (1.2, 4.6), (0.0, 5.8)]), None, |_| SALT_CRUST);
    for (a, b) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
        k.post(sx + a, sz + b, 0, 7, SPRUCE_LOG);
    }
    lid(k, (sx - 4, sz - 4, sx + 4, sz + 4), 7, Roof::Hip, THATCH);
    k.entry(10, 0);
    k.put(10, 0, 0, DRIFTWOOD);
    k.far([x0, 0, z0], [x1 + 1, 5, z1 + 1], 0.0, DRIFTWOOD, THATCH, false);
    k.far([x0, 5, z0], [x1 + 1, 11, z1 + 1], 0.8, THATCH, THATCH, false);
    k.far([sx - 4, 4, sz - 4], [sx + 5, 11, sz + 5], 0.8, THATCH, THATCH, false);
}

fn crab(k: &mut Work) {
    // it is a very good crab house. It was there when they came
    k.sheet(24, 4);
    let mx = 13.5;
    let (cx, y0) = (13, 5);
    let shell = [HULL_RED, ROOF_SCALE_RED, ROOF_SCALE_RED, ROOF_SCALE_RED, GLAZED_OXBLOOD][k.o.tier as usize];
    let mid = v(mx, 6.0, 13.0);
    k.floor((4, 5, 22, 20), 0, |x, z| if (x * 7 + z * 3) % 5 == 0 { GRAVEL } else { SAND });
    // the back of it, wide and flat, with a floor where the works were
    let r = v(9.6, 5.4, 7.6);
    let mut body = vec![Lump::egg(mid, r, shell)];
    for i in 0..9 {
        // horns along the front edge of the shell
        let a = (i as f32 - 4.0) * 0.27;
        let e = v(mx + a.sin() * 9.2, 6.4, 13.0 - a.cos() * 7.2);
        body.push(Lump::limb(e, e + v(a.sin() * 1.3, 0.9, -a.cos()), 0.8, 0.3, BONE));
    }
    k.model(&body, 0.8);
    let inner = v(8.3, 4.5, 6.4);
    k.carve(mid - r, mid + r, |p| ((p - mid) / inner).length() < 1.0 && p.y > y0 as f32, |_| AIR);
    k.carve(v(0.0, y0 as f32 - 1.0, 0.0), v(26.0, y0 as f32 - 0.5, 22.0), |p| p.y < y0 as f32 && ((p - mid) / (inner + 0.6)).with_y(0.0).length() < 1.0, |_| GREY_WOOD);
    for s in [-1.0f32, 1.0] {
        // eight legs. The two in front are for something else
        for i in 0..3 {
            let (z, a) = (10.6 + i as f32 * 3.4, i as f32 - 0.8);
            let (knee, foot) = (v(mx + s * (11.2 - a.abs() * 0.5), 8.8 - i as f32 * 0.5, z + a * 1.6), v(mx + s * (12.4 - a.abs() * 0.7), 0.0, z + a * 3.0));
            k.model(&[Lump::limb(v(mx + s * 8.2, 5.6, z), knee, 0.95, 0.8, shell), Lump::limb(knee, foot, 0.78, 0.36, shell)], 0.3);
        }
        let (elbow, wrist) = (v(mx + s * 11.0, 5.0, 6.6), v(mx + s * 9.0, 5.2, 3.2));
        k.model(&[Lump::limb(v(mx + s * 6.4, 5.4, 8.0), elbow, 1.1, 1.2, shell), Lump::limb(elbow, wrist, 1.2, 1.1, shell)], 0.6);
        k.model(&[Lump::egg(wrist + v(0.0, 1.8, -0.6), v(2.2, 2.7, 1.4), shell), Lump::limb(wrist + v(s * 1.2, 3.4, -0.8), wrist + v(s * 1.0, 6.2, -0.9), 1.0, 0.6, shell), Lump::limb(wrist + v(s * 1.0, 6.2, -0.9), wrist + v(-s * 0.4, 7.6, -0.9), 0.6, 0.25, BONE)], 0.5);
        let jaw = cast_model(&[Lump::limb(v(0.5, 0.5, 0.5), v(0.5 - s * 0.9, 1.8, 0.5), 0.85, 0.8, shell), Lump::limb(v(0.5 - s * 0.9, 1.8, 0.5), v(0.5 - s * 0.1, 3.6, 0.5), 0.75, 0.3, shell)], 0.4);
        k.mover(wrist + v(-s, 2.6, -0.8), Motion::Swing { axis: 2, far: 0.26, every: 5.2, late: if s > 0.0 { 0.0 } else { 0.3 } }, jaw);
        // eyes, on stalks, for looking up and down the street
        let e = v(mx + s * 2.6, 10.2, 7.6);
        k.model(&[Lump::limb(e, e + v(s * 0.5, 2.6, -0.6), 0.6, 0.45, shell)], 0.1);
        let eye = cast(v(-2.0, -2.0, -2.0), v(3.0, 3.0, 3.0), |p| (p - 0.5).length() - 1.25, |p| if p.z < 0.1 && (p.x - 0.5).abs() < 0.6 && (p.y - 0.5).abs() < 0.6 { OBSIDIAN } else { LAMP_WARM });
        k.mover(e + v(s * 0.6, 3.6, -0.7), Motion::Swing { axis: 1, far: 0.9, every: 11.0, late: if s > 0.0 { 0.0 } else { 0.15 } }, eye);
    }
    // in by the mouth
    for x in cx - 1..=cx + 1 {
        for y in y0..=y0 + 2 {
            for z in 4..=9 {
                k.put(x, y, z, AIR);
            }
        }
    }
    k.flight((cx + 1, 1, 1), S, 4, 3, GREY_WOOD, DRIFTWOOD);
    k.floor((cx - 1, 5, cx + 1, 8), y0 - 1, |_, _| GREY_WOOD);
    for x in [cx - 2, cx + 2] {
        for z in 5..=6 {
            k.put(x, y0 - 1, z, st(GREY_WOOD, shape::SLAB_TOP));
            k.put(x, y0, z, st(DRIFTWOOD, shape::FENCE));
        }
        k.post(x, 4, 1, y0 + 1, st(DEAD_LOG, shape::POST));
        k.put(x, y0 + 2, 4, LANTERN);
    }
    for i in 0..5 {
        // mouth parts
        let x = cx - 2 + i;
        k.soft(x, y0 + 3, 6, st(BONE, shape::POST));
        if i % 2 == 0 {
            k.soft(x, y0 + 2, 6, st(BONE, shape::THIN));
        }
    }
    k.room("restaurant", (cx - 7, 8, cx + 7, 18), y0, y0 + 5);
    for (a, b) in [(-5, 11), (5, 11), (-4, 16), (4, 16), (0, 14)] {
        if let Some(y) = (y0 + 2..y0 + 7).find(|y| !k.free(cx + a, *y, b)) {
            k.put(cx + a, y - 1, b, st(LANTERN, 1));
        }
    }
    // windows where the shell is thinnest
    for dir in [E, S, W] {
        let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
        for a in -1..=1 {
            for y in y0 + 1..=y0 + 2 {
                let (x, z) = (cx + sx * a, 13 + sz * a);
                if let Some(q) = (5..11).find(|q| !k.free(x + dx * q, y, z + dz * q)) {
                    k.put(x + dx * q, y, z + dz * q, GLASS_AMBER);
                    k.put(x + dx * (q + 1), y, z + dz * (q + 1), AIR);
                }
            }
        }
    }
    // underneath, in its shadow, is where they are boiled
    k.bench(ST_STOVE, cx - 3, 1, 14, S);
    k.bench(ST_STOVE, cx + 3, 1, 14, S);
    k.bench(ST_STALL, cx, 1, 11, N);
    for (x, z) in [(cx - 5, 16), (cx + 5, 16), (cx - 5, 11), (cx + 6, 12)] {
        k.prop(if (x + z) % 2 == 0 { p::BARREL } else { p::BASKET }, x as f32 + 0.5, 1.0, z as f32 + 0.5, 0.0);
    }
    k.prop(p::TABLE, cx as f32 - 3.5, 1.0, 18.5, 0.0);
    k.prop(p::STOOL, cx as f32 - 4.8, 1.0, 18.5, 1.0);
    k.prop(p::STOOL, cx as f32 - 2.2, 1.0, 18.5, 3.0);
    for (x, z) in [(cx - 3, 11), (cx + 3, 11), (cx, 17)] {
        k.soft(x, y0 - 2, z, st(LANTERN, 1));
    }
    k.place("foodcourt", (cx - 6, 8, cx + 6, 19), 1);
    k.sign(cx, y0 + 4, 5, N);
    k.smoke(cx, 12, 13);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 9, 3, 6], [cx + 10, 11, 20], 0.4, shell, shell, false);
}

fn towers(k: &mut Work) {
    // where there is no ground to build on one builds up. Every family has one: nets at the bottom, sons at the top
    k.sheet(34, 4);
    let (w, z0, z1) = (k.w, 5, 11);
    let back = z1 + 1;
    k.floor((0, 1, w - 1, k.d - 1), 0, |x, z| if (x * 5 + z * 7) % 9 < 2 { SAND } else { GRAVEL });
    let tiles = [ROOF_RED, ROOF_BLACK, ROOF_WOOD, ROOF_BARREL_OLD];
    let shift = k.r.below(4);
    for i in 0..4usize {
        let x0 = 1 + i as i32 * 6;
        let x1 = x0 + 4;
        let cx = x0 + 2;
        let floors = if (i + shift) % 2 == 0 { 3 } else { 4 };
        let top = floors * 5;
        let planks = [TARRED, BATTEN_TAR, TARRED, BATTEN_TAR][(i + shift) % 4];
        let trim = [SIDING_WHITE, SIDING_RED, SIDING_WHITE, SIDING_BLUE][(i + shift) % 4];
        k.footing((x0, z0, x1, z1), 0, COBBLE);
        for y in 1..=top {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                    k.put(x, y, z, if a && b { trim } else if a || b { planks } else if y % 5 == 0 { GREY_WOOD } else { AIR });
                }
            }
        }
        k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |_, _| GREY_WOOD);
        lid(k, (x0, z0, x1, z1), top, Roof::Steep, tiles[(i + shift) % 4]);
        for z in [z0, z1] {
            close(k, (x0, z, x1, z), top + 1, |_, _| planks);
        }
        for f in 0..floors {
            let y = f * 5;
            // a hatch on every floor to haul things in by; only the lowest is for people
            if f == 0 {
                k.door(cx, 1, z0, N, DOOR_PLANK);
                k.put(cx + 1, 3, z0 - 1, LANTERN);
            } else {
                for h in 1..=2 {
                    k.put(cx, y + h, z0, if h == 1 { [HULL_RED, HULL_GREEN, SIDING_BLUE, SIDING_YELLOW][(i + f as usize) % 4] } else { WINDOW });
                }
                k.put(cx, y, z0 - 1, st(GREY_WOOD, shape::SLAB_TOP));
                k.door(cx, y + 1, z1, S, DOOR_PLANK);
            }
            for z in [z0 + 2, z0 + 4] {
                for x in [x0, x1] {
                    if (x > 1 || f > 0) && k.r.chance(0.5) {
                        k.put(x, y + 3, z, WINDOW);
                    }
                }
            }
            let q = (x0 + 1, z0 + 1, x1 - 1, z1 - 1);
            match (f, i % 2) {
                (0, 0) => {
                    k.bench(ST_BUTCHER, x0 + 1, 1, z0 + 3, E);
                    k.prop(p::BARREL, x1 as f32 - 0.5, 1.0, z1 as f32 - 0.6, 0.0);
                    k.place("fishery", q, 1);
                }
                (0, _) => {
                    k.bench(ST_STALL, x1 - 1, 1, z0 + 3, W);
                    k.prop(p::ANCHOR, x0 as f32 + 1.4, 1.0, z1 as f32 - 0.8, 1.0);
                    k.place("fishery", q, 1);
                }
                (1, _) => {
                    k.bench(ST_LOOM, x0 + 1, y + 1, z0 + 1, S);
                    k.prop(p::WOOL_BALE, x1 as f32 - 0.6, y as f32 + 1.0, z0 as f32 + 1.8, 0.0);
                    k.prop(p::STOOL, x1 as f32 - 0.5, y as f32 + 1.0, z0 as f32 + 3.4, 0.0);
                    k.place("weaving", q, y + 1);
                }
                _ => k.room("garret", q, y + 1, y + 5),
            }
            k.soft(cx, y + 4, z0 + 3, st(LANTERN, 1));
        }
        // the beam at the top, and what hangs from it
        let y = top + 3;
        for z in z0 - 3..z0 {
            k.put(cx, y, z, st(DARK_OAK, shape::BEAM_Z));
        }
        let load = [CRATE, ROPE_BALE, BARNACLES, SAILCLOTH][(i + shift) % 4];
        let mut b = vec![([0, 0, 0], st(load, if load == CRATE { shape::CUBE } else { shape::SLAB }))];
        for h in 1..=top as i16 - 3 {
            b.push(([0, h, 0], CHAIN));
        }
        if i % 2 == 0 {
            k.mover(v(cx as f32 + 0.5, 5.5, z0 as f32 - 2.5), Motion::Slide { axis: 1, far: top as f32 - 6.0, every: 40.0 + i as f32 * 7.0, rest: 0.2, late: i as f32 * 0.21 }, b.into_iter().take(3).collect());
        } else {
            for h in 1..k.r.int(4, 8) {
                k.put(cx, y - h, z0 - 3, CHAIN);
            }
        }
    }
    // behind them one stair for all of it, and a gallery along every floor
    for y in [5, 10, 15] {
        for x in 1..w - 1 {
            // (the highest goes only as far as there is somebody to visit)
            for z in back..=back + 2 {
                k.soft(x, y, z, GREY_WOOD);
            }
            k.soft(x, y + 1, back + 2, st(DRIFTWOOD, shape::FENCE));
        }
        for x in [1, w - 2] {
            for z in back..=back + 1 {
                k.soft(x, y + 1, z, st(DRIFTWOOD, shape::FENCE));
            }
        }
    }
    for x in (1..w).step_by(6) {
        k.post(x, back + 2, 1, 14, DEAD_LOG);
    }
    let sx = 8;
    k.switchback((sx, back + 3), E, 5, 0, 15, GREY_WOOD, DRIFTWOOD);
    for (y, x) in [(5, sx + 6), (10, sx), (15, sx + 6)] {
        k.put(x, y + 1, back + 2, AIR);
        k.put(x, y + 1, back + 3, AIR);
    }
    for x in [sx, sx + 6] {
        k.post(x, back + 5, 1, 14, DEAD_LOG);
    }
    // the nets, hung to dry where everybody has to walk round them, with the glass that keeps them up
    for (x0, x1) in [(11, 15), (17, 23), (1, 7)] {
        for x in [x0, x1] {
            k.post(x, 2, 1, 5, st(DEAD_LOG, shape::POST));
        }
        for x in x0..=x1 {
            k.put(x, 6, 2, st(DEAD_LOG, shape::BEAM_X));
            if x > x0 && x < x1 {
                for y in (if (x + x0) % 3 == 1 { 3 } else { 2 })..=5 {
                    k.put(x, y, 2, st(GRATE, shape::PANE));
                }
                if (x + x0) % 2 == 0 {
                    k.put(x, 7, 2, st(GLASS_GREEN, shape::SLAB));
                }
            }
        }
    }
    k.prop(p::BARREL, 1.8, 1.0, 3.6, 0.0);
    k.prop(p::BASKET, 23.2, 1.0, 3.4, 0.0);
    k.entry(9, 0);
    k.storeys = 4;
    for i in 0..4usize {
        let x0 = 1 + i as i32 * 6;
        let top = if (i + shift) % 2 == 0 { 15 } else { 20 };
        k.far([x0, 0, z0], [x0 + 5, top + 1, z1 + 1], 0.0, TARRED, tiles[(i + shift) % 4], true);
        k.far([x0, top + 1, z0], [x0 + 5, top + 6, z1 + 1], 0.9, tiles[(i + shift) % 4], tiles[(i + shift) % 4], false);
    }
}

/// Something small afloat beside a quay, going up and down with whatever is under it.
fn bob(k: &mut Work, x: f32, y: f32, z: f32, turn: f32, late: f32) {
    let (culture, tier) = (k.o.culture, k.o.tier);
    let boat = Prop { id: 0, kind: p::BOAT, pos: [0.0, 0.0, 0.0], yaw: turn, culture, tier, seed: 7, fill: 1.0, owner: 0 };
    k.c.movers.push(Mover { at: [x, y, z], motion: Motion::Slide { axis: 1, far: 0.22, every: 6.5, rest: 0.0, late }, b: vec![], props: vec![boat], works: false, more: vec![] });
}

fn houseboats(k: &mut Work) {
    k.sheet(22, 10);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    k.floor((0, 0, w - 1, 5), 0, |x, z| if (x * 3 + z) % 7 == 0 { GRAVEL } else { FIELD_STONE });
    for z in 6..d - 1 {
        for x in cx - 1..=cx + 1 {
            k.put(x, 0, z, if (z + x) % 9 == 4 { DRIFTWOOD } else { GREY_WOOD });
        }
        if z % 5 == 0 {
            for x in [cx - 1, cx + 1] {
                k.post(x, z, -10, -1, st(DEAD_LOG, shape::POST));
                k.put(x, -1, z, BARNACLES);
            }
        }
    }
    let coats = [(HULL_RED, SIDING_WHITE, ROOF_WOOD), (HULL_GREEN, SIDING_YELLOW, SIDING_GREEN), (TARRED, SIDING_TEAL, CORRUGATED), (SIDING_BLUE, SIDING_PEELING, ROOF_SEDUM)];
    let shift = k.r.below(4);
    for i in 0..4usize {
        let s = if i % 2 == 0 { -1i32 } else { 1 };
        let zc = if i < 2 { 14.0f32 } else { 27.0 };
        let bx = cx + s * 6;
        let (planks, side, roof) = coats[(i + shift) % 4];
        let h = Hull { at: v(bx as f32 + 0.5, -3.0, zc), dir: if i < 2 { N } else { S }, long: 12.8, beam: 8.0, deep: 4.3, sheer: 1.6, square: i % 3 == 0 };
        let (lo, hi) = h.span();
        k.carve(lo, hi, |p| h.hold(p) < 0.0, |_| AIR);
        k.sculpt(lo, hi, |p| h.far(p).max(-h.hold(p)), |p| if p.y > 0.8 { SIDING_WHITE } else { planks });
        // the deck is level with the jetty; what is under it is full of whatever nobody asks about
        for z in lo.z as i32..=hi.z as i32 {
            for x in lo.x as i32..=hi.x as i32 {
                if h.hold(v(x as f32 + 0.5, 0.5, z as f32 + 0.5)) < 0.3 {
                    k.put(x, 0, z, GREY_WOOD);
                }
            }
        }
        // one room and a bit, with a stove in it
        let (x0, x1, z0, z1) = (bx - 2, bx + 2, zc as i32 - 3, zc as i32 + 3);
        for y in 1..=3 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                    let light = a && y == 2 && (z - z0) % 2 == 1 || b && y == 2 && x == bx;
                    k.put(x, y, z, if light { WINDOW } else if a || b { side } else { AIR });
                }
            }
        }
        for z in z0 - 1..=z1 + 1 {
            for x in x0 - 1..=x1 + 1 {
                k.put(x, 4, z, st(roof, if x == x0 - 1 { shape::STAIR + E as u16 } else if x == x1 + 1 { shape::STAIR + W as u16 } else { shape::CUBE }));
            }
        }
        let inner = if s < 0 { x1 } else { x0 };
        k.door(inner, 1, zc as i32, if s < 0 { E } else { W }, DOOR_PLANK);
        // the plank ashore, and a gap in the rail for it
        for x in (if s < 0 { x1 + 1 } else { cx + 2 })..=(if s < 0 { cx - 2 } else { x0 - 1 }) {
            k.put(x, 0, zc as i32, GREY_WOOD);
            for y in 1..=3 {
                k.put(x, y, zc as i32, AIR);
            }
        }
        k.prop(p::BED, bx as f32 + s as f32 * 0.9, 1.0, z0 as f32 + 2.1, 0.0);
        k.prop(p::BED, bx as f32 + s as f32 * 0.9, 1.0, z1 as f32 - 1.1, 2.0);
        k.bench(ST_STOVE, if s < 0 { x1 - 1 } else { x0 + 1 }, 1, z1 - 1, N);
        k.prop(p::TRUNK, bx as f32 + 0.5 - s as f32 * 0.7, 1.0, z0 as f32 + 1.4, 2.0);
        k.put(bx, 3, zc as i32, st(LANTERN, 1));
        k.place("garret", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
        // what makes one theirs
        match (i + shift) % 4 {
            0 => {
                k.post(bx, zc as i32 + 1, 5, 7, IRON);
                k.put(bx, 8, zc as i32 + 1, st(IRON, shape::WALL));
                k.smoke(bx, 9, zc as i32 + 1);
            }
            1 => {
                // a mast with the sail put away on it, and a lamp that will not hang still
                let mz = z0 - 1;
                k.post(bx, mz, 1, 14, st(OAK, shape::POST));
                for a in 1..=7 {
                    k.put(bx, 6, mz + a, st(SAILCLOTH, shape::BEAM_Z));
                }
                k.strut((bx, 13, mz), (bx, 7, mz + 7), st(ROPE_BALE, shape::THIN));
                k.mover(v(bx as f32 + 0.5, 11.5, mz as f32 - 0.5), Motion::Swing { axis: 2, far: 0.3, every: 5.0, late: 0.2 }, vec![([0, 0, 0], CHAIN), ([0, -1, 0], st(LAMP_WARM, shape::POST))]);
            }
            2 => {
                for x in x0..=x1 {
                    if (x - bx).abs() != 1 {
                        k.put(x, 5, z0 + 1, st(CRATE, shape::SLAB));
                    }
                }
                k.prop(p::LAUNDRY, bx as f32 + 0.5, 5.0, zc + 1.5, 0.0);
            }
            _ => {
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        if (x + z) % 2 == 0 {
                            let f = k.pick(&[GOLDENROD, DAISY, DRY_GRASS, WILD_ROSE]);
                            k.put(x, 5, z, f);
                        }
                    }
                }
                k.prop(p::ROCKER, bx as f32 + 0.5, 5.0, zc, 1.0);
            }
        }
    }
    // the end of the jetty, where somebody has been fishing since before any of the boats came
    let e = d - 2;
    k.floor((cx - 4, e - 1, cx + 4, e), 0, |_, _| GREY_WOOD);
    for x in cx - 4..=cx + 4 {
        k.soft(x, 1, e, st(DRIFTWOOD, shape::FENCE));
    }
    k.prop(p::BENCH, cx as f32 + 0.5, 1.0, e as f32 - 0.4, 0.0);
    for (x, z) in [(cx - 1, 7), (cx + 1, 20), (cx - 4, e), (cx + 4, e)] {
        k.post(x, z, 1, 3, st(DEAD_LOG, shape::POST));
        k.put(x, 4, z, LANTERN);
    }
    bob(k, cx as f32 - 2.4, -0.3, 20.6, 0.1, 0.0);
    bob(k, cx as f32 + 3.0, -0.3, 33.0, 1.5, 0.4);
    k.prop(p::MAILBOX, cx as f32 - 2.0, 1.0, 4.4, 0.0);
    k.prop(p::BARREL, cx as f32 + 3.5, 1.0, 4.4, 0.0);
    k.sign(cx, 4, 6, N);
    for x in [cx - 2, cx + 2] {
        k.post(x, 6, 1, 4, st(DEAD_LOG, 0));
    }
    for x in cx - 2..=cx + 2 {
        k.put(x, 5, 6, st(HULL_RED, 0));
    }
    k.entry(cx, 0);
    k.far([cx - 10, 0, 8], [cx - 3, 5, 33], 0.1, SIDING_WHITE, ROOF_WOOD, true);
    k.far([cx + 4, 0, 8], [cx + 11, 5, 33], 0.1, SIDING_YELLOW, ROOF_WOOD, true);
}

/// A figure to go under a bowsprit: it leans out toward the street from (x, y, z), one hand raised with
/// something in it, and has the same face as all the others.
fn figure(x: f32, y: f32, z: f32, s: f32, robe: Id, hair: Id, flesh: Id) -> Vec<Lump> {
    let at = |a: f32, b: f32, c: f32| v(x + a * s, y + b * s, z - c * s);
    let mut f = vec![
        // the robe, streaming back into the wood it was cut from
        Lump::limb(at(0.0, -5.6, -2.6), at(0.0, -2.0, -0.6), 0.9 * s, 1.6 * s, robe),
        Lump::limb(at(0.0, -2.0, -0.6), at(0.0, 1.0, 0.9), 1.6 * s, 1.35 * s, robe),
        Lump::egg(at(0.0, 2.0, 1.3), v(1.95, 1.25, 1.2) * s, robe),
        // neck and head
        Lump::limb(at(0.0, 2.6, 1.6), at(0.0, 4.0, 2.2), 0.62 * s, 0.6 * s, flesh),
        Lump::egg(at(0.0, 4.9, 2.5), v(1.0, 1.3, 1.05) * s, flesh),
        // hair, blown back
        Lump::egg(at(0.0, 5.5, 1.9), v(1.3, 1.25, 1.15) * s, hair),
        Lump::limb(at(-0.9, 5.0, 1.5), at(-1.3, 2.4, -0.2), 0.7 * s, 0.4 * s, hair),
        Lump::limb(at(0.9, 5.0, 1.5), at(1.3, 2.4, -0.2), 0.7 * s, 0.4 * s, hair),
        // arms: one along the side, one held out
        Lump::limb(at(1.8, 2.2, 1.2), at(2.3, 0.0, 0.6), 0.62 * s, 0.55 * s, robe),
        Lump::limb(at(2.3, 0.0, 0.6), at(1.4, -1.8, 0.8), 0.55 * s, 0.42 * s, flesh),
        Lump::limb(at(-1.8, 2.2, 1.3), at(-2.5, 1.5, 3.0), 0.62 * s, 0.55 * s, robe),
        Lump::limb(at(-2.5, 1.5, 3.0), at(-2.2, 3.6, 4.0), 0.52 * s, 0.4 * s, flesh),
    ];
    // a scroll of gilt where the ship would begin
    f.push(Lump::limb(at(-1.6, -4.6, -2.0), at(1.6, -4.6, -2.0), 0.7 * s, 0.7 * s, GILT));
    f
}

/// Cut an eye into whatever faces the street here, looking for it from one row to another: a brow, and the
/// shadow under it.
fn eyelid(k: &mut Work, (x, y): (i32, i32), (z0, z1): (i32, i32)) {
    if let Some(z) = (z0..=z1).find(|z| k.c.is_solid(x, y, *z)) {
        k.put(x, y, z, st(id(k.c.get(x, y, z)), shape::STAIR_TOP + S as u16));
    }
}

fn figureheads(k: &mut Work) {
    k.sheet(30, 4);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let mx = cx as f32 + 0.5;
    let (x0, x1, z0, z1) = (3, w - 4, 9, d - 2);
    let planks = k.pick(&[TARRED, BATTEN_TAR, SIDING_BLACK]);
    k.footing((x0, z0, x1, z1), 0, COBBLE);
    k.floor((x0, z0, x1, z1), 0, |x, z| if (x + z) % 7 == 0 { DRIFTWOOD } else { GREY_WOOD });
    let up = 10;
    for y in 1..=up {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                let light = a && (z - z0) % 4 == 2 && (3..=7).contains(&y);
                k.put(x, y, z, if a && b { SIDING_WHITE } else if light { WINDOW } else if a || b { planks } else { AIR });
            }
        }
    }
    lid(k, (x0, z0, x1, z1), up, Roof::Steep, ROOF_SLATE);
    close(k, (x0, z0, x1, z0), up + 1, |x, y| if (x - cx).abs() <= 1 && (13..=17).contains(&y) { WINDOW } else { planks });
    close(k, (x0, z1, x1, z1), up + 1, |_, _| planks);
    // a door high enough for what goes out of it
    for y in 1..=7 {
        for x in cx - 2..=cx + 2 {
            k.put(x, y, z0, if y <= 6 - (x - cx).abs() / 2 { AIR } else { GILT });
        }
    }
    for x in [cx - 3, cx + 3] {
        k.post(x, z0 - 1, 1, 7, GILT);
        k.put(x, 8, z0 - 1, LANTERN);
    }
    k.sign(cx, 8, z0 - 1, N);
    // two that were never called for
    let robes = [SIDING_BLUE, SIDING_RED, SIDING_GREEN, SIDING_YELLOW, SIDING_WHITE];
    let q = k.r.below(5);
    let skin = [PLASTER_PINK, BIRCH, PLASTER_CREAM][k.r.below(3)];
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (x, y, z, big) = (mx + s * 7.0, 10.0, z0 as f32 - 0.6, 1.3);
        k.model(&figure(x, y, z, big, robes[(q + i * 2) % 5], [GILT, DARK_OAK][i], skin), 0.5);
        // eyes shut. Everybody asks for them open, and they come out shut
        for a in [-1, 1] {
            eyelid(k, (x.floor() as i32 + a, 16), (z0 - 7, z0));
        }
        // a lamp for the one, for the other a fork to spear whatever comes to it
        let (hx, hz) = ((x - 2.2 * big).floor() as i32, (z - 4.0 * big).floor() as i32);
        if i == 0 {
            k.put(hx, 15, hz, st(GILT, shape::POST));
            k.put(hx, 16, hz, LAMP_WARM);
            k.put(hx, 17, hz, st(GILT, shape::SLAB));
        } else {
            for y in 8..=19 {
                k.soft(hx, y, hz, st(GILT, shape::POST));
            }
            for a in -1..=1 {
                k.put(hx + a, 20, hz, if a == 0 { GILT } else { st(GILT, shape::SLAB_TOP) });
                k.put(hx + a, 21, hz, st(GILT, shape::POST));
                k.put(hx + a, 22, hz, st(GILT, shape::THIN));
            }
        }
        for y in 1..=3 {
            k.put(x.floor() as i32, y, z0 - 1, if y == 3 { GILT } else { st(GILT, shape::POST) });
        }
    }
    // the one that is not finished: only the head yet, on its back in the shavings, as long as a boat
    let raw = BIRCH;
    let hz = z0 as f32 + 8.0;
    k.model(&[
        Lump::egg(v(mx, 2.6, hz), v(3.0, 2.5, 4.0), raw),
        Lump::egg(v(mx, 4.7, hz + 0.6), v(0.75, 0.9, 1.3), raw),
        Lump::limb(v(mx - 1.2, 4.7, hz + 2.2), v(mx + 1.2, 4.7, hz + 2.2), 0.5, 0.5, raw),
        Lump::limb(v(mx - 2.0, 4.3, hz - 0.9), v(mx - 0.8, 4.7, hz - 0.8), 0.6, 0.6, raw),
        Lump::limb(v(mx + 2.0, 4.3, hz - 0.9), v(mx + 0.8, 4.7, hz - 0.8), 0.6, 0.6, raw),
        Lump::limb(v(mx, 1.8, hz + 3.6), v(mx, 1.8, hz + 5.6), 1.7, 1.9, raw),
    ], 0.7);
    for z in [hz as i32 - 2, hz as i32 + 3] {
        for x in cx - 3..=cx + 3 {
            k.soft(x, 1, z, st(DARK_OAK, shape::BEAM_X));
        }
    }
    // planks round it to stand on, a stage above, and the way up
    k.bench(ST_SAW, x0 + 2, 1, z0 + 4, E);
    k.bench(ST_WORKBENCH, x0 + 1, 1, z0 + 9, E);
    k.bench(ST_WORKBENCH, x1 - 1, 1, z0 + 5, W);
    for (t, x, z, f) in [(p::LOG_PILE, x1 as f32 - 0.8, z0 as f32 + 9.5, 3.0), (p::BUCKET, x1 as f32 - 0.5, z0 as f32 + 2.5, 0.0), (p::EASEL, x0 as f32 + 1.6, z0 as f32 + 1.8, 1.0), (p::BUST, x0 as f32 + 1.5, z0 as f32 + 12.0, 1.0), (p::BUST, x0 as f32 + 1.5, z0 as f32 + 13.5, 1.0)] {
        k.prop(t, x, 1.0, z, f);
    }
    k.place("joinery", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    let gz = z1 - 4;
    k.floor((x0 + 1, gz, x1 - 1, z1 - 1), 5, |_, _| GREY_WOOD);
    k.flight((x1 - 1, 1, gz - 5), S, 5, 1, GREY_WOOD, KEEP);
    for x in x0 + 1..x1 - 1 {
        k.put(x, 6, gz, st(DRIFTWOOD, shape::FENCE));
    }
    k.room("garret", (x0 + 1, gz + 1, x1 - 2, z1 - 1), 6, 10);
    for (x, z) in [(cx - 4, z0 + 4), (cx + 4, z0 + 4), (cx - 4, z0 + 11), (cx + 4, z0 + 11)] {
        let top = (8..20).find(|y| !k.free(x, *y, z)).unwrap_or(10);
        k.hang(x, top - 1, z, top - 7, st(LANTERN, 1));
    }
    // a wing on its way up to be fitted
    let wing = cast_model(&[Lump::limb(v(0.5, 0.5, 0.5), v(0.5, 1.4, 3.4), 0.9, 0.5, GILT), Lump::limb(v(0.5, 0.2, 1.0), v(0.5, -1.4, 3.6), 0.7, 0.3, GILT)], 0.6);
    k.mover(v(mx, 9.5, z0 as f32 + 5.5), Motion::Swing { axis: 1, far: 0.5, every: 13.0, late: 0.0 }, wing);
    for y in 11..19 {
        k.soft(cx, y, z0 + 5, CHAIN);
    }
    k.floor((cx - 2, 0, cx + 2, z0 - 1), 0, |x, z| if (x + z) % 4 == 0 { GRAVEL } else { FIELD_STONE });
    k.entry(cx, 0);
    k.far([x0, 0, z0], [x1 + 1, up + 1, z1 + 1], 0.0, planks, ROOF_SLATE, true);
    k.far([x0, up + 1, z0], [x1 + 1, up + 13, z1 + 1], 0.9, ROOF_SLATE, ROOF_SLATE, false);
}

fn fog_signal(k: &mut Work) {
    // it calls once a minute. Whatever answers has been getting nearer the note
    k.sheet(34, 6);
    let (cx, cz) = (k.w / 2, 12);
    let (mx, mz) = (cx as f32 + 0.5, cz as f32 + 0.5);
    let high = 11;
    let coat = if k.o.tier == 0 { FIELD_STONE } else { PLASTER_WHITE };
    // a round house of one room over another
    let line = Line::new(&[(6.2, 0.0), (5.6, 4.0), (5.1, 8.0), (5.0, high as f32)]).bare();
    k.disc(cx as f32, cz as f32, 7.0, 0, FIELD_STONE);
    for y in -5..0 {
        k.disc(cx as f32, cz as f32, 6.0, y, FIELD_STONE);
    }
    k.lathe(v(mx, 1.0, mz), 1, &line, Some(1.0), |p| if p.y < 2.0 { TARRED } else if (p.y as i32 / 3) % 2 == 1 && coat == PLASTER_WHITE { SIDING_RED } else { coat });
    k.disc(cx as f32, cz as f32, 5.0, 0, GREY_WOOD);
    k.disc(cx as f32, cz as f32, 4.0, 6, GREY_WOOD);
    k.disc(cx as f32, cz as f32, 7.0, high + 1, GREY_WOOD);
    for y in 7..=high {
        k.disc(cx as f32, cz as f32, 4.0, y, AIR);
    }
    for y in 1..=5 {
        k.disc(cx as f32, cz as f32, 4.0, y, AIR);
    }
    // up through the middle of it
    k.winding((cx, cz), 0, 0, high + 1, IRON, STEEL_DARK);
    k.ring(cx as f32, cz as f32, 6.0, 7.0, high + 2, st(BARS, shape::PANE));
    for (a, b) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
        k.strut((cx + a, high - 2, cz + b), (cx + a * 5 / 4, high, cz + b * 5 / 4), DARK_OAK);
    }
    k.door(cx, 1, cz - 6, N, DOOR_RED);
    k.gap((cx, 1, cz - 5), N, 1, 2);
    k.gap((cx, 1, cz - 7), N, 1, 3);
    k.put(cx, 3, cz - 7, st(ROOF_RED, shape::STAIR + S as u16));
    k.put(cx + 1, 2, cz - 7, LANTERN);
    for (dir, y) in [(E, 3), (W, 3), (N, 8), (S, 8), (E, 8), (W, 8)] {
        let (dx, dz) = DIR[dir];
        for h in 0..2 {
            for q in 3..8 {
                if !k.free(cx + dx * q, y + h, cz + dz * q) {
                    k.put(cx + dx * q, y + h, cz + dz * q, WINDOW);
                }
            }
        }
    }
    // the engine below, whoever keeps it above
    k.bench(ST_GENERATOR, cx - 3, 1, cz + 1, E);
    k.bench(ST_LEVER, cx + 3, 1, cz - 1, W);
    k.prop(p::TOOLBOX, mx + 2.4, 1.0, mz + 1.6, 0.4);
    k.prop(p::LOCKER, mx - 2.4, 1.0, mz - 2.2, 1.0);
    k.place("boiler", (cx - 3, cz - 3, cx + 3, cz + 3), 1);
    k.prop(p::BED, mx - 2.6, 7.0, mz + 0.2, 0.0);
    k.bench(ST_DESK, cx + 3, 7, cz, W);
    k.prop(p::STOOL, mx + 1.6, 7.0, mz + 1.7, 0.0);
    k.prop(p::RADIO, mx - 0.4, 7.0, mz + 3.0, 0.0);
    k.place("keeper", (cx - 3, cz - 3, cx + 3, cz + 3), 7);
    for y in [5, high] {
        k.soft(cx + 2, y, cz - 2, st(LANTERN, 1));
    }
    // air, kept in two iron bottles as large as boats, and the pipes that take it up
    for s in [-1.0f32, 1.0] {
        let x = mx + s * 7.6;
        k.lathe(v(x, 2.9, 5.0), 2, &Line::new(&[(0.6, 0.0), (1.9, 1.0), (2.1, 3.0), (2.1, 9.0), (1.9, 11.0), (0.6, 12.0)]), None, |p| if ((p.z - 5.0) as i32) % 4 == 1 { BRASS } else { RIVETED });
        for z in [7, 14] {
            k.fill(((x - 1.0) as i32, 0, z), ((x + 1.0) as i32, 1, z), COBBLE);
        }
        let (a, b) = ((mx + s * 7.0) as i32, (mx + s * 4.6) as i32);
        k.post(a, cz + 1, 5, high - 1, st(BRASS, shape::POST));
        k.strut((a, high - 1, cz + 1), (b, high - 1, cz + 1), st(BRASS, shape::BEAM_X));
    }
    // the horn, on a turntable, looking the whole way round and back
    let horn = Line::new(&[(0.9, 0.0), (1.0, 3.0), (1.4, 6.0), (2.4, 8.4), (4.1, 10.4), (5.0, 11.2)]);
    let far = move |p: Vec3| { let q = p - v(0.5, 0.5, 4.5); horn.far(q.x.hypot(q.y), -q.z, true) };
    let mut b = cast(v(-6.0, -6.0, -8.0), v(7.0, 7.0, 6.0), |p| { let q = far(p); q.max(-1.0 - q).max(-6.4 - p.z) }, |p| if (p.x - 0.5).hypot(p.y - 0.5) > 3.9 { BRASS } else if (p.z as i32).rem_euclid(5) == 0 { BRASS } else { SIDING_RED });
    for y in -4..=-1i16 {
        b.push(([0, y, 0], if y == -4 { BRASS } else { IRON }));
        b.push(([0, y, -1], st(IRON, 0)));
    }
    // in the throat of it, a light, so that one can see where not to be
    b.push(([0, 0, -2], LAMP_WARM));
    k.mover(v(mx, high as f32 + 7.5, mz), Motion::Swing { axis: 1, far: 1.4, every: 48.0, late: 0.0 }, b);
    k.put(cx, high + 2, cz, IRON);
    k.floor((cx - 1, 0, cx + 1, cz - 7), 0, |_, _| GRAVEL);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 5, 0, cz - 5], [cx + 6, high + 2, cz + 6], 0.1, coat, GREY_WOOD, true);
    k.far([cx - 4, high + 2, cz - 7], [cx + 5, high + 12, cz + 5], 0.3, SIDING_RED, BRASS, false);
}

/// The tail of a fish standing on its head in something, this high, turned so far from the street.
fn tail(at: Vec3, l: f32, turn: f32, m: Id) -> Vec<Lump> {
    let q = |a: f32, b: f32| at + v(a * turn.cos(), b, a * turn.sin());
    let (neck, lean) = (q(l * 0.03, l * 0.62), 0.16);
    vec![
        Lump::egg(q(0.0, l * 0.1), v(l * 0.24, l * 0.36, l * 0.17), m),
        Lump::limb(q(0.0, l * 0.3), neck, l * 0.17, l * 0.07, m),
        Lump::limb(neck, q(-l * 0.34, l * (1.0 - lean)), l * 0.09, l * 0.05, m),
        Lump::limb(neck, q(l * 0.38, l), l * 0.09, l * 0.05, m),
        Lump::limb(neck, q(l * 0.02, l * 0.76), l * 0.09, l * 0.07, m),
    ]
}

fn cannery(k: &mut Work) {
    k.sheet(36, 12);
    let (w, d) = (k.w, k.d);
    let (x0, x1, z0, z1) = (3, w - 6, 5, 25);
    let cx = (x0 + x1) / 2;
    let sheet = [CORRUGATED_RUST, CORRUGATED, CORRUGATED, SIDING_WHITE][k.o.tier.min(3) as usize];
    let band = k.pick(&[SIDING_RED, SIDING_TEAL, SIDING_BLUE]);
    k.floor((0, 0, w - 1, 5), 0, |x, z| if (x + z) % 5 == 0 { GRAVEL } else { COBBLE });
    k.floor((x0 - 1, 5, w - 2, z1 + 2), 0, |x, z| if (x + z * 3) % 11 == 0 { DRIFTWOOD } else { GREY_WOOD });
    for z in (6..=z1 + 2).step_by(5) {
        for x in (x0..w - 1).step_by(5) {
            k.post(x, z, -12, -1, DEAD_LOG);
            k.put(x, -1, z, BARNACLES);
        }
    }
    let up = 8;
    for y in 1..=up {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                let glass = (5..=6).contains(&y) && (if a { z - z0 } else { x - x0 }) % 4 != 0;
                k.put(x, y, z, if a && b { STEEL_DARK } else if a || b { if glass { WINDOW } else if y == 3 { band } else { sheet } } else { AIR });
            }
        }
    }
    k.floor((x0 + 1, z0 + 1, x1 - 1, z1 - 1), 0, |x, z| if (x + z) % 2 == 0 { TILE_WHITE } else { TILE_SLATE });
    lid(k, (x0, z0, x1, z1), up, Roof::Saw, CORRUGATED);
    for z in [z0, z1] {
        close(k, (x0, z, x1, z), up + 1, |_, _| sheet);
    }
    for x in [x0, x1] {
        close(k, (x, z0, x, z1), up + 1, |_, _| sheet);
    }
    // the tin, opened, on the roof over the door. One is meant to be hungry
    let (tx, ty, tz) = (cx as f32 + 0.5, up as f32 + 4.0, z0 as f32 + 3.0);
    let half = v(7.4, 2.4, 3.6);
    let tin = move |p: Vec3| {
        let q = (p - v(tx, ty, tz)).abs() - (half - 1.6);
        q.x.max(0.0).hypot(q.z.max(0.0)) + q.x.max(q.z).min(0.0) - 1.6
    };
    k.sculpt(v(tx, ty, tz) - half - 1.0, v(tx, ty, tz) + half + 1.0, |p| { let q = tin(p); let side = q.max((p.y - ty).abs() - half.y); side.max(-(q + 1.0).max(ty - half.y + 1.0 - p.y)) }, |p| if (p.y - ty).abs() < 1.2 { band } else { BRASS });
    // its lid, rolled back on the key
    k.sculpt(v(tx + 3.0, ty, tz - 5.0), v(tx + 11.0, ty + 7.0, tz + 5.0), |p| (((p.x - tx - half.x + 0.4).hypot(p.y - ty - half.y - 1.2) - 1.3).abs() - 0.45).max((p.z - tz).abs() - half.z + 0.2), |_| BRASS);
    for i in 0..5 {
        let f = tail(v(tx - 5.0 + i as f32 * 2.4, ty + 0.4, tz - 0.8 + (i % 2) as f32 * 1.5), 6.6 + (i * 2 % 3) as f32 * 0.8, 0.25 - (i % 3) as f32 * 0.25, if i % 2 == 0 { ROOF_ZINC } else { STEEL });
        k.model(&f, 0.5);
    }
    for x in [cx - 6, cx + 6] {
        for z in [z0 + 1, z0 + 5] {
            k.post(x, z, up + 1, (ty - half.y) as i32, STEEL_DARK);
        }
    }
    // big doors to the road, and an office with a window to be shouted at through
    for y in 1..=5 {
        for x in cx - 2..=cx + 2 {
            k.put(x, y, z0, if y == 5 { HAZARD } else { AIR });
        }
    }
    for x in [cx - 3, cx + 3] {
        k.put(x, 4, z0 - 1, LANTERN);
    }
    k.sign(cx, 6, z0 - 1, N);
    // the line: gutted, packed, closed, cooked. Rollers turn under it all day
    let (lz0, lz1) = (z0 + 6, z1 - 5);
    for (i, x) in [cx - 6, cx, cx + 6].into_iter().enumerate() {
        for z in lz0..=lz1 {
            k.put(x, 1, z, st(STEEL_DARK, if z == lz0 || z == lz1 { shape::CUBE } else { shape::SLAB }));
        }
        for z in (lz0 + 1..lz1).step_by(2) {
            k.mover(v(x as f32 + 0.5, 1.95, z as f32 + 0.5), Motion::Spin { axis: if i == 1 { 3 } else { 0 }, rate: 0.5 }, vec![([0, 0, 0], st(STEEL, shape::BEAM_X))]);
        }
        let tins = (0..3i16).map(|q| ([0, 0, q * 2], st(BRASS, shape::SLAB))).collect();
        k.mover(v(x as f32 + 0.5, 2.7, lz0 as f32 + 1.5), Motion::Slide { axis: 2, far: (lz1 - lz0 - 7) as f32, every: 9.0 + i as f32 * 2.0, rest: 0.08, late: i as f32 * 0.3 }, tins);
        // the press that puts the lids on
        let pz = (lz0 + lz1) / 2;
        for a in [-1, 1] {
            k.post(x + a, pz, 1, 5, st(RIVETED, shape::POST));
        }
        k.fill((x - 1, 6, pz), (x + 1, 7, pz), RIVETED);
        k.mover(v(x as f32 + 0.5, 4.5, pz as f32 + 0.5), Motion::Slide { axis: 4, far: 0.9, every: 2.6, rest: 0.1, late: i as f32 * 0.37 }, vec![([0, 0, 0], HAZARD), ([0, 1, 0], st(STEEL, shape::POST))]);
    }
    for (b, x, z, f) in [(ST_BUTCHER, cx - 7, lz0 + 1, W), (ST_BUTCHER, cx - 7, lz1 - 2, W), (ST_WORKBENCH, cx + 1, lz0 + 1, E), (ST_WORKBENCH, cx + 1, lz1 - 2, E), (ST_SEWING, cx + 7, lz0 + 1, E), (ST_SEWING, cx + 7, lz1 - 2, E)] {
        k.bench(b, x, 1, z, f);
    }
    for i in 0..4 {
        let x = x0 as f32 + 1.8 + i as f32 * 2.0;
        k.prop(p::BARREL, x, 1.0, z1 as f32 - 0.6, 0.0);
        k.prop(if i == 3 { p::LIMB_CRATE } else { p::CRATE_S }, x1 as f32 - 0.8 - i as f32 * 1.6, 1.0, z1 as f32 - 0.6, 0.0);
    }
    k.bench(ST_DESK, x1 - 1, 1, z0 + 2, W);
    k.prop(p::FILES, x1 as f32 - 0.5, 1.0, z0 as f32 + 3.6, 3.0);
    k.prop(p::CLOCK, cx as f32 + 0.5, 4.0, z1 as f32 - 0.1, 0.0);
    k.place("factory", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    for x in [cx - 6, cx, cx + 6] {
        for z in [lz0 - 2, lz1 + 1] {
            if let Some(y) = (up..up + 8).find(|y| !k.free(x, *y, z)) {
                k.hang(x, y - 1, z, y - 6, st(LANTERN, 1));
            }
        }
    }
    // out at the side the wheel that lifts the catch out of the water, a bucket at a time
    let (wx, wy, wz) = (x1 as f32 + 3.0, 3.5, 17.5);
    let r = 5.0;
    k.gear(v(wx, wy, wz), 4, 0, 0.05, GREY_WOOD, IRON);
    for i in 0..8 {
        let b = vec![([0, 0, 0], st(DARK_OAK, shape::SLAB)), ([0, 0, -1], st(DARK_OAK, shape::PLATE + S as u16)), ([0, 0, 1], st(DARK_OAK, shape::PLATE + N as u16))];
        k.mover(v(wx, wy, wz), Motion::Ring { axis: 0, r, rate: 0.05, late: i as f32 / 8.0 }, b);
    }
    for z in 11..=24 {
        for x in x1 + 1..=x1 + 4 {
            k.put(x, 0, z, if x > x1 + 1 && x < x1 + 4 { AIR } else { GREY_WOOD });
        }
        k.put(x1 + 1, 1, z, st(BARS, shape::PANE));
    }
    for z in [10, 25] {
        for x in x1 + 1..=x1 + 4 {
            k.put(x, 0, z, GREY_WOOD);
        }
    }
    for z in [14, 21] {
        k.strut((x1 + 4, 0, z), (x1 + 4, 3, 17), DARK_OAK);
    }
    k.put(x1 + 4, 3, 17, DARK_OAK);
    k.put(x1 + 1, 3, 17, DARK_OAK);
    k.fill((x1 - 1, 6, 16), (x1 + 1, 6, 18), st(STEEL_DARK, shape::SLAB));
    // the stack, and a landing to be sick from
    let (sx, sz) = (x0 + 3, z1 - 3);
    k.turned(sx as f32, up + 1, sz as f32, 15, BROWN_BRICK, |y| 1.6 - y * 0.4);
    k.put(sx, up + 16, sz, AIR);
    k.smoke(sx, up + 17, sz);
    k.gap((cx - 1, 1, z1), S, 1, 3);
    k.gap((cx, 1, z1), S, 1, 3);
    k.rail((x0 - 1, z1 + 1, w - 2, z1 + 2), 1, st(BARS, shape::PANE));
    for x in x0 - 1..w - 1 {
        k.put(x, 1, z1 + 1, AIR);
    }
    k.prop(p::BENCH, cx as f32 + 4.5, 1.0, z1 as f32 + 1.6, 0.0);
    bob(k, x0 as f32 + 2.0, -0.3, z1 as f32 + 5.0, 1.4, 0.3);
    k.entry(cx, 0);
    let _ = d;
    k.far([x0, 0, z0], [x1 + 1, up + 3, z1 + 1], 0.0, sheet, CORRUGATED, true);
    k.far([cx - 7, up + 2, z0], [cx + 8, up + 12, z0 + 7], 0.2, band, BRASS, false);
    k.far([sx - 1, up, sz - 1], [sx + 2, up + 16, sz + 2], 0.2, BROWN_BRICK, BROWN_BRICK, false);
}

fn sterncastle(k: &mut Work) {
    // she came up the beach in the great storm with nobody aboard, and the kettle on. They have kept the kettle on
    k.sheet(48, 11);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let mx = cx as f32 + 0.5;
    let (z0, z1) = (5, d - 5);
    let gilt = if k.o.tier >= 2 { GILT } else { SIDING_YELLOW };
    let paint = [SIDING_BLUE, SIDING_RED, SIDING_GREEN][k.r.below(3)];
    let line = Line::new(&[(5.6, 0.0), (7.6, 3.0), (9.2, 7.0), (9.0, 11.0), (8.0, 15.5), (7.4, 20.0)]).open();
    let planks = move |p: Vec3| if p.y < 2.0 { BARNACLES } else if p.y < 7.0 { TARRED } else if (p.y as i32) % 6 == 1 { gilt } else if p.y < 13.0 { paint } else { TARRED };
    k.footing((cx - 6, z0, cx + 6, z1), 0, COBBLE);
    k.vault(v(mx, 1.0, z0 as f32), v(mx, 1.0, z1 as f32 + 1.0), &line, Some(1.0), planks);
    let floors = [0, 7, 13, 19];
    let wide = |y: i32| line.at(y as f32);
    for (f, y) in floors.into_iter().enumerate() {
        for z in z0..=z1 {
            for x in cx - 9..=cx + 9 {
                if (x as f32 + 0.5 - mx).abs() < wide(y) - 0.7 {
                    k.put(x, y, z, if f == 0 { DARK_OAK } else { GREY_WOOD });
                }
            }
        }
    }
    // the stern, which looks at the street, and the end where the rest of her was
    for (z, stern) in [(z0, true), (z1, false)] {
        for y in 1..20 {
            for x in cx - 9..=cx + 9 {
                let q = (x as f32 + 0.5 - mx).abs();
                if q > wide(y - 1) - 0.4 || floors.contains(&y) {
                    if q <= wide(y - 1) - 0.4 {
                        k.put(x, y, z, if stern { gilt } else { DARK_OAK });
                    }
                    continue;
                }
                let a = (x - cx).abs();
                let glass = stern && (matches!(y, 9..=11) && a % 3 != 0 && q < wide(y) - 1.6 || matches!(y, 15..=17) && a % 2 == 1 && q < wide(y) - 1.6) || !stern && matches!(y, 9..=10 | 15..=16) && a % 4 == 2;
                k.put(x, y, z, if glass { GLASS_AMBER } else if stern && y > 7 { if (9..=11).contains(&y) || (15..=17).contains(&y) { SIDING_WHITE } else { paint } } else if y < 2 { BARNACLES } else { TARRED });
            }
        }
    }
    // two galleries across the stern, one above the other
    for (y, m) in [(7, gilt), (13, gilt)] {
        let r = wide(y) as i32 + 1;
        for x in cx - r..=cx + r {
            k.put(x, y, z0 - 1, m);
            k.put(x, y, z0 - 2, st(m, shape::SLAB_TOP));
            k.put(x, y - 1, z0 - 1, st(m, shape::STAIR_TOP + S as u16));
            k.put(x, y + 1, z0 - 2, BALUSTER);
            if (x - cx).abs() % 4 == 0 {
                k.put(x, y - 1, z0 - 2, st(m, shape::STAIR_TOP + S as u16));
            }
        }
        for x in [cx - r, cx + r] {
            k.put(x, y + 1, z0 - 1, BALUSTER);
            for h in 1..=5 {
                k.put(x, y + h, z0 - 2, st(m, shape::POST));
            }
        }
        for x in cx - r..=cx + r {
            k.put(x, y + 6, z0 - 2, st(paint, shape::SLAB_TOP));
        }
    }
    // the taffrail: something carved with too many arms, and the three lanterns
    for x in cx - 8..=cx + 8 {
        let a = (x - cx).abs();
        let h = 20 + (6 - a).max(0) / 2;
        for y in 20..=h {
            k.put(x, y, z0, if y == h { gilt } else { paint });
        }
        k.put(x, h + 1, z0, st(gilt, shape::SLAB));
    }
    let mut arms = vec![Lump::egg(v(mx, 21.0, z0 as f32 - 0.2), v(1.5, 1.7, 1.0), gilt)];
    for i in 0..8 {
        let s = if i % 2 == 0 { -1.0 } else { 1.0 };
        let q = 1.0 + (i / 2) as f32;
        arms.extend(lumps(&[(v(mx + s * 0.9, 20.6, z0 as f32 - 0.4), 0.55), (v(mx + s * (1.4 + q * 0.9), 21.6 - q * 0.7, z0 as f32 - 0.6), 0.45), (v(mx + s * (2.6 + q * 1.1), 19.0 + (i % 3) as f32, z0 as f32 - 0.5), 0.3)], gilt));
    }
    k.model(&arms, 0.3);
    for (x, h) in [(cx - 6, 22), (cx, 25), (cx + 6, 22)] {
        k.post(x, z0 + 1, h - 2, h, st(gilt, shape::POST));
        for y in h + 1..=h + 2 {
            k.put(x, y, z0 + 1, LAMP_WARM);
        }
        for (dx, dz) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            for y in h + 1..=h + 2 {
                k.put(x + dx, y, z0 + 1 + dz, st(gilt, shape::THIN));
            }
        }
        k.cone(x as f32, h + 3, z0 as f32 + 1.0, 1.6, 2, 0.0, gilt, Some(st(gilt, shape::THIN)));
    }
    // the rudder, and the doors on either side of it where the sea came in
    for y in 1..=6 {
        for z in z0 - 3..z0 {
            if z >= z0 - 3 + (y - 1) / 3 {
                k.put(cx, y, z, if y == 2 || y == 5 { IRON } else { DARK_OAK });
            }
        }
    }
    for x in [cx - 3, cx + 3] {
        for a in -1..=1 {
            k.put(x + a, 4, z0 - 1, st(gilt, shape::STAIR + S as u16));
        }
        k.door(x, 1, z0, N, DOOR_RED);
        k.put(x + (x - cx).signum() * 2, 3, z0 - 1, LANTERN);
        k.floor((x - 1, 0, x + 1, z0 - 1), 0, |x, z| if (x + z) % 3 == 0 { GRAVEL } else { COBBLE });
    }
    k.sign(cx - 3, 5, z0 - 1, N);
    // gun ports along the sides; one can still smell it
    for s in [-1, 1] {
        for z in (z0 + 3..z1 - 1).step_by(4) {
            for (y, glass) in [(4, true), (10, true), (16, true)] {
                let Some(q) = (4..11).rev().find(|q| k.c.is_solid(cx + s * q, y, z)) else { continue };
                k.put(cx + s * q, y, z, if glass { WINDOW } else { DARK_OAK });
                if y == 4 {
                    k.put(cx + s * (q + 1), y + 1, z, st(HULL_RED, shape::STAIR + if s > 0 { W } else { E } as u16));
                }
            }
        }
        // ribs where she broke
        for i in 0..3 {
            let z = z1 as f32 + 1.8 + i as f32 * 1.3;
            let top = 13.0 - i as f32 * 4.0;
            k.sculpt(v(0.0, 0.0, z - 1.0), v(w as f32, top, z + 1.0), |p| ((line.far((p.x - mx).abs(), p.y - 1.0, false) + 0.4).abs() - 0.45).max((p.z - z).abs() - 0.45).max(p.y - top), |_| DEAD_LOG);
        }
    }
    // the way up, a flight to a deck, always on the left hand
    let sx = cx + 6;
    k.flight((sx, 1, z0 + 6), S, 7, 1, DARK_OAK, KEEP);
    k.flight((sx, 8, z0 + 14), N, 6, 1, DARK_OAK, KEEP);
    k.flight((sx - 1, 14, z0 + 7), S, 6, 1, DARK_OAK, KEEP);
    // the hold is the tavern
    k.room("tavern", (cx - 6, z0 + 1, cx + 5, z1 - 1), 1, 7);
    for z in [z0 + 5, z0 + 11, z0 + 17] {
        k.hang(cx - 3, 6, z, 2, st(LANTERN, 1));
        k.hang(cx + 2, 6, z, 1, st(LANTERN, 1));
        for x in cx - 7..=cx + 7 {
            if k.free(x, 6, z - 2) {
                k.put(x, 6, z - 2, st(DARK_OAK, shape::BEAM_X));
            }
        }
    }
    // beds above, two to a side and a passage between the ones that creak
    let (y, r) = (8, 7);
    for z in z0 + 1..z1 {
        for h in 0..5 {
            for x in [cx - 1, cx + 3] {
                if x < sx - 1 {
                    k.put(x, y + h, z, PANEL_DARK);
                }
            }
        }
    }
    let half = (z0 + z1) / 2;
    for h in 0..5 {
        for x in cx - r..cx - 1 {
            k.put(x, y + h, half, PANEL_DARK);
        }
    }
    for z in [z0 + 4, half + 3] {
        k.door(cx - 1, y, z, E, DOOR_DARK);
    }
    k.door(cx + 3, y, z0 + 9, W, DOOR_DARK);
    k.room("guestroom", (cx - r, z0 + 1, cx - 2, half - 1), y, y + 5);
    k.room("guestroom", (cx - r, half + 1, cx - 2, z1 - 1), y, y + 5);
    k.place("hall", (cx, z0 + 1, cx + 2, z1 - 1), y);
    for z in [z0 + 3, half, z1 - 3] {
        k.put(cx + 1, y + 4, z, st(LANTERN, 1));
        k.put(sx, y + 4, z.min(z0 + 5), st(LANTERN, 1));
    }
    // the great cabin, and the best table in town, for whoever asks no questions of the captain
    k.room("lounge", (cx - 6, z0 + 1, cx + 4, z0 + 9), 14, 19);
    k.prop(p::GLOBE, mx + 4.6, 14.0, z0 as f32 + 1.6, 0.0);
    for x in cx - 7..=cx + 7 {
        for h in 0..5 {
            if k.free(x, 14 + h, half + 2) && !(cx + 1..=cx + 2).contains(&x) {
                k.put(x, 14 + h, half + 2, PANEL_DARK);
            }
        }
    }
    k.room("study", (cx - 6, half + 3, cx + 3, z1 - 1), 14, 19);
    k.put(cx, 18, z0 + 5, st(LANTERN, 1));
    // the deck over all of it, with a mast that still has a sail on it
    for z in z0 + 1..=z1 {
        for s in [-1, 1] {
            let x = cx + s * (wide(19) as i32);
            k.put(x, 19, z, TARRED);
            k.put(x, 20, z, if z == z1 { TARRED } else { BALUSTER });
        }
    }
    for x in cx - 7..=cx + 7 {
        k.put(x, 20, z1, st(DARK_OAK, shape::FENCE));
    }
    let mz = half + 2;
    k.post(cx, mz, 20, 42, st(DARK_OAK, 0));
    k.floor((cx - 2, mz - 2, cx + 2, mz + 2), 34, |x, z| st(DARK_OAK, if x == cx && z == mz { 0 } else { shape::SLAB_TOP }));
    for (y, r) in [(29, 8), (38, 5)] {
        for x in cx - r..=cx + r {
            k.put(x, y, mz - 1, st(DARK_OAK, shape::BEAM_X));
            if x != cx {
                k.put(x, y - 1, mz - 1, st(SAILCLOTH, if (x - cx) % 3 == 0 { shape::BEAM_X } else { shape::CUBE }));
            }
        }
    }
    for s in [-1, 1] {
        for q in 0..14 {
            k.soft(cx + s * (7 - q / 2), 21 + q, mz + 1, st(IRON, shape::THIN));
        }
    }
    let flag: Vec<([i16; 3], State)> = (1..=4i16).flat_map(|z| (0..=2i16).filter(move |y| (y - 1).abs() * 3 <= 6 - z).map(move |y| ([0, y, z], st(if y == 1 { SAILCLOTH } else { AWNING_RED }, shape::PLATE + E as u16)))).collect();
    k.mover(v(mx, 40.5, mz as f32 + 0.5), Motion::Swing { axis: 1, far: 0.4, every: 4.0, late: 0.0 }, flag);
    k.prop(p::BENCH, mx - 4.0, 20.0, z0 as f32 + 3.5, 2.0);
    k.prop(p::BENCH, mx + 3.0, 20.0, z1 as f32 - 1.6, 0.0);
    // and under the hold a cellar with a tide in it
    let (bx0, bx1, bz0, bz1) = (cx - 8, cx + 8, z0 + 3, z1 - 1);
    k.fill((bx0 - 1, -10, bz0 - 1), (bx1 + 1, -1, bz1 + 1), COBBLE);
    k.fill((bx0, -7, bz0), (bx1, -2, bz1), AIR);
    k.floor((bx0, bz0, bx1, bz1), -8, |x, z| if (x + z * 2) % 7 == 0 { BARNACLES } else { FIELD_STONE });
    k.fill((bx0, -9, bz0), (cx - 4, -8, bz1), WATER);
    for z in [bz0 + 3, bz0 + 9] {
        for x in [cx - 3, cx + 7] {
            k.post(x, z, -7, -2, DARK_OAK);
        }
        for x in cx - 3..=cx + 7 {
            k.put(x, -2, z, st(DARK_OAK, shape::BEAM_X));
        }
        k.put(cx + 1, -3, z, st(LANTERN, 1));
    }
    k.flight((cx + 2, -7, z1 - 10), S, 8, 1, FIELD_STONE, KEEP);
    k.rail((cx + 1, z1 - 6, cx + 3, z1 - 1), 1, st(DARK_OAK, shape::FENCE));
    for z in z1 - 3..z1 {
        k.put(cx + 2, 1, z, AIR);
        k.put(cx + 1, 1, z, AIR);
    }
    for (t, x, z) in [(p::BARREL, 6, 1), (p::BARREL, 7, 1), (p::BARREL, 7, 2), (p::CRATE_S, 5, 1), (p::TRUNK, 6, 7), (p::CRATE_S, 0, 1), (p::SACK, 0, 2), (p::GOLD_BARS, 7, 12)] {
        k.prop(t, (cx + x) as f32 + 0.5, -7.0, (bz0 + z) as f32 + 0.5, 0.0);
    }
    k.place("cellar", (cx - 3, bz0, bx1, bz1), -7);
    bob(k, cx as f32 - 6.0, -8.2, bz0 as f32 + 6.0, 0.0, 0.0);
    k.entry(cx - 3, 0);
    k.storeys = 4;
    k.far([cx - 8, 0, z0], [cx + 9, 7, z1 + 1], 0.0, TARRED, GREY_WOOD, true);
    k.far([cx - 9, 7, z0 - 1], [cx + 10, 20, z1 + 1], 0.12, paint, GREY_WOOD, true);
    k.far([cx, 20, mz], [cx + 1, 42, mz + 1], 0.0, DARK_OAK, DARK_OAK, false);
}

fn divers(k: &mut Work) {
    // a hat for something forty feet high. The guild says it was made as a joke, and does not say by whom
    k.sheet(26, 9);
    let (cx, cz) = (k.w / 2, 13);
    let (mx, mz) = (cx as f32 + 0.5, cz as f32 + 0.5);
    let shell = if k.o.tier >= 3 { COPPER } else { VERDIGRIS };
    // shoulders, a collar with nuts on it as large as heads, and the helmet
    k.disc(cx as f32, cz as f32, 9.0, 0, COBBLE);
    for y in -6..0 {
        k.disc(cx as f32, cz as f32, 8.0, y, COBBLE);
    }
    let bust = Line::new(&[(9.2, 0.0), (9.3, 1.6), (8.6, 3.4), (7.0, 5.0), (5.8, 6.0)]).open().bare();
    k.lathe(v(mx, 1.0, mz), 1, &bust, Some(1.0), |p| if p.y < 2.2 { BRASS } else { shell });
    k.disc(cx as f32, cz as f32, 8.0, 0, HERRING_DARK);
    k.ring(cx as f32, cz as f32, 5.0, 7.0, 7, BRASS);
    k.ring(cx as f32, cz as f32, 4.0, 6.0, 6, BRASS);
    let mid = v(mx, 13.4, mz);
    let r = 7.0;
    k.carve(mid - 8.0, mid + 8.0, |p| (p - mid).length() < r - 0.7 && p.y > 8.0, |_| AIR);
    k.sculpt(mid - 8.0, mid + 8.0, |p| { let q = (p - mid).length() - r; q.max(-1.0 - q).max(7.0 - p.y) }, |p| if (p.y - 13.6).abs() < 0.6 { BRASS } else { shell });
    k.disc(cx as f32, cz as f32, 5.6, 7, HERRING_DARK);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + 0.39;
        let (x, z) = ((mx + a.sin() * 7.0).floor() as i32, (mz - a.cos() * 7.0).floor() as i32);
        k.put(x, 8, z, st(IRON, shape::SLAB));
    }
    // the windows: one before, one at each ear, one to look up with
    for (dir, big) in [(N, 3.0f32), (E, 2.2), (W, 2.2)] {
        let u = v(DIR[dir].0 as f32, 0.0, DIR[dir].1 as f32);
        let at = mid + u * (r - 0.3);
        let off = move |p: Vec3| { let q = p - at; let a = q.dot(u); ((q - u * a).length(), a) };
        k.sculpt(at - 5.0, at + 5.0, |p| { let (q, a) = off(p); ((q - big).abs() - 0.55).max(a - 1.0).max(-1.6 - a) }, |_| BRASS);
        k.carve(at - 5.0, at + 5.0, |p| { let (q, a) = off(p); q < big - 0.4 && a.abs() < 2.0 }, |_| AIR);
        k.carve(at - 5.0, at + 5.0, |p| { let (q, a) = off(p); q < big - 0.4 && a > -0.6 && a < 0.5 }, |_| GLASS_GREEN);
        for i in -2..=2i32 {
            // bars across, as there have to be at that depth
            let (sx, sz) = DIR[(dir + 1) % 4];
            if dir == N {
                let (x, z) = (cx + sx * i, (at.z - 1.1).floor() as i32);
                k.put(x, 13, z + sz * i, st(BRASS, shape::BEAM_X));
                k.put(cx, 13 + i, z, st(BRASS, shape::POST));
            }
        }
    }
    k.lathe(v(mx, 20.2, mz), 1, &Line::new(&[(2.0, 0.0), (1.8, 0.8), (0.9, 1.2), (0.9, 2.2)]), None, |_| BRASS);
    // the air it would need: a hose from the back of the head, down and round into the pump
    let hose: Vec<Lump> = lumps(&[(v(mx + 2.0, 15.6, mz + 5.6), 0.9), (v(mx + 3.4, 17.0, mz + 8.4), 0.9), (v(mx + 5.6, 13.0, mz + 10.6), 0.9), (v(mx + 7.6, 6.0, mz + 10.8), 0.9), (v(mx + 8.0, 1.2, mz + 8.6), 0.9), (v(mx + 9.0, 0.8, mz + 4.0), 0.9), (v(mx + 9.2, 0.8, mz - 3.0), 0.9)], PIPES_BRASS).collect();
    k.model(&hose, 0.2);
    // in through the breastplate
    for x in cx - 1..=cx + 1 {
        for z in cz - 10..=cz - 7 {
            for y in 1..=3 {
                k.put(x, y, z, AIR);
            }
            k.put(x, 0, z, HERRING_DARK);
        }
        k.put(x, 4, cz - 9, st(BRASS, shape::CUBE));
        k.put(x, 4, cz - 8, st(BRASS, shape::CUBE));
    }
    for x in [cx - 2, cx + 2] {
        k.post(x, cz - 9, 1, 4, BRASS);
        k.put(x, 2, cz - 10, LANTERN);
    }
    for x in [cx, cx - 1] {
        k.door(x, 1, cz - 8, N, DOOR_BLUE);
    }
    k.put(cx + 1, 1, cz - 8, BRASS);
    k.put(cx + 1, 2, cz - 8, BRASS);
    k.put(cx + 1, 3, cz - 8, BRASS);
    k.sign(cx, 5, cz - 9, N);
    k.floor((cx - 1, 0, cx + 1, cz - 9), 0, |x, z| if (x + z) % 3 == 0 { GRAVEL } else { COBBLE });
    // the pool in the middle of the floor. It has no bottom that they have reached
    for y in -8..=0 {
        k.disc(cx as f32, cz as f32, 2.6, y, WATER);
    }
    k.ring(cx as f32, cz as f32, 2.6, 3.6, 0, BRASS);
    k.ring(cx as f32, cz as f32, 2.6, 3.6, 1, st(BARS, shape::PANE));
    let bell = Line::new(&[(1.9, 0.0), (1.8, 1.6), (1.3, 2.8), (0.4, 3.2)]);
    let mut b = cast(v(-2.0, -2.0, -2.0), v(3.0, 3.0, 3.0), |p| { let q = bell.far((p.x - 0.5).hypot(p.z - 0.5), p.y + 1.0, true); q.max(-0.9 - q) }, |p| if p.y > 0.2 && p.y < 1.0 && p.z < 0.5 && (p.x - 0.5).abs() < 0.6 { GLASS_GREEN } else { BRASS });
    for y in 3..=9i16 {
        b.push(([0, y, 0], CHAIN));
    }
    k.mover(v(mx, 3.0, mz), Motion::Slide { axis: 4, far: 6.5, every: 62.0, rest: 0.14, late: 0.0 }, b);
    // round the wall and up into the head
    let to = k.spiral((cx as f32, cz as f32), (5.2, 6.3), (0, 7), 9.0, 0.16, TREAD_PLATE, AIR, false);
    for i in 0..3 {
        // (where it comes out, and a rail beside the hole it comes out of)
        let a = (to + 0.02 + i as f32 * 0.03) * std::f32::consts::TAU;
        k.put((mx + a.sin() * 5.0).floor() as i32, 7, (mz - a.cos() * 5.0).floor() as i32, HERRING_DARK);
    }
    for i in 0..5 {
        let a = 1.9 + i as f32 * 0.86;
        let (x, z) = (cx as f32 + 0.5 + a.sin() * 6.2, cz as f32 + 0.5 - a.cos() * 6.2);
        if i % 2 == 0 {
            k.prop(p::ARMOUR, x, 1.0, z, 2.0 + a / std::f32::consts::FRAC_PI_2);
        }
    }
    k.bench(ST_DESK, cx + 4, 1, cz - 4, W);
    k.bench(ST_WORKBENCH, cx - 5, 1, cz - 3, E);
    k.place("guild", (cx - 6, cz - 6, cx + 6, cz + 6), 1);
    for (a, b) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        k.put(cx + a, 6, cz + b, st(LANTERN, 1));
        k.prop(p::LOCKER, (cx + a) as f32 + 0.5 + a as f32 * 0.4, 1.0, (cz + b) as f32 + 0.5 + b as f32 * 0.4, if a < 0 { 1.0 } else { 3.0 });
    }
    // where the guild sits, behind the eyes
    k.prop(p::LONG_TABLE, mx, 8.0, mz + 0.5, 0.0);
    for (x, z, f) in [(-0.8, -0.8, 2.0), (0.8, -0.8, 2.0), (-0.8, 1.8, 0.0), (0.8, 1.8, 0.0)] {
        k.prop(p::CHAIR, mx + x, 8.0, mz + z, f);
    }
    k.prop(p::GLOBE, mx - 3.4, 8.0, mz + 2.6, 0.0);
    k.prop(p::BOOKCASE, mx, 8.0, mz + 4.6, 0.0);
    k.prop(p::GOBLET, mx + 0.4, 8.8, mz + 0.6, 0.0);
    k.hang(cx, 18, cz, 3, st(LANTERN, 1));
    k.place("council", (cx - 4, cz - 4, cx + 4, cz + 4), 8);
    k.entry(cx, 0);
    k.storeys = 2;
    k.far([cx - 9, 0, cz - 9], [cx + 10, 6, cz + 10], 0.35, shell, BRASS, false);
    k.far([cx - 6, 6, cz - 6], [cx + 7, 21, cz + 7], 0.2, shell, BRASS, false);
}

/// A hut to undress in, three by three, with its door at (x, z) looking toward `dir`, on wheels or not.
fn cabin(k: &mut Work, (x, y, z): (i32, i32, i32), dir: usize, cloth: Id, shut: bool) {
    let ((dx, dz), (sx, sz)) = (DIR[dir], DIR[(dir + 1) % 4]);
    let at = |a: i32, b: i32| (x + sx * a - dx * b, z + sz * a - dz * b);
    for b in 0..=3 {
        for a in -1..=1 {
            let (px, pz) = at(a, b);
            k.put(px, y - 1, pz, GREY_WOOD);
            for h in 0..=3 {
                k.put(px, y + h, pz, if a == 0 && (b == 1 || b == 2) { AIR } else { cloth });
            }
            // the ridge runs back from the door
            k.put(px, y + 4, pz, if a == 0 { SIDING_WHITE } else { st(SIDING_WHITE, shape::STAIR + if a < 0 { (dir + 1) % 4 } else { (dir + 3) % 4 } as u16) });
            if a == 0 {
                k.put(px, y + 5, pz, st(SIDING_WHITE, shape::SLAB));
            }
        }
    }
    if shut {
        // this one has been nailed up since the season before last. Whatever is in it is patient
        for h in 0..2 {
            k.put(x, y + h, z, DRIFTWOOD);
        }
        let slat = vec![([-1i16, 0, 0], st(DEAD_LOG, shape::BEAM_X)), ([0, 0, 0], st(DEAD_LOG, shape::BEAM_X)), ([1, 0, 0], st(DEAD_LOG, shape::BEAM_X))];
        let slat: Vec<([i16; 3], State)> = if dir % 2 == 0 { slat } else { slat.into_iter().map(|(p, _)| ([0, 0, p[0]], st(DEAD_LOG, shape::BEAM_Z))).collect() };
        k.mover(v(x as f32 + 0.5 + dx as f32 * 0.6, y as f32 + 1.5, z as f32 + 0.5 + dz as f32 * 0.6), Motion::Swing { axis: if dir % 2 == 0 { 2 } else { 0 }, far: 0.09, every: 0.9, late: 0.0 }, slat);
        return;
    }
    k.door(x, y, z, dir, DOOR_WHITE);
    let (px, pz) = at(0, 2);
    k.prop(p::STOOL, px as f32 + 0.5, y as f32, pz as f32 + 0.5, 0.0);
    k.put(px, y + 3, pz, st(LANTERN, 1));
}

fn sea_baths(k: &mut Work) {
    k.sheet(22, 6);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let stripes = [AWNING_RED, AWNING_GREEN, AWNING_OCHRE, AWNING_INDIGO];
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 5 + z * 7) % 13 == 0 { GRAVEL } else { SAND });
    // a square of sea that has been let in and not let out again, with a beach at one end of it
    let (x0, x1, z0, z1) = (8, w - 9, 10, 21);
    k.fill((x0 - 1, -5, z0 - 1), (x1 + 1, 0, z1 + 1), FIELD_STONE);
    for z in z0..=z1 {
        let deep = ((z - z0) / 2).min(4);
        for x in x0..=x1 {
            for y in -4..=0 {
                k.put(x, y, z, if y < -deep { TILE_AZUL } else { WATER });
            }
        }
    }
    for z in z0 - 1..=z1 + 1 {
        for x in x0 - 1..=x1 + 1 {
            if x < x0 || x > x1 || z < z0 || z > z1 {
                k.put(x, 0, z, if (x + z) % 2 == 0 { ASHLAR_WHITE } else { TILE_AZUL });
            }
        }
    }
    // boards all round it to walk on with bare feet
    for (a, b, c, e) in [(4, 5, w - 5, 8), (4, 9, 6, d - 4), (w - 7, 9, w - 5, d - 4), (4, 23, w - 5, 24)] {
        k.floor((a, b, c, e), 0, |x, z| if (x + z) % 6 == 0 { DRIFTWOOD } else { GREY_WOOD });
    }
    let shut = k.r.below(4) as i32;
    for i in 0..4 {
        let z = 9 + i * 4;
        cabin(k, (3, 1, z + 1), E, stripes[i as usize % 4], false);
        cabin(k, (w - 4, 1, z + 1), W, stripes[(i as usize + 2) % 4], i == shut);
    }
    // four that go down into the water on wheels, for those who would not be seen crossing the sand
    for (i, x) in [x0 + 2, x0 + 7, x0 + 12].into_iter().enumerate() {
        if x + 1 > x1 {
            continue;
        }
        cabin(k, (x, 2, 26), N, stripes[(i + 1) % 4], false);
        for a in [-1, 1] {
            for z in [26, 29] {
                if k.c.inside(x + a, 1, z) {
                    k.put(x + a, 1, z, st(DARK_OAK, shape::BEAM_X));
                    k.put(x + a * 2, 1, z, st(IRON, shape::THIN));
                }
            }
        }
        k.put(x, 1, 25, st(GREY_WOOD, shape::STAIR + S as u16));
    }
    // the tower to jump from, and the board that is still shaking from the last one
    let (tx, tz) = (cx, z1 + 2);
    for (a, b) in [(-1, 0), (1, 0), (-1, 1), (1, 1)] {
        k.post(tx + a, tz + b, 1, 6, st(SIDING_WHITE, shape::POST));
    }
    k.floor((tx - 1, tz - 1, tx + 1, tz + 1), 7, |_, _| GREY_WOOD);
    k.ladder(tx, tz + 1, 1, 7, N);
    for y in 1..=6 {
        k.put(tx, y, tz, st(SIDING_WHITE, shape::POST));
    }
    for (a, b) in [(-1, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (1, 1)] {
        k.put(tx + a, 8, tz + b, st(SIDING_WHITE, shape::FENCE));
    }
    let board = (0..5i16).map(|z| ([0, 0, -z], st(SIDING_RED, shape::SLAB))).collect();
    k.mover(v(tx as f32 + 0.5, 7.5, tz as f32 - 0.8), Motion::Swing { axis: 0, far: 0.05, every: 1.1, late: 0.0 }, board);
    // where one pays: a round kiosk with a hat on
    let kz = 3;
    for x in 0..w {
        if (x - cx).abs() > 3 {
            k.put(x, 1, 1, st(SIDING_WHITE, shape::FENCE));
        }
    }
    for s in [-1, 1] {
        k.lathe(v((cx + s * 5) as f32 + 0.5, 1.0, kz as f32 + 0.5), 1, &Line::new(&[(2.1, 0.0), (2.1, 4.0)]).bare(), Some(1.0), |p| if (p.y as i32) == 2 { AWNING_RED } else { SIDING_WHITE });
        k.disc((cx + s * 5) as f32, kz as f32, 1.0, 1, AIR);
        k.dome((cx + s * 5) as f32, 5, kz as f32, 2.9, 3, if s < 0 { ROOF_PATINA } else { ROOF_SCALE_RED }, Some(st(GILT, shape::POST)));
    }
    for y in 1..=2 {
        k.put(cx - 3, y, kz, AIR);
        k.put(cx + 3, y, kz, AIR);
    }
    k.bench(ST_REGISTER, cx - 5, 1, kz, E);
    k.prop(p::STOOL, cx as f32 + 5.5, 1.0, kz as f32 + 0.5, 1.0);
    for x in cx - 3..=cx + 3 {
        let up = 3 - (x - cx).abs();
        k.put(x, 6 + up / 2, 2, [AWNING_RED, SIDING_WHITE][(x - cx).unsigned_abs() as usize % 2]);
        k.put(x, 7 + up / 2, 2, st(GILT, shape::SLAB));
    }
    for x in [cx - 3, cx + 3] {
        k.post(x, 2, 1, 5, st(SIDING_WHITE, shape::POST));
        k.put(x, 4, 1, LANTERN);
    }
    k.sign(cx, 6, 1, N);
    for (x, z, t) in [(5.5, 6.5, 0.0), (w as f32 - 5.5, 6.5, 0.0), (6.0, 24.0, 0.0), (w as f32 - 6.0, 24.0, 0.0)] {
        k.prop(p::PARASOL, x, 1.0, z, 0.0);
        k.prop(p::BENCH, x, 1.0, z + 0.9, t);
    }
    for (x, z) in [(x0 - 2, z0 - 2), (x1 + 2, z0 - 2), (x0 - 2, z1 + 2), (x1 + 2, z1 + 2)] {
        k.post(x, z, 1, 3, st(SIDING_WHITE, shape::POST));
        k.put(x, 4, z, LANTERN);
    }
    for i in 0..3 {
        let a = if i == 0 { (4.0, 8.0) } else if i == 1 { (12.0, 21.0) } else { (24.0, 29.0) };
        k.garland(v(a.0, 6.6, 8.5), v(a.1, 6.6, 8.5), 0.7, IRON, 2, st(stripes[i], shape::PLATE + N as u16));
    }
    k.place("bathhall", (x0 - 1, z0 - 1, x1 + 1, z1 + 1), 1);
    k.place("changing", (1, 9, 3, d - 6), 1);
    k.focus(cx, 1, 8, S);
    k.entry(cx, 0);
    k.far([0, 0, 9], [4, 6, 26], 0.1, AWNING_RED, SIDING_WHITE, false);
    k.far([w - 4, 0, 9], [w, 6, 26], 0.1, AWNING_GREEN, SIDING_WHITE, false);
}

fn tide_bell(k: &mut Work) {
    k.sheet(28, 12);
    let cx = k.w / 2;
    let mx = cx as f32 + 0.5;
    let cz = 25;
    let mz = cz as f32 + 0.5;
    k.floor((0, 0, k.w - 1, 5), 0, |x, z| if (x * 3 + z * 5) % 7 < 2 { GRAVEL } else { FIELD_STONE });
    // a shed where their coats are kept, until somebody comes for them
    let (x0, x1, z0, z1) = (0, 6, 1, 5);
    for y in 1..=4 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
                k.put(x, y, z, if a && b { SIDING_WHITE } else if a || b { if x == 3 && z == z0 && y == 3 { WINDOW } else { TARRED } } else { AIR });
            }
        }
    }
    lid(k, (x0, z0, x1, z1), 4, Roof::Low, ROOF_ASH);
    for x in [x0, x1] {
        close(k, (x, z0, x, z1), 5, |_, _| TARRED);
    }
    k.door(x1, 1, 3, E, DOOR_PLANK);
    for i in 0..5 {
        k.prop(p::COAT_RACK, x0 as f32 + 1.5 + i as f32, 1.0, z1 as f32 - 0.6, 0.0);
    }
    k.prop(p::BENCH, 3.5, 1.0, 2.5, 2.0);
    k.put(3, 4, 3, st(LANTERN, 1));
    k.place("changing", (x0 + 1, z0 + 1, x1 - 1, z1 - 1), 1);
    // the walk out
    for z in 6..19 {
        for x in cx - 1..=cx + 1 {
            k.put(x, 0, z, if (x + z) % 5 == 0 { DRIFTWOOD } else { GREY_WOOD });
        }
        if z % 4 == 2 {
            for x in [cx - 2, cx + 2] {
                k.post(x, z, -11, 2, st(DEAD_LOG, if z % 8 == 2 { 0 } else { shape::POST }));
                // a notch for every night it rang, and nobody has seen who cuts them
                k.put(x, 1, z, BIO_TAG);
                if z % 8 == 2 {
                    k.put(x, 3, z, LANTERN);
                }
            }
        }
    }
    // four trunks out of the sea, leaning together two and two, with a floor round them and the bell between
    for a in [-1.0f32, 1.0] {
        for b in [-1.0f32, 1.0] {
            k.model(&[Lump::limb(v(mx + a * 11.0, -11.0, mz + b * 5.0), v(mx + a * 0.9, 21.0, mz + b * 1.0), 1.1, 0.7, DEAD_LOG)], 0.1);
        }
        for (y, x, z) in [(4, 6, 3), (12, 3, 2)] {
            for q in -z..=z {
                k.soft(cx + a as i32 * x, y, cz + q, st(DARK_OAK, shape::BEAM_Z));
            }
        }
    }
    for z in [-2, 2] {
        for x in -3..=3 {
            k.soft(cx + x, 14, cz + z, st(DARK_OAK, shape::BEAM_X));
        }
    }
    for z in cz - 6..=cz + 6 {
        for x in cx - 7..=cx + 7 {
            let e = (x - cx).abs().max((z - cz).abs());
            if (4..=6).contains(&e) {
                k.soft(x, 0, z, if (x * 3 + z) % 7 == 0 { DRIFTWOOD } else { GREY_WOOD });
                if e == 6 && (x + z) % 4 == 0 {
                    k.post(x, z, -11, -1, st(DEAD_LOG, shape::POST));
                }
                if (e == 6 && !(z < cz && (x - cx).abs() <= 1) || e == 4) && k.free(x, 1, z) {
                    k.put(x, 1, z, st(DRIFTWOOD, shape::FENCE));
                }
            }
        }
    }
    // it rings by itself. They used to say it was the tide
    let metal = if k.o.tier >= 3 { BRASS } else { VERDIGRIS };
    let bell = Line::new(&[(3.2, 0.0), (2.5, 1.2), (2.1, 3.0), (1.7, 4.6), (0.6, 5.6)]);
    let mut b = cast(v(-4.0, -7.0, -4.0), v(5.0, 0.0, 5.0), |p| { let q = bell.far((p.x - 0.5).hypot(p.z - 0.5), p.y + 6.6, false); q.max(-0.9 - q).max(-6.6 - p.y) }, |p| if p.y < -5.6 || (p.y > -3.2 && p.y < -2.2) { BRASS } else { metal });
    b.push(([0, -1, 0], IRON));
    b.push(([0, 0, 0], st(DARK_OAK, shape::BEAM_X)));
    for y in 2..=6i16 {
        b.push(([0, -y, 0], st(IRON, if y == 6 { shape::CUBE } else { shape::THIN })));
    }
    k.mover(v(mx, 13.5, mz), Motion::Swing { axis: 0, far: 0.34, every: 5.4, late: 0.0 }, b);
    for z in cz - 2..=cz + 2 {
        k.soft(cx, 14, z, DARK_OAK);
    }
    k.fill((cx - 1, 21, cz - 1), (cx + 1, 21, cz + 1), DARK_OAK);
    k.put(cx, 22, cz, LAMP_WARM);
    k.put(cx, 23, cz, LAMP_WARM);
    lid(k, (cx - 1, cz - 1, cx + 1, cz + 1), 24, Roof::Hip, ROOF_ASH);
    for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        k.post(cx + a, cz + b, 22, 24, st(DARK_OAK, shape::POST));
    }
    k.bench(ST_ALTAR, cx, 1, cz + 6, N);
    k.prop(p::CANDLES, mx - 1.2, 1.0, mz + 5.4, 0.0);
    k.prop(p::VASE, mx + 1.2, 1.0, mz + 5.4, 0.0);
    k.prop(p::BENCH, mx - 5.0, 1.0, mz + 1.0, 1.0);
    k.prop(p::BENCH, mx + 5.0, 1.0, mz + 1.0, 3.0);
    k.place("shrine", (cx - 6, cz - 6, cx + 6, cz + 6), 1);
    k.focus(cx, 1, 6, N);
    k.entry(cx, 0);
    k.far([cx - 7, 0, cz - 4], [cx + 8, 23, cz + 5], 0.85, DEAD_LOG, ROOF_ASH, false);
}

fn wreckers(k: &mut Work) {
    k.sheet(30, 5);
    let (w, d) = (k.w, k.d);
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if (x * 7 + z * 5) % 9 < 3 { SAND } else if (x + z * 3) % 7 == 0 { DRIFTWOOD } else { GRAVEL });
    // what is left of her, lying across the yard: a house at one end of it, a skeleton at the other
    let (hz, hx) = (14.5f32, 17.0f32);
    let h = Hull { at: v(hx, 1.0, hz), dir: W, long: 30.0, beam: 11.6, deep: 8.6, sheer: 3.2, square: true };
    let (lo, hi) = h.span();
    let cut = 13.0;
    let coat = k.pick(&[HULL_RED, HULL_GREEN, SIDING_BLUE]);
    k.carve(lo, hi, |p| h.hold(p) < 0.0 && p.x > cut, |_| AIR);
    k.sculpt(lo, hi, |p| h.far(p).max(-h.hold(p)).max(cut - p.x), |p| if p.y > 7.4 { SIDING_WHITE } else if p.y < 3.4 { BARNACLES } else { coat });
    for i in 0..5 {
        let x = cut - 1.4 - i as f32 * 2.3;
        let top = 9.6 - (i % 3) as f32 * 1.6;
        k.sculpt(v(x - 1.0, 0.0, 0.0), v(x + 1.0, 14.0, d as f32), |p| (h.far(p) + 0.45).abs().max(-h.hold(p) - 1.0) - 0.5 + if (p.x - x).abs() > 0.5 || p.y > top { 9.0 } else { 0.0 }, |_| DEAD_LOG);
    }
    // the keel goes on to the end of her, and the stem still stands
    for x in 2..=(cut as i32) {
        k.put(x, 1, hz as i32, DARK_OAK);
    }
    k.model(&[Lump::limb(v(3.4, 1.2, hz), v(1.6, 12.4, hz), 0.8, 0.6, DARK_OAK)], 0.1);
    // shored up with whatever was next to her
    for x in [15, 20, 25, 30] {
        for s in [-1, 1] {
            k.strut((x, 1, hz as i32 + s * 8), (x, 5, hz as i32 + s * 5), DEAD_LOG);
        }
    }
    // inside: everything that anybody was ever carrying
    let (x0, x1, z0, z1) = (15, 29, 11, 17);
    for z in 8..=21 {
        for x in 14..=31 {
            let p = v(x as f32 + 0.5, 2.5, z as f32 + 0.5);
            if h.hold(p) < 0.5 {
                k.put(x, 2, z, GREY_WOOD);
            }
            let p = v(x as f32 + 0.5, 8.5, z as f32 + 0.5);
            if h.hold(p) < 0.6 {
                k.put(x, 8, z, GREY_WOOD);
            }
        }
    }
    let gz = 9;
    for x in 20..=21 {
        for z in 6..=11 {
            for y in 3..=5 {
                k.put(x, y, z, AIR);
            }
            if z >= gz - 1 {
                k.put(x, 2, z, GREY_WOOD);
            }
        }
    }
    k.flight((21, 1, 6), S, 2, 2, GREY_WOOD, DRIFTWOOD);
    for x in [19, 22] {
        k.post(x, gz - 1, 3, 6, st(DARK_OAK, 0));
        k.put(x, 5, gz - 2, LANTERN);
    }
    for x in 19..=22 {
        k.put(x, 6, gz - 1, DARK_OAK);
        k.put(x, 7, gz - 2, st(HULL_RED, shape::PLATE + S as u16));
    }
    k.sign(20, 7, gz - 2, N);
    k.room("pawn", (x0, z0, x1, z1), 3, 8);
    for x in [17, 24] {
        k.put(x, 7, 14, st(LANTERN, 1));
    }
    k.flight((27, 3, 17), W, 6, 1, GREY_WOOD, KEEP);
    k.room("garret", (24, 11, 30, 15), 9, 13);
    // a cabin on the deck for whoever watches the beach
    let (cx0, cx1, cz0, cz1) = (24, 31, 11, 17);
    for y in 9..=11 {
        for z in cz0..=cz1 {
            for x in cx0..=cx1 {
                let (a, b) = (x == cx0 || x == cx1, z == cz0 || z == cz1);
                if a || b {
                    k.put(x, y, z, if a && b { DARK_OAK } else if y == 10 && (x + z) % 2 == 0 { WINDOW } else { SIDING_PEELING });
                }
            }
        }
    }
    for z in cz0 - 1..=cz1 + 1 {
        for x in cx0 - 1..=cx1 + 1 {
            k.put(x, 12, z, st(CORRUGATED_RUST, if z == cz0 - 1 { shape::STAIR + S as u16 } else if z == cz1 + 1 { shape::STAIR + N as u16 } else { shape::CUBE }));
        }
    }
    k.door(cx0, 9, 14, W, DOOR_PLANK);
    // the lamp. From out there it looks like another ship, riding quietly, with room beside her
    let lx = 5;
    k.post(lx, 5, 1, 17, st(DEAD_LOG, 0));
    for z in 1..5 {
        k.put(lx, 17, z, st(DEAD_LOG, shape::BEAM_Z));
    }
    k.strut((lx, 13, 4), (lx, 16, 2), st(DEAD_LOG, shape::POST));
    k.mover(v(lx as f32 + 0.5, 16.5, 1.5), Motion::Swing { axis: 2, far: 0.42, every: 6.0, late: 0.0 }, vec![([0, 0, 0], CHAIN), ([0, -1, 0], CHAIN), ([0, -2, 0], st(IRON, shape::SLAB)), ([0, -3, 0], LAMP_WARM), ([0, -4, 0], st(IRON, shape::SLAB_TOP))]);
    k.ladder(lx, 6, 1, 6, N);
    // and a crane, going through the pockets of the next one
    let (tx, tz) = (9, 23);
    k.post(tx, tz, 1, 13, st(DARK_OAK, 0));
    let mut jib: Vec<([i16; 3], State)> = (0..=7i16).map(|q| ([q, 0, 0], st(DARK_OAK, shape::BEAM_X))).collect();
    jib.extend((1..=5i16).map(|y| ([7, -y, 0], CHAIN)));
    jib.push(([7, -6, 0], CRATE));
    jib.extend((1..=2i16).map(|q| ([-q, 0, 0], st(IRON, 0))));
    k.mover(v(tx as f32 + 0.5, 14.5, tz as f32 + 0.5), Motion::Swing { axis: 1, far: 0.8, every: 29.0, late: 0.0 }, jib);
    k.model(&figure(29.0, 6.4, 4.6, 0.8, SIDING_BLUE, GILT, BIRCH), 0.4);
    k.post(29, 5, 1, 3, DARK_OAK);
    for (t, x, z, f) in [(p::ANCHOR, 25.5, 3.0, 0.2), (p::ANCHOR, 12.0, 5.0, 1.2), (p::BARREL, 14.5, 4.0, 0.0), (p::BARREL, 15.6, 4.4, 0.0), (p::CRATE_S, 16.8, 3.6, 0.3), (p::LOG_PILE, 3.0, 22.0, 0.0), (p::LOG_PILE, 13.0, 25.0, 1.0), (p::STATUE, 32.0, 8.0, 3.0), (p::BOAT, 25.0, 24.0, 1.1)] {
        k.prop(t, x, 1.0, z, f);
    }
    // a fence of other people's ships
    for x in (0..w).filter(|x| !(18..=23).contains(x)) {
        let m = [HULL_RED, DRIFTWOOD, HULL_GREEN, TARRED, SIDING_PEELING, SIDING_BLUE][(x / 2) as usize % 6];
        k.put(x, 1, 0, m);
        k.put(x, 2, 0, st(m, [shape::SLAB, shape::CUBE, shape::SLAB][(x % 3) as usize]));
    }
    k.entry(20, 0);
    k.storeys = 2;
    k.far([14, 1, 8], [33, 10, 21], 0.1, coat, GREY_WOOD, false);
}

/// Something to sit on that goes round: looking along `turn`, its feet off the boards, on a gilt pole.
fn mount(at: Vec3, turn: f32, m: Id, odd: bool) -> Vec<Lump> {
    let q = |a: f32, b: f32, c: f32| at + v(a * turn.cos() - c * turn.sin(), b, a * turn.sin() + c * turn.cos());
    let mut b = vec![
        Lump::egg(q(0.0, 0.0, 0.0), v(0.95, 0.7, 0.95), m),
        Lump::limb(q(0.9, 0.2, 0.0), q(1.5, 1.4, 0.0), 0.5, 0.36, m),
        Lump::limb(q(1.5, 1.5, 0.0), q(2.2, 1.1, 0.0), 0.42, 0.28, m),
        Lump::limb(q(-0.9, 0.2, 0.0), q(-1.6, -0.5, 0.0), 0.3, 0.2, if odd { m } else { SAILCLOTH }),
    ];
    let legs: &[(f32, f32)] = if odd { &[(0.8, 0.5), (0.8, -0.5), (0.0, 0.7), (0.0, -0.7), (-0.8, 0.5), (-0.8, -0.5)] } else { &[(0.8, 0.4), (0.8, -0.4), (-0.8, 0.4), (-0.8, -0.4)] };
    b.extend(legs.iter().enumerate().map(|(i, (a, c))| Lump::limb(q(*a, -0.3, *c), q(a + if i % 2 == 0 { 0.6 } else { -0.1 }, -1.5, *c * 1.2), 0.26, 0.2, m)));
    b
}

fn pier(k: &mut Work) {
    // everything here is lit, and turns, and plays the same tune. It stops at eleven, all at once, and then one
    // can hear what is under the boards
    k.sheet(64, 16);
    let (w, d) = (k.w, k.d);
    let cx = w / 2;
    let mx = cx as f32 + 0.5;
    let stripes = [AWNING_RED, AWNING_GREEN, AWNING_OCHRE, AWNING_INDIGO];
    let (side, head) = (20, 64);
    let edge = |z: i32| if z < head { side } else { 27 };
    k.floor((0, 0, w - 1, 5), 0, |x, z| if (x + z) % 2 == 0 { ASHLAR_WHITE } else { PAVER_WARM });
    for z in 6..d {
        let e = edge(z);
        for x in cx - e..=cx + e {
            k.put(x, 0, z, if (x - cx).abs() == e { DARK_OAK } else if (z + x / 7) % 9 == 0 { DRIFTWOOD } else { GREY_WOOD });
        }
        for x in [cx - e, cx + e] {
            k.put(x, 1, z, WROUGHT);
        }
        if z % 6 == 0 {
            for x in (cx - e..=cx + e).step_by(8) {
                k.post(x, z, -16, -1, st(IRON, shape::POST));
                k.put(x, -1, z, BARNACLES);
            }
            // the ironwork that holds it, for those who look from a boat
            for x in [cx - e, cx + e] {
                k.strut((x, -1, z), (x, -7, (z + 6).min(d - 1)), st(IRON, shape::THIN));
            }
        }
        if z % 8 == 2 {
            for x in [cx - e, cx + e] {
                k.post(x, z, 1, 4, st(SIDING_WHITE, shape::POST));
                k.put(x, 5, z, LAMP_WARM);
                k.put(x, 6, z, st(GILT, shape::POST));
            }
        }
    }
    for x in cx - 27..=cx + 27 {
        for z in [head, d - 1] {
            if z == d - 1 || (x - cx).abs() > side {
                k.put(x, 1, z, WROUGHT);
            }
        }
    }
    // ---- the way in: two towers and a word
    for s in [-1, 1] {
        let x = cx + s * 11;
        k.lathe(v(x as f32 + 0.5, 1.0, 3.5), 1, &Line::new(&[(3.4, 0.0), (3.1, 4.0), (2.9, 12.0)]).bare(), Some(1.0), |p| if (p.y as i32) % 5 == 4 { GILT } else { SIDING_WHITE });
        k.disc(x as f32, 3.0, 2.0, 0, TILE_AZUL);
        for y in 1..=4 {
            k.disc(x as f32, 3.0, 2.0, y, AIR);
        }
        k.lathe(v(x as f32 + 0.5, 13.0, 3.5), 1, &Line::new(&[(3.4, 0.0), (3.9, 1.6), (3.2, 3.6), (1.2, 5.6), (0.4, 7.4)]), None, |_| ROOF_PATINA);
        k.put(x, 21, 3, st(GILT, shape::POST));
        k.put(x, 22, 3, st(GILT, shape::THIN));
        k.gap((x - s * 3, 1, 3), if s > 0 { S } else { N }, 1, 2);
        k.gap((x - s * 4, 1, 3), if s > 0 { S } else { N }, 1, 2);
        k.bench(ST_REGISTER, x + s, 1, 3, if s > 0 { W } else { E });
        k.put(x, 4, 3, st(LANTERN, 1));
        for y in [3, 7, 10] {
            if !k.free(x, y, 0) {
                k.put(x, y, 0, GLASS_AMBER);
            }
        }
    }
    for x in cx - 8..=cx + 8 {
        let up = 9 + (8 - (x - cx).abs()) / 4;
        k.put(x, up, 3, [SIDING_RED, SIDING_WHITE][(x - cx).unsigned_abs() as usize / 2 % 2]);
        k.put(x, up - 1, 3, st(LAMP_WARM, shape::SLAB_TOP));
    }
    k.word("PIER", cx, 12, 3, N, LAMP_WARM);
    k.floor((cx - 8, 17, cx + 8, 17), 0, |_, _| GREY_WOOD);
    // ---- the midway: what one spends the day's pay on
    let kinds = ["market", "arcade", "foodcourt", "market", "noodle", "arcade", "foodcourt", "market"];
    let from = k.r.below(4);
    for i in 0..8i32 {
        let s = if i % 2 == 0 { -1 } else { 1 };
        let z0 = 9 + (i / 2) * 7;
        let (xa, xb) = (cx + s * 13, cx + s * 18);
        let (x0, x1) = (xa.min(xb), xa.max(xb));
        let cloth = stripes[(i as usize + from) % 4];
        let coat = [SIDING_YELLOW, SIDING_TEAL, SIDING_RED, SIDING_BLUE][(i as usize + from) % 4];
        for y in 1..=4 {
            for z in z0..=z0 + 5 {
                for x in x0..=x1 {
                    let back = x == xb;
                    let open = x == xa && z > z0 && z < z0 + 5;
                    let wall = back || z == z0 || z == z0 + 5 || x == xa;
                    k.put(x, y, z, if open { if y == 4 { SIDING_WHITE } else { AIR } } else if wall { if y == 4 || back && y == 1 { SIDING_WHITE } else { coat } } else { AIR });
                }
            }
        }
        for z in z0 - 1..=z0 + 6 {
            for x in x0 - 1..=x1 + 1 {
                let e = (x - (x0 - 1)).min(x1 + 1 - x).min(z - z0 + 1).min(z0 + 6 - z);
                k.soft(x, 5 + e, z, if e >= 3 { SIDING_WHITE } else { cloth });
            }
        }
        let out = if s > 0 { W } else { E };
        let xm = (x0 + x1) / 2;
        match kinds[i as usize] {
            "market" => {
                k.bench(ST_STALL, xa, 1, z0 + 2, out);
                k.prop(p::GOODS, xb as f32 + 0.5 - s as f32 * 0.8, 1.0, z0 as f32 + 3.0, if s > 0 { 3.0 } else { 1.0 });
            }
            "arcade" => {
                for z in [z0 + 1, z0 + 3] {
                    k.prop(p::ARCADE, xb as f32 + 0.5 - s as f32 * 0.8, 1.0, z as f32 + 0.8, if s > 0 { 3.0 } else { 1.0 });
                }
                k.bench(ST_REGISTER, xa, 1, z0 + 4, out);
            }
            _ => {
                k.bench(ST_STOVE, xb - s, 1, z0 + 2, out);
                k.bench(ST_COUNTER, xa, 1, z0 + 3, out);
                k.prop(p::BARREL, xm as f32 + 0.5, 1.0, z0 as f32 + 1.6, 0.0);
            }
        }
        k.put(xm, 4, z0 + 2, st(LANTERN, 1));
        k.place(kinds[i as usize], (x0 + 1, z0 + 1, x1 - 1, z0 + 4), 1);
        k.prop(p::BENCH, (cx + s * 10) as f32 + 0.5, 1.0, z0 as f32 + 2.5, if s > 0 { 3.0 } else { 1.0 });
    }
    // strings of lamps from one side to the other
    for z in [12, 26, 33, 61] {
        let bob = st([LAMP_WARM, NEON_BAR_PINK, NEON_BAR_AMBER, NEON_BAR_CYAN][z as usize % 4], shape::SLAB);
        for (a, b) in [(cx - side, cx - 1), (cx + 1, cx + side)] {
            k.garland(v(a as f32 + 0.5, 7.5, z as f32 + 0.5), v(b as f32 + 0.5, 10.5, z as f32 + 0.5), 1.4, STEEL_DARK, 3, bob);
        }
        k.post(cx, z, 1, 10, st(SIDING_WHITE, shape::POST));
        k.put(cx, 11, z, LAMP_WARM);
    }
    // ---- the wheel. From the top one sees how far out it is, and that there is nobody on the one below
    let (hub, r) = (v(mx, 24.5, 41.5), 18.0f32);
    let rate = 0.011;
    let mut wheel = vec![];
    for a in -19..=19i16 {
        for c in -19..=19i16 {
            let q = (a as f32).hypot(c as f32);
            let t = (c as f32).atan2(a as f32) / std::f32::consts::TAU;
            let spoke = { let f = (t * 12.0).rem_euclid(1.0); f.min(1.0 - f) / 12.0 * std::f32::consts::TAU * q < 0.45 };
            // (one rim on either side of the cars, and the lamps in them)
            for z in [-2i16, 2] {
                let s = if q < 2.3 { GILT } else if (r - 0.4..r + 0.4).contains(&q) && (t * 24.0).rem_euclid(1.0) < 0.3 { LAMP_WARM } else if (r - 0.6..r + 0.5).contains(&q) { if (t * 48.0).rem_euclid(2.0) < 1.0 { SIDING_WHITE } else { SIDING_RED } } else if (r - 4.4..r - 3.6).contains(&q) { SIDING_WHITE } else if spoke && q < r { st(SIDING_WHITE, shape::CUBE) } else { continue };
                wheel.push(([a, c, z], s));
            }
        }
    }
    k.mover(hub, Motion::Spin { axis: 2, rate }, wheel);
    for i in 0..12 {
        let coat = [SIDING_RED, SIDING_YELLOW, SIDING_TEAL, SIDING_BLUE][i % 4];
        let mut car = vec![];
        for x in -1..=1i16 {
            for z in -1..=1i16 {
                car.push(([x, -3, z], coat));
                car.push(([x, 0, z], st(coat, if x == 0 && z == 0 { shape::CUBE } else { shape::SLAB })));
                if x != 0 && z != 0 {
                    car.push(([x, -2, z], st(SIDING_WHITE, shape::THIN)));
                    car.push(([x, -1, z], st(SIDING_WHITE, shape::THIN)));
                } else if x != 0 || z > 0 {
                    // (open on the side of the stage)
                    car.push(([x, -2, z], st(coat, if x == 0 { shape::PLATE + S as u16 } else if x < 0 { shape::PLATE + W as u16 } else { shape::PLATE + E as u16 })));
                }
            }
        }
        car.push(([0, -1, 0], st(LAMP_WARM, shape::SLAB_TOP)));
        k.mover(hub, Motion::Ring { axis: 2, r, rate, late: i as f32 / 12.0 }, car);
    }
    for z in [37, 46] {
        for s in [-1, 1] {
            k.strut((cx + s * 12, 1, z), (cx + s, 24, z), SIDING_WHITE);
            k.strut((cx + s * 7, 10, z), (cx, 14, z), st(SIDING_WHITE, 0));
        }
        k.fill((cx - 1, 23, z), (cx + 1, 25, z), GILT);
    }
    for z in 38..=45 {
        k.put(cx, 24, z, IRON);
    }
    // where one gets on, as the cars go by: a stage as high as their floor, a rail to queue along, a lever nobody is ever seen at
    k.fill((cx - 3, 1, 38), (cx + 3, 3, 39), DARK_OAK);
    for (i, x) in (cx - 6..cx - 3).enumerate() {
        let y = i as i32 + 1;
        k.fill((x, 1, 38), (x, y, 39), DARK_OAK);
        for z in [38, 39] {
            k.put(x, y, z, st(DARK_OAK, shape::STAIR + E as u16));
        }
    }
    k.bench(ST_LEVER, cx + 8, 1, 38, N);
    for x in [cx - 9, cx - 7, cx - 5] {
        k.prop(p::ROPE_POST, x as f32 + 0.5, 1.0, 37.5, 0.0);
    }
    k.bench(ST_REGISTER, cx + 5, 1, 35, N);
    // ---- the carousel
    let (gx, gz) = (cx - 11, 54);
    let (fx, fz) = (gx as f32 + 0.5, gz as f32 + 0.5);
    k.disc(gx as f32, gz as f32, 7.6, 0, HERRING_OAK);
    k.ring(gx as f32, gz as f32, 6.6, 7.6, 1, st(SIDING_WHITE, shape::FENCE));
    k.gap((gx, 1, gz - 7), N, 1, 1);
    k.lathe(v(fx, 8.0, fz), 1, &Line::new(&[(8.0, 0.0), (7.6, 0.9), (4.0, 3.0), (0.6, 5.4)]), None, move |p| if (((p.z - fz).atan2(p.x - fx) / std::f32::consts::TAU * 16.0).rem_euclid(2.0)) < 1.0 { SIDING_RED } else { SAILCLOTH });
    k.ring(gx as f32, gz as f32, 6.8, 7.8, 7, GILT);
    k.lathe(v(fx, 1.0, fz), 1, &Line::new(&[(1.9, 0.0), (1.9, 7.0)]), None, |p| if (p.y as i32) % 3 == 1 { LAMP_WARM } else { GILT });
    k.put(gx, 14, gz, st(GILT, shape::POST));
    let mut ride: Vec<([i16; 3], State)> = vec![];
    let mut herd = vec![];
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let at = v(0.5 + a.cos() * 4.7, 0.5 + (i % 2) as f32 * 0.8, 0.5 + a.sin() * 4.7);
        // seven horses, and one that nobody carved
        herd.extend(mount(at, a + std::f32::consts::FRAC_PI_2, [SIDING_WHITE, DARK_OAK, SIDING_BLUE, SIDING_WHITE, GILT, SIDING_BLACK, SIDING_RED, BIO_HIDE][i], i == 7));
        for y in -2..=3i16 {
            ride.push(([at.x.floor() as i16, y, at.z.floor() as i16], st(GILT, shape::THIN)));
        }
    }
    let beasts = cast_model(&herd, 0.25);
    ride.retain(|(p, _)| !beasts.iter().any(|b| b.0 == *p));
    ride.extend(beasts);
    k.mover(v(fx, 3.5, fz), Motion::Spin { axis: 1, rate: 0.045 }, ride);
    k.prop(p::BENCH, fx, 1.0, fz - 8.6, 0.0);
    // ---- the slide: up the inside, down the outside
    let (sx, sz) = (cx + 12, 54);
    let (tx, tz) = (sx as f32 + 0.5, sz as f32 + 0.5);
    let high = 20;
    k.lathe(v(tx, 1.0, tz), 1, &Line::new(&[(4.3, 0.0), (3.7, 8.0), (3.2, high as f32)]).bare(), Some(1.0), move |p| if (((p.z - tz).atan2(p.x - tx) / std::f32::consts::TAU * 6.0 + p.y * 0.35).rem_euclid(2.0)) < 1.0 { SIDING_RED } else { SIDING_WHITE });
    k.disc(sx as f32, sz as f32, 2.0, 0, GREY_WOOD);
    k.spiral((sx as f32, sz as f32), (4.9, 6.3), (0, high), 8.0, 0.5, SIDING_YELLOW, st(SIDING_WHITE, shape::SLAB_TOP), false);
    k.disc(sx as f32, sz as f32, 4.6, high, GREY_WOOD);
    for y in high + 1..=high + 3 {
        k.disc(sx as f32, sz as f32, 4.0, y, AIR);
    }
    k.winding((sx, sz), 0, 0, high, GREY_WOOD, SIDING_WHITE);
    for a in 0..8 {
        let t = a as f32 / 8.0 * std::f32::consts::TAU + 0.4;
        let (x, z) = ((tx + t.sin() * 4.2).floor() as i32, (tz - t.cos() * 4.2).floor() as i32);
        if k.free(x, high + 1, z) {
            k.post(x, z, high + 1, high + 4, st(GILT, shape::POST));
        }
    }
    k.lathe(v(tx, high as f32 + 5.0, tz), 1, &Line::new(&[(5.4, 0.0), (4.2, 1.4), (1.6, 3.6), (0.5, 6.4)]), None, |p| if (p.y as i32) % 2 == 0 { SIDING_RED } else { SAILCLOTH });
    k.put(sx, high + 12, sz, LAMP_WARM);
    for y in 1..=2 {
        for z in sz - 5..=sz - 3 {
            k.put(sx, y, z, AIR);
        }
    }
    // ---- at the end of it the pavilion: a hall under a dome, a house on either hand
    let (tier, white) = (k.o.tier, SIDING_WHITE);
    let (hz0, hz1) = (head + 3, d - 3);
    for s in [-1i32, 1] {
        k.family(5);
        k.o.tier = tier.max(3);
        (k.s.wall, k.s.upper, k.s.gable) = (white, white, white);
        (k.s.frame, k.s.trim, k.s.roof) = ([SIDING_TEAL, SIDING_RED][(s + 1) as usize / 2], white, ROOF_PATINA);
        let (x0, x1) = if s < 0 { (cx - 25, cx - 14) } else { (cx + 14, cx + 25) };
        let (ground, upper) = if s < 0 { ("split:cafe/6,arcade/6", "split:lounge/5,office/3") } else { ("split:casino/6,backstage/5", "split:tearoom/5,bedroom/4") };
        k.house(vec![Wing::new(x0, hz0, x1, hz1 - 1, 2, Roof::Hip)], vec![0, 6, 11], Front::Grand, ground, upper);
    }
    k.o.tier = tier;
    let (x0, x1) = (cx - 13, cx + 13);
    let up = 13;
    k.floor((x0, hz0, x1, hz1), 0, |x, z| if (x - cx).abs() <= 1 { CARPET_RED } else if (x + z) % 2 == 0 { HERRING_OAK } else { HERRING_DARK });
    for y in 1..=up {
        for z in hz0..=hz1 {
            for x in x0..=x1 {
                let (a, b) = (x == x0 || x == x1, z == hz0 || z == hz1);
                let bay = (x - cx).abs();
                let arch = z == hz0 && bay <= 9 && bay % 4 != 0 && (y <= 4 || y <= 5 && bay % 4 == 2);
                let light = z == hz0 && bay <= 11 && bay % 3 != 0 && (8..=10).contains(&y) || z == hz1 && bay % 4 == 2 && (4..=9).contains(&y);
                k.put(x, y, z, if arch { AIR } else if light { GLASS_AMBER } else if a || b { if y == 6 || y == up { GILT } else { white } } else { AIR });
            }
        }
    }
    // (a street front of its own: columns, a balcony, a gable with the sea's face on it)
    for q in [-12, -8, -4, 4, 8, 12] {
        k.column(cx + q, hz0 - 2, 1, 6, white, GILT);
    }
    k.floor((x0, hz0 - 2, x1, hz0 - 1), 7, |_, _| white);
    for x in x0..=x1 {
        k.put(x, 8, hz0 - 2, BALUSTER);
        let rise = (13 - (x - cx).abs()) / 2;
        for y in up + 1..=up + rise {
            k.put(x, y, hz0, if y == up + rise { GILT } else { SIDING_TEAL });
        }
    }
    k.word("SHOW", cx, 8, hz0 - 3, N, LAMP_WARM);
    let deck = up + 1;
    let mz = (hz0 + hz1 + 1) as f32 * 0.5;
    for z in hz0..=hz1 {
        for x in x0..=x1 {
            let q = (x as f32 + 0.5 - mx).hypot(z as f32 + 0.5 - mz);
            if q > 10.4 {
                k.put(x, deck, z, COFFER_WHITE);
            }
        }
    }
    let dome = Line::new(&[(11.4, 0.0), (11.3, 3.0), (9.9, 6.6), (7.0, 9.6), (2.4, 11.8), (0.8, 13.4)]).bare();
    k.lathe(v(mx, deck as f32, mz), 1, &dome, Some(1.0), move |p| { let t = ((p.z - mz).atan2(p.x - mx) / std::f32::consts::TAU * 16.0).rem_euclid(1.0); if p.y < deck as f32 + 3.0 { if t < 0.6 { GLASS_AMBER } else { white } } else if t < 0.12 { GILT } else { ROOF_PATINA } });
    k.lathe(v(mx, deck as f32 + 13.0, mz), 1, &Line::new(&[(1.6, 0.0), (1.6, 2.6), (0.5, 4.6)]), None, |p| if p.y < deck as f32 + 15.4 { LAMP_WARM } else { GILT });
    // stalls below, a gallery round three sides above, and a stage with its back to the open sea
    let stage = hz1 - 7;
    for z in stage..hz1 {
        for x in x0 + 1..x1 {
            k.put(x, 1, z, HERRING_DARK);
        }
    }
    k.floor((cx - 2, stage - 1, cx + 2, stage - 1), 1, |_, _| st(DARK_OAK, shape::STAIR + S as u16));
    for x in x0 + 1..x1 {
        let a = (x - cx).abs();
        for y in 2..up {
            if a >= 9 || y >= up - 2 - (a / 3) {
                k.put(x, y, stage + 1, if y >= up - 2 && a % 4 == 0 { GILT } else { CARPET_RED });
            }
        }
    }
    k.bench(ST_STAGE, cx, 2, stage + 3, N);
    k.prop(p::PIANO, mx + 5.0, 2.0, stage as f32 + 3.5, 0.0);
    k.prop(p::DRUM, mx - 4.0, 2.0, stage as f32 + 3.5, 0.0);
    k.prop(p::HARP, mx - 6.0, 2.0, stage as f32 + 4.0, 0.0);
    k.focus(cx, 2, stage + 2, N);
    for z in (hz0 + 5..stage - 2).step_by(2) {
        for a in 1..=4 {
            for s in [-1.0, 1.0] {
                k.prop(p::PEW, mx + s * (a as f32 * 2.1 + 0.4), 1.0, z as f32 + 0.5, 2.0);
            }
        }
    }
    let gy = 7;
    for z in hz0 + 1..stage {
        for x in x0 + 1..x1 {
            if (x - cx).abs() >= 10 || z <= hz0 + 4 {
                k.put(x, gy, z, HERRING_OAK);
                if (x - cx).abs() == 10 && z >= hz0 + 4 || z == hz0 + 4 && (x - cx).abs() <= 10 {
                    k.put(x, gy + 1, z, BALUSTER);
                }
            }
        }
    }
    for s in [-1, 1] {
        k.flight((cx + s * 12, 1, hz0 + 12), N, 7, 1, HERRING_DARK, KEEP);
        for h in 1..=3 {
            k.put(cx + s * 12, gy + h, hz0 + 5, AIR);
        }
        k.prop(p::BENCH, (cx + s * 6) as f32 + 0.5, gy as f32 + 1.0, hz0 as f32 + 2.6, 2.0);
    }
    k.bench(ST_TAP, cx, gy + 1, hz0 + 2, S);
    k.prop(p::CHANDELIER, mx, deck as f32 + 5.4, mz, 0.0);
    for y in deck + 6..=deck + 12 {
        k.soft(cx, y, mz as i32, CHAIN);
    }
    for (x, z) in [(cx - 11, hz0 + 3), (cx + 11, hz0 + 3), (cx - 11, stage - 2), (cx + 11, stage - 2), (cx - 5, hz0 + 2), (cx + 5, hz0 + 2)] {
        k.put(x, gy - 1, z, st(LANTERN, 1));
        k.put(x, up - 1, z, st(LANTERN, 1));
        k.put(x, up, z, CHAIN);
    }
    k.place("concert", (x0 + 1, hz0 + 1, x1 - 1, hz1 - 1), 1);
    k.place("lounge", (x0 + 1, hz0 + 1, x1 - 1, hz0 + 3), gy + 1);
    for (x, z) in [(cx - 27, head + 1), (cx + 27, head + 1), (cx - 27, d - 2), (cx + 27, d - 2)] {
        k.lathe(v(x as f32 + 0.5, 1.0, z as f32 + 0.5), 1, &Line::new(&[(1.9, 0.0), (1.7, 9.0)]), None, |p| if (p.y as i32) % 4 == 3 { GILT } else { white });
        k.lathe(v(x as f32 + 0.5, 10.0, z as f32 + 0.5), 1, &Line::new(&[(2.0, 0.0), (2.5, 1.4), (1.9, 3.0), (0.5, 5.0)]), None, |_| ROOF_PATINA);
        k.put(x, 15, z, st(GILT, shape::THIN));
    }
    // ---- and under it all, down a stair by the sweet stall, the tanks
    let (ax0, ax1, az0, az1, ay) = (cx - 15, cx + 15, 13, 33, -10);
    k.fill((ax0 - 1, ay - 1, az0 - 1), (ax1 + 1, -3, az1 + 1), RIVETED);
    k.fill((ax0, ay + 1, az0), (ax1, -4, az1), AIR);
    k.floor((ax0, az0, ax1, az1), ay, |x, z| if (x + z) % 2 == 0 { TILE_TEAL } else { TILE_SLATE });
    let tank = |k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), full: bool| {
        k.walls((x0, z0, x1, z1), ay + 1, -4, GLASS_GREEN);
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
            k.post(x, z, ay + 1, -4, BRASS);
        }
        k.fill((x0 + 1, ay + 1, z0 + 1), (x1 - 1, -5, z1 - 1), WATER);
        for z in z0 + 1..z1 {
            for x in x0 + 1..x1 {
                k.put(x, ay, z, SAND);
                if full && k.r.chance(0.5) {
                    let m = k.pick(&[CORAL_ROSE, CORAL_FLAME, CORAL_VIOLET, SEAGRASS, KELP]);
                    k.put(x, ay + 1, z, m);
                }
            }
        }
        k.put((x0 + x1) / 2, -4, (z0 + z1) / 2, LAMP_WARM);
    };
    for x in [ax0 + 1, ax0 + 8, ax1 - 14, ax1 - 7] {
        tank(k, (x, az0, x + 6, az0 + 3), true);
    }
    tank(k, (cx - 9, az0 + 8, cx + 9, az1 - 3), false);
    // the large one says that it is empty for cleaning
    let deep = v(mx, -6.6, 25.6);
    let coil: Vec<Lump> = lumps(&[(deep + v(-7.0, -1.6, -1.6), 0.7), (deep + v(-3.6, -1.2, 1.8), 1.2), (deep + v(0.6, -0.6, 0.6), 1.7), (deep + v(4.4, -1.2, 2.0), 1.3), (deep + v(7.0, -1.8, -1.0), 0.6)], BIO_FLESH).chain([Lump::egg(deep + v(0.0, 0.2, -1.2), v(3.0, 2.4, 2.2), BIO_HIDE)]).collect();
    k.model(&coil, 0.8);
    let eye = cast(v(-2.0, -2.0, -2.0), v(3.0, 3.0, 3.0), |p| (p - 0.5).length() - 1.45, |p| if p.z < -0.3 && (p.x - 0.5).hypot(p.y - 0.5) < 0.75 { OBSIDIAN } else if p.z < 0.3 && (p.x - 0.5).hypot(p.y - 0.5) < 1.2 { BIO_SAC } else { PLASTER_WHITE });
    k.mover(deep + v(0.0, 0.3, -2.9), Motion::Swing { axis: 1, far: 0.55, every: 19.0, late: 0.0 }, eye);
    k.flight((ax1 - 1, ay + 1, az0 + 9), S, 11, 2, IRON, KEEP);
    k.fill((ax1 - 2, ay + 1, az0 + 20), (ax1, 0, az0 + 20), RIVETED);
    for x in ax1 - 2..=ax1 - 1 {
        for h in 1..=3 {
            k.put(x, h, az0 + 20, AIR);
            k.put(x, h, az0 + 21, AIR);
        }
    }
    for z in az0 + 13..=az0 + 20 {
        k.put(ax1 - 3, 1, z, WROUGHT);
        k.soft(ax1, 1, z, WROUGHT);
    }
    for (x, z) in [(cx - 12, az0 + 10), (cx + 11, az0 + 6), (cx - 12, az1 - 2), (cx, az0 + 5)] {
        k.put(x, -4, z, st(LANTERN, 1));
    }
    k.prop(p::BENCH, mx, ay as f32 + 1.0, az0 as f32 + 5.6, 2.0);
    k.prop(p::BENCH, cx as f32 - 12.5, ay as f32 + 1.0, az0 as f32 + 13.0, 1.0);
    k.bench(ST_LAB, cx - 13, ay + 1, az1 - 1, N);
    k.place("museum", (ax0, az0 + 4, ax1, az0 + 7), ay + 1);
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([cx - side, 0, 6], [cx + side + 1, 1, head], 0.0, GREY_WOOD, GREY_WOOD, false);
    k.far([cx - 18, 6, 40], [cx + 19, 43, 43], 0.0, SIDING_WHITE, SIDING_RED, false);
    k.far([cx - 26, 0, hz0], [cx + 27, 13, hz1], 0.0, white, ROOF_PATINA, true);
    k.far([cx - 11, 13, hz0], [cx + 12, 27, hz1], 0.6, ROOF_PATINA, ROOF_PATINA, false);
    k.far([sx - 5, 0, sz - 5], [sx + 6, 26, sz + 6], 0.3, SIDING_RED, SIDING_WHITE, false);
}

/// How far a place is from the edge of a rectangle with round corners, less than nought within.
fn rounded(p: Vec3, (mx, mz): (f32, f32), (hx, hz): (f32, f32), r: f32) -> f32 {
    let (a, b) = ((p.x - mx).abs() - hx + r, (p.z - mz).abs() - hz + r);
    a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r
}

fn storm_wall(k: &mut Work) {
    // everybody in the town has a bed in here with their name over it. The barnacles go as high as the roofs
    // outside, and nobody will say what year that was
    k.sheet(82, 12);
    let (w, d) = (k.w, k.d);
    let (mx, mz) = (w as f32 * 0.5, 37.0f32);
    let (cx, cz) = (mx as i32, mz as i32);
    let (out, yard) = ((37.5f32, 32.5f32), (23.5f32, 17.5f32));
    let (step, levels) = (6, 4);
    let top = step * levels;
    let lean = |y: i32| y as f32 * 0.05;
    let edge = |x: i32, z: i32| rounded(v(x as f32 + 0.5, 0.0, z as f32 + 0.5), (mx, mz), out, 18.0);
    let court = |x: i32, z: i32| rounded(v(x as f32 + 0.5, 0.0, z as f32 + 0.5), (mx, mz), yard, 4.0);
    // the stairs are ramps in four towers at the corners, the light is a fifth behind
    let towers = [(-1.0f32, -1.0f32, 0.375f32), (1.0, -1.0, 0.625), (1.0, 1.0, 0.875), (-1.0, 1.0, 0.125)].map(|(a, b, at)| ((mx + a * 30.0 - 0.5).floor() as i32, (mz + b * 25.0 - 0.5).floor() as i32, a, b, at));
    let (lx, lz) = (cx, 66);
    let bays_x = [-20, -12, -4, 4, 12, 20];
    let bays_z = [-14, -5, 5, 14];
    for z in 0..d {
        for x in 0..w {
            let (o, i) = (edge(x, z), court(x, z));
            let (dx, dz) = (x - cx, z - cz);
            if o > 0.0 {
                continue;
            }
            for y in -12..=top {
                let o = o + lean(y.max(0));
                if o > 0.0 {
                    continue;
                }
                let n = crate::noise::fbm3(77, x as f32 * 0.16, y as f32 * 0.2, z as f32 * 0.16, 2);
                let grown = y < 16 && n + (9.0 - y as f32) * 0.035 > 0.12;
                let face = if grown { BARNACLES } else if y < 3 { RUSTIC_DARK } else if y % step == 0 { ASHLAR } else { ASHLAR_GREY };
                let floor = y.rem_euclid(step) == 0;
                // rooms against the outer wall, a gallery in front of their doors, an arcade in front of that
                let long = dx.abs() <= 20;
                let wide = dz.abs() <= 14;
                let part = if long { bays_x.contains(&dx) } else if wide { bays_z.contains(&dz) } else { false };
                let s = if y < 0 {
                    if i > 0.0 { FIELD_STONE } else { COBBLE }
                } else if i <= 0.0 {
                    if y == 0 { if (dx + dz) % 6 == 0 { COBBLE } else { HERRING_STONE } } else if y == top { continue } else { AIR }
                } else if o > -2.0 {
                    face
                } else if floor {
                    if y == top { if (dx + dz) % 5 == 0 { PAVER_DARK } else { PAVER } } else if i <= 4.0 { ASHLAR_GREY } else { GREY_WOOD }
                } else if i <= 1.0 {
                    let q = if (dx.abs() as f32) < yard.0 - 2.0 { dx } else { dz };
                    let h = y.rem_euclid(step);
                    if q.rem_euclid(5) == 0 || !(long || wide) && (dx + dz) % 3 == 0 { ASHLAR } else if h == 5 { ASHLAR } else if h == 4 && matches!(q.rem_euclid(5), 1 | 4) { st(ASHLAR, if (dx.abs() as f32) < yard.0 - 2.0 { shape::STAIR_TOP + if q.rem_euclid(5) == 1 { W } else { E } as u16 } else { shape::STAIR_TOP + if q.rem_euclid(5) == 1 { N } else { S } as u16 }) } else if h == 1 && y > step { WROUGHT } else { AIR }
                } else if i <= 4.0 {
                    AIR
                } else if i <= 5.0 || part {
                    if grown && y < 5 { FIELD_STONE } else { PLASTER_WHITE }
                } else {
                    AIR
                };
                k.put(x, y, z, s);
            }
        }
    }
    // the way in, straight through, and what hangs over it. It is barred from outside
    for z in 0..=20 {
        for x in cx - 3..=cx + 2 {
            if edge(x, z) > 0.0 {
                k.put(x, 0, z, if (x + z) % 4 == 0 { COBBLE } else { HERRING_STONE });
                continue;
            }
            k.put(x, 0, z, if x == cx - 3 || x == cx + 2 { RUSTIC_DARK } else { HERRING_STONE });
            for y in 1..=5 {
                k.put(x, y, z, if y == 5 && (x == cx - 3 || x == cx + 2) { RUSTIC_DARK } else { AIR });
            }
        }
    }
    for z in 6..=18 {
        for x in [cx - 4, cx + 3] {
            for y in 1..=5 {
                k.put(x, y, z, if (z - 6) % 4 == 0 { RUSTIC_DARK } else { ASHLAR_GREY });
            }
        }
    }
    let gate: Vec<([i16; 3], State)> = (-2..=3i16).flat_map(|x| (0..=3i16).map(move |y| ([x - 1, y, 0], if y == 0 { st(IRON, shape::POST) } else { SLUICE }))).collect();
    k.mover(v(cx as f32 + 0.5, 4.2, 7.5), Motion::Slide { axis: 1, far: 0.5, every: 9.0, rest: 0.3, late: 0.0 }, gate);
    for y in 1..=9 {
        for x in [cx - 5, cx - 4, cx + 3, cx + 4] {
            k.put(x, y, 4, if y % 3 == 0 { IRON } else { RUSTIC_DARK });
        }
    }
    for x in cx - 5..=cx + 4 {
        k.put(x, 10, 4, ASHLAR);
        k.put(x, 6, 4, ASHLAR);
        k.put(x, 11, 4, st(ASHLAR, shape::SLAB));
        for y in 7..=9 {
            if (cx - 3..=cx + 2).contains(&x) {
                k.put(x, y, 4, if y == 8 && (x == cx - 1 || x == cx) { LAMP_WARM } else { SIDING_BLUE });
            }
        }
    }
    for x in [cx - 6, cx + 5] {
        k.put(x, 3, 4, IRON);
        k.put(x, 3, 3, st(IRON, shape::STAIR_TOP + S as u16));
        k.put(x, 5, 3, LANTERN);
    }
    // (the bar itself stands ready against the wall, as long as the gate is wide)
    k.strut((cx + 7, 1, 3), (cx + 8, 8, 4), DARK_OAK);
    // rooms: what a town needs if it is to stay indoors for a year
    let kinds: [[&'static str; 15]; 4] = [
        ["guardpost", "armoury", "", "police", "cells", "tavern", "scullery", "warehouse", "granary", "boatshop", "smithy", "warehouse", "stable", "store", "warehouse"],
        ["barracks", "barracks", "messhall", "armoury", "barracks", "dorm", "ward", "surgery", "dorm", "chapel", "classroom", "dorm", "workshop", "sewing", "dorm"],
        ["dorm", "flat", "dorm", "flat", "dorm", "flat", "dorm", "flat", "dorm", "flat", "dorm", "flat", "dorm", "flat", "dorm"],
        ["office", "council", "lounge", "study", "office", "library", "bedroom", "bath", "bedroom", "signal", "archive", "bedroom", "observatory", "bedroom", "control"],
    ];
    for f in 0..levels {
        let y = f * step;
        let mut n = 0;
        let mut each = |k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), (hx, hz, dir): (i32, i32, usize), (gx, gz, look): (i32, i32, usize)| {
            let kind = kinds[f as usize][n % 15];
            n += 1;
            if kind.is_empty() {
                return;
            }
            k.door(hx, y + 1, hz, dir, [DOOR_BLUE, DOOR_RED, DOOR_GREEN, DOOR_WHITE][(n + f as usize) % 4]);
            k.put(hx, y + 3, hz, if n % 2 == 0 { GLASS_AMBER } else { BIO_TAG });
            // an embrasure, with a shutter for the weather that comes with things in it
            let ((ox, oz), (sx, sz)) = (DIR[look], DIR[(look + 1) % 4]);
            for a in 0..2 {
                for h in 2..=3 {
                    let Some(q) = (0..12).find(|q| k.c.is_solid(gx + sx * a + ox * q, y + h, gz + sz * a + oz * q)) else { continue };
                    k.put(gx + sx * a + ox * q, y + h, gz + sz * a + oz * q, GLASS_AMBER);
                    for more in q + 1..q + 5 {
                        let (px, pz) = (gx + sx * a + ox * more, gz + sz * a + oz * more);
                        if k.c.is_solid(px, y + h, pz) {
                            k.put(px, y + h, pz, AIR);
                        } else {
                            if h == 3 {
                                k.soft(px, y + 4, pz, st(HULL_RED, shape::STAIR + (look as u16 + 2) % 4));
                            }
                            break;
                        }
                    }
                }
            }
            k.room(if kind == "archive" { "library" } else { kind }, (x0, z0, x1, z1), y + 1, y + step);
            let (lx, lz) = ((x0 + x1) / 2, (z0 + z1) / 2);
            k.soft(lx, y + 5, lz, st(LANTERN, 1));
        };
        // (front, back, and the two ends)
        let (fz, bz) = (cz - 23, cz + 22);
        for q in 0..5 {
            let (a, b) = (cx + bays_x[q] + 1, cx + bays_x[q + 1] - 1);
            each(k, (a, 6, b, fz - 1), ((a + b) / 2, fz, S), ((a + b) / 2, fz - 2, N));
        }
        for q in [0, 1, 3, 4] {
            let (a, b) = (cx + bays_x[q] + 1, cx + bays_x[q + 1] - 1);
            each(k, (a, bz + 1, b, cz + 31), ((a + b) / 2, bz, N), ((a + b) / 2, bz + 2, S));
        }
        let (ex, wx) = (cx + 28, cx - 29);
        for q in 0..3 {
            let (a, b) = (cz + bays_z[q] + 1, cz + bays_z[q + 1] - 1);
            each(k, (ex + 1, a, cx + 36, b), (ex, (a + b) / 2, W), (ex + 2, (a + b) / 2, E));
            each(k, (cx - 37, a, wx - 1, b), (wx, (a + b) / 2, E), (wx - 2, (a + b) / 2, W));
        }
        // lamps along the gallery
        for q in (-20..=20).step_by(10) {
            for z in [cz - 20, cz + 19] {
                k.soft(cx + q, y + 5, z, st(LANTERN, 1));
            }
        }
        for q in [-9, 0, 9] {
            for x in [cx - 26, cx + 25] {
                k.soft(x, y + 5, cz + q, st(LANTERN, 1));
            }
        }
    }
    // ---- the towers
    for (tx, tz, a, b, at) in towers {
        let (fx, fz) = (tx as f32, tz as f32);
        let high = top + 7;
        k.lathe(v(fx + 0.5, -4.0, fz + 0.5), 1, &Line::new(&[(7.0, 0.0), (6.6, 10.0), (6.2, high as f32 + 4.0)]).open().bare(), Some(1.4), |p| { let n = crate::noise::fbm3(78, p.x * 0.16, p.y * 0.2, p.z * 0.16, 2); if p.y < 16.0 && n + (9.0 - p.y) * 0.035 > 0.12 { BARNACLES } else if p.y < 3.0 { RUSTIC_DARK } else if (p.y as i32) % step == 0 { ASHLAR } else { ASHLAR_GREY } });
        for y in -4..=0 {
            k.disc(fx, fz, 5.0, y, FIELD_STONE);
        }
        k.lathe(v(fx + 0.5, 1.0, fz + 0.5), 1, &Line::new(&[(2.2, 0.0), (2.2, high as f32 - 1.0)]), None, |p| if (p.y as i32) % step == 3 { LAMP_WARM } else { ASHLAR_GREY });
        k.spiral((fx, fz), (2.4, 4.8), (0, top), step as f32, at, PAVER_DARK, ASHLAR_GREY, false);
        // through to the gallery on every floor
        for f in 0..=levels {
            let y = f * step;
            for q in 0..60 {
                let t = 4.0 + q as f32 * 0.2;
                let (px, pz) = (fx + 0.5 - a * t * 0.707, fz + 0.5 - b * t * 0.707);
                for e in [-0.8f32, 0.0, 0.8] {
                    let (x, z) = ((px + e * b).floor() as i32, (pz - e * a).floor() as i32);
                    if court(x, z) < 1.4 {
                        continue;
                    }
                    if t > 5.4 || f == 0 {
                        k.put(x, y, z, if f == levels { PAVER } else { ASHLAR_GREY });
                    }
                    for h in 1..=3 {
                        k.put(x, y + h, z, AIR);
                    }
                }
            }
            k.soft((fx + 0.5 - a * 5.4) as i32, y + 4, (fz + 0.5 - b * 5.4) as i32, st(LANTERN, 1));
        }
        for q in 0..8 {
            // slits to look out by on the way up
            let t = q as f32 / 8.0 * std::f32::consts::TAU;
            for f in 0..5 {
                let (x, y, z) = ((fx + 0.5 + t.sin() * 6.0).floor() as i32, f * step + 3 + q as i32 % 3, (fz + 0.5 - t.cos() * 6.0).floor() as i32);
                if edge(x, z) > -1.0 || f == 4 {
                    k.put(x, y, z, GLASS_AMBER);
                    k.put(x, y + 1, z, GLASS_AMBER);
                }
            }
        }
        k.lathe(v(fx + 0.5, high as f32, fz + 0.5), 1, &Line::new(&[(7.4, 0.0), (7.0, 0.9), (4.4, 3.4), (1.4, 6.8), (0.4, 9.0)]), None, |_| ROOF_PATINA);
        k.put(tx, high + 9, tz, st(IRON, shape::POST));
        k.put(tx, high + 10, tz, st(IRON, shape::THIN));
    }
    // ---- the yard: a dock with no way to the sea, and in it, rigged and provisioned, a ship
    let basin = |x: i32, z: i32| rounded(v(x as f32 + 0.5, 0.0, z as f32 + 0.5), (mx, mz), (18.0, 9.0), 4.0);
    for z in cz - 12..=cz + 12 {
        for x in cx - 21..=cx + 21 {
            let q = basin(x, z);
            if q < 0.0 {
                for y in -9..=0 {
                    k.put(x, y, z, if y == 0 { AIR } else if y == -9 { BARNACLES } else { WATER });
                }
            } else if q < 1.0 {
                for y in -9..=0 {
                    k.put(x, y, z, if y == 0 { ASHLAR } else { BARNACLES });
                }
                if (x + z) % 3 == 0 {
                    k.put(x, 1, z, st(IRON, shape::POST));
                }
            }
        }
    }
    let h = Hull { at: v(mx, -7.0, mz), dir: E, long: 33.0, beam: 11.0, deep: 10.4, sheer: 3.4, square: true };
    let (lo, hi) = h.span();
    let coat = k.pick(&[HULL_RED, HULL_GREEN, SIDING_BLUE]);
    k.carve(lo, hi, |p| h.hold(p) < 0.0, |_| AIR);
    k.sculpt(lo, hi, |p| h.far(p).max(-h.hold(p)), |p| if p.y > 3.0 { SIDING_WHITE } else if p.y > 1.6 { GILT } else if p.y < -4.0 { TARRED } else { coat });
    for z in cz - 6..=cz + 6 {
        for x in cx - 17..=cx + 17 {
            for (y, m) in [(-5, GREY_WOOD), (1, OAK)] {
                if h.hold(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)) < 0.4 {
                    k.put(x, y, z, m);
                }
            }
        }
    }
    // (aboard by a plank, below by a stair, and more bunks than there ever were sailors)
    for z in cz - 11..=cz - 3 {
        for x in cx - 2..=cx - 1 {
            for y in 1..=5 {
                if z > cz - 9 || y > 1 {
                    k.put(x, y, z, if y == 1 && z > cz - 9 { GREY_WOOD } else { AIR });
                }
            }
        }
    }
    k.flight((cx - 1, 1, cz - 10), S, 1, 2, GREY_WOOD, KEEP);
    k.put(cx - 2, 1, cz - 9, GREY_WOOD);
    k.put(cx - 1, 1, cz - 9, GREY_WOOD);
    k.flight((cx + 3, -4, cz + 2), E, 6, 1, DARK_OAK, KEEP);
    k.rail((cx + 3, cz + 1, cx + 9, cz + 3), 2, st(DARK_OAK, shape::FENCE));
    for x in cx + 9..=cx + 10 {
        k.put(x, 2, cz + 2, AIR);
    }
    k.room("dorm", (cx - 12, cz - 3, cx + 1, cz + 3), -4, 1);
    k.room("store", (cx + 4, cz - 3, cx + 12, cz), -4, 1);
    for x in [cx - 8, cx - 1, cx + 6] {
        k.soft(x, 0, cz, st(LANTERN, 1));
    }
    for (x, high, wide) in [(cx - 9, 36, 6), (cx + 1, 42, 8), (cx + 10, 33, 5)] {
        k.post(x, cz, 2, high, DARK_OAK);
        for (y, r) in [(high * 5 / 12, wide), (high * 3 / 4, wide * 2 / 3)] {
            for z in cz - r..=cz + r {
                k.put(x + 1, y, z, st(DARK_OAK, shape::BEAM_Z));
                if z != cz {
                    k.put(x + 1, y - 1, z, if (z - cz) % 3 == 0 { st(SAILCLOTH, shape::BEAM_Z) } else { SAILCLOTH });
                }
            }
        }
        for s in [-1, 1] {
            for q in 0..12 {
                k.soft(x - 1, 4 + q, cz + s * (6 - q / 2), st(IRON, shape::THIN));
            }
        }
        let flag: Vec<([i16; 3], State)> = (1..=5i16).flat_map(|z| (0..=2i16).filter(move |y| (y - 1).abs() * 4 <= 7 - z).map(move |y| ([0, y, z], st(if y == 1 { SAILCLOTH } else { AWNING_RED }, shape::PLATE + E as u16)))).collect();
        k.mover(v(x as f32 + 0.5, high as f32 - 1.5, mz + 0.5), Motion::Swing { axis: 1, far: 0.4, every: 4.0 + x as f32 * 0.02, late: 0.0 }, flag);
    }
    k.strut((cx + 16, 5, cz), (cx + 22, 9, cz), DARK_OAK);
    // ---- the terrace: guns nobody has the shot for, a crane, the bell, and the light
    for z in 0..d {
        for x in 0..w {
            let (o, i) = (edge(x, z) + lean(top), court(x, z));
            if o > 0.0 || i <= 0.0 || !k.free(x, top + 1, z) || k.free(x, top, z) {
                continue;
            }
            if o > -1.2 {
                k.put(x, top + 1, z, ASHLAR);
                k.put(x, top + 2, z, if (x + z).rem_euclid(4) < 2 { ASHLAR } else { st(ASHLAR, shape::SLAB) });
                if (x + z).rem_euclid(4) == 0 {
                    k.put(x, top + 3, z, st(ASHLAR, shape::SLAB));
                }
            } else if i <= 1.0 {
                k.put(x, top + 1, z, WROUGHT);
            }
        }
    }
    let (y, my) = (top + 1, top as f32 + 2.0);
    for q in [-16, -8, 8, 16] {
        for (z, s) in [(cz - 28, -1.0f32), (cz + 27, 1.0)] {
            if (q as i32).abs() < 10 && s > 0.0 {
                continue;
            }
            let at = v((cx + q) as f32 + 0.5, my, z as f32 + 0.5);
            k.model(&[Lump::limb(at + v(0.0, 0.1, -s * 1.8), at + v(0.0, 0.5, s * 1.6), 0.62, 0.42, IRON)], 0.1);
            for x in [-1, 1] {
                k.put(cx + q + x, y, z, st(DARK_OAK, shape::SLAB));
            }
        }
    }
    let mut jib: Vec<([i16; 3], State)> = (-3..=11i16).map(|q| ([q, 0, 0], if q < -1 { IRON } else { st(DARK_OAK, shape::BEAM_X) })).collect();
    jib.extend((1..=9i16).map(|y| ([11, -y, 0], CHAIN)));
    jib.push(([11, -10, 0], CRATE));
    for s in [-1, 1] {
        let x = cx + s * 27;
        k.post(x, cz, y, y + 6, DARK_OAK);
        k.mover(v(x as f32 + 0.5, y as f32 + 7.5, mz + 0.5), Motion::Swing { axis: 1, far: 1.2, every: 41.0 + s as f32 * 6.0, late: if s > 0 { 0.5 } else { 0.0 } }, jib.clone());
        for z in [-8, 8] {
            k.prop(p::BENCH, (x - s * 2) as f32 + 0.5, y as f32, (cz + z) as f32 + 0.5, if s > 0 { 1.0 } else { 3.0 });
        }
    }
    let (fx, fz) = (lx as f32, lz as f32);
    let high = 60;
    k.lathe(v(fx + 0.5, -4.0, fz + 0.5), 1, &Line::new(&[(7.2, 0.0), (6.6, 24.0), (5.9, high as f32 + 4.0)]).open().bare(), Some(1.2), |p| if p.y < 24.0 { if p.y < 3.0 { RUSTIC_DARK } else { ASHLAR_GREY } } else if (p.y as i32 / 6) % 2 == 0 { SIDING_RED } else { PLASTER_WHITE });
    for y in -4..=0 {
        k.disc(fx, fz, 5.4, y, FIELD_STONE);
    }
    k.lathe(v(fx + 0.5, 1.0, fz + 0.5), 1, &Line::new(&[(2.0, 0.0), (2.0, high as f32 + 1.0)]), None, |p| if (p.y as i32) % step == 3 { LAMP_WARM } else { ASHLAR_GREY });
    k.spiral((fx, fz), (2.2, 4.6), (0, high), step as f32, 0.0, PAVER_DARK, ASHLAR_GREY, false);
    for f in 0..=levels {
        let y = f * step;
        for z in cz + 19..=lz - 4 {
            for x in lx - 1..=lx + 1 {
                if z > lz - 7 || f < levels || court(x, z) > 1.4 {
                    if z < lz - 4 {
                        k.put(x, y, z, if f == levels { PAVER } else { ASHLAR_GREY });
                    }
                    for h in 1..=3 {
                        k.put(x, y + h, z, AIR);
                    }
                }
            }
        }
        k.put(lx, y + 4, lz - 6, st(LANTERN, 1));
    }
    for y in (30..high - 2).step_by(6) {
        for (dir, more) in [(N, 0), (E, 2), (S, 4), (W, 1)] {
            let (dx, dz) = DIR[dir];
            if let Some(q) = (5..8).find(|q| k.c.is_solid(lx + dx * q, y + more, lz + dz * q)) {
                k.put(lx + dx * q, y + more, lz + dz * q, GLASS_AMBER);
                k.put(lx + dx * q, y + more + 1, lz + dz * q, GLASS_AMBER);
            }
        }
    }
    // the lantern. It does not look at the sea
    for r in [7.2f32, 6.6] {
        k.ring(fx, fz, 4.7, r, high, if r > 7.0 { ASHLAR } else { GREY_WOOD });
    }
    k.ring(fx, fz, 6.4, 7.2, high + 1, WROUGHT);
    k.ring(fx, fz, 4.0, 4.8, high + 5, IRON);
    for q in 0..16 {
        let t = q as f32 / 16.0 * std::f32::consts::TAU;
        let (x, z) = ((fx + 0.5 + t.sin() * 5.0).floor() as i32, (fz + 0.5 - t.cos() * 5.0).floor() as i32);
        for y in high + 1..=high + 5 {
            k.soft(x, y, z, if q % 4 == 0 { IRON } else { GLASS });
        }
    }
    for y in high + 1..=high + 3 {
        k.put(lx, y, lz - 5, AIR);
        k.put(lx + 1, y, lz - 5, AIR);
    }
    k.lathe(v(fx + 0.5, high as f32 + 6.0, fz + 0.5), 1, &Line::new(&[(6.0, 0.0), (5.4, 1.6), (3.0, 3.8), (0.8, 5.6)]), None, |_| ROOF_PATINA);
    k.put(lx, high + 12, lz, st(IRON, shape::POST));
    k.put(lx, high + 13, lz, st(IRON, shape::THIN));
    k.fill((lx - 1, high + 3, lz - 1), (lx + 1, high + 4, lz + 1), LAMP);
    let mut beam: Vec<([i16; 3], State)> = vec![];
    for q in 3..=26i16 {
        beam.push(([q, 0, 0], st(LED_WHITE, if q < 12 { shape::BEAM_X } else { shape::SLAB })));
    }
    k.mover(v(fx + 0.5, high as f32 + 3.9, fz + 0.5), Motion::Spin { axis: 1, rate: 0.05 }, beam);
    k.prop(p::BELL, (cx + 4) as f32 + 0.5, y as f32 + 3.0, (cz + 26) as f32 + 0.5, 0.0);
    for x in [cx + 3, cx + 5] {
        k.post(x, cz + 26, y, y + 5, DARK_OAK);
    }
    k.put(cx + 4, y + 5, cz + 26, DARK_OAK);
    // what stands about in the yard
    for (t, x, z) in [(p::CRATE_S, -20, -13), (p::BARREL, -19, -13), (p::BARREL, -20, 13), (p::ANCHOR, 20, -13), (p::NET, 16, -14), (p::WELL, 20, 13), (p::CRATE_S, 21, -11), (p::CART, -20, 0)] {
        k.prop(t, (cx + x) as f32 + 0.5, 1.0, (cz + z) as f32 + 0.5, 0.0);
    }
    for (b, x, z, f) in [(ST_STALL, -10, -14, S), (ST_STALL, 8, -14, S), (ST_WORKBENCH, -12, 14, N), (ST_WORKBENCH, 10, 14, N)] {
        k.bench(b, cx + x, 1, cz + z, f);
    }
    k.focus(cx, 1, cz - 14, S);
    k.entry(cx, 0);
    k.storeys = 11;
    k.far([cx - 37, 0, 12], [cx + 37, top, cz + 25], 0.05, ASHLAR_GREY, PAVER, true);
    k.far([cx - 26, 0, 5], [cx + 26, top, cz + 32], 0.05, ASHLAR_GREY, PAVER, true);
    k.far([lx - 6, 0, lz - 6], [lx + 7, high + 6, lz + 7], 0.12, PLASTER_WHITE, ROOF_PATINA, true);
    for (tx, tz, ..) in towers {
        k.far([tx - 6, 0, tz - 6], [tx + 7, top + 7, tz + 7], 0.0, ASHLAR_GREY, ROOF_PATINA, true);
        k.far([tx - 7, top + 7, tz - 7], [tx + 8, top + 16, tz + 8], 0.95, ROOF_PATINA, ROOF_PATINA, false);
    }
}

/// The lines of something that will never float again: from stern to bow along x, how wide, how high its rail is over its keel.
#[derive(Clone, Copy)]
struct Hulk {
    x0: f32,
    long: f32,
    z: f32,
    half: f32,
    keel: f32,
    rim: f32,
}
impl Hulk {
    /// How far a place is from her sides and her bottom, less than nought within. (Broad below, for what they keep there.)
    fn hold(&self, p: Vec3) -> f32 {
        let t = (p.x - self.x0) / self.long;
        let k = ((p.y - self.keel) / (self.rim - self.keel)).clamp(0.0, 1.0);
        let bow = (((t - 0.70) / 0.30).clamp(0.0, 1.0) * (1.25 - 0.25 * k)).min(1.0);
        let wide = self.half * (1.0 - bow.powf(2.4)).max(0.0) * (1.0 - ((0.10 - t).max(0.0) / 0.10).powi(2) * 0.28) * (k.powf(0.27) * (1.0 - 0.06 * k));
        ((p.z - self.z).abs() - wide).max(self.keel - p.y).max((self.x0 - p.x).max(p.x - self.x0 - self.long))
    }
    /// The same with the rail for a top.
    fn far(&self, p: Vec3) -> f32 {
        let t = (p.x - self.x0) / self.long;
        self.hold(p).max(p.y - self.rim - 2.4 * ((t - 0.45).abs() * 1.8).powi(3))
    }
}

/// A shed on somebody's deck: its outside, the deck it stands on, its boards, its roof, and what it is for. The door is toward the
/// street, a pipe comes out at the back, and it has no cellar, whatever is under it.
fn deckhouse(k: &mut Work, (x0, z0, x1, z1): (i32, i32, i32, i32), y: i32, wall: Id, (kind, top): (Roof, Id), what: &'static str) {
    for z in z0..=z1 {
        for x in x0..=x1 {
            let (a, b) = (x == x0 || x == x1, z == z0 || z == z1);
            let i = if b { x - x0 } else { z - z0 };
            for h in 1..=4 {
                k.put(x, y + h, z, if !(a || b) { AIR } else if a && b || h == 4 { DARK_LOG } else if i % 3 == 1 && h > 1 { WINDOW } else { wall });
            }
            k.put(x, y + 5, z, DARK_OAK);
        }
    }
    lid(k, (x0, z0, x1, z1), y + 5, kind, top);
    close(k, (x0, z0, x1, z1), y + 6, |_, _| wall);
    let door = (x0 + x1 + 1) / 2;
    k.fill((door - 1, y + 1, z0), (door + 1, y + 3, z0), wall);
    k.door(door, y + 1, z0, N, DOOR_PLANK);
    k.put(door - 1, y + 3, z0 - 1, st(LANTERN, 0));
    let (px, pz) = (x1 - 1, z1 - 1);
    k.fill((px, y + 6, pz), (px, y + 10, pz), st(IRON, shape::POST));
    k.put(px, y + 11, pz, st(RUST_PLATE, shape::SLAB));
    k.smoke(px, y + 12, pz);
    k.room(what, (x0 + 1, z0 + 1, x1 - 1, z1 - 1), y + 1, y + 5);
}

fn hulk(k: &mut Work) {
    // she was condemned forty years ago, and so has everybody been who ever came aboard. In the last cell of the hold somebody
    // has cut a mark for how high the tide came each time he was there. The marks go on up past the ceiling
    let big = k.w > 35;
    let (w, d, cx) = (k.w, k.d, k.w / 2);
    let h = if big { Hulk { x0: 1.5, long: 46.0, z: 16.5, half: 7.4, keel: -6.0, rim: 7.6 } } else { Hulk { x0: 1.5, long: 26.0, z: 12.5, half: 5.6, keel: -5.0, rim: 6.6 } };
    let decks = if big { [-4, 1, 6] } else { [-4, 0, 5] };
    let zc = h.z as i32;
    k.sheet(36, 9);
    let band = k.pick(&[SIDING_YELLOW, SIDING_PEELING, SIDING_WHITE, HULL_RED]);
    let wood = if k.o.tier >= 2 { TEAK } else { GREY_WOOD };
    // ---- a quay to stand on and look at her from
    k.floor((0, 0, w - 1, 5), 0, |x, z| if z == 5 { ASHLAR_GREY } else if (x * 3 + z * 5) % 7 < 3 { GRAVEL } else { COBBLE });
    if big {
        // (she was brought up a cut, and the cut was closed behind her. She lies in what is left of the sea in there)
        k.pool((1, 6, w - 2, d - 2), -1, 6, ASHLAR_GREY);
        k.floor((0, 6, w - 1, d - 1), 0, |x, z| if x == 0 || x == w - 1 || z == d - 1 { ASHLAR_GREY } else { AIR });
    }
    // ---- the hull of her: weed, tar, and a band of paint along the ports from when she was somebody
    let skin = move |p: Vec3| {
        let y = p.y.floor() as i32;
        if y <= -3 { BARNACLES } else if y < 0 { HULL_GREEN } else if y == decks[1] + 2 || y == decks[1] + 3 { band } else if y as f32 > h.rim - 1.4 { DARK_OAK } else { TARRED }
    };
    let (lo, hi) = (v(0.0, h.keel - 1.0, h.z - h.half - 1.0), v(w as f32, h.rim + 3.0, h.z + h.half + 1.0));
    k.sculpt(lo, hi, move |p| h.far(p), skin);
    k.carve(lo, hi, move |p| h.hold(p) < -0.95 && p.y > h.keel + 1.0, |_| AIR);
    let inside = move |x: i32, y: i32, z: i32, less: f32| h.hold(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5)) < -less;
    for (i, y) in decks.into_iter().enumerate() {
        for z in 0..d {
            for x in 0..w {
                if inside(x, y, z, 0.9) {
                    k.put(x, y, z, if i == 0 { if (x * 5 + z * 3) % 11 < 2 { WATER } else { SPRUCE } } else { wood });
                    if i == 0 {
                        k.put(x, y - 1, z, TARRED);
                    }
                }
            }
        }
    }
    // ---- the hold: under the water, in the dark. The cells are on the far side, so that they cannot hear the street
    let (s0, s1) = if big { (cx - 17, cx + 12) } else { (cx - 9, cx + 6) };
    let bars = zc + if big { 0 } else { 0 };
    let depth = if big { 4 } else { 3 };
    for x in s0..=s1 {
        for z in bars..=bars + depth {
            k.put(x, decks[0], z, SPRUCE);
        }
    }
    let n = k.cells((s0, bars, s1, bars + depth), (decks[0] + 1, decks[1]), N, 3, TARRED).len();
    let _ = n;
    // ---- the deck one comes in on: the desk, and doors to either side of it
    let y1 = decks[1];
    let (b0, b1) = if big { (cx - 7, cx + 7) } else { (cx - 5, cx + 5) };
    for x in [b0, b1] {
        for z in 0..d {
            for y in y1 + 1..decks[2] {
                if inside(x, y, z, 0.9) {
                    k.put(x, y, z, if y == decks[2] - 1 { DARK_LOG } else { BATTEN_TAR });
                }
            }
        }
        k.door(x, y1 + 1, zc - 1, if x < cx { W } else { E }, if x < cx { DOOR_BARS } else { DOOR_PLANK });
    }
    if big {
        // aft, two rows of them with a passage between, and a port to each; she had thirty-two guns
        for x in b0 - 12..b0 {
            for z in zc - 6..=zc + 6 {
                k.put(x, y1, z, if inside(x, y1, z, 0.4) { wood } else { k.c.get(x, y1, z) });
            }
        }
        k.cells((b0 - 12, zc + 1, b0 - 1, zc + 4), (y1 + 1, decks[2]), N, 3, TARRED);
        k.cells((b0 - 12, zc - 5, b0 - 1, zc - 2), (y1 + 1, decks[2]), S, 3, TARRED);
        // forward, the ones who look after them, in hammocks, and what they do it with
        for i in 0..4 {
            k.prop(p::HAMMOCK, b1 as f32 + 2.4 + i as f32 * 1.9, y1 as f32 + 1.0, h.z + 2.4, 0.0);
            k.prop(p::SEA_CHEST, b1 as f32 + 2.4 + i as f32 * 1.9, y1 as f32 + 1.0, h.z - 3.6, 2.0);
        }
        k.supper(p::TABLE, b1 as f32 + 3.4, y1 as f32 + 1.0, h.z - 1.4, true, p::STOOL, &[p::TANKARD, p::CARDS]);
        k.place("barracks", (b1 + 1, zc - 4, b1 + 9, zc + 4), y1 + 1);
    } else {
        k.prop(p::HAMMOCK, b1 as f32 + 3.2, y1 as f32 + 1.0, h.z + 1.5, 1.0);
        k.prop(p::SEA_CHEST, b1 as f32 + 2.0, y1 as f32 + 1.0, h.z - 2.2, 2.0);
        k.place("barracks", (b1 + 1, zc - 2, b1 + 5, zc + 2), y1 + 1);
        k.cells((b0 - 5, zc, b0 - 1, zc + 3), (y1 + 1, decks[2]), N, 4, TARRED);
    }
    let (near, far) = if big { (zc - 3, zc + 4) } else { (zc - 2, zc + 3) };
    k.flight((cx - 5 + (!big) as i32, y1 + 1, far), E, decks[2] - y1, 1, DARK_OAK, KEEP);
    let low = y1 - decks[0];
    k.flight((cx - 1 - low, decks[0] + 1, near), E, low, 1, DARK_OAK, KEEP);
    k.brink((b0 + 2, near - 1, b1, near + 1), y1, st(DARK_OAK, shape::FENCE));
    k.bench(ST_GUARD, cx + 3, y1 + 1, zc - 2, E);
    k.prop(p::COUNTER_S, cx as f32 + 3.5, y1 as f32 + 1.0, zc as f32 - 0.4, 3.0);
    k.prop(p::LEDGER, cx as f32 + 3.5, y1 as f32 + 2.0, zc as f32 - 0.5, 1.0);
    k.prop(p::WEAPON_RACK, b1 as f32 - 0.2, y1 as f32 + 1.0, zc as f32 - 2.4, 3.0);
    k.prop(p::BENCH, cx as f32 - 3.0, y1 as f32 + 1.0, zc as f32 + 1.6, 0.0);
    k.prop(p::OILSKINS, b0 as f32 + 1.1, y1 as f32 + 2.0, zc as f32 - 2.4, 1.0);
    k.bench(ST_BOARD, b1 - 1, y1 + 1, zc + if big { 3 } else { 2 }, W);
    k.prop(p::RUM_CASK, b1 as f32 - 0.3, y1 as f32 + 1.0, zc as f32 + 1.4, 3.0);
    k.prop(p::STOOL, cx as f32 + 1.6, y1 as f32 + 1.0, zc as f32 - 0.6, 1.0);
    k.prop(p::BAROMETER, b0 as f32 + 1.1, y1 as f32 + 2.2, zc as f32 + 1.6, 1.0);
    // a light every few steps, on every deck of her, for those who come round with the keys
    for y in [decks[0], y1] {
        let top = if y == y1 { decks[2] } else { y1 };
        for x in (if big { cx - 18 } else { cx - 9 }..=cx + if big { 16 } else { 7 }).step_by(5) {
            for z in [zc - 1, zc - 2] {
                if k.free(x, top - 1, z) && !k.free(x, top, z) && inside(x, top - 1, z, 1.2) {
                    k.put(x, top - 1, z, st(LANTERN, 1));
                    break;
                }
            }
        }
    }
    k.place("police", (b0 + 1, zc - 4, b1 - 1, zc + 3), y1 + 1);
    // ---- her sides again, wherever a room was cut too near them; then the ports, and iron in the ports
    let hollow = |k: &Work, x: i32, y: i32, z: i32| k.c.get(x, y, z) == AIR || k.c.get(x, y, z) == KEEP;
    for y in h.keel as i32..=h.rim as i32 - 1 {
        for z in 0..d {
            for x in 0..w {
                let q = h.hold(v(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5));
                if q <= -0.05 && q > -0.9 && (hollow(k, x, y, z) || id(k.c.get(x, y, z)) == BARS) {
                    k.put(x, y, z, skin(v(x as f32, y as f32 + 0.5, z as f32)));
                }
            }
        }
    }
    for x in (3..w - 9).step_by(4) {
        for (dir, side) in [(N, -1i32), (S, 1)] {
            for y in [y1 + 3] {
                let Some(z) = (0..d).map(|q| if side < 0 { q } else { d - 1 - q }).find(|z| !k.free(x, y, *z)) else { continue };
                if (z - zc).abs() < 3 || (x - cx).abs() < 3 && side < 0 {
                    continue;
                }
                k.put(x, y, z, st(BARS, shape::PANE));
                k.put(x, y, z - side, AIR);
                // the lid of it, propped up
                k.put(x, y + 1, z + side, st(HULL_RED, shape::STAIR + if dir == N { S } else { N } as u16));
            }
        }
    }
    // ---- a plank to come aboard by, and a hole in her side at the end of the plank
    let near = (0..d).find(|z| !k.free(cx, y1 + 2, *z)).unwrap_or(zc - 6);
    for z in 6..=near + 1 {
        for x in cx - 1..=cx + 1 {
            for y in y1 + 1..=y1 + 3 {
                k.put(x, y, z, AIR);
            }
            if z <= near {
                k.put(x, 0, z, if big || z > 6 { DRIFTWOOD } else { GRAVEL });
                if y1 > 0 && z >= near - 1 {
                    k.put(x, 1, z, if z == near { wood } else { st(DRIFTWOOD, shape::STAIR + S as u16) });
                }
            }
        }
        for x in [cx - 2, cx + 2] {
            if z < near {
                k.put(x, 1, z, st(ROPE_BALE, shape::PANE));
                k.put(x, 0, z, st(DRIFTWOOD, shape::SLAB));
                if z % 3 == 0 {
                    k.fill((x, if big { -7 } else { 0 }, z), (x, 2, z), DARK_LOG);
                }
            }
        }
    }
    for x in [cx - 2, cx + 2] {
        k.fill((x, y1 + 1, near), (x, y1 + 4, near), IRON);
        k.put(x, y1 + 3, near - 1, st(LANTERN, 0));
    }
    k.fill((cx - 1, y1 + 4, near), (cx + 1, y1 + 4, near), IRON);
    // ---- on deck: the stumps of three masts, and sheds, which is what she has now instead of sails
    let y2 = decks[2];
    for z in 0..d {
        for x in 0..w {
            // (a board all round it, so that they fall in rather than out)
            if inside(x, y2 + 1, z, 0.0) && !inside(x, y2 + 1, z, 0.9) {
                k.put(x, y2 + 1, z, DARK_OAK);
            }
            let y = (h.rim as i32 - 1..h.rim as i32 + 4).rev().find(|y| !k.free(x, *y, z));
            if let Some(y) = y.filter(|y| *y > y2 && !inside(x, *y, z, 0.9) && inside(x, y2, z, -0.4)) {
                if (x - cx).abs() > 1 || z > zc {
                    k.soft(x, y + 1, z, st(DRIFTWOOD, shape::FENCE));
                }
            }
        }
    }
    let masts: &[(i32, i32)] = if big { &[(-13, 13), (2, 21), (15, 12)] } else { &[(2, 16)] };
    for (i, (a, top)) in masts.iter().enumerate() {
        let (x, top) = (cx + a, *top);
        for y in y2 + 1..=top {
            k.put(x, y, zc, DARK_LOG);
            if y < y2 + 4 && big {
                for (p, q) in DIR {
                    k.soft(x + p, y, zc + q, st(DARK_LOG, shape::POST));
                }
            }
        }
        k.put(x, top + 1, zc, st(if i == 1 { IRON } else { DARK_LOG }, shape::SLAB));
    }
    // the tall one has a yard across it still, with two black balls: up is one more, down is one fewer
    let (mx, mt) = (cx + masts[big as usize].0, masts[big as usize].1);
    k.fill((mx - 5, mt - 3, zc), (mx + 5, mt - 3, zc), st(DARK_LOG, shape::BEAM_X));
    for (q, late) in [(-4i32, 0.0f32), (4, 0.5)] {
        let ball = vec![([0, 0, 0], OBSIDIAN), ([0, 1, 0], st(OBSIDIAN, shape::SLAB)), ([0, -1, 0], st(OBSIDIAN, shape::SLAB_TOP)), ([1, 0, 0], st(OBSIDIAN, shape::PANEL + W as u16)), ([-1, 0, 0], st(OBSIDIAN, shape::PANEL + E as u16)), ([0, 0, 1], st(OBSIDIAN, shape::PANEL + N as u16)), ([0, 0, -1], st(OBSIDIAN, shape::PANEL + S as u16))];
        let from = y2 + 5;
        k.mover(v((mx + q) as f32 + 0.5, from as f32 + 0.5, zc as f32 + 0.5), Motion::Slide { axis: 1, far: (mt - 5 - from) as f32, every: 47.0, rest: 0.3, late }, ball);
        for y in from..mt - 3 {
            k.soft(mx + q, y, zc + 1, st(ROPE_BALE, shape::THIN));
        }
    }
    let nest = mt - 7;
    k.floor((mx - 2, zc - 2, mx + 2, zc + 2), nest, |x, z| if (x - mx).abs() + (z - zc).abs() == 4 { KEEP } else { wood });
    k.put(mx, nest, zc, DARK_LOG);
    for (a, b) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
        let (a, b): (i32, i32) = (a, b);
        if a.abs().max(b.abs()) == 2 && a.abs() + b.abs() < 4 {
            k.put(mx + a, nest + 1, zc + b, st(DRIFTWOOD, shape::FENCE));
        }
    }
    k.ladder(mx, zc - 1, y2 + 1, nest, S);
    k.put(mx, nest + 1, zc - 1, AIR);
    k.put(mx + 2, nest + 2, zc, LANTERN);
    k.place("guardpost", (mx + 1, zc - 1, mx + 1, zc), nest + 1);
    let tiles = k.pick(&[ROOF_WOOD, ROOF_RED, CORRUGATED_RUST]);
    let boards = k.pick(&[SIDING_PEELING, SIDING_GREEN, SIDING_WHITE]);
    if big {
        deckhouse(k, (cx - 21, zc - 4, cx - 14, zc + 4), y2, boards, (Roof::Gable, tiles), "office");
        deckhouse(k, (cx + 6, zc - 4, cx + 12, zc + 3), y2, k.s.wall, (Roof::Shed, CORRUGATED_RUST), "messhall");
    } else {
        deckhouse(k, (cx - 10, zc - 3, cx - 4, zc + 3), y2, boards, (Roof::Gable, tiles), "guardpost");
    }
    // the washing, which is never dry
    let line = if big { (cx - 11, cx + 1) } else { (cx - 3, cx + 2) };
    k.garland(v(line.0 as f32 + 0.5, y2 as f32 + 4.5, h.z + 2.0), v(line.1 as f32 + 0.5, y2 as f32 + 4.8, h.z), 0.8, ROPE_BALE, 2, st(k.s.shutter, shape::PLATE + N as u16));
    for i in 0..if big { 5 } else { 2 } {
        let m = k.pick(&[SAILCLOTH, PLASTER_BLUE, DAMASK_FADED, AWNING_OCHRE]);
        k.soft(line.0 + 1 + i * 2, y2 + 3, zc + 1, st(m, shape::PLATE + N as u16));
    }
    // ---- at the bow the lady who was to bring them all luck. Somebody has tied a cloth round her eyes
    let bow = h.x0 + h.long;
    let hy = h.rim + if big { 1.0 } else { 0.4 };
    let g = |a: f32, y: f32, z: f32| v(bow - 1.4 + a, hy + y, h.z + z);
    let lady = [Lump::limb(g(-1.6, -4.4, 0.0), g(0.6, -0.6, 0.0), 0.8, 1.3, SAILCLOTH), Lump::egg(g(1.0, 0.8, 0.0), v(1.0, 1.4, 1.2), SAILCLOTH), Lump::egg(g(1.7, 2.9, 0.0), v(0.95, 1.15, 0.95), DRIFTWOOD), Lump::limb(g(1.75, 3.0, -0.95), g(1.75, 3.0, 0.95), 0.5, 0.5, CLAD_BLACK), Lump::limb(g(1.0, 1.4, -0.9), g(-0.2, -1.2, -1.6), 0.45, 0.4, DRIFTWOOD), Lump::limb(g(1.0, 1.4, 0.9), g(-0.2, -1.2, 1.6), 0.45, 0.4, DRIFTWOOD)];
    k.model(&lady, 0.4);
    // what she lies to: a chain each end, and stumps on the quay to put the chain round
    for (x, to) in [(4, 6.0f32), (w - 5, bow - 7.0)] {
        for y in 1..=2 {
            k.put(x, y, 4, st(if y == 1 { IRON } else { STEEL_DARK }, if y == 1 { shape::CUBE } else { shape::SLAB }));
        }
        let z = (0..d).find(|z| !k.free(to as i32, h.rim as i32 - 1, *z)).unwrap_or(zc - 5);
        k.garland(v(x as f32 + 0.5, 2.0, 4.5), v(to, h.rim - 1.0, z as f32 - 0.5), if big { 1.6 } else { 0.8 }, RUST_HEAVY, 0, KEEP);
    }
    // ---- an arm over the edge of the quay with a cage on it. It is for washing them
    let (ax, az) = if big { (cx - 9, 4) } else { (cx - 6, 3) };
    k.fill((ax, 0, az), (ax, 9, az), DARK_LOG);
    let reach = if big { 4 } else { 3 };
    k.fill((ax, 9, az), (ax, 9, az + reach), st(DARK_LOG, shape::BEAM_Z));
    k.put(ax, 8, az + 1, st(DARK_LOG, shape::STAIR_TOP + N as u16));
    let mut cage: Vec<([i16; 3], State)> = (5..=14i16).map(|y| ([0, y, 0], CHAIN)).collect();
    for a in -1..=1i16 {
        for c in -1..=1i16 {
            cage.push(([a, 0, c], st(RUST_HEAVY, shape::SLAB)));
            cage.push(([a, 4, c], st(RUST_HEAVY, shape::SLAB_TOP)));
            if (a, c) != (0, 0) {
                cage.extend((1..=3).map(|y| ([a, y, c], st(BARS, shape::PANE))));
            }
        }
    }
    let (from, far) = if big { (-4.0, 7.0) } else { (1.0, 2.6) };
    k.mover(v(ax as f32 + 0.5, from, (az + reach) as f32 + 0.5), Motion::Slide { axis: 1, far, every: 39.0, rest: 0.26, late: 0.0 }, cage);
    k.prop(p::PILLORY, cx as f32 + 5.6, 1.0, 3.0, 0.2);
    k.bench(ST_BOARD, cx + 3, 1, 2, N);
    k.prop(p::LOBSTER_POT, cx as f32 + 8.4, 1.0, 2.4, 0.6);
    // ---- and nailed up over the hole in her side what she is now
    if big {
        for x in [cx - 2, cx + 2] {
            k.fill((x, y1 + 5, near), (x, h.rim as i32 + 2, near), st(DRIFTWOOD, shape::POST));
        }
        k.badge((cx, h.rim as i32 + 1, near), 1, true);
    } else {
        k.shield((cx, y1 + 5, near - 1), HULL_GREEN, SIDING_BLUE, SIDING_YELLOW);
        // she stands on the shore, held up by whatever was lying about
        for x in [6, 11, 18, 22] {
            for (z, q) in [(zc - 7, 1), (zc + 7, -1)] {
                if (x - cx).abs() > 2 { k.strut((x, 0, z), (x, 4, z + q * 2), DARK_LOG) }
            }
        }
    }
    k.entry(cx, 0);
    k.storeys = 3;
    k.far([2, 0, zc - 6], [w - 8, h.rim as i32 + 1, zc + 7], 0.0, TARRED, wood, false);
    k.far([cx - 1 + masts[big as usize].0, y2, zc - 1], [cx + 1 + masts[big as usize].0, mt, zc + 1], 0.0, DARK_LOG, DARK_LOG, false);
}

/// A shell as large as a church, standing on its lip: where its axis is, and how high its point. It is one tube wound upward,
/// smaller by so much with every turn, and the first of it opens toward the street.
#[derive(Clone, Copy)]
struct Conch {
    x: f32,
    z: f32,
    top: f32,
}
impl Conch {
    const FAT: f32 = 8.4;
    const OUT: f32 = 7.6;
    /// How much smaller it is by then; where the middle of the tube is, out from the axis and up; how thick it is.
    fn at(&self, t: f32) -> (f32, f32, f32) {
        let g = 0.62f32.powf(t);
        (Self::OUT * g, self.top - (self.top - Self::FAT) * g, Self::FAT * g)
    }
    /// How many times round one has been, on the lowest turn that comes by there.
    fn turn(&self, p: Vec3) -> f32 {
        ((p.x - self.x).atan2(self.z - p.z) / std::f32::consts::TAU - 0.25).rem_euclid(1.0)
    }
    /// How far a place is from the outside of it, and which turn it belongs to.
    fn far(&self, p: Vec3) -> (f32, f32) {
        let (q, t0) = ((p.x - self.x).hypot(p.z - self.z), self.turn(p));
        let mut best = (0..5).map(|n| { let t = t0 + n as f32; let (o, y, r) = self.at(t); ((q - o).hypot(p.y - y) - r, t) }).fold((99.0f32, 0.0), |a, b| if b.0 < a.0 { b } else { a });
        // the belly of it, which goes down into the ground
        let e = (p - v(self.x, 6.0, self.z)) / v(12.6, 11.5, 12.6);
        let d = (e.length() - 1.0) * 11.0;
        if d < best.0 {
            best = (d, t0 + 0.0);
        }
        // the lip
        let on = (self.z - p.z) / 9.6;
        if (-0.1..=1.0).contains(&on) {
            let d = (p.x - self.x - Self::OUT).hypot(p.y - Self::FAT) - Self::FAT - on.max(0.0).powi(3) * 2.6;
            if d < best.0 {
                best = (d, -on * 0.3);
            }
        }
        best
    }
}

fn conch(k: &mut Work) {
    // whoever has the shell in his hands may speak, and nobody else. If one puts one's ear to that one it is the sea. If one puts
    // it to the wall of the house it is somebody reading out names
    k.sheet(46, 4);
    let (w, d) = (k.w, k.d);
    let c = Conch { x: 17.9, z: 30.5, top: 34.0 };
    let mouth = 25; // the middle of the lip, across the front
    let (ax, az) = (c.x as i32, c.z as i32);
    let tints = [[ADOBE_WHITE, ASHLAR_ROSE], [PLASTER_CREAM, PLASTER_PINK], [CHALK, ASHLAR_ROSE]][k.r.below(3)];
    const F: i32 = 2;
    // ---- boards and sand in front of it, and steps to listen from
    k.floor((0, 0, w - 1, d - 1), 0, |x, z| if z < 13 { if x % 5 == 4 { GREY_WOOD } else { DRIFTWOOD } } else if (x * 3 + z * 7) % 9 < 2 { GRAVEL } else { SAND });
    for (r, y) in [(12.5f32, 1), (10.8, 2)] {
        for z in 0..az {
            for x in 0..w {
                let q = (x as f32 - mouth as f32).hypot(z as f32 - (c.z - 8.0));
                if q <= r {
                    k.put(x, y, z, if q > r - 1.0 { st(ASHLAR_GREY, shape::CUBE) } else { ASHLAR_GREY });
                    k.put(x, y - 1, z, ASHLAR_GREY);
                }
            }
        }
    }
    // ---- a long house beside it, that was a ship the other way up
    k.family(3);
    k.known(|k| {
        k.house(vec![Wing::new(37, 17, 47, 43, 2, Roof::Vault)], vec![1, 6, 11], Front::House, "split:offices/6,offices/5,library/6", "split:office/4,office/4,dining/6,study/4");
    });
    // ---- the shell
    let (lo, hi) = (v(0.0, 0.0, 10.0), v(37.0, 45.0, d as f32));
    k.carve(lo, hi, |p| c.far(p).0 < 0.4, |_| AIR);
    k.sculpt(lo, hi, |p| c.far(p).0, |p| {
        let (_, t) = c.far(p);
        // (a line for every year of it, and pink where it opens)
        if t < -0.10 { PLASTER_PINK } else { tints[((t * 14.0).rem_euclid(1.0) < 0.16) as usize] }
    });
    k.carve(lo, hi, |p| { let (f, _) = c.far(p); f < -1.05 || p.z < c.z - 7.6 && (p.x - c.x - Conch::OUT).hypot(p.y - Conch::FAT) < Conch::FAT + 0.4 }, |_| AIR);
    let mut thorns: Vec<Lump> = vec![];
    for i in 0..15 {
        let t = 0.05 + i as f32 * 0.125;
        let (o, y, r) = c.at(t);
        let a = (t + 0.25) * std::f32::consts::TAU;
        let (s, q) = (a.sin(), -a.cos());
        let g = r / Conch::FAT;
        let p = |out: f32, up: f32| v(c.x + s * (o + out), y + up, c.z + q * (o + out));
        thorns.push(Lump::limb(p(r * 0.62, r * 0.62), p(r * 0.62 + 5.4 * g, r * 0.62 + 4.6 * g), 1.9 * g, 0.3, tints[0]));
    }
    k.model(&thorns, 0.3);
    k.model(&[Lump::limb(v(c.x, c.top - 2.0, c.z), v(c.x, c.top + 3.6, c.z), 1.1, 0.3, tints[1])], 0.0);
    // ---- the floor of it; and round the wall a way up, wide enough for whoever wants to hear, that is only the shell going on
    for z in 0..d {
        for x in 0..37 {
            for y in 0..=F {
                if k.c.get(x, y, z) == AIR {
                    let q = (x as f32 + 0.5 - c.x).hypot(z as f32 + 0.5 - c.z);
                    k.put(x, y, z, if y < F { ASHLAR_GREY } else if q < 2.4 { TILE_STAR } else if (q as i32) % 3 == 0 { TILE_SLATE } else { HERRING_STONE });
                }
            }
        }
    }
    let up = |t: f32| { let (_, y, r) = c.at(t); y - r * 0.72 };
    let loft = up(1.0).round() as i32;
    for z in az - 14..=az + 14 {
        for x in ax - 14..=ax + 14 {
            let p = v(x as f32 + 0.5, 0.0, z as f32 + 0.5);
            let (q, t) = ((p.x - c.x).hypot(p.z - c.z), c.turn(p));
            let (o, y, r) = c.at(t);
            let h = (up(t) - F as f32).max(0.0) + F as f32;
            let half = (h * 2.0).round() as i32;
            let reach = o + ((r - 1.0).powi(2) - (y - h - 1.0).powi(2)).max(0.0).sqrt() + 0.4;
            if q > reach || q < reach - 3.6 || half <= F * 2 {
                continue;
            }
            // half a block at a time, on props where it is high and on nothing where it is not
            let fy = half.div_euclid(2);
            for k_ in fy + 1..=fy + 4 {
                if k.c.get(x, k_, z) != AIR && !k.free(x, k_, z) && q < reach - 0.6 {
                    k.put(x, k_, z, AIR);
                }
            }
            k.put(x, fy, z, if q < reach - 2.7 { ASHLAR_WHITE } else { GREY_WOOD });
            if half % 2 == 1 {
                k.put(x, fy + 1, z, st(if q < reach - 2.7 { ASHLAR_WHITE } else { GREY_WOOD }, shape::SLAB));
            }
            if fy < F + 4 {
                k.fill((x, F, z), (x, fy, z), if q < reach - 2.7 { ASHLAR_WHITE } else { GREY_WOOD });
            }
            if q < reach - 2.7 && t > 0.06 && t < 0.95 {
                k.put(x, fy + 1 + half % 2, z, st(ROPE_BALE, shape::PANE));
            }
        }
    }
    // ---- where the ring of the floor is widest, they sit: captains on what they brought with them, the shell on a post between
    let mid = v(c.x, F as f32 + 1.0, c.z);
    k.fill((ax, F + 1, az), (ax, F + 1, az), ASHLAR_WHITE);
    k.prop(p::CONCH, mid.x, mid.y + 1.0, mid.z, 0.6);
    let seat = if k.o.tier >= 3 { p::ARMCHAIR } else { p::DRIFTWOOD_CHAIR };
    for i in 0..9 {
        let a = 0.34 + i as f32 / 9.0 * 0.86;
        let (s, q) = (a * std::f32::consts::TAU).sin_cos();
        k.prop(seat, mid.x + s * 4.2, mid.y, mid.z - q * 4.2, (a + 0.5) * 4.0);
        if i % 2 == 0 {
            k.prop([p::SEA_CHEST, p::BARREL, p::CHART_TABLE, p::SEA_CHEST, p::RUM_CASK][i / 2], mid.x + s * 6.2, mid.y, mid.z - q * 6.2, (a + 0.5) * 4.0);
        } else {
            k.prop(p::BENCH, mid.x + s * 6.0, mid.y, mid.z - q * 6.0, (a + 0.5) * 4.0);
        }
    }
    k.bench(ST_DESK, mouth - 5, F + 1, az - 4, E);
    k.bench(ST_GUARD, mouth + 4, F + 1, az - 5, W);
    k.focus(mouth, F + 1, az - 9, N);
    k.place("council", (ax - 7, az - 7, ax + 7, az + 7), F + 1);
    // the light: a pearl, or something that is as round as one
    let pearl = [Lump::egg(v(0.5, -1.6, 0.5), v(1.7, 1.7, 1.7), LAMP), Lump::limb(v(0.5, 0.0, 0.5), v(0.5, 0.6, 0.5), 0.5, 0.4, BRASS)];
    k.mover(v(mid.x, 12.0, mid.z), Motion::Swing { axis: 0, far: 0.05, every: 5.2, late: 0.0 }, cast_model(&pearl, 0.0));
    for t in [0.2f32, 0.4, 0.6, 0.8] {
        let (o, y, r) = c.at(t);
        let a = (t + 0.25) * std::f32::consts::TAU;
        let q = o + r - 1.8;
        let (x, z) = ((c.x + a.sin() * q) as i32, (c.z - a.cos() * q) as i32);
        k.soft(x, y as i32 + 1, z, LANTERN);
        let (x, z) = ((c.x + a.sin() * 3.0) as i32, (c.z - a.cos() * 3.0) as i32);
        k.soft(x, F + 1, z, st(ASHLAR_WHITE, shape::WALL));
        k.soft(x, F + 2, z, LANTERN);
    }
    for x in [mouth - 6, mouth + 6] {
        k.fill((x, F + 1, az - 11), (x, F + 3, az - 11), st(DARK_LOG, shape::POST));
        k.put(x, F + 4, az - 11, LANTERN);
    }
    // ---- at the top of the way, a floor: the charts, and the log of every ship that did not come back
    for z in az - 9..=az + 9 {
        for x in ax - 9..=ax + 9 {
            let p = v(x as f32 + 0.5, 0.0, z as f32 + 0.5);
            let (q, t) = ((p.x - c.x).hypot(p.z - c.z), c.turn(p));
            // (it goes on for a step or two where the way up comes to it)
            if q <= if t < 0.16 { 8.6 } else { 6.4 } && k.c.get(x, loft, z) == AIR && !(t > 0.62 && q > 2.6) {
                k.put(x, loft, z, GREY_WOOD);
            }
        }
    }
    k.brink((ax - 8, az - 8, ax + 8, az + 8), loft, st(DRIFTWOOD, shape::FENCE));
    let (lx, lz) = (ax, az + 1);
    let point = loft + 9;
    // (the pillar it is wound round comes to an end here, and there is a room as large as a barrel)
    k.carve(v(c.x - 5.0, point as f32 + 1.0, c.z - 5.0), v(c.x + 5.0, point as f32 + 5.0, c.z + 5.0), |p| (p.x - c.x).hypot(p.z - c.z) < 3.9 && p.y > point as f32 + 1.0 && p.y < point as f32 + 5.0, |_| AIR);
    for z in az - 3..=az + 3 {
        for x in ax - 3..=ax + 3 {
            if k.c.get(x, point, z) == AIR {
                k.put(x, point, z, GREY_WOOD);
            }
        }
    }
    k.fill((lx, loft + 1, lz), (lx, point, lz), st(DARK_LOG, shape::CUBE));
    k.ladder(lx, lz - 1, loft + 1, point, S);
    for (i, a) in [0.3f32, 0.42, 0.55, 0.68, 0.8].into_iter().enumerate() {
        let (s, q) = (a * std::f32::consts::TAU).sin_cos();
        let (x, z) = ((c.x + s * 4.6) as i32, (c.z - q * 4.6) as i32);
        if k.free(x, loft + 1, z) && k.c.is_solid(x, loft, z) {
            if i == 2 { k.bench(ST_DESK, x, loft + 1, z, N) } else { k.fill((x, loft + 1, z), (x, loft + 3, z), BOOKSHELF) }
        }
    }
    k.prop(p::TELESCOPE, c.x - 1.4, point as f32 + 1.0, c.z - 1.2, 0.0);
    k.prop(p::STOOL, c.x + 1.4, point as f32 + 1.0, c.z - 0.9, 0.0);
    k.put(ax - 2, loft + 5, az - 2, st(LANTERN, 1));
    k.place("library", (ax - 4, az - 4, ax + 4, az + 4), loft + 1);
    k.place("observatory", (ax - 2, az - 2, ax + 2, az + 1), point + 1);
    for a in [0.0f32, 0.125, 0.875] {
        // a hole for the telescope, and one for whoever has to breathe up there
        let (s, q) = (a * std::f32::consts::TAU).sin_cos();
        for r in 1..9 {
            let (x, z) = ((c.x + s * r as f32) as i32, (c.z - q * r as f32) as i32);
            if !k.free(x, point + 2, z) && r > 1 {
                k.put(x, point + 2, z, GLASS);
                break;
            }
        }
    }
    // ---- out at the side to the long house
    let pz = az + 5;
    for x in 28..=37 {
        for z in pz - 2..=pz + 2 {
            let edge = (z - pz).abs() == 2;
            let shell = x < 34;
            for h in 0..=4 {
                let y = 1 + h;
                if edge || h == 4 || h == 0 {
                    if !shell || h == 0 && k.free(x, y, z) { k.put(x, y, z, if h == 0 { GREY_WOOD } else if h == 4 { st(k.s.roof, shape::SLAB) } else { k.s.wall }) }
                } else if !shell || !k.free(x, y, z) {
                    k.put(x, y, z, AIR);
                }
            }
            if shell && !edge {
                k.put(x, F, z, if x > 31 { st(GREY_WOOD, shape::CUBE) } else { k.c.get(x, F, z) });
            }
        }
    }
    k.fill((37, 2, pz), (37, 3, pz), AIR);
    k.door(37, 2, pz, E, DOOR_BLUE);
    for z in [pz - 1, pz + 1] {
        k.fill((37, 2, z), (37, 4, z), k.s.wall);
    }
    k.put(37, 4, pz, k.s.wall);
    for y in 2..=3 {
        k.put(38, y, pz, AIR);
    }
    // ---- a mast for telling the harbour what has been decided, which is done with flags
    let (mx, mz) = (43, 8);
    k.disc(mx as f32, mz as f32, 2.4, 0, ASHLAR_GREY);
    k.disc(mx as f32, mz as f32, 1.4, 1, ASHLAR_GREY);
    k.fill((mx, 1, mz), (mx, 27, mz), DARK_LOG);
    k.fill((mx, 28, mz), (mx, 31, mz), st(DARK_LOG, shape::POST));
    k.put(mx, 32, mz, st(GILT, shape::POST));
    for (y, l) in [(16, 6), (23, 4)] {
        k.fill((mx - l, y, mz), (mx + l, y, mz), st(DARK_LOG, shape::BEAM_X));
    }
    let colours = [HULL_RED, SIDING_YELLOW, SIDING_BLUE, SAILCLOTH, CLAD_BLACK, SIDING_GREEN];
    for (i, (x, y, n)) in [(mx - 5, 16, 4), (mx + 5, 16, 4), (mx - 3, 23, 5), (mx + 3, 23, 5)].into_iter().enumerate() {
        let mut b: Vec<([i16; 3], State)> = vec![];
        for j in 0..n as i16 {
            let m = k.pick(&colours);
            for a in 0..2i16 {
                for h in 0..2i16 {
                    b.push(([a, -1 - j * 3 - h, 0], st(m, shape::PLATE + N as u16)));
                }
            }
            b.push(([0, -3 - j * 3, 0], st(ROPE_BALE, shape::THIN)));
        }
        k.mover(v(x as f32 + 0.5, y as f32, mz as f32 + 0.5), Motion::Swing { axis: if i % 2 == 0 { 0 } else { 2 }, far: 0.09, every: 3.4 + i as f32 * 0.4, late: i as f32 * 0.2 }, b);
    }
    for (x, z, t, a) in [(6.0, 7.0, p::ANCHOR, 0.4f32), (12.0, 5.0, p::BENCH, 0.0), (36.0, 5.0, p::BENCH, 0.0), (8.6, 12.0, p::NET, 0.0), (46.6, 13.0, p::LOBSTER_POT, 0.3), (47.4, 13.6, p::BARREL, 0.0)] {
        k.prop(t, x, 1.0, z, a);
    }
    for x in [mouth - 12, mouth + 12] {
        k.fill((x, 1, 2), (x, 3, 2), st(DARK_LOG, shape::POST));
        k.put(x, 4, 2, LANTERN);
    }
    k.bench(ST_BOARD, mouth - 7, 1, 4, N);
    k.entry(mouth, 0);
    k.storeys = 3;
    for (t, m) in [(0usize, tints[0]), (1, tints[1]), (2, tints[0])] {
        let (o, y, r) = c.at(t as f32 + 0.5);
        k.far([(c.x - o - r) as i32, (y - r) as i32, (c.z - o - r) as i32], [(c.x + o + r) as i32, (y + r) as i32, (c.z + o + r) as i32], 0.35, m, m, false);
    }
    k.far([mouth - 8, 0, 20], [mouth + 9, 17, 31], 0.2, tints[1], PLASTER_PINK, false);
}
