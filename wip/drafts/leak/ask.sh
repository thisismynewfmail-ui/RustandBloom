#!/bin/bash
# ask.sh <pid> <out>: what the C library says about the memory of a running program: how much it has from the system, and how much of that is really in use
S=/tmp/claude-0/s/988394540130/scratchpad; p=$1; o=$2; : > $o
timeout 90 gdb -p $p -batch -ex "set confirm off" -ex "print \$f = ((void*(*)(const char*,const char*))fopen)(\"$o\", \"a\")" -ex "print ((int(*)(int,void*))malloc_info)(0, \$f)" -ex "print ((int(*)(void*))fclose)(\$f)" > $S/leak/ask.log 2>&1
tail -4 $S/leak/ask.log | cut -c1-160
