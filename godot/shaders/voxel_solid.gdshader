// Solid blocks. Nothing in here moves a corner or leaves a dot out: then the engine can draw their shadows with a shader of
// its own that knows nothing of any of this.
shader_type spatial;
render_mode cull_back, specular_disabled, ambient_light_disabled;
#include "res://shaders/voxel_solid.gdshaderinc"
