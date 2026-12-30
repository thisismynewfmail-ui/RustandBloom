p='/tmp/claude-0/s/988394540130/scratchpad/pages_lab/examples/wares.rs'; t=open(p).read()
t=t.replace('p.lash(100.0)','p.lash(210.0)').replace('n as f32 * 100.0 / 14.0','n as f32 * 210.0 / 14.0').replace('.sin() * 4.0','.sin() * 7.0')
t=t.replace('''        cells = Class::ALL''','''        let armed = !matches!(k.split('?').next().unwrap(), "lodestar" | "valuer" | "backbone" | "shellback" | "whip");
        cells = Class::ALL''',1).replace('''book::sold(c).map(move |(i, _)|''','''book::sold(c).filter(move |(_, m)| !armed || m.arms).map(move |(i, _)|''',1)
t=t.replace('struct Easel { w: i32, h: i32,','struct Easel { w: i32,').replace('Easel { w, h, px,','Easel { w, px,')
# vertex colours count as they do in the game
t=t.replace('''        let uv = [0, 1, 2].map(|i| Vec2::from(l.body.uv[t[i] as usize]));''','''        let uv = [0, 1, 2].map(|i| Vec2::from(l.body.uv[t[i] as usize]));
        let tint = l.body.col.get(t[0] as usize).map_or([1.0; 3], |c| [0, 1, 2].map(|k| c[k] as f32 / 255.0));''',1)
t=t.replace('(c[k] as f32 * g).min(255.0)','(c[k] as f32 * g * tint[k]).min(255.0)',1)
open(p,'w').write(t)
