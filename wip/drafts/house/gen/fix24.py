R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('src/plan_great.rs',[
('''/// Whoever waits before a switch for somebody who goes past waits so far before it: a frame is a metre and six tenths wide, and a head in a cup less than a metre. On the ring itself it is a whole place.
const WAITS: f32 = 1.7;
const WAITS_ON: f32 = 2.4;
const WAITS_CUP: f32 = 1.0;''','''/// Whoever waits before a switch for somebody who goes past waits so far before it: a frame is a metre and six tenths wide, a table two tenths more, and a head in a cup less than a metre.
const WAITS: f32 = 1.7;
const WAITS_TABLE: f32 = 1.9;
const WAITS_CUP: f32 = 1.0;'''),
('''        let line = match (meets, w.car, w.main) { (false, ..) => 0, (_, Car::Cup, _) => um(WAITS_CUP), (_, _, true) => um(WAITS_ON), _ => um(WAITS) }.min(w.um);''','''        let line = match (meets, w.car) { (false, _) => 0, (_, Car::Cup) => um(WAITS_CUP), (_, Car::Frame) => um(WAITS), _ => um(WAITS_TABLE) }.min(w.um);'''),
])
edit('src/gears.rs',[
('''pub const CLEAR: Um = 1_900_000;
''','''pub const CLEAR: Um = 1_900_000;
/// Over a switch they may follow one another a little closer than on a way: a frame is a metre and six tenths wide, and a table for two a metre and eight. (On a ring on which many go round it is the switches that decide how many get
/// past in a minute.)
pub const CLOSE: [Um; 2] = [1_700_000, 1_900_000];
'''),
('''        let need = w.pitch.min(on.pitch) + if on.through { on.um } else { 0 };
''','''        let need = match w.pitch.min(on.pitch) { 2_400_000 => CLOSE[(on.car != Car::Frame) as usize], p => p } + if on.through { on.um } else { 0 };
'''),
])
