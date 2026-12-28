#!/bin/bash
# mach.sh: the tests of civ/own/machina.rs that look at every such house, on my drawing of the works only
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/house2
B=${B:-$S/copy/house}; H=${H:-hc}; python3 - $B <<'P'
import sys; BASE=sys.argv[1]
s=open(BASE+'/rust/crates/bloom_core/src/civ/own/machina.rs').read()
t=s[s.index('#[cfg(test)]\npub(super) mod tests') if '#[cfg(test)]\npub(super) mod tests' in s else s.index('#[cfg(test)]\n'):]
import re
want=['it_is_not_done_in_the_dark','every_bench_in_them_is_somebodys','every_room_can_be_walked_to','the_large_ones_fit_in','whoever_is_in_a_rack_was_set_down_first','nothing_floats_and_nothing_is_walled_in']
def fn(name):
    i=t.index('    fn '+name+'('); j=t.index('\n    }\n',i)+7; return t[i:j]
out='#[cfg(test)]\nmod mach {\nuse bloom_core::civ::own::machina::*; use crate::civ::own::machina::tests::lit; use crate::civ::plan::{build, Order, Plan}; use crate::civ::canvas::KEEP; use crate::civ::ways::Walk; use crate::civ::arch::ARCHES; use crate::world::block::*; use crate::world::props::{p, DEFS}; use crate::world::berths; use crate::life::space::prop_box; use bloom_core::civ::style::{KURO, METRO}; use bloom_core::life::person::Role; use bloom_core::life::folk::role_at; use std::collections::{BTreeSet, VecDeque};\n'
out+='const ALL: [u16; 2] = [299, 301];\n'
for n in ('order','some','name','held'): out+=fn(n).replace('take(40)','take(400)').replace('0..5u8','2..3u8').replace('0..3u64','0..1u64')
for n in want: out+='#[test]\n'+fn(n)
open('mach.rs','w').write('fn main() {}\n'+out+'}\n')
P
sed 's/if \[ $1 = tests \]; then cp root.rs $D\/main.rs; T=--test;/if [ $1 = mach ]; then cat root.rs mach.rs > $D\/main.rs; T=--test; elif [ $1 = tests ]; then cp root.rs $D\/main.rs; T=--test;/' $H.sh > hcm.sh; chmod +x hcm.sh; ./hcm.sh mach && ./${P:-}mach mach:: 2>&1
