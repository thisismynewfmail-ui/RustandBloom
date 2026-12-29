#!/bin/bash
# gpuav.sh <name> <seconds> [arguments ..]: the little scene with every shader watched for reading or writing beside what belongs to it
S=/tmp/claude-0/s/988394540130/scratchpad; H=$S/play_hunt_reader
export VK_LAYER_ENABLES="VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_EXT;VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_RESERVE_BINDING_SLOT_EXT" VAL=1
exec $H/tiny.sh "$@"
