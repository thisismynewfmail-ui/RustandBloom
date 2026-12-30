# the painter of parts out of the core, for the lab: his easel and the two functions, and the outline
S='/tmp/claude-0/s/988394540130/scratchpad'
W=S+'/riders/tree/rust/crates/bloom_core/src/world/'
t=open(W+'parts.rs').read(); u=open(W+'things.rs').read()
a=t.index('/// How it is turned in a picture'); b=t.index('\n}\n',t.index('pub fn drawn(q: &Loose'))+3
i=u.index('pub fn outline('); j=u.index('\n}\n',i)+3
open(S+'/riders/lab/src/parts_lab.rs','w').write('use crate::body::mesh::Surf;\nuse crate::color::Canvas;\nuse crate::droid::form::Loose;\nuse glam::{Mat3, Vec2, Vec3};\n'+t[a:b]+u[i:j])
p=S+'/riders/lab/src/lib.rs'; l=open(p).read()
if 'parts_lab' not in l: l=l.replace('pub mod civ {','#[path = "parts_lab.rs"]\npub mod painter;\n\npub mod civ {',1); open(p,'w').write(l)
