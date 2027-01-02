// The line round somebody in the realism mode: all of them once more, a little larger, and only the sides that look away. It has the colour of what it goes round, and nearly none of its light;
// as thick near by as a pen is, and from afar never thinner than one can see.
shader_type spatial;
render_mode unshaded, cull_front, shadows_disabled;
#include "res://shaders/person_real.gdshaderinc"

uniform sampler2D atlas : source_color, filter_linear_mipmap, repeat_disable;
// one colour for all of it, where there is no sheet to ask: a face
uniform vec4 only : source_color = vec4(0.0);
uniform float thick = 1.0;

varying vec3 ink;

void vertex() {
	STAND
	float line = mod(floor(COLOR.a * 255.0 + 0.5), 16.0) / 15.0;
	vec3 c = mix(textureLod(atlas, UV, 2.0).rgb, only.rgb, only.a) * COLOR.rgb;
	float l = dot(c, vec3(0.30, 0.59, 0.11));
	// (its own colour, deeper: a skin is drawn in brown, a white shirt in slate, a black coat in black)
	ink = mix(vec3(l), c, 1.35) * (0.16 + 0.10 * (1.0 - l)) * mix(vec3(0.90, 0.95, 1.22), vec3(1.15, 0.86, 0.80), smoothstep(-0.02, 0.12, c.r - c.b));
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	vec3 way = normalize((MODELVIEW_MATRIX * vec4(TANGENT, 0.0)).xyz);
	float off = -v.z, lens = PROJECTION_MATRIX[1][1];
	// so many metres there are to a dot of the picture there
	float dot_ = 2.0 * off / (lens * VIEWPORT_SIZE.y);
	float w = clamp(0.00155, dot_ * 0.75, dot_ * 2.6) * line * thick;
	v.xyz += way * w;
	POSITION = PROJECTION_MATRIX * v;
	// (and it stands a hair behind, so that it is round things and not on them)
	POSITION.z -= 0.00004 * POSITION.w * (1.0 - inset.y);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
	// (it throws no shadow: how large it is there only makes sense to whoever looks at the picture)
	if (IN_SHADOW_PASS) POSITION = vec4(2.0, 2.0, 2.0, 1.0);
}

void fragment() {
	if (upstairs > 0.5) discard;
	vec3 c = ink;
	laid_on(c, vec2(0.0));
	vec3 n = vec3(0.0, 0.35, 0.0);
	vec3 about = light_by(cell_light, n, lamp_from.xyz, wpos) + sun_colour * sun_state.w * 0.35 * cloud;
	ALBEDO = c * min(about, vec3(1.2));
}
