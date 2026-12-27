// In the overseer's view houses and trees are cut off a little above the ground they stand on
// (`lid.rs`), so that one can see who is inside.

// how high the land lies, in metres; and, in green, where there are houses on it
global uniform sampler2D lid_land : filter_linear, repeat_disable;
// where that picture begins (x, z), one over the length of its side, and how far above the land
// the cut is. With nought for its side nothing is cut
global uniform vec4 lid_at;

// `thing`: is it something that stands about, and not part of a wall or a tree? Out in the
// street those are left as they are: a lamp hides nobody.
bool cut_off(vec3 p, bool thing) {
	if (lid_at.z <= 0.0) return false;
	vec2 l = textureLod(lid_land, (p.xz - lid_at.xy) * lid_at.z, 0.0).rg;
	return !(thing && l.g < 0.5) && p.y > l.r + lid_at.w;
}
