R='/tmp/claude-0/s/988394540130/scratchpad/mill/intake/next2/b/rust/crates/'
def sub(f,a,b):
    s=open(R+f).read()
    if s.count(a)!=1: print('COUNT',s.count(a),f,a[:80]); return
    open(R+f,'w').write(s.replace(a,b))
L='bloom_core/src/life/mill/look.rs'
sub(L,'''/// Tokens from here on are not tokens either: something that somebody has with them who stands before one of those behind the Intake, and that is theirs still. Which station, and which of its things.
pub const THEIRS: Tok = 0xFFD0_0000;
''','''/// Tokens from here on are not tokens either: something that somebody has with them who stands in the row behind the Intake, and that is theirs still ([`theirs`]).
pub const THEIRS: Tok = 0xFFD0_0000;
/// The n-th of the things that such a one has: called the same on the way to a machine and in it.
pub fn theirs(who: Tok, n: u8) -> Tok {
    THEIRS | (who & 0x1_FFFF) << 3 | (n & 7) as Tok
}
''')
s=open(R+L).read()
import re
i=s.index('fn what_is_still_theirs'); j=s.index('THEIRS | (s as Tok) << 8 | n as Tok',i)
s=s[:j]+'theirs(r.toks[0], n)'+s[j+len('THEIRS | (s as Tok) << 8 | n as Tok'):]
s=s.replace('fn what_is_still_theirs(&self, m: &Mill, s: St, t: &super::Task, r: &bloom_mill::flow::Run)','fn what_is_still_theirs(&self, m: &Mill, t: &super::Task, r: &bloom_mill::flow::Run)').replace('self.what_is_still_theirs(m, s, t, r)','self.what_is_still_theirs(m, t, r)')
open(R+L,'w').write(s)
W='bloom_godot/src/works_trial.rs'
sub(W,'(n, Piece { tok: THEIRS | (s as Tok) << 8 | n as Tok, what: What::Ware,','(n, Piece { tok: theirs(r.toks[0], n), what: What::Ware,')
sub(W,'use bloom_core::life::mill::look::{Doing, Look, Piece, Plate, Seen, Station, Way, With, THEIRS};','use bloom_core::life::mill::look::{theirs, Doing, Look, Piece, Plate, Seen, Station, Way, With};')
G='bloom_godot/src/works_ways.rs'
s=open(R+G).read()
k=s.index('enum Eyes'); print(s[k-200:k+500])
