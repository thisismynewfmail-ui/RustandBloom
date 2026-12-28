extends RefCounted
## The part of the self-test (`drill.gd`) that is about the building of a scrap works. `drill=house_cage`: one waits for the cage on one floor after the other, gets in while its gate is open, is taken along when it
## has shut, and gets out on the floor where it opens again. (Only the municipal house has one: `culture=2`.)
##   bin/room timeout 900 godot --headless --path godot -- play drill=house_cage seed=5 culture=2 patience=400

var d: Node  # `drill.gd`
var game: Node
var mill: RefCounted  # `drill_mill.gd`: it knows the way down


func _init(drill: Node) -> void:
	d = drill
	game = drill.game
	mill = preload("res://scripts/drill_mill.gd").new(drill)


func parts() -> Array[Callable]:
	return [_house_cage]


func _walk(secs: float, ok: Callable) -> bool:
	d._key("forward", true)
	var got: bool = await d._until(ok, secs)
	d._key("forward", false)
	return got


## Up to it and in, along, and out again: from the top of the house to the bottom and back.
func _house_cage() -> void:
	var w: BloomWorld = game.world
	var p: Player = game.player
	if int(game.args.get("culture", "2")) != 2 or not await mill._down(Vector3(25.0, -6.0, 32.0)):
		return
	var c: Dictionary = w.works_cage()
	if not d._check("there is a cage, and it stops at %d floors" % c.get("stops", []).size(), c.get("stops", []).size() == 6):
		return
	var own := func() -> Vector3: return w.works_spot(w.player_spot(), true)
	var rode := 0
	for go in 3:
		# ---- it comes by itself: one waits before its door on the floor one is on
		var y: float = own.call().y
		var here := func() -> bool: var q: Dictionary = w.works_cage(); return absf(w.works_spot(q["mid"], true).y - y) < 0.05 and q["open"] > 0.9
		if not d._check("it comes to where one waits (%.0f)" % y, await d._until(here, 240.0)):
			return
		c = w.works_cage()
		w.player_at(c["door"] + Vector3(0, 0.05, 0))
		await game.get_tree().process_frame
		p.look_at_point(c["mid"] + Vector3(0, 1.6, 0))
		var into := func() -> bool: var q: Dictionary = w.works_cage(); return Vector2(q["mid"].x - w.player_spot().x, q["mid"].z - w.player_spot().z).length() < 0.35
		if not d._check("one walks in", await _walk(6.0, into)):
			d._because("I am at %s, and it is at %s" % [own.call(), w.works_spot(w.works_cage()["mid"], true)])
			return
		# ---- and along
		var off := [0.0]
		var ends := func() -> bool:
			var q: Dictionary = w.works_cage()
			off[0] = maxf(off[0], absf(q["mid"].y - w.player_spot().y))
			return q["open"] > 0.95 and absf(own.call().y - y) > 3.0
		var got: bool = await d._until(ends, 60.0)
		if not d._check("it takes one along: from %.1f to %.1f, and never more than %.2f m off its floor" % [y, own.call().y, off[0]], got and off[0] < 0.4):
			return
		p.look_at_point(w.works_cage()["door"] + Vector3(0, 1.6, 0))
		var out := func() -> bool: var q: Dictionary = w.works_cage(); return Vector2(q["mid"].x - w.player_spot().x, q["mid"].z - w.player_spot().z).length() > 1.9
		if not d._check("and one walks out again", await _walk(6.0, out) and absf(own.call().y - roundf(own.call().y)) < 0.2):
			d._because("I am at %s, and it is at %s" % [own.call(), w.works_spot(w.works_cage()["mid"], true)])
			return
		rode += 1
	d._check("three times", rode == 3)
	# ---- whoever stands in its well when it comes is put out before the door
	var y: float = own.call().y
	var comes := func() -> bool:
		var q: Dictionary = w.works_cage()
		var m: Vector3 = w.works_spot(q["mid"], true)
		return absf(q["goes"]) > 1.0 and m.y - y > 2.2 and m.y - y < 5.5 and q["goes"] < 0.0
	if d._check("it comes down again", await d._until(comes, 240.0)):
		var m: Vector3 = w.works_spot(w.works_cage()["mid"], true)
		w.player_at(w.works_spot(Vector3(m.x, y + 0.05, m.z), false))
		await d._wait(3.0)
		var me: Vector3 = own.call()
		d._check("and puts whoever stands under it out before the door: %s" % me, Vector2(me.x - m.x, me.z - m.z).length() > 0.9 or absf(me.y - w.works_spot(w.works_cage()["mid"], true).y) < 0.3)
