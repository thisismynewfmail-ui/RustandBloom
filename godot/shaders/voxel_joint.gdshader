// Machines with joints: the same as anything loose, but that every corner goes along with a joint of its own, and where those are
// stands on a sheet of numbers that goes over once a frame (`mills.rs`).
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#define LOOSE
#define JOINTED
#include "res://shaders/voxel.gdshaderinc"

const float SCREEN[16] = {0.03, 0.53, 0.16, 0.66, 0.78, 0.28, 0.91, 0.41, 0.22, 0.72, 0.09, 0.59, 0.97, 0.47, 0.84, 0.34};

void fragment() {
	if (cut_off(wpos, true)) discard;
	float shine;
	vec4 t = look(UV, wnrm, shine);
	// glass and liquid thin out texel by texel
	ivec2 q = ivec2(FRAGCOORD.xy) % 4;
	if (t.a < 0.78 && t.a <= SCREEN[q.y * 4 + q.x]) discard;
	vec3 c = t.rgb * dye;
	sunny = ground_now.w * under_clouds(wpos);
	ALBEDO = c;
	EMISSION = c * (lit + shine * 2.0);
}

void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * max(dot(NORMAL, LIGHT), 0.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}
