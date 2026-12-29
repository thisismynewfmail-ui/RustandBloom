#!/bin/bash
# w.sh <words>: a Windows program under Wine 10 (DISPLAY as it is; WDBG for its own words)
S=/tmp/claude-0/s/988394540130/scratchpad
exec env -i HOME=/root USER=root LOGNAME=root PATH=/usr/lib/wine:/usr/bin:/bin:/usr/sbin:/sbin LANG=C.UTF-8 WINEPREFIX=$S/win/pre10c WINEARCH=win64 WINEDEBUG=${WDBG:--all} DISPLAY=$DISPLAY XAUTHORITY=$XAUTHORITY XDG_RUNTIME_DIR=/tmp /usr/lib/wine/wine64 "$@"
