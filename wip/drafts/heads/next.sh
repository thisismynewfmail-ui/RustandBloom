#!/bin/bash
until [ -e /tmp/claude-0/s/988394540130/scratchpad/mill/heads/live/k6/ready ]; do sleep 2; done
/tmp/claude-0/s/988394540130/scratchpad/mill/heads/tell.sh k6 3000 < /tmp/claude-0/s/988394540130/scratchpad/mill/heads/k10.gd > /tmp/claude-0/s/988394540130/scratchpad/mill/heads/k10.log 2>&1
echo quit > /tmp/claude-0/s/988394540130/scratchpad/mill/heads/live/k6/cmd.gd
