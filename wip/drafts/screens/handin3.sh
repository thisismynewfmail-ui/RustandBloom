#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/mill/screens/handin3.log
W="What one sells as a block is paid for as a block; whoever still stands in the hall is handed back over the counter; levers the house pulls only now and then can be pulled by hand; and without a mouse one gets along every list, turns the dial, and writes"
for go in $(seq 1 40); do
  $S/bin/handin screens "$W" > $L 2>&1
  grep -q "belongs to" $L || break
  for i in $(seq 1 60); do [ -e $S/tb/pass_screens ] && break; sleep 15; done
done
