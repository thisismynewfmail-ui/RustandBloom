# the key to point with, for whoever goes about with one on another body
import sys
ROOT=sys.argv[1]+'/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b,*n0 in prs:
        want=n0[0] if n0 else 1
        n=t.count(a)
        if n!=want: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('rust/crates/bloom_godot/src/goods.rs',
 ("""/// Hang it on them: every piece by the joint""","""/// What pointing would do just now, in words for the key; empty, if there is nobody by one who would know what is meant.
pub fn to_point(st: &Stage) -> String {
    st.could_point().map_or(String::new(), |(id, shown)| { let n = &st.soc.p(id).given; if shown { format!("hold it out to {n}") } else { format!("point, and {n} goes to look") } })
}
/// Hang it on them: every piece by the joint"""),
 ("""    /// The same at once and in the round, for the studio:""","""    /// The player points, or holds out what is in their hand, to whoever goes about with them on another body. What there is to say to that.
    #[func]
    fn point_at(&self) -> GString {
        self.stage(|st| st.points()).flatten().unwrap_or_default().into()
    }
    /// The same at once and in the round, for the studio:"""),
)
ed('rust/crates/bloom_godot/src/play.rs',
 (""""name" => p.given.as_str(), "form" => FORMS[self.play.form as usize],""",""""points" => crate::goods::to_point(&st).as_str(), "name" => p.given.as_str(), "form" => FORMS[self.play.form as usize],"""),
)
ed('godot/scripts/player.gd',
 ("""	if Input.is_action_just_pressed("turn"):
		_turn += PI * 0.25
""","""	if Input.is_action_just_pressed("turn"):
		_turn += PI * 0.25
	# whoever goes about with one on another body knows what is meant when one points, or holds something out
	if Input.is_action_just_pressed("bell"):
		var said: String = world.point_at()
		if said != "":
			game.hud.toast(said, "word", "talk")
"""),
)
ed('godot/scripts/prefs.gd',
 ("""["bell", "Riding: the bell", "H", ""]""","""["bell", "Riding: the bell. On foot: point, or hold something out", "H", ""]"""),
)
ed('godot/scripts/ui/hud.gd',
 ("""_touch(_belts), _good_for(), ArmsCard.wet()])""","""_touch(_belts), _good_for() + _to_point(), ArmsCard.wet()])"""),
 ("""	_keys(c, Vector2(size.x * 0.5, p.y - 24.0), _good_for(), 13)
""","""	_keys(c, Vector2(size.x * 0.5, p.y - 24.0), _good_for() + _to_point(), 13)


## And what pointing would do, for whoever goes about with somebody on another body.
func _to_point() -> Array:
	return [[Prefs.hint("bell"), me["points"]]] if me.get("points", "") != "" and game.player.ride.is_empty() and dig < 0.0 and _quiet < 0.1 else []
"""),
)
