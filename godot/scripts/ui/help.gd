extends Screen
## The handbook: how one begins, what everything on the screen is, how people are, what a body
## wants, what there is out there, and every key as it is bound just now. What stands here is so:
## whoever changes one of these things in the game changes the line about it as well.

## Each page: what it is called, its picture, and what is on it. A line is [picture, heading,
## text]; {command} in a text is the key for it. A page holds seven cards of two lines each, or
## eight if some of them need only one.
const PAGES := [
	["First steps", "toolbox", [
		["suit", "You are somebody", "Nobody has sent you, and nobody is waiting for you. The people here have homes, trades and opinions, and get on with their day whether you look or not. They remember what you do."],
		["lens", "Look at a thing", "What can be used gets corners of light when you look at it, and a strip at the top says what the keys do: {use} is for the first thing, {other} for the second, Shift and {other} for a third. What gets no corners is only a block."],
		["food", "Eat, drink, sleep", "Take food in your hand and press {alt}. There are wells and glasses to drink from, beds to sleep in, baths and basins to wash at, and a privy for the rest."],
		["bricks", "Take apart and build", "With a tool or nothing in your hand, hold {attack} to break a block, and walk over what is left of it to pick it up. Press {alt} to put one down; {shape} changes its shape, {turn} turns it."],
		["plans", "Make things", "{bag} opens your bag. The list at its right says what you can make by hand, and what is red is missing. Everything else is made at a bench, such as an oven or a forge: press {use} at one."],
		["coin", "Earn a living", "Notice boards pay for errands. People buy what you have made or found: press TRADE. Ask a shopkeeper for work, be there by day, and you are paid by the hour. A bench of your own in a room with a roof and a door is a business."],
		["tick", "Nothing is lost", "The world saves itself every five minutes, when you arrive somewhere by the map, and when you leave. {menu} and Save game does it at once."],
	]],
	["On the screen", "focus", [
		["pain", "The left console", "Green is how whole you are, red how much blood is in you, amber your breath. The test tube shows and hides what your body wants ({vitals}). The jar is your money: press it for prices."],
		["figure", "LIVE, {admin}, {creative}", "Your own eyes; the overseer's view, from above, where you can build, move people about and change the hour; and creative mode, where nothing runs down and nothing harms you."],
		["box", "The belt", "Nine places: {slot1} to {slot9}, or the wheel. {drop} throws away what is in your hand, one at a time. The screen at the right says what it is, how many there are, and what is left in a gun."],
		["pda", "The right console", "People you know ({people}), the handset if you have one ({phone}), and your bag ({bag}). In creative mode {capsule} is for capsules instead."],
		["news", "The lines at the left", "What has just happened. A newspaper is news, a parcel something you are given, a pistol a blow, an eye what nobody can explain, a triangle what went wrong. Below them is what people say."],
		["aimless", "Compass and small map", "Both show home, work and whoever you keep in your thoughts. The dots are people: green you know, red are after you. The plates below say where you are and what they call you there."],
		["lens", "The pointer", "Hold {pointer} and the pointer is free: the keys at the edges can be pressed, and everything there says what it is. With a window open it is free anyway."],
		["cube", "Everything there is", "In creative mode ({creative}) your bag has all of it, sorted. Press a thing for a stack, or drag it where you want it. A folded corner means there is more behind it."],
	]],
	["People", "company", [
		["talk", "Talk", "Press {use} at somebody, and the world waits while you talk. Press what you want to say, or type it in your own words. A number beside it is your chance that it works."],
		["company", "Say something in passing", "{say} opens a line to write on. Whoever is in front of you hears it, and answers while life goes on."],
		["palm", "What you can do", "Beside the talk: trade, give them what you hold, hug, tend a wound, and more. What is dark cannot be done with them just now, and says why."],
		["purpose", "Company", "Whoever likes you may come along if you ask them to join you. They keep up with you, also on a journey, and those who can fight take your side. {party} lists them, and sends them home."],
		["wanted", "What you do", "Whoever saw it knows it. If one of them tells the watch, there is a bounty on you, and a guard who takes you by the arm takes it from your purse, and what is missing in hours behind bars. You can try to talk them round. It fades a little every night."],
		["box", "What is not yours", "Where {use} says steal, the thing is somebody's. If nobody sees you take it, nobody knows."],
		["alarm", "The bell", "People ring it when they have seen machines: get indoors. You can ring one too, and the whole town hears it."],
		["lens", "Look into somebody", "{inspect} opens what there is to know about whoever is in front of you: what they carry, need, feel and remember."],
	]],
	["The body", "anatomy", [
		["energy2", "What it wants", "The cards over the left console: amber is running low, red is trouble, and the small arrow says which way it is going. With nothing left in you, hunger costs you blood, and thirst costs more."],
		["bleeding", "Bleeding", "Hold a bandage and press {alt}: it slows the blood and helps the wound to close. In an arm or a leg a tourniquet nearly stops it; stitches do that anywhere."],
		["pain", "Broken bones", "A splint sets one, and the limb is of some use again. Painkillers take the pain away and nothing else."],
		["medkit", "Somebody who knows how", "Medics, nurses and apothecaries see to wounds for 8 coins. Talk to one while you are hurt, and press Treat me."],
		["sick", "Fever and poison", "A fever is caught from whoever has one, or from the cold. Eat, sleep and keep warm and it goes in a day or so; antibiotics are quicker. An antidote is for poison, and antiseptic cleans wounds."],
		["cold", "Cold and heat", "The thermometer should say about 37. Warm clothes, a roof and a fire keep it there; rain, rivers and winter nights take it away. In summer a coat is too much. Point at the card to see what the air feels like."],
		["lonely", "The rest of it", "Fun, comfort, company and a purpose have no card. When one runs low, a small plate over the left console says so. Music and books help against boredom, a chair or a bed against aches, talking against loneliness, a day's work against the feeling that it is all for nothing."],
	]],
	["The world", "atlas", [
		["atlas", "Travel", "Open the map ({map}), press a place you have been to, and go there on foot, on wheels, or by coach for a fare. The hours go by, and whoever is with you comes along. The first time, you have to find the way."],
		["cart", "Carts, bicycles, boats", "Press {use} at one to get on, and again to get off. The keys for walking drive it, {jump} is the brake. {lantern} lights the lantern, {bell} rings the bell, {chase} looks on from behind. Most of them belong to somebody."],
		["hourglass", "Day and night", "A day is over in 40 minutes, unless you change that in Settings, World. Most shops shut for the night and lock up."],
		["coin", "Money at work", "{market} opens prices, businesses and houses. Buy where a thing is cheap and sell where it is dear, put money into a business for a share of what it makes, or buy a house and move in."],
		["letter", "The tithe", "If you own a house or a business, whoever rules there asks for something every week. A plate under the small map says how much. Tell a guard, a clerk or the mayor that you have come to pay what you owe."],
		["cube", "Capsules", "In creative mode ({creative}), look at somebody and press {capsule} to draw them into a capsule. Look at the ground and press it again to set them down. They will want to know what happened."],
		["plinth", "The display stand", "A plate you set down like any furniture. Aim at it with somebody in a capsule and press {capsule}: they hang in the field over it. The right mouse button on the plate opens its dials: how fast it turns, how high, how the arms are held, the colour. Nobody gets hungry or tired in it. They are awake, though, and they know who put them there."],
		["wings", "Flying", "In creative mode, press {jump} twice to leave the ground. {jump} takes you up, {crouch} down, and {sprint} is faster. You stand again as soon as you come down to the ground, or fall if you press {jump} twice."],
		["chained", "The collar", "It is in the eighth place on your belt. Close it round a grown person's neck with {alt}, and the end of the chain is in your hand: hold {attack} to haul, tap it to jerk, {drop} to let go. Other people have eyes."],
	]],
	["Weapons", "pistol", [
		["pistol", "In your hand", "Choose its place on the belt: {attack} fires it or strikes, {alt} aims or wards off, and {shape} loads it. Held down, {shape} turns it over for you to look at. {stow} puts it away, and takes it out again."],
		["focus", "The crosshair", "It is as wide as a shot may go astray: it closes when you stand still and aim. For what has to touch somebody there are two jaws, and they close when somebody is near enough."],
		["storm", "Heat and charge", "Some gather themselves for as long as you hold {attack}, and hit the harder. Some grow hot, and then they scatter. Both climb round the crosshair, and on the screen at the right. If one has stuck, {shape} clears it."],
		["medal", "How good it is", "Grey is makeshift, white plain, green good, blue fine, purple masterly, and of the golden ones there are stories. Point at one in a bag, a shop or on the ground, and there is a card of it, held against the one in your hand."],
		["toolbox", "What it needs", "The card says what goes into it: rounds, power cells, arrows. A worn one sticks more often. Gun oil helps, in your lap; a bad case wants a workbench, and parts."],
		["pain", "What it does", "It matters with what somebody is struck, and where. Current makes an arm drop what it holds, and a leg give way. Fire and acid go on by themselves for a while. All of it leaves its mark."],
		["uneasy", "What people make of it", "They see what you carry, and some ask you to put it away. With one pointed at them they put up their hands, run, or draw their own. Whoever has been hurt with one remembers it, and is afraid of the next."],
	]],
	["Androids", "droid", [
		["droid", "Somebody who was made", "They think, remember, and have opinions about all of this. They do not eat or sleep, most of them belong to somebody, and none of them can leave their work alone for long. Press {use} at one and talk, as with anybody."],
		["part", "The page about one", "{other} at one opens it: head, torso, arms and legs, and whatever you carry that would fit. Drag a part on, off, or across. The head is who it is, and nothing comes off that."],
		["warn", "What comes off loses a grade", "They go from A down to E, and X is broken: no socket will close on it. What a part came off loses nothing by it. Five times off, and it is of no use to anybody until it has been mended."],
		["toolbox", "The android factory", "Press {use} at a machine there and it finds every part you have brought, in your bag or on whoever is with you. Mending costs coins, and hours. On the plinths are those who are for sale; others are made to order. And somebody there has a key to the plate at the back of a neck."],
		["palm", "Heads", "With no limbs one has to be carried: pick it up from its page, or when you talk to it. It sees where you go. {alt} puts it down, or into anything that has a place for one, and {drop} throws it."],
		["cell", "What they run on", "A cell lasts a day and a half, and a head by itself some weeks. At the end of it they stop where they are. There are sockets where they live and work, and a power cell from your bag will do for a while."],
		["press", "The scrap works", "At the Intake one gives somebody up: for money, for a new one, for a fortnight. Keep your half of the ticket. In the Store everything has a number on it, and everything came through that door."],
		["cog", "Below the street", "It goes down a long way, and every machine has a desk. {use} it, and you have the levers: what is done, how slowly, and the red one, which stops the floor. Whoever is in it can see who pulls. In the counting-house one asks where somebody is; and it is told, when the wall has turned."],
	]],
	["Nests", "cuckoo", [
		["cuckoo", "The horned head on the map", "It is theirs. They came from somewhere else, and every nest lies just out of sight of some town. It is always on the map; to travel there you have to have been there. In a yard with a wall of tusks there are cages, a place where something lies that flies, and a head as high as a house. One goes in by the mouth."],
		["lens", "Strangers", "They take women along, and never a child, and they go about as men, with somebody's face on who lives far away. Look for whoever has no breath before his mouth when it is cold, does not blink, and is given a wide berth by dogs. Once you have heard of them you can look at a stranger closely, and when you are certain, take hold of his face."],
		["warn", "In there", "Whoever is a pillar there feels your steps on the patterned plates: walk where the floor is grown over, or on tiptoe ({crouch}), and keep away from the carved ones along the walls. If they catch you, tear yourself loose on the way ({attack}, again and again). In a cage, reach through the bars for the catch ({use}) as long as nobody looks. In creative mode ({creative}) you are not there for any of them, nor for the machines."],
		["palm", "Getting somebody out", "Look at her and press {use}. What only holds her you can undo. What has closed round her has to be taken off again by the machine that does it all backwards: have her brought there, from where she is or from any desk, and be there when it opens. She comes along then. Over the hill she is free, and goes home."],
		["cog", "The desks", "Every machine has one, and all of them hang on the same cords: how fast everything goes, which way round the rail, whom the doors open for, how many there are to be of what, and whom it has, by name. What they are short of makes them slow: take the heart, the breath or the helmets away, and see. The craft burns the stones out of their coffers."],
		["capsule", "Up in the lofts", "On one side they have a gallery: display stands like yours, each with somebody over it. The right button opens the dials of those as well, and there is a key to let her down. Across from there they roll somebody about who has been closed into a ball. If you tear somebody off a lead, whoever has the other end of it comes after you."],
		["news", "Whoever is gone", "She is still somewhere. Her name is on the board, her people look for her, and her things are in a coffer in the loft over the hall. In the overseer's view ({admin}) you can have somebody fetched, to see where they are taken."]]],
	["Minds", "cog", [
		["cog", "By their own wits", "Everybody here lives by wits of their own, and all of this goes on without a language model. If you have one (Settings, Model) it can find the words for people. And for whomever you choose, one at a time, it can be their whole mind."],
		["lens", "True LLM Mode", "Open the overseer's view with {admin}, choose somebody, and press it. From then on it decides what they do, plans over days, thinks twice about what cannot be taken back, remembers, hires, buys, sells, writes and speaks for them, out of all that the world knows of them. It is off for everybody to begin with."],
		["focus", "Behind their eyes", "Background / idle, beside it, puts you behind their eyes for as long as you like, wherever they go or are taken. Your own body stays where it stood, and nothing befalls it. {admin} brings you back."],
		["news", "What goes on in there", "There, {mind} opens the glass: what they need and feel, wear and carry; what they think, plan and remember; whom they see and what they make of them; the way they mean to go; and every word that was said."],
		["tome", "What they keep", "Whoever has ever had it on has a folder in agent_npcs, beside your worlds: who they are, what they remember, every word and every thought. Switched off, they keep it, and know it still when it is switched on again."],
		["hourglass", "If nobody answers", "While the model is slow, or gone, they live by their own wits like everybody else, and are asked again later. Nothing waits for it."],
		["heartbreak", "When it is over", "They can die like anybody. The glass says of what, what they said last, and what they had still wanted."],
	]],
	["Dangers", "poison", [
		["omen", "The Husbandry", "Machines. They come between nine in the evening and half past four, and take whoever is out of doors. If the crickets stop, or something large passes overhead without a sound, go inside."],
		["cuffs", "If one has you", "Press {jump} or {attack}, again and again, until it lets go. Or hang quite still and look at one spot: it may lose count of you. If it carries you off you wake in a pen, without weapons and tools, and have to find your own way out."],
		["paw", "Animals", "Most run away. Wolves and bears hunt when they are hungry. A boar leaves you alone until you hurt it."],
		["foes", "Fighting", "Strike or fire with {attack}, and aim or ward off with {alt}. What else there is to know of weapons has a page of its own. Blows and running cost breath, and out of breath you cannot run."],
		["hidden", "Hiding", "{crouch} makes you harder to see, and harder still in the dark or in tall grass. Meanwhile a plate over the left console says whether anybody sees you."],
		["wings", "Falling", "Two blocks down is as far as one can drop without being hurt. The further, the worse."],
		["heartbreak", "Dying", "The world goes on. You can carry on in it as somebody else: somebody dear to you if there is anybody, and if not, whoever is nearest."],
	]],
	["Keys", "sort", []],
]

var page := 0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	page = clampi(int(o.get("page", 0)), 0, PAGES.size() - 1)


func paint() -> void:
	var q := sheet(middle(1180, 690), "Handbook", "doc", "lamp_green")
	for i in PAGES.size():
		var r := Rect2(q.position.x, q.position.y + i * 52.0, 196, 46)
		button("page%d" % i, r, PAGES[i][0], func(): page = i, {"on": i == page, "left": true, "size": 16, "emblem": PAGES[i][1]})
	para(Vector2(q.position.x + 2.0, q.end.y - 92.0), "Every key can be changed: %s, Settings, Keys." % Prefs.hint("menu"), 190.0, 14, UI.DIM)
	var z := Rect2(q.position + Vector2(214, 0), q.size - Vector2(214, 0))
	if PAGES[page][2].is_empty():
		_all_keys(z)
		return
	var y := z.position.y
	var v: Array = PAGES[page][2]
	# (whoever has given a command a key with a long name may need another line: then the cards
	# stand closer)
	var need := -6.0
	for l in v:
		need += UI.flow(_filled(l[2]), 16, z.size.x - 108.0).size() * 22.0 + 48.0
	var less := clampf((need - z.size.y) / v.size(), 0.0, 10.0)
	for i in v.size():
		var s := _filled(v[i][2])
		var h := UI.flow(s, 16, z.size.x - 108.0).size() * 22.0 + 42.0 - less
		var r := UI.snap(Rect2(z.position.x, y, z.size.x, h))
		UI.plate(self, "card", r)
		var c := Rect2(r.position + Vector2(8, 8), Vector2(56, minf(h - 16.0, 56.0)))
		draw_rect(c, UI.BLACK)
		UI.emblem(self, c.get_center(), v[i][0], minf(c.size.y - 12.0, 40.0))
		UI.lit(self, r.position + Vector2(80, 25), _filled(v[i][1]), 17, UI.GLOW, "label")
		para(r.position + Vector2(80, 27), s, z.size.x - 108.0, 16, UI.TEXT)
		y += h + 6.0


## The keys, where a text only names what they do. The buttons of the mouse have names, and a
## command that has lost its first key may still have the second.
static func _filled(s: String) -> String:
	for c in Prefs.COMMANDS:
		var at := "{%s}" % c[0]
		if not s.contains(at):
			continue
		var two: Array = Prefs.keys[c[0]]
		var k: String = two[0] if two[0] != "" else two[1]
		var word := _called(k) if k != "" else "(no key)"
		s = s.replace(at, "the %s" % word.to_lower() if k in ["mouse1", "mouse2", "mouse3"] else word)
	return s


## A key as people call it: in the same words as in Settings.
static func _called(k: String) -> String:
	if not k.begins_with("mouse"):
		return k
	return {"mouse1": "Left button", "mouse2": "Right button", "mouse3": "Middle button"}.get(k, "Button %s" % k.substr(5))


func _all_keys(z: Rect2) -> void:
	var v := Prefs.COMMANDS
	var per := ceili(v.size() / 2.0)
	var h := minf((z.size.y - 2.0) / per, 27.0)
	var w := (z.size.x - 12.0) * 0.5
	for i in v.size():
		var r := Rect2(z.position + Vector2((i / per) * (w + 12.0), (i % per) * h), Vector2(w, h))
		UI.row(self, r, i % per)
		var x := r.end.x - 6.0
		for j in [1, 0]:
			var k: String = Prefs.keys[v[i][0]][j]
			if k == "":
				continue
			k = _called(k)
			var kw := maxf(UI.width(k, 12, "label") + 14.0, 24.0)
			x -= kw
			Hud.cap(self, Rect2(x, r.position.y + (h - 20.0) * 0.5, kw, 20.0), k, 12)
			x -= 6.0
		UI.text(self, r.position + Vector2(10, h * 0.5 + 5.0), v[i][1], 14, UI.TEXT, "text", 0, x - r.position.x - 16.0)
