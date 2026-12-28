# the newest sound sources of the tree into the bench: what only tests need is cut off, but for the one helper they share
import os,re
S='/tmp/claude-0/s/988394540130/scratchpad/mill/sound/bench/src/'; C='/home/user/RustandBloom/rust/crates/bloom_core/src/'
def put(p,t):
    if not os.path.exists(p) or open(p).read()!=t: open(p,'w').write(t); print('new',p[len(S):])
put(S+'rng.rs',open(C+'rng.rs').read())
for f in ['sound.rs','sound/voices.rs','sound/arms.rs','sound/arms/iron.rs']:
    t=open(C+f).read(); i=t.find('#[cfg(test)]\nmod tests')
    if f=='sound.rs':
        a=t.index('    /// It is there, it does not last for ever'); b=t.index('    #[test]',a)
        t=t[:i]+'#[cfg(test)]\nmod tests {\n    use super::*;\n'+t[a:b]+'}\n'
    elif i>0: t=t[:i]
    put(S+f,t)
