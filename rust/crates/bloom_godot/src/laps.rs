//! What a frame costs, piece by piece. The pieces are timed all the while (two looks at a clock each); `play bench` and the
//! page behind F7 read them.

use parking_lot::{Mutex, MutexGuard};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::thread::ThreadId;
use std::time::{Duration, Instant};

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

/// By which clock (`tune=laps.own:1`): the one on the wall, or the one that only goes while this thread is at work. On a machine that has a great deal else to do the first says how long one has waited, and the
/// second how much there was to do.
static OWN: AtomicBool = AtomicBool::new(false);
pub fn own(on: bool) {
    OWN.store(on, Ordering::Relaxed);
}
/// A moment from which on something is timed.
pub struct Began(Instant, f64);
pub fn began() -> Began {
    Began(Instant::now(), if OWN.load(Ordering::Relaxed) { toils() } else { -1.0 })
}
impl Began {
    /// Milliseconds since then.
    pub fn ms(&self) -> f64 {
        if self.1 >= 0.0 { toils() - self.1 } else { self.0.elapsed().as_secs_f64() * 1e3 }
    }
}
/// How long this thread has been at work altogether, in milliseconds; where the system keeps count of that.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn toils() -> f64 {
    #[repr(C)]
    struct Span { s: i64, n: i64 }
    extern "C" { fn clock_gettime(which: i32, at: *mut Span) -> i32; }
    let mut t = Span { s: 0, n: 0 };
    // SAFETY: it writes the two numbers into the room that is given to it here, and nothing else. (3: the clock of whichever thread asks)
    unsafe { clock_gettime(3, &mut t) };
    t.s as f64 * 1e3 + t.n as f64 * 1e-6
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn toils() -> f64 {
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_secs_f64() * 1e3
}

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
    let t = began();
    let v = f();
    put(name, t.ms());
    v
}
/// A piece of a piece, of which there are hundreds in a picture: timed only as long as it is work that is measured ([`own`]).
pub fn fine<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    if OWN.load(Ordering::Relaxed) { lap(name, f) } else { f() }
}
/// Everything since the last time it was asked.
pub fn take() -> Vec<Lap> {
    std::mem::take(&mut *ALL.lock())
}
/// This is the thread that draws.
pub fn mark() {
    let _ = HERE.set(std::thread::current().id());
}

/// Something two threads want, and a note of how long the one that draws has stood before the door. The other one is told when somebody has tried it in vain (`lets_in`).
pub struct Gate<T>(Mutex<T>, AtomicBool);

impl<T> Gate<T> {
    pub fn new(v: T) -> Gate<T> {
        Gate(Mutex::new(v), AtomicBool::new(false))
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
        let g = self.0.try_lock();
        self.1.store(g.is_none(), Ordering::Relaxed);
        g
    }
    /// For whoever has it nearly all of the time, once they have let go of it: if somebody has found it shut they are given a moment to come in. (Whoever draws only ever tries the door, some
    /// sixty times a second. On a computer that cannot keep up the world would have taken it up again at once, every time, and nothing that one points at or presses would be answered.)
    pub fn lets_in(&self) {
        if !self.1.load(Ordering::Relaxed) { return; }
        let t = Instant::now();
        while self.1.load(Ordering::Relaxed) {
            if t.elapsed() > Duration::from_millis(16) { return; }
            std::thread::sleep(Duration::from_micros(400));
        }
        // (and there are others behind the first)
        std::thread::sleep(Duration::from_millis(2));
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Somebody has it for thirty milliseconds, and takes it up again at once; and somebody else tries the door sixty times a second, as whoever draws does.
    #[test]
    fn whoever_only_tries_the_door_gets_in() {
        let (gate, over) = (Arc::new(Gate::new(0u32)), Arc::new(AtomicBool::new(false)));
        let (g, o) = (gate.clone(), over.clone());
        let world = std::thread::spawn(move || {
            while !o.load(Ordering::Relaxed) {
                { *g.lock() += 1; std::thread::sleep(Duration::from_millis(30)); }
                g.lets_in();
            }
        });
        // (the machine may be busy with other things: it is asked for a third of what there ought to be)
        let (began, mut came) = (Instant::now(), 0);
        while began.elapsed() < Duration::from_millis(1500) {
            if gate.try_lock().is_some() { came += 1; }
            std::thread::sleep(Duration::from_millis(16));
        }
        over.store(true, Ordering::Relaxed);
        let _ = world.join();
        let steps = *gate.lock();
        assert!(came >= 10 && steps >= 10, "it got in {came} times while the world went on {steps} times");
    }
}
