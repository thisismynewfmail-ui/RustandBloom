// What has grown in a nest and is not rigid (`bloom_godot/src/cords.rs`): a lead, a hose, the fingers of a wright. One bead of it after another; and
// something goes through it, from one end to the other, in beats.
shader_type spatial;
render_mode ambient_light_disabled;
#include "res://shaders/light.gdshaderinc"

varying vec3 world_n;
varying vec4 lit;
varying vec3 fire;
varying float cloud;
varying vec4 kind; // which sort, how far along it, and which ring

void vertex() {
	world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	lit = kindled(INSTANCE_CUSTOM, w);
	fire = fire_on(w, world_n);
	kind = COLOR;
	// (what goes through it makes it thicker where it is)
	float beat = smoothstep(0.90, 1.0, sin(COLOR.g * 9.0 - TIME * 3.4) * 0.5 + 0.5);
	VERTEX.xy *= 1.0 + 0.30 * beat;
	cloud = under_clouds(w) * beyond(lit.a, distance(w, CAMERA_POSITION_WORLD));
}

void fragment() {
	vec3 n = normalize(world_n);
	int row = int(kind.r * 4.0 + 0.5);
	float ring = smoothstep(0.30, 0.5, abs(UV.y - 0.5));
	// painted in eight stripes round, and no two rings alike
	float stripe = step(0.5, fract(UV.x * 4.0 + kind.b * 3.0));
	vec3 a = row == 0 ? vec3(0.30, 0.10, 0.40) : (row == 1 ? vec3(0.055, 0.058, 0.070) : vec3(0.34, 0.24, 0.26));
	vec3 b = row == 0 ? vec3(0.10, 0.03, 0.15) : (row == 1 ? vec3(0.020, 0.021, 0.028) : vec3(0.13, 0.08, 0.10));
	vec3 c = mix(mix(a, a * 1.35, stripe * 0.35), b, ring);
	vec3 around = light_on(lit, n, 1.0) + fire;
	float rim = pow(clamp(1.0 - dot(NORMAL, VIEW), 0.0, 1.0), 2.6);
	float beat = smoothstep(0.90, 1.0, sin(kind.g * 9.0 - TIME * 3.4) * 0.5 + 0.5);
	ALBEDO = c * mix(0.35, 1.0, cloud);
	METALLIC = 0.0;
	SPECULAR = 0.55 * cloud;
	ROUGHNESS = 0.30;
	vec3 inner = row == 0 ? vec3(0.60, 0.24, 0.95) : (row == 1 ? vec3(0.10, 0.45, 0.36) : vec3(0.60, 0.16, 0.14));
	EMISSION = c * around + around * rim * 0.30 + inner * beat * (row == 0 ? 0.34 : 0.10);
}
