# for pictures: whoever goes nowhere stands there as furniture does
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
 ("""            let (mut to, mut turn, mut by) = (conv::g3(at), yaw, 0);
            if door {""","""            // (whoever goes nowhere stands there as furniture does)
            if let Some(kind) = w.items().first().copied().and_then(item::prop_of) {
                st.stand_prop(bloom_core::world::props::Prop { id: 0, kind, pos: conv::g3(at).into(), yaw, culture: number(&o, "culture", 0) as u8, tier: 3, seed: no, fill: 1.0, owner: PLAYER });
                if let Some(who) = st.soc.soul_of(no) { st.soc.wake(who, PLAYER); }
                return vdict! { "no" => no as i64, "id" => st.soc.soul_of(no).unwrap_or(0) as i64, "at" => at, "yaw" => yaw, "who" => "", "out" => at };
            }
            let (mut to, mut turn, mut by) = (conv::g3(at), yaw, 0);
            if door {"""),
 ("""    /// For pictures, and for trying things out: one of those who go about by themselves, as `good_roll` has it, stands there,""","""    /// For pictures, and for trying things out: one of those who go about by themselves, or who stand at home, as `good_roll` has it, stands there,"""),
)
ed('godot/scripts/studio_parts.gd',
 ("""		var q: Dictionary = w.show_goer(_good(goes[i], args), row.call(i, goes.size(), off + 0.6), """,
  """		# (what hangs beside a door hangs at the height of a face)
		var high := Vector3(0, 0.9 if goes[i].begins_with("doorward") else 0.0, 0)
		var q: Dictionary = w.show_goer(_good(goes[i], args), row.call(i, goes.size(), off + 0.6) + high, """),
)
