extends Node3D
## What weapons do to the air, to walls and to people, as it is seen and heard: flashes, tracers, currents, flames,
## cases that ring on the floor, and what is left behind.

var fx: Node
var game: Node
var world: Object


func setup(f: Node) -> void:
	fx = f
	game = f.game
	world = f.world


## Something has happened. True if that was all there was to do about it.
func take(e: Dictionary) -> bool:
	match e["kind"]:
		"fired":
			var from: Vector3 = game.player.muzzle() if e["by"] == 1 else _muzzle(e["by"], e["from"])
			for q in e["ends"]:
				fx._tracer(from, q["at"])
			if e["by"] != 1:
				fx.flash(e["weapon"], from, (e["ends"][0]["at"] - from).normalized() if e["ends"].size() > 0 else Vector3.FORWARD)
				game.ears.at("rifle" if e["weapon"]["how"] == 6 else ("shotgun" if e["weapon"]["pellets"] > 3 else "pistol"), from, 1.0)
			return true
		"arced":
			var p: PackedVector3Array = e["path"]
			for i in p.size() - 1:
				fx._tracer(p[i], p[i + 1])
			game.ears.at("zap", p[0], 0.7)
			return true
		"worked":
			game.ears.at(e["name"], e["at"], 0.5)
			return true
		"loosed", "bounced", "landed", "scar", "strike", "burst":
			return true
	return false


## One's own shot, or somebody else's, where the weapon is as it is drawn.
func flash(weapon: Dictionary, at: Vector3, _way: Vector3) -> void:
	if at.distance_to(game.player.cam.global_position) < 2.0:
		game.sound("rifle" if weapon["how"] == 6 else ("shotgun" if weapon["pellets"] > 3 else "pistol"), 0.8)


func _muzzle(who: int, or_else: Vector3) -> Vector3:
	var v: Array = world.muzzle_of(who)
	return v[0] if v.size() > 0 else or_else
