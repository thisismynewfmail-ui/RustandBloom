// Coachwork: pressed panels under lacquer, and what weather, roads and people do to it.
// UV2     texels from the top left corner of this face
// COLOR   width and height of the face, how high up and how far back it sits when whole
// CUSTOM0 texture layer low byte, high byte, marks, which panel
// CUSTOM1 dye

uniform sampler2DArray tiles : source_color, filter_nearest_mipmap, repeat_enable;
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
// headlamps 0..2, tail 0..1, which side flashes (1 left, 2 right, 3 both), reversing 1 + beacon 2
instance uniform vec4 lamps = vec4(0.0);
// rust, road dirt, blood, which one it is
instance uniform vec4 worn = vec4(0.0);
// how long it has stood in the snow
instance uniform float stood = 0.0;
global uniform vec3 sky_ambient;
global uniform vec4 weather;  // wetness, snow cover, season 0..4, rain intensity
global uniform vec3 sky_horizon;
global uniform vec3 sky_zenith;

const int GLOW = 1;
const int CUT = 2;
const int GLASS = 4;
const int PAINT = 64;
const int INSIDE = 128;

varying flat int layer;
varying flat int marks;
varying flat vec2 size;
varying flat vec2 seat;   // height in metres, 0 front .. 1 back
varying flat float panel;
varying vec3 dye;
varying vec3 wpos;
varying vec3 wnrm;
varying vec3 texel_view;
varying float gloss;

float hash12(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float grain(vec2 p, float k) {
	return hash12(p + k * 57.0) * 0.34 + hash12(floor(p / 3.0) + k * 31.0) * 0.36 + hash12(floor(p / 8.0) + k * 17.0) * 0.30;
}

void vertex() {
	layer = int(CUSTOM0.x * 255.0 + 0.5) + int(CUSTOM0.y * 255.0 + 0.5) * 256;
	marks = int(CUSTOM0.z * 255.0 + 0.5);
	panel = floor(CUSTOM0.w * 255.0 + 0.5);
	dye = pow(CUSTOM1.rgb, vec3(2.2));
	size = COLOR.rg * 255.0;
	seat = vec2(COLOR.b * 4.0, COLOR.a);
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wnrm = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

float lamp_curve(float l) {
	return l / (3.4 - 2.4 * l);
}

// As in voxel.gdshaderinc: open sky, lamps, and a little for the eye.
vec3 room_light(vec3 n) {
	vec3 a = n * n;
	float face = a.x * 0.74 + a.z * 0.88 + a.y * (n.y > 0.0 ? 1.0 : 0.56);
	float s = cell_light.a * cell_light.a * (0.35 + 0.65 * cell_light.a);
	vec3 lamp = vec3(lamp_curve(cell_light.r), lamp_curve(cell_light.g), lamp_curve(cell_light.b));
	lamp /= 1.0 + dot(sky_ambient, vec3(1.0)) * s * 1.9;
	return (sky_ambient * s + lamp * 1.12 * (0.72 + 0.28 * face) + vec3(0.010, 0.011, 0.015)) * face;
}

// What a polished thing sees over one's shoulder. Bands of it, so that it slides across a panel
// by whole texels as one walks past.
vec3 mirrored(vec3 r) {
	vec3 sky = mix(sky_horizon, sky_zenith, smoothstep(0.05, 0.75, r.y));
	float band = step(0.62, fract(r.x * 1.7 + r.z * 1.1 + r.y * 2.3)) * 0.55 + step(0.80, fract(r.x * 0.9 - r.z * 2.1)) * 0.25;
	vec3 ground = sky_horizon * 0.16;
	return mix(ground, sky * (0.75 + band), smoothstep(-0.10, 0.04, r.y));
}

// The point of the world in the middle of this texel.
vec3 whole_texel(vec3 w, vec2 uv, vec3 wx, vec3 wy, vec2 ux, vec2 uy) {
	float det = ux.x * uy.y - ux.y * uy.x;
	if (abs(det) < 1e-7) return w;
	vec2 d = floor(uv) + 0.5 - uv;
	vec2 s = vec2(d.x * uy.y - d.y * uy.x, d.y * ux.x - d.x * ux.y) / det;
	return dot(s, s) > 400.0 ? w : w + wx * s.x + wy * s.y;
}
