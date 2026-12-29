# . env.sh: how Wine 10 out of its own folder is called ($WI <words>)
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/win; R=$W/w10/usr/lib
WE="env -i HOME=/root USER=root LOGNAME=root PATH=$R/wine:/usr/bin:/bin:/usr/sbin:/sbin LANG=C.UTF-8 WINEPREFIX=$W/pre10 WINEARCH=win64 WINEDEBUG=${WDBG:--all} WINESERVER=$R/wine/wineserver64 WINELOADER=$R/wine/wine64 WINEDLLPATH=$R/x86_64-linux-gnu/wine/x86_64-windows:$R/x86_64-linux-gnu/wine LD_LIBRARY_PATH=$R/x86_64-linux-gnu DISPLAY=$DISPLAY"
WI="$WE $R/wine/wine64"
