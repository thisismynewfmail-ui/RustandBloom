extends "res://scripts/mock_world.gd"
## canned answers for the pages of a scrap works
var opts := {}
var held_ := false
var struck := false
var running := false
var t0 := 0.0
var now := 0.0
const HEADER := [["clean", "Unscrewed", "Six bolts, five cords, a quarter turn to the left."], ["ring", "Cut round", "The inner teeth go round once. A grade less."], ["blade", "The blade", "Three clicks. The hand has it before it falls."], ["draw", "Drawn", "Nothing is undone."], ["rejoin", "Put back", "A head on a trunk: somebody has thought better of it."]]
const DEUTSCH := [["a", "Auseinanderschrauben mit Sorgfalt", "Sechs Bolzen, fünf Stränge und eine Vierteldrehung nach links, genau in dieser Reihenfolge und nicht anders."], ["b", "Rundherum abtrennen", "Die inneren Zähne gehen einmal ganz herum. Danach ist es eine Güteklasse weniger wert als vorher."], ["c", "Das Fallbeil", "Drei Klicks."], ["d", "Herausgezogen", "Nichts wird gelöst."], ["e", "Wieder aufgesetzt", "Ein Kopf auf einen Rumpf."], ["f", "Wiederinbetriebnahme", "Falls es jemand will."], ["g", "Nur ansehen", "Es wird nichts getan."]]
func arg(k: String, no := "") -> String:
	for a in OS.get_cmdline_user_args():
		if a.get_slice("=", 0) == k:
			return a.get_slice("=", 1) if a.contains("=") else "1"
	return no
func one(id: int, name: String, lot: int, letter: String, means: String, kg: float, state: String, on: bool, cls := "nandroid", far := 0.0, clips := 0b1011) -> Dictionary:
	return part(cls, "head", 4, {"id": id, "name": name, "lot": lot, "letter": letter, "means": means, "kg": kg, "state": state, "on": on, "far": far, "clips": clips, "in_sight": id == 77 and fig_tall > 0.0, "tall": 1.62, "what": "body"})
var dk := {}
func works_desk(_l, st) -> Dictionary:
	now += 0.3
	if dk.is_empty():
		dk = {"id": st, "name": "The Barber", "floor_name": "Taking apart", "bay": 2, "house": int(arg("house", "0")), "eye": Vector3.ZERO, "hands": {"words": "Lever, S11, has it. Likes them"}, "coins": 143.5,
			"waits": [one(77, "Adelaide", 1204, "A", "apart, with care", 41.0, "whole, awake", true), one(78, "Hector Drum", 1198, "B", "apart, fast", 73.0, "one arm, both legs, awake", true, "basic", 38.0), one(79, "Pip", 1177, "H", "the head is wanted", 39.0, "no arms, both legs, off", false, "nandroid", 90.0, 0b111011), one(80, "Atlas", 1206, "C", "into the cube", 212.0, "whole, awake", true, "labor", 130.0, 1), one(0, "a trunk", 1123, "X", "a load", 22.0, "nobody", false, "basic", 200.0)],
			"in_it": [], "say": "If you'd leave me the left hand, I'd be ever so quick.", "option": "", "t": 0.0, "long": 0.0, "why": "", "words": "It waits for whoever stands at the desk. After that it goes on by itself."}
	var v := []
	for o: Array in (DEUTSCH if arg("deutsch") != "" else HEADER):
		v.append({"id": o[0], "name": o[1], "about": o[2], "why": "There is no head on the way up that would go on it." if o[0] == "rejoin" else "", "never": false})
	dk["levers"] = v
	var state := arg("state", "")
	if state == "":
		state = "struck" if struck else ("held" if held_ else ("work" if running else "waits"))
	if state != "waits" and dk["in_it"].is_empty():
		dk["in_it"] = [dk["waits"].pop_front()]
		dk["option"] = "clean"
		dk["long"] = 74.0
		dk["t"] = 31.0
		dk["say"] = "I can feel it turning. It doesn't hurt. Is it meant to hurt?"
		dk["slip"] = {"turn": 4, "taken": false, "lines": ["#METROPOLITAN RECLAMATION", "Taking apart", "The Barber, bay 2", "----", "Lot       1204", "Name      Adelaide", "Kilos     41", "Letter    A", "----", "#Unscrewed", "Slowly", "By hand", "----", "Moonday, 9 Frostfall", "14.12", "One copy. Keep it dry."]}
		dk["words"] = "Three of its eleven things are done."
	if state == "stuck":
		dk["jam"] = {"words": "Something is between its teeth, and it stands. Adelaide is in it, and awake.", "secs": 4.0, "ways": [{"id": "bar", "name": "The iron bar", "about": "Quick. It goes through whatever is there, and it will cost her a grade.", "why": ""}, {"id": "back", "name": "Turn it back", "about": "It lets go of her as she is, and hangs her on the Line again.", "why": ""}, {"id": "ring", "name": "Ring for somebody", "about": "They come with a bar of their own, when they come to it.", "why": ""}]}
	dk["state"] = state
	return dk
func works_hold(_a, _b) -> void: pass
func works_let_go(_a, _b) -> void: pass
func works_pull(_a, _b, _c, _d) -> String:
	running = true
	return ""
func works_halt(_a, _b, on) -> String:
	held_ = on
	return ""
func works_strike(_a, _b, on) -> String:
	struck = on
	return ""
func works_unjam(_a, _b, _c) -> Dictionary: return {"word": "", "said": "It has let go."}
func works_slip(_a, _b) -> String: return ""
# ------------------------------------------------------------- the counters
const HOUSE := {"name": "Quay Reclamation", "makes": false, "unmakes": true, "till": 412.0, "mill": true}
func _who(id: int, name: String, cls: String, on: bool, tall: float, kg: float, state: String, pays := 0.0) -> Dictionary:
	return part(cls, "head", 3, {"id": id, "slot": -1, "name": name, "state": state, "kg": kg, "pays": pays, "on": on, "note": "", "why": "", "in_sight": id == 77 and fig_tall > 0.0, "tall": tall})
func works_intake(_l) -> Dictionary:
	var o := HOUSE.duplicate()
	var with := [_who(77, "Adelaide", "nandroid", true, 1.62, 41.2, "whole, awake", 118.4), _who(81, "Juno", "fembot", true, 1.7, 52.0, "one arm, both legs, awake", 96.0), _who(82, "Mr Tully", "basic", false, 0.3, 4.1, "only the head, off", 22.5)]
	with[1]["note"] = "The papers are in the name of Orla Fenn. Nobody will ask twice."
	with.append(part("labor", "left_arm", 2, {"id": 0, "slot": 9, "name": "Atlas left arm", "state": "failing", "kg": 11.3, "pays": 14.2, "on": false, "note": "", "why": "", "in_sight": false}))
	var newer := []
	for q in [[201, "Halcyon", "fembot", 890.0], [202, "Nurse Four", "nandroid", 640.0], [203, "Porter", "labor", 455.0]]:
		newer.append(part(q[2], "head", 5, {"id": q[0], "name": q[1], "words": q[2].capitalize(), "price": q[3], "on": true}))
	o.merge({"house": int(arg("house", "0")), "with": with if arg("empty") == "" else [], "newer": newer, "coins": 143.5,
		"board": [{"id": "off", "name": "Off, before the fire", "coins": 2.0}, {"id": "days", "name": "The days here cut out", "coins": 5.0}, {"id": "unseen", "name": "No showing", "coins": 1.0}, {"id": "whole", "name": "Whole, and not in parts", "coins": 3.0}, {"id": "keep", "name": "Kept back, a day", "coins": 1.0}],
		"reasons": [["none", "no reason given"], ["worn", "worn out"], ["rent", "in need of the money"], ["afraid", "does not like it in the house"], ["new", "has a new one"], ["mother", "was their mother's"], ["cross", "said no"]].map(func(w): return {"id": w[0], "text": w[1]}),
		"tickets": [{"slot": 4, "lot": 40712, "ours": true, "name": "Rosalind"}, {"slot": 5, "lot": 1177, "ours": true, "name": "Pip"}, {"slot": 6, "lot": 90331, "ours": false}],
		"hall": [{"id": 5, "name": "Hector Drum"}, {"id": 6, "name": "Ilse"}]})
	if arg("deutsch") != "":
		o["board"][0]["name"] = "Vor dem Feuer abgeschaltet"
		o["board"][1]["name"] = "Die Tage hier herausgeschnitten"
		o["board"][3]["name"] = "Im Ganzen und nicht in Teilen"
	return o
func works_give(_l, o) -> Dictionary: return {"word": "", "said": "Adelaide is told to stand over there.", "coins": 116.4, "lot": 40713, "new": 0}
func works_dues(_l) -> String: return ""
func works_show(_l, _s) -> Dictionary: return {"word": "", "lot": 40712}
func works_doll(_i) -> String: return ""
func works_store(_l) -> Dictionary:
	var o := HOUSE.duplicate()
	var things := []
	var seats := ["left_arm", "right_arm", "left_leg", "right_leg", "torso"]
	var cls := ["nandroid", "fembot", "labor", "basic", "nandroid", "misc"]
	for i in 17:
		var g := (i * 7) % 5 + 1
		things.append(part(cls[i % 6], seats[i % 5], g, {"key": "part:%d" % i, "board": "parts", "name": "%s %s" % [["Clementine", "Juno", "Atlas", "Model B", "Peg", "Dorrit"][i % 6], seats[i % 5].replace("_", " ")], "words": "Lot %d: %s." % [40700 + i, ["Rosalind", "Adelaide", "Pip"][i % 3]], "lot": 40700 + i if i % 4 != 3 else 0, "price": 12.0 + i * 3.5, "asks": (12.0 + i * 3.5) * (0.86 if i == 0 else 1.0), "id": 0, "was": 9, "on": false, "kg": 4.2 + i, "in_sight": false,
			"story": PackedStringArray(["Worn Clementine left arm.", "Rosalind came in yesterday: worn out, \u00a412.00.", "The left arm came off this morning, in the Barber.", "Rosalind is only the head, awake; on the wall, place 31."])}))
	for i in 3:
		things.append(part(cls[i], "head", 3, {"key": "who:%d" % (90 + i), "board": "heads", "name": ["Pip", "Ilse", "Hector Drum"][i], "words": "Clementine", "lot": 1100 + i, "price": 40.0, "asks": 40.0, "id": 90 + i, "was": 0, "on": i != 1, "kg": 4.1, "in_sight": false, "story": PackedStringArray(["Nobody has written down where Pip is from."])}))
	things.append({"key": "no:3", "board": "metal", "name": "an ingot", "words": "31 kilos. Lots 40688, 40691, 40700.", "lot": 40700, "price": 50.0, "asks": 50.0, "id": 0, "was": 0, "on": false, "kg": 31.0, "in_sight": false, "story": PackedStringArray(["It was Rosalind, Peg and Mr Tully."])})
	var names := [["parts", "Arms and legs"], ["heads", "Heads"], ["whole", "Whole ones"], ["cubes", "Cubes"], ["plates", "Plates"], ["metal", "By the kilo"], ["clothes", "Clothes"], ["odds", "Odds and ends"]]
	o.merge({"house": int(arg("house", "0")), "mill": arg("factory") == "", "things": things, "boards": names.map(func(n): return {"id": n[0], "name": n[1], "n": things.filter(func(t): return t["board"] == n[0]).size()}), "with": [_who(77, "Adelaide", "nandroid", true, 1.62, 41.2, "whole, awake"), _who(81, "Juno", "fembot", true, 1.7, 52.0, "one arm")], "yours": [], "wants": PackedStringArray(["a nandroid's left arm, sound or better", "a labour droid's right leg, worn or better"]), "coins": 143.5})
	return o
func works_try(_l, _k, _w) -> Dictionary: return {"word": "", "words": "It goes on with a click. The colour is not hers. It is better than the one Adelaide has.", "seat": "left arm", "look": ""}
func works_haggle(_l, _k) -> Dictionary: return {"word": "", "asks": 10.3, "down": true}
func works_buy(_l, _k) -> Dictionary: return {"word": "", "said": "The Clementine left arm is wrapped up for you."}
func works_part_sold(_l, _s) -> Dictionary: return {"word": "", "coins": 3.0}
# ------------------------------------------------------------- the counting-house
var s_t := 0.0
func works_tally(_l) -> Dictionary:
	var o := HOUSE.duplicate()
	o.merge({"house": int(arg("house", "0")), "due": 700.0, "done": 431.0, "more": 1, "shift": 3, "hooter": 900.0, "dinner": false, "coins": 143.5, "mine": false,
		"floors": [[0, "the street"], [-7, "Receiving"], [-14, "Taking apart"], [-21, "Heads"], [-28, "Making"], [-40, "the breaking deck"], [-47, "the foundry"]].map(func(f): return {"floor": f[0], "name": f[1], "still": f[0] == -14 and arg("struck") != ""}),
		"mains": ["the Line", "belts and cups", "chutes", "lifts", "the upper floors", "the foundry", "heads and making", "the feed"].map(func(n): return {"n": 0, "name": n, "on": n != "lifts", "fixed": n == "chutes"}), "all_still": false,
		"grounds": [["mistake", "There has been a mistake."], ["mind", "I have changed my mind."], ["sound", "There is nothing wrong with them."], ["dear", "They are somebody to me."], ["none", "No grounds."]].map(func(g): return {"id": g[0], "text": g[1]}),
		"by": [["name", "By name"], ["number", "By number"], ["looks", "By what they looked like"], ["whose", "By whose they were"]].map(func(g): return {"id": g[0], "text": g[1]}),
		"clerk": part("basic", "head", 3, {"id": 44, "name": "Ledger", "on": true, "say": "Is that with an 'e'? It is mostly with an 'e'.", "in_sight": false})})
	var f := []
	for q in [[40712, "Rosalind", "hangs", "one arm, both legs, awake; on the Line, at Taking apart", 34.0, true], [40688, "Rosalie", "kept", "only the head, off; on the wall, place 31", 18.0, false], [38110, "Rosamund Peg", "ended", "it was the furnace", -1.0, false]]:
		f.append(part("nandroid", "head", 3, {"lot": q[0], "id": 60, "name": q[1], "still": q[2], "state": q[3], "days": 1.2, "costs": q[4], "on": q[5]}))
	if arg("search") == "run":
		s_t += 0.3
		o["search"] = {"words": "Rosal", "by": "name", "t": 5.0, "long": 14.0, "done": false, "found": [], "why": ""}
	elif arg("search") != "":
		o["search"] = {"words": "Rosal", "by": "name", "t": 14.0, "long": 14.0, "done": true, "found": f, "why": ""}
	return o
func works_search(_l, _w, _b) -> String: return ""
func works_card(_l, n) -> Dictionary:
	return part("nandroid", "head", 3, {"lot": n, "id": 60, "name": "Rosalind", "still": "hangs", "state": "one arm, both legs, awake; on the Line, at Taking apart", "days": 0.02, "costs": 34.0, "on": true, "tok": 17, "letter": "B", "means": "apart, fast", "clips": 31, "kg": 38.4, "floor": -14, "floor_name": "Taking apart", "at": Vector3(8, -12, 10), "is_there": true,
		"next": [["the Barber", -14, 95.0, false], ["the drain", -14, 260.0, false], ["the ring of heads", -21, 420.0, false], ["the examiner", -21, 640.0, false], ["the wall", -21, 900.0, true]].map(func(s): return {"name": s[0], "floor": s[1], "floor_name": "", "secs": s[2], "last": s[3], "st": 1}),
		"steps": [[1.3, "received, \u00a412.00"], [1.29, "emptied"], [1.28, "hung up"], [1.2, "B: apart, fast"], [0.4, "left arm off"]].map(func(s): return {"days": s[0], "text": s[1]}), "rest": [{"part": "left arm", "where": "on the pegs, place 12"}], "by": "Orla Fenn", "why": "worn out", "came": 1.3, "paid": 12.0, "kept": 0.0, "whole": 72.0})
func works_have_back(_l, _n, _w) -> Dictionary: return {"word": "", "said": "A bell rings, a long way down. Rosalind comes up over the scales when the Line has brought her round."}
func works_form9(_l, _n, _g) -> Dictionary: return {"word": "", "granted": true}
func works_quota(_a, _b) -> String: return ""
func works_hooter(_a) -> String: return ""
func works_books(_a) -> String: return ""
func works_floor(_a, _b, _c) -> String: return ""
func works_main(_a, _b, _c) -> String: return ""
func works_tip(_a, _b, _c) -> String: return ""
func works_house(n) -> Dictionary:
	var ways := []
	for f in [-7, -14, -21, -28, -40]:
		var v := PackedVector3Array()
		for i in 60:
			var a := TAU * i / 59.0
			v.append(Vector3(16.5 + 8.5 * clampf(1.3 * cos(a), -1, 1), f + 5.0, 18.5 + 9.5 * clampf(1.3 * sin(a), -1, 1)))
		ways.append({"id": "loop%d" % f, "kind": "rail", "floor": f, "line": v})
	var h := PackedVector3Array()
	for i in 300:
		var a := i / 300.0 * TAU * 6.0
		h.append(Vector3(16.5 + 4.5 * cos(a), -2.0 - 38.0 * i / 300.0, 18.5 + 5.0 * sin(a)))
	ways.append({"id": "down", "kind": "rail", "floor": -7, "line": h})
	for x in [6.0, 27.0]:
		ways.append({"id": "chute", "kind": "chute", "floor": -21, "line": PackedVector3Array([Vector3(x, -14, 8), Vector3(x, -36, 12), Vector3(16, -44, 18)])})
	var posts := []
	for f in [-7, -14, -21, -28, -40]:
		for k in 5:
			var a := TAU * k / 5.0
			posts.append({"id": "p%d%d" % [f, k], "make": "x", "name": "the Barber", "floor": f, "bay": k, "at": Vector3(16.5 + 12.0 * cos(a), f + 1.0, 18.5 + 13.0 * sin(a))})
	return {"house": n, "floors": [0, -7, -14, -21, -28, -40, -47].map(func(f): return {"floor": f, "name": "x"}), "posts": posts, "ways": ways}
var dt_ := 0.0
func works_dots(_l) -> Dictionary:
	dt_ += 0.25
	var v := PackedFloat32Array()
	for i in 90:
		var a := (i / 90.0 + dt_ * 0.002) * TAU * 6.0
		var y := -2.0 - 38.0 * fmod(i / 90.0 + dt_ * 0.002, 1.0)
		v.append_array([16.5 + 4.5 * cos(a), y, 18.5 + 5.0 * sin(a), float([1, 0, 1, 2, 3, 1, 5, 4][i % 8]), float(i)])
	var l := PackedByteArray()
	for i in 25:
		l.append([0, 1, 1, 0, 3 if i == 8 else 1][i % 5])
	return {"dots": v, "lamps": l, "kept": PackedInt32Array(), "still": PackedInt32Array([-14] if arg("struck") != "" else []), "due": 700.0, "done": 431.0, "dinner": false}
