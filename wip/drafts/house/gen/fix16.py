R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''    /// An option, if the machine has it, with these in it, and room for all that will come out of it.
    fn add(&mut self, option: &'static str, weight: f32, toks: &[Tok], owes: &[(Option<Tr>, usize)]) -> Option<&mut Offer> {
        if weight <= 0.0 || option != BY && !station::by_id(self.make).is_some_and(|m| m.option(option).is_some()) { return None; }''','''    /// An option, if the machine has it and takes whoever or whatever that is, with these in it, and room for all that will come out of it.
    fn add(&mut self, option: &'static str, weight: f32, toks: &[Tok], owes: &[(Option<Tr>, usize)]) -> Option<&mut Offer> {
        if weight <= 0.0 { return None; }
        if option != BY {
            let c = station::by_id(self.make)?.options.iter().find(|c| c.id == option)?;
            if toks.iter().any(|t| c.takes & self.d(*t).what.takes() == 0 && self.d(*t).what.takes() != 0) { return None; }
        }'''),
('''        let any = |d: &Docket| car(d) == Car::Any;
''','''        // (whatever lies there, and does not hang in a frame or stand on a table; a head that nobody is any more is a thing like others)
        let any = |d: &Docket| !d.framed && !matches!(d.what, What::Frame | What::Table | What::Work);
''',2),
('''                if let Some(t) = k.at(1, any).filter(|_| time) { k.add(if teeth { "feed" } else { "load" }, 1.0, &[t], &[(a1, 1)]); }''','''                if let Some(t) = k.at(1, any).filter(|_| time) { let alone = !matches!(k.d(t).what, What::Limb | What::Cube | What::Load); k.add(match (teeth, alone) { (true, true) => "first", (true, _) => "feed", (_, true) => "head", _ => "load" }, 1.0, &[t], &[(a1, 1)]); }'''),
('''        let soft = matches!(d.what, What::Limb | What::Trunk | What::Body);
''','''        let soft = matches!(d.what, What::Limb | What::Trunk | What::Body | What::Head);
'''),
('''        if c == Car::Cup && matches!(g.posts[s as usize].make, "graft" | "copyist") {''','''        if c == Car::Cup && matches!(g.posts[s as usize].make, "graft" | "copyist" | "hopper") {'''),
])
edit('gears.rs',[
('''        for w in &self.wheels {
            if w.from.windows(2).any(|p| p[1] - p[0] < 1.0) || w.from.last().is_some_and(|l| w.hooks as f64 - l < 1.0) { bad.push(format!("two switches of the wheel \\"{}\\" are nearer to one another than two of its hooks", w.id)); }
        }
''','''        for w in &self.wheels {
            // (whoever gets on at the one must not touch whoever gets off at the next: a frame is a metre and six tenths wide)
            for (k, t) in w.ways.iter().enumerate() { if g.ways[*t as usize].um < 1_600_000 { bad.push(format!("two switches of the wheel \\"{}\\" are too near to one another: \\"{}\\", its way {k}", w.id, g.ways[*t as usize].id)); } }
        }
'''),
])
P='/tmp/claude-0/s/988394540130/scratchpad/house/gen/light.py'
t=open(P).read()
if 'TAKES' not in t:
    t=t.replace("out=['pub const ALL","""TAKES={}
for m in rec:
    p=M+'/station/'+m+'.rs'
    if not os.path.exists(p): continue
    x=open(p).read(); loc=dict(re.findall(r'^(?:pub )?const (\\w+): u8 = ([^;]*takes::[^;]*);',x,flags=re.M))
    for k,e in re.findall(r'Choice \\{ id: "(\\w+)".*?takes: ([^}]*?),? \\}',x,flags=re.S): TAKES[(m,k)]=re.sub(r'\\b('+'|'.join(loc)+r')\\b',lambda q:'('+loc[q[1]]+')',e) if loc else e
out=['pub const ALL""",1).replace('takes: 255 }}\' for k in o)','takes: {TAKES.get((m,k),"255")} }}\' for k in o)')
    open(P,'w').write(t)
