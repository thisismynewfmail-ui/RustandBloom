"""A small copy of the crate: my five machines and what they lean on, so that it is made in a minute. Taken anew from the tree each time; my five are links to ../src."""
import os, re, shutil
R="/home/user/RustandBloom/rust/crates/bloom_mill"; HERE="/tmp/claude-0/s/988394540130/scratchpad/mill/racks/slim"; UP="/tmp/claude-0/s/988394540130/scratchpad/mill/racks"
MINE=["head_rack","head_frame","head_post","head_niche","head_heap"]
KEEP={"copyist","copyist_score","belt","cuber","cup","dock","over","hanger","idle","robin","plain","throat","undoer"}|set(MINE)
OUT={"ways","ride","works","plan","flow","toy","lay","shown"}
os.makedirs(f"{HERE}/src/station",exist_ok=True); os.makedirs(f"{HERE}/examples",exist_ok=True)
def put(path,text):
    if path.endswith(".rs"): text=text.split("\n#[cfg(test)]\nmod tests")[0]+"\n"
    p=f"{HERE}/{path}"
    if os.path.exists(p) and open(p).read()==text: return
    open(p,"w").write(text); print("new:",path)
for f in os.listdir(f"{R}/src"):
    if not f.endswith(".rs") or f[:-3] in OUT: continue
    t=open(f"{R}/src/{f}").read()
    if f=="lib.rs": t="\n".join(l for l in t.split("\n") if not any(l.strip()==f"pub mod {o};" for o in OUT))
    if f=="heard.rs": t=t.split("#[cfg(test)]")[0]
    if f=="line.rs" and "impl From<crate::flow::Kind> for Way {" in t:
        a=t.index("impl From<crate::flow::Kind> for Way {"); b=t.index("\n}\n",a)+3; t=t[:a]+t[b:]
    put(f"src/{f}",t)
for f in os.listdir(f"{R}/src/station"):
    if f[:-3] in KEEP and f[:-3] not in MINE:
        t="\n".join(l for l in open(f"{R}/src/station/{f}").read().split("\n") if not (re.match(r'\s*"\w+" => head_(\w+)::face',l) and re.search(r'(head_\w+)::face',l).group(1) not in KEEP))
        if f=="throat.rs" and '"again" if make.id == "frame"' not in t:
            t=t.replace("        // (what stands on the ticket under somebody: the old figure, until the new one is there)\n",'''        // (the drum beside a waking frame counts on when it goes dark, and not before)
        "again" if make.id == "frame" => if t < when(&|d| d == Deed::Quiet) { now.state = (now.state - [1.0, 10.0, 100.0][j.place.min(2) as usize]).max(0.0) },
        // (what stands on the ticket under somebody: the old figure, until the new one is there)
''')
        put(f"src/station/{f}",t)
out=[]
for l in open(f"{R}/src/station/mod.rs").read().split("\n"):
    m=re.match(r"pub mod (\w+);",l)
    if m and m.group(1) not in KEEP: continue
    m=re.search(r'"\w+" => Some\((\w+)::place',l)
    if m and m.group(1) not in KEEP: continue
    m=re.match(r'\s*\("\w+", (\w+)::LINES\),',l)
    if m and m.group(1) not in KEEP: continue
    if re.match(r"\s*\w+::MAKE,",l): l="    "+" ".join(f"{x}::MAKE," for x in re.findall(r"(\w+)::MAKE",l) if x in KEEP)
    out.append(l)
put("src/station/mod.rs","\n".join(out))
for s in MINE:
    p=f"{HERE}/src/station/{s}.rs"
    if not os.path.islink(p): os.symlink(f"{UP}/src/station/{s}.rs",p)
put("examples/mill.rs",open(f"{R}/examples/mill.rs").read())
for e in ("hides","times"):
    p=f"{HERE}/examples/{e}.rs"
    if not os.path.islink(p): os.symlink(f"{UP}/examples/{e}.rs",p)
for f in ("Cargo.toml","Cargo.lock"):
    if not os.path.exists(f"{HERE}/{f}") and os.path.exists(f"{UP}/{f}"): shutil.copy(f"{UP}/{f}",f"{HERE}/{f}")
