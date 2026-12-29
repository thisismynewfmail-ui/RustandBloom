p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_mill/src/station/vault.rs'; s=open(p).read()
s=s.replace('''//! * `fetch`: who 0 is in `place` and leaves by the ring of cups (`kind` 0) or by the hatch to the Store (`kind` 1).
''','''//! * `fetch`: who 0 is in `place` and leaves by the ring of cups (`kind` 0) or by the hatch to the Store (`kind` 1). `place` [`BY_THE_RING`]: they have only just come by the robin and are
//!   passing through: they are taken out of the cup, read, and sent on, and never hang there.
''',1)
a='''/// Where the necks end in a rack, from its middle on the floor, as the furniture has them.
'''
assert a in s
s=s.replace(a,'''/// No place on the wall: whoever is to be sent on is in the robin's cup yet.
pub const BY_THE_RING: u8 = 255;
'''+a,1)
a='''        1 => fetches(&mut s, rig, sp, j, &k, &m, &mut q, p, n),
'''
assert a in s
s=s.replace(a,'''        1 if j.place == BY_THE_RING => passes(&mut s, rig, j, &k, &m, &mut q),
'''+a,1)
# puts: the first half is its own
a='''#[allow(clippy::too_many_arguments)]
fn puts(s: &mut Score, rig: &Rig, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, p: Vec3, n: u16) {
    let r = robin::Robin::of(rig);
'''
assert a in s
s=s.replace(a,'''/// Who 0 has come by the robin. It has them out of their cup by the neck, holds them up, eye to eye, and reads them. Says when it has. `on`: to which side it turns with them.
#[allow(clippy::too_many_arguments)]
fn takes_up(s: &mut Score, rig: &Rig, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, on: f32) -> f32 {
    let r = robin::Robin::of(rig);
''',1)
a='''    // ---- eye to eye, in profile to whoever watches: it reads them
    let first = place(sp, n).translation.x;
    let on = if first < cup.x - side { 1.0f32 } else { -1.0 };
    k.bows(s, t, 0.8, 10.0, 0.0);
'''
assert a in s
s=s.replace(a,'''    // ---- eye to eye, in profile to whoever watches: it reads them
    k.bows(s, t, 0.8, 10.0, 0.0);
''',1)
a='''    let t = t + read;
    k.bows(s, t, 0.6, 0.0, 0.0);
    // ---- along the wall, held out before it like a lantern, past everybody
'''
assert a in s
s=s.replace(a,'''    let t = t + read;
    k.bows(s, t, 0.6, 0.0, 0.0);
    t
}
#[allow(clippy::too_many_arguments)]
fn puts(s: &mut Score, rig: &Rig, sp: &Spec, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, p: Vec3, n: u16) {
    let cup = rig.socket("robin.place").at;
    let t = takes_up(s, rig, j, k, m, q, if place(sp, n).translation.x < cup.x - 0.36 { 1.0 } else { -1.0 });
    // ---- along the wall, held out before it like a lantern, past everybody
''',1)
# fetches: the last half is its own
a='''    if j.awake { s.say(t, Voice::Watcher, "goes"); }
    s.lamp(k.light, t, 0.6, 1.0);
    let store = j.kind == 1;
'''
assert a in s
s=s.replace(a,'''    if j.awake { s.say(t, Voice::Watcher, "goes"); }
    sends(s, rig, j, k, m, q, t);
}
/// Whoever is only passing through: the label that has been hung on them says that they are wanted somewhere else. Everybody on the wall has seen them, and they have seen the wall.
fn passes(s: &mut Score, rig: &Rig, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand) {
    let cup = rig.socket("robin.place").at;
    let on = if j.kind == 1 && rig.bones[rig.bone("hatch") as usize].rest.translation.x < cup.x { 1.0 } else { -1.0 };
    let mut t = takes_up(s, rig, j, k, m, q, on);
    // ---- there would be a place for them. They are turned to it, and may look; and then they are not put into it
    if s.dice.chance(0.35 + 0.5 * j.cruel) {
        k.turns(s, t, 0.0, m);
        k.brings(s, t + 0.1, 0.9, Vec3::new(0.16, 0.44, -0.80), Ease::Soft);
        t = k.spins(s, t + 0.4, m.secsish(0.9), 6.0, Ease::Oil);
        s.cue(t, What::Dread(0.2));
        t += m.secsish(1.0 + 1.4 * j.cruel);
        t = k.spins(s, t, m.secsish(0.7), 180.0, Ease::Snap);
    }
    if j.awake { s.say(t, Voice::Watcher, "goes"); }
    sends(s, rig, j, k, m, q, t);
}
/// Who 0 is in its grip, before it, and is set down where they leave from: under the hatch, or in the robin's cup.
#[allow(clippy::too_many_arguments)]
fn sends(s: &mut Score, rig: &Rig, j: &Job, k: &Keeper, m: &Hands, q: &mut Hand, t: f32) {
    let r = robin::Robin::of(rig);
    s.lamp(k.light, t, 0.6, 1.0);
    let store = j.kind == 1;
''',1)
open(p,'w').write(s)
p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_mill/src/works.rs'; s=open(p).read()
a='''if let Some(o) = k.add("fetch", 2.0, &[t], &[(way, 1)]) { o.kind = n; }'''
assert a in s
s=s.replace(a,'''if let Some(o) = k.add("fetch", 2.0, &[t], &[(way, 1)]) { (o.kind, o.place) = (n, station::vault::BY_THE_RING); }''',1)
open(p,'w').write(s)
