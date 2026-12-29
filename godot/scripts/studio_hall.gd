extends RefCounted
## One of the great halls: forty metres by sixty-four and eighty high. `house=great2` is the real one of Meridian and `house=great3` that of Kurogane, each in a meadow, with everything that goes on in it
## (`works_trial.rs`); `house=meridian` and `house=kurogane` are the same hall to try things in, with a machine in every box, seventy people on the wheels under the roof, and one row that falls (`mill_hall.rs`).
## tools/shot.sh /abs/out.png 1400x800 -- mode=hall [house=great2] [at=v3|v7] [t=2,6] [beats=-4,6,11,12.6,13.3,14.1] [cols=3] [finery=2] [cost=1] [live=/abs/folder] ..
## Everything else is as in `studio_works.gd`, which does the work. `at` is one of the great views, `v3` to `v13` ([VIEWS]), a station (`at=undoer.c`), or a place in the room of the house, and `v3|v4|v7` several of them.
## `beats`: at these moments of the stroke; it begins with the 108th beat of one, the next is 23 seconds away (`beat=` another one, `every=` so many beats from one to the next). In a real house so many seconds have
## gone by before one looks (`ahead=100`: then it is the 110th; with the 24th it begins).
## In the hall to try things in, `falls=12 home=16` are other beats for the fall itself (`bloom_mill/src/fall.rs`); `plinths=1` nothing in place of machines that have not been built.

const BEAT := 1.165
## From where, and at what, in the room of the house: x = 92 - a, height, z = b, as the drawings have a (from the left wall) and b (from the street).
const VIEWS := {
	"v3": "42.5,9.6,28.7>45,-24,66",    # the door: from the balcony down the hall
	"v4": "53.5,-25.4,61.6>67,-18,54",  # the bridge on -28, the left wall: when it moves
	"v4b": "68.8,-12.3,56.4>64.4,-11.2,49.6", # and from the gallery on -14, beside somebody who hangs there
	"v5": "67.5,2.6,40>62,1.4,54",      # the left gallery on 0, face to face with somebody at the pier
	"v6": "46,18.7,41>43,18.6,70",      # between the wheels, the great lamp in one's face
	"v7": "46,-46.4,29>46,-38,80",      # the floor, from the street end
	"v8": "56,-46.4,47>45,-33,55",      # under the cabin
	"v9": "52,-25.4,61.6>20,-22,50",    # the bridge on -28, the right wall
	"v10": "62.5,-39.4,78>46,-46,80",   # over the fires, from a landing of the left stair
	"v11": "46,-4.4,71.6>46,-6.5,80",   # the Edge, from its own walk
	"v12": "46,-11.4,46>40,-22,78",     # the footbridge on -14
	"v13": "26,-25.4,64>46,-38,25",     # the bare wall, when she opens her mouth
	"wall": "46,16,36>46,17,25",        # the round window from within: whose shadow that is
	"over": "60,24,86>46,-20,40",       # from above the fires
}


static func fill(st: Node3D, a: Dictionary) -> void:
	var words := a.duplicate()
	if not ["meridian", "kurogane", "great2", "great3"].has(String(a.get("house", ""))):
		words["house"] = "great2"
	# (with which beat it begins)
	var first := float(a.get("beat", "108"))
	if String(words["house"]).begins_with("great"):
		words["ahead"] = String(a.get("ahead", "100"))
		first = fposmod(24.17 + float(words["ahead"]) / BEAT, 128.0)
	var at := []
	for q in String(a.get("at", "v3")).split("|"):
		at.append(VIEWS.get(q, q))
	words["at"] = "|".join(at)
	if a.has("beats"):
		var t := []
		for u in String(a["beats"]).split(","):
			t.append(str(snappedf((128.0 - first + float(u)) * BEAT, 0.05)))
		words["t"] = ",".join(t)
		words["cols"] = a.get("cols", str(mini(3, t.size())))
	if not a.has("fov"):
		words["fov"] = "74"
	await preload("res://scripts/studio_works.gd").fill(st, words)
