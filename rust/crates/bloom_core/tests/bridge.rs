//! The scripts, held against the library they call. A script that asks for something the library does not have stops the whole
//! game, and only when it gets there; so it is looked for here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn top() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().expect("the repository")
}
fn files(d: &str, ext: &str) -> Vec<(String, String)> {
    fn walk(d: &Path, ext: &str, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { walk(&p, ext, out) } else if p.extension().is_some_and(|x| x == ext) { out.push(p) }
        }
    }
    let mut v = vec![];
    walk(&top().join(d), ext, &mut v);
    v.sort();
    v.into_iter().map(|p| (p.strip_prefix(top()).expect("under it").to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&p).expect("readable"))).collect()
}
fn word(s: &str) -> &str {
    &s[..s.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(s.len())]
}

/// Every function the library offers, by the type that offers it, with how many things it wants to be told.
fn offered() -> BTreeMap<String, BTreeSet<(String, usize)>> {
    let mut all: BTreeMap<String, BTreeSet<(String, usize)>> = BTreeMap::new();
    for (_, t) in files("rust/crates/bloom_godot/src", "rs") {
        let mut who = String::new();
        let mut next = false;
        for l in t.lines().map(str::trim) {
            if let Some(r) = l.strip_prefix("impl ") {
                who = word(r.rsplit(" for ").next().unwrap_or(r)).to_string();
            } else if l.starts_with("#[func") {
                next = true;
            } else if let Some(i) = l.find("fn ").filter(|_| next && !l.starts_with("//")) {
                let r = &l[i + 3..];
                let name = word(r).to_string();
                let inside = &r[r.find('(').expect("a function") + 1..];
                let mut deep = 0;
                let mut n = 0;
                let mut any = false;
                for c in inside.chars() {
                    match c {
                        '(' | '<' | '[' => deep += 1,
                        ')' if deep == 0 => break,
                        ')' | '>' | ']' => deep -= 1,
                        ':' if deep == 0 => any = true,
                        ',' if deep == 0 => { n += any as usize; any = false }
                        _ => {}
                    }
                }
                all.entry(who.clone()).or_default().insert((name, n + any as usize));
                next = false;
            }
        }
    }
    all
}

/// What a script may ask of the world because it is a node like any other.
const NODE: &[&str] = &["queue_free", "is_queued_for_deletion", "add_child", "remove_child", "get_instance_id", "has_method", "get", "set", "call", "is_inside_tree", "get_world_3d", "get_viewport", "show", "hide", "get_node", "find_child", "get_children", "connect", "new"];

#[test]
fn whatever_the_scripts_ask_for_is_there() {
    let all = offered();
    let world: BTreeSet<&str> = all["BloomWorld"].iter().map(|f| f.0.as_str()).collect();
    assert!(world.len() > 150, "only {} functions found", world.len());
    let mut wrong = vec![];
    let mut asked = 0;
    for (path, t) in files("godot/scripts", "gd") {
        for (n, l) in t.lines().enumerate().filter(|l| !l.1.trim_start().starts_with('#')) {
            for (who, at) in [("world.", "BloomWorld"), ("BloomWorld.", "BloomWorld"), ("BloomArt.", "BloomArt"), ("BloomTerrain.", "BloomTerrain")] {
                let mut from = 0;
                while let Some(i) = l[from..].find(who).map(|i| i + from) {
                    from = i + who.len();
                    // (only the thing of that name, and only what is called)
                    let before = l[..i].chars().next_back();
                    let name = word(&l[from..]);
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') || name.is_empty() || !l[from + name.len()..].starts_with('(') {
                        continue;
                    }
                    asked += 1;
                    if !NODE.contains(&name) && !all[at].iter().any(|f| f.0 == name) {
                        wrong.push(format!("{path}:{}: {who}{name}()", n + 1));
                    }
                }
            }
        }
    }
    assert!(asked > 250, "only {asked} questions found");
    assert!(wrong.is_empty(), "the library has nothing of the kind:\n  {}", wrong.join("\n  "));
}

/// Scripts and library carry the same mark, and the mark changes with what the library offers: `run_linux.sh` and `run_windows.bat`
/// look for it before they start anything.
#[test]
fn they_belong_together() {
    let mut h = 0xcbf29ce484222325u64;
    for (who, fs) in offered() {
        for (f, n) in fs {
            for b in format!("{who}.{f}/{n};").bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
    }
    let mark = format!("bloom-bridge-{:08x}", (h ^ h >> 32) as u32);
    for p in ["rust/crates/bloom_godot/src/lib.rs", "godot/scripts/game.gd"] {
        let t = std::fs::read_to_string(top().join(p)).expect("readable");
        let had = t.find("bloom-bridge-").map(|i| &t[i..i + mark.len()]).unwrap_or("none");
        assert_eq!(had, mark, "what the library offers has changed: write {mark} into {p}, and build the libraries again before you hand them out");
    }
}
