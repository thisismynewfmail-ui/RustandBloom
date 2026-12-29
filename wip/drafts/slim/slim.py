"""A cut-down copy of the crate: my three stations and what they lean on, so that it is made in a minute. Everything is taken anew from the tree each time; my three are links to ../moulds."""
import os, re, shutil, filecmp
R = "/home/user/RustandBloom/rust/crates/bloom_mill"
HERE = "/tmp/claude-0/s/988394540130/scratchpad/mill/slim"
MINE = "/tmp/claude-0/s/988394540130/scratchpad/mill/moulds/src/station"
KEEP = {"belt", "cuber", "cup", "dock", "over", "hanger", "idle", "robin", "book", "cast", "foundry", "plain", "stacker", "throat", "undoer", "copyist", "copyist_score"}
OUT = {"works", "plan", "toy", "lay", "shown"}
os.makedirs(f"{HERE}/src/station", exist_ok=True); os.makedirs(f"{HERE}/examples", exist_ok=True)
def put(path, text):
    p = f"{HERE}/{path}"
    if os.path.exists(p) and open(p).read() == text: return
    open(p, "w").write(text); print("new:", path)
for f in os.listdir(f"{R}/src"):
    if not f.endswith(".rs") or f[:-3] in OUT: continue
    t = open(f"{R}/src/{f}").read()
    if f == "lib.rs": t = "\n".join(l for l in t.split("\n") if not any(l.strip() == f"pub mod {o};" for o in OUT))
    if f == "heard.rs": t = t.split("#[cfg(test)]")[0]
    put(f"src/{f}", t)
for f in os.listdir(f"{R}/src/station"):
    if f[:-3] in KEEP and f[:-3] not in ("book", "cast", "stacker"): put(f"src/station/{f}", "\n".join(l for l in open(f"{R}/src/station/{f}").read().split("\n") if not re.match(r'\s*"\w+" => head_\w+::face', l)))
# whatever the shared places use of others is wanted too
t = open(f"{R}/src/station/mod.rs").read()
out = []
for l in t.split("\n"):
    m = re.match(r"pub mod (\w+);", l)
    if m and m.group(1) not in KEEP: continue
    m = re.search(r'"\w+" => Some\((\w+)::place', l)
    if m and m.group(1) not in KEEP: continue
    m = re.match(r'\s*\("\w+", (\w+)::LINES\),', l)
    if m and m.group(1) not in KEEP: continue
    if re.match(r"\s*\w+::MAKE,", l): l = "    " + " ".join(f"{x}::MAKE," for x in re.findall(r"(\w+)::MAKE", l) if x in KEEP)
    out.append(l)
put("src/station/mod.rs", "\n".join(out))
for s in ("book", "cast", "stacker"):
    p = f"{HERE}/src/station/{s}.rs"
    if not os.path.islink(p): os.symlink(f"{MINE}/{s}.rs", p)
for e in ("mill",): put(f"examples/{e}.rs", open(f"{R}/examples/{e}.rs").read())
if not os.path.islink(f"{HERE}/examples/cues.rs"): os.symlink("/tmp/claude-0/s/988394540130/scratchpad/mill/moulds/examples/cues.rs", f"{HERE}/examples/cues.rs")
if not os.path.exists(f"{HERE}/Cargo.toml"): shutil.copy("/tmp/claude-0/s/988394540130/scratchpad/mill/moulds/Cargo.toml", f"{HERE}/Cargo.toml")
if not os.path.exists(f"{HERE}/Cargo.lock") and os.path.exists("/tmp/claude-0/s/988394540130/scratchpad/mill/moulds/Cargo.lock"): shutil.copy("/tmp/claude-0/s/988394540130/scratchpad/mill/moulds/Cargo.lock", f"{HERE}/Cargo.lock")
