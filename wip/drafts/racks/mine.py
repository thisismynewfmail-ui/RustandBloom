#!/usr/bin/env python3
# my machines in the table, as long as they are not in the tree's own
P='/tmp/claude-0/s/988394540130/scratchpad/mill/racks/src/station/mod.rs'
import os
s=open(P).read()
for m in ['head_rack','head_frame','head_post','head_niche','head_heap']:
    if not os.path.exists(P.replace('mod.rs',m+'.rs')): continue
    if f'pub mod {m};' not in s: s=s.replace('pub mod hanger;',f'pub mod hanger;\npub mod {m};',1)
    if m!='throat' and f'{m}::MAKE' not in s: s=s.replace('pub const ALL: &[Make] = &[',f'pub const ALL: &[Make] = &[{m}::MAKE, ',1)
open(P,'w').write(s)
