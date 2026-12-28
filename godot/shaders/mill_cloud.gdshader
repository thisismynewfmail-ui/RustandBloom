// Steam, smoke, dust, and fire until it is smoke: cubes that tumble and grow, with squares missing at their corners, like all smoke here (`puff.gdshader`).
// Flown by the card (`mill_air.gdshaderinc`).
shader_type spatial;
render_mode unshaded, cull_back, skip_vertex_transform, shadows_disabled, depth_draw_never;
#include "res://shaders/mill_air.gdshaderinc"

varying flat vec4 own;  // time gone, how hot, which, how thick
varying flat float squares;
varying flat float hot_;
varying vec3 tone;
varying float far;
varying vec3 spot;
varying vec3 side;

void vertex() {
	Born b = born(MODEL_MATRIX, INSTANCE_CUSTOM);
	int what = int(b.look.x + 0.5);
	float a = max(b.age, 0.0), u = clamp(a / max(b.life, 1e-3), 0.0, 1.0);
	hot_ = what == FLAME ? 1.0 : 0.0;
	float r = what == FLAME ? mix(b.size.x, b.size.y, pow(u, 0.8)) * (0.55 + min(u * 9.0, 1.0) * 0.45) : mix(b.size.x, b.size.y, pow(u, 0.55));
	vec3 p = place(b, a).xyz;
	mat3 m = tumbled(b.seed * 40.0 + a * (b.seed > 0.5 ? 0.6 : -0.6) * (1.0 + hot_ * 3.0));
	vec3 n = m * NORMAL, w = p + m * VERTEX * r * 2.0;
	spot = VERTEX;
	side = NORMAL;
	squares = clamp(floor(r * 2.0 * 34.0), 3.0, 9.0);
	// (it is there at once, and goes little by little)
	float thick = b.heat.w * min(u * 14.0, 1.0) * pow(1.0 - u, 0.9);
	// (no tongue is as hot as the next: the heart of a fire is where many are)
	own = vec4(u, mix(b.heat.x, b.heat.y, min(u + hot_ * fract(b.seed * 7.0) * 0.5, 1.0)), b.seed, hot_ > 0.5 ? b.heat.w : thick);
	// lit through and through: a cloud has no dark side, only one that is nearer to the fire
	vec4 cell = cell_of(INSTANCE_CUSTOM.z);
	vec3 l = light_on(vec4(kindle(cell.rgb, p), cell.a), vec3(0.0, 1.0, 0.0), 1.0) * (0.86 + 0.22 * n.y) + fire_on(p, normalize(n + vec3(0.0, 0.01, 0.0))) * 1.25 + fire_on(p, vec3(0.0)) * 0.6;
	l += sun_colour * sun_state.w * smoothstep(0.86, 1.0, cell.a) * (0.15 + 0.16 * max(dot(n, normalize(sun_state.xyz)), 0.0));
	tone = mix(kinds[b.kind * 4 + 2].rgb, kinds[b.kind * 4 + 3].rgb, u) * (l + 0.012);
	vec4 seen = VIEW_MATRIX * vec4(w, 1.0);
	far = length(seen.xyz);
	// (the soot in the air takes some of it away before one sees it)
	if (by_the_fire(p)) own.w *= mix(exp(-hearth_hi.w * max(far - 3.0, 0.0)), 1.0, hot_);
	VERTEX = seen.xyz;
	POSITION = b.age < 0.0 || b.age >= b.life || cut_off(p, false) ? vec4(2.0, 2.0, 2.0, 1.0) : PROJECTION_MATRIX * seen;
}

void fragment() {
	vec2 q = abs(side.x) > 0.5 ? spot.yz : (abs(side.y) > 0.5 ? spot.xz : spot.xy);
	vec2 cell = floor((q + 0.5) * squares);
	float grain = hash12(cell + own.z * 173.0 + side.xy * 11.0 + side.z * 7.0), t = own.x;
	// worn away at its corners from the beginning (it is a cloud, and no pane of glass), and square by square it is not there any more
	vec2 e = abs(cell + 0.5 - squares * 0.5) / (squares * 0.5);
	if (dot(e, e) * 0.62 + grain * 0.42 > 1.06 - 0.45 * t || grain < smoothstep(0.55, 1.0, t) * 0.92) discard;
	vec3 c = tone * (0.90 + 0.20 * grain);
	if (hot_ > 0.5) c = glow_of(clamp(own.y + (grain - 0.5) * 0.22, 0.13, 1.0));
	ALBEDO = c;
	// (what blows into one's face is felt, not seen)
	ALPHA = own.w * smoothstep(0.30, 1.0, far);
}
