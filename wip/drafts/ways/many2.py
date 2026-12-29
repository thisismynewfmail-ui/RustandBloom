p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/works_many.rs'; s=open(p).read()
s=s.replace('''//! A wall of eighty heads, two rings of them over the galleries, a room full of arms on pegs, a stack of blocks with somebody in each of them. Whoever is near is somebody, with a doll and
//! a face of their own that looks about.''','''//! A wall of eighty heads, two rings of them over the galleries, a room full of arms on pegs, a stack of blocks with somebody in each of them; and everybody who hangs in a frame on the
//! other side of the shaft, two floors up, three floors down. Whoever is near is somebody, with a doll and a face of their own that looks about.''',1)
s=s.replace('''pub const FAR: f32 = 13.0;
pub const NEAR: f32 = 11.0;
''','''pub const FAR: f32 = 13.0;
pub const NEAR: f32 = 11.0;
/// The same for whoever hangs in a frame: one sees longer whether somebody pulls at a cuff.
pub const HUNG_FAR: f32 = 17.0;
pub const HUNG_NEAR: f32 = 14.5;
''',1)
s=s.replace('''    Soul(Box<(PersonMesh, Frames, FaceState, Affine3A)>),
}
/// Where in a house they are, who are put together: a number for that, and how far it goes, in the house's own room.
#[derive(Clone, Copy, Debug)]
pub struct Place { pub no: u32, pub lo: Vec3, pub hi: Vec3 }

struct Job { kind: Kind, v: Vec<(u64, Look)> }
struct Made { kind: Kind, cooked: Cooked, roots: Vec<Affine3A> }
''','''    Soul(Box<Drawn>),
    /// the same with the frame they hang in, or that frame with nobody in it: how it is made, where its parts are, and from the place by which the rail has it to there
    Hung(Option<Box<Drawn>>, Arc<Rig>, Vec<Affine3A>, Affine3A),
}
pub type Drawn = (PersonMesh, Frames, FaceState, Affine3A);
/// Where in a house they are, who are put together: a number for that, and how far it goes, in the house's own room; and so far over the place by which something has them one looks for them.
#[derive(Clone, Copy, Debug)]
pub struct Place { pub no: u32, pub lo: Vec3, pub hi: Vec3, pub mid: f32 }

struct Job { kind: Kind, v: Vec<(u64, Look)> }
struct Made { kind: Kind, cooked: Cooked, roots: Vec<Affine3A>, reach: f32 }
''',1)
s=s.replace('''    /// seconds since any of them was seen, and who is looked for next
    unseen: f32,
    next: usize,
}
struct Waits''','''    /// seconds since any of them was seen, and who is looked for next
    unseen: f32,
    next: usize,
    /// so far each of them goes, from the place by which something has them
    reach: f32,
}
struct Waits''',1)
a=s.index("/// What one of them looks like in the round: its corners, its two paintings, and from where something has it to there."); b=s.index("fn nowhere() -> Affine3A {")
s=s[:a]+'''/// A piece of what there is to be seen of one of them: its corners, and what they are painted with. `own`: it is the millwright's, and marked and wound as his things are; `whole`: there are
/// no holes in it; `polish`: of each corner, or of none.
struct Skin { s: Surf, sheet: Arc<Canvas>, own: bool, whole: bool, polish: Vec<f32> }
impl Skin {
    fn of(s: Surf, c: Canvas) -> Skin { Skin { s, sheet: Arc::new(c), own: false, whole: false, polish: vec![] } }
}
/// What one of them looks like in the round, and from where something has it to there.
struct Seen { parts: Vec<Skin>, root: Affine3A }
fn seen(l: Look, frame: &mut Option<(Arc<Rig>, Arc<Canvas>)>) -> Seen {
    match l {
        Look::Part(l) => {
            let mut q = form::loose(&l);
            let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
            Seen { parts: vec![Skin::of(q.body, sheet), Skin::of(q.face, q.mien)], root: q.root.inverse() }
        }
        Look::Block(v, how, seed, lot) => {
            let mut q = pressed::of_parts(&v, how, 0.0, seed, (lot > 0).then_some(lot));
            let sheet = parts::cropped(&q.atlas, &mut q.body).unwrap_or(q.atlas);
            Seen { parts: vec![Skin::of(q.body, sheet), Skin::of(q.face, q.mien)], root: Affine3A::IDENTITY }
        }
        Look::Soul(q) => { let root = q.3; Seen { parts: baked(*q, &Affine3A::IDENTITY, false).into(), root } }
        Look::Hung(who, rig, bones, root) => {
            if frame.as_ref().is_none_or(|f| !Arc::ptr_eq(&f.0, &rig)) { *frame = Some((rig.clone(), Arc::new(Canvas { w: rig.w, h: rig.h, px: rig.px.clone() }))); }
            let sheet = &frame.as_ref().expect("just now").1;
            let at: Vec<Affine3A> = bones.iter().map(|b| root * *b).collect();
            let mut parts = vec![iron(&rig, &rig.idx, &at, sheet, true), iron(&rig, &rig.open, &at, sheet, false)];
            if let Some(q) = who { let own = q.3; parts.extend(baked(*q, &own, true)); }
            Seen { parts, root: Affine3A::IDENTITY }
        }
    }
}
/// Somebody as they hold themselves just now, once and for all. `half`: painted half as finely, for whoever is larger than a head and farther off.
fn baked((p, fr, mien, _): Drawn, to: &Affine3A, half: bool) -> [Skin; 2] {
    let skin: Vec<Affine3A> = (0..NB).map(|i| { let m = fr.skin(&p.rest, i); *to * Affine3A { translation: m.translation / PX, ..m } }).collect();
    let bakes = |mut s: Surf| {
        for i in 0..s.pos.len() {
            let (at, n) = (Vec3::from(s.pos[i]), Vec3::from(s.nrm[i]));
            let (mut a, mut b) = (Vec3::ZERO, Vec3::ZERO);
            for k in (0..4).filter(|k| s.wgt[i][*k] > 0.0) {
                let m = &skin[s.bone[i][k] as usize];
                a += m.transform_point3(at) * s.wgt[i][k];
                b += m.transform_vector3(n) * s.wgt[i][k];
            }
            (s.pos[i], s.nrm[i]) = (a.into(), b.normalize_or(Vec3::Y).into());
        }
        s
    };
    let face = if p.face.idx.is_empty() { Canvas::new(1, 1) } else { face::paint(&p.look, &mien) };
    [Skin::of(bakes(p.body), if half { halved(&p.atlas) } else { p.atlas }), Skin::of(bakes(p.face), face)]
}
/// The same picture on a quarter of the paper. What was a hole in most of it is one.
fn halved(c: &Canvas) -> Canvas {
    let mut out = Canvas::new((c.w + 1) / 2, (c.h + 1) / 2);
    for y in 0..out.h { for x in 0..out.w {
        let (mut sum, mut n, mut mark) = ([0u32; 3], 0u32, 0u8);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let q = c.get(x * 2 + dx, y * 2 + dy);
            if q[3] >= 128 { (0..3).for_each(|k| sum[k] += q[k] as u32); n += 1; mark = q[3]; }
        }
        if n > 1 { out.put(x, y, [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, mark]); }
    } }
    out
}
/// Some of the sides of something that the millwright has made, with its parts where they are; and only the corners that these have.
fn iron(rig: &Rig, idx: &[u32], at: &[Affine3A], sheet: &Arc<Canvas>, whole: bool) -> Skin {
    let mut had: FxHashMap<u32, u32> = FxHashMap::default();
    let (mut s, mut polish) = (Surf::default(), vec![]);
    for i in idx {
        let k = *had.entry(*i).or_insert_with(|| {
            let v = &rig.verts[*i as usize];
            let m = at.get(v.bone as usize).copied().unwrap_or(Affine3A::IDENTITY);
            s.pos.push(m.transform_point3(v.p).into());
            s.nrm.push(m.transform_vector3(v.n).normalize_or(Vec3::Y).into());
            s.uv.push(v.uv.into());
            polish.push(v.polish);
            s.pos.len() as u32 - 1
        });
        s.idx.push(k);
    }
    Skin { s, sheet: sheet.clone(), own: true, whole, polish }
}
/// One model of them all: one part to each, in the order they come, and all their paintings on one sheet, each of them once.
fn together(v: &[Seen]) -> Rig {
    let all: Vec<(usize, &Skin)> = v.iter().enumerate().flat_map(|(i, s)| s.parts.iter().filter(|q| !q.s.idx.is_empty()).map(move |q| (i, q))).collect();
    let mut sheets: Vec<(&Arc<Canvas>, bool)> = vec![];
    let of: Vec<usize> = all.iter().map(|(_, q)| sheets.iter().position(|s| Arc::ptr_eq(s.0, &q.sheet)).unwrap_or_else(|| { sheets.push((&q.sheet, q.own)); sheets.len() - 1 })).collect();
    // ---- the paintings side by side, the highest first, on lines that are lines in the smaller copies as well
    let up = |n: i32| (n + 3) / 4 * 4;
    let whole = |n: i32| (n.max(1) + 63) / 64 * 64;
    let mut order: Vec<usize> = (0..sheets.len()).collect();
    order.sort_by_key(|i| -sheets[*i].0.h);
    let area: i32 = sheets.iter().map(|c| up(c.0.w + 2) * up(c.0.h + 2)).sum();
    let widest = sheets.iter().map(|c| up(c.0.w + 2)).max().unwrap_or(4);
    let w = whole(((area as f32 * 1.12).sqrt().ceil() as i32).max(widest));
    let (mut x, mut y, mut row) = (0, 0, 0);
    let mut place = vec![(0, 0); sheets.len()];
    for i in &order {
        let (a, b) = (up(sheets[*i].0.w + 2), up(sheets[*i].0.h + 2));
        if x + a > w { (x, y, row) = (0, y + row, 0); }
        place[*i] = (x, y);
        (x, row) = (x + a, row.max(b));
    }
    let h = whole(y + row);
    let mut px = vec![[0u8; 4]; (w * h) as usize];
    for ((c, own), (x0, y0)) in sheets.iter().zip(&place) {
        for v in 0..c.h { for u in 0..c.w {
            let [r, g, b, a] = c.px[(v * c.w + u) as usize];
            // (what shines by itself, or only a little from behind, is marked in another way there than here: `person.gdshaderinc`, `mill.gdshaderinc`)
            let a = match a { _ if *own => a, 0..=127 => 0, 229..=251 => 128, 204..=228 => 240, _ => 255 };
            px[((y0 + v) * w + x0 + u) as usize] = [r, g, b, a];
        } }
    }
    let mut out = Rig::bare(w, h).many(v.len());
    out.px = px;
    let size = Vec2::new(w as f32, h as f32);
    for ((i, q), c) in all.iter().zip(of) {
        let v0 = out.verts.len() as u32;
        let (at, own, s) = (Vec2::new(place[c].0 as f32, place[c].1 as f32), Vec2::new(q.sheet.w as f32, q.sheet.h as f32), &q.s);
        out.verts.extend((0..s.pos.len()).map(|k| Vert { p: s.pos[k].into(), n: s.nrm[k].into(), uv: (at + Vec2::from(s.uv[k]) * own) / size, bone: *i as u16, polish: q.polish.get(k).copied().unwrap_or(0.0), tint: [255; 3], mark: 0 }));
        // (people are wound the other way over there)
        let t = s.idx.chunks_exact(3).flat_map(|t| if q.own { [t[0] + v0, t[1] + v0, t[2] + v0] } else { [t[0] + v0, t[2] + v0, t[1] + v0] });
        if q.whole { out.idx.extend(t) } else { out.open.extend(t) }
    }
    out
}
fn shop() -> (Sender<Job>, Receiver<Made>) {
    let (jobs, rx) = unbounded::<Job>();
    let (tx, done) = unbounded();
    bloom_core::crew::run("gatherer", move || {
        // (one frame is made as the next: it is painted once)
        let mut frame = None;
        while let Ok(j) = rx.recv() {
            let v: Vec<Seen> = j.v.into_iter().map(|l| seen(l.1, &mut frame)).collect();
            let reach = v.iter().flat_map(|s| s.parts.iter().flat_map(|q| q.s.pos.iter()).map(|p| s.root.transform_point3(Vec3::from(*p)).length_squared())).fold(0.04, f32::max).sqrt();
            let r = together(&v);
            if tx.send(Made { kind: j.kind, roots: v.iter().map(|s| s.root).collect(), reach, cooked: Cooked::of(r, Vec3::ZERO, Vec3::ONE) }).is_err() { return; }
        }
    });
    (jobs, done)
}
'''+s[b:]
a='''            q.said[i] = beat;
            if !q.up || !q.bright { return false; }
'''
assert a in s
s=s.replace(a,'''            if q.of.no != of.no {
                // (they are somewhere else by now, and one of others: whoever stood in the ring hangs on the wall)
                if q.up { q.gone[i] = true; floor.part(q.key, i, &nowhere(), 0.0, 1.0); }
                q.who[i] = 0;
                self.at.remove(&who);
                return false;
            }
            q.said[i] = beat;
            if !q.up || !q.bright { return false; }
''',1)
a='''                (c.roots, c.came) = (q.roots, true);
'''
assert a in s
s=s.replace(a,'''                (c.roots, c.reach, c.came) = (q.roots, q.reach, true);
''',1)
a='''                if at.distance(eye) < 16.0 || shows(at + Vec3::Y * 0.12) { c.unseen = 0.0; }
            }
            let any = c.unseen < 1.5 && c.gone.iter().any(|g| !*g);
            if let Some(n) = floor.node(c.key) { if n.is_visible() != any { n.set_visible(any); } }
'''
assert a in s
s=s.replace(a,'''                if at.distance(eye) < 12.0 || shows(at + Vec3::Y * c.of.mid) { c.unseen = 0.0; }
            }
            let any = c.unseen < 1.5 && c.gone.iter().any(|g| !*g);
            let Some(node) = floor.node(c.key) else { continue };
            if node.is_visible() != any { node.set_visible(any); }
            // (and what does not lie in the picture is not drawn: whoever draws has to know where they have got to)
            if any && (beat.wrapping_add(c.key as u32)) % 6 == 0 {
                let (lo, hi) = c.at.iter().zip(&c.gone).filter(|q| !*q.1).map(|q| Vec3::from(q.0.translation)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
                node.set_custom_aabb(Aabb::new(crate::conv::v3(lo - c.reach), crate::conv::v3(hi - lo + 2.0 * c.reach)));
            }
''',1)
s=s.replace("lit: 0, bright: false, unseen: 0.0, next: 0 });","lit: 0, bright: false, unseen: 0.0, next: 0, reach: 1.0 });",1)
a='''        let mut who: Vec<u64> = self.wait.iter().filter(|w| w.1.of.no == of).map(|w| *w.0).collect();
        who.sort_unstable();
        who.truncate(MOST);
'''
assert a in s
s=s.replace(a,'''        // (those who are near one another: they will be seen together, and not be seen together)
        let mut who: Vec<(i32, u64)> = self.wait.iter().filter(|w| w.1.of.no == of).map(|w| ((w.1.high * 2.0) as i32, *w.0)).collect();
        who.sort_unstable();
        who.truncate(MOST);
        let who: Vec<u64> = who.into_iter().map(|w| w.1).collect();
''',1)
s=s.replace("struct Waits { look: Look, of: Place, since: u32, said: u32 }","struct Waits { look: Look, of: Place, high: f32, since: u32, said: u32 }",1)
s=s.replace("self.wait.insert(who, Waits { look, of, since: beat, said: beat });","self.wait.insert(who, Waits { look, of, high: at.translation.y, since: beat, said: beat });",1)
s=s.replace('''            // (two in a picture are asked: whoever has a face has to be copied)
            None if self.asked < 2 =>''','''            // (one in a picture is asked: whoever has a face has to be copied)
            None if self.asked < 1 =>''',1)
a=s.index("/// How somebody looks just now who is drawn by themselves,")
s=s[:a]+'''/// How somebody looks just now who is drawn by themselves, and has been for long enough to look like themselves; `at`: where whatever has them has them, in the world.
pub fn as_drawn(cast: &Cast, id: Id, at: &Affine3A) -> Option<Look> {
    Some(Look::Soul(Box::new(drawn(cast, id, at)?)))
}
fn drawn(cast: &Cast, id: Id, at: &Affine3A) -> Option<Drawn> {
    let (mesh, frames, face, node) = cast.as_seen(id)?;
    Some((mesh, frames, face, at.inverse() * node))
}
/// The same for whoever hangs in a frame, and for the frame (`rig`, with its parts at `bones`, in the space that `room` takes into the world); `at`: as the rail has it, leaning as it leans just now.
pub fn as_hung(cast: &Cast, who: Option<Id>, at: &Affine3A, rig: Arc<Rig>, bones: &[Affine3A], room: &Affine3A) -> Option<Look> {
    let q = match who { Some(id) => Some(Box::new(drawn(cast, id, at)?)), None => None };
    Some(Look::Hung(q, rig, bones.to_vec(), at.inverse() * *room))
}
'''
s=s.replace("//! `works_ways.rs` says in every picture who is far off","//! `works_ways.rs` says in every picture who is far off",1)
open(p,'w').write(s)
