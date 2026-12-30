#!/usr/bin/env python3
# The sounds of the core alone, out of my copy: what hangs on the rest of it is left out, so that they can be tried in a minute.
import re,os
C='/tmp/claude-0/s/988394540130/scratchpad/copy/bench/rust/crates/'; B=C+'bloom_core/src/'; O='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/hear/src/'
def rd(p): return open(B+p).read()
def wr(p,s):
    p=O+p; os.makedirs(os.path.dirname(p),exist_ok=True)
    if not os.path.exists(p) or open(p).read()!=s: open(p,'w').write(s)
def cut_tests(s):
    i=s.rfind('#[cfg(test)]\nmod tests'); return s[:i] if i>0 else s
def cut_fn(s,head):
    # (to the brace that stands as far in as its head)
    i=s.index(head); l=[q for q in head.split('\n') if q.strip()][0]; end='\n'+' '*(len(l)-len(l.lstrip()))+'}\n'
    return s[:i]+s[s.index(end,i)+len(end):]
wr('lib.rs','#![allow(clippy::all, dead_code, unused_imports)]\npub mod rng;\npub mod sound;\n')
wr('rng.rs',cut_tests(rd('rng.rs')))
s=rd('sound.rs'); t=s[s.rfind('#[cfg(test)]\nmod tests'):]
i=t.index('    pub(super) fn fit('); j=i+t[i:].index('\n    }\n')+7
wr('sound.rs',cut_tests(s).replace('pub mod great;\n','')+'#[cfg(test)]\nmod tests {\n    use super::*;\n'+t[i:j]+'}\n')
a=cut_tests(rd('sound/arms.rs')).replace('use crate::world::block;\n','')
a=cut_fn(a,"pub fn stuff(id: block::Id)")
wr('sound/arms.rs',a)
wr('sound/voices.rs',cut_tests(rd('sound/voices.rs')))
wr('sound/arms/iron.rs',cut_tests(rd('sound/arms/iron.rs')))
for f in ['air','bench','going','once']: wr(f'sound/arms/mill/{f}.rs',rd(f'sound/arms/mill/{f}.rs'))
m=rd('sound/arms/mill.rs')
m=m.replace('    use bloom_mill::heard;\n    use bloom_mill::station::{self, Spec};\n','').replace('bloom_mill::score::BEAT','1.1')
m=cut_fn(m,'    #[test]\n    fn every_machine_asks_only_for_what_there_is()')
m=cut_fn(m,'    #[test]\n    fn the_script_knows_them_by_name()')
m=m.rstrip()[:-1]+'''
    /// (mine: the new ones, how loud, how long, and what they are nearest to)
    #[test]
    fn mine() {
        let new = ["beak", "envelope", "bones", "umbrella", "furl", "sheeted", "tack", "stroke1", "spoke", "clicked", "awl", "gore"];
        let v: Vec<(&str, [Vec<[f32; 20]>; 2])> = ONCE.iter().map(|w| { let n = format!("arm.mill.{w}"); (*w, [0, 1].map(|t| print_of(&made(&n, t), RATE))) }).collect();
        for w in new {
            let a = &v.iter().find(|q| q.0 == w).unwrap().1;
            let mut near: Vec<(f32, &str)> = v.iter().filter(|q| q.0 != w).map(|(n, b)| (a.iter().flat_map(|x| b.iter().map(move |y| apart(x, y))).fold(9.0f32, f32::min), *n)).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            let s = made(&format!("arm.mill.{w}"), 0);
            println!("{w}: {:.2} s, top {}, itself {:.2}, nearest {:?}", s.len() as f32 / RATE, s.iter().map(|x| x.unsigned_abs()).max().unwrap(), apart(&a[0], &a[1]), &near[..3]);
        }
        for w in ["coals"] { let s = made(&format!("arm.on.mill.{w}"), 1); println!("{w}: {:.2} s, top {}", s.len() as f32 / RATE, s.iter().map(|x| x.unsigned_abs()).max().unwrap()); }
        let d = std::path::Path::new("/tmp/claude-0/s/988394540130/scratchpad/mill/bench/hear/out");
        std::fs::create_dir_all(d).unwrap();
        for w in new.iter().map(|w| format!("arm.mill.{w}")).chain(["coals"].iter().map(|w| format!("arm.on.mill.{w}"))) {
            let s = made(&w, 1); let hz = RATE as u32;
            let mut o = b"RIFF".to_vec(); o.extend((36 + s.len() as u32 * 2).to_le_bytes()); o.extend(b"WAVEfmt "); o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(hz.to_le_bytes()); o.extend((hz * 2).to_le_bytes()); o.extend(2u16.to_le_bytes()); o.extend(16u16.to_le_bytes()); o.extend(b"data"); o.extend((s.len() as u32 * 2).to_le_bytes());
            for x in &s { o.extend(x.to_le_bytes()); }
            std::fs::write(d.join(format!("{w}.wav")), o).unwrap();
        }
    }
}
'''
wr('sound/arms/mill.rs',m)
