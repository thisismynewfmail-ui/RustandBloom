# takes the building out of mill_hall.rs as it stands, and gives the blocks it names a colour each
import re
S='/tmp/claude-0/s/988394540130/scratchpad'
t=open(S+'/light/try_mh.rs').read()
a=t.index('/// How wide and deep the ground is.'); b=t.index('fn solid(house: u8')
body=t[a:b].replace('great::black(house)','(house & 1)').replace('crate::','')
c=t.index('const STANDS:'); d=t.index('/// (`plinths`')
stands=t[t.rindex('\n',0,c):d]
names=sorted(set(re.findall(r'\b[A-Z][A-Z_]{1,}[A-Z]\b',body))-{'LOT','DEEP','TOP','BOX','GALLERY','EDGE','ROW','BAY','FLOOR','BACK','LINE','RAIL','SKIN','BELLS','LANTERN','ZERO','ONE','PLATE','STAIR','BEAM_X','BEAM_Z','NEG','STANDS'})
col={'SLABS_DEEP':(92,84,74),'SLABS_BLACK':(30,30,33),'LUGS':(70,62,55),'IRON_WEEP':(74,58,48),'TEETH':(168,150,112),'UMBER':(86,62,44),'BURNT':(92,48,34),'RUST_PLATE':(118,66,36),'RAILING':(90,70,50),'ADOBE_WHITE':(196,184,160),'CONCRETE_DARK':(52,50,50),'JET':(24,25,30),'HIDE_BLACK':(34,31,33),'RAILING_BLACK':(40,38,40),'PLASTER_CREAM':(186,170,136),'BASALT':(38,38,42),
'RIVETED':(82,70,62),'RUST_HEAVY':(104,54,30),'GLASS_AMBER':(255,180,80),'GLASS_FROST':(120,130,140),'STEEL_DARK':(40,40,44),'PLASTER_WHITE':(214,208,196),'UMBER_PEEL':(120,96,72),'BURNT_RUN':(70,36,28),'EMBER':(255,110,30),'MAGMA':(255,150,50),'HAZARD':(150,120,40),'SLAG':(40,34,32),'ASH':(58,54,52),'GRATE':(66,62,60),'LUGS_POOL':(48,44,42),'TREAD_PLATE':(78,72,68),'SLABS_BLACK_POOL':(24,24,27),'SLABS_DEEP_POOL':(66,60,54),'UMBER_TOP':(58,42,32),'JET_GONE':(44,42,42),'TEETH_GONE':(120,100,76),'UMBER_RUN':(72,50,36),'LAMP_TUBE':(255,250,240),'LAMP_WARM':(255,200,110),'LAMPLIGHT':(0,0,0)}
o=open('src/hull.rs','w')
o.write('// (taken out of mill_hall.rs)\n#![allow(dead_code, unused_imports)]\nuse glam::*;\nuse bloom_mill::dice::soft;\npub type State = u16;\npub const N: usize = 0; pub const E: usize = 1; pub const S: usize = 2; pub const W: usize = 3;\npub mod shape { pub const PLATE: u16 = 22; pub const STAIR: u16 = 3; pub const BEAM_X: u16 = 17; pub const BEAM_Z: u16 = 18; }\npub const fn st(id: u16, m: u16) -> u16 { id | m << 10 }\npub const AIR: u16 = 0;\nfn hash01(s: u64, p: &[i64]) -> f32 { let mut h = s ^ 0x9E37; for q in p { h = bloom_mill::dice::mix(h ^ *q as u64); } (h >> 40) as f32 / 16777216.0 }\n')
o.write('pub static COLOURS: &[[u8; 3]] = &[[0, 0, 0],\n')
for n in names:
    if n=='AIR': continue
    o.write('    [%d, %d, %d], // %s\n'%(*col.get(n,(128,0,128)),n))
    if n not in col: print('no colour for',n)
o.write('];\n')
k=1
for n in names:
    if n=='AIR': continue
    o.write(f'pub const {n}: u16 = {k};\n'); k+=1
o.write(body.replace('#[rustfmt::skip]','').replace('\nconst BELLS','\npub const BELLS')); o.write(stands.replace('#[rustfmt::skip]','').replace('const STANDS','pub const STANDS').replace('fn stands_in','pub fn stands_in'))
o.close()
