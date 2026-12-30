diff --git a/docs/systems/made-to-go-about.md b/docs/systems/made-to-go-about.md
index 54d8c22..711a3e0 100644
--- a/docs/systems/made-to-go-about.md
+++ b/docs/systems/made-to-go-about.md
@@ -1,6 +1,7 @@
 # Made to go about
 
-**Code:** how anybody gets what is theirs, `life/wrought/given.rs`; the roadster, `life/wrought/ride.rs`, and what she looks like, `droid/wrought/roadster.rs`. The tests: `life/wrought/ridden.rs`.
+**Code:** how anybody gets what is theirs, `life/wrought/given.rs`; the roadster, `life/wrought/ride.rs`, and what she looks like, `droid/wrought/roadster.rs`; the two weapons, `life/wrought/trigger.rs` and `droid/wrought/weapon.rs`;
+whoever goes about on another body, `life/wrought/beasts.rs` and `droid/wrought/borne.rs`. The tests: `life/wrought/ridden.rs`, `life/wrought/aimed.rs`, `life/wrought/walked.rs`.
 **Seen in the game:** in creative mode, in the bag, on the page *Great works*: take one, and it stands there.
 
 ## The idea
@@ -37,13 +38,60 @@ What she looks like is drawn in pieces (`Drawn::shape`), because it turns in pie
 way (`reaching`), and both hands are shut round the collar in which it turns, one over the other. Over the wheels lie the caps of her shoulders. Everything that is not her is plain iron. Her head is drawn as heads are, and `NECK` says where.
 Where the bars, the saddle and the pedals are, and how large the wheels, stands once, as numbers at the top of that file; the vehicle is measured by it.
 
+## The two that have to agree
+
+A sidearm and a longeye are weapons like any other ([weapons](weapons.md)): a piece out of the same table, with a barrel, an action and a load. Only the pull of the trigger is asked first, once, in one place, for whoever has it in their hand:
+`Stage::before_the_barrel` says whom she sees before it, and what she makes of that (`Would`).
+
+| in this order | |
+|---|---|
+| she is switched off, or there is no page about her | never: a thumb that is not hers does not reach |
+| somebody who is not grown within two metres of the line | never, whoever has it, whoever pays, governor or none |
+| nobody there, or a beast | yes |
+| whoever has it was struck by that one, and pulls a second time within four seconds | yes |
+| the longeye has not yet said the name of whom she sees, or not a second and a half ago | not yet: she says it first |
+| her governor has been taken out | yes |
+| she is fond of whoever that is (over .30) | no |
+| they were born, have done nothing for twenty seconds, and her governor holds | no |
+
+`No` is always said, never only a click: with a line for it (`BORN`, `CHILD`, `FOND`, and in answer to a second try `TWICE`), and in the sights the lid goes down over her eye. What she has seen, whom she has hit and whom she would not hit is written down (`she_has_hit`, `Seen`), and
+comes back when they meet: she knows them. Whoever has had the governor taken out has a weapon that asks nobody; and one time in forty that is she herself (`HERSELF`), when whoever signed for her stands within fourteen metres.
+
+What the weapon looks like is told by the piece itself: `print_of` packs class, model and casting into the number a weapon is saved by, so it is whole without a page. The iron, with everything on it that moves, comes out of the gunsmith's table
+(`bloom_arms`, `parts/great.rs`); her arm is a second model on the same joints (`weapon::model`), out of the drawing of her own class. The one breaks at the elbow, the other has the slide for an elbow, the third is pumped; and whoever holds her holds her by the hand (`Points::palm`).
+
+## Those who go about on another body
+
+`borne::another` puts trunk and legs of a service body under her own head: new, in whichever of the twenty-four colours of the spray cans is nearest to hers, and without collar, chain, bell or rope (`Figure::free`). From then on she is somebody on the stage like anybody, `Droid::into` says by which page, and every question about her
+(`able`, `go`, `may_strike`, what she is to do about the house) has its answer where it always had. What of hers is on it is hung there by its joint, for the player's eyes and for the likeness on a card alike: her own back, beaten until it fits; for a scout the two hoops her head hangs in; on the lids of the two baskets her own two hands (`Society::hers_on_it`).
+
+| | what only she does | where |
+|---|---|---|
+| **hound** (`mutt`), in front on her own two hands | a blow of 2.4, and she may lay hold of whoever was born; of nobody who is not grown, and of nobody she is fond of: before those she stands between | `is_hers_to_hold`, `would_sooner_not`, `a_hound_looks_about` |
+| | whoever holds something of somebody's out to her is taken to them (`Order::Seek`), and she waits when one falls behind | `is_shown_something` |
+| | by night she is across the door, one night in nine across her old one; and a strange step within fourteen metres ends the sleep of whoever lies behind it | `lies_across_a_door`, `a_strange_step` |
+| **burden** (`burro`) | twenty-four places. They open for whoever has her papers; anybody else has to bend her hands open for forty-five seconds, and she calls. She stops forty metres before a scrap works, and waits | `may_look_in`, `at_the_lids`, `a_burden_minds_the_way` |
+| **scout** (`bead`) | goes where one points (`Order::Look`), up to sixty metres, looks round for four seconds and comes back and says whom she saw, up to six | `is_sent_to_look`, `what_she_saw` |
+| **orderly** (`kidney`), with her own two hands | dresses whoever is worst within four metres, six a day; wounds knit 1.3 times as fast in a house with her in it | `an_orderly_looks_round`, `knits` |
+| **a post, with hours** | the work of that body, out of its `jobs` | `droid/trade.rs` |
+
+Townspeople have all of it as the player has: they take a hound along sooner than anything else that is theirs, more comes home with a burden behind them, whoever has a scout points, and nobody is fetched away in the dark who has a hound by them. For the player there is one key to point with (`Stage::points`): with something in one's hand that belongs to somebody it is held out to the hound, else it is the scout who goes and looks.
+
+There are two sizes of such a body, and whoever was built for the docks gets the larger (`LARGE` in `droid/form.rs`).
+
 ## Do not
 
 * Do not put her anywhere by hand: `a_roadster` makes the vehicle, and `Stage::is_given` calls it.
 * Do not lift her head out of it, and do not take her apart for the iron. A hammer breaks her up like any other, and then she lies there and has lost nothing but the wheels (`is_broken_out_of`).
 * Nobody under eighteen rides her, has her or is told anything about her but "That's not for you."
 * Do not fetch her home with the carts. That she is not where one left her is the whole of it.
+* Do not ask her twice for one shot, and do not decide anywhere else whether she would: `before_the_barrel` is asked when the trigger is pulled, and what it says is carried along (`Before`).
+* Do not hang anything round a neck that is somebody's own, and give nobody anything to whistle for her with.
 
 ## Tests
 
 `cargo test -p bloom_core -- life::wrought::ridden life::wrought::ride droid::wrought::roadster drive::`
+
+`cargo test -p bloom_core -- life::wrought::aimed life::wrought::trigger droid::wrought::weapon`
+
+`cargo test -p bloom_core -- life::wrought::walked life::wrought::beasts droid::wrought::borne life::sayso`
diff --git a/docs/systems/weapons.md b/docs/systems/weapons.md
index 6cea372..549c651 100644
--- a/docs/systems/weapons.md
+++ b/docs/systems/weapons.md
@@ -30,7 +30,7 @@ of its maker, every material, every mark.)
 | File | What it says |
 |---|---|
 | `bloom_arms/src/class.rs` | the thirty-four kinds (`Class`) with their numbers, the twenty kinds of harm (`Harm`), how each is held (`Hold`) and worked (`Action`) |
-| `bloom_arms/src/maker.rs` | sixteen makers: what each makes, for which people, and what all their work does. (And a seventeenth, the great works, outside of `Maker::ALL`: they make weapons out of somebody, to order, and nobody comes by one by chance: [things with somebody in them](things-with-somebody-in-them.md)) |
+| `bloom_arms/src/maker.rs` | sixteen makers: what each makes, for which people, and what all their work does. (And a seventeenth, the great works, outside of `Maker::ALL`: they make weapons out of somebody, to order, and nobody comes by one by chance: [things with somebody in them](things-with-somebody-in-them.md). Two of those have to agree before they go off: [made to go about](made-to-go-about.md)) |
 | `bloom_arms/src/parts/mod.rs` | the table of parts, nine `Slot`s; a file for each group of makers beside it |
 | `bloom_arms/src/kit.rs` | the bench parts are made on: boxes, tapers, plates, joints, and the `Points` hands and eyes want to know of |
 | `bloom_arms/src/paint.rs`, `bloom_arms/src/look.rs` | materials as ramps of six colours and how the light lies on them; the eight places they are used in (`Look`), and the letters drawings are made in |
diff --git a/godot/scripts/player.gd b/godot/scripts/player.gd
index d4c001a..0d744ee 100644
--- a/godot/scripts/player.gd
+++ b/godot/scripts/player.gd
@@ -255,6 +255,7 @@ func _process(dt: float) -> void:
 	game.hud.hold = hold
 	game.hud.scoped = _raise > 0.8
 	game.hud.arms.eye(_trig if _raise > 0.86 else {})
+	game.hud.arms.wont = _trig.get("wont", 0)
 	game.hud.compass = -yaw
 
 
@@ -548,6 +549,11 @@ func _hands(dt: float) -> void:
 			game.sound("tick", 0.4)
 	if Input.is_action_just_pressed("turn"):
 		_turn += PI * 0.25
+	# whoever goes about with one on another body knows what is meant when one points, or holds something out
+	if Input.is_action_just_pressed("bell"):
+		var said: String = world.point_at()
+		if said != "":
+			game.hud.toast(said, "word", "talk")
 	# a chain in the hand: a tap jerks it, held down it is hauled in
 	var led: int = world.chained() if collar else 0
 	if led > 0:
diff --git a/godot/scripts/prefs.gd b/godot/scripts/prefs.gd
index 6c54d8a..467865b 100644
--- a/godot/scripts/prefs.gd
+++ b/godot/scripts/prefs.gd
@@ -16,7 +16,7 @@ const COMMANDS := [
 	["bag", "Bag and hand crafting", "Tab", "I"], ["people", "People you know", "J", ""], ["map", "Map", "M", ""], ["standing", "What they say of you", "K", ""], ["market", "Prices and shares", "N", ""],
 	["phone", "Handset", "P", ""], ["party", "Those who walk with you", "O", ""], ["view", "See yourself", "F5", ""],
 	["vitals", "What the body wants: show or hide", "V", ""], ["minimap", "Small map: show or hide", "B", ""], ["pointer", "Free the pointer while held", "Alt", ""], ["help", "What everything is, and every key", "F1", ""], ["say", "Say something aloud", "Y", ""],
-	["bell", "Riding: the bell", "H", ""], ["lantern", "Riding: the lantern", "L", ""], ["chase", "Riding: from the seat, or from behind", "V", ""],
+	["bell", "Riding: the bell. On foot: point, or hold something out", "H", ""], ["lantern", "Riding: the lantern", "L", ""], ["chase", "Riding: from the seat, or from behind", "V", ""],
 	["inspect", "Look into someone", "F2", ""], ["creative", "Creative mode", "F4", ""], ["capsule", "Capsule (creative mode): somebody in, or out", "J", ""], ["admin", "The overseer's view", "F6", ""], ["debug", "Under the skin", "F7", ""], ["photo", "Take a picture", "F12", ""],
 	["menu", "Menu", "Escape", ""],
 	["slot1", "First on the belt", "1", ""], ["slot2", "Second", "2", ""], ["slot3", "Third", "3", ""], ["slot4", "Fourth", "4", ""], ["slot5", "Fifth", "5", ""],
diff --git a/godot/scripts/studio_parts.gd b/godot/scripts/studio_parts.gd
index 7fa2450..a3b0d8f 100644
--- a/godot/scripts/studio_parts.gd
+++ b/godot/scripts/studio_parts.gd
@@ -358,7 +358,7 @@ static func _order(s: String, args: Dictionary) -> Dictionary:
 static func play(game: Node, args: Dictionary) -> void:
 	if args.has("album"):
 		await _album(game, args)
-	elif ["droids", "heads", "pieces", "bear", "shelve", "good", "given", "laid"].any(func(k): return args.has(k)):
+	elif ["droids", "heads", "pieces", "bear", "shelve", "good", "given", "laid", "goes", "door"].any(func(k): return args.has(k)):
 		await _set_out(game, args)
 
 
@@ -428,6 +428,23 @@ static func _set_out(game: Node, args: Dictionary) -> PackedInt64Array:
 	var laid := _some(args, "laid", "")
 	for i in laid.size():
 		print("no. ", w.show_good_at(_good(laid[i], args), row.call(i, laid.size(), off)), ", ", laid[i], ", lies there")
+	# whoever goes about by herself, in a row: `goes=hound:nandroid:3,burden:labor:1`; or found in the morning beside somebody's door: `door=roadster:nandroid:3`
+	var goes := _some(args, "goes", "")
+	for i in goes.size():
+		var q: Dictionary = w.show_goer(_good(goes[i], args), row.call(i, goes.size(), off + 0.6), game.player.yaw + PI + deg_to_rad(float(args.get("turned", "0"))))
+		all.append(q.get("id", 0))
+		print("no. ", q.get("no", 0), ", ", goes[i], ", stands there")
+	if args.has("door"):
+		var o := _good(args["door"], args)
+		o["door"] = "1"
+		var q: Dictionary = w.show_goer(o, w.player_spot(), 0.0)
+		all.append(q.get("id", 0))
+		var way: Vector3 = ((q["at"] - q["out"]) * Vector3(1, 0, 1)).normalized()
+		var out: Vector3 = way.rotated(Vector3.UP, deg_to_rad(float(args.get("round", "55"))))
+		w.player_at(w.settle(q["at"] + out * float(args.get("back", "3.2")) + Vector3(0, 0.5, 0)))
+		await game._linger(1.5)
+		game.player.look_at_point(q["at"] + Vector3(0, float(args.get("gl", "0.8")), 0))
+		print("no. ", q["no"], ", ", args["door"], ", leans beside the door of ", q["who"], " at ", q["at"])
 	if args.has("bear"):
 		var o := _order(args["bear"], args)
 		if o.has("seat"):
diff --git a/godot/scripts/ui/arms_hud.gd b/godot/scripts/ui/arms_hud.gd
index fd4a974..85b4c4d 100644
--- a/godot/scripts/ui/arms_hud.gd
+++ b/godot/scripts/ui/arms_hud.gd
@@ -20,6 +20,9 @@ var leaf: Hud.Pane  # beside whatever lies there
 var _near := 1.0  # how much nearer things look through whatever one has one's eye to; 1 for nothing
 var _by := 2  # whose glass it is, as the gunsmiths are numbered
 var _wound := 0.0
+var wont: int = 0  # what whoever has been made into it says to whoever stands before the barrel (`trigger`): 0 is yes, 2 a child
+var _mist := 0.0  # how far the glass has misted over, from the inside
+var _lid := 0.0  # how far the lid is down before it
 var _astray := 0.0  # where a shot may go just now, in units of the page round the middle
 var _close := 0.0  # 1 when what is looked at is within reach of what is in the hand
 var _which := "-"  # what was in the hand a moment ago
@@ -42,6 +45,7 @@ func hand() -> Variant:
 ## One's eye is at the sights of it, or is not: what `trigger` said of the weapon, or nothing.
 func eye(t: Dictionary) -> void:
 	_near = t.get("glass", 1.0) if t.has("weapon") else 1.0
+	_mist = t.get("mist", 0.0)
 	if _near > 1.0:
 		_by = t["weapon"]["maker"]
 		_wound = t.get("charge", 0.0)
@@ -71,6 +75,9 @@ func step(dt: float) -> void:
 	_astray = lerpf(_astray, to, 1.0 - exp(-dt * (30.0 if to > _astray else 12.0)))
 	var close: bool = hud.aim.get("kind", "") in ["person", "beast"] and hud.aim.get("dist", 99.0) < hold.get("reach", 0.0) + REACH
 	_close = move_toward(_close, 1.0 if close else 0.0, dt * 8.0)
+	# (it is an eye: it blinks, and before a child it is shut)
+	var blinks := _by == Eyeglass.WORKS and fposmod(_t, 5.3) < 0.09
+	_lid = move_toward(_lid, 1.0 if _by == Eyeglass.WORKS and wont == 2 or blinks else 0.0, dt * 14.0)
 
 
 ## What stands on each of its pieces just now. `gone`: how far a window has pushed the page aside.
@@ -80,7 +87,7 @@ func arrange(gone: float) -> void:
 	glass.visible = _near > 1.0
 	if glass.visible:
 		# (only what the Visitors look through looks back)
-		glass.keep([_by, _near, roundi(_wound * 24.0), roundi(_t * 20.0) if _by == Eyeglass.VISITOR else 0])
+		glass.keep([_by, _near, roundi(_wound * 24.0), roundi(_t * 20.0) if _by == Eyeglass.VISITOR else 0, roundi(_lid * 16.0), roundi(_mist * 24.0)])
 		glass.hang(Vector2(sin(_t * 1.3), cos(_t * 1.7)) * hud.size.y * 0.0025)
 	var out: bool = clear and hold.get("arm", false)
 	works.visible = out
@@ -150,7 +157,7 @@ func _wants() -> bool:
 
 ## For the crosshair, which is painted only when it is another one.
 func aim_now() -> Array:
-	return [hud.hold.get("cross", "") if hud.hold.get("arm", false) else "", roundi(_astray * UI.k), roundi(_close * 8.0)]
+	return [hud.hold.get("cross", "") if hud.hold.get("arm", false) else "", roundi(_astray * UI.k), roundi(_close * 8.0), wont > 0]
 
 
 ## And for the console.
@@ -214,7 +221,7 @@ func held(c: Hud.Pane, r: Rect2, it: Dictionary) -> void:
 
 ## Whatever its maker has scratched on the glass, and the dark round it.
 func paint_glass(c: Hud.Pane) -> void:
-	Eyeglass.paint(c, hud.size, _near, _by, _t, Vector2.ZERO, _wound)
+	Eyeglass.paint(c, hud.size, _near, _by, _t, Vector2.ZERO, _wound, _lid, _mist)
 
 
 ## A crosshair that says what the weapon is like: how far it scatters, and what it wants pointing at. Short strokes, dark round
@@ -222,6 +229,9 @@ func paint_glass(c: Hud.Pane) -> void:
 func reticle(c: Hud.Pane, at: Vector2, tone: Color) -> bool:
 	var h := hud.hold
 	var kind: String = h.get("cross", "hand") if h.get("arm", false) else "hand"
+	# (whoever has to agree and does not: a lid that is shut)
+	if wont > 0 and h.get("arm", false):
+		kind = "lid"
 	if kind == "hand":
 		return false
 	var strokes: Array[Rect2] = []
@@ -232,8 +242,14 @@ func reticle(c: Hud.Pane, at: Vector2, tone: Color) -> bool:
 		strokes.append(Rect2(at + d * from - n, d * long + n * 2.0).abs())
 	var dot := func(n: float) -> void: strokes.append(Rect2(at - Vector2(n, n), Vector2(n, n) * 2.0))
 	var s := roundf(clampf(_astray, 5.0, 220.0) * UI.k) / UI.k
-	dot.call(1.0)
+	if kind != "lid":
+		dot.call(1.0)
 	match kind:
+		"lid":
+			bends.append([12.0, 0.30, PI - 0.30])
+			for d: float in [-0.62, 0.0, 0.62]:
+				var n := Vector2.DOWN.rotated(d)
+				strokes.append(Rect2(at + n * 16.5 - Vector2(1.0, 1.0), Vector2(2.0, 2.0)))
 		"ring":
 			# all of it goes somewhere in here
 			s = maxf(s, 11.0)
diff --git a/godot/scripts/ui/eyeglass.gd b/godot/scripts/ui/eyeglass.gd
index cd7f845..82d8287 100644
--- a/godot/scripts/ui/eyeglass.gd
+++ b/godot/scripts/ui/eyeglass.gd
@@ -5,7 +5,7 @@ extends RefCounted
 ## what the Visitors look through looks back.
 
 ## (the makers, as `bloom_arms::Maker` numbers them)
-enum { HOB, VERRIER, UNION, QUIETLINE, RAIJIN, EISENBART, SHIRAKAWA, CINDERLOCK, WRACKHAM, SETHAR, GUTTER, TARNISH, VISITOR, HUSBANDRY, ELDER, NOBODY }
+enum { HOB, VERRIER, UNION, QUIETLINE, RAIJIN, EISENBART, SHIRAKAWA, CINDERLOCK, WRACKHAM, SETHAR, GUTTER, TARNISH, VISITOR, HUSBANDRY, ELDER, NOBODY, WORKS }
 
 ## [ring, tint of the glass, what is drawn on it]
 const LOOK := {
@@ -13,6 +13,7 @@ const LOOK := {
 	VERRIER: ["b88a35", "16161c", "120e06"], HOB: ["7a5a2c", "1c1408", "120d05"], WRACKHAM: ["94703a", "0c1820", "100c06"],
 	QUIETLINE: ["2c2f36", "0c1622", "ff4a4a"], RAIJIN: ["2a2140", "120a2a", "ff5ad8"], TARNISH: ["8a5a34", "0c241c", "120c06"],
 	GUTTER: ["5a4636", "1c2a10", "16120a"], VISITOR: ["122a34", "04202a", "6ff0e0"], HUSBANDRY: ["3a2420", "240606", "ff5040"], ELDER: ["17131f", "0a0614", "f0c050"],
+	WORKS: ["6a5226", "0a1216", "0c0b0a"],
 }
 
 
@@ -36,7 +37,8 @@ static func _rim() -> Texture2D:
 
 
 ## `near`: how much nearer things look. `t`: any clock. `sway`: how the hand trembles, pixels.
-static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: float, sway := Vector2.ZERO, charge := 0.0) -> void:
+## Of whoever has been made into one: `lid`, how far it is down, and `mist`, how far she has breathed on it.
+static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: float, sway := Vector2.ZERO, charge := 0.0, lid := 0.0, mist := 0.0) -> void:
 	var l: Array = LOOK.get(maker, LOOK[UNION])
 	var ring := Color(l[0])
 	var tint := Color(l[1])
@@ -50,6 +52,11 @@ static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: flo
 	on.draw_arc(c, r * 0.93, -2.55, -1.95, 24, Color(1, 1, 1, 0.10), r * 0.022, true)
 	on.draw_arc(c, r * 0.88, 0.55, 0.85, 16, Color(1, 1, 1, 0.05), r * 0.016, true)
 	_mark(on, c, r, near, maker, ink, t, charge)
+	if mist > 0.0 and maker == WORKS:
+		on.draw_circle(c, r, Color(0.62, 0.66, 0.68, 0.30 * mist * mist))
+		on.draw_texture_rect(_rim(), Rect2(c - Vector2(r, r), Vector2(r, r) * 2.0), false, Color(0.62, 0.66, 0.68, minf(1.4 * mist, 1.0)))
+	if lid > 0.0:
+		_shut(on, c, r, lid, ring)
 	# ---- and the dark round it
 	var pts := PackedVector2Array()
 	var far := size.length()
@@ -64,6 +71,21 @@ static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: flo
 	on.draw_arc(c, r * 1.004, -2.7, -1.7, 32, ring.lightened(0.45), r * 0.006, true)
 
 
+## A lid of brass before it, that comes down from above.
+static func _shut(on: CanvasItem, c: Vector2, r: float, lid: float, ring: Color) -> void:
+	var low := -1.0 + 2.04 * minf(lid, 1.0)
+	var pts := PackedVector2Array()
+	for i in 33:
+		var x := -1.0 + i / 16.0
+		pts.append(c + Vector2(x, -sqrt(maxf(1.0 - x * x, 0.0))) * r)
+	for i in 33:
+		var x := 1.0 - i / 16.0
+		var y := minf(low + 0.16 * (1.0 - x * x), sqrt(maxf(1.0 - x * x, 0.0)))
+		pts.append(c + Vector2(x, maxf(y, -sqrt(maxf(1.0 - x * x, 0.0)))) * r)
+	on.draw_colored_polygon(pts, Color("080706"))
+	on.draw_polyline(pts.slice(33), ring.darkened(0.25), r * 0.014, true)
+
+
 static func _mark(on: CanvasItem, c: Vector2, r: float, near: float, maker: int, ink: Color, t: float, charge: float) -> void:
 	var w := maxf(r * 0.0045, 1.0)
 	var bar := func(a: Vector2, b: Vector2, wide: float, col: Color) -> void: on.draw_line(c + a * r, c + b * r, col, wide, true)
@@ -134,6 +156,12 @@ static func _mark(on: CanvasItem, c: Vector2, r: float, near: float, maker: int,
 				for j in 3:
 					on.draw_arc(c, r * (0.40 + i * 0.11), q + j * TAU / 3.0, q + j * TAU / 3.0 + 1.1 - i * 0.25, 20, Color(ink, 0.42 - i * 0.1), w * 1.6, true)
 			on.draw_circle(c, r * 0.007, Color.WHITE, true, -1, true)
+		WORKS:
+			# (it is what somebody sees with. There is nothing drawn on it: one looks at whatever she looks at, and round the rim is the colour of her eye)
+			for i in 72:
+				var d := Vector2.from_angle(i * TAU / 72.0 + 0.03 * sin(i * 7.0))
+				bar.call(d * (0.93 + 0.03 * sin(i * 3.7)), d * 0.995, w * 0.9, Color("3a5560", 0.30))
+			on.draw_circle(c, r * 0.006, Color(ink, 0.75), true, -1, true)
 		HUSBANDRY, ELDER, SETHAR:
 			for i in 4:
 				var a := i * PI / 2 + PI / 4
diff --git a/godot/scripts/ui/hud.gd b/godot/scripts/ui/hud.gd
index 9853f2c..8a2b7fd 100644
--- a/godot/scripts/ui/hud.gd
+++ b/godot/scripts/ui/hud.gd
@@ -595,7 +595,7 @@ func _arrange() -> void:
 	_right.visible = side < 170.0
 	if side < 170.0:
 		_belts.hang(Vector2(0, side))
-		_belts.keep([_load, _slot, _clock if _belt_moves else 0.0, _touch(_belts), _good_for(), ArmsCard.wet()])
+		_belts.keep([_load, _slot, _clock if _belt_moves else 0.0, _touch(_belts), _good_for() + _to_point(), ArmsCard.wet()])
 		_right.hang(Vector2(0, side))
 		_right.keep([_load, _slot, _drawn, arms.hand_now(), me["form"], me["creative"], _touch(_right)])
 		var b := 0.94 + 0.06 * sin(_clock * 1.9 + 2.0)
@@ -1142,7 +1142,12 @@ func _paint_belts(c: Pane) -> void:
 			_place(c, i, p, v[i])
 	# (last, so that its light lies on the others)
 	_place(c, _slot, p, v[_slot])
-	_keys(c, Vector2(size.x * 0.5, p.y - 24.0), _good_for(), 13)
+	_keys(c, Vector2(size.x * 0.5, p.y - 24.0), _good_for() + _to_point(), 13)
+
+
+## And what pointing would do, for whoever goes about with somebody on another body.
+func _to_point() -> Array:
+	return [[Prefs.hint("bell"), me["points"]]] if me.get("points", "") != "" and game.player.ride.is_empty() and dig < 0.0 and _quiet < 0.1 else []
 
 
 ## What can be done with what is in the hand, just here, as keys and words.
diff --git a/rust/crates/bloom_arms/src/frame.rs b/rust/crates/bloom_arms/src/frame.rs
index 80535f0..9c73cc8 100644
--- a/rust/crates/bloom_arms/src/frame.rs
+++ b/rust/crates/bloom_arms/src/frame.rs
@@ -66,6 +66,10 @@ impl Piece {
     pub fn frame(&self) -> Arc<Frame> {
         FRAMES.get(self, || {
             let weapon = self.facts();
+            if let Some(m) = crate::of::drawn(self) {
+                let (lo, hi) = m.bounds();
+                return Frame { works: Works::of(&weapon), weapon, at: m.at, joints: m.joints, lo, hi };
+            }
             let (at, joints, lo, hi) = model::bare(self.build(), self.class.action() == crate::class::Action::Hand);
             Frame { works: Works::of(&weapon), weapon, at, joints, lo, hi }
         })
diff --git a/rust/crates/bloom_arms/src/kit.rs b/rust/crates/bloom_arms/src/kit.rs
index cf108cd..5568ec1 100644
--- a/rust/crates/bloom_arms/src/kit.rs
+++ b/rust/crates/bloom_arms/src/kit.rs
@@ -85,6 +85,8 @@ pub struct Points {
     pub grip: Vec3,
     /// how far the grip leans, degrees: its foot toward the shooter
     pub rake: f32,
+    /// a grip that is itself as large as a hand is taken hold of from outside: so far to the side of its middle (x, on whichever side that hand is), up and back; nought, and it goes through the fist
+    pub palm: Vec3,
     pub fore: Option<(Vec3, Palm)>,
     /// where it meets the shoulder
     pub butt: Option<Vec3>,
diff --git a/rust/crates/bloom_arms/src/of.rs b/rust/crates/bloom_arms/src/of.rs
index 35c2a69..bc57e00 100644
--- a/rust/crates/bloom_arms/src/of.rs
+++ b/rust/crates/bloom_arms/src/of.rs
@@ -5,9 +5,12 @@
 //! under its number, on whatever thread they are.
 
 use crate::look::{self, Look};
+use crate::maker::Maker;
+use crate::model::Model;
 use crate::paint::{blend, tidy, tone, Mat};
+use crate::piece::Piece;
 use std::collections::BTreeMap;
-use std::sync::RwLock;
+use std::sync::{OnceLock, RwLock};
 
 /// Plain numbers.
 #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
@@ -28,6 +31,8 @@ pub struct Of {
     pub iris: u32,
     /// out of the black house: steel for brass
     pub steel: bool,
+    /// how many times nearer things are through that eye, in tenths; 0 is as through most of them
+    pub glass: u8,
 }
 
 static KNOWN: RwLock<BTreeMap<u32, Of>> = RwLock::new(BTreeMap::new());
@@ -47,6 +52,16 @@ pub fn known(no: u32) -> Option<Of> {
     if no == 0 { return None }
     KNOWN.read().ok()?.get(&no).copied()
 }
+/// Whoever can draw such a weapon as it is, out of her own arm: nobody in here has ever seen one. (`bloom_core::life::wrought::trigger`.)
+pub type Draws = fn(&Piece) -> Option<Model>;
+static DRAWS: OnceLock<Draws> = OnceLock::new();
+pub fn is_drawn_by(f: Draws) {
+    let _ = DRAWS.set(f);
+}
+pub fn drawn(p: &Piece) -> Option<Model> {
+    if p.maker != Maker::Works { return None }
+    DRAWS.get().and_then(|f| f(p))
+}
 /// Another world has other numbers.
 pub fn forget() {
     if let Ok(mut k) = KNOWN.write() { k.clear() }
@@ -60,7 +75,7 @@ fn paint(c: u32, sheen: f32) -> Mat {
 impl Of {
     /// Changes when it is to be seen.
     pub fn key(&self) -> u64 {
-        [self.class as u64 | (self.model as u64) << 8 | (self.holes as u64) << 16 | (self.grade as u64) << 24 | (self.steel as u64) << 32, self.shell as u64 | (self.second as u64) << 32, self.trim as u64 | (self.gaps as u64) << 32, self.glow as u64 | (self.hair as u64) << 32, self.iris as u64]
+        [self.class as u64 | (self.model as u64) << 8 | (self.holes as u64) << 16 | (self.grade as u64) << 24 | (self.steel as u64) << 32 | (self.glass as u64) << 40, self.shell as u64 | (self.second as u64) << 32, self.trim as u64 | (self.gaps as u64) << 32, self.glow as u64 | (self.hair as u64) << 32, self.iris as u64]
             .into_iter()
             .fold(0x0F, |k, v| crate::dice::mix(k ^ v))
     }
diff --git a/rust/crates/bloom_arms/src/parts/great.rs b/rust/crates/bloom_arms/src/parts/great.rs
index 0837ca2..17338a9 100644
--- a/rust/crates/bloom_arms/src/parts/great.rs
+++ b/rust/crates/bloom_arms/src/parts/great.rs
@@ -1,7 +1,9 @@
 //! What the great works make weapons of: parts of somebody. One file for the seventeenth maker.
 //!
-//! So far a backbone. It is a whip: fourteen vertebrae, as many as a whip has joints, on a cord of their own wire; the ball of a shoulder for a pommel, a handle bound with cord in the colour of the
+//! A backbone is a whip: fourteen vertebrae, as many as a whip has joints, on a cord of their own wire; the ball of a shoulder for a pommel, a handle bound with cord in the colour of the
 //! hair, and the last piece of brass. The colours are laid over it by its number (`of.rs`).
+//!
+//! What shoots is her own arm, and that is drawn by whoever has seen it (`of::drawn`). Of those there is only as much here as anybody needs who has not: a pipe, something to hold it by, and what it does to the numbers.
 
 use super::*;
 use crate::kit::{Bone, F};
@@ -44,6 +46,24 @@ pub fn shoulder_ball(b: &mut Bench, s: &mut Seat, _k: &Spec) {
     s.tail[0] = z + 3.0;
 }
 
+/// The least that a weapon can be, for whoever asks in here alone: a forearm of iron, bent down at the wrist.
+fn a_pipe(b: &mut Bench, s: &mut Seat, y: f32, back: f32, front: f32) {
+    let l = b.look;
+    b.oct([0.0, y], 2.0, back, front * 0.5, l.accent);
+    b.oct([0.0, y], 0.7, front * 0.5, front, l.dark);
+    b.cube([0.0, y * 0.4 - 1.0, 0.0], [2.2, y + 3.0, 2.6], l.metal);
+    *s = Seat { nose: front, face: front * 0.5, tail: [back, y, 3.0], crown: [back, front * 0.5, y + 2.0], port: [2.0, y, front * 0.5], bore: 1.4, ..*s };
+    b.at.grip = [0.0; 3].into();
+}
+pub fn forearm(b: &mut Bench, s: &mut Seat, k: &Spec) {
+    a_pipe(b, s, 4.0, 2.0, -12.0 - k.long * 0.4);
+}
+pub fn whole_arm(b: &mut Bench, s: &mut Seat, k: &Spec) {
+    a_pipe(b, s, 4.0, 12.0, -10.0 - k.long * 0.7);
+}
+/// (it is on that already)
+pub fn nothing_more(_: &mut Bench, _: &mut Seat, _: &Spec) {}
+
 /// Hung up in a loop, as it is carried.
 fn looped(b: &mut Bench, s: &mut Seat, k: &Spec, g: f32) {
     let l = b.look;
diff --git a/rust/crates/bloom_arms/src/parts/mod.rs b/rust/crates/bloom_arms/src/parts/mod.rs
index 03b0e01..3ea0ba8 100644
--- a/rust/crates/bloom_arms/src/parts/mod.rs
+++ b/rust/crates/bloom_arms/src/parts/mod.rs
@@ -1976,4 +1976,12 @@ table! {
     "ball of a shoulder" Stock great::shoulder_ball, [Whip], [Works 1.0], 0, ();
     "fourteen bones" Barrel great::backbone, [Whip], [Works 1.0], 0, (reach 1.158);
     "fourteen great bones" Barrel great::great_backbone, [Whip], [Works 1.0], 0, (damage 1.375, pace 1.263, reach 1.158, weight 2.4);
+    "forearm" Frame great::forearm, [Pistol], [Works 1.0], 0, (weight 1.4);
+    "forearm that breaks at the elbow" Frame great::forearm, [Revolver], [Works 1.0], 0, (weight 1.3), works TopBreak;
+    "forearm of somebody built to lift" Frame great::forearm, [Shotgun], [Works 1.0], 0, (weight 1.5);
+    "whole arm, palm up" Frame great::whole_arm, [Long], [Works 1.0], 0, (weight 1.1);
+    "eye under a hood" Sight great::nothing_more, [Pistol Revolver Shotgun], [Works 1.0], 0, ();
+    "eye in a tube of brass" Sight great::nothing_more, [Long], [Works 1.0], 0, ();
+    "cup of china" Muzzle great::nothing_more, [Pistol], [Works 1.0], 0, (noise 0.5);
+    "cartridges in her hand" Mag great::nothing_more, [Pistol], [Works 1.0], 0, ();
 }
diff --git a/rust/crates/bloom_arms/src/piece.rs b/rust/crates/bloom_arms/src/piece.rs
index 19f7867..01b2c9e 100644
--- a/rust/crates/bloom_arms/src/piece.rs
+++ b/rust/crates/bloom_arms/src/piece.rs
@@ -112,7 +112,10 @@ impl Piece {
     }
     /// What the great works make of somebody: a weapon of that kind, this good (0 to 4). `print` says which limb it was, `no` is its number, and `heavy` if they were built to lift.
     pub fn great(class: Class, heavy: bool, grade: u8, print: u32, no: u32) -> Piece {
-        let mut d = Dice::new(print as u64 ^ (no as u64) << 32 ^ 0x6EA7);
+        Piece::great_of(class, heavy, false, grade, print, no)
+    }
+    /// The same; `china`: out of somebody of that, whose first shot goes just where it is meant, and says little.
+    pub fn great_of(class: Class, heavy: bool, china: bool, grade: u8, print: u32, no: u32) -> Piece {
         let grade = grade.min(4);
         let mut part = none();
         if class == Class::Whip {
@@ -120,8 +123,15 @@ impl Piece {
                 if let Some(n) = part_no(id) { part[PARTS[n as usize - 1].slot as usize] = n; }
             }
         } else {
-            // (a barrel is a barrel: what there is round it is what the service puts there, and that in their own colours)
-            part = Piece::forge(Maker::Union, class, grade, &mut d).part;
+            // (what one sees of it is her arm, and that is drawn by whoever has seen it: `of::drawn`)
+            let v: &[&str] = match class {
+                Class::Long => &["whole arm, palm up", "eye in a tube of brass"],
+                Class::Revolver => &["forearm that breaks at the elbow", "eye under a hood"],
+                Class::Shotgun => &["forearm of somebody built to lift", "eye under a hood"],
+                _ if china => &["forearm", "eye under a hood", "cup of china", "cartridges in her hand"],
+                _ => &["forearm", "eye under a hood", "cartridges in her hand"],
+            };
+            for id in v { if let Some(n) = part_no(id) { part[PARTS[n as usize - 1].slot as usize] = n; } }
         }
         Piece { maker: Maker::Works, class, grade, seed: print, part, finish: finish::no("in their own colours").unwrap_or(0), load: Load::Plain, quirk: [0; 2], story: 0, worn: 0, tally: 0, wrought: no }
     }
@@ -149,6 +159,10 @@ impl Piece {
     /// How much nearer things look through whatever is on top of it: 1 for sights one looks along and not through.
     pub fn glass(&self) -> f32 {
         const GLASS: [(&str, f32); 15] = [("gilt opera glass", 2.2), ("captain's spyglass", 3.0), ("telescope", 4.0), ("short glass", 2.2), ("long glass", 5.0), ("black glass", 5.0), ("night box", 3.5), ("slim glass", 4.0), ("opera glass", 2.2), ("spyglass", 3.0), ("sextant", 1.8), ("bottle glass", 2.4), ("copper spyglass", 3.0), ("little telescope", 3.0), ("eye on a stem", 2.6)];
+        // (some see further than others)
+        if self.maker == Maker::Works && self.class == Class::Long {
+            return crate::of::known(self.wrought).filter(|o| o.glass > 0).map_or(3.4, |o| o.glass as f32 / 10.0);
+        }
         part(self.part[Slot::Sight as usize]).and_then(|p| GLASS.iter().find(|g| g.0 == p.id)).map_or(1.0, |g| g.1)
     }
     /// The colours one takes away from it: most of it, what the hands are on, and whatever catches the eye.
@@ -160,7 +174,7 @@ impl Piece {
         [mid(&look.metal), mid(&hold), if self.load != Load::Plain { self.load.hues()[0] } else { mid(&look.trim) }]
     }
     pub fn has(&self, t: Trick) -> bool {
-        self.maker.trick() == t || self.quirk.iter().any(|q| crate::quirk::at(*q).is_some_and(|q| q.does == Some(t))) || self.story().is_some_and(|s| s.does == Some(t))
+        t == Trick::True && self.maker == Maker::Works && part(self.part[Slot::Muzzle as usize]).is_some_and(|p| p.id == "cup of china") || self.maker.trick() == t || self.quirk.iter().any(|q| crate::quirk::at(*q).is_some_and(|q| q.does == Some(t))) || self.story().is_some_and(|s| s.does == Some(t))
     }
     /// Everything that shows. Two that look alike have the same one.
     pub fn look_key(&self) -> u64 {
@@ -295,6 +309,9 @@ impl Piece {
         crate::mark::chip(b, (self.worn.min(100) / 25) as f32 * 0.25, through, &mut self.dice("worn"));
     }
     pub fn model(&self) -> Model {
+        if let Some(m) = crate::of::drawn(self) {
+            return m;
+        }
         let mut b = self.build();
         self.dress(&mut b);
         let mut m = Model::of(b);
diff --git a/rust/crates/bloom_core/ledger/gun_parts.txt b/rust/crates/bloom_core/ledger/gun_parts.txt
index d2ef093..b00eec0 100644
--- a/rust/crates/bloom_core/ledger/gun_parts.txt
+++ b/rust/crates/bloom_core/ledger/gun_parts.txt
@@ -1721,3 +1721,11 @@ handle bound for one
 ball of a shoulder
 fourteen bones
 fourteen great bones
+forearm
+forearm that breaks at the elbow
+forearm of somebody built to lift
+whole arm, palm up
+eye under a hood
+eye in a tube of brass
+cup of china
+cartridges in her hand
diff --git a/rust/crates/bloom_core/src/anim/gait.rs b/rust/crates/bloom_core/src/anim/gait.rs
index 9e13c6d..588923c 100644
--- a/rust/crates/bloom_core/src/anim/gait.rs
+++ b/rust/crates/bloom_core/src/anim/gait.rs
@@ -1057,6 +1057,8 @@ impl Animator {
     /// On hands and feet, as it was built to: corner and corner when it hurries, one after another when it does not. It sits
     /// as a dog does.
     fn trot(&mut self, q: &mut Pose, dt: f32, d: &Drive, v: f32) {
+        /// how far up from the flat a hand is held that is bent back at the wrist, so that the whole of it lies there: its fingers hang a little of themselves
+        const LAID: f32 = 0.24;
         let Some(mut w) = self.works.take() else { return };
         let s = self.shape.clone();
         let k = s.s;
@@ -1155,8 +1157,10 @@ impl Animator {
                 w.gait.held[i] = 1.0;
                 // (one of them can be spared for a moment, by whoever stands still)
                 let up = w.gait.prop[i].to(if lifted == Some(i) { self.act_w } else { 0.0 }, 0.09, dt).clamp(0.0, 1.0);
+                // (a paw is put down. A hand is laid there, flat, with the wrist bent right back, and the arm stands on it)
+                let laid = d.make.and_then(|m| m.parts[2 + i]).is_some_and(|l| l.class != crate::droid::Class::Misc) as u8 as f32 * (1.0 - up);
                 let goal = to + Vec3::new(0.0, 0.9 * k + (3.0 * k + 0.7 * self.hand_len(i == 1)) * up, -4.5 * k * up);
-                self.plant(q, &mut fr, side, goal, Vec3::new(0.0, -0.8 * up, -1.0).normalize(), 1.0, 0.10 + 0.3 * up, A::Floor);
+                self.plant(q, &mut fr, side, goal, Vec3::new(0.0, LAID * laid - 0.8 * up, -1.0).normalize(), 1.0, 0.10 + 0.3 * up - 0.14 * laid, A::Floor);
             } else {
                 let [th, sh, ft, toe] = B::leg(side);
                 let g = s.leg_at(side);
diff --git a/rust/crates/bloom_core/src/anim/wield.rs b/rust/crates/bloom_core/src/anim/wield.rs
index 8a63551..63597ca 100644
--- a/rust/crates/bloom_core/src/anim/wield.rs
+++ b/rust/crates/bloom_core/src/anim/wield.rs
@@ -10,6 +10,7 @@
 
 use super::ik::limb;
 use super::*;
+use crate::droid::wrought::weapon::{closes_round, Hers};
 use bloom_arms::kit::{Bone, Palm};
 use bloom_arms::mech::{Cargo, Kept, Moment, Reach, Shares, Swing, Where};
 use bloom_arms::{Action, Class, Frame, Hold, Piece};
@@ -86,10 +87,12 @@ pub struct Grasp {
     pub left: bool,
     /// how this one carries things: any number
     pub manner: u8,
+    /// what is to be seen of whoever has been made into it
+    pub hers: Hers,
 }
 impl Grasp {
     pub fn of(piece: Piece) -> Grasp {
-        Grasp { piece, what: Do::Carry, t: 0.0, of: 0.0, at: None, load: piece.facts().load as u16, need: 0, charge: 0.0, heat: 0.0, sure: 0.8, shots: 0, blood: 0.0, left: false, manner: 0 }
+        Grasp { piece, what: Do::Carry, t: 0.0, of: 0.0, at: None, load: piece.facts().load as u16, need: 0, charge: 0.0, heat: 0.0, sure: 0.8, shots: 0, blood: 0.0, left: false, manner: 0, hers: Hers::default() }
     }
 }
 
@@ -125,6 +128,7 @@ pub struct Shown {
     pub shots: u32,
     /// where a lash is while it is out: one point more than it has lengths, in the body's space
     pub lash: Option<Vec<Vec3>>,
+    pub hers: Hers,
 }
 
 /// All that has to be remembered from one picture to the next.
@@ -890,7 +894,9 @@ impl Animator {
             }
         };
         let stood = c.action() == Action::Hand;
-        let fist = |p: Vec3, q: Quat| (p, q * rx(if stood { 90.0 } else { 90.0 - f.at.rake }));
+        // (what is itself as thick as a hand is taken from outside: `Points::palm`)
+        let palm = f.at.palm * TEXEL;
+        let fist = |p: Vec3, q: Quat| (p + q * v3(if main == 1 { palm.x } else { -palm.x }, palm.y, palm.z), q * rx(if stood { 90.0 } else { 90.0 - f.at.rake }));
         let hands = [m.left, m.right];
         // (`left` and `right` in `mech` are the hand that is free and the hand that has the grip)
         let (mr, or) = if main == 1 { (hands[1], hands[0]) } else { (hands[0], hands[1]) };
@@ -903,6 +909,7 @@ impl Animator {
             let k = on(&mut st, main, if reachable { w } else { 0.0 }, dt);
             let (short, slip) = self.take(pose, fr, side(main), a, r, k, self.elbow(c, g.what, true, side(main), fr), d.view.is_some());
             st.slip[main] = slip;
+            closes_round(&f.at, pose, side(main), k).into_iter().for_each(|b| fr.one(&self.rest, pose, b.i()));
             if hold && k > 0.6 {
                 p += short;
             }
@@ -952,6 +959,10 @@ impl Animator {
             m.shares.set(Bone::Charm, (a / j.turn).clamp(-1.0, 1.0), 0.0);
             m.shares.set(Bone::Cover, (a / j.turn).clamp(-1.0, 1.0), 0.0);
         }
+        // the lid of whoever has been made into it
+        if let Some((b, k)) = g.hers.lid_of(g) {
+            m.shares.both(b, k);
+        }
         // and a lash, while it is out
         let lash = match g.what {
             Do::Swing(n) if c == Class::Whip => {
@@ -964,7 +975,7 @@ impl Animator {
             }
             _ => None,
         };
-        st.shown = Some(Shown { lash, piece: g.piece, at, shares: m.shares, mag: m.mag, mag_at: shown_mag.filter(|_| m.mag == Kept::Hand), cargo, charge: g.charge, heat: g.heat, blood: g.blood, load: g.load, what: g.what, shots: g.shots });
+        st.shown = Some(Shown { hers: g.hers, lash, piece: g.piece, at, shares: m.shares, mag: m.mag, mag_at: shown_mag.filter(|_| m.mag == Kept::Hand), cargo, charge: g.charge, heat: g.heat, blood: g.blood, load: g.load, what: g.what, shots: g.shots });
         self.arms = st;
     }
 
@@ -1018,7 +1029,8 @@ impl Animator {
                 return None;
             }
             let turn = q * rx(-f.at.rake);
-            let at = p + turn * v3(side * 0.95, -0.5, -0.55) * self.shape.s;
+            // (and where there is another hand between the two, on the far side of that)
+            let at = p + turn * v3(side * (0.95 * self.shape.s).max(f.at.palm.x * TEXEL), -0.5 * self.shape.s, -0.55 * self.shape.s);
             return Some((at, self.facing(turn * v3(-side * 0.30, -0.16, -0.94), turn * v3(-side, -0.10, -0.12), side)));
         };
         let at = if pumped != 0.0 { to(Bone::Pump, at) } else { at };
@@ -1213,6 +1225,10 @@ impl Animator {
             for b in [ua, fa, ha, fi, tb] {
                 self.frames.0[b.i()].translation += slip;
             }
+            // (round another hand a thumb is a thumb)
+            if self.arms.shown.as_ref().is_some_and(|s| s.piece.wrought != 0 && s.piece.frame().at.palm.x > 0.0) {
+                continue;
+            }
             let mid = self.rest.at(ha) + v3(0.0, -self.hand_len(i == 1) * 0.25, 0.0);
             let small = Affine3A::from_translation(mid) * Affine3A::from_scale(Vec3::splat((1.0 - w).max(1e-3))) * Affine3A::from_translation(-mid);
             // (everything the thumb moves is drawn in toward the middle of the hand)
diff --git a/rust/crates/bloom_core/src/droid/form.rs b/rust/crates/bloom_core/src/droid/form.rs
index 39d0c56..6569a0a 100644
--- a/rust/crates/bloom_core/src/droid/form.rs
+++ b/rust/crates/bloom_core/src/droid/form.rs
@@ -37,16 +37,19 @@ pub struct Figure {
     /// all of it is one block, or a plate (`pressed.rs`)
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub pressed: Option<Box<super::pressed::Pressed>>,
+    /// somebody has been made into this body (`wrought::borne`): there is no collar on it, no bell and no lead
+    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
+    pub free: bool,
 }
 
 impl Figure {
     pub fn of(d: &Droid, cast: Cast, charge: f32) -> Figure {
-        Figure { head: Some(d.head), torso: d.torso, limbs: d.limbs, cast, on: d.on, charge, dread: d.dread, pressed: d.pressed.clone() }
+        Figure { head: Some(d.head), torso: d.torso, limbs: d.limbs, cast, on: d.on, charge, dread: d.dread, pressed: d.pressed.clone(), free: d.into.is_some() }
     }
     /// Something with nobody in it. (A head may have, and then one sees that: the lamps behind its eyes are lit.)
     pub fn lump(l: &Lump) -> Figure {
         let awake = l.limb.soul != 0;
-        let mut f = Figure { head: None, torso: None, limbs: [None; 4], cast: Cast::plain(), on: awake, charge: awake as u8 as f32, dread: 0.0, pressed: None };
+        let mut f = Figure { head: None, torso: None, limbs: [None; 4], cast: Cast::plain(), on: awake, charge: awake as u8 as f32, dread: 0.0, pressed: None, free: false };
         match l.limb.seat {
             Seat::Head => f.head = Some(l.limb),
             Seat::Torso => (f.torso, f.limbs) = (Some(l.limb), l.on),
@@ -59,12 +62,14 @@ impl Figure {
     }
     /// Changes when it has to be built again.
     pub fn key(&self) -> u64 {
-        let k = Seat::ALL.into_iter().fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1, |k, s| crate::rng::splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
+        let k = Seat::ALL.into_iter().fold(self.on as u64 | ((self.charge < 0.16) as u64) << 1 | (self.free as u64) << 2, |k, s| crate::rng::splitmix(k.rotate_left(11) ^ self.limb(s).map_or(s as u64, |l| l.key())));
         self.pressed.as_ref().map_or(k, |q| crate::rng::splitmix(k ^ q.key()))
     }
     /// The measurements of the whole.
     pub fn shape(&self) -> Shape {
-        let own = |s: Seat| self.limb(s).map(|l| l.shape());
+        // (such a body is made in two sizes, and whoever was built for the docks gets the larger)
+        let large = self.free && self.head.is_some_and(|h| h.class == Class::Labor);
+        let own = |s: Seat| self.limb(s).map(|l| if large && !s.arm() && s != Seat::Head && l.class == Class::Misc { l.shape_at(LARGE) } else { l.shape() });
         let head = own(Seat::Head);
         if let (Some(h), Some(q)) = (&head, &self.pressed) {
             return super::pressed::outline(h.clone(), self.head.as_ref().map_or(Class::Basic, |l| l.class), q);
@@ -88,11 +93,18 @@ impl Figure {
 }
 
 impl Limb {
+    /// The same, so many times as large.
+    fn shape_at(&self, k: f32) -> Shape {
+        let b = &self.model().build;
+        b.shape(self.cast(2) * 2.6 + b.tall * (k - 1.0), self.cast(3) * 2.6)
+    }
     /// The measurements of the body it was made for, as this casting of it came out.
     pub fn shape(&self) -> Shape {
         self.model().build.shape(self.cast(2) * 2.6, self.cast(3) * 2.6)
     }
 }
+/// How much larger than the other is the larger of the two sizes in which a body is made that somebody is to go about on.
+const LARGE: f32 = 1.42;
 /// Metres, from the soles to the crown.
 pub fn tall(d: &Droid) -> f32 {
     Figure::of(d, Cast::plain(), 1.0).shape().h / PX
@@ -173,7 +185,7 @@ pub(super) fn make(f: &Figure, look: Option<&PersonLook>, seed: u64) -> Made {
             continue;
         }
         let k = match seat { Seat::Head => s.head_h / 12.6, Seat::Torso => s.s, _ if seat.arm() => s.arm_at(seat.side()).s, _ => s.leg_at(seat.side()).s };
-        let mut kit = Kit { b: &mut b, f: &mut face, s: &s, rest: &rest, l: *l, m: l.model(), seat, k, clad: if l.class.wears() { clad } else { Clad::default() }, bare, cast: f.cast, r: l.dice(0xA55E) };
+        let mut kit = Kit { b: &mut b, f: &mut face, s: &s, rest: &rest, l: *l, m: l.model(), seat, k, clad: if l.class.wears() { clad } else { Clad::default() }, bare, free: f.free, cast: f.cast, r: l.dice(0xA55E) };
         let from = kit.b.v.len();
         draw(&mut kit);
         kit.polish(from);
diff --git a/rust/crates/bloom_core/src/droid/kit.rs b/rust/crates/bloom_core/src/droid/kit.rs
index 4839c97..d4cfcf0 100644
--- a/rust/crates/bloom_core/src/droid/kit.rs
+++ b/rust/crates/bloom_core/src/droid/kit.rs
@@ -96,6 +96,8 @@ pub struct Kit<'a> {
     pub clad: Clad,
     /// of a torso: which of its sockets have nothing in them, neck, arms, legs
     pub bare: [bool; 5],
+    /// somebody has been made into this, and it is their own neck: nothing goes round it, and there is nothing to lead them by
+    pub free: bool,
     /// what the android as a whole came out like
     pub cast: super::code::Cast,
     pub r: Rng,
diff --git a/rust/crates/bloom_core/src/droid/mod.rs b/rust/crates/bloom_core/src/droid/mod.rs
index 5190c1b..6a0096b 100644
--- a/rust/crates/bloom_core/src/droid/mod.rs
+++ b/rust/crates/bloom_core/src/droid/mod.rs
@@ -799,15 +799,17 @@ impl Droid {
         let best = |f: &dyn Fn(&Limb) -> f32| arms.iter().map(|l| f(l)).fold(0.0f32, f32::max);
         let sum = |f: &dyn Fn(&Limb) -> f32| arms.iter().map(|l| f(l)).sum::<f32>();
         let lift = sum(&|l| 0.5 * l.model().can.lift * (0.35 + 0.65 * l.sound())).min(self.torso.map_or(0.0, |t| t.model().can.lift * 1.6));
+        // (whoever has been made into another body does with the whole of it what it was built for: a pack animal has no arm that would count, and a hound has more than two)
+        let built = self.into.and(self.torso).map_or((0.0, 0.0), |t| (t.model().can.lift * t.sound(), t.model().can.hit * (0.4 + 0.6 * t.sound())));
         let guard = self.torso.map_or(0.0, |t| t.model().can.guard * t.sound());
         let h = &self.head;
         let sense = (0.35 + 0.65 * h.sound()) * self.pressed.as_ref().map_or(1.0, |q| q.lets_in());
         Able {
             speed,
-            lift,
+            lift: lift.max(built.0),
             deft: best(&|l| l.model().can.deft * (0.3 + 0.7 * l.sound())) * if arms.len() < 2 { 0.62 } else { 1.0 },
             hands: arms.len() as u8,
-            hit: best(&|l| l.model().can.hit * (0.4 + 0.6 * l.sound())),
+            hit: best(&|l| l.model().can.hit * (0.4 + 0.6 * l.sound())).max(built.1),
             guard,
             sight: sense * h.model().can.sight,
             hearing: sense * h.model().can.hearing,
diff --git a/rust/crates/bloom_core/src/droid/of.rs b/rust/crates/bloom_core/src/droid/of.rs
index 23fe68c..c1bd7d4 100644
--- a/rust/crates/bloom_core/src/droid/of.rs
+++ b/rust/crates/bloom_core/src/droid/of.rs
@@ -14,7 +14,7 @@ fn packed(c: Rgb) -> u32 {
 /// Out of one limb, with that hair and those eyes.
 pub fn of(l: &Limb, hair: u32, iris: u32, grade: u8, steel: bool) -> Of {
     let t = shell::tints(l, &l.model().paint);
-    Of { class: l.class as u8, model: l.model, holes: l.holes, grade, shell: packed(t.shell), second: packed(t.second), trim: packed(t.trim), gaps: packed(t.rubber), glow: packed(t.glow), hair, iris, steel }
+    Of { class: l.class as u8, model: l.model, holes: l.holes, grade, shell: packed(t.shell), second: packed(t.second), trim: packed(t.trim), gaps: packed(t.rubber), glow: packed(t.glow), hair, iris, steel, glass: 0 }
 }
 /// Out of what there is to be drawn of a thing.
 pub fn of_drawn(d: &Drawn, grade: u8) -> Option<Of> {
diff --git a/rust/crates/bloom_core/src/droid/paws.rs b/rust/crates/bloom_core/src/droid/paws.rs
index 578cbf3..01afbb7 100644
--- a/rust/crates/bloom_core/src/droid/paws.rs
+++ b/rust/crates/bloom_core/src/droid/paws.rs
@@ -388,9 +388,11 @@ fn mutt_body(k: &mut Kit) {
         if k.bare[3 + i] { k.socket(Vec3::new(side * 3.5 * u, l.hip, 0.2 * u), Vec3::X * side, 1.2 * u, pe); }
     }
     // ---- what is left of a tail
-    let p = [v(0.0, 17.2, 2.4), v(0.0, 15.4, 3.2), v(0.0, 14.4, 4.7), v(0.0, 14.2, 6.2)];
-    k.hose(&p, 0.40 * u, Dab::Rubber, &|_| pe);
-    k.hub(p[3], Vec3::Z, 0.56 * u, 0.7 * u, 8, Dab::Joint, Dab::Joint, pe);
+    if !k.free {
+        let p = [v(0.0, 17.2, 2.4), v(0.0, 15.4, 3.2), v(0.0, 14.4, 4.7), v(0.0, 14.2, 6.2)];
+        k.hose(&p, 0.40 * u, Dab::Rubber, &|_| pe);
+        k.hub(p[3], Vec3::Z, 0.56 * u, 0.7 * u, 8, Dab::Joint, Dab::Joint, pe);
+    }
     // ---- the neck: a spring round a hose; and the collar, with as much of its chain as was not cut
     let (low, high) = (37.4 * u + y0, k.s.chin);
     let w = nape(B::Chest, low - 1.2 * u, low + 2.4 * u);
@@ -400,6 +402,10 @@ fn mutt_body(k: &mut Kit) {
     let s: Vec<Vec3> = (0..=m).map(|i| { let t = i as f32 / m as f32; let g = t * 3.2 * TAU; v(0.0, 37.6, 0.3).lerp(top, t) + q * Vec3::new(g.sin() * 2.2 * u, 0.0, g.cos() * 2.2 * u) }).collect();
     wire(k, &s, 0.26 * u, false, Dab::Bone, &|t| w(low + (top.y - low) * t));
     let c = v(0.0, 39.3, 0.3);
+    if k.free {
+        scruff(k, 1.5 * u);
+        return;
+    }
     hoop(k, c, Vec3::new(0.0, 1.0, -0.10), 3.0 * u, 0.42 * u, 1.3 * u, 14, Dab::Trim, W::one(B::Neck));
     for i in 0..7 { let g = (i as f32 + 0.5) / 7.0 * TAU; k.bolt(c + Vec3::new(g.sin() * 3.0, 0.0, -g.cos() * 3.0) * u, Vec3::new(g.sin(), 0.0, -g.cos()), 0.42 * u, Dab::Joint, W::one(B::Neck)); }
     k.block(c + Vec3::new(0.0, -0.1, -3.2) * u, Vec3::new(1.3, 1.5, 0.4) * u, no, 0.1 * u, Dab::Joint, W::one(B::Neck));
@@ -674,6 +680,7 @@ fn burro_body(k: &mut Kit) {
         if k.bare[1 + i] { k.socket(Vec3::new(side * 3.9 * u, a.joint, 0.0), Vec3::X * side, 1.0 * u, on); }
         if k.bare[3 + i] { k.socket(Vec3::new(side * 3.7 * u, l.hip, 0.0), Vec3::X * side, 1.0 * u, on); }
     }
+    if k.free { return pack(k, on) }
     // a blanket under the load, that somebody wove
     let turn = [(-78.0f32, 4.55f32, -0.4f32, 3.6f32), (-38.0, 3.6, 3.1, 3.4), (0.0, 0.0, 4.35, 4.6), (38.0, -3.6, 3.1, 3.4), (78.0, -4.55, -0.4, 3.6)];
     for (i, (g, x, z, wide)) in turn.into_iter().enumerate() {
@@ -695,16 +702,7 @@ fn burro_body(k: &mut Kit) {
     for side in [-1.0f32, 1.0] {
         // (toward the end there is one basket, and what is left of that)
         if !there(k, 10 + side as i64, 0.35) || !whole && side > 0.0 { continue }
-        // (stood on its own feet, as it was packed, and leaning a little outward)
-        set(k, v(side * 6.9, 27.7, -0.6), rx(90.0) * rz(-side * 3.0), |k| {
-            wall(k, BASKET, &cuts(u, [[0.0, 3.6, 1.7, 4.4, 4.4, 0.4], [0.9, 3.2, 1.95, 4.8, 4.8, 0.5], [8.6, -4.0, 1.65, 4.2, 4.2, 0.5], [9.9, -4.4, 1.4, 3.8, 3.8, 0.4]]), [Some(Dab::Own), Some(Dab::Trim)], on);
-            k.block(d(0.0, 3.75, 0.0), d(4.3, 0.5, 10.0), no, 0.18 * u, Dab::Trim, on);
-            for z in [-2.4f32, 2.4] {
-                k.plate(d(side * 2.0, 1.0, z), d(0.16, 6.4, 0.8), rz(side * 2.4), Dab::Trim, on);
-                k.plate(d(0.0, 4.06, z), d(4.0, 0.16, 0.8), no, Dab::Trim, on);
-                k.block(d(side * 2.14, 1.6, z), d(0.24, 0.9, 1.1), rz(side * 2.4), 0.06 * u, Dab::Glass, on);
-            }
-        });
+        basket(k, side, on);
     }
     // ---- the canvas, rolled, across the two crosses, and strapped to them
     if whole { set(k, v(0.0, 27.7, 7.3), rz(90.0), |k| {
@@ -730,12 +728,52 @@ fn burro_body(k: &mut Kit) {
     let p = [v(0.0, 18.4, 2.6), v(0.2, 16.2, 3.6), v(0.4, 14.6, 2.0), v(0.3, 14.2, -1.6), v(0.6, 14.0, -4.4)];
     k.hose(&p, 0.34 * u, Dab::Own, &|_| on);
     k.lathe(p[4] + d(0.0, 0.0, 0.2), rx(90.0), &[(0.6 * u, 0.45 * u), (0.3 * u, 0.7 * u), (-1.6 * u, 0.9 * u), (-2.0 * u, 0.5 * u)], 7, Dab::Own, on);
-    // ---- the neck: canvas in folds, a collar stuffed with straw, a bell; and a mane that is a brush
+    burro_neck(k, on);
+}
+/// Stood on its own feet, as it was packed, and leaning a little outward.
+fn basket(k: &mut Kit, side: f32, on: W) {
+    let u = k.k;
+    let (y0, no) = (k.s.shoulder - 36.6 * u, Quat::IDENTITY);
+    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
+    set(k, Vec3::new(side * 6.9 * u, y0 + 27.7 * u, -0.6 * u), rx(90.0) * rz(-side * 3.0), |k| {
+        wall(k, BASKET, &cuts(u, [[0.0, 3.6, 1.7, 4.4, 4.4, 0.4], [0.9, 3.2, 1.95, 4.8, 4.8, 0.5], [8.6, -4.0, 1.65, 4.2, 4.2, 0.5], [9.9, -4.4, 1.4, 3.8, 3.8, 0.4]]), [Some(Dab::Own), Some(Dab::Trim)], on);
+        k.block(d(0.0, 3.75, 0.0), d(4.3, 0.5, 10.0), no, 0.18 * u, Dab::Trim, on);
+        for z in [-2.4f32, 2.4] {
+            k.plate(d(side * 2.0, 1.0, z), d(0.16, 6.4, 0.8), rz(side * 2.4), Dab::Trim, on);
+            k.plate(d(0.0, 4.06, z), d(4.0, 0.16, 0.8), no, Dab::Trim, on);
+            k.block(d(side * 2.14, 1.6, z), d(0.24, 0.9, 1.1), rz(side * 2.4), 0.06 * u, Dab::Glass, on);
+        }
+    });
+}
+/// Of somebody who has been made into it: two girths, two irons across the back, and on them the two baskets. What the irons lie on is hung there by whoever draws the rest of them (`wrought::borne`).
+fn pack(k: &mut Kit, on: W) {
+    let u = k.k;
+    let y0 = k.s.shoulder - 36.6 * u;
+    for (y, hw, hf, hb) in [(30.6f32, 4.51f32, 4.87f32, 3.75f32), (24.6, 4.48, 4.60, 3.80)] {
+        k.band(&crate::body::shape::Sec { y: y0 + y * u, cx: 0.0, cz: 0.0, hw: hw * u, hf: hf * u, hb: hb * u, ch: 1.55 * u, bu: 0.0 }, 0.16 * u, 1.0 * u, Dab::JointDark, on);
+        let p = [(-6.2f32, 2.6f32), (-4.7, 4.6), (-2.4, 6.0), (2.4, 6.0), (4.7, 4.6), (6.2, 2.6)].map(|(x, z)| Vec3::new(x * u, y0 + (y + 0.3) * u, z * u));
+        for q in p.windows(2) { k.rod(q[0], q[1], 0.42 * u, Dab::JointDark, on); }
+        for x in [-2.4f32, 2.4] { k.bolt(Vec3::new(x * u, y0 + (y + 0.3) * u, 6.4 * u), Vec3::Z, 0.40 * u, Dab::Joint, on); }
+    }
+    for side in [-1.0f32, 1.0] { basket(k, side, on) }
+    burro_neck(k, on);
+}
+/// The neck: canvas in folds, a collar stuffed with straw, a bell; and a mane that is a brush.
+fn burro_neck(k: &mut Kit, on: W) {
+    let u = k.k;
+    let y0 = k.s.shoulder - 36.6 * u;
+    let v = |x: f32, y: f32, z: f32| Vec3::new(x * u, y0 + y * u, z * u);
+    let d = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * u;
+    let no = Quat::IDENTITY;
     let (low, high) = (36.0 * u + y0, k.s.chin);
     let w = nape(B::Chest, low - 0.6 * u, low + 3.4 * u);
     let top = Vec3::new(0.0, high + 0.3 * u, 0.5 * u);
     let base = v(0.0, 35.6, 0.4);
     k.bellows(top, base, 2.0 * u, 0.26 * u, 7, &|t| w(top.y + (base.y - top.y) * t));
+    if k.free {
+        scruff(k, 1.4 * u);
+        return;
+    }
     let n = 7;
     for i in 0..n {
         let t = (i as f32 + 0.5) / n as f32;
diff --git a/rust/crates/bloom_core/src/droid/pieces.rs b/rust/crates/bloom_core/src/droid/pieces.rs
index 65bb7e9..3b0cf54 100644
--- a/rust/crates/bloom_core/src/droid/pieces.rs
+++ b/rust/crates/bloom_core/src/droid/pieces.rs
@@ -90,13 +90,13 @@ impl HeadKit {
 
 /// The face of it by itself, with such a look: as somebody has kept it in mind.
 pub fn face_of(head: &Limb, cast: Cast, st: &FaceState) -> Canvas {
-    let f = Figure { head: Some(*head), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None };
+    let f = Figure { head: Some(*head), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None, free: false };
     face::paint(&form::face_of(&f, head.seed as u64), st)
 }
 
 /// The head as `form` draws it, taken to pieces. (Some sixty milliseconds: for a thread that has the time.)
 pub fn kit_of(head: &Limb, cast: Cast) -> HeadKit {
-    let f = Figure { head: Some(*head), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None };
+    let f = Figure { head: Some(*head), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None, free: false };
     let m = form::make(&f, None, head.seed as u64);
     let look = form::face_of(&f, head.seed as u64);
     let s = &m.shape;
@@ -543,7 +543,7 @@ fn on_the_plate(plate: &Builder, uv: Vec2) -> Option<Vec3> {
 fn inside(b: &mut Builder, of: &mut Vec<u8>, head: &Limb, cast: Cast, s: &Shape, rest: &Rest, eyes: &[Eye; 2], hollow: &Hollow, room: &Room) {
     let h = W::one(B::Head);
     let (mut own, mut none) = (Builder::default(), Builder::default());
-    let mut k = Kit { b: &mut own, f: &mut none, s, rest, l: *head, m: head.model(), seat: Seat::Head, k: s.head_h / 12.6, clad: Clad::default(), bare: [false; 5], cast, r: head.dice(0x1407) };
+    let mut k = Kit { b: &mut own, f: &mut none, s, rest, l: *head, m: head.model(), seat: Seat::Head, k: s.head_h / 12.6, clad: Clad::default(), bare: [false; 5], free: false, cast, r: head.dice(0x1407) };
     let hk = k.hk();
     // (drawn in thirteenths of a head like anybody's, and drawn in afterwards where this one is narrower)
     let p = |x: f32, y: f32, z: f32| room.to(Vec3::new(x, y, z));
@@ -626,7 +626,7 @@ fn inside(b: &mut Builder, of: &mut Vec<u8>, head: &Limb, cast: Cast, s: &Shape,
     for (i, e) in eyes.iter().enumerate() {
         let c = room.to(hollow.into(e.at));
         let r = e.r * hk;
-        let mut k = Kit { b: &mut own, f: &mut none, s, rest, l: *head, m: head.model(), seat: Seat::Head, k: s.head_h / 12.6, clad: Clad::default(), bare: [false; 5], cast, r: head.dice(0x1408) };
+        let mut k = Kit { b: &mut own, f: &mut none, s, rest, l: *head, m: head.model(), seat: Seat::Head, k: s.head_h / 12.6, clad: Clad::default(), bare: [false; 5], free: false, cast, r: head.dice(0x1408) };
         let from = k.b.v.len();
         let tint = |k: &mut Kit, from: usize, c: Rgb| k.b.v[from..].iter_mut().for_each(|v| v.c = c.a(255));
         if matches!(head.class, Class::Nandroid | Class::Fembot) {
@@ -908,7 +908,7 @@ mod tests {
     fn put_together_it_is_the_head_itself() {
         for (l, cast) in heads().into_iter().step_by(3) {
             let k = kit_of(&l, cast);
-            let f = Figure { head: Some(l), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None };
+            let f = Figure { head: Some(l), torso: None, limbs: [None; 4], cast, on: true, charge: 1.0, dread: 0.0, pressed: None, free: false };
             let m = form::make(&f, None, l.seed as u64);
             let key = |p: &[f32; 3], uv: &[f32; 2]| ([p[0], p[1], p[2]].map(|v| (v * 4000.0).round() as i32), uv.map(|v| (v * 6000.0).round() as i32));
             for (own, there) in [(m.body.finish(form::FACET, 1.0 / PX, Vec2::splat(ATLAS as f32)), &k.body), (m.face.finish(form::FACET, 1.0 / PX, Vec2::splat(FACE as f32)), &k.face)] {
diff --git a/rust/crates/bloom_core/src/droid/wrought.rs b/rust/crates/bloom_core/src/droid/wrought.rs
index 4323bdb..ec9bf2b 100644
--- a/rust/crates/bloom_core/src/droid/wrought.rs
+++ b/rust/crates/bloom_core/src/droid/wrought.rs
@@ -24,7 +24,9 @@ use bloom_arms::model::Model;
 use bloom_arms::paint::{blend, tidy, tone, Mat, Tile, HOLE};
 use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};
 
+pub mod borne;
 pub mod roadster;
+pub mod weapon;
 
 /// All of it is there.
 pub const WHOLE: u8 = u8::MAX;
@@ -662,6 +664,8 @@ pub fn before_the_eye(d: &Drawn) -> Vec3 {
 }
 
 /// Put together, as far as it has got.
+/// The bodies that a post with hours can have.
+pub const POSTS: [&str; 16] = ["gutterbrush", "skimmer", "pathfinder", "topiary", "pane", "tetanus", "drain", "pathlight", "samovar", "parcel", "plug", "dewey", "binny", "sandwich", "nickel", "wick"];
 pub fn shaped(d: &Drawn) -> Shaped {
     let mut w = Work::new(d);
     match d.kind {
@@ -673,11 +677,18 @@ pub fn shaped(d: &Drawn) -> Shaped {
         "lodestar" => lodestar(&mut w),
         "valuer" => valuer(&mut w),
         "backbone" => backbone(&mut w),
-        "sidearm" => sidearm(&mut w),
-        "longeye" => longeye(&mut w),
+        "sidearm" => weapon::sidearm(&mut w),
+        "longeye" => weapon::longeye(&mut w),
         "hindsight" => hindsight(&mut w),
         "shellback" => shellback(&mut w),
         "roadster" => roadster::roadster(&mut w),
+        "borne" => borne::borne(&mut w),
+        "clasp" => borne::clasp(&mut w),
+        "hound" => borne::standing(&mut w, "mutt"),
+        "burden" => borne::standing(&mut w, "burro"),
+        "scout" => borne::standing(&mut w, "bead"),
+        "orderly" => borne::standing(&mut w, "kidney"),
+        "post" => { let v = POSTS[d.shape as usize % POSTS.len()]; borne::standing(&mut w, v) }
         _ => lantern(&mut w),
     }
     let Work { b, mut bits, face, root, grip, lamp, hangs, foot, own, less, plate, size, .. } = w;
@@ -1404,124 +1415,6 @@ fn backbone(w: &mut Work) {
 fn top_of(q: &Bit, to: Affine3A, at: Vec3, x: f32, z: f32) -> f32 {
     q.s.pos.iter().map(|p| to.transform_point3((*p).into())).filter(|p| (p.x - at.x).abs() < x && p.z - at.z > z * -0.4 && p.z - at.z < z).map(|p| p.y).fold(f32::MIN, f32::max).max(at.y)
 }
-/// A forearm that houses a barrel; the wrist is bent down under a hood of brass, and the hand, shut, is what one holds on to: nothing is in its way. Where others wear a watch sits the eye, and its
-/// lid is the hammer (`set` 2: cocked).
-fn sidearm(w: &mut Work) {
-    let Some(l) = w.arms().first().copied() else { return };
-    let q = bit(l, w.bend(l), Share::Lower);
-    let k = w.k;
-    let d = w.d.clone();
-    let big = (q.hand / 0.134).clamp(0.8, 1.6);
-    // ---- the elbow in front, and the inside of the forearm down, so that the hand hangs from the back of it
-    let x = laid(&q, Vec3::ZERO, Vec3::Z, Vec3::NEG_Y) * q.at[FARM].inverse();
-    let to = Affine3A::from_translation(-x.transform_point3(q.at[HAND].transform_point3(Vec3::new(0.0, -q.hand * 0.42, 0.0)))) * x;
-    w.limb(&q, to);
-    let wrist: Vec3 = (to * q.at[HAND]).translation.into();
-    if w.at(1) {
-        // (y goes on out of the elbow: that is where it shoots to. A lid no wider than the arm, and a barrel, thin and dark)
-        let c = if l.class == super::Class::Labor { 1.05 } else { 0.60 };
-        w.iron(to * q.end, |b| {
-            let r = q.r * T;
-            b.post(&ring(r - 0.10), -0.5, 0.25, k.trim);
-            b.post(&ring(r - 0.60), 0.25, 0.8, k.metal);
-            b.post(&ring(c + 0.30), 0.8, 2.6 * big, k.metal);
-            b.post(&ring(c), 2.6 * big, 5.6 * big, k.dark);
-            b.post(&ring(c + 0.12), 5.0 * big, 5.6 * big, k.metal);
-            b.post(&ring(c * 0.60), 5.55 * big, 5.72 * big, look::PITCH.toned(0.3, 0.3));
-        });
-    }
-    // (of what stands over some wrists like a roof the hood knows nothing)
-    let up = Vec3::new(wrist.x, top_of(&q, to, wrist, 0.012 * big, 0.016 * big).min(wrist.y + 0.024 * big + 0.004), wrist.z);
-    if w.at(2) {
-        // ---- a hood over the bent wrist, no wider than that, and on it the eye
-        w.b.cube([wrist.x * T, up.y * T + 0.22, wrist.z * T - 0.5 * big], [1.9 * big, 0.55, 3.2 * big], k.trim);
-        for s in [-1.0f32, 1.0] { w.b.cube([wrist.x * T + s * 0.98 * big, up.y * T - 0.35 * big, wrist.z * T - 0.6 * big], [0.34, 1.2 * big, 1.5 * big], k.trim); }
-        let open = d.set == 2;
-        // (it looks where the barrel does, and a little up)
-        let e = up + Vec3::new(0.0, 0.017 * big, 0.0);
-        w.iron(Affine3A::from_translation(e) * Affine3A::from_rotation_x(0.22), |b| eye(b, &d, 0.0125 * big, if open { 0.2 } else { 0.6 }, 0.35));
-        for s in [-1.0f32, 1.0] { w.b.cube([e.x * T + s * 0.74 * big, e.y * T, e.z * T + 0.1], [0.3, 1.1 * big, 1.1 * big], k.metal); }
-        w.b.turned([e.x * T, e.y * T, e.z * T + 0.3], [if open { 70.0 } else { 0.0 }, 0.0, 0.0], |b| {
-            b.cube([e.x * T, e.y * T + 0.68 * big, e.z * T - 0.05], [1.7 * big, 0.3, 1.5 * big], k.metal);
-            b.cube([e.x * T, e.y * T + 0.88 * big, e.z * T + 0.7 * big], [0.7, 0.45, 0.6], k.blade);
-        });
-        // a blade of steel in front to look along
-        let f: Vec3 = (to * q.end).translation.into();
-        w.b.cube([wrist.x * T, (f.y + q.r) * T + 0.2, f.z * T + 0.9], [0.4, 1.0, 0.8], k.blade);
-    }
-    if w.at(3) {
-        // ---- cord in the colour of the hair round the root of the hand, under the hood; and on it the days, from the one side of the hood round to the other
-        let (lo, hi) = (0.002 * big, 0.021 * big);
-        let (x, z) = wound_at_the_hand(w, &q, to, lo, hi);
-        let m = to * q.at[HAND];
-        let front = m.inverse().transform_vector3(Vec3::NEG_Z);
-        let from = front.x.atan2(front.z);
-        beads(w, 0..11, 0.0062 * big, |i| { let a = from + 0.55 + i as f32 / 10.0 * (std::f32::consts::TAU - 1.1); m.transform_point3(Vec3::new(a.sin() * (x + 0.0042), -(lo + hi) * 0.5, a.cos() * (z + 0.0042))) });
-    }
-    if w.at(4) {
-        let side = girth(&q, HAND, 0.07, 0.12);
-        let m = Affine3A::from_translation(Vec3::new(wrist.x + side + 0.003, wrist.y, wrist.z - 0.095 * big)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2);
-        number(w, m, 0.042 * big);
-        staples(w, to * q.at[FARM], q.r);
-    }
-    w.grip = Affine3A::IDENTITY;
-}
-
-/// A whole arm: the ball of the shoulder lies against one's own, the barrel goes through the forearm and comes out over the hand, and that lies open under it. The eye in a tube of brass.
-fn longeye(w: &mut Work) {
-    let Some(l) = w.arms().first().copied() else { return };
-    let q = bit(l, w.bend(l), Share::All);
-    let k = w.k;
-    let d = w.d.clone();
-    let big = (q.hand / 0.134).clamp(0.8, 1.7);
-    // ---- the hand in front, its palm up
-    let x = laid(&q, Vec3::ZERO, Vec3::NEG_Z, Vec3::Y) * q.at[FARM].inverse();
-    let own: Vec3 = (x * q.at[0]).translation.into();
-    let to = Affine3A::from_translation(-own + Vec3::new(0.0, 0.055, 0.22)) * x;
-    w.limb(&q, to);
-    let shoulder: Vec3 = (to * q.at[0]).translation.into();
-    let elbow: Vec3 = (to * q.at[FARM]).translation.into();
-    let hand: Vec3 = (to * q.at[HAND]).translation.into();
-    let r = girth(&q, FARM, -0.05, 0.05);
-    let over = elbow.y + r + 0.012;
-    let end = hand.z - q.hand - 0.10 * big;
-    if w.at(1) {
-        // the barrel, on two rings over the forearm and out over the palm
-        w.b.bar([elbow.x * T, over * T], 1.25, (elbow.z + 0.02) * T, end * T, k.metal);
-        w.b.bar([elbow.x * T, over * T], 1.75, (end + 0.030) * T, end * T, k.blade).bore(1);
-        for z in [elbow.z - 0.03, hand.z + 0.035] {
-            w.b.cube([elbow.x * T, (over - 0.4 * (r + 0.012)) * T, z * T], [r * 2.0 * T + 1.0, (r * 2.0 + 0.02) * T * 0.72, 1.2], k.metal);
-        }
-        // the breech, where the elbow is, with its bolt; and a grip and a trigger under it
-        w.b.cube([elbow.x * T, over * T, (elbow.z + 0.075) * T], [2.6, 2.6, 7.6], k.metal);
-        w.b.rod([elbow.x * T + 1.2, over * T, (elbow.z + 0.09) * T], [elbow.x * T + 3.2, over * T - 1.0, (elbow.z + 0.10) * T], 0.7, false, k.blade);
-        w.b.cube([elbow.x * T + 3.4, over * T - 1.2, (elbow.z + 0.10) * T], [1.1, 1.1, 1.1], k.blade);
-        w.b.cube([0.0, -0.5, 0.2], [1.5, 5.2, 2.0], k.wood);
-        w.b.rod([0.0, 2.0, 0.2], [elbow.x * T, over * T - 1.0, (elbow.z + 0.09) * T], 1.5, false, k.metal);
-        w.b.cube([0.0, 1.2, -2.2], [0.5, 2.0, 0.5], k.blade);
-        // the ball of the shoulder has a leather cap, where it lies against somebody's own
-        let c = girth(&q, 0, -0.04, 0.05);
-        w.b.cube([shoulder.x * T, shoulder.y * T, (shoulder.z + c * 0.86) * T], [c * 1.7 * T, c * 1.9 * T, 1.5], k.wood);
-    }
-    if w.at(2) {
-        // ---- the tube, and in the back of it, looking forward out of the front of it, the eye
-        let y = over * T + 2.9;
-        w.b.oct([elbow.x * T, y], 1.35, (elbow.z + 0.12) * T, (elbow.z - 0.13) * T, k.metal);
-        w.b.oct([elbow.x * T, y], 1.75, (elbow.z - 0.13) * T, (elbow.z - 0.165) * T, k.metal);
-        w.b.oct([elbow.x * T, y], 1.88, (elbow.z - 0.150) * T, (elbow.z - 0.162) * T, k.trim);
-        for z in [0.06f32, -0.07] { w.b.cube([elbow.x * T, over * T + 1.3, (elbow.z + z) * T], [0.9, 1.9, 1.3], k.metal); }
-        w.iron(Affine3A::from_translation(Vec3::new(elbow.x, y / T, elbow.z - 0.158)), |b| eye(b, &d, 0.0155, 0.3, 0.3));
-        let open = d.set > 0;
-        w.b.turned([elbow.x * T, y + 1.7, (elbow.z - 0.168) * T], [if open { -100.0 } else { 0.0 }, 0.0, 0.0], |b| { b.cube([elbow.x * T, y, (elbow.z - 0.172) * T], [3.2, 3.2, 0.4], k.metal); });
-    }
-    if w.at(3) {
-        beads(w, 0..11, 0.0080, |i| Vec3::new(elbow.x - r - 0.008, elbow.y + 0.012, elbow.z + 0.02 - 0.0165 * i as f32));
-        number(w, Affine3A::from_translation(Vec3::new(elbow.x + 0.030, over, elbow.z + 0.045)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2), 0.056);
-        staples(w, to * q.at[FARM], r);
-    }
-    w.grip = Affine3A::IDENTITY;
-}
-
 /// Moved, and turned: a mesh with its picture.
 fn put_there(s: &mut Surf, to: &Affine3A) {
     let m = Mat3::from(to.matrix3);
@@ -1798,6 +1691,7 @@ pub fn worn_at(d: &Drawn, size: Vec3, s: &crate::body::shape::Shape, rest: &Rest
     let big = |x: f32, y: f32, z: f32| Affine3A::from_scale(Vec3::new(x, y, z) * PX);
     let put = |x: f32, y: f32, z: f32| Affine3A::from_translation(Vec3::new(x, y, z));
     let size = size.max(Vec3::splat(0.02));
+    if matches!(d.kind, "borne" | "clasp") { return borne::at(d, size, s, rest) }
     Some(match (d.kind, d.shape) {
         ("hindsight", _) => {
             let k = (s.head_w * 0.5 + 1.8) / (HEAD * PX);
diff --git a/rust/crates/bloom_core/src/droid/wrought/roadster.rs b/rust/crates/bloom_core/src/droid/wrought/roadster.rs
index 3b9518a..4403d65 100644
--- a/rust/crates/bloom_core/src/droid/wrought/roadster.rs
+++ b/rust/crates/bloom_core/src/droid/wrought/roadster.rs
@@ -454,6 +454,7 @@ pub fn face_for_a_picture(d: &Drawn) -> Canvas {
 }
 /// How somebody looks who is part of something, as long as nobody asks them anything. (On a screen or a plate a mouth is one line, and a third of that is as much as it takes.)
 pub(super) fn grave(c: super::super::Class) -> FaceState {
-    let k = if c.wears() { 1.0 } else { 0.30 };
+    use super::super::Class::*;
+    let k = if matches!(c, Fembot | Nandroid) { 1.0 } else { 0.30 };
     FaceState { smile: -0.42 * k, wide: 0.12 * k, furrow: [-0.45 * k; 2], lid: [0.90; 2], brow: [0.04; 2], ..FaceState::default() }
 }
diff --git a/rust/crates/bloom_core/src/life/awe.rs b/rust/crates/bloom_core/src/life/awe.rs
index 2f57568..84b0e16 100644
--- a/rust/crates/bloom_core/src/life/awe.rs
+++ b/rust/crates/bloom_core/src/life/awe.rs
@@ -525,6 +525,7 @@ impl Stage {
         a.focus = Focus { at, who: 0, pull: 1.5, until: self.time + 0.3 };
         if a.wield.what == Do::Puzzle && a.wield.load > 0 && a.rng.chance(dt * 0.05) {
             let mut r = a.rng.fork("thumb");
+            a.wield.wont = self.soc.has_to_agree(&f.piece);
             if a.wield.pull(&mut r, 0.5) == Pull::Bang {
                 let arm = self.arm_in_hand(a, 0.5);
                 let dir = Vec3::new(a.rng.gauss() * 0.7, a.rng.range(-0.8, 1.0), a.rng.gauss() * 0.7).normalize_or(Vec3::Y);
diff --git a/rust/crates/bloom_core/src/life/bolts.rs b/rust/crates/bloom_core/src/life/bolts.rs
index 136a020..ceb7894 100644
--- a/rust/crates/bloom_core/src/life/bolts.rs
+++ b/rust/crates/bloom_core/src/life/bolts.rs
@@ -64,6 +64,7 @@ impl Stage {
         let dire = arm.noise > 12.0;
         self.noises.push(Noise { at: from, loud: arm.noise, by, dire, plea: Plea::None });
         let dir = dir.normalize_or(Vec3::NEG_Z);
+        self.somebody_has_shot_past(by, from, dir, arm.reach);
         let mut k = k * (1.0 + 1.1 * charge);
         if arm.has(Trick::Sun) {
             k *= 0.85 + 0.45 * self.you.sky_light(&self.soc.clock);
diff --git a/rust/crates/bloom_core/src/life/fight.rs b/rust/crates/bloom_core/src/life/fight.rs
index 979b3cc..3f429e9 100644
--- a/rust/crates/bloom_core/src/life/fight.rs
+++ b/rust/crates/bloom_core/src/life/fight.rs
@@ -283,6 +283,13 @@ impl Stage {
             return;
         };
         let s = q.bag.slots[i].as_ref().expect("chosen from it");
+        // (one that has said no twice is no use to anybody for a while)
+        if s.arms().is_some_and(|p| self.she_will_not_for(p.wrought, a.id)) {
+            if a.wield.piece == s.arms() && !a.wield.busy() {
+                a.wield.stow();
+            }
+            return;
+        }
         if none {
             self.draw(a, i);
             return;
@@ -376,6 +383,9 @@ impl Stage {
             a.burst = a.rng.int(lo, hi) as u8;
         }
         let rest = if arm.pace > 0.3 { a.rng.range(0.05, 0.45) * (1.3 - skill) } else { 0.0 };
+        // ---- whoever has been made into it has a say in it
+        let her = a.wield.piece.and_then(|p| self.before_the_barrel(&p, a.id, a.eye() - Vec3::Y * 0.12, s.eye - Vec3::Y * 0.25 - a.eye(), true));
+        a.wield.is_told(her.as_ref());
         let mut r = a.rng.fork("trigger");
         match a.wield.pull(&mut r, rest) {
             Pull::Bang => {
@@ -391,10 +401,14 @@ impl Stage {
                 let aim = from + lob(aim - from, arm.speed, super::bolts::weighs(arm.how, arm.class()));
                 // (and taking one's time helps)
                 let hasty = 1.25 - 0.35 * (a.aim - steady).clamp(0.0, 1.0);
-                let wild = (4.6 * (1.0 - skill) * (1.0 + 0.7 * fear) + (1.0 - a.wield.sure) * 3.0) * wavers(c) * hasty + a.wield.heat * 1.6;
+                let wild = (4.6 * (1.0 - skill) * (1.0 + 0.7 * fear) + (1.0 - a.wield.sure) * 3.0) * wavers(c) * hasty * her.map_or(1.0, |h| h.sway) + a.wield.heat * 1.6;
+                let arm = &her.map_or(*arm, |h| Arm { spread: arm.spread * h.shaky, ..*arm });
                 let charge = if bow { 0.0 } else { a.wield.charge };
                 let hot = if arm.has(Trick::Heat) { 1.0 + 0.5 * a.wield.heat } else { 1.0 };
                 self.discharge(a.id, arm, from, aim - from, wild, hot, charge);
+                if let Some(h) = &her {
+                    self.it_has_gone_off(h, a.id);
+                }
                 if arm.has(Trick::Whim) && a.rng.chance(0.03) {
                     self.goes_wrong(a, arm);
                 }
@@ -416,6 +430,15 @@ impl Stage {
                 a.wield.unjam(0.3 * skill + 0.7 * know);
             }
             Pull::Not => {}
+            Pull::Wont => {
+                // (again, then. And after that it is something heavy with a hand on it: `choose_arm`)
+                (a.burst, a.aim) = (0, 0.0);
+                a.cool = a.rng.range(1.3, 2.4);
+                a.mull = a.mull.min(a.cool);
+                if let Some(h) = &her {
+                    self.she_refuses(h, a.id);
+                }
+            }
         }
         want
     }
@@ -455,6 +478,8 @@ impl Stage {
             if a.wield.load > 0 && a.rng.chance(0.25 + know) {
                 let mut r = a.rng.fork("thumb");
                 a.wield.go_on(Do::Aim);
+                // (a thumb does not close somebody else's hand)
+                a.wield.wont = self.soc.has_to_agree(&p);
                 if a.wield.pull(&mut r, 0.4) == Pull::Bang {
                     let from = a.eye() - Vec3::Y * 0.12 + dir_of(a.yaw) * 0.45;
                     // which way it was pointing is anybody's guess
@@ -796,6 +821,11 @@ impl Stage {
         self.events.push(Event::Strike { who, part, dir, force: b.depth, how: arm.how, at });
         self.holed(who);
         self.tell_blow(who, by, arm, part);
+        // (whoever has been made into a weapon goes by who has gone for whom; and remembers whom she has met)
+        self.somebody_has_gone_for(by, who);
+        if let Some(p) = arm.piece.filter(|p| self.soc.has_to_agree(p)) {
+            self.she_has_hit(p.wrought, by, who, b.killed);
+        }
         // blood finds its way onto everything
         if !made && (arm.how.bleeds() || b.depth > 0.6 && !matches!(arm.how, How::Shock | How::Fire | How::Cold | How::Beam)) {
             self.events.push(Event::Blood { at, dir, amount: b.depth });
diff --git a/rust/crates/bloom_core/src/life/hands.rs b/rust/crates/bloom_core/src/life/hands.rs
index f3cbc23..425001b 100644
--- a/rust/crates/bloom_core/src/life/hands.rs
+++ b/rust/crates/bloom_core/src/life/hands.rs
@@ -146,7 +146,9 @@ pub enum Verb { Talk, Trade, Search, Tend, Free, Sit, Sleep, Eat, Drink, Read, P
     /// the desk of a machine in a scrap works, that somebody else has the levers of (`mill::own_hands`)
     Levers,
     /// a frame that goes by with nobody in it, and takes along whoever does (`mill::touch`)
-    Cling }
+    Cling,
+    // whoever goes about on another body (`wrought::beasts`): the two baskets, where to look, and whose that is
+    Baskets, Point, Shown }
 impl Verb {
     pub fn text(self) -> &'static str {
         match self {
@@ -171,6 +173,7 @@ impl Verb {
             Verb::Patch => "Stop the leaks",
             Verb::Way => "Ask the way", Verb::Print => "Have a page of it", Verb::Tap => "Tap on the glass",
             Verb::Levers => "Stand to the levers", Verb::Cling => "Hold on to it",
+            Verb::Baskets => "Look in the baskets", Verb::Point => "Point, and have it look", Verb::Shown => "Hold out what you have",
         }
     }
     /// What the arms do meanwhile, and for how many seconds.
@@ -193,7 +196,8 @@ impl Verb {
             Verb::Kick => (Act::Kick, 0.6),
             Verb::Train => (Act::Punch, 1.2),
             Verb::Ring => (Act::Wave, 0.8),
-            Verb::Send => (Act::Point, 1.2),
+            Verb::Send | Verb::Point => (Act::Point, 1.2),
+            Verb::Baskets | Verb::Shown => (Act::Operate, 0.8),
             Verb::Tap => (Act::Push, 0.5),
             Verb::Print => (Act::PickUp, 0.6),
             Verb::Groom | Verb::Wear | Verb::Smell | Verb::Breathe | Verb::Smoke => (Act::FixHair, 1.4),
@@ -484,6 +488,7 @@ impl Stage {
                     }
                 } else {
                     v.push(Verb::Talk);
+                    v.extend(self.what_she_is_for(*id));
                     if q.role == Role::Stock {
                         v.push(Verb::Free);
                     }
@@ -743,6 +748,7 @@ impl Stage {
         if let Some(o) = back.filter(|_| robbed != 0) {
             self.caught(robbed, o.value() * o.n as f32);
         }
+        if let (Box_::Person(id), Box_::Me) = (from.0, to.0) { self.is_lighter(id) }
         if [from.0, to.0].contains(&Box_::Me) {
             // (whatever the ticket says, whoever has it in their own hands can look at it)
             self.me().bag.slots.iter_mut().flatten().filter(|s| s.ticket().is_some()).for_each(|s| s.text = None);
@@ -1378,6 +1384,9 @@ impl Stage {
             }
             Verb::Bench => self.mends_for_one(id).map_or(Then::Nothing, |lot| Then::OpenWorks { lot, page: 0 }),
             Verb::Search => Then::OpenBox(Box_::Person(id)),
+            Verb::Baskets => match self.may_look_in(id) { Ok(()) => Then::OpenBox(Box_::Person(id)), Err(e) => Then::Say(e) },
+            Verb::Point => Then::Say(self.is_sent_to_look(id)),
+            Verb::Shown => Then::Say(self.is_shown_something(id)),
             Verb::Patch => Then::Say(self.patch(PLAYER, id).unwrap_or_else(|e| e)),
             Verb::Tend => {
                 let mut k = self.me().skill(Skill::Medicine);
diff --git a/rust/crates/bloom_core/src/life/keep.rs b/rust/crates/bloom_core/src/life/keep.rs
index f3bc87b..3d0b29a 100644
--- a/rust/crates/bloom_core/src/life/keep.rs
+++ b/rust/crates/bloom_core/src/life/keep.rs
@@ -256,8 +256,16 @@ impl Stage {
         let with = self.company();
         // under a blanket
         let feels = bundled(self.air(), 1.6);
-        let slept = self.body_through(hours, 0.0, feels);
-        self.let_pass(self.soc.clock.t + slept as f64 * 60.0);
+        // (with somebody across the door it goes by an hour at a time: she listens, and wakes one for a strange step)
+        let (guarded, mut slept, mut strange) = (self.soc.is_minded_at_night(PLAYER), 0.0, None);
+        while slept < hours - 0.01 && strange.is_none() {
+            let part = if guarded { (hours - slept).min(1.0) } else { hours - slept };
+            let got = self.body_through(part, 0.0, feels);
+            self.let_pass(self.soc.clock.t + got as f64 * 60.0);
+            slept += got;
+            if got < part - 0.01 { break }
+            strange = self.a_strange_step().filter(|_| guarded && slept < hours - 0.1);
+        }
         let ph = self.me().pheno();
         super::mind::spend(self.me(), &ph, Goal::Sleep, slept);
         self.sleep_off(slept);
@@ -267,11 +275,12 @@ impl Stage {
             n.add("sleep", (v - 0.55) * 0.02 * slept);
             n.add("comfort", (v - 0.35) * 0.08 * slept);
         }
-        if slept < hours - 0.1 {
+        if slept < hours - 0.1 && strange.is_none() {
             self.toast(Tone::Harm, "Something wet wakes you. It is blood, and it is yours.");
         }
         self.gather(with);
         self.muster();
+        if let Some((her, who)) = strange { self.is_woken_by_her(her, who) }
         slept
     }
 
diff --git a/rust/crates/bloom_core/src/life/sayso.rs b/rust/crates/bloom_core/src/life/sayso.rs
index 1ec1821..dd82c8e 100644
--- a/rust/crates/bloom_core/src/life/sayso.rs
+++ b/rust/crates/bloom_core/src/life/sayso.rs
@@ -76,6 +76,10 @@ pub enum Order {
     Fetch(Id),
     /// to somebody in the box beside the door: whoever rings is to be told that there is nobody in (`doing`)
     NotIn,
+    /// to somebody who hangs in the air: go and look, where one has pointed, and come back and say (`wrought::beasts`)
+    Look,
+    /// to somebody who goes on all fours, over a thing of somebody's: go ahead, to wherever they are now
+    Seek(Id),
 }
 impl Order {
     /// Is it done with a hand, and not only said?
@@ -87,7 +91,7 @@ impl Order {
     }
     /// As one would tell somebody else what it was that it would not do.
     pub fn told(self) -> &'static str {
-        match self { Order::Along => "come along", Order::Stay => "stay where it was", Order::Home => "go home", Order::Off => "be switched off", Order::On => "wake up", Order::Fill => "see to its own cell", Order::Food => "go to the shop", Order::Say(_) => "take a message", Order::Fetch(_) => "go and look for somebody", Order::NotIn => "say that there is nobody in" }
+        match self { Order::Along => "come along", Order::Stay => "stay where it was", Order::Home => "go home", Order::Off => "be switched off", Order::On => "wake up", Order::Fill => "see to its own cell", Order::Food => "go to the shop", Order::Say(_) => "take a message", Order::Fetch(_) => "go and look for somebody", Order::NotIn => "say that there is nobody in", Order::Look => "go and look", Order::Seek(_) => "look for them" }
     }
 }
 
@@ -109,7 +113,7 @@ pub struct Told {
 impl Told {
     pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
         re(&mut self.by);
-        if let Order::Say(w) | Order::Fetch(w) = &mut self.what {
+        if let Order::Say(w) | Order::Fetch(w) | Order::Seek(w) = &mut self.what {
             re(w);
         }
     }
@@ -278,7 +282,7 @@ impl Society {
         let t = match self.p(id).told.as_deref().cloned() {
             Some(t) => t,
             // (nobody has told it anything. That is not to say that there is nothing it ought to do)
-            None => { let Some(t) = self.wonders_where_they_are(id) else { return false }; self.p_mut(id).told = Some(Box::new(t.clone())); t }
+            None => { let Some(t) = self.lies_across_a_door(id).or_else(|| self.wonders_where_they_are(id)) else { return false }; self.p_mut(id).told = Some(Box::new(t.clone())); t }
         };
         if let Some(e) = self.as_told(id, &t) {
             self.set(id, e);
@@ -326,7 +330,7 @@ impl Society {
                 to(self, Goal::Stroll, e.lot, e.to, left, t.by, format!("{by} told it to come along"))
             }
             Order::Stay => {
-                if old > self.waits_for(id) || self.comes_back_for(t.by, id, old) {
+                if old > self.waits_for(id) || self.comes_back_for(t.by, id, old) || t.by == id && self.lies_across_a_door(id).is_none() {
                     return None;
                 }
                 to(self, Goal::Rest, None, t.at, 1.0, 0, format!("{by} told it to wait there"))
@@ -411,6 +415,24 @@ impl Society {
                 let why = if t.by == id { format!("it is late, and {given} is not in") } else { format!("{by} sent it to look for {given}") };
                 to(self, Goal::Stroll, theirs, is, 0.15, w, why)
             }
+            // (out of sight of everybody it comes to nothing: there is nobody there to point)
+            Order::Look => {
+                if t.tries > 0 || old > 1.0 || !self.live.contains(&id) {
+                    if t.by == PLAYER { self.p_mut(id).follows = PLAYER }
+                    return None;
+                }
+                self.tried(id);
+                to(self, Goal::Stroll, None, t.at, 0.6, t.by, format!("{by} pointed, and it has gone to look"))
+            }
+            Order::Seek(w) => {
+                if !self.p(w).alive() || old > 2.5 || t.tries >= 12 || self.p(w).town != self.p(id).town {
+                    if t.by == PLAYER { self.p_mut(id).follows = PLAYER }
+                    return None;
+                }
+                self.tried(id);
+                let is = self.whereabouts(w);
+                to(self, Goal::Stroll, None, is, 0.2, w, format!("it has something of {}'s, and is going to where they are", self.p(w).given))
+            }
             // (whoever is on again is on; and one that has been sent home is on its way)
             Order::Off | Order::On | Order::Home | Order::NotIn => None,
         }
@@ -552,7 +574,7 @@ impl Society {
         }
         let (warm, uneasy) = regard(self, who, Some(id));
         let able = d.able();
-        let base = match e.goal {
+        let base = self.is_for_going_along(id, e.goal) + match e.goal {
             Goal::Shop | Goal::Forage => 0.10 + 0.22 * (able.lift.min(1.3) * (able.hands > 0) as u8 as f32),
             Goal::Heal => 0.30,
             Goal::Stroll | Goal::Mourn => 0.05 + 0.25 * warm.max(0.0),
@@ -811,9 +833,11 @@ impl Stage {
             _ if self.soc.with_the_watch(id).is_some() => Err(format!("{name} is with the watch. Nobody there opens a door because somebody says so.")),
             Order::Fill if d.charge > 0.9 => Err(format!("{name} is as full as it goes.")),
             Order::Fill if self.soc.socket_for(id).is_none() => Err(format!("There is no socket for {name} anywhere in this town.")),
-            Order::Fill | Order::Food | Order::Say(_) | Order::Fetch(_) if d.go() == Go::Not => gone(),
+            Order::Fill | Order::Food | Order::Say(_) | Order::Fetch(_) | Order::Look | Order::Seek(_) if d.go() == Go::Not => gone(),
+            Order::Look if !self.soc.is_a(id, "scout") => Err(format!("{name} sees what one sees from there, and no more.")),
+            Order::Seek(w) if w == by || w == id || !self.soc.is_a(id, "hound") || self.soc.too_young(w) => Err(format!("{name} would not know how to go about that.")),
             _ if self.out_of_earshot(by, id) => Err(format!("{name} is too far off to hear that.")),
-            Order::Food if d.able().hands == 0 => Err(format!("{name} has nothing to carry it home with.")),
+            Order::Food if d.able().hands == 0 && !self.soc.is_a(id, "burden") => Err(format!("{name} has nothing to carry it home with.")),
             Order::Food if self.soc.somewhere_with_food(id).is_none() => Err("Nobody has anything to eat to sell at this hour.".into()),
             Order::Fetch(w) if w == by || w == id || w <= PLAYER || !self.soc.out_late(w) => Err("There is nobody to be fetched home.".into()),
             Order::Say(w) if w == by || w == id || w == 0 || !self.soc.p(w).alive() => Err("There is nobody there to say it to.".into()),
@@ -835,7 +859,7 @@ impl Stage {
             return Err(format!("{} has heard, and will not {}.", self.soc.p(id).given, o.told()));
         }
         let now = self.soc.clock.t;
-        let at: [f32; 3] = self.stands_at(id).into();
+        let at: [f32; 3] = if o == Order::Look { self.where_to_look(id) } else { None }.unwrap_or_else(|| self.stands_at(id)).into();
         let told = |what: Order, words: String| Some(Box::new(Told { by, what, when: now, at, words, tries: 0 }));
         match o {
             Order::Along => {
@@ -955,7 +979,7 @@ impl Stage {
     pub(super) fn tells_it(&mut self, a: &mut Live, who: Id, what: Order, dt: f32) -> bool {
         // (whoever it was given a word for has it from whoever was sent with it)
         if self.soc.p(a.id).made() {
-            return if let Order::Fetch(w) = what { self.asks_them_home(a, w, dt) } else { self.brings_word(a, who, dt) };
+            return match what { Order::Fetch(w) => self.asks_them_home(a, w, dt), Order::Look => self.tells_what_she_saw(a, who, dt), Order::Seek(w) => self.has_found_them(a, w, dt), _ => self.brings_word(a, who, dt) };
         }
         let hand = what.by_hand();
         let Some(s) = self.shade(who).copied().filter(|s| (s.pos - a.pos).length() < 7.0) else { return true };
@@ -1036,8 +1060,8 @@ impl Stage {
         a.tend.bid = self.time + a.rng.range(150.0, 400.0);
     }
     /// How they put it.
-    fn in_their_words(&self, by: Id, id: Id, o: Order, r: &mut Rng) -> String {
-        let of = match o { Order::Say(w) | Order::Fetch(w) => self.soc.p(w).given.clone(), _ => String::new() };
+    pub(super) fn in_their_words(&self, by: Id, id: Id, o: Order, r: &mut Rng) -> String {
+        let of = match o { Order::Say(w) | Order::Fetch(w) | Order::Seek(w) => self.soc.p(w).given.clone(), _ => String::new() };
         let l = r.pick(words(o)[Manner::of(&self.soc, by, Some(id)) as usize]);
         cap(&l.replace("{name}", &self.soc.p(id).given).replace("{who}", &of))
     }
@@ -1099,6 +1123,9 @@ impl Stage {
             Order::Stay if e.goal == Goal::Rest => Some(VecDeque::from([Step::Go { to, ok: 0.9, pace: Pace::Walk }, Step::Stay(Stay::Still)])),
             Order::Say(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Walk }, Step::Near { who: w, gap: 1.1, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
             Order::Fetch(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Brisk }, Step::Near { who: w, gap: 1.2, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
+            // (there and back at a run, and a good look round between the two)
+            Order::Look if e.goal == Goal::Stroll => Some(VecDeque::from([Step::Go { to, ok: 3.0, pace: Pace::Run }, Step::Show { act: Act::None, stance: crate::anim::Stance::Stand, secs: super::wrought::wares::ware("scout").map_or(4.0, |w| w.num("looks")) }, Step::Near { who: t.by, gap: 1.6, pace: Pace::Run }, Step::Tells { who: t.by, what: t.what }, Step::Wait(1.0)])),
+            Order::Seek(w) if e.with == w => Some(VecDeque::from([Step::Go { to, ok: 5.0, pace: Pace::Brisk }, Step::Near { who: w, gap: 2.4, pace: Pace::Walk }, Step::Tells { who: w, what: t.what }, Step::Wait(1.2)])),
             _ => None,
         }
     }
@@ -1229,6 +1256,18 @@ fn words(o: Order) -> [Lines; 4] {
             &["Where's {who}? Weren't they here? Go and see.", "Somebody ought to fetch {who}. You've got legs."],
             &["Fetch {who}. And I don't care what they say.", "Go and get {who} out of wherever it is this time."],
         ],
+        Order::Look => [
+            &["Would you have a look over there for me, {name}? You see so much more from up there.", "There, {name}, past the corner. Tell me that it is nothing."],
+            &["Over there, {name}. Go and look.", "Up, {name}. What is behind that?"],
+            &["What's that? Over there. Go and. You can fly, can't you.", "Have a look, would you. I've not got my glasses."],
+            &["There. Go. And count them properly this time.", "Up. And don't hang about."],
+        ],
+        Order::Seek(_) => [
+            &["This is {who}'s, {name}. Do you know where they have got to?", "Would you find {who} for me? Here. This was theirs."],
+            &["That's {who}'s. Find them, {name}.", "Here. You know whose that is. Go on."],
+            &["It's. Whose is it? {who}'s. You'll know. Off you go.", "Can you do that, with this? People say that you can."],
+            &["Find {who}. And stay on them.", "There. You know that coat. {who}."],
+        ],
         Order::Say(_) => [
             &["Would you go round to {who} for me, {name}? Say that I was asking.", "I can't get out today. Would you take {who} a word from me?"],
             &["Run round to {who} with a word from me, {name}.", "Go and tell {who} something for me."],
@@ -1597,13 +1636,13 @@ mod tests {
     /// Everything that can be said is there to be said, by each sort of person, with nothing left in braces; and what one of them brings has the words in it.
     #[test]
     fn there_are_words_for_all_of_it() {
-        for o in [Order::Along, Order::Stay, Order::Home, Order::Off, Order::On, Order::Fill, Order::Food, Order::Say(7), Order::Fetch(7)] {
+        for o in [Order::Along, Order::Stay, Order::Home, Order::Off, Order::On, Order::Fill, Order::Food, Order::Say(7), Order::Fetch(7), Order::Look, Order::Seek(7)] {
             for v in words(o) {
                 assert!(v.len() > 1, "{o:?}");
                 for l in v {
                     let t = l.replace("{name}", "Juno").replace("{who}", "Ada");
                     assert!(!t.contains(['{', '}']) && t.ends_with(['.', '?', '!']) && !t.contains("machine"), "{o:?}: {l}");
-                    assert!(matches!(o, Order::Say(_) | Order::Fetch(_)) || !l.contains("{who}"), "{o:?}: {l}");
+                    assert!(matches!(o, Order::Say(_) | Order::Fetch(_) | Order::Seek(_)) || !l.contains("{who}"), "{o:?}: {l}");
                 }
             }
             assert!(!o.told().is_empty());
diff --git a/rust/crates/bloom_core/src/life/society.rs b/rust/crates/bloom_core/src/life/society.rs
index 864fd63..5d2b9e0 100644
--- a/rust/crates/bloom_core/src/life/society.rs
+++ b/rust/crates/bloom_core/src/life/society.rs
@@ -1553,7 +1553,7 @@ impl Society {
             Goal::Forage if e.lot.is_some_and(|l| self.arch(l) == RECYCLER) => self.gleaned(id, e.lot.expect("just looked"), hours),
             Goal::Forage if self.fetching.contains_key(&id) || matches!(self.people[i].role, Role::Labourer | Role::Builder | Role::Woodcutter) && self.rng.chance(0.7) => {
                 let k = self.fetching.remove(&id);
-                self.haul(id, town, hours, k);
+                self.haul(id, town, hours * self.comes_home_with_more(id), k);
                 self.people[i].practise(Skill::Endure, hours);
                 self.earn(id, Role::Labourer.wage() * hours / 8.0);
                 self.towns[town as usize].treasury -= Role::Labourer.wage() * hours / 8.0;
@@ -1565,6 +1565,7 @@ impl Society {
                 let mut f = Firm { stock: Bag::sized(8), ..Default::default() };
                 // (nobody brings down a deer with their hands)
                 let with = if role != Role::Hunter { 1.0 } else { (0.25 + 0.4 * self.strength(id)).min(1.25) };
+                let with = with * self.comes_home_with_more(id);
                 let _ = labour(role, 0, skill, hours * with, season, &mut f, &mut self.towns[town as usize].market, &mut self.rng);
                 if role == Role::Hunter {
                     self.bagged(town, hours * with, skill, &mut f);
@@ -2962,7 +2963,7 @@ impl Society {
         let far = |q: &Society, i: Id| { let a = q.whereabouts(i); (a[0] - s.x as f32).hypot(a[2] - s.z as f32) };
         // (whoever is out in the hills, or on the road, is not to be found here)
         // (nor is there anything for it in whoever has never had a weight that was their own)
-        let mut out: Vec<(f32, Id)> = self.mortals(town as usize).filter(|i| !self.live.contains(i) && self.p(*i).adult(&clock) && self.p(*i).expecting.is_none() && self.trek_of(*i).is_none() && !self.is_away(*i)).map(|i| (far(self, i), i)).filter(|q| q.0 < reach).collect();
+        let mut out: Vec<(f32, Id)> = self.mortals(town as usize).filter(|i| !self.live.contains(i) && self.p(*i).adult(&clock) && self.p(*i).expecting.is_none() && self.trek_of(*i).is_none() && !self.is_away(*i) && !self.is_minded_at_night(*i)).map(|i| (far(self, i), i)).filter(|q| q.0 < reach).collect();
         out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
         out.truncate(24);
         // (the watch counts for what it has in its hands, and for knowing what to do with it)
diff --git a/rust/crates/bloom_core/src/life/spark.rs b/rust/crates/bloom_core/src/life/spark.rs
index b948bac..c923fe1 100644
--- a/rust/crates/bloom_core/src/life/spark.rs
+++ b/rust/crates/bloom_core/src/life/spark.rs
@@ -620,7 +620,11 @@ impl Society {
     pub fn may_strike(&self, a: Id, b: Id) -> bool {
         let p = self.p(a);
         let Some(d) = p.droid.as_ref().filter(|_| b != 0 && !is_beast(b)) else { return true };
-        if p.role.law() || self.p(b).made() {
+        // (whoever goes on all fours is a guard, and yet there are those she sits down before: `wrought::beasts`)
+        if self.would_sooner_not(a, b) {
+            return false;
+        }
+        if p.role.law() || self.p(b).made() || self.is_hers_to_hold(a, b) {
             return true;
         }
         d.govern < 0.34 || p.body.wires.as_ref().is_some_and(|w| w.enough > 1.0 + 1.3 * d.govern)
diff --git a/rust/crates/bloom_core/src/life/stage.rs b/rust/crates/bloom_core/src/life/stage.rs
index 5e01315..7276fb6 100644
--- a/rust/crates/bloom_core/src/life/stage.rs
+++ b/rust/crates/bloom_core/src/life/stage.rs
@@ -774,7 +774,7 @@ impl Stage {
     }
 
     /// Take stock of who is where.
-    fn glance(&mut self) {
+    pub(super) fn glance(&mut self) {
         self.shades.clear();
         self.grid.clear();
         for a in self.live.iter().flatten() {
@@ -2040,12 +2040,13 @@ impl Stage {
         let held = self.soc.p(a.id).plight.as_ref().is_some_and(|q| q.sure > 0.45);
         let goal = self.soc.errands[a.id as usize].as_ref().map_or(Goal::Shop, |e| if held || a.bound != Bound::Free { Goal::Captive } else if there { e.goal } else { Goal::Shop });
         let goal = if self.soc.p(a.id).made() { self.really(a, goal) } else { goal };
+        let knits = self.soc.knits(a.id);
         let p = self.soc.p_mut(a.id);
         super::mind::spend(p, &ph, goal, hours);
         super::mind::famine(p, hours);
         // flesh knits by the calendar; it bleeds by the clock
         let whole = p.body.health();
-        p.body.knit((hours - secs / 3600.0).max(0.0), &ph.med);
+        p.body.knit((hours - secs / 3600.0).max(0.0) * knits, &ph.med);
         if p.fate.deathless && !p.made() {
             // (theirs comes to a point a second, and this is in it. Whoever was put together has a clock of their own for that, and one
             // that is switched off is not to come to by it)
diff --git a/rust/crates/bloom_core/src/life/wield.rs b/rust/crates/bloom_core/src/life/wield.rs
index f93296d..df9f206 100644
--- a/rust/crates/bloom_core/src/life/wield.rs
+++ b/rust/crates/bloom_core/src/life/wield.rs
@@ -10,6 +10,7 @@ use super::live::*;
 use super::person::{Id, *};
 use super::stage::*;
 use crate::anim::wield::{draw_secs, Do, Grasp, LANDS};
+use crate::droid::wrought::weapon::Hers;
 use crate::rng::Rng;
 use bloom_arms::mech::{Cue, Swing, Works};
 use bloom_arms::Weapon;
@@ -48,6 +49,10 @@ pub struct Wield {
     heard: f32,
     /// how many of `need` are in
     put: u8,
+    /// whoever has been made into it will not, just now (`wrought::trigger`); she has shut her eye; and what is to be seen of her
+    pub wont: bool,
+    pub shut: bool,
+    pub hers: Hers,
 }
 
 /// What came of a moment with a weapon.
@@ -71,6 +76,8 @@ pub enum Pull {
     Jam,
     /// in the middle of something else, or not up to speed yet
     Not,
+    /// there is somebody in it who has to agree, and does not
+    Wont,
 }
 
 /// How many shots one of whatever it is fed with is good for.
@@ -125,6 +132,7 @@ impl Wield {
     pub fn step(&mut self, dt: f32) -> Vec<Did> {
         let mut out = vec![];
         let Some(f) = self.facts() else { return out };
+        self.hers.looks(self.what, self.shut, dt);
         let was = self.t;
         self.t += dt;
         // (as long as there is no pause in it, it gives nothing back)
@@ -206,6 +214,9 @@ impl Wield {
         if f.action == Action::Spin && self.spin < 1.0 {
             return Pull::Not;
         }
+        if self.wont {
+            return Pull::Wont;
+        }
         if self.load == 0 {
             return Pull::Click;
         }
@@ -264,7 +275,7 @@ impl Wield {
 
     /// What it amounts to for whoever has to draw it.
     pub fn grasp(&self) -> Option<Grasp> {
-        Some(Grasp { piece: self.piece?, what: self.what, t: self.t, of: self.of, at: self.at, load: self.load, need: self.need, charge: self.charge, heat: self.heat, sure: self.sure, shots: self.shots, blood: self.blood, left: self.left, manner: self.manner })
+        Some(Grasp { piece: self.piece?, what: self.what, t: self.t, of: self.of, at: self.at, load: self.load, need: self.need, charge: self.charge, heat: self.heat, sure: self.sure, shots: self.shots, blood: self.blood, left: self.left, manner: self.manner, hers: self.hers })
     }
 }
 
@@ -336,6 +347,10 @@ impl Stage {
         a.wield.manner = (a.id.wrapping_mul(0x9E37_79B9) >> 24) as u8;
         a.wield.left = self.soc.p(a.id).body.arms()[1] < 0.35 && !p.class.two();
         a.wield.take(p, s.data as u16, 0.7 + 0.6 * hot);
+        // (a hand that likes whoever draws it is there by itself)
+        if self.soc.is_quick_with_it(&p, a.id) {
+            a.wield.of *= 0.5;
+        }
         a.hold = [0, s.id];
         self.events.push(Event::Sound { name: if p.class.flies() { "arm.draw" } else if p.class.base().harm == How::Edge { "arm.unsheathe" } else { "cloth" }, at: a.pos + Vec3::Y, loud: 0.5 });
     }
diff --git a/rust/crates/bloom_core/src/life/wrought/acts.rs b/rust/crates/bloom_core/src/life/wrought/acts.rs
index c1c500a..39110d7 100644
--- a/rust/crates/bloom_core/src/life/wrought/acts.rs
+++ b/rust/crates/bloom_core/src/life/wrought/acts.rs
@@ -62,9 +62,14 @@ pub struct Unsaid {
     pub(super) laid: (u32, f32),
     /// who has not gone home yet tonight (`ride`), by number; and what is about to be answered: when, who says it, to whom, what, and how loud
     pub(super) goes_home: Vec<u32>,
+    /// what those have in mind who go about on another body (`beasts`)
+    pub(super) out: FxHashMap<Id, super::beasts::Out>,
     pub(super) says: Vec<(f32, Id, Id, String, f32)>,
     /// the world's clock, the last time that anybody looked about: when it has jumped, whoever plays has had their eyes shut
     pub(super) last: f64,
+    /// what whoever has been made into a weapon has had before her (`trigger`), by number; and who has gone for whom, and when
+    pub(super) eyes: FxHashMap<u32, super::trigger::Seen>,
+    pub(super) struck: Vec<(Id, Id, f32)>,
     /// which of the eight notes of each comes next, and what is being hummed: when, by the number of what she is in, and how high
     pub(super) next: FxHashMap<u32, u8>,
     pub(super) hum: Vec<(f32, u32, i8)>,
@@ -271,8 +276,9 @@ impl Stage {
         for no in std::mem::take(&mut self.unsaid.met) { if let Some(w) = self.soc.page_mut(no) { w.sees = None } }
         let here = self.you.pos;
         // (what is in a bag is in no room)
-        let mut v: Vec<(Place, u32, u32, Vec3)> = self.soc.wrought.values().filter(|w| w.lot != 0 && (Vec3::from(w.last.0) - here).length() < 30.0)
-            .filter(|w| w.last.1 == 0 || self.how_they_have_it(w.no, w.last.1) != Kept::Away).filter_map(|w| Some((w.works, w.lot, w.no, self.where_is_it(w.no)?.0))).collect();
+        let mut v: Vec<(Place, u32, u32, Vec3)> = self.soc.wrought.values().filter(|w| w.lot != 0 && (w.ware().way == Way::Body || (Vec3::from(w.last.0) - here).length() < 30.0))
+            .filter(|w| w.ware().way == Way::Body || w.last.1 == 0 || self.how_they_have_it(w.no, w.last.1) != Kept::Away)
+            .filter_map(|w| Some((w.works, w.lot, w.no, self.where_is_it(w.no)?.0))).filter(|q| (q.3 - here).length() < 30.0).collect();
         v.sort_unstable_by_key(|q| (q.0, q.1, q.2));
         for of in v.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)).filter(|q| q.len() > 1) {
             for a in of {
diff --git a/rust/crates/bloom_core/src/life/wrought/given.rs b/rust/crates/bloom_core/src/life/wrought/given.rs
index fc6fd44..204f125 100644
--- a/rust/crates/bloom_core/src/life/wrought/given.rs
+++ b/rust/crates/bloom_core/src/life/wrought/given.rs
@@ -44,7 +44,7 @@ pub fn goes_by_itself(w: &Ware) -> bool {
 }
 /// Is there anybody yet who knows how to be that?
 pub fn can_be_had(w: &Ware) -> bool {
-    matches!(w.goes, Goes::Rolls(_))
+    matches!(w.goes, Goes::Rolls(_) | Goes::Walks(_))
 }
 
 impl Society {
@@ -67,8 +67,9 @@ impl Society {
             }
             Goes::Walks(_) => {
                 debug_assert!(way == Way::Body);
-                let q = self.p_mut(who);
-                q.follows = to;
+                // (of the house from now on, like anybody whom somebody has bought; and whoever plays has them behind them at once)
+                self.give_android(who, to);
+                self.p_mut(who).follows = if to == PLAYER { to } else { 0 };
                 self.put_android(who, Berth::Free, at.into());
                 Ok((Given::Beside, vec![]))
             }
diff --git a/rust/crates/bloom_core/src/life/wrought/mod.rs b/rust/crates/bloom_core/src/life/wrought/mod.rs
index 624a657..7cc48a6 100644
--- a/rust/crates/bloom_core/src/life/wrought/mod.rs
+++ b/rust/crates/bloom_core/src/life/wrought/mod.rs
@@ -13,6 +13,7 @@
 //! * `whereis.rs`: the look round: where every one of them is, twice a second near by and once a night everywhere;
 //! * `helps.rs`: the one door at which the rest of the world asks whether somebody has something for that;
 //! * `given.rs`: how somebody gets what is theirs, whether it can be carried or not;
+//! * `trigger.rs`: whoever has been made into a weapon, and has to agree;
 //! * `ride.rs`: whoever has been made into two wheels;
 //! * `acts.rs`: what they need, what wears them, and what each does that none before it has done;
 //! * `words.rs`: what they say.
@@ -33,11 +34,15 @@ use serde::{Deserialize, Serialize};
 use wares::{scales, ware, Goes, Ware, Way};
 
 pub mod acts;
+pub(in crate::life) mod beasts;
+#[cfg(test)]
+mod walked;
 pub mod uses;
 pub mod tune;
 pub mod good;
 pub mod helps;
 pub mod given;
+pub mod trigger;
 pub mod ride;
 pub mod wares;
 pub mod whereis;
@@ -48,6 +53,8 @@ mod tests;
 mod tried;
 #[cfg(test)]
 mod ridden;
+#[cfg(test)]
+mod aimed;
 
 /// A house, or any place with a door: which town, and which lot in it.
 pub type Place = (u16, u16);
@@ -133,6 +140,9 @@ pub struct Wrought {
     pub set: u8,
     pub uses: u32,
     pub mended: u8,
+    /// of whoever dresses wounds: on which day it was last, and how many there were of them
+    #[serde(skip_serializing_if = "nobody_yet")]
+    pub today: (i32, u8),
     /// when it was last oiled, when anybody last had a word for whoever is in it, and until when they say nothing of their own accord
     pub oil: f64,
     pub spoken: f64,
@@ -152,6 +162,9 @@ pub struct Wrought {
     #[serde(skip)]
     pub sees: Option<[f32; 3]>,
 }
+fn nobody_yet(v: &(i32, u8)) -> bool {
+    v.1 == 0
+}
 fn nought(v: &u8) -> bool {
     *v == 0
 }
@@ -309,7 +322,7 @@ impl Society {
             no, kind: w.id.into(), works: m.works, lot: m.lot, of: m.of, who: m.who, by: m.by, to: m.to, made: now, grade, times: m.times, asked: if m.off { Asked::Nobody } else { m.asked },
             head: head.map(|l| if w.way == Way::Awake { Limb { soul: 0, ..l } } else { l }), parts: m.parts.iter().take(5).copied().collect(), pose: pose_of(w.id), cloth: m.cloth, hair, iris,
             plate: m.plate.chars().filter(|c| !c.is_control()).take(PLATE).collect(), keeps: m.keeps, beads: if w.awake() { (1 << BEADS) - 1 } else { 0 }, feels, notes: r.next_u64() as u32,
-            opens: m.opens, barred: vec![], lets: vec![], points: m.points, bench: vec![], free: m.free, steel: self.is_the_black_house(m.works), set: if w.id == "brolly" { 0 } else { 2 }, uses: 0, mended: 0, oil: now, spoken: now, hush: 0.0,
+            opens: m.opens, barred: vec![], lets: vec![], points: m.points, bench: vec![], free: m.free, steel: self.is_the_black_house(m.works), set: match w.id { "brolly" | "burden" => 0, "post" => r.below(crate::droid::wrought::POSTS.len()) as u8, _ => 2 }, uses: 0, mended: 0, today: (0, 0), oil: now, spoken: now, hush: 0.0,
             // (nobody has had it in their hands yet)
             last: (if of != 0 { self.whereabouts(of) } else { [0.0; 3] }, 0), fond: 0.0, missed: 0, tells: None, sees: None,
         };
@@ -329,7 +342,8 @@ impl Society {
         let homes = [q.home, q.post].into_iter().flatten().map(|h| (h.town, h.lot)).collect::<std::collections::BTreeSet<_>>();
         let parts = taken_for(w, d);
         // (whoever never had any arms is given two by the house, where it does not have to be their own hand that does it)
-        let parts = if w.id == "roadster" && parts.is_empty() { two_arms([Seat::ArmL, Seat::ArmR].map(|s| Limb { seat: s, grade: 3, ..d.head }).to_vec()) } else { parts };
+        let mut parts = parts;
+        if matches!(w.id, "roadster" | "burden" | "orderly" | "journeyman") && !parts.iter().any(|l| l.seat.arm()) { parts.extend(two_arms([Seat::ArmL, Seat::ArmR].map(|s| Limb { seat: s, grade: 3, ..d.head }).to_vec())) }
         let m = Making {
             kind: w.id, of: id, who: if w.awake() { id } else { 0 }, by: d.owner, to, asked: if w.awake() { Asked::You } else { Asked::Nobody }, head: Some(d.head), parts: parts.clone(), fear: 0.4, cloth: coat,
             plate: q.given.clone(), keeps: true, opens: if w.does.contains(&wares::Does::Open) { homes.into_iter().collect() } else { vec![] }, points: if w.id == "lodestar" { d.owner } else { 0 }, ..Making::default()
@@ -388,10 +402,13 @@ impl Society {
         if way != Way::Body {
             (d.torso, d.limbs, d.own) = (None, [None; 4], [0.0; 5]);
             d.berth = Berth::Wrought(no);
+        } else {
+            d.berth = Berth::Free;
         }
         (d.on, d.boot, d.charge, d.pressed) = (!dark, 0.0, 1.0, None);
         d.remember(Past { when: now, what: Change::Wrought, seat: None, limb: None, by: to });
         q.refitted();
+        if way == Way::Body { self.is_put_on_another_body(id, no) }
         self.noted(id);
     }
     /// The colours of somebody's hair and eyes, as whoever draws them has them.
@@ -493,7 +510,7 @@ fn made_up(w: &'static Ware, print: u32, worn: u8) -> Option<Drawn> {
     let (hair, iris) = crate::droid::wrought::hair_and_eyes(&head, &crate::droid::code::Cast::plain());
     let packed = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
     let parts = if w.id == "roadster" { two_arms(parts) } else { parts };
-    Some(Drawn { kind: w.id, shape: 0, parts, head: Some(head), pose: pose_of(w.id), hair: packed(hair), iris: packed(iris), no: 0, plate: head.model().name.split(' ').next_back().unwrap_or("").to_string(), awake: w.way == Way::Awake, set: if w.id == "brolly" { 0 } else { 2 }, ..Drawn::default() })
+    Some(Drawn { kind: w.id, shape: if w.id == "post" { print as u8 } else { 0 }, parts, head: Some(head), pose: pose_of(w.id), hair: packed(hair), iris: packed(iris), no: 0, plate: head.model().name.split(' ').next_back().unwrap_or("").to_string(), awake: w.way == Way::Awake, set: if matches!(w.id, "brolly" | "burden") { 0 } else { 2 }, ..Drawn::default() })
 }
 
 /// Whoever never had any arms of their own is given two by the house, out of what lies there; and they do not match.
@@ -522,14 +539,14 @@ impl Wrought {
         let mut feels = [0i8; 11];
         for (a, b) in feels.iter_mut().zip(&self.feels) { *a = *b }
         Drawn {
-            kind: self.ware().id, shape: 0, parts: self.parts.clone(), head: self.head, pose: self.pose, cloth: self.cloth, hair: self.hair, iris: self.iris, feels, beads: self.beads, no: self.no, plate: self.plate.clone(), mended: self.mended, set: self.set,
+            kind: self.ware().id, shape: if self.kind == "post" { self.set } else { 0 }, parts: self.parts.clone(), head: self.head, pose: self.pose, cloth: self.cloth, hair: self.hair, iris: self.iris, feels, beads: self.beads, no: self.no, plate: self.plate.clone(), mended: self.mended, set: self.set,
             steel: self.steel, awake: self.who != 0, step,
         }
     }
     /// Whoever draws weapons knows nothing of pages: they are told what is to be seen of whoever it was.
     pub fn tells_the_gunsmith(&self) {
         if matches!(self.ware().goes, Goes::Arm(_)) {
-            if let Some(o) = crate::droid::of::of_drawn(&self.drawn(crate::droid::wrought::WHOLE), self.grade) { bloom_arms::of::tell(self.no, o) }
+            trigger::is_to_be_seen(self);
         }
     }
     /// What it is carried as.
@@ -553,7 +570,11 @@ fn carried(w: &'static Ware, print: u32, grade: u8, shape: u8, no: u32, plate: O
                 Stack::garment(Garment { seed: print, wrought: no, ..g })
             }).collect()
         }
-        Goes::Arm(v) => vec![Stack::armed(Piece::great(v[(own as usize).min(v.len() - 1)], own == crate::droid::Class::Labor, s.arm, print, no))],
+        Goes::Arm(v) => {
+            use crate::droid::Class;
+            trigger::gunsmiths_know();
+            vec![Stack::armed(Piece::great_of(v[(own as usize).min(v.len() - 1)], own == Class::Labor, own == Class::Nandroid && w.id == "sidearm", s.arm, print, no))]
+        }
         Goes::Stands(_) => w.items().first().map(|k| Stack { q: s.q, make: Some([0, 3, no]), text: plate, ..Stack::new(*k, 1) }).into_iter().collect(),
         Goes::Walks(_) | Goes::Rolls(_) => vec![],
     }
diff --git a/rust/crates/bloom_core/src/life/wrought/ride.rs b/rust/crates/bloom_core/src/life/wrought/ride.rs
index 6f2af1d..2d39353 100644
--- a/rust/crates/bloom_core/src/life/wrought/ride.rs
+++ b/rust/crates/bloom_core/src/life/wrought/ride.rs
@@ -429,7 +429,10 @@ impl Stage {
         let now = self.time;
         while let Some(i) = self.unsaid.says.iter().position(|s| s.0 <= now) {
             let (_, who, to, text, loud) = self.unsaid.says.swap_remove(i);
-            if self.soc.p(who).body.conscious() { self.she_says(who, to, text, loud) }
+            if !self.soc.p(who).body.conscious() { continue }
+            // (whoever is in something that is carried is nowhere to be seen, and is heard all the same)
+            let inside = self.soc.p(who).droid.as_deref().and_then(|d| if let Berth::Wrought(no) = d.berth { Some(no) } else { None });
+            match inside.and_then(|no| self.where_is_it(no)) { Some((at, by)) => self.is_heard(who, by, at, text, loud), None => self.she_says(who, to, text, loud) }
         }
     }
 }
diff --git a/rust/crates/bloom_core/src/life/wrought/whereis.rs b/rust/crates/bloom_core/src/life/wrought/whereis.rs
index fc41558..57c7890 100644
--- a/rust/crates/bloom_core/src/life/wrought/whereis.rs
+++ b/rust/crates/bloom_core/src/life/wrought/whereis.rs
@@ -364,6 +364,7 @@ impl Stage {
         }
         self.a_night_with_a_needle();
         self.they_go_home();
+        self.soc.they_go_through_their_houses();
         self.soc.locks_are_changed();
         let closed = self.soc.nobody_is_in_two();
         let now = self.soc.clock.t;
@@ -457,6 +458,7 @@ impl Stage {
         self.it_is_answered();
         if slept || turn % 20 == 7 { self.they_slip_away(slept) }
         if turn % 10 == 9 { self.she_stands_at_the_door() }
+        if turn % 10 == 4 { self.they_go_about() }
         if turn % 200 == 111 { self.soc.they_fetch_theirs() }
         let mut seen: Vec<(Found, Id)> = vec![];
         let mut young: Vec<Id> = vec![];
@@ -498,6 +500,10 @@ impl Stage {
     pub fn where_is_it(&self, no: u32) -> Option<(Vec3, Id)> {
         let w = self.soc.page(no)?;
         let by = w.last.1;
+        // (whoever goes about by herself is where she is, and not where whoever has her papers is)
+        if w.who != 0 && w.ware().way == Way::Body && self.soc.p(w.who).alive() {
+            return Some((self.get(w.who).map_or_else(|| Vec3::from(self.soc.whereabouts(w.who)), |a| a.pos), by));
+        }
         let at = if by == PLAYER { self.you.pos } else if let Some(a) = self.get(by) { a.pos } else { Vec3::from(self.soc.where_it_was_last(no)?) };
         Some((at, by))
     }
diff --git a/rust/crates/bloom_core/src/life/wrought/words.rs b/rust/crates/bloom_core/src/life/wrought/words.rs
index bc12919..beea26f 100644
--- a/rust/crates/bloom_core/src/life/wrought/words.rs
+++ b/rust/crates/bloom_core/src/life/wrought/words.rs
@@ -24,6 +24,11 @@ fn of_the_five(kind: &str) -> [When; 5] {
         "valuer" => [Never, Never, Never, Never, Any],
         "sidearm" => [Never, Any, Never, Never, Never],
         "longeye" => [Never, Never, Never, Never, Any],
+        "hound" => [Any, Never, Never, Never, Indoors],
+        "burden" => [Never, Never, Never, Walks, Any],
+        "scout" => [Never, Out, Never, Never, Out],
+        "orderly" => [Never, Never, Never, Never, Any],
+        "post" => [Any, Any, Any, Out, Any],
         _ => [Any; 5],
     }
 }
diff --git a/rust/crates/bloom_core/src/save.rs b/rust/crates/bloom_core/src/save.rs
index e267837..f98896a 100644
--- a/rust/crates/bloom_core/src/save.rs
+++ b/rust/crates/bloom_core/src/save.rs
@@ -795,6 +795,7 @@ impl Keeper {
         st.soc.next_wrought = b.next_wrought;
         // (numbers are only good for one world)
         bloom_arms::of::forget();
+        crate::life::wrought::trigger::forget();
         st.soc.wrought.values().for_each(|w| w.tells_the_gunsmith());
         if !b.armed {
             // a world from before any two swords were different
diff --git a/rust/crates/bloom_godot/src/arms.rs b/rust/crates/bloom_godot/src/arms.rs
index 945fbc1..1a4532e 100644
--- a/rust/crates/bloom_godot/src/arms.rs
+++ b/rust/crates/bloom_godot/src/arms.rs
@@ -303,7 +303,7 @@ impl Arm {
         conv::layers(node, layer);
         node.set_instance_shader_parameter("cell_light", &light.to_variant());
         let live = if s.load > 0 || f.weapon.load == 0 { 0.35 } else { 0.0 };
-        node.set_instance_shader_parameter("pulse", &Vector4::new((live + s.charge * 1.6).min(2.0), s.heat, 1.0, 1.2 + s.charge * 7.0).to_variant());
+        node.set_instance_shader_parameter("pulse", &Vector4::new((live + s.charge * 1.6).min(2.0), s.heat, 1.0, 1.2 + s.charge * 7.0 + s.hers.fear * 4.0).to_variant());
         node.set_instance_shader_parameter("soil", &Vector4::new(s.blood, s.heat.min(1.0), 0.0, (s.piece.seed % 97) as f32 / 97.0).to_variant());
         let mag = match s.mag {
             Kept::In => None,
diff --git a/rust/crates/bloom_godot/src/gard.rs b/rust/crates/bloom_godot/src/gard.rs
index 333d7c9..ca34e50 100644
--- a/rust/crates/bloom_godot/src/gard.rs
+++ b/rust/crates/bloom_godot/src/gard.rs
@@ -102,6 +102,8 @@ fn step_text(s: &Step, st: &bloom_core::life::stage::Stage) -> String {
             Order::Fetch(o) if o == w => format!("ask {} to come home", who(w)),
             Order::Fetch(o) => format!("send {} for {}", who(w), who(o)),
             Order::NotIn => format!("tell {} to say that there is nobody in", who(w)),
+            Order::Look => format!("say to {} what there is to be seen from up there", who(w)),
+            Order::Seek(o) => format!("find {}", who(o)),
         } },
         Step::Ask { what, .. } => match *what { "choose" => "have them come forward, one after another".into(), "wake" => "wake whoever is in there".into(), "answer" => "ring, and say who is there".into(), "way" => "ask the way".into(), w => format!("ask whoever is in there: {w}") },
         Step::Pay { price, .. } => format!("pay at the till, {price:.0}"),
diff --git a/rust/crates/bloom_godot/src/goods.rs b/rust/crates/bloom_godot/src/goods.rs
index d8a42ed..d6b6105 100644
--- a/rust/crates/bloom_godot/src/goods.rs
+++ b/rust/crates/bloom_godot/src/goods.rs
@@ -146,7 +146,13 @@ pub type Worn = Vec<Arc<Drawn>>;
 /// All of it that somebody has on them, and not taken off for the bath.
 pub fn worn_by(soc: &Society, who: Id) -> Worn {
     let w = &soc.p(who).wear;
-    w.items.iter().filter(|g| g.wrought != 0 && !w.off.contains(&g.slot())).flat_map(|g| wrought::worn_pieces(g, soc.page(g.wrought))).filter_map(|d| seen(note(&d))).collect()
+    w.items.iter().filter(|g| g.wrought != 0 && !w.off.contains(&g.slot())).flat_map(|g| wrought::worn_pieces(g, soc.page(g.wrought))).filter_map(|d| seen(note(&d)))
+        // (and what is their own, on somebody who goes about on another body: a back, two hands on two lids)
+        .chain(soc.hers_on_it(who).iter().filter_map(|d| seen(note(d)))).collect()
+}
+/// What pointing would do just now, in words for the key; empty, if there is nobody by one who would know what is meant.
+pub fn to_point(st: &Stage) -> String {
+    st.could_point().map_or(String::new(), |(id, shown)| { let n = &st.soc.p(id).given; if shown { format!("hold it out to {n}") } else { format!("point, and {n} goes to look") } })
 }
 /// Hang it on them: every piece by the joint it goes with, as soon as it has been drawn. (Under it is only leather.)
 pub fn wear(bits: &mut Vec<Bit>, on: &mut Gd<Node3D>, v: &[Arc<Drawn>], a: &Animator, light: &Lit, inset: Vector2, layer: u32) {
@@ -285,6 +291,11 @@ impl BloomWorld {
         let Some(d) = wrought::looks_like(w, print, grade, 0).and_then(|s| wrought::drawn(&s, None)) else { return 0 };
         note(&Drawn { shape: number(&o, "shape", d.shape as i64) as u8, set: number(&o, "set", d.set as i64) as u8, step: number(&o, "step", d.step as i64) as u8, no: number(&o, "no", 1000 + seed as i64) as u32, steel: number(&o, "steel", 0) > 0, ..d })
     }
+    /// The player points, or holds out what is in their hand, to whoever goes about with them on another body. What there is to say to that.
+    #[func]
+    fn point_at(&self) -> GString {
+        GString::from(&self.stage(|st| st.points()).flatten().unwrap_or_default())
+    }
     /// The same at once and in the round, for the studio: `mesh`, `grip`, `lamp`, and the box it fills.
     #[func]
     fn good_model(look: i64) -> VarDictionary {
@@ -362,6 +373,34 @@ impl BloomWorld {
     }
 }
 
+#[godot_api(secondary)]
+impl BloomWorld {
+    /// For pictures, and for trying things out: one of those who go about by themselves, as `good_roll` has it, stands there, turned that way, and is the player's. With `door` she is where she is found in the
+    /// morning: beside the door of whoever lives nearest to the player, as if they had signed for her. Where she is (`at`, `yaw`, `no`), and whose door that is (`who`, `out`).
+    #[func]
+    fn show_goer(&self, o: VarDictionary, at: Vector3, yaw: f32) -> VarDictionary {
+        let Some((w, of, grade)) = order(&o) else { return VarDictionary::new() };
+        let (door, here) = (number(&o, "door", 0) > 0, self.play.pos);
+        self.stage(|st| {
+            let no = match st.soc.one_for_nothing(w.id, of, grade, PLAYER) { Ok(n) => n, Err(e) => { godot_print!("{e}"); return VarDictionary::new() } };
+            let (mut to, mut turn, mut by) = (conv::g3(at), yaw, 0);
+            if door {
+                let near = |i: &Id| { let h = st.soc.p(*i).home?; Some(((Vec3::from(st.soc.entry((h.town, h.lot))) - here).length(), *i)) };
+                let v: Vec<Id> = st.soc.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.home.is_some() && !st.soc.too_young(p.id)).map(|p| p.id).collect();
+                by = v.iter().filter_map(near).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(0, |q| q.1);
+                if let Some(p) = st.soc.page_mut(no) { p.by = by }
+                if let Some((p, y)) = st.soc.where_she_leans(no) { (to, turn) = (p, y) }
+            }
+            if let Err(e) = st.is_given(no, 0, PLAYER, to, turn) { godot_print!("{e}") }
+            if let Some(who) = st.soc.soul_of(no) { st.soc.wake(who, PLAYER); }
+            if let Some(p) = st.soc.page_mut(no) { p.set = number(&o, "set", p.set as i64) as u8 }
+            let out = if by == 0 { to } else { let h = st.soc.p(by).home.expect("a house"); Vec3::from(st.soc.entry((h.town, h.lot))) };
+            vdict! { "no" => no as i64, "id" => st.soc.soul_of(no).unwrap_or(0) as i64, "at" => conv::v3(to), "yaw" => turn, "who" => st.soc.p(by).given.as_str(), "out" => conv::v3(out) }
+        })
+        .unwrap_or_default()
+    }
+}
+
 /// A plain one, for whoever only knows the sort.
 pub fn plain(id: u16) -> Option<Drawn> {
     is_one(id).then(|| wrought::drawn(&Stack::new(id, 1), None)).flatten()
diff --git a/rust/crates/bloom_godot/src/play.rs b/rust/crates/bloom_godot/src/play.rs
index 6174eb6..e6f08c5 100644
--- a/rust/crates/bloom_godot/src/play.rs
+++ b/rust/crates/bloom_godot/src/play.rs
@@ -2228,7 +2228,7 @@ impl BloomWorld {
             "needs" => &needs, "belt" => &belt, "slot" => self.play.slot as i64, "coins" => p.coins, "blood" => b.blood, "pain" => b.pain, "wits" => b.wits, "wind" => b.wind, "shock" => b.shock, "drunk" => b.drunk, "heat" => b.heat,
             "ill" => b.ill, "toxin" => b.toxin, "nausea" => b.nausea, "bleeding" => b.bleeding(), "harm" => &b.harm().iter().map(|v| v.to_variant()).collect::<VarArray>(), "alive" => p.alive(), "awake" => b.conscious(), "eyes" => Vector2::new(b.eyes()[1], b.eyes()[0]), "wanted" => st.bounty(), "illness" => b.illness.as_str(), "feels" => st.keep.feels, "mood" => p.mood.top().0,
             "date" => st.soc.clock.date().as_str(), "t" => st.soc.clock.t, "time" => st.soc.clock.clock().as_str(), "hour" => st.soc.clock.hour(), "season" => st.soc.clock.season(), "town" => town, "ward" => ward.map_or("", |w| w.name.as_str()), "ward_is" => ward.map_or("", |w| w.kind.says()), "street" => street, "dress" => &vdict! { "shame" => st.yours.sits.shame, "cold" => st.yours.sits.cold, "pride" => st.yours.sits.pride, "eyes" => st.yours.eyes as i64, "wet" => p.soaked, "in" => bloom_core::life::attire::in_words(&st.yours.worn) }, "alarm" => alarm, "foes" => foes as i64, "seen" => seen, "lit" => sim.you.lock().lit, "crouch" => self.play.crouch,
-            "name" => p.given.as_str(), "form" => FORMS[self.play.form as usize], "cause" => p.cause.as_str(), "creative" => st.creative, "god" => st.god, "health" => (b.health() * 0.01).clamp(0.0, 1.0), "chain" => self.grip.holds().map_or(String::new(), |i| st.soc.p(i).given.clone()).as_str(), "kept" => st.canister.len() as i64,
+            "points" => crate::goods::to_point(&st).as_str(), "name" => p.given.as_str(), "form" => FORMS[self.play.form as usize], "cause" => p.cause.as_str(), "creative" => st.creative, "god" => st.god, "health" => (b.health() * 0.01).clamp(0.0, 1.0), "chain" => self.grip.holds().map_or(String::new(), |i| st.soc.p(i).given.clone()).as_str(), "kept" => st.canister.len() as i64,
         }
     }
     #[func]
diff --git a/rust/crates/bloom_godot/src/sim.rs b/rust/crates/bloom_godot/src/sim.rs
index 29291e4..ba8da84 100644
--- a/rust/crates/bloom_godot/src/sim.rs
+++ b/rust/crates/bloom_godot/src/sim.rs
@@ -199,7 +199,7 @@ impl Sim {
             .collect();
         // (and which lantern, which brolly: that very one)
         let goods = v.iter().filter(|p| p.hold.iter().any(|h| crate::goods::maybe(*h))).map(|p| (p.id, p.hold.map(|h| crate::goods::in_hand_of(&st.soc, p.id, h)))).collect();
-        let plates = v.iter().map(|p| p.id).chain([bloom_core::life::person::PLAYER]).filter(|i| st.soc.p(*i).wear.items.iter().any(|g| g.wrought != 0)).map(|i| (i, crate::goods::worn_by(&st.soc, i))).collect();
+        let plates = v.iter().map(|p| p.id).chain([bloom_core::life::person::PLAYER]).filter(|i| st.soc.p(*i).wear.items.iter().any(|g| g.wrought != 0) || st.soc.on_another_body(*i).is_some()).map(|i| (i, crate::goods::worn_by(&st.soc, i))).collect();
         let lamps = crate::goods::lamps(st);
         let near = st.soc.fleet.near.clone();
         let mut wheels = vec![];
diff --git a/rust/crates/bloom_godot/src/trigger.rs b/rust/crates/bloom_godot/src/trigger.rs
index 613f0d6..9601974 100644
--- a/rust/crates/bloom_godot/src/trigger.rs
+++ b/rust/crates/bloom_godot/src/trigger.rs
@@ -13,6 +13,7 @@ use bloom_core::life::item::*;
 use bloom_core::life::person::PLAYER;
 use bloom_core::life::stage::{Event, Stage};
 use bloom_core::life::wield::{Did, Pull, Wield};
+use bloom_core::life::wrought::trigger::{Before, Why, Would};
 use bloom_core::rng::Rng;
 use bloom_core::world::props::Use;
 use glam::Vec3;
@@ -26,6 +27,9 @@ enum Owed {
     Shot { from: Vec3, look: Vec3, spread: f32, hot: f32, charge: f32, arm: Arm },
     Blow { s: Swing, charge: f32, arm: Arm },
     In(u8),
+    /// whoever has been made into it has said no, or her hand has closed
+    Wont(Before),
+    Went(Before),
 }
 
 pub struct Trigger {
@@ -55,10 +59,15 @@ pub struct Trigger {
     /// what has happened since the last frame, for the screen
     flashes: u32,
     ammo: u32,
+    /// what whoever has been made into it makes of whoever stands before the barrel, and when she was asked last
+    her: Option<Before>,
+    asked: f32,
+    /// after a shot the glass mists over, from the inside: 1 .. 0
+    mist: f32,
 }
 impl Default for Trigger {
     fn default() -> Self {
-        Trigger { wield: Wield::default(), stack: None, owed: vec![], held: 0.0, spent: false, early: 0.0, idle: 0.0, rng: Rng::new(0x7216), sight: 0.0, look: Vec3::NEG_Z, turn: [0.0; 2], know: 1.0, climb: [0.0; 2], nudge: false, worked: 0.0, flashes: 0, ammo: 0 }
+        Trigger { wield: Wield::default(), stack: None, owed: vec![], held: 0.0, spent: false, early: 0.0, idle: 0.0, rng: Rng::new(0x7216), sight: 0.0, look: Vec3::NEG_Z, turn: [0.0; 2], know: 1.0, climb: [0.0; 2], nudge: false, worked: 0.0, flashes: 0, ammo: 0, her: None, asked: 0.0, mist: 0.0 }
     }
 }
 
@@ -85,6 +94,10 @@ impl Trigger {
                 let f = p.facts();
                 self.know = st.soc.p(PLAYER).know(&f);
                 self.wield.take(p, s.data as u16, 1.7);
+                // (a hand that likes whoever draws it is there by itself)
+                if st.soc.is_quick_with_it(&p, PLAYER) {
+                    self.wield.of *= 0.5;
+                }
                 (self.held, self.spent, self.early, self.idle) = (0.0, true, 0.0, 0.0);
                 if self.know < 0.3 && st.soc.p(PLAYER).lore.hand(p.class) < 0.05 {
                     st.me().lore.learn(&p, 0.08);
@@ -97,6 +110,21 @@ impl Trigger {
         }
         self.stack = s;
         self.wield.left = st.soc.p(PLAYER).body.arms()[1] < 0.2 && self.wield.piece.is_some_and(|p| !p.class.two());
+        // ---- whoever has been made into it is asked beforehand, ten times a second, so that whoever pulls need not wait for the answer
+        let mine = self.wield.piece.filter(|p| st.soc.has_to_agree(p));
+        if mine.is_none() || self.her.is_some_and(|h| mine.is_some_and(|p| p.wrought != h.no)) {
+            self.her = None;
+        }
+        if let Some(p) = mine.filter(|_| self.her.is_none() || st.time - self.asked >= 0.1 || st.time < self.asked) {
+            let (eye, look) = (st.you.eye, st.you.look);
+            self.her = st.before_the_barrel(&p, PLAYER, eye, look, self.sight > 0.5);
+            self.asked = st.time;
+            // (now and then she does not wait to be asked)
+            if self.her.is_some_and(|h| h.herself) && self.wield.ready() {
+                self.nudge = true;
+            }
+        }
+        self.wield.is_told(self.her.as_ref());
     }
 
     /// Everything that is owed to the simulation, now that it is listening. Says what came of it if a thing was struck.
@@ -113,6 +141,8 @@ impl Trigger {
                 }
                 Owed::Blow { s, charge, arm } => then = self.lands(st, s, charge, &arm, eye, look),
                 Owed::In(n) => st.feed_in(PLAYER, &mut self.wield, n),
+                Owed::Wont(b) => st.she_refuses(&b, PLAYER),
+                Owed::Went(b) => st.it_has_gone_off(&b, PLAYER),
             }
             // whatever is in it is written on it, so that it is still in it when it changes hands
             if let Some(s) = st.me().bag.slots.get_mut(slot).and_then(|s| s.as_mut()).filter(|s| s.arms() == self.wield.piece) {
@@ -211,6 +241,11 @@ impl Trigger {
         let sights = alt && gun && !self.wield.busy();
         self.sight += ((sights || alt && gun && matches!(self.wield.what, Do::Fire)) as u8 as f32 - self.sight) * (1.0 - (-dt * if arm.brawn > 0.4 { 8.0 } else { 13.0 }).exp());
         self.wield.sure = (0.45 + 0.35 * skill[0] + 0.2 * self.know - 0.05 * speed).clamp(0.05, 1.0);
+        if let Some(h) = self.her {
+            // (she holds her breath with one)
+            self.wield.sure = 1.0 - (1.0 - self.wield.sure) * h.sway;
+        }
+        self.mist = (self.mist - dt * 0.42).max(0.0);
         self.wield.at = Some(eye + look * 24.0);
         if load && gun | hums {
             if self.wield.jammed {
@@ -364,12 +399,19 @@ impl Trigger {
                 let bow = self.wield.facts().is_some_and(|f| f.action == Action::Draw);
                 let aimed = self.sight;
                 let true_ = arm.has(Trick::True) && self.wield.heat < 0.12;
-                let spread = if true_ { -arm.spread } else { arm.spread * (0.5 - 0.9 * aimed) + speed.min(5.0) * 0.5 + 3.0 * (1.0 - skill) * (1.0 - 0.6 * aimed) + self.wield.heat * 2.2 };
+                // (whose hand that is says how far it shakes with one's own)
+                let (shaky, sway) = self.her.map_or((1.0, 1.0), |h| (h.shaky, h.sway));
+                let arm = &Arm { spread: arm.spread * shaky, ..*arm };
+                let spread = if true_ { -arm.spread } else { arm.spread * (0.5 - 0.9 * aimed) + (speed.min(5.0) * 0.5 + 3.0 * (1.0 - skill) * (1.0 - 0.6 * aimed)) * sway + self.wield.heat * 2.2 };
                 let from = eye + look * 0.35 - Vec3::Y * 0.05;
                 let hot = if arm.has(Trick::Heat) { 1.0 + 0.5 * self.wield.heat } else { 1.0 };
                 let (hot, c) = if bow { (0.35 + 0.65 * charge, 0.0) } else { (hot, charge) };
                 let arm = if bow { Arm { speed: arm.speed * (0.45 + 0.55 * charge), ..*arm } } else { *arm };
                 self.owed.push(Owed::Shot { from, look, spread, hot, charge: c, arm });
+                if let Some(h) = self.her {
+                    self.owed.push(Owed::Went(h));
+                    self.mist = 1.0;
+                }
                 self.wield.charge = 0.0;
                 self.flashes += 1;
                 let up = (0.010 + 0.055 * arm.kick) * (1.0 - 0.25 * alt as u8 as f32) * (1.0 + 0.5 * charge);
@@ -387,6 +429,11 @@ impl Trigger {
                 out.push(Event::Worked { by: PLAYER, cue: Cue::Latch, at: eye });
             }
             Pull::Not => return false,
+            Pull::Wont => {
+                // nothing closes. One feels it in the wrist
+                self.climb[0] -= 0.006;
+                self.owed.extend(self.her.map(Owed::Wont));
+            }
         }
         true
     }
@@ -419,6 +466,12 @@ impl BloomWorld {
         if let Some(p) = t.wield.piece {
             d.set("weapon", &crate::arms::brief(&p));
         }
+        // what whoever has been made into it would say: 0 yes; 1 there is nobody awake in it, 2 a child, 3 somebody she likes, 4 somebody who was born, 5 not before she has said who that is
+        if let Some(h) = t.her {
+            let no = match h.would { Would::Yes => 0, Would::No(Why::Dark) => 1, Would::No(Why::Child) => 2, Would::No(Why::Fond) => 3, Would::No(Why::Born) => 4, Would::No(Why::Named) => 5 };
+            d.set("wont", no);
+            d.set("mist", t.mist);
+        }
         // (cups go to pieces under a sword as well, and one is told so)
         let then = self.then(then);
         if !then.is_empty() {
