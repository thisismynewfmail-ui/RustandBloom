// People in the realism mode: skin, cloth, hair, leather and metal off one sheet. (`person_real.gdshaderinc`; the face is `person_real_face.gdshader`, the line round them `person_real_ink.gdshader`.)
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#include "res://shaders/person_real.gdshaderinc"

uniform sampler2D atlas : source_color, filter_linear_mipmap_anisotropic, repeat_disable;

varying flat int kind;
varying float shines;

void vertex() {
	THIN_IN_SHADOW
	STAND
	kind = made_of(COLOR.a);
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.xy *= inset.x;
	POSITION.z = mix(POSITION.z, POSITION.w, inset.y);
}

void fragment() {
	vec4 t = texture(atlas, UV);
	if (t.a < 0.5 || upstairs > 0.5) discard;
	vec3 c = t.rgb * COLOR.rgb;
	vec3 n = normalize(world_n) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 look = normalize(CAMERA_POSITION_WORLD - wpos);
	if (!FRONT_FACING) c *= 0.72;
	float laid = laid_on(c, UV * vec2(textureSize(atlas, 0)) * 0.25);
	lie_on(c, n, floor(UV * vec2(textureSize(atlas, 0)) * 0.25), weathered.xyz * vec3(1.0, mix(0.10, 1.25, smoothstep(0.75, 1.15, high)), 1.0));
	float edge = 1.0 - clamp(dot(n, look), 0.0, 1.0);
	shines = 0.0;
	if (kind == SKIN) {
		// where a skin turns away from one it goes redder and deeper: that is what makes an arm look round that has only two tones
		c *= mix(vec3(1.0), vec3(0.93, 0.74, 0.70), smoothstep(0.30, 0.95, edge) * 0.72);
	} else if (kind == METAL) {
		// a room that is not there: bright above, a dark line where the land would be, and a little light from below
		vec3 r = reflect(-look, n);
		float sky = smoothstep(-0.06, 0.10, r.y) * (0.55 + 0.75 * smoothstep(0.25, 0.75, r.y)), land = smoothstep(-0.12, -0.75, r.y) * 0.55;
		c *= 0.42 + 0.95 * sky + land;
		shines = 0.9;
	} else if (kind == GLASS || kind == GLOSS) {
		vec3 r = reflect(-look, n);
		c += vec3(0.16) * smoothstep(0.30, 0.42, r.y) * (1.0 - smoothstep(0.62, 0.74, r.y));
		shines = 0.7;
	} else if (kind == LEATHER) {
		shines = 0.32;
	} else if (kind == SILK) {
		c *= 1.0 + 0.16 * edge * edge;
		shines = 0.14;
	} else if (kind == HAIR) {
		shines = 0.10;
		// the ring of light round a head: always at the same height of it, as one sees it, and broken up by the strands
		vec3 v = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
		float zig = 0.075 * abs(fract(UV.x * 155.0) * 2.0 - 1.0) + 0.030 * sin(UV.x * 660.0);
		float ring = smoothstep(0.43 + zig, 0.450 + zig, v.y) * (1.0 - smoothstep(0.60 - zig, 0.620 - zig, v.y)) * smoothstep(0.30, 0.55, v.z) * step(0.8, COLOR.r);
		// (on dark hair it has the colour of that hair, or it would look like a piece of something grey)
		float pale = max(c.r, max(c.g, c.b));
		vec3 over = mix(c / max(pale, 0.001), vec3(1.0), smoothstep(0.12, 0.45, pale)) * 0.09;
		c = mix(c, min(c * 1.42 + over, vec3(1.0)), ring * 0.62);
	} else if (kind == FUR || kind == CLOTH) {
		// the nap of a cloth, seen along it
		c *= 1.0 + 0.10 * edge * edge * edge;
	}
	ALBEDO = c;
	ROUGHNESS = 1.0;
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	LIGHT_VERTEX = VERTEX + NORMAL * OFF_THE_SKIN;
	float glow = kind == GLOWS_BY_ITSELF ? 1.0 : step(0.9, t.a) * step(t.a, 0.985);
	vec3 about = shade_of(c, n, CAMERA_POSITION_WORLD, kind);
	// (whatever stands before the sky has a thin edge of it)
	float rim = smoothstep(0.62, 0.86, edge) * (0.25 + 0.75 * clamp(n.y * 0.5 + 0.5, 0.0, 1.0));
	EMISSION = c * about * (1.0 + 0.28 * rim) + c * glow * 2.6 + max(wash.rgb - 1.0, vec3(0.0)) * laid;
}

void light() {
	float own = LIGHT_IS_DIRECTIONAL ? (kind == SKIN ? SKIN_RELIEF : shadow_relief) * lamp_from.w : 0.0;
	float shade = mix(shaded(ATTENUATION), 1.0, own) * (LIGHT_IS_DIRECTIONAL ? cloud : 1.0);
	float d = dot(NORMAL, LIGHT);
	float lit = lit_by(d + 0.04, kind == SKIN ? 0.11 : kind == HAIR ? 0.12 : 0.09);
	vec3 much = vec3(lit * shade);
	if (kind == SKIN) {
		// where light ends on a skin some of it has gone in and comes out red
		float band = lit * (1.0 - lit) * 4.0 * shade;
		much += vec3(0.11, 0.010, 0.0) * band;
	}
	float h = max(dot(NORMAL, normalize(LIGHT + VIEW)), 0.0);
	if (kind == SKIN) much += vec3(0.060, 0.050, 0.046) * pow(h, 9.0) * shade;
	if (shines > 0.0) {
		float s = kind == METAL ? smoothstep(0.90, 0.96, h) * 0.55 : kind == GLOSS || kind == GLASS ? smoothstep(0.955, 0.975, h) * 0.6 : kind == LEATHER ? pow(h, 14.0) * 0.07 + smoothstep(0.93, 0.975, h) * 0.07 : kind == SILK ? pow(h, 11.0) * 0.075 : smoothstep(0.84, 0.95, h) * 0.05;
		much += s * shade / max(ALBEDO, vec3(0.05));
	}
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * much;
}
