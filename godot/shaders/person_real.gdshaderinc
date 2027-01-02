// People as the realism mode has them (`bloom_sculpt`): smooth, in two tones, with a line round them. They stand in the very light that everything else stands in (`light.gdshaderinc`,
// and the sun as the engine has it), at the same strength; all that is different is what a surface makes of it: where the blocks go from light to dark by the way a side looks, here it goes
// over in one soft step, as it does on a drawing, and the shade of a skin is warm.
#include "res://shaders/light.gdshaderinc"

// How much of the shadow a hat or a fringe throws on its own wearer is let off, so that faces can be read.
uniform float shadow_relief : hint_range(0.0, 1.0) = 0.0;
// The same of what is bare below the face: a neck is not to have every hair of theirs on it, nor an arm the ragged edge of a sleeve. What shade belongs there is painted on it.
const float SKIN_RELIEF = 0.88;
instance uniform vec4 cell_light = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec4 lamp_from = vec4(0.0, 0.0, 0.0, 1.0); // toward the lamps; is the sun on them
instance uniform vec4 weathered = vec4(0.0);                // wet, snow, dust
instance uniform vec4 wash = vec4(0.0);                     // what has been done to all of them at once (`blaze::wash`)
instance uniform vec2 inset = vec2(1.0, 0.0);               // one's own arms: a narrower lens, and before the world
#include "res://shaders/lid.gdshaderinc"

varying vec3 world_n;
varying vec3 wpos;
varying float cloud;
varying float high; // above their feet
varying flat float upstairs;

// What something is made of: `bloom_sculpt::mesh::Stuff`, in the upper half of the colour's fourth number (the lower half is how thick its line is)
const int SKIN = 0, CLOTH = 1, SILK = 2, LEATHER = 3, METAL = 4, HAIR = 5, GLOSS = 6, GLOWS_BY_ITSELF = 7, GLASS = 8, FUR = 9;
int made_of(float a) {
	return int(floor(a * 255.0 / 16.0 + 0.01));
}

// Where a corner of them stands, for everything that is asked about it afterwards: the first thing in every `vertex()`.
// (in one line, however long: where a file comes out of the repository with the line ends of Windows, a line that goes on in the next one does not)
#define STAND upstairs = float(cut_off(MODEL_MATRIX[3].xyz + vec3(0.0, 0.3, 0.0), false)); world_n = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz); wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; cloud = under_clouds(wpos) * beyond(cell_light.a, distance(wpos, CAMERA_POSITION_WORLD)); high = wpos.y - MODEL_MATRIX[3].y;

// What they throw their shadow with is a little smaller than they are: a smooth skin that lies nearly along the light would have stripes of its own shadow on it.
#define THIN_IN_SHADOW if (IN_SHADOW_PASS) VERTEX -= NORMAL * 0.005;

// And they look for the shadow on them a little off themselves, for the same reason, metres.
const float OFF_THE_SKIN = 0.007;

// And how much of a shadow there is at a place: all of it or none, and hardly anything between.
float shaded(float attenuation) {
	return smoothstep(0.06, 0.62, attenuation);
}

// What has been laid over all of them: a colour, and how much of it.
float laid_on(inout vec3 c, vec2 at) {
	float laid = wash.a;
	if (laid > 1.0) {
		vec2 q = floor(at);
		laid = step(hash12(q) * 0.30 + hash12(floor(q / 3.0) + 31.0) * 0.40 + hash12(floor(q / 7.0) + 17.0) * 0.30, laid - 1.0) * (0.72 + 0.28 * hash12(q + 5.0));
	}
	c = mix(c, min(wash.rgb, vec3(1.0)), laid);
	return laid;
}

// Out of the sun: open sky, lamps, and what the ground throws back, as on everything. A skin keeps some of its warmth in it.
vec3 shade_of(vec3 c, vec3 n, vec3 eye, int k) {
	vec3 about = light_by(cell_light, n, lamp_from.xyz, wpos) + before_one(n, eye - wpos, wpos);
	return about * (k == SKIN ? vec3(1.22, 1.005, 0.935) : k == HAIR ? vec3(1.16, 0.985, 0.90) : vec3(1.0));
}

// How far the sun is on it: one soft step, a little earlier than the edge of the light.
float lit_by(float d, float soft) {
	return smoothstep(0.02, 0.02 + soft, d) * (0.86 + 0.14 * clamp(d, 0.0, 1.0));
}
