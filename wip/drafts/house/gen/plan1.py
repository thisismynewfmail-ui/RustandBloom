R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('plan.rs',[
('''//! There are two houses: 0 the municipal one (METRO), 1 the black one (KURO).
''','''//! There are two houses: 0 the municipal one (METRO), 1 the black one (KURO). And there are two more, of another size altogether, one to each metropolis: 2 and 3. Those have a plan of their own (`plan_great.rs`), and
//! whoever asks here gets it: `n & 1` is how a house looks ([`look`]), `n >> 1` whether it is a great one ([`is_great`]).
'''),
('use crate::flow::{circuit as c, End, Graph, Kind, Runs, St, Stand, Stretch, Tr, Um};\nuse crate::station;\n','use crate::flow::{circuit as c, Car, End, Graph, Kind, Nd, Runs, St, Stand, Stretch, Tr, Um};\nuse crate::{plan_great, station};\n'),
('''pub const KURO: u8 = 1;
/// The floors, from the street down. The breaking deck hangs in the foundry.
pub fn floors(house: u8) -> &'static [i8] {
    if house == KURO''','''pub const KURO: u8 = 1;
/// So many houses there are.
pub const HOUSES: u8 = 4;
/// How it looks: 0 like the municipal one, 1 like the black one. Whoever has a table of two asks with this.
pub fn look(house: u8) -> u8 {
    house & 1
}
/// Is it one of the two great ones?
pub fn is_great(house: u8) -> bool {
    house >> 1 == 1
}
/// The floors, from the street down. The breaking deck hangs in the foundry.
pub fn floors(house: u8) -> &'static [i8] {
    if is_great(house) { return &plan_great::FLOORS; }
    if house == KURO'''),
('''/// Where one of them stands, as one would tell somebody the way.''','''/// The same in that house: in a great one the storeys have other names.
pub fn floor_name_in(house: u8, floor: i8) -> &'static str {
    if is_great(house) { plan_great::floor_name(floor) } else { floor_name(floor) }
}
/// Where one of them stands, as one would tell somebody the way.'''),
('''pub fn frames(house: u8) -> usize {
''','''pub fn frames(house: u8) -> usize {
    if is_great(house) { return plan_great::FRAMES; }
'''),
('''pub fn posts(house: u8) -> Vec<Stand> {
''','''pub fn posts(house: u8) -> Vec<Stand> {
    if is_great(house) { return plan_great::posts(house); }
'''),
("self.nodes.len() - 1 }) as u8)","self.nodes.len() - 1 }) as Nd)"),
('''            Kind::Plate => (1.4, false, c::BELTS),
        };''','''            Kind::Plate => (1.4, false, c::BELTS),
            // (there are none in these two houses)
            Kind::Drop | Kind::Pipe => (1.0, false, c::LIFTS),
        };'''),
('rigid, main: false, circuit, floor, mouths: vec![],\n        });','rigid, main: false, circuit, floor, mouths: vec![], car: Car::Any, line: 0, fall: [0; 2],\n        });'),
('''pub fn graph(house: u8, long: &dyn Fn(&str) -> Option<f32>) -> Graph {
''','''pub fn graph(house: u8, long: &dyn Fn(&str) -> Option<f32>) -> Graph {
    if is_great(house) { return plan_great::graph(house, long); }
'''),
("g.leads(n as u8, g.st(s))","g.leads(n as Nd, g.st(s))"),
("g.leads(k as u8, g.st(s))","g.leads(k as Nd, g.st(s))"),
])
