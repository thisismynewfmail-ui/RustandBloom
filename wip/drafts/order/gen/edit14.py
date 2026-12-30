import sys
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
U='godot/scripts/ui/'
edit(U+'works_intake.gd',[
 ("""const HOW := [["sell", "For money"], ["trade", "Against a new one"], ["keep", "To be kept for me"], ["leave", "Left here. No name, no money"]]
""","""const HOW := [["sell", "For money"], ["trade", "Against a new one"], ["keep", "To be kept for me"], ["leave", "Left here. No name, no money"]]
const MAKE := ["make", "Made into something for me"]  # and in a great works, where nobody is kept, that stands in the place of it: for this the green sheet is laid over the form
"""),
 ("""	how = String(o.get("how", "sell"))
	_glass_for(FACE)
	_close = true
	_look()
""","""	how = String(o.get("how", "sell"))
	_glass_for(FACE)
	_close = true
	_look()
	if how == "keep" and d.get("makes", false):
		how = "sell"
"""),
 ("""	button("store", Rect2(q.end.x - 520, q.position.y + 3, 136, 36), "The Store", func(): _on_to("works_store"), {"emblem": "knapsack", "size": 14})
	var hall""","""	button("store", Rect2(q.end.x - 520, q.position.y + 3, 136, 36), "The Store", func(): _on_to("works_store"), {"emblem": "knapsack", "size": 14})
	var makes: bool = d.get("makes", false)
	if makes:
		button("pickup", Rect2(q.end.x - 650, q.position.y + 3, 120, 36), "Pickup", func(): _on_to("works_pickup"), {"emblem": "door", "size": 14, "tip": "Whatever has been ordered is handed out there, by the street"})
	var hall"""),
 (""" else "The next, please", 15, SUB, "text", 0, q.size.x - 540.0)""",""" else "The next, please", 15, SUB, "text", 0, q.size.x - (670.0 if makes else 540.0))"""),
 ("""	for i in 4:
		var id: String = HOW[i][0]
""","""	var hows := HOW.map(func(h): return MAKE if h[0] == "keep" else h) if d.get("makes", false) else HOW
	for i in 4:
		var id: String = hows[i][0]
"""),
 ("""		_mark("how" + id, b, HOW[i][1], how == id, func(): how = id; _done = {}; game.sound("page", 0.25), not_)
""","""		_mark("how" + id, b, hows[i][1], how == id, (func(): how = id; _done = {}; game.sound("page", 0.25)) if id != "make" else _green_sheet, not_)
"""),
 ("""## Why it cannot be done in that way.
""","""## For whoever wants something made of them there is a sheet of its own.
func _green_sheet() -> void:
	game.sound("page", 0.5)
	_on_to("works_order", {"id": who, "slot": slot})


## Why it cannot be done in that way.
"""),
 ("""	for t: Dictionary in d.get("board", []):
		var on: bool = ticks.get(t["id"], false) or t["id"] == "keep" and how == "keep"
""","""	var makes: bool = d.get("makes", false)
	for t: Dictionary in d.get("board", []):
		if makes and t["id"] == "keep":
			continue
		var on: bool = ticks.get(t["id"], false) or t["id"] == "keep" and how == "keep"
"""),
 ("""	var v := UI.flow("Had back: what was paid, and a third, and a coin a day. After a fortnight nobody is kept.", 14, w)
""","""	var v := UI.flow("Made into something, from \\u00a45: for that there is the green one. Whatever has been ordered lies by the street for a fortnight." if makes else "Had back: what was paid, and a third, and a coin a day. After a fortnight nobody is kept.", 14, w)
"""),
])
edit(U+'works_iron.gd',[
 ("""## A sheet of paper that lies on something, with so many copies behind it that do not lie quite straight.
static func sheet(c: CanvasItem, r: Rect2, house: int, copies := 0) -> void:
""","""## A sheet of paper that lies on something, with so many copies behind it that do not lie quite straight. (`tone`: it is not of the paper that everything else is written on.)
static func sheet(c: CanvasItem, r: Rect2, house: int, copies := 0, tone := Color.TRANSPARENT) -> void:
"""),
 ("""	UI.ramp(c, r, m["paper"].lightened(0.05), m["paper"].darkened(0.05))
	c.draw_texture_rect(Leaf.grain(), r, true, Color(m["print"], 0.055))
	# (it has been folded in three""","""	var paper: Color = tone if tone.a > 0.0 else m["paper"]
	UI.ramp(c, r, paper.lightened(0.05), paper.darkened(0.05))
	c.draw_texture_rect(Leaf.grain(), r, true, Color(m["print"], 0.055))
	# (it has been folded in three"""),
])
edit('godot/scripts/game.gd',[
 (""""works_store": "res://scripts/ui/works_store.gd", "works_tally": "res://scripts/ui/works_tally.gd",
""",""""works_store": "res://scripts/ui/works_store.gd", "works_tally": "res://scripts/ui/works_tally.gd",
	"works_order": "res://scripts/ui/works_order.gd", "works_pickup": "res://scripts/ui/works_pickup.gd",
"""),
])
print('ok')
