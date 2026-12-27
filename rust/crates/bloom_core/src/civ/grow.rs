//! Things that only ever get longer.
//!
//! The land is read by whoever is drawing it, walking on it and thinking about it, all at once and all the
//! time, and it grows. Nobody can wait for a lock to find out where a wall is. So what is in a `Grow` stays
//! where it was put for as long as there is a world, whatever is added after it: a reference to it is good
//! for ever, and adding is the only thing that can be done. A `Field` is the ground of a town, a number to
//! every square metre, any of which may change under anybody's feet.

use std::ops::Index;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::OnceLock;

/// The first shelf holds this many, and each after it twice as many as the one before.
const FIRST: usize = 16;
const SHELVES: usize = 24;

pub struct Grow<T> {
    shelves: [OnceLock<Box<[OnceLock<T>]>>; SHELVES],
    n: AtomicUsize,
    /// only one at a time may add
    adding: parking_lot::Mutex<()>,
}

/// Which shelf a thing is on, and where on it.
fn place(i: usize) -> (usize, usize) {
    let k = (i / FIRST + 1).ilog2() as usize;
    (k, i - FIRST * ((1 << k) - 1))
}

impl<T> Default for Grow<T> {
    fn default() -> Self {
        Grow { shelves: [const { OnceLock::new() }; SHELVES], n: AtomicUsize::new(0), adding: parking_lot::Mutex::new(()) }
    }
}
impl<T> Grow<T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.n.load(Ordering::Acquire)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Add one at the end. Says which it is.
    pub fn push(&self, v: T) -> usize {
        let i = self.put_by(v);
        self.show();
        i
    }
    /// Put the next one where it belongs without telling anybody: it can be had by its number, but it is not
    /// counted and nobody comes across it until `show`. For when two lists have to grow together.
    pub fn put_by(&self, v: T) -> usize {
        let _one = self.adding.lock();
        let i = self.n.load(Ordering::Relaxed);
        let (k, j) = place(i);
        let shelf = self.shelves[k].get_or_init(|| (0..FIRST << k).map(|_| OnceLock::new()).collect());
        let _ = shelf[j].set(v);
        i
    }
    pub fn show(&self) {
        let _one = self.adding.lock();
        if self.any(self.n.load(Ordering::Relaxed)).is_some() {
            self.n.fetch_add(1, Ordering::Release);
        }
    }
    fn any(&self, i: usize) -> Option<&T> {
        let (k, j) = place(i);
        self.shelves[k].get()?.get(j)?.get()
    }
    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len() { None } else { self.any(i) }
    }
    /// While nobody else has it yet, it can still be changed.
    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        let (k, j) = place(i);
        self.shelves[k].get_mut()?.get_mut(j)?.get_mut()
    }
    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }
    pub fn last(&self) -> Option<&T> {
        self.get(self.len().checked_sub(1)?)
    }
    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.get_mut(self.len().checked_sub(1)?)
    }
    /// As many as there were when it was asked for.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { of: self, i: 0, n: self.len() }
    }
}
impl<T> Index<usize> for Grow<T> {
    type Output = T;
    #[inline]
    fn index(&self, i: usize) -> &T {
        self.any(i).unwrap_or_else(|| panic!("there are {}, and somebody asked for number {i}", self.len()))
    }
}
impl<T> std::ops::IndexMut<usize> for Grow<T> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        let n = self.len();
        self.get_mut(i).unwrap_or_else(|| panic!("there are {n}, and somebody asked for number {i}"))
    }
}
impl<T: serde::Serialize> serde::Serialize for Grow<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.iter())
    }
}
impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Grow<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Vec::<T>::deserialize(d).map(Grow::from)
    }
}
impl<T> FromIterator<T> for Grow<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let g = Grow::new();
        it.into_iter().for_each(|v| {
            g.push(v);
        });
        g
    }
}
impl<T> Extend<T> for Grow<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) {
        it.into_iter().for_each(|v| {
            self.push(v);
        });
    }
}
impl<T> From<Vec<T>> for Grow<T> {
    fn from(v: Vec<T>) -> Self {
        v.into_iter().collect()
    }
}
impl<T: Clone> Clone for Grow<T> {
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}
impl<T: std::fmt::Debug> std::fmt::Debug for Grow<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
impl<T: PartialEq> PartialEq for Grow<T> {
    fn eq(&self, o: &Self) -> bool {
        self.len() == o.len() && self.iter().zip(o.iter()).all(|(a, b)| a == b)
    }
}

pub struct Iter<'a, T> {
    of: &'a Grow<T>,
    i: usize,
    n: usize,
}
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        if self.i >= self.n {
            return None;
        }
        self.i += 1;
        self.of.get(self.i - 1)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.n - self.i, Some(self.n - self.i))
    }
}
impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.i >= self.n {
            return None;
        }
        self.n -= 1;
        self.of.get(self.n)
    }
}
impl<T> ExactSizeIterator for Iter<'_, T> {}
impl<'a, T> IntoIterator for &'a Grow<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

/// What can be written on the ground: small, and told apart by its bits.
pub trait Mark: Copy + PartialEq {
    fn bits(self) -> u32;
    fn of(b: u32) -> Self;
    /// how many bits it takes
    const SIZE: u32;
}
impl Mark for u8 {
    fn bits(self) -> u32 {
        self as u32
    }
    fn of(b: u32) -> u8 {
        b as u8
    }
    const SIZE: u32 = 8;
}
impl Mark for bool {
    fn bits(self) -> u32 {
        self as u32
    }
    fn of(b: u32) -> bool {
        b & 1 == 1
    }
    const SIZE: u32 = 8;
}
impl Mark for i16 {
    fn bits(self) -> u32 {
        self as u16 as u32
    }
    fn of(b: u32) -> i16 {
        b as u16 as i16
    }
    const SIZE: u32 = 16;
}

/// A number to every cell of a town's ground, packed four or two to a word.
pub struct Field<T> {
    n: usize,
    w: Box<[AtomicU32]>,
    of: std::marker::PhantomData<T>,
}
impl<T: Mark> Field<T> {
    const PER: usize = (32 / T::SIZE) as usize;
    const MASK: u32 = (1u32 << T::SIZE) - 1;
    pub fn all(v: T, n: usize) -> Field<T> {
        let mut w = 0;
        for k in 0..Self::PER {
            w |= (v.bits() & Self::MASK) << (k as u32 * T::SIZE);
        }
        Field { n, w: (0..n.div_ceil(Self::PER)).map(|_| AtomicU32::new(w)).collect(), of: std::marker::PhantomData }
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    #[inline]
    pub fn at(&self, i: usize) -> T {
        debug_assert!(i < self.n);
        T::of(self.w[i / Self::PER].load(Ordering::Relaxed) >> ((i % Self::PER) as u32 * T::SIZE) & Self::MASK)
    }
    #[inline]
    pub fn set(&self, i: usize, v: T) {
        debug_assert!(i < self.n);
        let s = (i % Self::PER) as u32 * T::SIZE;
        // (it has a new name, which older compilers do not know)
        #[allow(deprecated)]
        let _ = self.w[i / Self::PER].fetch_update(Ordering::Relaxed, Ordering::Relaxed, |w| Some(w & !(Self::MASK << s) | (v.bits() & Self::MASK) << s));
    }
    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        (0..self.n).map(|i| self.at(i))
    }
}
impl<T: Mark> FromIterator<T> for Field<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        let v: Vec<T> = it.into_iter().collect();
        let f = Field::all(T::of(0), v.len());
        v.into_iter().enumerate().for_each(|(i, x)| f.set(i, x));
        f
    }
}
impl<T: Mark> Clone for Field<T> {
    fn clone(&self) -> Self {
        Field { n: self.n, w: self.w.iter().map(|w| AtomicU32::new(w.load(Ordering::Relaxed))).collect(), of: std::marker::PhantomData }
    }
}
impl<T: Mark> PartialEq for Field<T> {
    fn eq(&self, o: &Self) -> bool {
        self.n == o.n && self.iter().zip(o.iter()).all(|(a, b)| a == b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_put_down_stays_put() {
        let g: Grow<String> = Grow::new();
        g.push("the first".into());
        let one = &g[0];
        let at = one as *const String;
        for i in 1..5000 {
            assert_eq!(g.push(format!("number {i}")), i);
        }
        assert!(std::ptr::eq(at, &g[0]) && one == "the first");
        assert_eq!(g.iter().count(), 5000);
        assert!(g.iter().enumerate().skip(1).all(|(i, s)| *s == format!("number {i}")));
        assert_eq!(g.iter().next_back().map(String::as_str), Some("number 4999"));
        assert!(g.get(5000).is_none());
        // every shelf begins where the last one ended
        let mut last = (0, usize::MAX);
        for i in 0..100_000 {
            let (k, j) = place(i);
            assert!(k == last.0 && j == last.1.wrapping_add(1) || k == last.0 + 1 && j == 0 && last.1 == (FIRST << last.0) - 1, "{i}: {k} {j}");
            last = (k, j);
        }
    }

    /// Readers do not wait and do not see anything half done.
    #[test]
    fn growing_under_people_who_are_reading() {
        let g: Grow<(usize, String)> = Grow::new();
        std::thread::scope(|s| {
            for _ in 0..3 {
                s.spawn(|| {
                    let mut most = 0;
                    while most < 20_000 {
                        let n = g.len();
                        assert!(n >= most, "it got shorter");
                        most = n;
                        for (i, v) in g.iter().enumerate().rev().take(50) {
                            assert!(v.0 == i && v.1.len() == i % 17);
                        }
                    }
                });
            }
            s.spawn(|| (0..20_000).for_each(|i| { g.push((i, "x".repeat(i % 17))); }));
        });
        let f: Field<i16> = Field::all(-7, 1001);
        std::thread::scope(|s| {
            for k in 0..4usize {
                let f = &f;
                s.spawn(move || (k..1001).step_by(4).for_each(|i| f.set(i, i as i16 - 500)));
            }
        });
        assert!(f.iter().enumerate().all(|(i, v)| v == i as i16 - 500));
        // two lists that belong together
        let (one, two): (Grow<u8>, Grow<u8>) = Default::default();
        one.put_by(7);
        assert!(one.is_empty() && one.get(0).is_none() && one[0] == 7);
        two.push(8);
        one.show();
        one.show();
        assert!(one.len() == 1 && one.len() == two.len());
        let b: Field<bool> = [true, false, true, true, false].into_iter().collect();
        assert!(b.at(0) && !b.at(1) && b.at(3) && !b.at(4) && b.clone() == b);
    }
}
