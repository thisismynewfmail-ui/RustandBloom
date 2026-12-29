extends RefCounted
## canned answers, to look at the windows without a library
var real: BloomWorld = BloomWorld.new()
var pics := {}
var next := 1
var known := {}
const TK := [{"id": 1, "label": "Clerk 40 left arm, to be made sound", "left": 0.0, "done": 1.0, "begun": true, "whom": 0, "new": false, "by": ""}, {"id": 2, "label": "Adelaide: left leg, to be made sound", "left": 2.4, "done": 0.36, "begun": true, "whom": 77, "new": false, "by": "Oda Marlowe"}, {"id": 3, "label": "Atlas torso, to be sprayed cream", "left": 0.5, "done": 0.0, "begun": false, "whom": 0, "new": false, "by": ""}, {"id": 4, "label": "Tabitha: a new one", "left": 5.1, "done": 0.22, "begun": true, "whom": 78, "new": true, "by": "Edda Marlowe"}]
const HUES := ["8a7a78", "b4452e", "d08030", "d8c04a", "8ec06a", "6ad0c8"]
const GN := ["broken", "bare", "failing", "worn", "sound", "pristine"]
const MODELS := {"nandroid": ["Bertie", "Marlowe & Daughters"], "basic": ["Clerk 40", "Halberd Office Systems"], "labor": ["Atlas", "Ironbridge Heavy Works"], "fembot": ["Lumina", "Vane House"], "misc": ["Sweeper", "Municipal Supply"]}

func person(_i: int) -> Dictionary: return {}
func droid(id: int) -> Dictionary:
	var parts := {"head": part("nandroid", "head", 4, {"own": 1.0, "mine": true, "askew": false}), "torso": part("nandroid", "torso", 5, {"own": 1.0, "mine": true, "askew": false}), "left_arm": part("labor", "left_arm", 2, {"own": 0.3, "mine": false, "askew": false}), "left_leg": part("nandroid", "left_leg", 3, {"own": 1.0, "mine": true, "askew": false}), "right_leg": part("basic", "left_leg", 1, {"own": 0.1, "mine": false, "askew": true})}
	return {"id": id, "name": "Adelaide Marlowe", "given": "Adelaide", "alive": true, "class": "nandroid", "class_of": "nandroid", "model": "Bertie", "maker": "Marlowe & Daughters", "blurb": "She has the stove lit before you are awake, and remembers how you like it. Twelve languages, four hundred recipes, and never a cross word.", "body": "no right arm; a labour robot's left arm; a stranger's leg", "grade": 4, "grade_name": "sound", "hue": Color(HUES[4]), "on": true, "boot": 0.0, "charge": 0.62, "dread": 0.35, "govern": 0.8, "bears": "not used to it", "governed": "does as it is told",
		"whose": "yours", "owner": 1, "price": -1.0, "serves": "servant, the house of Vale", "say": "The left arm is an Atlas's. It knows things that I never did.", "status": "with you", "able": {"speed": 0.55, "lift": 2.6, "deft": 0.4, "hands": 1, "sight": 0.9, "hearing": 1.1, "stairs": true, "ladders": false, "hit": 2.1, "guard": 0.3}, "goes": "on two legs",
		"parts": parts, "sockets": ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"], "lacks": ["right_arm"], "past": [{"when": 0.3, "text": "Your hands put an Atlas's left arm on it."}, {"when": 0.4, "text": "Its left arm came off."}, {"when": 14.0, "text": "Mended at the Marlowe works: the torso, as new."}, {"when": 530.0, "text": "Sold, to the house of Vale."}], "portable": OS.get_cmdline_user_args().has("head"),
		"berth": "free", "with": 0, "where": "", "today": "Eleven books, two floors, and six hours of nothing.", "may": "", "near": "", "bids": {"follow": "", "wait": "", "home": "", "food": "", "fill": "", "work": "Nobody here has any use for one. Have it work where you live, or in a house that has a bench to spare."}, "spare": [part("nandroid", "right_arm", 3, {"at": 4})], "wears": true, "wear": [], "health": 0.58, "strange": 0.4, "worth": 412.0, "new": 1450.0, "jobs": ["servant", "nurse", "teacher"], "lasts": 24.0, "mass": 61.0, "tall": fig_tall if fig_tall > 0.0 else 1.63, "away": 2.0, "follows": true, "collared": false, "in_sight": fig_tall > 0.0, "person": 0.4057,
		"bars": {"speed": 0.27, "lift": 0.67, "deft": 0.22, "hit": 0.61, "sight": 0.38, "hearing": 0.43}, "trust": 0.3, "like": 0.2, "fear": 0.1, "house": {"lot": Vector2i(1, 2), "makes": true, "name": "Marlowe's"}, "offer": 206.0, "offer_not": ""}
func droid_joints(_i: int) -> PackedVector3Array: return PackedVector3Array()
func droid_attend(_i, _b) -> void: pass
func sitter(_i) -> void: pass
var fig_room := AABB()
var fig_face := Vector3.ZERO
var fig_tall := 0.0
var fig_yaw := 0.0
func face_of(_i) -> Vector3: return fig_face
func feet_of(_i) -> Vector3: return Vector3.ZERO
func yaw_of(_i) -> float: return fig_yaw
func icon(_a, _b) -> Texture2D: return null
var bag := []
var its := []
func slots(_b) -> Array:
	if _b is int:
		if its.is_empty():
			its.resize(24)
			its[4] = part("nandroid", "right_arm", 3)

		return its
	if bag.is_empty():
		bag.resize(36)
		bag[2] = part("fembot", "left_arm", 4)
		bag[11] = part("labor", "right_leg", 0)
		bag[12] = part("misc", "torso", 3)
		bag[20] = part("basic", "right_arm", 2)
	return bag
var wf := {}
func works_finds(lot) -> Dictionary:
	if wf.is_empty():
		var v := []
		for a: Array in [["in the bag", "labor", "right_leg", 0, 11], ["in the bag", "basic", "right_arm", 2, 20], ["in the bag", "misc", "torso", 3, 12], ["Adelaide", "nandroid", "head", 4, -1], ["Adelaide", "nandroid", "torso", 5, -1], ["Adelaide", "labor", "left_arm", 2, -1], ["Adelaide", "nandroid", "left_leg", 3, -1], ["Adelaide", "basic", "left_leg", 1, -1], ["Tobias", "labor", "left_arm", 3, -1], ["Tobias", "labor", "torso", 4, -1]]:
			var mend := []
			for g in range(maxi(a[3], 1), 6):
				mend.append({"to": g, "coins": 9.0 * (g - a[3] + 0.4) * 1.8, "hours": g - a[3] + 0.5})
			v.append({"part": part(a[1], a[2], a[3]), "whose": a[0], "id": 0 if a[4] >= 0 else 77, "seat": a[2], "slot": a[4], "mend": mend})
		wf = {"lot": lot, "name": "Marlowe & Daughters", "makes": true, "unmakes": false, "till": 812.0, "keeper": "Edda Marlowe", "open": true, "parts": v, "coins": 143.5, "best": 4, "rough": false, "busy": 1, "tickets": TK}
	return wf
func showroom(lot) -> Dictionary:
	var v := []
	for i in 4:
		v.append({"name": ["Ivo Lamb", "Mabel", "Hector Drum", "Sister Clement"][i], "words": "A steady hand at the ledger, and no opinions about the weather.", "price": [320.0, 88.0, 1210.0, 640.0][i], "grades": [[4, 4, 3, 4, 4, 4], [3, 2, -1, 1, 2, 2], [5, 5, 5, 4, 5, 5], [4, 5, 4, 4, 3, -1]][i], "id": 80 + i, "body": "a sound Clerk 40", "on": i != 1, "class": "humanoid", "class_of": "basic", "model": i, "model_name": "Clerk 40", "maker": "Halberd", "does": does_()})
	for c in droid_book():
		for i in c["models"].size():
			var m: Dictionary = c["models"][i]
			v.append({"name": m["name"], "words": m["words"], "price": m["price"], "hours": 3.0 + m["price"] * 0.004, "grades": [5, 5, 5, 5, 5, 5], "class": c["name"], "class_of": c["key"], "model": i, "model_name": m["name"], "maker": m["maker"], "does": does_()})
	return {"lot": lot, "name": "Marlowe & Daughters", "makes": true, "unmakes": false, "till": 812.0, "keeper": "Edda Marlowe", "open": true, "tickets": TK if OS.get_cmdline_user_args().has("tickets") else [], "busy": 1, "offers": v, "coins": 643.5}
func does_() -> Array:
	return [{"name": "Pace", "v": 0.4, "text": "100%"}, {"name": "Lifts", "v": 0.52, "text": "1.4 x"}, {"name": "Fine work", "v": 0.36, "text": "80%"}, {"name": "A blow", "v": 0.3, "text": "60%"}, {"name": "Sight", "v": 0.41, "text": "101%"}, {"name": "Hearing", "v": 0.41, "text": "101%"}]
var yd := {}
func yard(lot) -> Dictionary:
	if yd.is_empty():
		var p := []
		for i in 43:
			p.append(part(["basic", "nandroid", "labor", "fembot", "misc"][i % 5], ["left_arm", "right_leg", "torso", "right_arm", "left_leg"][(i * 3) % 5], [2, 3, 1, 0, 4, 2][i % 6], {"price": 4.0 + i * 3.7, "at": i}))
		var h := []
		for i in 14:
			h.append(part(["basic", "nandroid", "labor", "fembot", "misc"][i % 5], "head", [2, 3, 1, 4, 4, 2][i % 6], {"id": 200 + i, "price": 34.0 + i * 13.7, "given": "Ivo", "called": ["Ivo Lamb", "Mabel", "Hector Drum", "Sister Clement", "Pip", "Old Bess", "Undine"][i % 7], "say": "I count the people. It is something to have.", "body": "only a head", "on": i % 4 != 1, "charge": 0.4, "sort": "humanoid"}))
		var y := []
		for i in 3:
			y.append(part(["basic", "nandroid", "labor"][i], ["left_arm", "right_leg", "torso"][i], [2, 3, 1][i], {"price": 14.0 + i * 3.7, "at": i}))
		var w := [part("nandroid", "head", 4, {"id": 77, "called": "Adelaide Marlowe", "given": "Adelaide", "body": "no right arm", "on": true, "say": "I have done everything you said. I did it all twice.", "price": 144.0})]
		yd = {"lot": lot, "name": "Harrow Reclaim", "makes": false, "unmakes": true, "till": 212.0, "keeper": "Sam Harrow", "open": true, "parts": p, "heads": h, "yours": y, "with": w, "pays": 0.40, "wants": PackedStringArray(["a maid nandroid's left arm, worn or better", "a labour robot's right leg, failing or better", "a fembot's torso, failing or better", "a basic humanoid's left arm, bare or better"]), "coins": 143.5}
	return yd
func works_call(_l) -> int: return 1

var made_ := {}
func part(cls: String, seat: String, g: int, x := {}) -> Dictionary:
	next += 1
	var p: Dictionary = real.part_new({"class": cls, "model": next * 7 % 15 if not x.has("own") or not x["mine"] else 0, "seat": seat, "grade": g, "seed": next * 3, "coat": 0 if next % 6 else 4})
	p.merge(x, true)
	return p
func sprays() -> Array: return real.sprays()
func part_picture(no: int, w: int, h: int) -> Texture2D: return real.part_picture(no, w, h)
func part_card(no: int) -> Dictionary: return real.part_card(no)
func part_as(no: int, g: int, c: int) -> Dictionary: return real.part_as(no, g, c)
func droid_book() -> Array: return real.droid_book()

func works_turn(_l, _i, tight, _ask) -> Dictionary: return {"word": "", "coins": 16.0} if tight else {"word": "", "coins": 16.0}
func works_back(_l, _i) -> Dictionary: return {"word": "", "coins": 6.0}
func droid_room(_i, _t) -> AABB: return fig_room
func droids_mine() -> Array: return []

func droid_errands(_i) -> Array: return [{"id": 5, "name": "Aaron Whitlock", "say": "", "fetch": "There is nobody to be fetched home."}, {"id": 6, "name": "Philippa Marlowe-Ashby", "say": "", "fetch": ""}, {"id": 7, "name": "Old Tomas", "say": "", "fetch": ""}, {"id": 8, "name": "Nyx", "say": "Nyx is with you", "fetch": "There is nobody to be fetched home."}, {"id": 9, "name": "Ingrid Vale", "say": "", "fetch": ""}, {"id": 10, "name": "Benedikt Aldous", "say": "", "fetch": "There is nobody to be fetched home."}, {"id": 11, "name": "Cosima Farrow", "say": "", "fetch": ""}, {"id": 12, "name": "Ottoline Pike", "say": "", "fetch": "There is nobody to be fetched home."}, {"id": 13, "name": "Ruth Hollis", "say": "", "fetch": ""}, {"id": 14, "name": "Edmund Sayer", "say": "", "fetch": "There is nobody to be fetched home."}, {"id": 15, "name": "Wilhelmina Crane", "say": "", "fetch": ""}, {"id": 16, "name": "Lucian Ward", "say": "", "fetch": ""}]
func droid_send(_i, _w, _t, _s) -> String: return ""
