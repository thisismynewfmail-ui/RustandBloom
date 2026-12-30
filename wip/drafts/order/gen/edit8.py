import sys
R='/tmp/claude-0/s/988394540130/scratchpad/order/tree/rust/crates/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
W='bloom_core/src/life/mill/'
edit(W+'own_hands.rs',[
 ("""match d.make { "weigh" => Some(Counter::Intake), "tally" => Some(Counter::Tally), _ =>""","""match d.make { "weigh" => Some(Counter::Intake), "tally" => Some(Counter::Tally), "pickup" => Some(Counter::Pickup), _ =>"""),
])
edit(W+'pickup.rs',[
 ("    pub(in crate::life) fn shows_at_pickup(&self, l: Place) -> [u32; 4] {","    pub fn shows_at_pickup(&self, l: Place) -> [u32; 4] {"),
])
edit('bloom_godot/src/works_pages.rs',[
 ("""let on = st.soc.desk_there(l, "weigh").and_then(""","""let on = st.soc.desk_there(l, if plan::is_great(m.house) { "weigh.a" } else { "weigh" }).and_then("""),
])
edit('bloom_godot/src/goods.rs',[
 ("""/// What there is to be drawn of it.
pub fn drawn(soc: &Society, s: &Stack) -> Option<Drawn> {""","""/// The same, by its row, as long as nobody has been made into it: may one ask for a picture?
pub fn has_a_shape(w: &wares::Ware) -> bool {
    matches!(w.goes, wares::Goes::Thing(_) | wares::Goes::Worn(_))
}
/// What there is to be drawn of it.
pub fn drawn(soc: &Society, s: &Stack) -> Option<Drawn> {"""),
])
# ---- what has to be told to whoever draws
s=open(R+W+'look.rs').read()
i=s.index("Some(Look {"); print(s[i-900:i+1400])
