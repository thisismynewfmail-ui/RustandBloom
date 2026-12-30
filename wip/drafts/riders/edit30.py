# for pictures out of the running game: those who go about by themselves, and one of them at a strange door in the morning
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
 ("""/// A plain one, for whoever only knows the sort.""","""#[godot_api(secondary)]
impl BloomWorld {
    /// For pictures, and for trying things out: one of those who go about by themselves, as `good_roll` has it, stands there, turned that way, and is the player's. With `door` she is where she is found in the
    /// morning: beside the door of whoever lives nearest to the player, as if they had signed for her. Where she is (`at`, `yaw`, `no`), and whose door that is (`who`, `out`).
    #[func]
    fn show_goer(&self, o: VarDictionary, at: Vector3, yaw: f32) -> VarDictionary {
        let Some((w, of, grade)) = order(&o) else { return VarDictionary::new() };
        let (door, here) = (number(&o, "door", 0) > 0, self.play.pos);
        self.stage(|st| {
            let no = match st.soc.one_for_nothing(w.id, of, grade, PLAYER) { Ok(n) => n, Err(e) => { godot_print!("{e}"); return VarDictionary::new() } };
            let (mut to, mut turn, mut by) = (conv::g3(at), yaw, 0);
            if door {
                let near = |i: &Id| { let h = st.soc.p(*i).home?; Some(((Vec3::from(st.soc.entry((h.town, h.lot))) - here).length(), *i)) };
                let v: Vec<Id> = st.soc.people.iter().skip(2).filter(|p| p.alive() && !p.made() && p.home.is_some() && !st.soc.too_young(p.id)).map(|p| p.id).collect();
                by = v.iter().filter_map(near).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(0, |q| q.1);
                if let Some(p) = st.soc.page_mut(no) { p.by = by }
                if let Some((p, y)) = st.soc.where_she_leans(no) { (to, turn) = (p, y) }
            }
            if let Err(e) = st.is_given(no, 0, PLAYER, to, turn) { godot_print!("{e}") }
            if let Some(who) = st.soc.soul_of(no) { st.soc.wake(who, PLAYER); }
            if let Some(p) = st.soc.page_mut(no) { p.set = number(&o, "set", p.set as i64) as u8 }
            let out = if by == 0 { to } else { let h = st.soc.p(by).home.expect("a house"); Vec3::from(st.soc.entry((h.town, h.lot))) };
            vdict! { "no" => no as i64, "id" => st.soc.soul_of(no).unwrap_or(0) as i64, "at" => conv::v3(to), "yaw" => turn, "who" => st.soc.p(by).given.as_str(), "out" => conv::v3(out) }
        })
        .unwrap_or_default()
    }
}

/// A plain one, for whoever only knows the sort."""),
)
ed('godot/scripts/studio_parts.gd',
 (""""good", "given", "laid"].any(""",""""good", "given", "laid", "goes", "door"].any("""),
 ("""	if args.has("bear"):
		var o := _order(args["bear"], args)
""","""	# whoever goes about by herself, in a row: `goes=hound:nandroid:3,burden:labor:1`; or found in the morning beside somebody's door: `door=roadster:nandroid:3`
	var goes := _some(args, "goes", "")
	for i in goes.size():
		var q: Dictionary = w.show_goer(_good(goes[i], args), row.call(i, goes.size(), off + 0.6), game.player.yaw + PI + deg_to_rad(float(args.get("turned", "0"))))
		all.append(q.get("id", 0))
		print("no. ", q.get("no", 0), ", ", goes[i], ", stands there")
	if args.has("door"):
		var o := _good(args["door"], args)
		o["door"] = "1"
		var q: Dictionary = w.show_goer(o, w.player_spot(), 0.0)
		all.append(q.get("id", 0))
		var way: Vector3 = ((q["at"] - q["out"]) * Vector3(1, 0, 1)).normalized()
		var out: Vector3 = way.rotated(Vector3.UP, deg_to_rad(float(args.get("round", "55"))))
		w.player_at(w.settle(q["at"] + out * float(args.get("back", "3.2")) + Vector3(0, 0.5, 0)))
		await game._linger(1.5)
		game.player.look_at_point(q["at"] + Vector3(0, float(args.get("gl", "0.8")), 0))
		print("no. ", q["no"], ", ", args["door"], ", leans beside the door of ", q["who"], " at ", q["at"])
	if args.has("bear"):
		var o := _order(args["bear"], args)
"""),
)
