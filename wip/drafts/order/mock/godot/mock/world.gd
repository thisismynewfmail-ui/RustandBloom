extends BloomWorld
@warning_ignore_start("native_method_override")
# a world that is only paper: what the pages ask, answered out of hand
const KINDS := {
	"hound": [0, 24.0, [2, 7, 9, 10], true, "Keeps the door, finds a trail, and lies down beside it.", "A hound, as large as a calf, and it is they who look out of it."],
	"burden": [0, 22.0, [2, 7, 9, 10], true, "Carries what is too much for one.", "Two baskets on four legs."], "scout": [0, 28.0, [2, 7], true, "Goes up and looks.", "An eye that flies."],
	"orderly": [0, 30.0, [2, 7, 9, 10], true, "Sits up with whoever is ill.", "Somebody for a sick-room."], "post": [0, 18.0, [2, 7], true, "Has hours, and keeps them.", "One of the small ones in the street."],
	"roadster": [1, 48.0, [2, 9, 10, 12], true, "It leans where one has left it, and leans towards you.", "Two wheels, and their own two hands on the bar."], "backbone": [1, 12.0, [6, 12], false, "A whip. It remembers how one bends.", "A back, all of it, on a handle."],
	"doorward": [2, 18.0, [2, 9], true, "Knows who may come in.", "A cabinet beside the door."], "nightwatch": [2, 15.0, [2, 9], true, "Is awake.", "It stands by the gate."], "journeyman": [2, 22.0, [2, 9, 10], true, "Works at a bench.", "Clamped to the back of it."], "wireless": [2, 16.0, [2, 9], true, "Has the news.", "It speaks when nobody has asked."],
	"shellback": [3, 12.0, [7, 9, 10, 11], false, "Their back on yours, and nothing goes through it.", "Plates for back, arms and shins."], "brolly": [3, 9.0, [8, 10], false, "Rain falls beside you.", "Their coat on eight ribs, and a hand to hold."], "hindsight": [3, 12.0, [1, 3, 9, 10, 12], true, "Looks behind you.", "A helm with somebody in the back of it."],
	"latchkey": [4, 8.0, [10], false, "Opens the doors that they had a key to.", "A hand that remembers doors."], "stitch": [4, 8.0, [10], false, "Closes what is open.", "A hand with a needle in it."], "stick": [4, 5.0, [10], false, "Somebody to lean on.", "A hand on a stick."],
	"lantern": [5, 10.0, [1, 3, 9, 10, 12], true, "Two hands round a light, and it is they who are awake in it. It burns low when they are tired.", "A lantern that says who is there."], "lodestar": [5, 11.0, [1, 3, 12], true, "Points to one person, wherever they are.", "An eye on a pin."], "valuer": [5, 12.0, [1, 3, 12], true, "Says what it is worth.", "A glass that one holds to a thing."],
	"sidearm": [6, 120.0, [1, 3, 10, 12], true, "Will not go off at whoever has done nothing.", "It is their hand that holds it back."], "longeye": [6, 310.0, [1, 3, 10, 12], true, "Sees further than you.", "One shot, and they have thought about it."], "helve": [6, 7.0, [10], false, "It does not blister.", "A hand on a pick."],
}
var more_ := PackedStringArray()
var looks := {}
var signed := false
var fetched := false

func look_of(kind: String) -> int:
	if not looks.has(kind):
		looks[kind] = BloomWorld.good_roll({"kind": kind, "class": "nandroid", "model": "0", "grade": "4", "seed": "11"}) if not kind in ["hound", "burden", "scout", "orderly", "post", "roadster", "doorward", "nightwatch", "journeyman", "wireless", "backbone", "sidearm", "longeye"] else 0
	return looks[kind]

func works_wishes(_lot: Vector2i, who: int, _slot: int, more: PackedStringArray) -> Dictionary:
	more_ = more
	var things := []
	for id: String in KINDS:
		var k: Array = KINDS[id]
		var over := []
		for o: String in ["shellback", "brolly", "backbone", "helve", "latchkey", "stitch", "stick"]:
			over.append({"id": o, "name": o, "fee": KINDS[o][1], "why": "" if not (o in ["helve", "latchkey", "stitch", "stick", "brolly"] and k[2].has(9) and k[2].has(10)) else "That has been taken already. It is the same arm."})
		things.append({"id": id, "name": {"nightwatch": "night watch", "post": "post, with hours"}.get(id, id), "tab": k[0], "card": k[4], "is": k[5], "fee": k[1], "takes": PackedInt32Array(k[2]), "grade": 4, "awake": k[3], "arms": 0, "why": "They have not the hand for it." if id == "stitch" else "", "says": "That is one of the nice ones.", "minutes": 25.4, "over": over, "look": look_of(id), "shapes": PackedStringArray(["pick", "shovel", "axe", "hammer"]) if id == "helve" else PackedStringArray(), "does": "as good a light as three candles", "weapon": k[0] == 6})
	return {"id": who, "name": "Clementine", "works": "The Reclamation Works of Meridian", "house": int(get_meta("black", 0)), "on": true, "tall": 1.62, "why": "", "clerk": "lantern", "clerk_says": "Nineteen years of nights. I should say a lantern.",
		"says": PackedStringArray(["Made into something? Then it is the green one. Nothing is paid for them. You pay us.", "Four houses in nineteen years. I should think of a key.", "Will you ask her yourself, when it comes to it? Some do. It goes better.", "She has one spine. You will have to choose.", "Most people take the umbrella."]), "any": "Would you still know me?", "cut": 9.6, "round": 14.1, "things": things,
		"tabs": PackedStringArray(["Beasts", "Wheels", "House", "Plate", "Hands", "Lamps", "Arms"]), "ticks": [{"id": "off", "name": "Off first", "coins": 2.0}, {"id": "myself", "name": "I will ask her myself", "coins": 0.0}, {"id": "keeps", "name": "She keeps her own name", "coins": 2.0}, {"id": "bare", "name": "Nothing engraved", "coins": 1.0}, {"id": "free", "name": "Without the governor", "coins": 15.0}],
		"fields": PackedStringArray(["", "who they are", "head", "eyes", "colour of the hair", "voice", "spine", "back", "coat", "left arm", "right arm", "shins", "wire and cell"]), "has": {"left": true, "right": true, "back": true, "shins": true, "head": true}, "coins": 212.4, "hour": 14.2, "pace": 0.27, "class_of": "nandroid"}

func works_sum(_lot: Vector2i, o: Dictionary) -> Dictionary:
	var all: float = KINDS[o["kind"]][1]
	for k in o["more"]:
		all += KINDS[k][1]
	all += (2.0 if o["off"] else 0.0) + (2.0 if o["keeps"] else 0.0) + (1.0 if o["bare"] else 0.0)
	return {"word": "", "all": all, "arms": 0, "things": PackedStringArray()}

func works_would_be(_lot: Vector2i, _who: int, _slot: int, kind: String, shape: int) -> Dictionary:
	if kind == "helve":
		return {"look": BloomWorld.good_roll({"kind": kind, "class": "nandroid", "model": "0", "grade": "4", "seed": "11", "shape": str(shape)})}
	return {"look": look_of(kind)} if look_of(kind) != 0 else {}

func works_turns(look: int) -> Dictionary:
	return BloomWorld.good_model(look)

func works_give(_lot: Vector2i, _o: Dictionary) -> Dictionary:
	signed = true
	return {"word": "", "lot": 40312, "coins": -22.0, "said": "Clementine is taken through the door on the left. Your half of the ticket is in your bag."}

func works_orders(_lot: Vector2i) -> Dictionary:
	var base := {"grade": 4, "half": true, "over": false}
	return {"name": "The Reclamation Works of Meridian", "house": int(get_meta("black", 0)), "orders": [
		base.merged({"order": 7, "lot": 40312, "name": "Clementine", "what": "a lantern", "kind": "lantern", "words": "lies ready, behind door seven", "ready": true, "making": false, "door": 6, "where": "behind door seven", "no": 31, "minutes": 0.0, "days": 0.4}),
		base.merged({"order": 9, "lot": 40377, "name": "Unit 7 Prudence", "what": "a shellback", "kind": "shellback", "words": "is being made", "ready": false, "making": true, "door": 0, "where": "", "no": 0, "minutes": 3.7, "days": 0.0}),
		base.merged({"order": 9, "lot": 40381, "name": "Tallow", "what": "a hound", "kind": "hound", "words": "ordered, and hung up", "ready": false, "making": false, "door": 0, "where": "", "no": 0, "minutes": 21.0, "days": 0.0})],
		"old": [{"lot": 39122, "name": "Rosemary", "words": "Nobody came for it"}], "within": [], "doors": [
		{"n": 2, "lamp": 2, "what": "a latchkey", "no": 5, "who": "", "coins": 0.0, "yours": false, "where": ""}, {"n": 6, "lamp": 2, "what": "a lantern", "no": 31, "who": "Clementine", "coins": 0.0, "yours": true, "where": ""}, {"n": 0, "lamp": 1, "what": "", "no": 0, "who": "", "coins": 0.0, "yours": false, "where": ""}, {"n": 11, "lamp": 3, "what": "a lodestar", "no": 12, "who": "Ada", "coins": 0.0, "yours": false, "where": ""},
		{"n": 24, "lamp": 4, "what": "a hound", "no": 44, "who": "Mutt", "coins": 36.0, "yours": false, "where": "on the first stand in the window"}, {"n": 28, "lamp": 4, "what": "a brolly", "no": 45, "who": "", "coins": 14.0, "yours": false, "where": "in the window"}],
		"about": 87, "most": 120, "coins": 212.4, "hour": 14.2, "busy": false, "out_of_it": 20.0, "no_half": 5.0}

func works_fetch(_lot: Vector2i, _order: int, _look: bool) -> Dictionary:
	fetched = true
	return {"word": "", "said": "You lay your half on the counter."}

func works_half(_lot: Vector2i, _no: int) -> Dictionary:
	return {"word": "", "said": "You are late."}

func works_have_back(_lot: Vector2i, _no: int, _whole: bool) -> Dictionary:
	return {"word": "", "said": "They are let down again."}

func works_doll(_id: int) -> String:
	return "x"

func sitter_sees(_at: Vector3) -> void:
	pass

func works_intake(_lot: Vector2i) -> Dictionary:
	return {"name": "The Reclamation Works of Meridian", "house": int(get_meta("black", 0)), "makes": true, "with": [{"id": 0, "slot": 3, "name": "a left arm", "state": "as good as new", "kg": 3.4, "pays": 6.0, "on": false, "note": "", "why": "", "in_sight": false}], "newer": [], "board": [{"id": "off", "name": "Off first", "coins": 2.0}, {"id": "keep", "name": "Kept, a day", "coins": 1.0}, {"id": "days", "name": "A day more", "coins": 1.0}], "reasons": [{"id": "none", "text": "none"}], "tickets": [], "hall": [], "coins": 212.4}
