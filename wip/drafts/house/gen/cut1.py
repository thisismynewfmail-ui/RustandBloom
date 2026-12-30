# the holes for the ways, so that both sorts of house can have them cut: what is never cut and which heights one walks on is said by the house
import sys
src,dst=sys.argv[1:3]
t=open(src).read()
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:100]); t=t.replace(a,b)
r('pub(super) fn through(l: &Layout,','pub(in crate::civ::own) fn through(l: &Layout,')
r('''/// Cut them. Where a way stays under the floor that people walk on, they get a grating to walk on.
pub(super) fn pierce(k: &mut Work, h: &House, q: &Skin, l: &Layout) {
''','''/// Cut them. Where a way stays under the floor that people walk on, they get a grating to walk on.
pub(super) fn pierce(k: &mut Work, h: &House, q: &Skin, l: &Layout) {
    // (machines that stand lower than a deck or a girder and are higher than that go through it as well)
    let low = *h.decks.last().unwrap();
    holes(k, l, q.edge, &|m| ((m.floor as i32) < low).then_some(low), &|c| whole(h, c), &|y| h.decks.contains(&y) || h.hung.contains(&y));
}
/// The same for any house: what the rim round a hole is made of; up to which height a machine makes one for itself; what is never cut; and at which heights people walk.
pub(in crate::civ::own) fn holes(k: &mut Work, l: &Layout, edge: Id, high: &dyn Fn(&super::course::Machine) -> Option<i32>, whole: &dyn Fn(IVec3) -> bool, deck: &dyn Fn(i32) -> bool) {
''')
r('        if whole(h, c) { return; }','        if whole(c) { return; }')
r('''    // (machines that stand lower than a deck or a girder and are higher than that go through it as well)
    let low = *h.decks.last().unwrap();
    for m in &l.machines {
        let Some(make) = bloom_mill::station::by_id(m.make) else { continue };
        if m.floor as i32 >= low { continue; }
''','''    for m in &l.machines {
        let Some(make) = bloom_mill::station::by_id(m.make) else { continue };
        let Some(low) = high(m) else { continue };
''')
r('                if whole(h, c) { continue; }','                if whole(c) { continue; }')
r('''        let deck = h.decks.contains(&c.y) || h.hung.contains(&c.y);
        let under = loads''','''        let deck = deck(c.y);
        let under = loads''')
r('            if holes.contains_key(&e) || whole(h, e) { continue; }','            if holes.contains_key(&e) || whole(e) { continue; }')
r('{ k.put(e.x, e.y, e.z, st(q.edge, meta(s) & 31)); }','{ k.put(e.x, e.y, e.z, st(edge, meta(s) & 31)); }')
r('''        let deck = h.decks.contains(&c.y) || h.hung.contains(&c.y);
        if deck && *top''','''        if deck(c.y) && *top''')
r('pub(super) struct Sweep','pub(in crate::civ::own) struct Sweep')
r('    pub(super) fn of(l: &Layout) -> Sweep','    pub(in crate::civ::own) fn of(l: &Layout) -> Sweep')
r('    pub(super) fn free(&self, p: Vec3, r: f32)','    pub(in crate::civ::own) fn free(&self, p: Vec3, r: f32)')
r('    pub(super) fn clear(&self,','    pub(in crate::civ::own) fn clear(&self,')
open(dst,'w').write(t)
