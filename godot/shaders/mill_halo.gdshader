// A lamp in air that is full of soot: a halo round it, and the cone it throws. One card to a lamp, only as large as there is anything to be seen on it; whatever
// stands in front of the lamp stands in the light. (The same sum as for the fires in `mill_haze.gdshader`.)
//   the matrix: [0] its colour times how strong it is, [1] which way it shines, [2] how far one sees of it, the cone (cosine; -1: all round), how thick the air is
shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, skip_vertex_transform, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "res://shaders/lid.gdshaderinc"

uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
varying flat vec3 hue;
varying flat vec3 way;
varying flat vec3 own;
varying flat vec3 mid;
varying vec3 at;

void vertex() {
	hue = MODEL_MATRIX[0].xyz;
	way = MODEL_MATRIX[1].xyz;
	own = MODEL_MATRIX[2].xyz;
	mid = MODEL_MATRIX[3].xyz;
	vec3 right = INV_VIEW_MATRIX[0].xyz, up = INV_VIEW_MATRIX[1].xyz;
	at = mid + (right * VERTEX.x + up * VERTEX.y) * 2.0 * own.x;
	POSITION = cut_off(mid, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * VIEW_MATRIX * vec4(at, 1.0);
}

void fragment() {
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float far = v.w <= 1e-6 ? 1e4 : length(v.xyz / v.w);
	vec3 eye = CAMERA_POSITION_WORLD, d = normalize(at - eye), h = mid - eye;
	float t0 = dot(h, d), off2 = max(dot(h, h) - t0 * t0, 0.0), off = sqrt(off2);
	float near = sqrt(off2 + 0.012);
	float a = max(t0 - own.x, 0.3), b = min(t0 + own.x, far);
	if (b <= a) discard;
	float k = max(1.0 - off / own.x, 0.0);
	float along = (atan((b - t0) / near) - atan((a - t0) / near)) / near;
	// the cone: by which side of the lamp the line goes past it
	float cone = 1.0;
	if (own.y > -0.99) {
		vec3 past = eye + d * clamp(t0, a, b) - mid;
		float c = dot(past, way) / max(length(past), 1e-3);
		// (its shade ends somewhere, and so does its light: a hard edge, and a hot middle)
		cone = mix(smoothstep(own.y - 0.03, own.y + 0.07, c) * (0.55 + 0.60 * smoothstep(own.y, 1.0, c)), 1.0, exp(-off * 9.0)) + 0.035;
	}
	ALBEDO = hue * own.z * along * k * k * cone;
}
