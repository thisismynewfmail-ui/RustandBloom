//! What a frame costs, piece by piece. The pieces are timed all the while (two looks at a clock each); `play bench` and the
//! page behind F7 read them.

use parking_lot::{Mutex, MutexGuard};
use std::sync::OnceLock;
use std::thread::ThreadId;
use std::time::Instant;

#[derive(Clone, Copy)]
pub struct Lap {
    pub name: &'static str,
    /// milliseconds together, the longest one, and how many
    pub sum: f64,
    pub worst: f64,
    pub n: u32,
}

static ALL: Mutex<Vec<Lap>> = Mutex::new(Vec::new());
/// The thread that draws.
static HERE: OnceLock<ThreadId> = OnceLock::new();

pub fn put(name: &'static str, ms: f64) {
    let mut v = ALL.lock();
    match v.iter_mut().find(|l| std::ptr::eq(l.name.as_ptr(), name.as_ptr()) || l.name == name) {
        Some(l) => (l.sum, l.worst, l.n) = (l.sum + ms, l.worst.max(ms), l.n + 1),
        None => v.push(Lap { name, sum: ms, worst: ms, n: 1 }),
    }
}
/// The same by a name that is only known now.
pub fn put_named(name: &str, ms: f64) {
    // (there are a few dozen of these, and they are the same from the first to the last)
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let known = {
        let mut v = NAMES.lock();
        match v.iter().find(|n| **n == name) {
            Some(n) => *n,
            None => {
                let n: &'static str = Box::leak(name.to_string().into_boxed_str());
                v.push(n);
                n
            }
        }
    };
    put(known, ms);
}
pub fn lap<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let v = f();
    put(name, t.elapsed().as_secs_f64() * 1e3);
    v
}
/// Everything since the last time it was asked.
pub fn take() -> Vec<Lap> {
    std::mem::take(&mut *ALL.lock())
}
/// This is the thread that draws.
pub fn mark() {
    let _ = HERE.set(std::thread::current().id());
}

/// Something two threads want, and a note of how long the one that draws has stood before the door.
pub struct Gate<T>(Mutex<T>);

impl<T> Gate<T> {
    pub fn new(v: T) -> Gate<T> {
        Gate(Mutex::new(v))
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
        self.0.try_lock()
    }
    #[track_caller]
    pub fn lock(&self) -> MutexGuard<'_, T> {
        if let Some(g) = self.0.try_lock() {
            return g;
        }
        let t = Instant::now();
        let g = self.0.lock();
        if HERE.get() == Some(&std::thread::current().id()) {
            let ms = t.elapsed().as_secs_f64() * 1e3;
            put("waiting for the stage", ms);
            // (whoever has waited for long is to be found)
            if ms > 3.0 {
                let l = std::panic::Location::caller();
                put_named(&format!("waiting at {}:{}", l.file().rsplit('/').next().unwrap_or(""), l.line()), ms);
            }
        }
        g
    }
}
