#!/usr/bin/env python3
"""my lines in other people's files of bloom_godot and in the scripts: wire_bridge.py <root of the project>. Does nothing twice."""
import sys, os
R = sys.argv[1]
H = os.path.dirname(os.path.abspath(__file__))
bad = []
class File:
    def __init__(self, p): self.p = os.path.join(R, p); self.s = open(self.p).read(); self.was = self.s
    def sub(self, a, b, mark=None):
        if (mark or b) in self.s: return
        if a not in self.s: bad.append((self.p, a[:100])); return
        self.s = self.s.replace(a, b, 1)
    def done(self):
        if self.s != self.was: open(self.p, 'w').write(self.s); print('wired', self.p)
G = 'rust/crates/bloom_godot/src/'
f = File(G + 'lib.rs')
f.sub('mod powers;\n', 'mod powers;\nmod pressed;\n')
f.done()
f = File(G + 'rig.rs')
f.sub('use crate::conv;\n', 'use crate::conv;\nuse crate::pressed::{Due, Pressing};\n')
f.sub('use bloom_core::body::{shape::Condition, wardrobe};\n', 'use bloom_core::body::{shape::Condition, wardrobe};\nuse bloom_core::droid::pressed::How as Pressure;\n')
f.sub('use bloom_core::rng::Rng;\n', 'use bloom_core::rng::Rng;\nuse bloom_mill::body::Crush;\n')
f.sub('''    /// the bones that move anything on them: nobody need be told where the others are
    bones: Vec<u8>,
''', '''    /// the bones that move anything on them: nobody need be told where the others are
    bones: Vec<u8>,
    /// they are in a press, or on the way there (`pressed.rs`)
    pressing: Option<Box<Pressing>>,
''')
f.sub('''    pub fn wear(&mut self, p: PersonMesh, look: PersonLook) {
''', '''    pub fn wear(&mut self, p: PersonMesh, look: PersonLook) {
        self.pressing = None;
''')
f.sub('''            None => Frames::solve(&p.rest, &self.pose),
        };
''', '''            None => Frames::solve(&p.rest, &self.pose),
        };
        let fr = self.pressing.as_ref().and_then(|q| q.frames(&fr)).unwrap_or(fr);
''')
f.sub('''        let cast = Cast::of(&founder(class, &mut r));
        self.make = Some(''', '''        let cast = Cast::of(&founder(class, &mut r));
        // (and whatever has been done to all of it at once)
        crate::pressed::undergone(&mut d, &o);
        self.make = Some(''')
tail = open(H + '/rig_tail.rs').read()
if 'pub fn press_soon' not in f.s:
    f.s = f.s.rstrip() + '\n' + tail
f.done()
# ---- whoever is held by a machine that presses
f = File(G + 'milled.rs')
f.sub('use crate::conv;\n', 'use crate::conv;\nuse crate::pressed::Due;\n')
f.sub('''    /// something has just been done to them that hurts: how much, 0..1
    pub hurts: f32,
}
''', '''    /// something has just been done to them that hurts: how much, 0..1
    pub hurts: f32,
    /// it is a press of some kind: what they will be when it has done with them. Said as soon as it has hold of them, because that takes a while to work out (`pressed.rs`)
    pub due: Option<Due>,
}
''')
f.sub('''        if std::mem::take(&mut self.held) {
            self.limbs.clear();
''', '''        if std::mem::take(&mut self.held) {
            rig.press_off();
            self.limbs.clear();
''')
f.sub('''        self.held = true;
''', '''        self.held = true;
        if let Some(due) = m.due { rig.press_soon(due); }
''')
f.sub('''        let Some(a) = &mut rig.anim else { return left };
        let hold = match''', '''        // (whoever is a block by now is where the chamber is that has made it, or where the machine has the middle of it)
        let block = rig.figure().and_then(|f| f.pressed.as_ref()).map(|q| m.room * m.held.crush.as_ref().map_or(m.held.seat, |c| c.room) * Affine3A::from_translation(Vec3::NEG_Y * q.size[1] * 0.5));
        let Some(a) = &mut rig.anim else { return left };
        let hold = if let Some(seat) = block { Hold { seat, neck: true, fight: m.held.fight, sees: m.held.sees.map(|s| m.room.transform_point3(s)), ..Default::default() } } else { match''', mark='let block = rig.figure()')
f.sub('''            _ => Hold::of(&m.held, &m.room, a, &k),
        };
        a.held_by(Some(hold));
''', '''            _ => Hold::of(&m.held, &m.room, a, &k),
        } };
        a.held_by(Some(hold));
''')
f.sub('''            rig.draw_apart(s, at);
        }
    }
''', '''            rig.draw_apart(s, at);
        }
        // ---- and what walls, rolls or a fire make of them just now
        if let Some(n) = node {
            rig.press(m.held.crush.as_ref(), m.held.fold, &(n.inverse() * m.room));
        }
    }
''')
f.done()
f = File(G + 'mill_show.rs')
f.sub('use crate::parts::{self, Bit};\n', 'use crate::parts::{self, Bit};\nuse crate::pressed::Due;\n')
f.sub('''    mood: Mood,
    talk: f32,
}
/// How whoever''', '''    mood: Mood,
    talk: f32,
    /// what a press will have made of them
    due: Option<Due>,
}
/// How whoever''')
f.sub('Some(Who { rig, make, pieces: Pieces::default(), mood, talk: w.n("talk", 0.0) })', 'Some(Who { rig, make, pieces: Pieces::default(), mood, talk: w.n("talk", 0.0), due: None })')
f.sub('''        self.score.as_ref().map_or(6.0, |s| s.long)
    }
    /// Light as a hall has it''', '''        // ---- and if it presses anybody, that is worked out now
        if let Some(s) = &self.score {
            for (i, w) in self.who.iter_mut().enumerate() {
                let mut r = w.rig.bind_mut();
                w.due = r.figure().and_then(|f| Due::of(s, i as u8, f, bloom_core::droid::pressed::seed_of(self.job.seed, i as u32), Some(n("lot", 417.0) as u32).filter(|l| *l > 0)));
                if let Some(d) = w.due { r.press_soon(d); r.press_ready(true); }
            }
        }
        self.score.as_ref().map_or(6.0, |s| s.long)
    }
    /// Light as a hall has it''', mark='and if it presses anybody, that is worked out now')
f.sub('hurts: if i == 0 { hurts } else { 0.0 } }).collect();', 'hurts: if i == 0 { hurts } else { 0.0 }, due: self.who.get(i).and_then(|w| w.due) }).collect();')
f.done()
f = File(G + 'parts.rs')
f.sub('''    Some(if seat == Seat::Torso && word(o, "bare").is_empty() { Lump { limb: l, on: d.limbs } } else { Lump::from(l) })
''', '''    // (`pressed=cube`, `plate`, `strips`)
    let l = if seat == Seat::Torso && word(o, "bare").is_empty() { Lump { limb: l, on: d.limbs, pressed: None } } else { Lump::from(l) };
    Some(Lump { pressed: bloom_core::droid::pressed::How::by_name(&word(o, "pressed")), ..l })
''')
f.done()
f = File(G + 'parts.rs')
f.sub('''        if let Some(l) = d.limb_mut(s) {
            fared(l, o);
        }
    }
}

#[godot_api(secondary)]''', '''        if let Some(l) = d.limb_mut(s) {
            fared(l, o);
        }
    }
    // (and what has been done to all of it at once)
    crate::pressed::undergone(d, o);
}

#[godot_api(secondary)]''', mark='    crate::pressed::undergone(d, o);')
f.done()
f = File(G + 'droids.rs')
f.sub('''    let l = Lump::from(d.head);
    let mut q = part_dict(l);
''', '''    let l = d.ticket();
    let mut q = part_dict(l);
''')
f.sub('''                if tx.send((ask, drawn(&last[k].1, l.limb.seat, l.on.iter().any(|o| o.is_some()), ask.1, ask.2))).is_err() {
''', '''                // (what has been pressed is as broad as it is long, whatever it was)
                let (seat, whole) = if l.pressed.is_some() { (Seat::Torso, false) } else { (l.limb.seat, l.on.iter().any(|o| o.is_some())) };
                if tx.send((ask, drawn(&last[k].1, seat, whole, ask.1, ask.2))).is_err() {
''')
f.sub('''    d.set("body", q.describe().as_str());
''', '''    d.set("body", q.describe().as_str());
    d.set("pressed", q.block().map_or("", |b| b.how.word()));
''')
f.done()
f = File(G + 'droids.rs')
f.sub('''    out.set("may", st.may_touch(PLAYER, id).err().unwrap_or_default().as_str());
''', '''    out.set("pressed", d.block().map_or("", |b| b.how.word()));
    out.set("may", st.may_touch(PLAYER, id).err().unwrap_or_default().as_str());
''')
f.done()
f = File('godot/scripts/ui/droid.gd')
f.sub('''		word = "missing"
	else:''', '''		word = "missing" if who.get("pressed", "") == "" else "in the %s" % who["pressed"]
	else:''')
f.sub('''else "There is no body to fit one to.")
	hot(k, b, _part.bind(at), tip)''', '''else "There is no body to fit one to.")
		if who.get("pressed", "") != "": tip = "Whatever there was of it is in the %s now. An android factory can cut that open." % who["pressed"]
	hot(k, b, _part.bind(at), tip)''')
f.done()
f = File(G + 'cast.rs')
f.sub('''    pub fn len(&self) -> usize {
        self.dolls.len()
    }
''', '''    /// Whoever has been pressed lies there as hard as a crate: as boxes, for whoever walks there. (Not whoever is being carried, or is in the teeth of something.)
    pub fn blocks(&self, at: Vec3) -> Vec<[f32; 6]> {
        self.dolls.iter().filter(|(id, d)| (d.pos - at).length_squared() < 9.0 && !self.borne.contains_key(*id) && !self.milled.contains_key(*id) && self.palmed.is_none_or(|p| p.0 != **id)).filter_map(|(_, d)| {
            let size = d.rig.bind().figure()?.pressed.as_ref()?.size();
            let (_, turn, at) = d.now.lie?.to_scale_rotation_translation();
            Some(bloom_core::droid::pressed::box_of(size, turn, at + turn * Vec3::Y * size.y * 0.5))
        }).collect()
    }
    pub fn len(&self) -> usize {
        self.dolls.len()
    }
''', mark='pub fn blocks(&self, at: Vec3)')
f.done()
f = File(G + 'cast.rs')
f.sub('''            let Some(d) = self.dolls.get_mut(id) else { continue };
            // (a trunk with nobody on it''', '''            let broad = if carries { self.breadth(*id, &burden) } else { 0.0 };
            let Some(d) = self.dolls.get_mut(id) else { continue };
            // (a trunk with nobody on it''')
f.sub('''                if mill.is_none() { a.mask = set.map(|s| s.1); }
''', '''                if mill.is_none() { a.mask = set.map(|s| s.1); }
                a.broad = broad;
''')
f.sub('''    /// Where somebody's head goes that is between somebody else's hands: the way it lies there, in the world (`Animator::cradle`).
''', '''    /// How far from the middle the hands are that somebody has round a block, texels; nought, if it is anything else.
    fn breadth(&self, by: Id, burden: &[Option<Lump>; 2]) -> f32 {
        let who = self.borne.iter().find(|(_, b)| **b == by).and_then(|(id, _)| Some(self.dolls.get(id)?.rig.bind().figure()?.pressed.as_ref()?.size[0]));
        let what = || burden.iter().flatten().find(|l| l.pressed.is_some()).map(|l| { let (lo, hi) = l.bulk(); hi.x - lo.x });
        who.or_else(what).map_or(0.0, |w| w * 16.0 + 0.5)
    }
    /// Where somebody's head goes that is between somebody else's hands: the way it lies there, in the world (`Animator::cradle`).
''')
f.done()
f = File(G + 'palms.rs')
f.sub('''            Some(if q.has_trunk() { (2.0 * q.shape.torso(3.0).hw + 1.0, true) } else { (q.shape.head_w, false) })
''', '''            Some(if q.has_trunk() { (2.0 * q.shape.torso(3.0).hw + 1.0, true, None) } else { (q.shape.head_w, false, q.shape.block.map(|eyes| (q.shape.h, eyes))) })
''')
f.sub('''            (Some((wide, trunk)), _) => {
                // (while one talks to it there is a window across the lower part of the picture: over that)
                let mid = Vec3::new(0.0, h - (if trunk { 11.0 - 7.0 * u } else { 3.6 - 5.6 * u }) * k, -21.0 * k);
''', '''            (Some((wide, trunk, block)), _) => {
                // (while one talks to it there is a window across the lower part of the picture: over that)
                let low = match block {
                    // (a block is held so that one sees over it; and while one talks to whoever is in there, so that their eyes are before one's own)
                    Some((tall, eyes)) => { let (at, up) = (2.4 + tall * 0.5 * SMALL, (eyes - tall * 0.5) * SMALL); (at + (up - at) * u) / k }
                    None if trunk => 11.0 - 7.0 * u,
                    None => 3.6 - 5.6 * u,
                };
                let mid = Vec3::new(0.0, h - low * k, -21.0 * k);
''')
f.sub('''        let sits = full.bind().anim.as_ref().map(|a| (metres(a.cradle(tall)), a.frames.pos(B::Pelvis) / 32.0, a.shape.s));
''', '''        // (and in those that everybody else sees it is as broad as it is)
        let broad = rig.bind().anim.as_ref().filter(|a| a.shape.block.is_some()).map_or(0.0, |a| a.shape.head_w * 0.5 + 0.5);
        if let Some(a) = &mut full.bind_mut().anim { a.broad = broad; }
        let sits = full.bind().anim.as_ref().map(|a| (metres(a.cradle(tall)), a.frames.pos(B::Pelvis) / 32.0, a.shape.s));
''')
f.sub('''        for (i, (on, inset, layer)) in [(&mut *arms, Vector2::new(ARM_LENS, 0.92), 1), (&mut *full, Vector2::new(1.0, 0.0), 2)].into_iter().enumerate() {
''', '''        // (a thing that has been pressed is taken by its sides, whatever it was)
        let broad = self.part.as_ref().filter(|l| l.pressed.is_some()).map_or(0.0, |l| { let (lo, hi) = l.bulk(); (hi.x - lo.x) * 16.0 + 0.5 });
        if let Some(a) = &mut full.bind_mut().anim { a.broad = broad; }
        for (i, (on, inset, layer)) in [(&mut *arms, Vector2::new(ARM_LENS, 0.92), 1), (&mut *full, Vector2::new(1.0, 0.0), 2)].into_iter().enumerate() {
''')
f.done()
f = File(G + 'play.rs')
f.sub('''        let mut gears = vec![];
''', '''        let mut gears = vec![];
        let blocks = self.cast.as_ref().map_or_else(Vec::new, |c| c.blocks(q.pos));
''')
f.sub('''                q.sol.b.extend(gears.iter().map(|g| g.1));
''', '''                q.sol.b.extend(gears.iter().map(|g| g.1).chain(blocks.iter().copied()));
''')
f.done()
# ---- whoever has been pressed is heard as through a wall
f = File(G + 'play.rs')
f.sub('''        let mut heard: FxHashMap<Id, (String, f32, f32, Vec3)> = FxHashMap::default();
''', '''        let mut heard: FxHashMap<Id, (String, f32, f32, Vec3, bool)> = FxHashMap::default();
''')
f.sub('''p.stranger(&st.soc.clock).to_string() }, pitch, p.broken_up(), at)
''', '''p.stranger(&st.soc.clock).to_string() }, pitch, p.broken_up(), at, p.droid.as_ref().is_some_and(|d| d.pressed.is_some()))
''')
f.sub('''let (name, pitch, broken, bag) = heard.get(&who).cloned().unwrap_or((String::new(), 1.0, 0.0, Vec3::ZERO));
''', '''let (name, pitch, broken, bag, dull) = heard.get(&who).cloned().unwrap_or((String::new(), 1.0, 0.0, Vec3::ZERO, false));
''')
f.sub('''"broken" => broken, "who" => who as i64,''', '''"broken" => broken, "dull" => dull, "who" => who as i64,''')
f.done()
f = File('godot/scripts/sounds.gd')
f.sub('''"broken": float(e.get("broken", 0.0))})
''', '''"broken": float(e.get("broken", 0.0)), "dull": bool(e.get("dull", false))})
''')
f.sub('''			a.bus = "Voices"
			# (whatever''', '''			# (whoever has been pressed into a cube speaks out of the middle of it)
			a.bus = "Walls" if s["dull"] else "Voices"
			# (whatever''')
f.done()
f = File('godot/scripts/studio.gd')
f.sub('''		"mill": Mill.fill(self, args)
''', '''		"mill": Mill.fill(self, args)
		"pressed": await preload("res://scripts/studio_pressed.gd").fill(self, args)
''')
f.done()
import shutil
for a, b in [('pressed.rs', G + 'pressed.rs'), ('studio_pressed.gd', 'godot/scripts/studio_pressed.gd')]:
    b = os.path.join(R, b)
    if not os.path.exists(b) or open(b).read() != open(H + '/' + a).read(): shutil.copyfile(H + '/' + a, b); print('put', b)
for b in bad: print('NOT FOUND', *b)
sys.exit(len(bad) > 0)
