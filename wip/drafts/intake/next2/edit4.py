R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
Q='bloom_mill/src/station/porter.rs'
sub(Q,'''/// What somebody has it all in. Each hangs from what one carries it by.
''','''/// Where the three bags are as long as nobody has brought any.
const KEPT: [f32; 3] = [0.0, 1.30, 0.60];
/// One of them by itself, shut, and what it hangs from is at nought: for whoever draws people who are on their way to him ([`carried`]).
pub fn bag_alone(k: &mut Bench, s: &Spec, which: usize) {
    bag(k, s, BAG[which % BAG.len()], if s.house == 1 { S::STEEL } else { S::BRASS }, [0.0; 3], false);
}
/// What somebody has it all in. Each hangs from what one carries it by.
''')
M='bloom_mill/src/station/mod.rs'
s=open(R+M).read()
a='/// By its id.\npub fn by_id'
print('by_id', s.count('pub fn by_id'))
i=s.index('pub fn by_id'); d=s.rfind('\n\n',0,i)
s=s[:d]+'''

/// Which of its three builds a machine is that stands in a house under such a name: the same for ever.
pub fn variant(id: &str) -> u8 {
    (id.bytes().map(|b| b as u32).sum::<u32>() % 3) as u8
}'''+s[d:]
open(R+M,'w').write(s)
sub('bloom_core/src/civ/own/mill/numbers.rs','variant: (id.bytes().map(|b| b as u32).sum::<u32>() % 3) as u8,','variant: bloom_mill::station::variant(id),')
W='bloom_mill/src/ways.rs'
sub(W,'''        // (their soles are at nought on it)
        Carrier::Disc =>''','''        // (of the same build as those that the first of the row takes off them)
        Carrier::Satchel | Carrier::Jaw | Carrier::Case => crate::station::porter::bag_alone(k, &Spec { variant: crate::station::variant("porter"), ..*s }, c as usize - Carrier::Satchel as usize),
        // (their soles are at nought on it)
        Carrier::Disc =>''')
