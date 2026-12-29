R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
p=R+'rust/crates/bloom_core/src/life/mill/routes.rs'; s=open(p).read()
a='''                self.into_the_store(l, Cargo { docket: Docket { lot, ..d }, it });
                continue;
'''
assert a in s
s=s.replace(a,'''                self.is_up_in_the_store(l, Cargo { docket: Docket { lot, ..d }, it });
                continue;
''',1)
open(p,'w').write(s)
