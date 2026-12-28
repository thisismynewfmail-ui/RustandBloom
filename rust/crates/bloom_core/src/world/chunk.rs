//! Storage. The world is 32x32 columns, 384 tall, in 32-cubed sections.

use super::block::*;
use super::props::Prop;
use parking_lot::RwLock;
use rustc_hash::FxHashMap;
use std::sync::Arc;

pub const CS: i32 = 32;
pub const HEIGHT: i32 = 384;
pub const SECTIONS: usize = 12;
const VOL: usize = 32 * 32 * 32;

#[derive(Clone)]
pub enum Sec {
    Same(u16),
    Full(Box<[u16]>),
}
impl Sec {
    #[inline]
    pub fn get(&self, i: usize) -> u16 {
        match self {
            Sec::Same(v) => *v,
            Sec::Full(b) => b[i],
        }
    }
    pub fn set(&mut self, i: usize, v: u16) {
        if let Sec::Same(o) = self {
            if *o == v {
                return;
            }
            *self = Sec::Full(vec![*o; VOL].into_boxed_slice());
        }
        if let Sec::Full(b) = self {
            b[i] = v;
        }
    }
    pub fn from_vec(v: Vec<u16>) -> Sec {
        let a = v[0];
        if v.iter().all(|x| *x == a) {
            Sec::Same(a)
        } else {
            Sec::Full(v.into_boxed_slice())
        }
    }
}

#[inline]
pub fn ix(x: i32, y: i32, z: i32) -> usize {
    ((y & 31) << 10 | (z & 31) << 5 | (x & 31)) as usize
}

pub struct Column {
    pub cx: i32,
    pub cz: i32,
    pub sec: [Sec; SECTIONS],
    /// packed sky 4 | red 4 | green 4 | blue 4
    pub light: [Sec; SECTIONS],
    pub lit: bool,
    /// first y above the highest light-stopping block
    pub top: Box<[u16; 1024]>,
    pub props: Vec<Prop>,
    /// carts, bicycles and boats among them: set aside, for `life/drive` has them now
    pub wheels: Vec<Prop>,
    /// boxes of whatever stands here for the time being and is nobody's furniture, and whose
    pub guests: Vec<(u32, [f32; 6])>,
    /// Changed by someone since generation, so it must be saved.
    pub edited: bool,
    /// Bumped on every change; meshes remember which version they show.
    pub version: u32,
    /// Bumped only when somebody might no longer walk where they could: not for doors.
    pub ground: u32,
    /// And this one whenever its light has been worked out anew.
    pub glow: u32,
    /// How deep the snow lies, in steps of an eighth of a block. Only drawn: it comes and goes with the
    /// weather, and is nobody's work to be saved.
    pub white: u8,
    /// Somebody has been round and seen to its lamps (`life/lamps.rs`). A column that has only just been laid out
    /// burns every light it has.
    pub tended: bool,
}

impl Column {
    pub fn empty(cx: i32, cz: i32) -> Column {
        Column {
            cx,
            cz,
            sec: std::array::from_fn(|_| Sec::Same(AIR)),
            light: std::array::from_fn(|_| Sec::Same(0xF000)),
            lit: false,
            top: Box::new([0; 1024]),
            props: vec![],
            wheels: vec![],
            guests: vec![],
            edited: false,
            version: 1,
            ground: 1,
            glow: 0,
            white: 0,
            tended: false,
        }
    }
    /// Local coordinates.
    #[inline]
    pub fn get(&self, x: i32, y: i32, z: i32) -> State {
        if !(0..HEIGHT).contains(&y) {
            return if y < 0 { DEEPSTONE } else { AIR };
        }
        self.sec[(y >> 5) as usize].get(ix(x, y, z))
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, s: State) {
        if (0..HEIGHT).contains(&y) {
            self.sec[(y >> 5) as usize].set(ix(x, y, z), s);
        }
    }
    #[inline]
    pub fn light_at(&self, x: i32, y: i32, z: i32) -> u16 {
        if y >= HEIGHT {
            return 0xF000;
        }
        if y < 0 {
            return 0;
        }
        self.light[(y >> 5) as usize].get(ix(x, y, z))
    }
    pub fn rebuild_top(&mut self) {
        for z in 0..32 {
            for x in 0..32 {
                self.retop(x, z);
            }
        }
    }
    /// The same at one spot, where something has been laid or taken away.
    pub fn retop(&mut self, x: i32, z: i32) {
        let mut y = HEIGHT - 1;
        while y >= 0 {
            // skip empty sections quickly
            if y & 31 == 31 {
                if let Sec::Same(v) = self.sec[(y >> 5) as usize] {
                    if dims(v) == 0 {
                        y -= 32;
                        continue;
                    }
                }
            }
            let v = self.get(x, y, z);
            if dims(v) > 0 {
                break;
            }
            // a slab or a stair has its own cell open to the sky, and nothing below it
            match if v == AIR { 0 } else { closes(v) } {
                c if c & 16 != 0 => break,
                c if c & 32 != 0 => {
                    y -= 1;
                    break;
                }
                _ => {}
            }
            y -= 1;
        }
        self.top[(z << 5 | x) as usize] = (y + 1).max(0) as u16;
    }
    pub fn max_top(&self) -> i32 {
        self.top.iter().copied().max().unwrap_or(0) as i32
    }
}

pub type ColRef = Arc<RwLock<Column>>;

/// All loaded columns, shared between the simulation, the workers and the player.
#[derive(Default)]
pub struct Store {
    pub cols: RwLock<FxHashMap<(i32, i32), ColRef>>,
}

impl Store {
    pub fn col(&self, cx: i32, cz: i32) -> Option<ColRef> {
        self.cols.read().get(&(cx, cz)).cloned()
    }
    pub fn insert(&self, mut c: Column) -> ColRef {
        let k = (c.cx, c.cz);
        if c.props.iter().any(|q| crate::life::drive::is_vehicle(q.kind)) {
            let (w, p) = std::mem::take(&mut c.props).into_iter().partition(|q| crate::life::drive::is_vehicle(q.kind));
            (c.wheels, c.props) = (w, p);
        }
        let r = Arc::new(RwLock::new(c));
        self.cols.write().insert(k, r.clone());
        r
    }
    pub fn loaded(&self, x: i32, z: i32) -> bool {
        self.cols.read().contains_key(&(x >> 5, z >> 5))
    }
    /// Block at world coordinates; `None` when that column is not loaded.
    pub fn get(&self, x: i32, y: i32, z: i32) -> Option<State> {
        self.col(x >> 5, z >> 5).map(|c| c.read().get(x & 31, y, z & 31))
    }
    pub fn light(&self, x: i32, y: i32, z: i32) -> u16 {
        self.col(x >> 5, z >> 5).map_or(0xF000, |c| c.read().light_at(x & 31, y, z & 31))
    }
}

/// Cheap repeated reads: remembers the last few columns touched.
pub struct Reader<'a> {
    store: &'a Store,
    last: [Option<((i32, i32), ColRef)>; 4],
    n: usize,
}
impl<'a> Reader<'a> {
    pub fn new(store: &'a Store) -> Self {
        Reader { store, last: [None, None, None, None], n: 0 }
    }
    fn with<T>(&mut self, x: i32, z: i32, f: impl FnOnce(&Column) -> T) -> Option<T> {
        let k = (x >> 5, z >> 5);
        for e in self.last.iter().flatten() {
            if e.0 == k {
                return Some(f(&e.1.read()));
            }
        }
        let c = self.store.col(k.0, k.1)?;
        let r = f(&c.read());
        self.last[self.n] = Some((k, c));
        self.n = (self.n + 1) % 4;
        Some(r)
    }
    /// Unloaded space reads as solid rock, so nothing wanders into the void.
    #[inline]
    pub fn get(&mut self, x: i32, y: i32, z: i32) -> State {
        self.with(x, z, |c| c.get(x & 31, y, z & 31)).unwrap_or(STONE)
    }
    pub fn known(&mut self, x: i32, y: i32, z: i32) -> Option<State> {
        self.with(x, z, |c| c.get(x & 31, y, z & 31))
    }
    pub fn light(&mut self, x: i32, y: i32, z: i32) -> u16 {
        self.with(x, z, |c| c.light_at(x & 31, y, z & 31)).unwrap_or(0xF000)
    }
    pub fn top(&mut self, x: i32, z: i32) -> Option<i32> {
        self.with(x, z, |c| c.top[((z & 31) << 5 | (x & 31)) as usize] as i32)
    }
}
