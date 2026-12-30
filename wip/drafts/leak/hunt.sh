#!/bin/bash
# hunt.sh: a game without a window that stands in the works; when it has gone on for a while, gdb writes down who was asking whenever the heap had to grow
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/leak; cd $S/play_leak || exit 1; export XDG_DATA_HOME=$S/play_leak/data
rm -f $L/hunt.rss $L/grow.txt
timeout 3000 godot --headless --path godot --fixed-fps 20 res://scenes/main.tscn -- shot=$L/none.png play seed=5 culture=2 hour=14 view=2 tour at=undoer.a t=0 settle=100000 > $L/hunt.log 2>&1 &
sleep 2; p=$(pgrep -P $! -x godot || pgrep -f "settle=100000" -x godot | tail -1); [ -z "$p" ] && p=$(pgrep -x godot -f | tail -1)
( while kill -0 $p 2>/dev/null; do echo "$(ps -o etimes= -p $p | tr -d ' ') $(awk '/RssAnon/{print int($2/1024)}' /proc/$p/status 2>/dev/null)" >> $L/hunt.rss; sleep 15; done ) &
until grep -q "one stands before it" $L/hunt.log 2>/dev/null || ! kill -0 $p 2>/dev/null; do sleep 3; done
sleep 240
cat > $L/grow.gdb <<'G'
set pagination off
set confirm off
set print frame-arguments none
set print address off
set width 0
catch syscall mprotect
commands
silent
bt 26
echo ====\n
continue
end
catch syscall brk
commands
silent
bt 26
echo ====\n
continue
end
continue
G
for k in 1 2 3; do timeout -s INT 75 gdb -q -p $p -x $L/grow.gdb >> $L/grow.txt 2>$L/gdb.err; echo "#### round $k at $(ps -o etimes= -p $p) s, $(awk '/RssAnon/{print int($2/1024)}' /proc/$p/status) MB" >> $L/grow.txt; sleep 120; done
kill $p
