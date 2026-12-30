# Takes the sounds out of my copy and leaves out their tests: a small thing to build.
import re, os, shutil, sys
S='/tmp/claude-0/s/988394540130/scratchpad'
R=(sys.argv[1] if len(sys.argv)>1 else S+'/copy/proving')+'/rust/crates/bloom_core/src'
O=S+'/proving/ear/src'
def cut(t):
    return re.sub(r'#\[cfg\(test\)\]\n(pub |pub\(crate\) )?mod tests( \{.*\Z|;\n)','',t,flags=re.S)
def put(p,t):
    os.makedirs(os.path.dirname(O+'/'+p),exist_ok=True)
    if not os.path.exists(O+'/'+p) or open(O+'/'+p).read()!=t: open(O+'/'+p,'w').write(t)
put('rng.rs',open(R+'/rng.rs').read())
t=cut(open(R+'/sound.rs').read()).replace('pub mod great;\n','')
put('sound.rs',t)
for f in ['arms.rs','voices.rs','arms/iron.rs','arms/mill.rs','arms/mill/air.rs','arms/mill/bench.rs','arms/mill/going.rs','arms/mill/once.rs']:
    put('sound/'+f,cut(open(R+'/sound/'+f).read()))
put('lib.rs',open(S+'/mill/sound/bench/src/lib.rs').read())
m=open(R+'/sound/arms/mill.rs').read()
i,j=m.index('    /// What an ear makes of a sound:'),m.index('    /// With closed eyes: no two that are called something else')
put('main.rs','''#![allow(dead_code)]
// Which of what goes on (and of what is heard once) is most like which: ear [names to tell of..]
use ear::sound::arms::{mill::{ONCE, ON}, *};
use ear::sound::RATE;
use std::f32::consts::PI;
fn made(n: &str, take: u32) -> Vec<i16> { ear::sound::arms::make(n, take).unwrap_or_else(|| panic!("nobody has made {n}")) }
'''+re.sub(r'^    ','',m[i:j],flags=re.M)+'''
fn share(v: &[i16], lo: f32, hi: f32) -> f32 {
    let p = print_of(v, RATE);
    let sum = |a: f32, b: f32| p.iter().map(|q| (0..20).filter(|k| (a..b).contains(&(55.0 * 1.335f32.powi(*k as i32)))).map(|k| if q[k] > 0.0 { 10f32.powf(q[k] * 4.5) } else { 0.0 }).sum::<f32>()).sum::<f32>();
    sum(lo, hi) / sum(20.0, 20000.0)
}
fn main() {
    let of: Vec<String> = std::env::args().skip(1).collect();
    let mean = |p: &[[f32; 20]]| { let mut m = [0.0f32; 40]; for q in p { for k in 0..20 { m[k] += q[k] / p.len() as f32; } } for w in p.windows(2) { for k in 0..20 { m[20 + k] += (w[1][k] - w[0][k]).abs() * 4.0 / p.len() as f32; } } m };
    let v: Vec<(&str, [f32; 40])> = ON.iter().map(|w| (*w, mean(&print_of(&made(&format!("arm.on.mill.{w}"), 1), RATE)))).collect();
    let mut near = vec![];
    for (i, (n, a)) in v.iter().enumerate() { for (m, b) in &v[i + 1..] { near.push((a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / 40.0, *n, *m)); } }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("the most alike of what goes on: {:?}", &near[..10]);
    for w in &of {
        println!("{w}: {:?}", near.iter().filter(|q| q.1 == w || q.2 == w).take(5).collect::<Vec<_>>());
        let s = made(&format!("arm.on.mill.{w}"), 1);
        println!("   {:.1} s, at most {}, of it a voice's height {:.2}", s.len() as f32 / RATE, s.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0), share(&s, 800.0, 3900.0));
        // (where it comes round again: no step, no hole, no hump)
        let l = s.len();
        let at = |i: usize| s[i % l] as f32;
        let bend = |i: usize| (at(i + 2) - 2.0 * at(i + 1) + at(i)).abs();
        let most = (0..l - 2).map(bend).fold(0.0f32, f32::max);
        let here = bend(l - 2).max(bend(l - 1));
        let w = 640;
        let loud = |a: usize| ((0..w).map(|i| at(a + i).powi(2)).sum::<f32>() / w as f32).sqrt();
        let all: Vec<f32> = (0..l / 160).map(|k| loud(k * 160)).collect();
        let (lo, hi) = all.iter().fold((f32::MAX, 0.0f32), |b, x| (b.0.min(*x), b.1.max(*x)));
        let q = loud(l - w / 2);
        println!("   the seam: {} ({here:.0} of {most:.0}; {q:.0} between {lo:.0} and {hi:.0})", if here <= most * 1.25 + 2.0 && q >= lo * 0.7 - 1.0 && q <= hi * 1.2 + 1.0 { "none" } else { "ONE HEARS IT" });
    }
    let _ = ONCE;
}
''')
