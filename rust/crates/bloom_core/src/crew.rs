//! Every thread that outlives the call that started it is signed on here, so that on the
//! way out somebody can count them all back in. A library must not be unloaded from under
//! code that is still running in it.

use parking_lot::Mutex;
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

trait Hand: Send {
    fn done(&self) -> bool;
    fn home(self: Box<Self>);
}
impl<T: Send> Hand for JoinHandle<T> {
    fn done(&self) -> bool {
        self.is_finished()
    }
    fn home(self: Box<Self>) {
        let _ = self.join();
    }
}

static HANDS: Mutex<Vec<Box<dyn Hand>>> = Mutex::new(vec![]);

/// Start a thread nobody means to wait for.
pub fn run(name: &str, f: impl FnOnce() + Send + 'static) {
    deep(name, 2 << 20, f);
}
/// The same with room for a deep stack.
pub fn deep(name: &str, stack: usize, f: impl FnOnce() + Send + 'static) {
    watch(Builder::new().name(name.into()).stack_size(stack).spawn(f).expect("the system can spare a thread"));
}
/// Take over a thread whose answer is no longer wanted.
pub fn watch<T: Send + 'static>(h: JoinHandle<T>) {
    let mut v = HANDS.lock();
    v.retain(|h| !h.done());
    v.push(Box::new(h));
}
/// Wait for everyone, up to a point. Says how many are still out.
pub fn home(patience: Duration) -> usize {
    let t = Instant::now();
    loop {
        let (done, out): (Vec<_>, Vec<_>) = HANDS.lock().drain(..).partition(|h| h.done());
        done.into_iter().for_each(|h| h.home());
        let n = out.len();
        HANDS.lock().extend(out);
        if n == 0 || t.elapsed() > patience {
            return n;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Arc;

    #[test]
    fn everyone_is_counted_back_in() {
        let (go, did) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (a, b) = (go.clone(), did.clone());
        run("a slow one", move || {
            while !a.load(Relaxed) {
                std::thread::sleep(Duration::from_millis(2));
            }
            b.store(true, Relaxed);
        });
        assert!(home(Duration::from_millis(20)) >= 1, "not back yet");
        go.store(true, Relaxed);
        // others may be about, from tests running beside this one
        while !did.load(Relaxed) {
            home(Duration::from_millis(5));
        }
    }
}
