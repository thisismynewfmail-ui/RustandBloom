import sys
for p in sys.argv[1:]:
    s=open(p).read()
    i=s.find("#[cfg(test)]\nmod tests {")
    if i>=0: s=s[:i]
    if p.endswith("ways.rs"): s=s.replace("pub(super)","pub").replace("    #[cfg(test)]\n    pub fn falls","    pub fn falls")
    open(p,"w").write(s)
