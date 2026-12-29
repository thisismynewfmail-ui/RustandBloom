#!/bin/bash
# pulse.sh: a real sound server of my own with a sink that goes nowhere (its socket: run/pulse/native)
R=/tmp/claude-0/s/988394540130/scratchpad/real
export XDG_RUNTIME_DIR=$R/run HOME=$R/pulse PULSE_RUNTIME_PATH=$R/run/pulse PULSE_STATE_PATH=$R/pulse/state
mkdir -p $PULSE_RUNTIME_PATH $PULSE_STATE_PATH
cat > $R/pulse/default.pa <<'PA'
load-module module-native-protocol-unix auth-anonymous=1 socket=/tmp/claude-0/s/988394540130/scratchpad/real/run/pulse/native
load-module module-null-sink sink_name=nowhere rate=48000 channels=2
set-default-sink nowhere
load-module module-always-sink
PA
exec pulseaudio -n -F $R/pulse/default.pa --exit-idle-time=-1 --disallow-exit --use-pid-file=no --daemonize=no --log-target=file:$R/logs/pulse.log --realtime=no --high-priority=no
