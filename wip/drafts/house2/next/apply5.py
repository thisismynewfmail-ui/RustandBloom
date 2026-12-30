# fifth piece: a world that was saved with the works as they were drawn before has them as they are drawn now
import sys
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:90])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
R='rust/crates/bloom_core/src/'
edit(R+'civ/own/mill/numbers.rs', [("/// A bay: its number,","/// How often the two houses have been drawn otherwise than before. A world that was saved with an older number has them drawn anew on its ground when it is opened (`life/mill/once.rs`): whoever moves a wall, a\n/// stair or a machine adds one.\npub const DRAWN: u16 = 2;\n\n/// A bay: its number,")])
edit(R+'save.rs', [("    #[serde(default)]\n    mills: bool,\n","    #[serde(default)]\n    mills: bool,\n    /// and as which of its drawings does it stand there (`civ::own::mill::numbers::DRAWN`)?\n    #[serde(default)]\n    mills_drawn: u16,\n"),
 ("            mills: true,\n","            mills: true,\n            mills_drawn: crate::civ::own::mill::numbers::DRAWN,\n"),
 ("        // (where there was a yard there is a works)\n        let yards = (!b.mills).then(||","        // (where there was a yard there is a works; and where there was a works that was drawn otherwise there is one as it is drawn today)\n        let yards = (!b.mills || b.mills_drawn != crate::civ::own::mill::numbers::DRAWN).then(||"),
 ("            st.the_yards_are_works(left);\n            // (the atlas is written anew, with what there is in those houses now)\n            self.drawn = Some(u32::MAX);\n        }\n","            st.the_yards_are_works(left);\n            // (the atlas is written anew, with what there is in those houses now)\n            self.drawn = Some(u32::MAX);\n        } else if yards.is_some() {\n            st.the_works_are_drawn_anew(left);\n            self.drawn = Some(u32::MAX);\n        }\n")])
s=open(C+R+'life/mill/once.rs').read()
a=s.index("            // ---- work that had been begun on a bench that is gone is taken up on another\n")
b=s.index("        if moved != (0, 0, 0) {")
half=s[a:b]
assert half.endswith("        }\n") and "moved.2 += 1; }\n" in half
s=s[:a]+"            moved.2 += self.whatever_lay_there(l, &p, &left, &mut n, false);\n        }\n"+s[b:]
# (the half of it that is the same for both)
body='''    /// What lay about in a house whose ground is new, what was in the boxes there, and the carts in its gateway. `n`: so many places before the door are taken already; `room`: whatever has room where it is stays there.
    /// Says how many things have come to lie somewhere else.
    fn whatever_lay_there(&mut self, l: Place, p: &Placed, left: &[Prop], n: &mut usize, room: bool) -> usize {
        let entry = self.soc.land.towns[l.0 as usize].lots[l.1 as usize].entry;
        let mut next = || { *n += 1; pavement(p, entry, *n - 1) + Vec3::Y * 0.1 };
        let mut moved = 0;
        // ---- work that had been begun on a bench that is gone is taken up on another
        for j in self.soc.works.jobs.iter_mut().filter(|j| j.lot == l) { (j.stand, j.hands) = (0, 0); }
        // ---- what lay about, and what was in the boxes. (There are other boxes)
        for t in self.things.iter_mut().filter(|t| inside(p, t.pos.x, t.pos.z) && !(room && has_room(p, t.pos, 1))) { (t.pos, t.vel, t.rest) = (next(), Vec3::ZERO, false); moved += 1; }
        let mut boxes: Vec<(i32, i32, i32)> = p.props().iter().filter(|q| matches!(DEFS[q.kind as usize].what, Use::Store(_)) && berths::sockets(q.kind) == 0 && berths::pegs(q.kind) == 0).map(|q| (q.pos[0].floor() as i32, q.pos[1].floor() as i32, q.pos[2].floor() as i32)).collect();
        let old: Vec<(i32, i32, i32)> = self.chests.keys().filter(|c| inside(p, c.0 as f32 + 0.5, c.2 as f32 + 0.5) && !boxes.contains(c)).copied().collect();
        boxes.retain(|c| !self.chests.contains_key(c));
        let mut loose: Vec<Stack> = vec![];
        for c in old {
            let Some(b) = self.chests.remove(&c) else { continue };
            match boxes.pop() { Some(to) => { self.chests.insert(to, b); } None => loose.extend(b.slots.into_iter().flatten()) }
            moved += 1;
        }
        loose.extend(left.iter().filter(|q| inside(p, q.pos[0], q.pos[2])).map(|q| Stack::new(goods(q.kind), 1)));
        for stack in loose {
            let pos = next();
            self.next_thing += 1;
            self.things.push(Thing { id: self.next_thing, stack, pos, vel: Vec3::ZERO, age: 0.0, rest: false, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 0.0 });
            moved += 1;
        }
        // ---- a cart in the gateway is on the street
        for v in self.soc.fleet.all.values_mut().filter(|v| inside(p, v.pos.x, v.pos.z)) { let q = p.stand.uncell(entry[0], entry[2]); let (x, z) = p.stand.point(q.0 as f32 + 0.5, -4.5); (v.pos.x, v.pos.z) = (x, z); }
        moved
    }
'''
anew='''    /// The ground under every works has been drawn anew, for the house is not what it was when this world was put away. Whoever has room where they are stays there; whoever stands where there is a wall now stands before
    /// the door, and whatever lay there lies there too. A head stays in its rack if that is there still, and is in the nearest one of the same sort if it is not.
    pub fn the_works_are_drawn_anew(&mut self, left: Vec<Prop>) {
        let land = self.soc.land.clone();
        let mut moved = (0, 0, 0);
        for (l, p) in works(&land) {
            let entry = land.towns[l.0 as usize].lots[l.1 as usize].entry;
            let mut n = 0;
            let mut next = |n: &mut usize| { *n += 1; pavement(&p, entry, *n - 1) };
            for v in land.worked.write().values_mut() { v.retain(|c| !inside(&p, c.0[0] as f32 + 0.5, c.0[2] as f32 + 0.5)); }
            let there: Vec<Id> = self.soc.people.iter().skip(1).filter(|q| q.alive() && inside(&p, q.at[0], q.at[2])).map(|q| q.id).collect();
            // ---- first those in racks that are there still, and then the rest of them
            let mut places = berths::in_house(&p, l.1);
            let mut homeless = vec![];
            for id in &there {
                let q = self.soc.p(*id);
                let Some(Berth::Set(prop, place)) = q.droid.as_ref().map(|d| d.berth) else { continue };
                let kind = q.perch.as_ref().and_then(|k| k.kind);
                match places.iter().position(|k| (k.prop, k.place) == (prop, place) && kind.is_none_or(|v| v == k.kind)) {
                    Some(i) => { let k = places.swap_remove(i); if (Vec3::from(k.at) - Vec3::from(q.at)).length() > 0.05 { self.put_android(*id, Berth::Set(prop, place), Vec3::from(k.at)); } }
                    None => homeless.push((*id, kind, Vec3::from(q.at))),
                }
            }
            for (id, kind, at) in homeless {
                let far = |k: &berths::Place| (Vec3::from(k.at) - at).length_squared();
                let near = |sort: u16| (0..places.len()).filter(|i| places[*i].kind == sort).min_by(|a, b| far(&places[*a]).total_cmp(&far(&places[*b])));
                match kind.and_then(near).or_else(|| near(p::HEAD_SHELF)) {
                    Some(i) => { let k = places.swap_remove(i); self.put_android(id, Berth::Set(k.prop, k.place), Vec3::from(k.at)); self.soc.p_mut(id).perch_mut().kind = Some(k.kind); moved.0 += 1; }
                    None => { let at = next(&mut n); self.put_android(id, Berth::Free, at); moved.1 += 1; }
                }
            }
            // ---- and whoever stands about
            for id in there {
                let q = self.soc.p(id);
                if q.droid.as_ref().is_some_and(|d| !matches!(d.berth, Berth::Free)) { continue; }
                let room = has_room(&p, Vec3::from(q.at), if q.prone() { 1 } else { 2 });
                if !room {
                    let at = next(&mut n);
                    if id == PLAYER { self.you.pos = at; }
                    self.soc.p_mut(id).at = at.into();
                    moved.1 += 1;
                }
                if id != PLAYER && self.soc.errands[id as usize].as_ref().is_some_and(|e| e.lot == Some(l)) { self.soc.drop_errand(id); self.soc.next(id); }
            }
            moved.2 += self.whatever_lay_there(l, &p, &left, &mut n, true);
        }
        if moved != (0, 0, 0) { eprintln!("the works are drawn anew: {} heads in other racks, {} people before the doors, {} things", moved.0, moved.1, moved.2); }
    }
'''
s=s.replace("impl Stage {\n","/// Is there room for something so many blocks high where it is, in the house as it is drawn now, and something under it?\nfn has_room(p: &Placed, at: Vec3, high: i32) -> bool {\n    let (x, z) = p.stand.uncell(at.x.floor() as i32, at.z.floor() as i32);\n    let y = (at.y + 0.05).floor() as i32 - p.stand.y;\n    let there = |y: i32| Some(p.plan.c.get(x, y, z)).filter(|s| *s != KEEP);\n    (0..high).all(|i| there(y + i).is_none_or(passable)) && (y <= 1 || (y - 2..=y).any(|y| there(y).is_some_and(|s| stand_height(s).is_some())))\n}\n\nimpl Stage {\n"+anew+body,1)
s=s.replace("use crate::world::block::AIR;\n","use crate::world::block::{passable, stand_height, AIR};\n")
s=s.replace("//! (`Stage::the_yards_are_works`). It happens once (`Books::mills` in `save.rs`).\n","//! (`Stage::the_yards_are_works`). It happens once (`Books::mills` in `save.rs`).\n//!\n//! And as long as the houses are still being drawn, a world that was saved with an older drawing gets the newest one in the same way, only more gently ([`Stage::the_works_are_drawn_anew`]).\n")
open(C+R+'life/mill/once.rs','w').write(s)
print('applied 5')
