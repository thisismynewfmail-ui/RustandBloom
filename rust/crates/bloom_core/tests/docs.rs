//! The documentation, held against the code. See `docs/WRITING_DOCS.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn top() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().expect("the repository")
}
fn walk(d: &Path, ext: &[&str], out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            if !matches!(p.file_name().and_then(|n| n.to_str()), Some("target" | ".godot" | ".git")) {
                walk(&p, ext, out);
            }
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| ext.contains(&x)) {
            out.push(p);
        }
    }
}
/// Every page, by its path under the top of the repository.
fn pages() -> BTreeMap<String, String> {
    let mut v = vec![];
    walk(&top().join("docs"), &["md"], &mut v);
    v.into_iter().map(|p| (p.strip_prefix(top()).expect("under it").to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&p).expect("a page"))).collect()
}
/// What stands between single backticks, outside of blocks of code.
fn code(t: &str) -> Vec<String> {
    let mut v = vec![];
    let mut block = false;
    for l in t.lines() {
        if l.trim_start().starts_with("```") {
            block = !block;
            continue;
        }
        if !block {
            v.extend(l.split('`').skip(1).step_by(2).map(str::to_string));
        }
    }
    v
}
/// A file as a page may name it: from the top, or from where the core or the bridge begins.
fn found(name: &str) -> Option<PathBuf> {
    let t = top();
    [t.join(name), t.join("rust/crates/bloom_core/src").join(name), t.join("rust/crates").join(name), t.join("rust/crates/bloom_godot/src").join(name), t.join("rust/crates/bloom_core").join(name), t.join("rust").join(name)].into_iter().find(|p| p.exists())
}

#[test]
fn docs_name_every_file_there_is() {
    let all: BTreeSet<PathBuf> = pages().values().flat_map(|t| code(t)).filter(|c| c.ends_with(".rs")).filter_map(|c| found(&c)).filter_map(|p| p.canonicalize().ok()).collect();
    let mut v = vec![];
    for d in ["rust/crates/bloom_core/src", "rust/crates/bloom_godot/src"] {
        walk(&top().join(d), &["rs"], &mut v);
    }
    let lost: Vec<String> = v.iter().filter(|p| !all.contains(*p)).map(|p| p.strip_prefix(top()).expect("under it").display().to_string()).collect();
    assert!(lost.is_empty(), "no page says what these are for. Give each a page, or a place on one (docs/WRITING_DOCS.md):\n  {}", lost.join("\n  "));
}

#[test]
fn docs_name_only_what_there_is() {
    // every word in the source, to hold the names of functions and types against
    let mut v = vec![];
    for d in ["rust/crates", "godot/scripts", "godot/shaders", "tools"] {
        walk(&top().join(d), &["rs", "gd", "gdshader", "gdshaderinc", "py", "sh"], &mut v);
    }
    let mut words: BTreeSet<String> = BTreeSet::new();
    for p in &v {
        if p.ends_with("tests/docs.rs") {
            continue;
        }
        let t = std::fs::read_to_string(p).unwrap_or_default();
        words.extend(t.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| w.len() > 1).map(str::to_string));
    }
    let mut bad = vec![];
    for (page, t) in pages() {
        // the page about writing pages is full of examples
        if page.ends_with("WRITING_DOCS.md") {
            continue;
        }
        for c in code(&t) {
            let c = c.trim();
            let ext = c.rsplit('.').next().unwrap_or("");
            if c.contains('/') && !c.contains(' ') && !c.contains(['<', '*', ':', '(']) || ["rs", "gd", "gdshader", "py", "sh", "bin", "lz4", "json"].contains(&ext) && !c.contains(' ') {
                let made = ["world.json", "history.json", "society.json", "economy.json", "land.bin", "towns.lz4", "weather.lz4", "config.json", "mind.json", "memories.json", "life/post.rs", "docs/systems/post.md"];
                if !made.contains(&c) && found(c).is_none() && found(c.trim_end_matches('/')).is_none() {
                    bad.push(format!("{page}: there is no `{c}`"));
                }
                continue;
            }
            // `Type::function(args)`, `name`, `table!`: is there such a word anywhere?
            let head = c.split(['(', '!', ' ', '{', '<', ';', '=', '[', ',']).next().unwrap_or("");
            let last = head.split("::").last().unwrap_or("").rsplit('.').next().unwrap_or("");
            let name = last.len() > 2 && last.chars().all(|c| c.is_alphanumeric() || c == '_') && !last.chars().next().is_some_and(|c| c.is_ascii_digit());
            if name && !words.contains(last) {
                bad.push(format!("{page}: nothing is called `{last}` any more (in `{c}`)"));
            }
        }
    }
    assert!(bad.is_empty(), "\n  {}\n", bad.join("\n  "));
}

#[test]
fn docs_can_all_be_reached() {
    let all = pages();
    let mut seen = BTreeSet::new();
    let mut next = vec!["docs/README.md".to_string()];
    let mut bad = vec![];
    while let Some(p) = next.pop() {
        if !seen.insert(p.clone()) {
            continue;
        }
        let Some(t) = all.get(&p) else { continue };
        let dir = Path::new(&p).parent().expect("a folder").to_path_buf();
        for l in t.split("](").skip(1).filter_map(|s| s.split(')').next()) {
            if l.starts_with("http") || l.starts_with('#') {
                continue;
            }
            let to = top().join(&dir).join(l.split('#').next().unwrap_or(l));
            match to.canonicalize() {
                Ok(q) => next.push(q.strip_prefix(top()).expect("inside").to_string_lossy().replace('\\', "/")),
                Err(_) => bad.push(format!("{p} points to {l}, and there is nothing there")),
            }
        }
    }
    let lost: Vec<&String> = all.keys().filter(|p| !seen.contains(*p)).collect();
    assert!(bad.is_empty() && lost.is_empty(), "{bad:?}\nno way to these from docs/README.md: {lost:?}");
}
