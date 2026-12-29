// Machines: castings, plate, hose, blades. (`mill.gdshaderinc`)
shader_type spatial;
render_mode cull_back, ambient_light_disabled, specular_disabled;
#include "res://shaders/mill.gdshaderinc"

void fragment() {
	vec3 body, shine;
	paint(UV, textureLod(atlas, UV, 0.0).a, texture(atlas, UV).rgb, wnrm, CAMERA_POSITION_WORLD, body, shine);
	ALBEDO = body;
	ROUGHNESS = 1.0;
	EMISSION = body * shade + shine;
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * clamp((dot(NORMAL, LIGHT) + 0.1) / 1.1, 0.0, 1.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}
