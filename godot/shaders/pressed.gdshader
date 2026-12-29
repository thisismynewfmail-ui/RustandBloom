// Whoever is between the walls of a press, in jaws, between rolls, or runs: the same people, in the same light, somewhere else.
// (`person.gdshaderinc`, `pressed.gdshaderinc`)
shader_type spatial;
render_mode cull_disabled, specular_disabled, ambient_light_disabled;
#define PRESSED
#include "res://shaders/person.gdshaderinc"
