extends RefCounted
## What each shot, blow and burst is mixed from. Told to `BloomBlaze` once, at the start; what the words mean is in
## `Item` in `blaze.rs`. A pair is from .. to. Sizes are metres, `lean` degrees off the way it is thrown, `late` seconds
## before it begins, `more` what it does to number, size and speed when it is thrown harder. Whatever has no `hue` has
## the weapon's own.

## How somebody is hurt, as the gunsmith counts it (`Harm` in `bloom_arms`).
enum How { BLUNT, EDGE, POINT, SHOCK, GUN, BOW, HEAVY, SHOT, CLUB, CRUSH, WHIP, FIRE, COLD, ACID, PLASMA, BEAM, SONIC, FORCE, TOXIN, BLAST }

## And what somebody who was put together is cased in (`Skin` in `life/iron.rs`).
const SKINS := ["porcelain", "lacquer", "casting", "plate", "sheet"]

const SMOKE := Color("c4bfb6")
const SOOT := Color("2c2826")
const STEAM := Color("fafcff")
const POWDER := Color("e6e0d2")
const FROST := Color("dcefff")
const SOUR := Color("a8e02c")
const VENOM := Color("9a78c8")
const FIRE := Color("ff9a38")
const BRASS := Color("c8963c")
const RED := Color("7a0a10")
## porcelain where it has no glaze
const BISCUIT := Color("e4d8c4")

const ALL := {
	# ---------------------------------------------------------------- the end of a barrel
	# (thrown along the bore; how large goes by the kind of weapon)
	"flash_hob": [
		{"of": "star", "face": "across", "size": [0.20, 0.25], "off": 0.03, "life": [0.05, 0.065], "glow": 2.6, "tied": 1},
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.42, 1), "size": [0.20, 0.28], "lean": [0, 8], "life": [0.05, 0.065], "glow": 2.8, "tied": 1},
		{"of": "spark", "n": 4, "size": [0.007, 0.011], "speed": [3, 8], "lean": [0, 20], "life": [0.12, 0.3], "glow": 5.0},
		{"of": "puff", "n": 5, "size": [0.035, 0.06], "grow": 4.6, "speed": [0.7, 2.4], "lean": [0, 20], "off": [0.0, 0.12], "life": [0.7, 1.5], "thick": 0.42, "hue": SMOKE, "rise": 0.35, "drag": 4.0},
	],
	"flash_verrier": [
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.20, 1), "size": [0.34, 0.42], "life": 0.05, "glow": 3.4, "pale": 0.25, "tied": 1},
		{"of": "tongue", "face": "along", "n": 4, "even": 1, "lean": 88, "shape": Vector3(1, 0.17, 1), "size": [0.17, 0.20], "life": 0.05, "glow": 3.0, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "star", "face": "across", "size": 0.10, "life": 0.05, "glow": 3.6, "pale": 0.6, "tied": 1},
		{"of": "puff", "n": 2, "size": [0.02, 0.03], "grow": 5.0, "speed": [0.6, 1.4], "lean": [0, 8], "life": [0.8, 1.4], "thick": 0.28, "hue": STEAM, "rise": 0.5, "drag": 3.0},
	],
	"flash_union": [
		{"of": "star", "face": "across", "size": [0.15, 0.20], "off": 0.02, "life": [0.045, 0.06], "glow": 2.8, "tied": 1},
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.36, 1), "size": [0.24, 0.32], "lean": [0, 5], "life": [0.045, 0.06], "glow": 3.0, "tied": 1},
		{"of": "tongue", "face": "along", "n": 3, "even": 1, "lean": [58, 70], "shape": Vector3(1, 0.40, 1), "size": [0.13, 0.17], "life": [0.045, 0.055], "glow": 2.4, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "spark", "n": 3, "size": [0.006, 0.010], "speed": [4, 9], "lean": [0, 14], "life": [0.10, 0.24], "glow": 5.0},
		{"of": "puff", "n": 3, "size": [0.03, 0.05], "grow": 4.6, "speed": [0.8, 2.6], "lean": [0, 16], "off": [0.0, 0.1], "life": [0.5, 1.1], "thick": 0.34, "hue": SMOKE, "rise": 0.35, "drag": 4.0},
	],
	"flash_quietline": [
		{"of": "star", "face": "across", "size": [0.05, 0.07], "life": 0.035, "glow": 1.3, "tied": 1},
		{"of": "puff", "n": 3, "size": [0.018, 0.03], "grow": 4.0, "speed": [1.2, 2.8], "lean": [0, 7], "life": [0.35, 0.7], "thick": 0.36, "hue": STEAM, "rise": 0.3, "drag": 5.0},
	],
	"flash_raijin": [
		{"of": "petal", "face": "along", "n": 6, "even": 1, "lean": [48, 56], "shape": Vector3(1, 0.42, 1), "size": [0.20, 0.25], "grow": 1.25, "life": [0.07, 0.09], "glow": 2.4, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "petal", "face": "along", "n": 3, "even": 1, "lean": [18, 24], "shape": Vector3(1, 0.36, 1), "size": [0.22, 0.28], "life": [0.05, 0.07], "glow": 3.2, "pale": 0.4, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "ring", "face": "across", "size": 0.14, "grow": 2.6, "off": 0.05, "life": 0.10, "glow": 1.7, "tied": 1},
		{"of": "spark", "n": 7, "size": [0.006, 0.010], "speed": [2, 7], "lean": [0, 60], "life": [0.12, 0.34], "glow": 6.0, "pale": 0.2},
	],
	"flash_eisenbart": [
		{"of": "cross", "face": "across", "size": [0.34, 0.40], "off": 0.02, "life": 0.06, "glow": 2.4, "tied": 1, "hue": Color("ff6a3a")},
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.52, 1), "size": [0.26, 0.32], "life": 0.06, "glow": 2.8, "tied": 1},
		{"of": "spark", "n": 5, "size": [0.008, 0.013], "speed": [4, 9], "lean": [0, 26], "life": [0.14, 0.32], "glow": 4.6, "hue": Color("ff8a4a")},
		{"of": "puff", "n": 6, "size": [0.05, 0.08], "grow": 4.4, "speed": [0.6, 2.2], "lean": [0, 28], "off": [0.0, 0.1], "life": [0.9, 1.9], "thick": 0.52, "hue": Color("4a4442"), "rise": 0.3, "drag": 3.6},
	],
	"flash_shirakawa": [
		{"of": "petal", "face": "along", "n": 12, "even": 1, "lean": [70, 80], "shape": Vector3(1, 0.26, 1), "size": [0.13, 0.20], "grow": 1.3, "life": [0.06, 0.09], "glow": 2.2, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.24, 1), "size": [0.26, 0.32], "life": 0.06, "glow": 2.8, "tied": 1},
		{"of": "puff", "n": 5, "size": [0.03, 0.05], "grow": 5.0, "speed": [0.5, 1.2], "lean": [80, 90], "even": 1, "off": 0.03, "life": [1.0, 1.8], "thick": 0.36, "hue": STEAM, "rise": 0.25, "drag": 3.0},
	],
	"flash_cinderlock": [
		{"of": "star", "face": "across", "size": [0.22, 0.28], "off": 0.03, "life": [0.05, 0.065], "glow": 2.8, "tied": 1, "hue": Color("ffa040")},
		{"of": "tongue", "face": "along", "n": 2, "lean": [0, 12], "shape": Vector3(1, 0.44, 1), "size": [0.22, 0.32], "life": [0.05, 0.065], "glow": 3.0, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "ember", "n": 7, "size": [0.007, 0.013], "speed": [1.5, 5], "lean": [0, 34], "life": [0.4, 1.1], "glow": 4.4, "hue": Color("ff7a28")},
		{"of": "puff", "n": 4, "size": [0.04, 0.07], "grow": 4.0, "speed": [0.6, 2.0], "lean": [0, 22], "life": [0.6, 1.3], "thick": 0.44, "hue": Color("5c524c"), "rise": 0.5, "drag": 4.0},
	],
	# (and out of its side, both ways)
	"vent": [
		{"of": "puff", "n": 7, "size": [0.025, 0.045], "grow": 5.2, "speed": [2.4, 5.4], "lean": [0, 11], "off": [0.0, 0.05], "life": [0.35, 0.8], "thick": 0.62, "hue": STEAM, "rise": 0.9, "drag": 5.4},
	],
	"flash_wrackham": [
		{"of": "star", "face": "across", "n": 2, "size": [0.17, 0.24], "off": 0.02, "wide": 0.035, "life": [0.045, 0.07], "glow": 2.6, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "tongue", "face": "along", "n": 2, "lean": [2, 13], "shape": Vector3(1, 0.40, 1), "size": [0.20, 0.30], "life": [0.045, 0.07], "glow": 2.7, "tied": 1, "more": Vector3(0, 0.55, 0)},
		{"of": "spark", "n": 6, "size": [0.007, 0.011], "speed": [3, 8], "lean": [0, 28], "life": [0.12, 0.32], "glow": 5.0},
		{"of": "puff", "n": 8, "size": [0.04, 0.07], "grow": 4.8, "speed": [0.6, 2.6], "lean": [0, 26], "off": [0.0, 0.14], "life": [1.0, 2.2], "thick": 0.46, "hue": POWDER, "rise": 0.25, "drag": 3.8},
	],
	"flash_sethar": [
		{"of": "sun", "face": "across", "size": [0.30, 0.36], "grow": 1.15, "off": 0.04, "life": [0.07, 0.09], "glow": 2.5, "tied": 1, "hue": Color("ffcc48")},
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.34, 1), "size": [0.24, 0.30], "life": 0.06, "glow": 3.2, "pale": 0.3, "tied": 1},
		{"of": "ember", "n": 6, "size": [0.006, 0.011], "speed": [1, 4], "lean": [0, 50], "life": [0.5, 1.2], "glow": 4.0, "hue": Color("ffb030")},
	],
	"flash_gutter": [
		{"of": "star", "face": "across", "size": [0.16, 0.32], "off": 0.02, "life": [0.04, 0.08], "glow": 2.5, "tied": 1, "hue": Color("ffa648")},
		{"of": "tongue", "face": "along", "n": 3, "lean": [0, 48], "shape": Vector3(1, 0.42, 1), "size": [0.10, 0.34], "life": [0.04, 0.08], "glow": 2.5, "tied": 1, "more": Vector3(0.2, 0.4, 0)},
		{"of": "spark", "n": 13, "size": [0.006, 0.014], "speed": [2, 9], "lean": [0, 46], "life": [0.15, 0.55], "glow": 5.0, "hue": Color("ffb050")},
		{"of": "puff", "n": 6, "size": [0.04, 0.08], "grow": 4.0, "speed": [0.4, 2.4], "lean": [0, 40], "life": [0.8, 1.9], "thick": 0.56, "hue": Color("3c3733"), "rise": 0.4, "drag": 3.6},
	],
	"flash_tarnish": [
		{"of": "star", "face": "across", "size": [0.13, 0.20], "off": 0.02, "life": [0.04, 0.055], "glow": 2.6, "tied": 1},
		{"of": "tongue", "face": "along", "shape": Vector3(1, 0.34, 1), "size": [0.16, 0.26], "lean": [0, 14], "life": [0.04, 0.055], "glow": 2.6, "tied": 1},
		{"of": "spark", "n": 5, "size": [0.006, 0.010], "speed": [3, 8], "lean": [0, 30], "life": [0.12, 0.32], "glow": 4.6, "hue": Color("8affc0")},
		{"of": "puff", "n": 3, "size": [0.03, 0.05], "grow": 4.2, "speed": [0.6, 2.0], "lean": [0, 22], "life": [0.5, 1.1], "thick": 0.38, "hue": Color("7e8a80"), "rise": 0.35, "drag": 4.0},
	],
	"flash_visitor": [
		{"of": "ring", "face": "across", "size": 0.12, "grow": 2.4, "off": 0.04, "life": 0.13, "glow": 2.4, "tied": 1},
		{"of": "ring", "face": "across", "size": 0.09, "grow": 3.2, "off": 0.16, "life": 0.15, "late": 0.03, "glow": 2.0, "tied": 1},
		{"of": "ring", "face": "across", "size": 0.07, "grow": 4.2, "off": 0.30, "life": 0.17, "late": 0.06, "glow": 1.7, "tied": 1},
		{"of": "glyph", "n": 2, "size": [0.05, 0.08], "speed": [0.3, 1.0], "lean": [30, 90], "off": [0.05, 0.12], "life": [0.22, 0.42], "glow": 1.9, "pale": 0.3},
		{"of": "slab", "face": "across", "size": 0.05, "life": 0.05, "glow": 3.6, "pale": 0.7, "tied": 1},
	],
	"flash_husbandry": [
		{"of": "bow", "face": "across", "n": 2, "size": [0.18, 0.22], "grow": 1.5, "off": 0.03, "life": 0.09, "glow": 1.8, "tied": 1, "hue": Color("ff9a94"), "more": Vector3(0, 0.55, 0)},
		{"of": "slab", "face": "across", "size": 0.06, "life": 0.06, "glow": 3.0, "pale": 0.6, "tied": 1},
		{"of": "puff", "n": 4, "size": [0.025, 0.04], "grow": 4.4, "speed": [1.0, 2.6], "lean": [0, 10], "life": [0.4, 0.8], "thick": 0.44, "hue": STEAM, "rise": -0.2, "drag": 4.6},
	],
	"flash_elder": [
		{"of": "dark", "face": "across", "size": [0.34, 0.42], "grow": 0.55, "off": 0.03, "life": 0.12, "glow": 1.8, "tied": 1, "hue": Color("a060ff")},
		{"of": "ember", "n": 9, "size": [0.008, 0.014], "speed": [-2.2, -0.8], "lean": [40, 90], "off": [0.20, 0.34], "life": [0.12, 0.2], "glow": 3.0, "hue": Color("b080ff"), "fall": 0.0},
		{"of": "puff", "n": 5, "size": [0.05, 0.08], "grow": 3.4, "speed": [0.2, 0.8], "lean": [0, 60], "life": [0.8, 1.6], "thick": 0.72, "hue": Color("0c0812"), "rise": -0.5, "drag": 2.5},
	],
	"flash_nobody": [
		{"of": "star", "face": "across", "size": [0.12, 0.18], "off": 0.02, "life": 0.05, "glow": 2.4, "tied": 1},
		{"of": "puff", "n": 4, "size": [0.03, 0.05], "grow": 4.4, "speed": [0.6, 2.0], "lean": [0, 24], "life": [0.6, 1.3], "thick": 0.44, "hue": SMOKE, "rise": 0.3, "drag": 4.0},
	],
	"flash_light": [{"of": "lamp", "glow": 4.6, "range": 7.0, "life": 0.075, "tied": 1}],
	# black powder: a wall of it, and it stays
	"powder": [
		{"of": "puff", "n": 24, "size": [0.11, 0.21], "grow": 4.4, "speed": [1.2, 9.0], "lean": [0, 24], "off": [0.0, 0.2], "life": [3.2, 7.5], "thick": 0.60, "hue": POWDER, "rise": 0.10, "drag": 3.3, "sail": 1.0, "more": Vector3(0.3, 0.2, 0.2)},
		{"of": "puff", "n": 9, "size": [0.08, 0.13], "grow": 3.0, "speed": [2, 6], "lean": [0, 20], "life": [0.22, 0.45], "heat": 0.95, "thick": 0.6, "hue": POWDER, "drag": 6.0, "more": Vector3(0.3, 0.2, 0.2)},
		{"of": "spark", "n": 18, "size": [0.007, 0.013], "speed": [4, 12], "lean": [0, 26], "life": [0.2, 0.6], "glow": 5.0, "hue": Color("ffb860")},
	],
	# and where the flint falls, beside one's cheek
	"pan": [
		{"of": "star", "size": [0.10, 0.13], "life": 0.06, "glow": 2.6, "hue": Color("ffd890")},
		{"of": "spark", "n": 6, "size": [0.005, 0.009], "speed": [1, 3.4], "lean": [0, 60], "life": [0.15, 0.4], "glow": 5.0, "hue": Color("ffc870")},
		{"of": "puff", "n": 5, "size": [0.03, 0.05], "grow": 4.4, "speed": [0.6, 1.8], "lean": [0, 30], "life": [0.9, 2.0], "thick": 0.5, "hue": POWDER, "rise": 0.5, "drag": 3.0},
	],
	"thoomp": [
		{"of": "ring", "face": "across", "size": 0.16, "grow": 3.4, "off": 0.06, "life": 0.16, "glow": 0.9, "hue": Color("d8d0c0"), "tied": 1},
		{"of": "puff", "n": 12, "even": 1, "size": [0.05, 0.08], "grow": 4.2, "speed": [1.2, 2.0], "lean": [42, 56], "off": 0.04, "life": [0.9, 1.7], "thick": 0.46, "hue": SMOKE, "rise": 0.2, "drag": 3.4},
	],
	"barrel_smoke": [{"of": "puff", "size": [0.012, 0.02], "grow": 5.5, "speed": [0.02, 0.12], "lean": [0, 60], "life": [0.9, 1.7], "thick": 0.34, "hue": SMOKE, "rise": 0.7, "drag": 1.6}],
	# what one has when a rail gun has let go: rings all the way down
	"rail_ring": [{"of": "ring", "face": "across", "size": 0.16, "grow": 3.6, "life": [0.26, 0.46], "glow": 1.8}],
	"rail_glyph": [{"of": "slab", "n": 0.7, "size": [0.02, 0.035], "speed": [0.2, 1.1], "lean": 90, "life": [0.25, 0.55], "glow": 1.9, "pale": 0.2}],

	# ---------------------------------------------------------------- out of the side of it
	"case_short": [{"of": "case", "shape": Vector3(1, 1, 1.9), "size": [0.012, 0.013], "speed": [1.7, 2.7], "lean": [0, 15], "life": [20, 30], "hue": BRASS, "shade": 0.08}],
	"case_long": [{"of": "case", "shape": Vector3(1, 1, 3.5), "size": [0.013, 0.014], "speed": [1.7, 2.9], "lean": [0, 14], "life": [20, 30], "hue": BRASS, "shade": 0.08}],
	"case_large": [{"of": "case", "shape": Vector3(1, 1, 3.8), "size": 0.019, "speed": [1.4, 2.3], "lean": [0, 12], "life": [24, 34], "hue": BRASS, "shade": 0.08}],
	"case_belt": [
		{"of": "case", "shape": Vector3(1, 1, 3.0), "size": 0.015, "speed": [2.0, 3.2], "lean": [0, 13], "life": [14, 22], "hue": BRASS, "shade": 0.08},
		{"of": "chip", "n": 0.8, "shape": Vector3(1.2, 0.5, 0.8), "size": 0.013, "speed": [1.4, 2.6], "lean": [0, 22], "life": [6, 11], "hue": Color("40424a")},
	],
	"hull": [{"of": "hull", "shape": Vector3(1, 1, 2.6), "size": 0.023, "speed": [1.5, 2.4], "lean": [0, 13], "life": [24, 34], "hue": Color("b02a22"), "shade": 0.1}],
	"hull_blue": [{"of": "hull", "shape": Vector3(1, 1, 2.6), "size": 0.023, "speed": [1.5, 2.4], "lean": [0, 13], "life": [24, 34], "hue": Color("2c4a8c"), "shade": 0.1}],
	"hull_green": [{"of": "hull", "shape": Vector3(1, 1, 2.6), "size": 0.023, "speed": [1.5, 2.4], "lean": [0, 13], "life": [24, 34], "hue": Color("3a6a34"), "shade": 0.1}],
	"bomb_case": [{"of": "case", "shape": Vector3(1, 1, 1.7), "size": 0.042, "speed": [0.8, 1.4], "lean": [0, 10], "life": [24, 34], "hue": Color("8a7a44")}],

	# ---------------------------------------------------------------- current
	"prong": [{"of": "spark", "n": 1.4, "size": [0.005, 0.009], "speed": [0.3, 1.5], "lean": [0, 130], "life": [0.25, 0.7], "glow": 6.0, "pale": 0.2}],
	"touch": [
		{"of": "star", "size": [0.30, 0.38], "grow": 1.3, "life": 0.07, "glow": 3.4, "pale": 0.4},
		{"of": "star", "size": [0.40, 0.52], "life": 0.05, "late": 0.055, "glow": 2.6, "pale": 0.1},
		{"of": "star", "size": [0.18, 0.28], "life": 0.05, "late": 0.13, "glow": 2.6, "pale": 0.5},
		{"of": "spark", "n": 20, "size": [0.008, 0.014], "speed": [1.2, 5.6], "lean": [0, 100], "life": [0.4, 1.1], "glow": 6.5, "pale": 0.25},
		{"of": "ember", "n": 7, "size": [0.006, 0.010], "speed": [0.6, 2.4], "lean": [0, 90], "life": [0.4, 0.9], "glow": 4.0, "hue": Color("ffb060"), "fall": 2.0},
		{"of": "lamp", "glow": 2.0, "range": 6.0, "life": 0.22, "off": 0.5, "heat": 0.55},
	],
	"singe": [
		{"of": "puff", "size": [0.03, 0.05], "grow": 4.4, "speed": [0.05, 0.25], "lean": [0, 45], "life": [0.9, 1.9], "thick": 0.62, "hue": Color("8a8680"), "rise": 0.75, "drag": 1.4},
		{"of": "ember", "n": 0.25, "size": [0.005, 0.008], "speed": [0.1, 0.5], "lean": [0, 60], "life": [0.3, 0.7], "glow": 3.6, "hue": Color("ff9040")},
	],
	"spit": [
		{"of": "star", "size": [0.10, 0.15], "life": 0.05, "glow": 3.0, "pale": 0.3},
		{"of": "spark", "n": 8, "size": [0.006, 0.011], "speed": [1, 4], "lean": [0, 80], "life": [0.25, 0.7], "glow": 6.0, "pale": 0.2},
		{"of": "lamp", "glow": 2.6, "range": 4.0, "life": 0.10, "heat": 0.4},
	],

	# ---------------------------------------------------------------- against a block, by what that is made of
	"hit_stone": [
		{"of": "chip", "n": 7, "size": [0.010, 0.030], "speed": [1.2, 5.0], "lean": [0, 66], "life": [0.8, 2.2], "hue": "block", "shade": 0.3},
		{"of": "puff", "n": 6, "size": [0.05, 0.11], "grow": 3.4, "speed": [0.4, 2.8], "lean": [0, 36], "life": [0.5, 1.4], "thick": 0.68, "hue": "block", "pale": 0.26, "rise": 0.1, "drag": 4.0},
		{"of": "spark", "n": 2, "size": [0.006, 0.010], "speed": [2, 6], "lean": [0, 60], "life": [0.12, 0.3], "glow": 5.0, "hue": Color("ffd090")},
	],
	"hit_wood": [
		{"of": "chip", "n": 8, "shape": Vector3(0.4, 0.4, 2.6), "size": [0.010, 0.020], "speed": [1.2, 4.6], "lean": [0, 58], "life": [0.9, 2.4], "hue": "block", "pale": 0.12, "shade": 0.3},
		{"of": "puff", "n": 4, "size": [0.04, 0.08], "grow": 3.2, "speed": [0.3, 1.8], "lean": [0, 32], "life": [0.4, 1.0], "thick": 0.52, "hue": "block", "pale": 0.3, "drag": 4.0},
	],
	"hit_metal": [
		{"of": "star", "size": [0.10, 0.17], "off": 0.02, "life": 0.05, "glow": 2.8, "hue": Color("ffd8a0")},
		{"of": "spark", "n": 14, "size": [0.006, 0.012], "speed": [2.5, 9.5], "lean": [0, 76], "life": [0.2, 0.7], "glow": 6.5, "hue": Color("ffc070")},
		{"of": "lamp", "glow": 0.9, "range": 3.0, "life": 0.07, "off": 0.3, "hue": Color("ffc890")},
	],
	"hit_glass": [
		{"of": "shard", "n": 11, "shape": Vector3(1, 0.3, 1.5), "size": [0.010, 0.028], "speed": [1.0, 4.4], "lean": [0, 74], "life": [1.0, 2.6], "hue": Color("bfe6f0")},
		{"of": "puff", "n": 2, "size": [0.02, 0.04], "grow": 3.0, "speed": [0.4, 1.2], "lean": [0, 40], "life": [0.3, 0.6], "thick": 0.30, "hue": Color("e8f6fa"), "drag": 4.0},
	],
	"hit_soil": [
		{"of": "chip", "n": 9, "size": [0.012, 0.036], "speed": [1.4, 4.6], "lean": [0, 44], "life": [0.6, 1.6], "hue": "block", "shade": 0.35},
		{"of": "puff", "n": 6, "size": [0.06, 0.12], "grow": 3.2, "speed": [0.6, 3.2], "lean": [0, 26], "life": [0.5, 1.3], "thick": 0.64, "hue": "block", "pale": 0.12, "drag": 4.4, "rise": -0.4},
	],
	"hit_leaves": [
		{"of": "flake", "n": 9, "shape": Vector3(1, 0.2, 1), "size": [0.018, 0.034], "speed": [0.6, 2.6], "lean": [0, 80], "life": [1.2, 2.8], "hue": "block", "shade": 0.35},
	],
	"hit_flesh": [
		{"of": "drop", "n": 8, "size": [0.010, 0.022], "speed": [0.8, 3.2], "lean": [0, 60], "life": [0.9, 2.0], "hue": RED, "shade": 0.3},
		{"of": "puff", "n": 2, "size": [0.03, 0.05], "grow": 3.0, "speed": [0.2, 0.9], "lean": [0, 40], "life": [0.4, 0.8], "thick": 0.4, "hue": Color("6a2a28"), "drag": 4.0},
	],
	"hit_water": [
		{"of": "drop", "n": 13, "size": [0.010, 0.022], "speed": [1.6, 4.6], "lean": [0, 24], "life": [0.6, 1.1], "hue": Color("bcdcf0"), "shade": 0.15},
		{"of": "ring", "face": "down", "size": 0.16, "grow": 5.0, "off": 0.02, "life": 0.6, "glow": 0.55, "hue": Color("d8ecf8")},
	],

	# ---------------------------------------------------------------- against anything, by what it was
	"do_fire": [
		{"of": "puff", "n": 8, "size": [0.05, 0.10], "grow": 1.7, "speed": [0.4, 2.2], "lean": [0, 70], "life": [0.3, 0.6], "heat": 1.0, "thick": 0.45, "hue": SOOT, "rise": 2.4, "drag": 4.0},
		{"of": "ember", "n": 8, "size": [0.006, 0.012], "speed": [0.8, 3.4], "lean": [0, 70], "life": [0.5, 1.3], "glow": 4.6, "hue": FIRE},
		{"of": "lamp", "glow": 2.2, "range": 5.0, "life": 0.35, "heat": 0.3, "hue": FIRE},
	],
	"do_cold": [
		{"of": "crystal", "face": "along", "n": 8, "shape": Vector3(1, 0.32, 1), "size": [0.10, 0.26], "lean": [6, 82], "life": [0.35, 0.9], "glow": 1.1, "hue": Color("90ccf4")},
		{"of": "shard", "n": 9, "shape": Vector3(0.7, 0.7, 1.7), "size": [0.008, 0.018], "speed": [0.8, 3.8], "lean": [0, 80], "life": [0.9, 2.2], "hue": FROST, "glow": 0.12},
		{"of": "puff", "n": 7, "size": [0.05, 0.09], "grow": 3.6, "speed": [0.3, 1.6], "lean": [0, 80], "life": [0.7, 1.6], "thick": 0.42, "hue": FROST, "rise": -0.5, "drag": 3.4},
		{"of": "lamp", "glow": 1.4, "range": 4.0, "life": 0.2, "hue": Color("a0d8ff")},
	],
	"do_acid": [
		{"of": "splat", "size": [0.18, 0.26], "life": 0.12, "grow": 1.4, "glow": 1.2, "hue": SOUR},
		{"of": "drop", "n": 15, "size": [0.010, 0.024], "speed": [0.8, 4.0], "lean": [0, 74], "life": [0.7, 1.9], "hue": SOUR, "glow": 0.35, "shade": 0.25},
		{"of": "puff", "n": 6, "size": [0.04, 0.07], "grow": 3.6, "speed": [0.2, 0.9], "lean": [0, 50], "life": [0.8, 1.9], "thick": 0.36, "hue": Color("b8cc70"), "rise": 0.5, "drag": 2.6},
	],
	"do_plasma": [
		{"of": "star", "size": [0.34, 0.44], "grow": 1.3, "off": 0.03, "life": 0.09, "glow": 3.0, "pale": 0.2},
		{"of": "ring", "size": 0.20, "grow": 3.4, "off": 0.03, "life": 0.20, "glow": 1.9},
		{"of": "spark", "n": 16, "size": [0.008, 0.014], "speed": [1.4, 6.0], "lean": [0, 84], "life": [0.25, 0.8], "glow": 5.5},
		{"of": "puff", "n": 5, "size": [0.04, 0.07], "grow": 3.8, "speed": [0.3, 1.2], "lean": [0, 50], "life": [0.6, 1.3], "thick": 0.36, "hue": Color("5a5660"), "rise": 0.7, "drag": 3.0},
		{"of": "lamp", "glow": 4.0, "range": 6.5, "life": 0.22, "off": 0.15},
	],
	"do_beam": [
		{"of": "star", "size": [0.09, 0.14], "off": 0.01, "life": 0.07, "glow": 3.2, "pale": 0.3},
		{"of": "spark", "n": 3, "size": [0.005, 0.009], "speed": [1.4, 5.0], "lean": [0, 74], "life": [0.15, 0.45], "glow": 5.0},
		{"of": "puff", "n": 1, "size": [0.02, 0.035], "grow": 4.4, "speed": [0.1, 0.5], "lean": [0, 40], "life": [0.6, 1.2], "thick": 0.32, "hue": SMOKE, "rise": 0.8, "drag": 2.0},
	],
	"do_sonic": [
		{"of": "ring", "face": "across", "size": 0.16, "grow": 4.0, "off": 0.03, "life": 0.18, "glow": 1.3},
		{"of": "ring", "face": "across", "size": 0.16, "grow": 5.4, "off": 0.04, "life": 0.22, "late": 0.06, "glow": 1.1},
		{"of": "wave", "face": "across", "size": 0.40, "grow": 1.8, "off": 0.02, "life": 0.26, "late": 0.03, "glow": 1.0},
		{"of": "puff", "n": 7, "even": 1, "size": [0.03, 0.05], "grow": 3.6, "speed": [1.2, 2.2], "lean": 86, "off": 0.05, "life": [0.4, 0.8], "thick": 0.34, "hue": "block", "pale": 0.3, "drag": 4.4},
	],
	"do_force": [
		{"of": "ring", "face": "across", "size": 0.30, "grow": 5.0, "off": 0.03, "life": 0.24, "glow": 1.3, "pale": 0.4},
		{"of": "cross", "size": 0.30, "off": 0.02, "life": 0.06, "glow": 2.0, "pale": 0.5},
		{"of": "puff", "n": 14, "even": 1, "size": [0.05, 0.09], "grow": 3.8, "speed": [2.4, 4.6], "lean": [78, 88], "off": 0.06, "life": [0.5, 1.0], "thick": 0.44, "hue": "block", "pale": 0.25, "drag": 5.0},
		{"of": "chip", "n": 8, "size": [0.012, 0.034], "speed": [2.0, 5.6], "lean": [20, 80], "life": [0.8, 1.9], "hue": "block", "shade": 0.3},
	],
	"do_toxin": [
		{"of": "puff", "n": 8, "size": [0.04, 0.08], "grow": 3.8, "speed": [0.2, 1.2], "lean": [0, 70], "life": [0.9, 2.2], "thick": 0.40, "hue": VENOM, "rise": 0.15, "drag": 3.0},
		{"of": "drop", "n": 7, "size": [0.008, 0.016], "speed": [0.6, 2.6], "lean": [0, 70], "life": [0.7, 1.6], "hue": Color("9cc040"), "shade": 0.25},
	],
	"do_blunt": [
		{"of": "star", "size": [0.14, 0.20], "life": 0.05, "glow": 0.9, "hue": Color("fff6e4")},
		{"of": "puff", "n": 4, "size": [0.03, 0.06], "grow": 3.2, "speed": [0.4, 1.6], "lean": [0, 80], "life": [0.3, 0.7], "thick": 0.34, "hue": Color("c0b6a6"), "drag": 4.4},
	],
	"do_edge": [{"of": "slash", "size": [0.40, 0.52], "life": 0.10, "glow": 1.5, "hue": Color("f4f8ff")}],
	"do_point": [{"of": "star", "size": [0.09, 0.13], "life": 0.05, "glow": 1.4, "hue": Color("f4f8ff")}],
	"do_lead": [{"of": "puff", "n": 3, "size": [0.025, 0.045], "grow": 3.0, "speed": [0.4, 1.8], "lean": [0, 40], "life": [0.25, 0.6], "thick": 0.34, "hue": Color("b0a89c"), "drag": 5.0}],
	# a lash leaves a line in the air
	"mist": [
		{"of": "puff", "size": [0.018, 0.034], "grow": 3.2, "speed": [0.1, 0.7], "lean": [0, 70], "life": [0.35, 0.8], "thick": 0.60, "hue": Color("8a1018"), "drag": 4.0, "rise": -0.4},
		{"of": "drop", "n": 1.2, "size": [0.005, 0.010], "speed": [0.6, 2.6], "lean": [0, 80], "life": [0.5, 1.2], "hue": RED, "shade": 0.3},
	],
	"crackle_air": [{"of": "slash", "size": 0.30, "life": 0.07, "glow": 1.0, "hue": Color("fff4e0")}],

	# ---------------------------------------------------------------- all at once
	"blast": [
		{"of": "star", "size": [2.6, 3.2], "grow": 1.2, "life": 0.07, "glow": 3.6, "hue": Color("ffe0a0"), "more": Vector3(0, 1, 0)},
		{"of": "puff", "n": 36, "size": [0.24, 0.52], "grow": 2.1, "speed": [2.0, 12.5], "lean": [0, 98], "off": [0.0, 0.4], "life": [0.45, 1.15], "heat": 1.0, "thick": 0.76, "hue": Color("38332f"), "rise": 1.8, "drag": 5.2, "more": Vector3(0.5, 0.8, 0.6)},
		{"of": "puff", "n": 22, "size": [0.34, 0.64], "grow": 2.5, "speed": [0.6, 3.6], "lean": [0, 80], "off": [0.0, 0.9], "life": [2.4, 5.6], "late": [0.10, 0.35], "thick": 0.66, "hue": Color("5a534d"), "rise": 0.7, "drag": 2.0, "sail": 1.0, "more": Vector3(0.5, 0.8, 0.4)},
		{"of": "chip", "n": 30, "size": [0.02, 0.08], "speed": [4, 12], "lean": [0, 72], "life": [1.4, 3.6], "hue": "block", "shade": 0.35, "more": Vector3(0.8, 0.5, 0.4)},
		{"of": "spark", "n": 34, "size": [0.012, 0.022], "speed": [6, 18], "lean": [0, 88], "life": [0.3, 1.0], "glow": 6.0, "hue": Color("ffb858"), "more": Vector3(0.8, 0.2, 0.4)},
		{"of": "ember", "n": 22, "size": [0.012, 0.022], "speed": [2, 8], "lean": [0, 80], "life": [1.0, 2.8], "glow": 4.2, "hue": Color("ff8030")},
		{"of": "lamp", "glow": 7.0, "range": 14.0, "life": 0.42, "off": 0.6, "hue": Color("ffc078"), "more": Vector3(0, 0.6, 0)},
	],
	# along the ground it runs in a ring, and takes the dust with it
	"blast_low": [
		{"of": "ring", "face": "down", "size": 1.0, "grow": 6.4, "life": 0.26, "glow": 1.3, "hue": Color("ffd8a0"), "more": Vector3(0, 1, 0)},
		{"of": "puff", "n": 30, "even": 1, "size": [0.14, 0.27], "grow": 3.6, "speed": [8.0, 14.0], "lean": [80, 88], "life": [0.7, 1.6], "thick": 0.54, "hue": "block", "pale": 0.25, "drag": 4.8, "more": Vector3(0.4, 0.8, 0.8)},
	],
	"blast_high": [
		{"of": "ring", "size": 1.0, "grow": 5.0, "life": 0.20, "glow": 1.1, "hue": Color("ffe2b8"), "more": Vector3(0, 1, 0)},
	],
	# a small one, in somebody's hands
	"backfire": [
		{"of": "star", "size": [0.30, 0.40], "life": 0.07, "glow": 3.0, "hue": Color("ffb860")},
		{"of": "puff", "n": 10, "size": [0.06, 0.11], "grow": 2.4, "speed": [0.6, 2.8], "lean": [0, 110], "life": [0.3, 0.7], "heat": 1.0, "thick": 0.6, "hue": SOOT, "rise": 2.0, "drag": 4.0},
		{"of": "spark", "n": 18, "size": [0.007, 0.013], "speed": [2, 7], "lean": [0, 120], "life": [0.2, 0.8], "glow": 5.5, "hue": Color("ffb050")},
		{"of": "lamp", "glow": 4.0, "range": 6.0, "life": 0.25, "hue": FIRE},
	],

	# ---------------------------------------------------------------- behind something on its way
	"trail_ball": [
		{"of": "ember", "n": 1.6, "size": [0.018, 0.045], "speed": [0.0, 0.7], "lean": [0, 180], "wide": 0.04, "life": [0.16, 0.50], "glow": 1.7, "fall": 0.0, "drag": 3.0, "sail": 0.0},
		{"of": "ring", "face": "across", "n": 0.16, "size": 0.16, "grow": 2.4, "life": 0.22, "glow": 1.3},
	],
	"trail_smoke": [
		{"of": "puff", "size": [0.04, 0.06], "grow": 3.6, "speed": [0.0, 0.3], "lean": [0, 180], "life": [0.6, 1.3], "thick": 0.40, "hue": SMOKE, "rise": 0.2},
		{"of": "spark", "n": 0.4, "size": [0.005, 0.009], "speed": [0.4, 1.4], "lean": [90, 180], "life": [0.15, 0.4], "glow": 5.0, "hue": FIRE},
	],
	# (this one is not behind it: this is it)
	"tongue_fire": [
		{"of": "puff", "n": 1.0, "size": [0.06, 0.11], "grow": 4.0, "speed": [1.0, 5.5], "lean": [0, 14], "life": [0.30, 0.55], "heat": 1.0, "thick": 0.42, "hue": SOOT, "rise": 1.6, "drag": 1.8},
		{"of": "ember", "n": 0.35, "size": [0.006, 0.011], "speed": [2, 6], "lean": [0, 24], "life": [0.4, 1.0], "glow": 4.4, "hue": FIRE},
	],
	"trail_cold": [
		{"of": "puff", "size": [0.03, 0.06], "grow": 3.2, "speed": [0.0, 0.4], "lean": [0, 180], "life": [0.3, 0.9], "thick": 0.42, "hue": FROST, "rise": -0.4},
		{"of": "flake", "n": 0.9, "size": [0.010, 0.022], "speed": [0.1, 0.8], "lean": [0, 180], "life": [0.5, 1.1], "hue": FROST, "glow": 0.3},
	],
	"trail_acid": [
		{"of": "drop", "n": 1.0, "size": [0.010, 0.026], "speed": [0.0, 0.8], "lean": [0, 180], "life": [0.5, 1.0], "hue": SOUR, "glow": 0.35, "shade": 0.3},
		{"of": "puff", "n": 0.4, "size": [0.03, 0.05], "grow": 2.8, "life": [0.4, 0.9], "thick": 0.36, "hue": Color("b8cc70")},
	],
	"trail_toxin": [{"of": "puff", "size": [0.02, 0.04], "grow": 3.4, "speed": [0.0, 0.3], "lean": [0, 180], "life": [0.5, 1.0], "thick": 0.34, "hue": VENOM}],
	"trail_sonic": [{"of": "ring", "face": "across", "size": [0.15, 0.18], "grow": 3.8, "life": 0.24, "glow": 1.9}],
	"trail_force": [
		{"of": "wave", "face": "across", "size": 0.46, "grow": 2.0, "life": 0.17, "glow": 1.3, "pale": 0.5},
		{"of": "ring", "face": "across", "size": 0.28, "grow": 2.6, "life": 0.16, "glow": 1.7, "pale": 0.3},
		{"of": "puff", "n": 0.5, "size": [0.03, 0.05], "grow": 3.0, "speed": [0.4, 1.6], "lean": [60, 120], "life": [0.2, 0.5], "thick": 0.30, "hue": Color("d8d4cc"), "drag": 3.0},
	],
	"trail_shock": [{"of": "spark", "n": 1.0, "size": [0.006, 0.010], "speed": [0.6, 2.6], "lean": [0, 180], "life": [0.12, 0.35], "glow": 6.0, "pale": 0.2}],

	# ---------------------------------------------------------------- what goes on for a while
	"wall_fire": [
		{"of": "flame", "face": "along", "n": 0.9, "shape": Vector3(1, 0.55, 1), "size": [0.16, 0.42], "lean": [0, 12], "wide": 0.14, "life": [0.12, 0.24], "grow": 1.2, "glow": 1.7, "hue": Color("ff7a1c"), "shade": 0.2},
		{"of": "puff", "n": 0.6, "size": [0.06, 0.12], "grow": 0.45, "speed": [0.1, 0.6], "lean": [0, 70], "wide": 0.16, "life": [0.35, 0.7], "heat": 0.85, "thick": 0.4, "hue": SOOT, "rise": 3.0, "drag": 2.4},
		{"of": "puff", "n": 0.12, "size": [0.07, 0.10], "grow": 3.6, "speed": [0.1, 0.4], "off": 0.2, "wide": 0.12, "life": [1.0, 2.0], "thick": 0.42, "hue": SOOT, "rise": 1.3, "drag": 1.6},
		{"of": "ember", "n": 0.18, "size": [0.006, 0.011], "speed": [0.3, 1.2], "lean": [0, 60], "wide": 0.14, "life": [0.6, 1.4], "glow": 4.4, "hue": FIRE},
	],
	"beam_light": [
		{"of": "lamp", "glow": 1.9, "range": 4.6, "life": 0.15, "off": 0.25, "pale": 0.1},
		{"of": "star", "size": [0.16, 0.24], "off": 0.03, "life": 0.11, "glow": 2.4, "pale": 0.25},
	],
	"wall_light": [{"of": "lamp", "glow": 1.5, "range": 4.6, "life": 0.13, "off": 0.25, "heat": 0.35, "hue": FIRE}],
	"wall_fizz": [
		{"of": "puff", "size": [0.02, 0.035], "grow": 3.6, "speed": [0.1, 0.4], "lean": [0, 40], "wide": 0.10, "life": [0.6, 1.4], "thick": 0.32, "hue": Color("b8cc70"), "rise": 0.6, "drag": 2.0},
		{"of": "drop", "n": 0.4, "size": [0.005, 0.010], "speed": [0.4, 1.3], "lean": [0, 50], "wide": 0.08, "life": [0.3, 0.7], "hue": SOUR, "glow": 0.4},
	],
	"wall_cold": [{"of": "puff", "size": [0.04, 0.06], "grow": 3.0, "speed": [0.02, 0.2], "lean": [0, 60], "wide": 0.16, "life": [0.7, 1.5], "thick": 0.28, "hue": FROST, "rise": -0.35, "drag": 2.0}],

	# on somebody: once for each place on their skin (`BloomBlaze::suffer` asks for these by name)
	"burning": [
		{"of": "flame", "face": "along", "n": 1.3, "shape": Vector3(1, 0.52, 1), "size": [0.16, 0.42], "lean": [0, 16], "life": [0.12, 0.24], "grow": 1.25, "glow": 1.5, "hue": Color("ff6a14"), "shade": 0.2},
		{"of": "puff", "n": 0.45, "size": [0.05, 0.12], "grow": 0.35, "speed": [0.1, 0.7], "lean": [0, 50], "life": [0.28, 0.60], "heat": 0.80, "thick": 0.5, "hue": SOOT, "rise": 5.5, "drag": 2.4},
		{"of": "puff", "n": 0.10, "size": [0.08, 0.12], "grow": 3.8, "speed": [0.1, 0.4], "off": 0.15, "life": [1.1, 2.4], "thick": 0.66, "hue": SOOT, "rise": 1.5, "drag": 1.6},
		{"of": "ember", "n": 0.12, "size": [0.007, 0.013], "speed": [0.3, 1.4], "lean": [0, 60], "life": [0.6, 1.5], "glow": 4.4, "hue": FIRE},
	],
	"frozen": [
		{"of": "flake", "n": 0.7, "size": [0.006, 0.012], "speed": [0.0, 0.3], "lean": [0, 80], "life": [0.8, 1.6], "hue": FROST, "glow": 0.2},
		{"of": "puff", "n": 0.5, "size": [0.03, 0.05], "grow": 3.2, "speed": [0.05, 0.25], "lean": [0, 60], "life": [0.7, 1.4], "thick": 0.28, "hue": FROST, "rise": -0.5, "drag": 2.0},
	],
	"eaten": [
		{"of": "drop", "n": 0.5, "size": [0.006, 0.013], "speed": [0.0, 0.4], "lean": [0, 60], "life": [0.6, 1.4], "hue": SOUR, "glow": 0.35},
		{"of": "puff", "n": 0.6, "size": [0.02, 0.04], "grow": 3.6, "speed": [0.05, 0.3], "lean": [0, 40], "life": [0.6, 1.4], "thick": 0.32, "hue": Color("b8cc70"), "rise": 0.6, "drag": 1.8},
	],

	# ---------------------------------------------------------------- on somebody who was put together
	# what comes off them, by what they are cased in (`Skin` in `life/iron.rs`): first when it holds, and then when it gives. Whatever has
	# no colour here has that of their own paint
	"iron_porcelain": [
		{"of": "shard", "n": 5, "shape": Vector3(1, 0.24, 1.2), "size": [0.007, 0.018], "speed": [0.8, 3.0], "lean": [0, 70], "life": [5, 12], "shade": 0.06},
		{"of": "puff", "n": 2, "size": [0.02, 0.035], "grow": 3.2, "speed": [0.2, 0.9], "lean": [0, 60], "life": [0.35, 0.8], "thick": 0.32, "hue": BISCUIT, "drag": 4.0},
	],
	"iron_porcelain_gives": [
		{"of": "shard", "n": 24, "shape": Vector3(1.2, 0.20, 1.4), "size": [0.010, 0.042], "speed": [1.0, 4.4], "lean": [0, 82], "life": [9, 20], "shade": 0.08},
		{"of": "chip", "n": 9, "size": [0.006, 0.016], "speed": [0.8, 3.6], "lean": [0, 80], "life": [4, 9], "hue": BISCUIT, "shade": 0.12},
		{"of": "puff", "n": 5, "size": [0.03, 0.06], "grow": 3.8, "speed": [0.3, 1.5], "lean": [0, 70], "life": [0.6, 1.4], "thick": 0.40, "hue": BISCUIT, "drag": 3.6},
	],
	"iron_lacquer": [
		{"of": "flake", "n": 4, "size": [0.007, 0.014], "speed": [0.5, 2.2], "lean": [0, 70], "life": [1.0, 2.2], "shade": 0.10},
		{"of": "chip", "n": 2, "shape": Vector3(1.2, 0.3, 0.9), "size": [0.006, 0.012], "speed": [0.8, 2.8], "lean": [0, 60], "life": [2.0, 4.5], "shade": 0.10},
	],
	"iron_lacquer_gives": [
		{"of": "chip", "n": 13, "shape": Vector3(1.5, 0.28, 1.0), "size": [0.010, 0.030], "speed": [1.0, 4.2], "lean": [0, 78], "life": [6, 13], "shade": 0.10},
		{"of": "flake", "n": 12, "size": [0.008, 0.018], "speed": [0.6, 2.6], "lean": [0, 80], "life": [1.4, 3.0], "shade": 0.14},
		{"of": "puff", "n": 2, "size": [0.02, 0.04], "grow": 3.4, "speed": [0.2, 0.9], "lean": [0, 60], "life": [0.4, 0.9], "thick": 0.26, "hue": BISCUIT, "drag": 4.0},
	],
	"iron_casting": [
		{"of": "chip", "n": 4, "size": [0.006, 0.014], "speed": [0.9, 3.0], "lean": [0, 66], "life": [2.0, 5.0], "shade": 0.12},
		{"of": "puff", "n": 2, "size": [0.02, 0.035], "grow": 3.0, "speed": [0.2, 0.9], "lean": [0, 60], "life": [0.35, 0.8], "thick": 0.28, "hue": Color("bdb6a8"), "drag": 4.0},
	],
	"iron_casting_gives": [
		{"of": "chip", "n": 15, "shape": Vector3(1.2, 0.6, 1.0), "size": [0.010, 0.034], "speed": [1.0, 4.2], "lean": [0, 78], "life": [6, 13], "shade": 0.14},
		{"of": "chip", "n": 3, "shape": Vector3(0.6, 0.6, 1.8), "size": [0.008, 0.013], "speed": [1.0, 3.2], "lean": [0, 70], "life": [6, 13], "hue": BRASS, "shade": 0.1},
		{"of": "puff", "n": 3, "size": [0.03, 0.05], "grow": 3.4, "speed": [0.3, 1.2], "lean": [0, 66], "life": [0.5, 1.1], "thick": 0.34, "hue": Color("bdb6a8"), "drag": 4.0},
	],
	"iron_plate": [
		{"of": "star", "size": [0.09, 0.15], "off": 0.02, "life": 0.05, "glow": 2.4, "hue": Color("ffd8a0")},
		{"of": "spark", "n": 8, "size": [0.005, 0.010], "speed": [1.4, 5.6], "lean": [10, 82], "life": [0.15, 0.5], "glow": 5.0, "hue": Color("ffc070")},
	],
	"iron_plate_gives": [
		{"of": "star", "size": [0.16, 0.24], "off": 0.02, "life": 0.06, "glow": 2.8, "hue": Color("ffd8a0")},
		{"of": "spark", "n": 17, "size": [0.006, 0.012], "speed": [1.6, 6.8], "lean": [0, 84], "life": [0.2, 0.7], "glow": 5.2, "hue": Color("ffc070")},
		{"of": "flake", "n": 9, "size": [0.008, 0.018], "speed": [0.6, 2.4], "lean": [0, 80], "life": [1.2, 2.6], "shade": 0.10},
		{"of": "chip", "n": 2, "shape": Vector3(0.8, 0.8, 1.1), "size": [0.016, 0.022], "speed": [1.2, 3.6], "lean": [0, 60], "life": [9, 18], "hue": Color("6a6660")},
	],
	"iron_sheet": [
		{"of": "spark", "n": 3, "size": [0.005, 0.008], "speed": [1.0, 3.8], "lean": [0, 78], "life": [0.12, 0.35], "glow": 4.4, "hue": Color("ffc888")},
		{"of": "flake", "n": 5, "size": [0.007, 0.015], "speed": [0.5, 2.2], "lean": [0, 76], "life": [1.0, 2.2], "shade": 0.12},
	],
	"iron_sheet_gives": [
		{"of": "chip", "n": 8, "shape": Vector3(1.8, 0.14, 1.2), "size": [0.014, 0.038], "speed": [1.0, 3.8], "lean": [0, 78], "life": [7, 15], "shade": 0.12},
		{"of": "chip", "n": 5, "shape": Vector3(0.5, 0.5, 1.6), "size": [0.007, 0.011], "speed": [1.0, 3.4], "lean": [0, 74], "life": [7, 15], "hue": BRASS, "shade": 0.1},
		{"of": "spark", "n": 7, "size": [0.005, 0.010], "speed": [1.2, 4.6], "lean": [0, 82], "life": [0.15, 0.5], "glow": 4.8, "hue": Color("ffc888")},
		{"of": "flake", "n": 10, "size": [0.008, 0.017], "speed": [0.6, 2.4], "lean": [0, 80], "life": [1.2, 2.6], "shade": 0.14},
	],
	# it has gone in as far as something that was live
	"iron_short": [
		{"of": "star", "size": [0.14, 0.22], "off": 0.02, "life": 0.06, "glow": 3.0, "pale": 0.3, "hue": Color("8fd0ff")},
		{"of": "spark", "n": 11, "size": [0.005, 0.010], "speed": [0.8, 4.2], "lean": [0, 86], "life": [0.25, 0.8], "glow": 6.0, "pale": 0.35, "hue": Color("8fd0ff")},
	],
	# a joint lets go of what it held
	"limb_off": [
		{"of": "star", "size": [0.26, 0.36], "life": 0.07, "glow": 3.2, "pale": 0.3, "hue": Color("8fd0ff")},
		{"of": "lamp", "glow": 2.2, "range": 5.0, "life": 0.16, "off": 0.15, "heat": 0.5, "hue": Color("8fd0ff")},
		{"of": "spark", "n": 30, "size": [0.006, 0.012], "speed": [1.0, 6.0], "lean": [0, 88], "life": [0.35, 1.1], "glow": 6.0, "pale": 0.35, "hue": Color("8fd0ff")},
		{"of": "chip", "n": 11, "size": [0.010, 0.032], "speed": [1.2, 4.6], "lean": [0, 80], "life": [8, 16], "shade": 0.12},
		{"of": "chip", "n": 7, "shape": Vector3(0.4, 0.4, 2.6), "size": [0.008, 0.012], "speed": [1.0, 3.8], "lean": [0, 76], "life": [8, 16], "hue": BRASS, "shade": 0.12},
		{"of": "puff", "n": 4, "size": [0.04, 0.07], "grow": 4.0, "speed": [0.2, 1.1], "lean": [0, 70], "life": [0.8, 1.8], "thick": 0.44, "hue": SOOT, "rise": 0.8, "drag": 2.6},
	],
	# the lamp behind an eye
	"lamp_goes": [
		{"of": "lamp", "glow": 2.6, "range": 5.0, "life": 0.10, "off": 0.10, "hue": Color("fff4d8")},
		{"of": "star", "size": [0.18, 0.26], "life": 0.06, "glow": 3.4, "pale": 0.6, "hue": Color("fff4d8")},
		{"of": "shard", "n": 14, "shape": Vector3(1, 0.2, 1.3), "size": [0.005, 0.014], "speed": [0.8, 3.6], "lean": [0, 88], "life": [4, 9], "hue": Color("dcecee")},
		{"of": "spark", "n": 8, "size": [0.005, 0.009], "speed": [0.6, 3.0], "lean": [0, 86], "life": [0.25, 0.8], "glow": 6.0, "pale": 0.4, "hue": Color("ffe0a0")},
	],
	# whatever runs in them, in its own colour. (Nothing of it hangs in the air: it is thicker than that)
	"leak": [
		{"of": "drop", "n": 9, "size": [0.006, 0.013], "speed": [0.6, 2.8], "lean": [0, 48], "life": [0.8, 1.8], "shade": 0.10},
		{"of": "drop", "n": 5, "size": [0.004, 0.008], "speed": [0.4, 3.6], "lean": [0, 66], "life": [0.6, 1.4], "shade": 0.14},
	],
	"drip": [{"of": "drop", "n": 1.5, "size": [0.006, 0.011], "speed": [0.0, 0.25], "lean": [0, 80], "life": [0.9, 1.6], "shade": 0.08}],
	# and once more what `BloomBlaze` asks for by itself: the end of a cable, and what has caught in there (`shorts`)
	"cable": [
		{"of": "spark", "n": 6, "size": [0.004, 0.009], "speed": [0.5, 3.0], "lean": [0, 84], "life": [0.25, 0.9], "glow": 6.0, "pale": 0.3},
		{"of": "star", "n": 0.6, "size": [0.06, 0.11], "life": 0.05, "glow": 2.6, "pale": 0.4},
		{"of": "puff", "n": 0.5, "size": [0.02, 0.03], "grow": 4.0, "speed": [0.05, 0.25], "lean": [0, 60], "life": [0.6, 1.2], "thick": 0.36, "hue": SOOT, "rise": 0.8, "drag": 1.8},
	],
	"smoulder": [
		{"of": "puff", "size": [0.03, 0.055], "grow": 5.0, "speed": [0.05, 0.28], "lean": [0, 45], "life": [1.2, 2.6], "thick": 0.62, "hue": Color("4c4744"), "rise": 0.95, "drag": 1.4},
		{"of": "ember", "n": 0.10, "size": [0.005, 0.009], "speed": [0.2, 0.9], "lean": [0, 60], "life": [0.4, 1.0], "glow": 4.0, "hue": FIRE},
	],

	# ---------------------------------------------------------------- the works under the yard (`BloomBlaze.forge`: so many a second, along the way it goes)
	# off a wheel or a blade: long, in one direction, and they bounce
	"mill_sparks": [
		{"of": "spark", "n": 2.2, "size": [0.006, 0.013], "speed": [2.4, 8.5], "lean": [0, 15], "life": [0.25, 0.85], "glow": 6.5, "hue": Color("ffb858")},
		{"of": "star", "n": 0.10, "size": [0.05, 0.10], "life": 0.04, "glow": 2.6, "hue": Color("ffe0a0")},
	],
	# out of a valve: a hard white jet, that loses heart
	"mill_steam": [
		{"of": "puff", "n": 1.0, "size": [0.05, 0.10], "grow": 6.4, "speed": [1.4, 3.6], "lean": [0, 13], "life": [0.8, 1.9], "thick": 0.46, "hue": STEAM, "rise": 1.1, "drag": 2.6},
	],
	"mill_smoke": [
		{"of": "puff", "n": 1.0, "size": [0.09, 0.18], "grow": 5.2, "speed": [0.2, 0.9], "lean": [0, 26], "life": [1.8, 4.2], "thick": 0.52, "hue": Color("3a3432"), "rise": 0.95, "drag": 1.2},
	],
	"mill_embers": [
		{"of": "ember", "n": 1.0, "size": [0.006, 0.013], "speed": [0.4, 2.4], "lean": [0, 42], "life": [1.0, 3.2], "glow": 4.6, "hue": Color("ff8a34"), "fall": -0.9, "drag": 0.8},
	],
	"mill_flame": [
		{"of": "flame", "n": 1.0, "size": [0.14, 0.32], "grow": 1.5, "speed": [0.5, 1.7], "lean": [0, 16], "life": [0.22, 0.5], "glow": 2.3, "hue": Color("ff8a30")},
		{"of": "ember", "n": 0.22, "size": [0.006, 0.011], "speed": [0.8, 2.6], "lean": [0, 30], "life": [0.6, 1.6], "glow": 4.4, "hue": FIRE, "fall": -0.6},
		{"of": "puff", "n": 0.16, "size": [0.08, 0.14], "grow": 4.2, "speed": [0.6, 1.4], "lean": [0, 18], "life": [1.0, 2.2], "thick": 0.42, "hue": SOOT, "rise": 1.2, "drag": 1.2},
	],
	# what splashes where a stream comes down, and what runs off the lip of it
	"mill_slag": [
		{"of": "drop", "n": 1.6, "size": [0.012, 0.030], "speed": [0.9, 3.4], "lean": [0, 58], "life": [0.5, 1.4], "glow": 3.4, "hue": Color("ff9a2c")},
		{"of": "spark", "n": 1.8, "size": [0.006, 0.012], "speed": [1.8, 6.0], "lean": [0, 66], "life": [0.3, 0.9], "glow": 6.5, "hue": Color("ffd070")},
	],
	"mill_drip": [{"of": "drop", "n": 1.0, "size": [0.006, 0.012], "speed": [0.0, 0.3], "lean": [0, 50], "life": [0.9, 1.8], "shade": 0.08}],
	"mill_jet": [
		{"of": "drop", "n": 2.4, "size": [0.006, 0.012], "speed": [4.0, 6.4], "lean": [0, 7], "life": [0.35, 0.7], "hue": Color("bcd4e0"), "shade": 0.1},
		{"of": "puff", "n": 0.34, "size": [0.04, 0.07], "grow": 4.0, "speed": [2.0, 4.0], "lean": [0, 12], "life": [0.4, 0.9], "thick": 0.24, "hue": STEAM, "drag": 3.4},
	],
	"mill_dust": [
		{"of": "puff", "n": 1.0, "size": [0.07, 0.14], "grow": 4.0, "speed": [0.3, 1.6], "lean": [0, 60], "life": [0.9, 2.4], "thick": 0.46, "hue": Color("9a8a76"), "rise": 0.1, "drag": 3.0},
	],
	"mill_shards": [
		{"of": "chip", "n": 1.6, "size": [0.010, 0.034], "speed": [0.8, 4.2], "lean": [0, 64], "life": [0.8, 2.4], "shade": 0.24},
		{"of": "flake", "n": 0.6, "size": [0.010, 0.022], "speed": [0.6, 2.4], "lean": [0, 70], "life": [0.9, 2.0], "hue": BISCUIT, "shade": 0.2},
	],
}
