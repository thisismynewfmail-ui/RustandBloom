#!/bin/bash
# view.sh out house "views" beats [more..]: builds if something has changed, and draws
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/light/see; o=$1; shift
if [ src/main.rs -nt see ] || [ src/fall_try.rs -nt see ] || [ $S/light/try_mh.rs -nt see ]; then ./rc.sh || exit 1; fi
DOLLS=$S/mill/dolls $S/bin/mem run 700 test nice -n 2 ./see "$1" "$2" "$3" $o.png "${@:4}" > $o.log 2>&1; tail -n 1 $o.log; echo "drawn $o"
