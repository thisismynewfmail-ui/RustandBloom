# The viewer of my copy, with two words more, for my workshop alone: `coat=20` sprays all of them (20: pitch), `wears=clementine` has somebody's face in the glass, or on.
S='/tmp/claude-0/s/988394540130/scratchpad'
s=open(S+'/copy/staff/rust/crates/bloom_core/examples/droids.rs').read()
a="        let f = form::Figure::of(&d, cast, 0.9);\n"
assert s.count(a)==1
s=s.replace(a,'''        { let k = n("coat", 0.0) as u8; if k > 0 { d.head.coat = k; for x in d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()) { x.coat = k; } } }
'''+a)
s=s.replace("&paint(&m.look, face)","&worn(&m.look, face)").replace("&paint(&m.look, &st)","&worn(&m.look, &st)").replace("&paint(&m.look, &q.face)","&worn(&m.look, &q.face)")
s=s.replace("fn main() {",'''/// Whoever has a looking-glass for a face, and somebody before it.
fn worn(l: &bloom_core::body::face::FaceLook, st: &FaceState) -> Canvas {
    static THEM: std::sync::OnceLock<Option<PersonMesh>> = std::sync::OnceLock::new();
    let them = THEM.get_or_init(|| {
        let w = std::env::args().find_map(|a| a.strip_prefix("wears=").map(|w| w.to_string()))?;
        let (c, m) = book::by_id(&w)?;
        let mut r = Rng::new(11);
        let d = Droid::new(c, m, &mut r);
        let mut l = PersonLook::reference(d.model().build.person(1.0));
        l.outfit = Default::default();
        l.droid = Some(Arc::new(form::Figure::of(&d, code::Cast::plain(), 0.9)));
        Some(build(&l))
    });
    let Some(t) = them else { return paint(l, st) };
    let mood = std::env::args().any(|a| a == "afraid=1");
    let mut o = FaceState::default();
    if mood { o.lid = [1.25; 2]; o.furrow = [-0.9; 2]; o.brow = [0.6; 2]; o.open = 0.35; o.smile = -0.5; o.gaze = [[0.0, 0.1]; 2]; o.tears = 0.6; }
    bloom_core::droid::staff::worn(l, st, &t.look, &o, 1.0).unwrap_or_else(|| paint(l, st))
}
fn main() {''',1)
open(S+'/staff_lab/ex/droids.rs','w').write(s)
