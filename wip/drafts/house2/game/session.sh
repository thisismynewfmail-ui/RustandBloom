#!/bin/bash
# session.sh: one short turn with a window: both houses from the street and on every floor
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/house2/game
go() { (echo "var H := \"$1\""; cat goto.gd) | WHO=house $S/mill/ways/ask.sh pic 200; }
until [ -f $S/mill/house/live/pic/ready ]; do sleep 3; done
go metro
T=200 ./shoot.sh pic g_m1 2 14 0.6 "13,2.6,-16>16,9,4" "31,2.6,-14>15,10,4" "5,2.6,-4>2,2.2,3" "18.5,2.6,2.6>13,2.4,8"
T=280 ./shoot.sh pic g_m2 3 -1 1.0 "24.5,-4.4,29.6>8,-4,12" "8.5,-11.4,27>22,-11,9" "25.5,-18.4,26>8,-18,14" "9,-25.4,27>24,-26,9" "9.5,-37.4,24>20,-38,8" "13,-44.4,31>20,-45,10"
T=120 ./shoot.sh pic g_m3 2 22 0.6 "13,2.6,-16>16,9,4" "31,2.6,-30>16,14,4"
go kuro
T=120 ./shoot.sh pic g_k3 2 22 0.6 "11,2.6,-16>13,9,4" "27,2.6,-14>12,10,4"
T=240 ./shoot.sh pic g_k2 3 14 1.0 "11,2.6,-16>13,9,4" "19,-4.4,24.6>7,-4,10" "7.5,-11.4,23>18,-11,8" "19.5,-18.4,22>7,-18,12" "7.5,-38.4,20>18,-39,7" "10,-44.4,27>16,-45,9"
echo quit > $S/mill/house/live/pic/cmd.gd; echo "== the turn is over"
