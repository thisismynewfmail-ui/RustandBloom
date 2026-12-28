// What one can see through on a machine: grates, netting, louvres. (`mill.gdshaderinc`)
shader_type spatial;
render_mode cull_disabled, ambient_light_disabled, specular_disabled;
#include "res://shaders/mill.gdshaderinc"

void fragment() {
	float mark = textureLod(atlas, UV, 0.0).a;
	if (mark < 0.25) discard;
	vec3 body, shine;
	paint(UV, mark, textureLod(atlas, UV, 0.0).rgb, FRONT_FACING ? wnrm : -wnrm, CAMERA_POSITION_WORLD, body, shine);
	ALBEDO = body;
	ROUGHNESS = 1.0;
	EMISSION = body * shade + shine;
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * clamp((dot(NORMAL, LIGHT) + 0.1) / 1.1, 0.0, 1.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}
