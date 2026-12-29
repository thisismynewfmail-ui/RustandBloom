//! Materials made once and shared by everybody, given back before the engine goes. (Left to
//! the end of the thread they would be dropped when there is no engine to drop them into.)
use godot::classes::ShaderMaterial;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static KEPT: RefCell<BTreeMap<&'static str, Vec<Gd<ShaderMaterial>>>> = const { RefCell::new(BTreeMap::new()) };
}

/// The materials of that name, made the first time anybody asks. Main thread only.
pub fn materials(name: &'static str, make: impl FnOnce() -> Vec<Gd<ShaderMaterial>>) -> Vec<Gd<ShaderMaterial>> {
    if let Some(v) = KEPT.with(|k| k.borrow().get(name).cloned()) {
        return v;
    }
    let v = make();
    KEPT.with(|k| k.borrow_mut().insert(name, v.clone()));
    v
}

pub fn give_back() {
    crate::arms::give_back();
    crate::parts::give_back();
    crate::cards::give_back();
    crate::droids::give_back();
    crate::restless::give_back();
    drop(KEPT.with(|k| std::mem::take(&mut *k.borrow_mut())));
}
