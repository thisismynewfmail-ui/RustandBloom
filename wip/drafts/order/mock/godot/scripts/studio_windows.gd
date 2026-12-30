extends RefCounted
## Windows about androids want somebody to be about, something in the bag, and a house to stand in, before there is any sense in
## taking a picture of them. `game.gd` asks here before it opens a window for one (`screen=`, `tour=`). In a tour each window
## says for itself what it wants, in the way of tours:
##
## tools/shot.sh /abs/out.png 1280x720 res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 loose=5 coins=900 \
##     tour=droid:class~nandroid:lose~right_arm:mine~1:tab~1,person:class~labor:tab~3,works,showroom:tab~3,works_store:board~heads,works_desk:st~header
##
## and by itself with `screen=droid make=class:nandroid,lose:right_arm+left_leg,mine:1`. `class` and what follows are what
## `droid_make` takes; `up` puts them into one's hands, `follow` has them come along; `loose=5` is so many loose parts in the bag.
## `works_order:class~nandroid:mine~1:follow~1:kind~lantern` is the green sheet, and with `works_pickup` and the same behind it whoever that is has been made into it, and lies behind one of the little doors.

const HOUSES := {"works": ["android factory", "android works"], "showroom": ["android factory", "android works"], "another": ["android factory", "android works"],
	"works_desk": SCRAP, "works_intake": SCRAP, "works_store": SCRAP, "works_tally": SCRAP, "works_order": GREAT, "works_pickup": GREAT}
const SCRAP := ["recycling centre", "reclamation yard"]
const GREAT := ["great reclamation works", "great reclamation yard", "recycling centre", "reclamation yard"]
const MAKES := ["class", "model", "grade", "coat", "lose", "worn", "mine", "price", "off", "charge"]
const SEATS := ["left_arm", "right_leg", "torso", "right_arm", "left_leg"]


static func before(game: Node, n: String, o: Dictionary, args: Dictionary) -> void:
	var w: BloomWorld = game.world
	if args.has("coins"):
		w.tweak(1, "coins", float(args["coins"]))
	if args.has("loose") and not game.has_meta("loose"):
		game.set_meta("loose", true)
		for i in int(args["loose"]):
			var c: String = ["nandroid", "basic", "labor", "fembot", "misc"][i % 5]
			var p: Dictionary = w.part_new({"class": c, "model": i * 3 % 15, "seat": SEATS[i % 5], "grade": [4, 2, 0, 5, 1][i % 5], "seed": 11 + i, "coat": 0 if i % 3 else 5, "worn": i * 3})
			w.part_gain(p["lump"])
			print("in the bag: ", p["name"])
	var made := {}
	for g in String(args.get("make", "")).split(",", false):
		made[g.get_slice(":", 0)] = g.get_slice(":", 1)
	for k: String in MAKES:
		if o.has(k):
			made[k] = str(o[k])
	if HOUSES.has(n) and not o.has("lot"):
		for h: String in HOUSES[n]:
			var l: Dictionary = w.lot_near(h, -1)
			if not l.is_empty():
				o["lot"] = Vector2i(l["town"], l["lot"])
				print("off to ", l["name"], " in ", l["place"])
				w.player_at(w.settle(l["entry"]))
				await game._linger(4.0)
				break
	if n in ["works_order", "works_pickup"] and o.has("lot") and not w.works_intake(o["lot"]).get("makes", false):
		# (as long as no town has one of the great works of its own)
		w.works_becomes(o["lot"], 3 if int(w.works_intake(o["lot"]).get("house", 0)) == 1 else 2)
		await game._linger(2.0)
	if not made.has("class"):
		return
	made["lose"] = String(made.get("lose", "")).replace("+", ",")
	var ahead: Vector3 = (game.player.look_dir() * Vector3(1, 0, 1)).normalized()
	var id: int = w.droid_make(made, w.settle(w.player_spot() + ahead * 1.9 + Vector3(0, 0.5, 0)))
	var t := Time.get_ticks_msec()
	while w.head_of(id) == Vector3.ZERO and Time.get_ticks_msec() - t < 20000:
		await game.get_tree().process_frame
	if o.has("up"):
		print("taken up: ", w.droid_lift(id))
	if o.has("follow"):
		print("told to follow: ", w.droid_bid(id, "follow"))
	print("made: ", w.droid(id).get("name", "nobody"), ", ", w.droid(id).get("body", ""))
	if n != "pages":
		o["id"] = id
	if n == "works_pickup" and o.has("kind"):
		print("ordered: ", w.works_give(o["lot"], {"who": id, "how": "make", "why": "none", "kind": o["kind"], "more": PackedStringArray(["shellback"])}))
		w.live(true, 20.0)
		t = Time.get_ticks_msec()
		while Time.get_ticks_msec() - t < 400000 and Array(w.works_orders(o["lot"])["orders"]).any(func(q): return not q["ready"] and not q["over"]):
			await game.get_tree().process_frame
		w.live(true)
		print("how it stands: ", Array(w.works_orders(o["lot"])["orders"]).map(func(q): return "%s, %s" % [q["what"], q["words"]]))
