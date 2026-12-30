#!/bin/sh
# lab_all.sh: everything as it is in the tree now with my own newest, as one program that tests and draws: labtest pressed | SEE="built out.png who=nan:0" labtest --ignored --nocapture show_it
cd /tmp/claude-0/s/988394540130/scratchpad/mill/pressed/core || exit 1
./fresh.sh
grep -q "extern crate self as lab" src/lab.rs || printf 'extern crate self as lab;\n#[cfg(test)]\nmod see;\n' >> src/lab.rs
sed -e 's/std::env::args()/format!("see {}", std::env::var("SEE").unwrap_or_default()).split_whitespace().map(|s| s.to_string()).collect::<Vec<_>>().into_iter()/' -e 's/^fn main() {/#[test]\n#[ignore]\nfn show_it() {/' see.rs > src/see.rs
cp view.rs src/view.rs
mv -f labtest labtest.old 2>/dev/null
INC=inc3 ./lab.sh --test -o labtest
