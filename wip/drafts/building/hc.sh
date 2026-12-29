#!/bin/sh
# hc.sh view|check|courses|maps..: a small program against the ready-made core. The router and the plan are compiled in with whoever lays the ways, so that nobody has to wait for the machines;
# and the furniture that the ready-made core does not have yet is stood in for by something of the same size
cd /tmp/claude-0/s/988394540130/scratchpad/mill/building
D=b_$1; mkdir -p $D && rm -rf $D/* && cp -r mill mill.rs $1.rs mine/lay.rs $D/ && cp /home/user/RustandBloom/rust/crates/bloom_mill/src/plan.rs $D/plan.rs
sed -i 's/^use bloom_mill::{lay, plan};/use crate::{lay, plan};/; s/^use bloom_mill::lay::/use crate::lay::/; s/^use bloom_mill::line::Hold;/use crate::Hold;/' $D/mill/course.rs $D/mill/cut.rs
sed -i 's/p::WORKS_DESK/p::KNEEHOLE/; s/p::PEG_FRAME/p::ARM_RACK/; s/p::BELONGINGS/p::GOODS/g; s/p::PRICE_LIST/p::PLAQUE/; s/crate::world::goods::mill::PEGS/crate::PEGS/' $D/mill/inside.rs
sed -i "s/^use crate::station;/use bloom_mill::station;/" $D/plan.rs
sed -i 's/bloom_mill::plan::/crate::plan::/g' $D/$1.rs
sed -i 's/^mod mill;/mod mill; mod lay; mod plan; mod flow { pub use bloom_mill::flow::*; }\npub const PEGS: [[f32; 3]; 14] = { let mut v = [[0.0; 3]; 14]; let mut i = 0; while i < 14 { v[i] = [28.2 - 9.4 * (i % 7) as f32, if i < 7 { 72.0 } else { 36.0 }, -4.2]; i += 1; } v };\nuse crate::noise as _;\npub use bloom_core::life;/' $D/$1.rs
[ $1 = view ] && sed -i 's/^use crate::Hold;/use bloom_mill::line::Hold;/' $D/mill/cut.rs ||  printf '#[derive(Clone, Copy, Debug, PartialEq)] pub struct Hold { pub s: f32, pub at: glam::Vec3, pub bend: glam::Vec3 }\n' >> $D/$1.rs
nice -n 5 rustc --edition 2021 -A warnings -C opt-level=${OPT:-3} -C codegen-units=8 $D/$1.rs -o $1.new --extern bloom_core=deps/libbloom_core-66413e34ca8e0548.rlib --extern glam=deps/libglam-e2a16a1d55371eae.rlib --extern bloom_mill=deps/libbloom_mill.rlib --extern parking_lot=deps/libparking_lot-45b30a7288486c59.rlib --extern rustc_hash=$(ls deps/librustc_hash-*.rlib | head -1) -L dependency=deps && mv -f $1.new $1
