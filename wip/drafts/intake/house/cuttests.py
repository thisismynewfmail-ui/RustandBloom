import sys
for p in sys.argv[1:]:
    s=open(p).read()
    i=s.find("#[cfg(test)]\nmod tests {")
    if i>=0: s=s[:i]
    if p.endswith("ways.rs"): s=s.replace("pub(super)","pub").replace("    #[cfg(test)]\n    pub fn falls","    pub fn falls").replace("    start: Vec<u32>,\n    v: Vec<Span>,\n    seen: Vec<bool>,","    pub start: Vec<u32>,\n    pub v: Vec<Span>,\n    pub seen: Vec<bool>,").replace("    fn at(&self, x: i32, z: i32)","    pub fn at(&self, x: i32, z: i32)")
    open(p,"w").write(s)
