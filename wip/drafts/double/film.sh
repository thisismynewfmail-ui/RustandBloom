#!/bin/bash
# film.sh <folder> <words ..>: the film out of the running game, in my own play folder; every picture by itself goes into the folder at once
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_copyist; F=$1; shift; mkdir -p $F
cat > $S/double/film_in.sh <<'I'
#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; P=$S/play_copyist; G=$P/godot/scripts
cp -r $S/copy/copyist/godot/scripts/. $G/
# (a library from before the notches have a price each: then the page goes by what it knows)
if ! grep -q steps_there $S/double/lib_has 2>/dev/null; then sed -i 's/return o\["steps"\]\[notch - 1\]/return o["price"]/' $G/ui/another.gd; fi
sed -i 's/^const LONGEST := .*/const LONGEST := 99999.0/; s/^func _ready() -> void:$/func _ready() -> void:\n\tget_viewport().disable_3d = true/' $G/drill.gd
cd $P; export XDG_DATA_HOME=$P/data LP_NUM_THREADS=3
exec nice -n 2 timeout 2700 xvfb-run -a -s "-screen 0 1280x720x24" godot --path godot --rendering-driver vulkan --audio-driver Dummy --fixed-fps 20 --resolution 960x540 -- "$@"
I
chmod +x $S/double/film_in.sh
$S/bin/mem run ${MB:-3500} game $S/double/film_in.sh play open=works5 drill=double_film seed=5 view=2 culture=2 patience=900 into=$F out=$F/sheet.png "$@" > $F/log 2>&1
