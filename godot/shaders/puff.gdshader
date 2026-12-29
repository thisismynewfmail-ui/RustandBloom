// A breath of something: powder smoke, steam, frost, sour mist, and fire until it is smoke. Square and tumbling like
// the smoke over the roofs, with a few squares to each side; hot ones burn from white down to a cinder.
shader_type spatial;
render_mode unshaded, cull_back, shadows_disabled, depth_draw_never;

// colour: what it is in the end, and how thick. Custom: the light of its cell (sky, red, green, blue, four bits each),
// how much of its time is over, how hot it begins, which one it is. 64 more: it belongs to one's own hands
global uniform vec3 sky_ambient;
global uniform vec4 sun_state;
global uniform vec3 sun_colour;
#include "res://shaders/lid.gdshaderinc"
#include "res://shaders/hearth.gdshaderinc"

varying flat vec4 own;  // time gone, heat, which, thickness
varying flat float squares;
varying vec3 tone;
varying float far;
varying vec3 spot;
varying vec3 side;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void vertex() {
	int l = int(INSTANCE_CUSTOM.x + 0.5);
	vec4 lit = vec4(float(l >> 8 & 15), float(l >> 4 & 15), float(l & 15), float(l >> 12 & 15)) / 15.0;
	bool near = INSTANCE_CUSTOM.w >= 64.0;
	own = vec4(INSTANCE_CUSTOM.yz, fract(INSTANCE_CUSTOM.w), COLOR.a);
	spot = VERTEX;
	side = NORMAL;
	squares = clamp(floor(length(MODEL_MATRIX[0].xyz) * 34.0), 3.0, 9.0);
	vec3 n = normalize(mat3(MODEL_MATRIX) * NORMAL);
	// lit from above, from the lamps, and through and through by the sun when it stands in it
	vec3 sun = sun_colour * sun_state.w * smoothstep(0.86, 1.0, lit.a) * day_in(1.0, MODEL_MATRIX[3].xyz) * (0.15 + 0.16 * max(dot(n, normalize(sun_state.xyz)), 0.0));
	vec3 mid = MODEL_MATRIX[3].xyz;
	tone = COLOR.rgb * (0.80 + 0.20 * n.y) * (sky_ambient * lit.a * day_in(1.55, mid) + kindle(lit.rgb, mid) * 1.15 + sun + 0.03) + COLOR.rgb * (fire_on(mid, n) + fire_on(mid, vec3(0.0)));
	vec4 seen = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	far = length(seen.xyz);
	POSITION = PROJECTION_MATRIX * seen;
	if (near) POSITION.z = mix(POSITION.z, POSITION.w, 0.92);
	if (cut_off(MODEL_MATRIX[3].xyz, false)) POSITION = vec4(2.0, 2.0, 2.0, 1.0); // (above the cut, with the roofs off)
}

void fragment() {
	vec2 q = abs(side.x) > 0.5 ? spot.yz : (abs(side.y) > 0.5 ? spot.xz : spot.xy);
	vec2 cell = floor((q + 0.5) * squares);
	float grain = hash12(cell + own.z * 173.0 + side.xy * 11.0 + side.z * 7.0), t = own.x;
	// worn away at its corners from the beginning (it is a cloud, and no pane of glass), and square by square it is not
	// there any more
	vec2 e = abs(cell + 0.5 - squares * 0.5) / (squares * 0.5);
	if (dot(e, e) * 0.62 + grain * 0.42 > 1.06 - 0.45 * t || grain < smoothstep(0.55, 1.0, t) * 0.92) discard;
	float heat = own.y * pow(1.0 - t, 1.35) + (grain - 0.5) * 0.14 * own.y;
	vec3 c = tone * (0.90 + 0.20 * grain);
	float a = own.w * smoothstep(0.0, 0.05, t) * pow(1.0 - t, 0.9);
	if (heat > 0.10) {
		c = heat > 0.86 ? vec3(1.0, 0.84, 0.46) * 2.6 : (heat > 0.64 ? vec3(1.0, 0.56, 0.10) * 2.1 : (heat > 0.42 ? vec3(1.0, 0.30, 0.03) * 1.7 : (heat > 0.24 ? vec3(0.80, 0.12, 0.012) * 1.25 : vec3(0.22, 0.030, 0.010))));
		a = heat > 0.24 ? 0.95 : 0.80;
	}
	ALBEDO = c;
	// (what blows into one's face is felt, not seen)
	ALPHA = a * smoothstep(0.30, 1.0, far);
}
