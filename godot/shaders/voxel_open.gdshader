// Solid blocks while the roofs are off: the same as `voxel_solid`, with everything above the cut
// left out, and the inside of a wall that has been cut through drawn black.
shader_type spatial;
render_mode cull_disabled, specular_schlick_ggx, ambient_light_disabled;
#define OPEN
#include "res://shaders/voxel_solid.gdshaderinc"
