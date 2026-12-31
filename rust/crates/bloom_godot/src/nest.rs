//! What the interface asks about cuckoos and their nests, and what it can do to them from above (F6).

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::life::nest::Caste;
use bloom_core::life::person::Id;
use godot::prelude::*;

#[godot_api(secondary)]
impl BloomWorld {
    /// The nine sorts there are.
    #[func]
    fn cuckoo_castes() -> PackedStringArray {
        Caste::ALL.iter().map(|c| GString::from(c.name())).collect::<Vec<_>>().into()
    }
    /// One of them, set down here: `caste` by its name, and with a man's face on if so wished. Nought: there is no such sort.
    #[func]
    fn cuckoo_here(&self, caste: GString, masked: bool, at: Vector3) -> i64 {
        let Some(c) = Caste::ALL.into_iter().find(|c| c.name() == caste.to_string()) else { return 0 };
        self.stage(|st| {
            let here = st.soc.land.map_at(at.x as i32, at.z as i32).map(|t| t.place);
            let nest = here.unwrap_or_else(|| { let p = conv::g3(at); st.soc.land.history.places.iter().min_by_key(|s| ((s.x as f32 - p.x).powi(2) + (s.z as f32 - p.z).powi(2)) as i64).map_or(0, |s| s.id) });
            let mut r = st.rng.fork("cuckoo");
            let id = st.soc.hatch(c, nest, conv::g3(at).into(), &mut r);
            if masked { if let Some(of) = st.soc.face_for(nest) { st.soc.puts_on(id, of); } }
            st.soc.next(id);
            st.put_here(id, conv::g3(at));
            id as i64
        }).unwrap_or(0)
    }
    /// A face put on, or taken off.
    #[func]
    fn cuckoo_mask(&self, id: i64, on: bool) -> bool {
        self.stage(|st| {
            let id = id as Id;
            let town = st.soc.p(id).town;
            let ok = if on { st.soc.face_for(town).is_some_and(|of| st.soc.puts_on(id, of)) } else { st.soc.takes_off(id) };
            let k = st.soc.p(id).look_key();
            if let Some(a) = st.get_mut(id) { a.look_key = k }
            ok
        }).unwrap_or(false)
    }
}
