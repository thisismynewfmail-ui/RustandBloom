R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next/b/rust/crates/bloom_godot/src/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
H='works_hand.rs'
sub(H,'''/// What sort of thing it is, in a word.
fn word(''','''/// What each of the things is called that were in somebody's pocket.
fn names(p: &Piece) -> PackedStringArray {
    match &p.is { Seen::Ware(w) => if let Ware::Goods(v) = &**w { v.iter().map(|s| GString::from(&s.said())).collect() } else { PackedStringArray::new() }, _ => PackedStringArray::new() }
}
/// What sort of thing it is, in a word.
fn word(''')
sub(H,'use bloom_core::life::mill::touch::There;','use bloom_core::life::mill::touch::There;\nuse bloom_core::life::mill::Ware;')
sub(H,'''by which it could be asked for; `seen`:''','''by which it could be asked for; `names`, of what was in somebody's pocket; `seen`:''') if 'by which it could be asked for; `seen`:' in open(R+H).read() else print('comment differs')
sub(H,'''"seen" => id != 0 && cast.is_seen(id),
''','''"seen" => id != 0 && cast.is_seen(id), "names" => &names(p),
''')
sub(H,'''("on", "vault.store" | "parts.wash") => 7.5,''','''("on", "vault.store" | "parts.wash") => 7.5, ("on", "broker.store" | "broker.hall") => 5.0,''')
P='works_pages.rs'
s=open(R+P).read()
a='''fn have(st: &Stage, h: &Have) -> VarDictionary {'''
print('have',s.count(a))
