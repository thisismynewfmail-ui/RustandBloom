//! What a press does to a corner is worked out twice: here, for whoever has been through it, and on the card, for whoever is in it. This reads what the
//! card is told (`godot/shaders/pressed.gdshaderinc`), works it out as the card would, and holds the two together, corner for corner.
//!
//! It knows as much of that language as is spoken there: numbers, three and four of them at a time, `if`, `for`, `? :`, functions.

use bloom_mill::dice::Dice;
use bloom_mill::squash::{Far, Press, KNOTS};
use glam::Vec3;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
enum T { Word(String), Num(f32, bool), Sign(&'static str) }
fn cut(s: &str) -> Vec<T> {
    const SIGNS: [&str; 32] = ["++", "--", "+=", "-=", "*=", "/=", "<=", ">=", "==", "!=", "&&", "||", "+", "-", "*", "/", "%", "<", ">", "=", "!", "?", ":", ";", ",", "(", ")", "{", "}", "[", "]", "."];
    let s: String = s.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut out) = (0, vec![]);
    while i < c.len() {
        if c[i].is_whitespace() { i += 1; continue; }
        if c[i].is_ascii_digit() {
            let from = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' || c[i] == 'e' || c[i] == '-' && c[i - 1] == 'e') { i += 1; }
            let w: String = c[from..i].iter().collect();
            out.push(T::Num(w.parse().expect("a number"), !w.contains(['.', 'e'])));
            continue;
        }
        if c[i].is_alphabetic() || c[i] == '_' {
            let from = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1; }
            out.push(T::Word(c[from..i].iter().collect()));
            continue;
        }
        let rest: String = c[i..c.len().min(i + 2)].iter().collect();
        let q = SIGNS.iter().find(|q| rest.starts_with(**q)).unwrap_or_else(|| panic!("what is {:?}?", c[i]));
        out.push(T::Sign(q));
        i += q.len();
    }
    out
}

/// So many numbers together; one that counts; or whether something is so.
#[derive(Clone, Debug, PartialEq)]
enum V { F(Vec<f32>), I(i32), B(bool), Many(Vec<V>) }
impl V {
    fn f(&self) -> Vec<f32> { match self { V::F(v) => v.clone(), V::I(i) => vec![*i as f32], _ => panic!("not a number: {self:?}") } }
    fn one(&self) -> f32 { self.f()[0] }
}
#[derive(Clone, Debug)]
enum E { Is(V), Name(String), Of(Box<E>, String), At(Box<E>, Box<E>), Call(String, Vec<E>), Un(&'static str, Box<E>), Bin(&'static str, Box<E>, Box<E>), Or(Box<E>, Box<E>, Box<E>) }
#[derive(Clone, Debug)]
enum S { Let(String, String, Option<E>), Set(E, &'static str, E), If(E, Vec<S>, Vec<S>), Back(E) }
#[derive(Clone, Debug)]
struct Fun { args: Vec<(String, String)>, body: Vec<S> }

const KINDS: [&str; 8] = ["float", "int", "bool", "vec2", "vec3", "vec4", "mat4", "sampler2D"];
struct Read { t: Vec<T>, i: usize }
impl Read {
    fn is(&self, s: &str) -> bool { matches!(self.t.get(self.i), Some(T::Sign(q)) if *q == s) || matches!(self.t.get(self.i), Some(T::Word(q)) if q == s) }
    fn eat(&mut self, s: &str) -> bool { let k = self.is(s); self.i += k as usize; k }
    fn must(&mut self, s: &str) { assert!(self.eat(s), "{s} was wanted, and there is {:?} after {:?}", self.t.get(self.i), &self.t[self.i.saturating_sub(12)..self.i]); }
    fn word(&mut self) -> String { let Some(T::Word(w)) = self.t.get(self.i).cloned() else { panic!("a word was wanted, and there is {:?}", self.t.get(self.i)) }; self.i += 1; w }
    fn kind(&self) -> bool { matches!(self.t.get(self.i), Some(T::Word(w)) if KINDS.contains(&w.as_str())) }
    fn all(&mut self) -> E {
        let a = self.pair(0);
        if self.eat("?") { let b = self.all(); self.must(":"); let c = self.all(); return E::Or(a.into(), b.into(), c.into()); }
        a
    }
    fn pair(&mut self, level: usize) -> E {
        const L: [&[&str]; 6] = [&["||"], &["&&"], &["==", "!="], &["<=", ">=", "<", ">"], &["+", "-"], &["*", "/", "%"]];
        if level == L.len() { return self.un(); }
        let mut a = self.pair(level + 1);
        while let Some(q) = L[level].iter().find(|q| self.is(q)) { self.i += 1; let b = self.pair(level + 1); a = E::Bin(q, a.into(), b.into()); }
        a
    }
    fn un(&mut self) -> E {
        if self.eat("-") { return E::Un("-", self.un().into()); }
        if self.eat("!") { return E::Un("!", self.un().into()); }
        let mut a = match self.t[self.i].clone() {
            T::Num(v, whole) => { self.i += 1; E::Is(if whole { V::I(v as i32) } else { V::F(vec![v]) }) }
            T::Sign("(") => { self.i += 1; let e = self.all(); self.must(")"); e }
            _ => {
                let w = self.word();
                if self.eat("(") {
                    let mut v = vec![];
                    while !self.eat(")") { v.push(self.all()); self.eat(","); }
                    E::Call(w, v)
                } else { E::Name(w) }
            }
        };
        loop {
            if self.eat(".") { a = E::Of(a.into(), self.word()); } else if self.eat("[") { let i = self.all(); self.must("]"); a = E::At(a.into(), i.into()); } else { return a; }
        }
    }
    fn block(&mut self) -> Vec<S> {
        if !self.eat("{") { return self.say(); }
        let mut v = vec![];
        while !self.eat("}") { v.extend(self.say()); }
        v
    }
    fn say(&mut self) -> Vec<S> {
        if self.eat("if") {
            self.must("(");
            let c = self.all();
            self.must(")");
            let a = self.block();
            let b = if self.eat("else") { self.block() } else { vec![] };
            return vec![S::If(c, a, b)];
        }
        if self.eat("return") { let e = self.all(); self.must(";"); return vec![S::Back(e)]; }
        let mut out = vec![];
        if self.kind() {
            let k = self.word();
            loop { let n = self.word(); let e = self.eat("=").then(|| self.all()); out.push(S::Let(k.clone(), n, e)); if !self.eat(",") { break; } }
        } else {
            let to = self.un();
            let q = ["=", "+=", "-=", "*=", "/="].into_iter().find(|q| self.is(q)).unwrap_or_else(|| panic!("what is done with {to:?}?"));
            self.i += 1;
            out.push(S::Set(to, q, self.all()));
        }
        self.must(";");
        out
    }
}

struct Card { funs: HashMap<String, Fun>, known: HashMap<String, V> }
type Here = HashMap<String, V>;
fn each(a: &V, b: &V, f: impl Fn(f32, f32) -> f32) -> V {
    let (a, b) = (a.f(), b.f());
    let n = a.len().max(b.len());
    assert!(a.len() == b.len() || a.len() == 1 || b.len() == 1, "{} with {}", a.len(), b.len());
    V::F((0..n).map(|i| f(a[i % a.len()], b[i % b.len()])).collect())
}
impl Card {
    /// Everything up to the mark at which the twin ends.
    fn of(text: &str) -> Card {
        let mut r = Read { t: cut(text), i: 0 };
        let mut c = Card { funs: HashMap::new(), known: HashMap::new() };
        while r.i < r.t.len() {
            if r.eat("uniform") { while !r.eat(";") { r.i += 1; } continue; }
            if r.eat("const") {
                r.word();
                let n = r.word();
                r.must("=");
                let v = c.reckon(&r.all(), &mut Here::new());
                r.must(";");
                c.known.insert(n, v);
                continue;
            }
            r.word();
            let n = r.word();
            r.must("(");
            let mut args = vec![];
            while !r.eat(")") { let k = r.word(); args.push((k, r.word())); r.eat(","); }
            let body = r.block();
            c.funs.insert(n, Fun { args, body });
        }
        c
    }
    fn call(&self, n: &str, v: Vec<V>) -> V {
        let f = &self.funs[n];
        assert_eq!(f.args.len(), v.len(), "{n}");
        let mut here: Here = f.args.iter().zip(v).map(|((k, n), v)| (n.clone(), Self::into(k, v))).collect();
        self.run(&f.body, &mut here).unwrap_or_else(|| panic!("{n} says nothing"))
    }
    fn into(kind: &str, v: V) -> V {
        match (kind, &v) { ("float", V::I(i)) => V::F(vec![*i as f32]), ("int", V::F(f)) => panic!("{f:?} is not a whole number"), _ => v }
    }
    fn run(&self, s: &[S], here: &mut Here) -> Option<V> {
        for s in s {
            match s {
                S::Let(k, n, e) => { let v = e.as_ref().map(|e| self.reckon(e, here)).unwrap_or(V::F(vec![0.0; 4])); here.insert(n.clone(), Self::into(k, v)); }
                S::Set(to, q, e) => {
                    let b = self.reckon(e, here);
                    let E::Name(n) = to else { panic!("only whole things are set there") };
                    let a = here[n].clone();
                    here.insert(n.clone(), match *q { "=" => b, "+=" => each(&a, &b, |a, b| a + b), "-=" => each(&a, &b, |a, b| a - b), "*=" => each(&a, &b, |a, b| a * b), _ => each(&a, &b, |a, b| a / b) });
                }
                S::If(c, a, b) => { let V::B(k) = self.reckon(c, here) else { panic!("is it so?") }; if let Some(v) = self.run(if k { a } else { b }, here) { return Some(v); } }
                S::Back(e) => return Some(self.reckon(e, here)),
            }
        }
        None
    }
    fn reckon(&self, e: &E, here: &mut Here) -> V {
        match e {
            E::Is(v) => v.clone(),
            E::Name(n) => here.get(n).or_else(|| self.known.get(n)).unwrap_or_else(|| panic!("who is {n}?")).clone(),
            E::Of(a, w) => { let v = self.reckon(a, here).f(); V::F(w.chars().map(|c| v["xyzw".find(c).expect("x, y, z or w")]).collect()) }
            E::At(a, i) => { let V::I(i) = self.reckon(i, here) else { panic!("which one?") }; match self.reckon(a, here) { V::Many(v) => v[i as usize].clone(), v => V::F(vec![v.f()[i as usize]]) } }
            E::Un("!", a) => { let V::B(k) = self.reckon(a, here) else { panic!() }; V::B(!k) }
            E::Un(_, a) => match self.reckon(a, here) { V::I(i) => V::I(-i), v => V::F(v.f().iter().map(|v| -v).collect()) },
            E::Or(c, a, b) => { let V::B(k) = self.reckon(c, here) else { panic!() }; self.reckon(if k { a } else { b }, here) }
            E::Bin(q, a, b) => {
                let a = self.reckon(a, here);
                if let ("||" | "&&", V::B(k)) = (*q, &a) { return if (*q == "||") == *k { V::B(*k) } else { self.reckon(b, here) }; }
                let b = self.reckon(b, here);
                if let (V::I(a), V::I(b)) = (&a, &b) { return match *q { "+" => V::I(a + b), "-" => V::I(a - b), "*" => V::I(a * b), "/" => V::I(a / b), "%" => V::I(a % b), "<" => V::B(a < b), "==" => V::B(a == b), _ => panic!("{q} of two whole numbers") }; }
                match *q { "+" => each(&a, &b, |a, b| a + b), "-" => each(&a, &b, |a, b| a - b), "*" => each(&a, &b, |a, b| a * b), "/" => each(&a, &b, |a, b| a / b), "<" => V::B(a.one() < b.one()), ">" => V::B(a.one() > b.one()), "<=" => V::B(a.one() <= b.one()), ">=" => V::B(a.one() >= b.one()), _ => panic!("{q}") }
            }
            E::Call(n, v) => {
                let v: Vec<V> = v.iter().map(|e| self.reckon(e, here)).collect();
                if self.funs.contains_key(n) { return self.call(n, v); }
                let all = |f: fn(f32) -> f32| V::F(v[0].f().into_iter().map(f).collect());
                match n.as_str() {
                    "abs" => all(f32::abs), "sin" => all(f32::sin), "exp" => all(f32::exp), "floor" => all(f32::floor), "sign" => all(|v| if v == 0.0 { 0.0 } else { v.signum() }),
                    "min" => each(&v[0], &v[1], f32::min), "max" => each(&v[0], &v[1], f32::max),
                    "clamp" => each(&each(&v[0], &v[1], f32::max), &v[2], f32::min),
                    "dot" => V::F(vec![v[0].f().iter().zip(v[1].f()).map(|(a, b)| a * b).sum()]),
                    "int" => V::I(v[0].one() as i32), "float" => V::F(vec![v[0].one()]),
                    "vec2" | "vec3" | "vec4" => { let k = n.as_bytes()[3] as usize - 48; let f: Vec<f32> = v.iter().flat_map(|v| v.f()).collect(); assert!(f.len() == k || f.len() == 1, "{n} of {}", f.len()); V::F(if f.len() == 1 { vec![f[0]; k] } else { f }) }
                    _ => panic!("{n} is not known here"),
                }
            }
        }
    }
    /// The numbers the game hands to the card (`NpcRig::press`).
    fn told(&mut self, p: &Press) {
        let v3 = |v: Vec3| V::F(v.to_array().to_vec());
        let e = &p.far.even;
        assert_eq!(KNOTS, 8);
        for (k, v) in [
            ("press_half", v3(p.far.half)), ("press_now", v3(p.now)), ("press_shut", v3(p.far.shut)), ("press_how", v3(Vec3::new(p.fill, p.heat, p.line))),
            ("press_nip", V::F(p.nip.map_or(vec![0.0; 4], |n| vec![n.0, n.1, 1.0, 0.0]))),
            ("press_even", V::Many((0..6).map(|i| V::F(e[i / 2][i % 2 * 4..][..4].to_vec())).collect())),
            ("press_wave", V::Many(p.waves().iter().map(|w| V::F(w.to_array().to_vec())).collect())),
        ] { self.known.insert(k.into(), v); }
    }
}

/// Shut, half shut, driven home, in jaws, running: wherever a corner of somebody goes here, it goes there on the card, to a tenth of a millimetre.
#[test]
fn the_card_does_the_same() {
    let file = std::env::var("PRESSED").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../godot/shaders/pressed.gdshaderinc").into());
    let text = std::fs::read_to_string(&file).expect("the shader stands beside the game");
    let mut card = Card::of(text.split("// ---- so far the twin").next().expect("the first half"));
    let mut d = Dice::new(11);
    for i in 0..120u64 {
        let half = Vec3::new(d.range(0.15, 0.9), d.range(0.2, 1.2), d.range(0.15, 0.9));
        let flat = d.chance(0.25);
        let shut = if flat { Vec3::new(9.0, 9.0, 0.0125) } else { Vec3::splat([0.125, 0.25, 0.375, 0.5][d.below(4)]) };
        let far = Far::weighed((0..60).map(|_| (Vec3::new(d.near(0.0, 0.6), d.near(0.1, 0.5), d.near(-0.1, 0.7)).clamp(Vec3::NEG_ONE, Vec3::ONE) * half, d.f()))).into(shut);
        let mut p = Press::on(&far, far.half.lerp(shut, d.f() * 1.05), if d.chance(0.6) { d.f() } else { 0.0 }, i);
        if d.chance(0.25) { p.nip = Some((d.range(-0.3, 0.3), d.range(0.2, 1.5))); }
        if d.chance(0.25) { (p.heat, p.line) = (d.f(), d.range(-1.0, 0.8) * p.now.y); }
        card.told(&p);
        for _ in 0..25 {
            let q = Vec3::new(d.range(-1.1, 1.1), d.range(-1.1, 1.1), d.range(-1.1, 1.1)) * far.half;
            let there = card.call("press_inside", vec![V::F(q.to_array().to_vec())]).f();
            let off = (Vec3::from_slice(&there) - p.inside(q)).abs().max_element();
            assert!(off < 1e-4, "{i}: {q} goes to {} here, and to {there:?} there; {p:?}", p.inside(q));
            let there = card.call("press_shape", vec![V::F(q.to_array().to_vec()), V::F(p.far.shut.to_array().to_vec()), V::F(vec![1.0])]).f();
            assert!((Vec3::from_slice(&there) - p.finally(q)).abs().max_element() < 1e-4);
        }
    }
}
