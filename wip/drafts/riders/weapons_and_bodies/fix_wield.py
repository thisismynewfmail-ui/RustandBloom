# the one thing that is missing (the gate, 01:00): a match in the tests of life/wield.rs that does not know yet that somebody can say no
import sys
p=sys.argv[1]+'/rust/crates/bloom_core/src/life/wield.rs'; t=open(p).read()
a="""                        Pull::Jam => assert!(w.unjam(0.5)),
                        Pull::Not => {}
"""
assert t.count(a)==1
open(p,'w').write(t.replace(a,a.replace("Pull::Not => {}","Pull::Not | Pull::Wont => {}")))
