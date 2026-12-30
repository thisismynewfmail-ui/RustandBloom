# the four at home, third part: a list of whom she lets in, something to leave on the bench, and their page of the book
import sys,shutil
ROOT=sys.argv[1]+'/'; B='rust/crates/bloom_godot/src/'; G='godot/scripts/ui/'
S='/tmp/claude-0/s/988394540130/scratchpad/riders/home/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
shutil.copy(S+'docs/made-to-stay.md',ROOT+'docs/systems/made-to-stay.md')
ed('docs/README.md',("""[those who have been made to go about](systems/made-to-go-about.md) ·""","""[those who have been made to go about](systems/made-to-go-about.md) ·
[those who have been made to stay at home](systems/made-to-stay.md) ·"""))
ed('docs/systems/made-to-go-about.md',("""## Do not

* Do not put her anywhere by hand""","""Whoever goes nowhere, and stands at home with somebody, has [a page of her own](made-to-stay.md).

## Do not

* Do not put her anywhere by hand"""))
ed('rust/crates/bloom_core/src/life/doing.rs',
 ("""        let told = self.soc.told_to_lie(id).filter(|w| *w != by && !theirs);
""","""        let told = self.soc.told_to_lie(id).filter(|w| *w != by && !theirs && !self.soc.would_not_say_it_to(id, by));
"""),
)
ed('rust/crates/bloom_core/src/life/wrought/home.rs',
 ("""    /// The last who came, as she would tell it, the latest first.
""","""    /// That nobody is in, whatever she has been told: whoever stands at a door for good does not say it to anybody who is crying.
    pub(in crate::life) fn would_not_say_it_to(&self, id: Id, by: Id) -> bool {
        by != 0 && self.made_into(id).is_some_and(|w| w.kind == "doorward") && { let m = &self.p(by).mood; m.sadness.max(m.grief) > 0.6 }
    }
    /// The last who came, as she would tell it, the latest first.
"""),
 ("""    pub fn is_to_let_in(&mut self, no: u32, who: Id) -> bool {
""","""    pub fn is_to_let_in(&mut self, no: u32, who: Id) -> bool {
        if self.too_young(who) { return false }
"""),
)
ed('rust/crates/bloom_core/src/life/wrought/stood.rs',
 ("""    // ---- whom
    assert!(st.soc.is_to_let_in""","""    // ---- that nobody is in she says to nobody who is crying
    st.soc.p_mut(v[11]).mood.grief = 0.8;
    assert!(st.soc.would_not_say_it_to(her, v[11]) && !st.soc.would_not_say_it_to(her, v[10]));
    // ---- whom
    assert!(st.soc.is_to_let_in"""),
)
ed(B+'droids.rs',
 ("""    out.set("bids", &bids);
""","""    out.set("bids", &bids);
    // (and of whoever stands beside one's own front door for good: for whom she draws the bolt)
    if let Some(w) = s.made_into(id).filter(|w| w.kind == "doorward" && d.owner == PLAYER) {
        out.set("lets", &w.lets.iter().map(|i| *i as i64).collect::<PackedInt64Array>());
    }
"""),
 ("""    /// It stands still to be looked over, or need not any longer.
""","""    /// Whoever stands beside a front door for good lets in one more from now on, or one less. Does she, by now?
    #[func]
    fn droid_lets(&self, id: i64, who: i64) -> bool {
        self.stage(|st| {
            let no = st.soc.made_into(id.max(0) as Id).map_or(0, |w| w.no);
            who > PLAYER as i64 && (who as usize) < st.soc.people.len() && st.soc.is_to_let_in(no, who as Id)
        })
        .unwrap_or(false)
    }
    /// It stands still to be looked over, or need not any longer.
"""),
)
ed(G+'droid.gd',
 ("""		_lift_key(Rect2(r.position.x, y, r.size.x, 46), 18)
		y += 53.0
""","""		_lift_key(Rect2(r.position.x, y, r.size.x, 46), 18)
		y += 53.0
		if sending and who.has("lets"):
			_lets(Rect2(r.position.x, y, r.size.x, r.end.y - y))
			return
"""),
 (""""switch", "cell", "into", "mend", "sell", "free"]
		h = minf((r.end.y - y) / 4.0, 44.0)""",""""switch", "cell", "into", "lets" if who.has("lets") else "mend", "sell", "free"]
		h = minf((r.end.y - y) / 4.0, 44.0)"""),
 ("""		"into": button(n, b, "Look into it",""","""		"lets": button(n, b, "She lets in ...", _sends, {"emblem": "homestead", "left": true, "size": 15, "tip": "For whom she draws the bolt. Everybody else is told that nobody is in"})
		"into": button(n, b, "Look into it","""),
 ("""func _sends() -> void:
	sending = not sending""","""## For whom she draws the bolt, of all whom one knows there: one presses a name and she knows it, and once more and she does not.
func _lets(r: Rect2) -> void:
	var y := r.position.y + UI.heading(self, r.position, "Whom she lets in", r.size.x)
	var b := UI.snap(Rect2(r.position.x, r.end.y - 36.0, r.size.x, 36.0))
	button("lets", b, "That is all", _sends, {"emblem": "homestead", "size": 15})
	if whom.is_empty():
		UI.text(self, Vector2(r.position.x + 8.0, y + 18.0), "You know nobody in this town.", 15, SUB, "text", 0, r.size.x - 16.0)
		return
	var box := Rect2(r.position.x, y, r.size.x, b.position.y - 4.0 - y)
	rows("whom", box, whom.size(), box.size.y / maxf(roundf(box.size.y / 27.0), 1.0) - 0.01, func(i: int, q: Rect2):
		var p: Dictionary = whom[i]
		var k := "let%d" % p["id"]
		var on: bool = who["lets"].has(p["id"])
		var c := _line(Rect2(q.position, q.size + Vector2(0, 1)), true, on or warm(k) > 0.3)
		if on:
			draw_rect(Rect2(c.position, Vector2(3, c.size.y)), UI.CYAN)
		UI.text(self, Vector2(c.position.x + 12, c.get_center().y + 5), p["name"], 14, NAME, "label", 0, c.size.x - 140.0)
		UI.text(self, Vector2(c.end.x - 10, c.get_center().y + 5), "she opens" if on else "", 13, UI.AMBER, "text", 2, 120.0)
		hot(k, c, _let.bind(int(p["id"])), ""))


func _let(n: int) -> void:
	world.droid_lets(id, n)
	_look()


func _sends() -> void:
	sending = not sending"""),
)
ed(G+'bag.gd',
 ("""var place := {}  # the bench, and the business round it
""","""var place := {}  # the bench, and the business round it
var goes_on := ""  # is there somebody clamped to it who would go on with something?
"""),
 ("""	place = world.bench_info() if bench > 0 else {}
""","""	place = world.bench_info() if bench > 0 else {}
	goes_on = world.goes_on() if bench > 0 else ""
"""),
 ("""_make.bind(c), {"emblem": "toolbox", "off": not c["can"] or making >= 0.0, "size": 16})
	var y := r.position.y + 84.0
""","""_make.bind(c), {"emblem": "toolbox", "off": not c["can"] or making >= 0.0, "size": 16})
	var side := 44.0
	if goes_on != "":
		# (she does one an hour, up to five, while one is out or asleep)
		side += 144.0
		button("leave", Rect2(r.end.x - 142, r.position.y + 62, 132, 34), "Leave it to her", _leave.bind(c), {"off": not c["can"] or making >= 0.0, "size": 14, "tip": "%s does one an hour, and has room for five" % goes_on})
	var y := r.position.y + 84.0
"""),
 ("""% [n["n"], n["name"], n["have"]], 14, UI.TEXT if enough else Color("e8687e"), "text", 0, r.size.x - 44)
		y += 20.0

""","""% [n["n"], n["name"], n["have"]], 14, UI.TEXT if enough else Color("e8687e"), "text", 0, r.size.x - side)
		y += 20.0


## Something is left to whoever is clamped to that bench, with all that it takes.
func _leave(c: Dictionary) -> void:
	game.hud.toast(world.leave_it(c["index"]), "note", "toolbox")
	refresh()

"""),
)
