import sys
R=sys.argv[1]+'/rust/crates/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('bloom_core/src/life/wrought/mod.rs',
 ("""pub mod helps;
pub mod ride;
""","""pub mod helps;
pub mod given;
pub mod ride;
"""),
 ("""//! * `ride.rs`: whoever has been made into two wheels;""","""//! * `given.rs`: how somebody gets what is theirs, whether it can be carried or not;
//! * `ride.rs`: whoever has been made into two wheels;"""),
 ("""        let homes = [q.home, q.post].into_iter().flatten().map(|h| (h.town, h.lot)).collect::<std::collections::BTreeSet<_>>();
        let parts = taken_for(w, d);""","""        let homes = [q.home, q.post].into_iter().flatten().map(|h| (h.town, h.lot)).collect::<std::collections::BTreeSet<_>>();
        let parts = taken_for(w, d);
        // (whoever never had any arms is given two by the house, where it does not have to be their own hand that does it)
        let parts = if w.id == "roadster" && parts.is_empty() { two_arms([Seat::ArmL, Seat::ArmR].map(|s| Limb { seat: s, grade: 3, ..d.head }).to_vec()) } else { parts };"""),
 ("""    pub fn is_had_for_nothing(&mut self, kind: &'static str, (class, model, seed): (crate::droid::Class, u8, u32), grade: u8, shape: u8, to: Id) -> Result<Vec<Stack>, &'static str> {
        let Some(w)""","""    pub fn is_had_for_nothing(&mut self, kind: &'static str, of: (crate::droid::Class, u8, u32), grade: u8, shape: u8, to: Id) -> Result<Vec<Stack>, &'static str> {
        let no = self.one_for_nothing(kind, of, grade, to)?;
        Ok(self.goods_of(no, shape))
    }
    /// And only its number, for whatever is not carried.
    pub fn one_for_nothing(&mut self, kind: &'static str, (class, model, seed): (crate::droid::Class, u8, u32), grade: u8, to: Id) -> Result<u32, &'static str> {
        let Some(w)"""),
 ("""        if let Some(p) = self.page_mut(no) { (p.grade, p.by, p.points) = (grade.clamp(1, 5), 0, 0) }
        Ok(self.goods_of(no, shape))
    }""","""        if let Some(p) = self.page_mut(no) { (p.grade, p.by, p.points) = (grade.clamp(1, 5), 0, 0) }
        Ok(no)
    }"""),
 ("""    let w = page.map(|p| p.ware()).or_else(|| wares::of_item(s.id))?;
    // (which of the irons""","""    if let Some((w, print, grade)) = given::on_the_slip(s) {
        return made_up(w, print, scales(grade).q);
    }
    let w = page.map(|p| p.ware()).or_else(|| wares::of_item(s.id))?;
    // (which of the irons"""),
 ("""pub fn looks_like(w: &'static Ware, print: u32, grade: u8, shape: u8) -> Option<Stack> {
""","""pub fn looks_like(w: &'static Ware, print: u32, grade: u8, shape: u8) -> Option<Stack> {
    if given::goes_by_itself(w) { return Some(given::slip(w, print, grade)) }
"""),
 ("""pub fn what_it_is(s: &Stack) -> Option<(&'static Ware, u8, usize, u8)> {
""","""pub fn what_it_is(s: &Stack) -> Option<(&'static Ware, u8, usize, u8)> {
    if let Some((w, _, grade)) = given::on_the_slip(s) { return Some((w, 0, 0, grade)) }
"""),
)
ed('bloom_core/src/life/wrought/ride.rs',
 ("""w.parts.first().or(w.head.as_ref()).map_or(0, print_of)""","""w.head.as_ref().or(w.parts.first()).map_or(0, print_of)"""),
 ("""#[allow(dead_code)]
fn unused(_: Event) {}

""",""""""),
 ("""use crate::life::stage::{Event, Noise, Plea, Stage};""","""use crate::life::stage::{Noise, Plea, Stage};"""),
)
ed('bloom_core/src/life/item.rs',
 ("""    pub fn name(&self) -> String {
        match &self.wear {""","""    pub fn name(&self) -> String {
        if let Some((w, ..)) = wrought::given::on_the_slip(self) {
            return w.name.to_string();
        }
        match &self.wear {"""),
)
ed('bloom_core/src/life/plenty.rs',
 ("""        if words_of(name).contains(&"%goods") {
            // (weapons have the number of any weapon of their kind, and are among those as well)
            rows.extend(WARES.iter().filter(|w| matches!(w.goes, Goes::Arm(_)))""","""        if words_of(name).contains(&"%goods") {
            // (weapons have the number of any weapon of their kind, and are among those as well; and whoever goes about by themselves has none)
            rows.extend(WARES.iter().filter(|w| matches!(w.goes, Goes::Arm(_)) || super::wrought::given::goes_by_itself(w) && super::wrought::given::can_be_had(w))"""),
 ("""    book::sold(c).map(|(i, m)| (i as usize, m)).filter(move |(_, m)| (!arms || m.arms) && (!legs || m.gear.legs()))""","""    // (two arms that do not match do for a pair of wheels)
    let any = w.id == "roadster";
    book::sold(c).map(|(i, m)| (i as usize, m)).filter(move |(_, m)| (!arms || any || m.arms) && (!legs || m.gear.legs()))"""),
 ("""        // ---- somebody has to have been made into it, and there has to be a page about that
        let mut more""","""        // ---- whatever goes about by itself does not go into any bag: it stands there
        if let Some((w, print, grade)) = super::wrought::given::on_the_slip(s) {
            return self.has_one_made(w, print, grade).map(|_| None);
        }
        // ---- somebody has to have been made into it, and there has to be a page about that
        let mut more"""),
)
