import re,sys
core=open('/home/user/RustandBloom/rust/crates/bloom_core/src/sound/arms/mill.rs').read()
def lst(n):
    i=core.index(n); j=core.index('];',i); return set(re.findall(r'"([^"]+)"',core[i:j]))
once,on=lst('pub const ONCE'),lst('pub const ON:')
for f in sys.argv[1:]:
    s=open(f'src/station/{f}.rs').read()
    u=set(re.findall(r'"arm\.on\.mill\.([a-z_0-9]+)"',s)); v=set(re.findall(r'"arm\.mill\.([a-z_0-9]+)"',s))
    print(f,'unknown on:',sorted(u-on),'unknown once:',sorted(v-once))
