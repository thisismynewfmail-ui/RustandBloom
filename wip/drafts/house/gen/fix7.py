R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('plan_great.rs',[
('match (id, make) { ("hang.a", _) => 24,','match (id, make) { ("hang.a", _) => CLOAKROOM,'),
('''/// So many empty tables may stand behind Pickup''','''/// So many empty frames may hang in the cloakroom by the street: two dozen of them in the light, and behind those as many as there have to be when hardly anybody comes. (If it had no room for one the walls would stand still.)
pub const CLOAKROOM: u16 = 112;
/// So many empty tables may stand behind Pickup'''),
])
P='/tmp/claude-0/s/988394540130/scratchpad/house/lab2/src/bin/hour.rs'
t=open(P).read()
t=t.replace("let mut t = Toy::new(house, seed, Trade::CAPITAL, Rules::of(&g, house, true));","let mut rules = Rules::of(&g, house, true);\n        rules.full = !word(\"short\");\n        let mut t = Toy::new(house, seed, Trade::CAPITAL, rules);")
open(P,'w').write(t)
