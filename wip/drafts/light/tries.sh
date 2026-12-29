#!/bin/bash
# tries.sh <house> <a|b|c>: the house with every station at work at one of its options, open for orders in live/s
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/light/live/s; h=$1
case $2 in
a) T="cuber:cube,undoer.a:whole,undoer.b:quick,weigh:leave,tally:close,receive:lay,hang:upright,strip:search,sorter:plead,gills:lye,interview:skills,pull:stretch,header:clean,drain:oil,lamps:slow,unwind:still,headline:again,exam:sight,wipe:name,quiet:doze,vault:put,graft:works,rebuild:offer,scullery:boil,hopper:hold,jaws:chew,shredder:knees,mangle:sheet,stacker:fetch,magnet:shake,furnace:bell,ladle:likeness,cast:hooks,book:iron,forge:plate,copyist:true";;
b) T="cuber:slow,undoer.a:drawing,undoer.b:asleep,weigh:sell,tally:appeal,receive:walk,hang:narrow,strip:sack,sorter:glance,gills:polish,interview:statement,pull:bolts,header:draw,drain:low,lamps:hall,unwind:rewind,headline:express,exam:voice,wipe:show,quiet:wake,vault:wall,graft:pot,rebuild:limb,scullery:gloss,hopper:pick,jaws:crack,shredder:feet,mangle:thrice,stacker:wall,magnet:sweep,furnace:door,ladle:pour,cast:pigs,book:bust,forge:hoop,copyist:voice";;
c) T="cuber:pair,undoer.a:remake,undoer.b:one,weigh:trade,tally:find,receive:back,hang:basket,strip:keep,sorter:wanted,gills:rinse,interview:sane,pull:turns,header:rejoin,drain:give,lamps:cell,unwind:numb,headline:round,exam:past,wipe:trade,quiet:sleep,vault:dark,graft:two,rebuild:odd,scullery:paint,hopper:bolt,jaws:first,shredder:head,mangle:limbs,stacker:fire,magnet:one,furnace:tap,ladle:dump,cast:weights,book:zincs,forge:egg,copyist:gentle";;
esac
mkdir -p $D; rm -f $D/{ready,done,cmd}; cd $S/${3:-play_light}
SHOT_TIMEOUT=1480 tools/shot.sh $D/first.png 480x300 -- mode=works house=$h hour=14 at=undoer.a alone=1 try=$T ahead=30 view=2 finery=2 live=$D > $D/log 2>&1
tail -3 $D/log | cut -c1-200
