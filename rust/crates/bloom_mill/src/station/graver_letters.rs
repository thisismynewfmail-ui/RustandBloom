//! Handwriting: every letter as a line that a point goes along, and what a name looks like in the hand of whoever has signed with it.
//!
//! A letter is written on a grid: the line one writes on is at 0, small letters are 5 high, tall ones 9, and what hangs goes down to -4. Strokes are parted by a stroke of the pen that leaves no line (`/`).

use crate::dice::Dice;
use glam::Vec2;

/// A letter, and how it is written; small ones are joined to the next, if they end on the right.
#[rustfmt::skip]
const LETTERS: &[(char, &str)] = &[
    ('a', "5,4 2,5 0,2 2,0 5,2 5,5 5,1 7,1"), ('b', "0,2 2,9 1,0 4,0 5,3 3,5 1,3"), ('c', "5,4 2,5 0,2 2,0 5,1"), ('d', "5,4 2,5 0,2 2,0 5,2 6,9 5,1 7,1"),
    ('e', "0,2 4,3 3,5 1,4 1,1 3,0 5,1"), ('f', "0,1 4,8 2,9 1,-4 3,1 5,1"), ('g', "5,4 2,5 0,2 2,0 5,2 5,5 4,-4 1,-3 6,1"), ('h', "0,2 2,9 1,0 1,3 4,5 5,1 7,1"),
    ('i', "0,1 2,5 2,0 4,1/2,7 2,8"), ('j', "0,2 3,5 2,-4 0,-3 4,1/3,7 3,8"), ('k', "0,2 2,9 1,0 1,3 4,5 2,2 5,0 6,1"), ('l', "0,2 3,9 1,1 4,0"),
    ('m', "0,2 1,5 1,0 1,3 3,5 4,0 4,3 6,5 7,1 9,1"), ('n', "0,2 1,5 1,0 1,3 4,5 5,1 7,1"), ('o', "4,5 1,4 1,1 4,0 5,3 3,5 6,4"), ('p', "0,2 1,5 0,-4 1,3 4,5 5,2 1,0"),
    ('q', "5,4 2,5 0,2 2,0 5,2 5,5 4,-4 7,-1"), ('r', "0,2 1,5 1,0 1,3 4,5"), ('s', "0,1 3,5 2,3 4,1 1,0 5,0"), ('t', "0,2 2,8 1,1 4,0/0,5 4,5"),
    ('u', "0,2 1,5 1,1 4,0 5,5 5,1 7,1"), ('v', "0,3 1,5 2,0 5,5 7,4"), ('w', "0,3 1,5 2,0 4,4 5,0 7,5 9,4"), ('x', "0,4 2,5 4,0 6,1/5,5 0,0"),
    ('y', "0,3 1,5 2,1 5,2 5,5 4,-4 1,-3 6,1"), ('z', "0,4 4,5 0,0 5,0"),
    ('A', "0,0 4,9 6,0/1,3 6,3"), ('B', "1,0 1,9 5,8 4,5 1,5 6,3 4,0 0,0"), ('C', "7,7 4,9 0,5 2,0 7,2"), ('D', "1,0 1,9 5,8 7,4 4,0 0,0"),
    ('E', "6,8 2,9 1,6 4,5 0,2 3,0 6,2"), ('F', "0,8 6,9 3,9 2,0/1,5 5,5"), ('G', "7,7 4,9 0,5 3,0 7,3 4,4 7,4 7,-2"), ('H', "1,9 0,0/7,9 6,0/0,5 7,5"),
    ('I', "1,8 4,9 3,1 0,0"), ('J', "2,8 6,9 4,-2 0,-1"), ('K', "1,9 0,0/6,9 1,4 6,0"), ('L', "4,8 2,9 1,1 0,0 6,1"),
    ('M', "0,0 2,9 4,3 7,9 8,0"), ('N', "0,0 1,9 5,0 7,9"), ('O', "5,9 0,6 1,1 5,0 7,5 5,9"), ('P', "0,0 1,9 6,8 5,4 1,4"),
    ('Q', "5,9 0,6 1,1 5,0 7,5 5,9/4,2 8,-1"), ('R', "0,0 1,9 6,8 5,5 1,4 7,0"), ('S', "6,8 3,9 1,7 5,3 3,0 0,1"), ('T', "0,8 7,9/4,9 3,0"),
    ('U', "0,9 0,2 3,0 6,2 7,9 7,0"), ('V', "0,9 3,0 7,9"), ('W', "0,9 2,0 5,7 6,0 9,9"), ('X', "0,9 7,0/7,9 0,0"),
    ('Y', "0,9 3,5 7,9/3,5 2,0"), ('Z', "0,8 7,9 0,0 7,1"),
    ('-', "0,3 4,3"), ('.', "1,0 1,1"), ('\'', "1,9 1,7"),
];
/// How wide a letter is that nobody has written down here, and the room between two words.
const GAP: f32 = 4.5;

/// A line of writing: strokes, each from point to point, in units of the grid, from the left; and how wide it is altogether. The hand goes by `seed`: how far it leans, how large its loops are, how it ends.
pub fn written(word: &str, seed: u64) -> (Vec<Vec<Vec2>>, f32) {
    let mut d = Dice::new(seed ^ 0x51A7);
    let (lean, tall, wide, swell) = (d.range(0.08, 0.42), d.range(0.92, 1.25), d.range(0.86, 1.14), d.range(0.0, 0.5));
    let mut out: Vec<Vec<Vec2>> = vec![];
    let mut x = 0.0;
    let mut joined = false;
    for c in word.chars() {
        let Some((_, how)) = LETTERS.iter().find(|q| q.0 == c) else { x += GAP * wide; joined = false; continue };
        let small = c.is_lowercase();
        let k = if small { 1.0 } else { 1.0 + swell * 0.4 };
        let mut right: f32 = 0.0;
        for (n, stroke) in how.split('/').enumerate() {
            let v: Vec<Vec2> = stroke.split(' ').map(|p| { let (a, b) = p.split_once(',').expect("two numbers"); Vec2::new(a.parse::<f32>().expect("a number"), b.parse::<f32>().expect("a number")) }).map(|p| {
                right = right.max(p.x);
                let y = p.y * tall * k * if p.y < 0.0 { 1.0 + swell } else { 1.0 };
                Vec2::new(x + p.x * wide * k + y * lean + d.range(-0.22, 0.22), y + d.range(-0.22, 0.22))
            }).collect();
            // (a small letter goes on from where the last one ended; the pen is not lifted for that)
            if n == 0 && small && joined { let last = out.last_mut().expect("there is one before it"); last.extend(v.into_iter().skip(if c == 'a' || c == 'c' || c == 'd' || c == 'g' || c == 'o' || c == 'q' { 0 } else { 1 })); } else { out.push(v); }
        }
        // (what has a dot or a bar is finished before it goes on: and then it begins anew)
        joined = small && !how.contains('/') && !matches!(c, 'b' | 'p');
        x += (right + if small { 0.2 } else { 1.0 }) * wide * k;
    }
    // ---- and under it a stroke, as whoever makes who is used to being obeyed
    if !out.is_empty() && d.chance(0.6) {
        let (a, b) = (d.range(0.0, 0.3) * x, (d.range(0.8, 1.08) * x).min(x + 5.0));
        let y = d.range(-5.4, -4.2);
        out.push(vec![Vec2::new(b, y + 1.6), Vec2::new((a + b) * 0.5, y), Vec2::new(a, y - 0.3), Vec2::new(a + 2.0, y - 1.3), Vec2::new((a + b) * 0.62, y - 0.7)]);
    }
    (out, x)
}
/// For whoever cannot be read, or has not said who they are: loops, as doctors make them.
pub fn scrawled(seed: u64) -> (Vec<Vec<Vec2>>, f32) {
    let mut d = Dice::new(seed ^ 0x5C2A);
    let n = d.int(5, 8);
    let mut v = vec![Vec2::new(0.0, 1.0), Vec2::new(2.0, d.range(8.0, 11.0)), Vec2::new(3.0, 0.0)];
    let mut x = 3.0;
    for i in 0..n {
        let up = if i % 3 == 2 { d.range(6.0, 9.0) } else { d.range(2.0, 5.0) };
        v.push(Vec2::new(x + d.range(1.0, 2.0), up));
        v.push(Vec2::new(x + d.range(2.2, 3.4), if i % 4 == 3 { d.range(-4.0, -2.0) } else { d.range(0.0, 0.8) }));
        x += d.range(2.6, 4.2);
    }
    v.push(Vec2::new(x + 9.0, d.range(0.5, 2.5)));
    (vec![v, vec![Vec2::new(x * 0.9, -3.0), Vec2::new(x * 0.2, -3.8)]], x + 9.0)
}
/// No more than so many straight pieces: wherever leaving out a point changes the line least, it is left out.
pub fn thinned(strokes: &[Vec<Vec2>], most: usize) -> Vec<Vec<Vec2>> {
    let mut v: Vec<Vec<Vec2>> = strokes.to_vec();
    let pieces = |v: &[Vec<Vec2>]| v.iter().map(|s| s.len().saturating_sub(1)).sum::<usize>();
    while pieces(&v) > most {
        let mut best = (f32::MAX, 0, 0);
        for (i, s) in v.iter().enumerate() {
            for j in 1..s.len().saturating_sub(1) {
                let (a, b, c) = (s[j - 1], s[j], s[j + 1]);
                let k = (b - a).perp_dot(c - a).abs();
                if k < best.0 { best = (k, i, j); }
            }
        }
        if best.0 == f32::MAX { v.pop(); } else { v[best.1].remove(best.2); }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter there is can be written, stays on its line, and a name of twenty letters is not longer than the paper has pieces for.
    #[test]
    fn whoever_signs_can_be_read() {
        for c in ('a'..='z').chain('A'..='Z') { assert!(LETTERS.iter().any(|q| q.0 == c), "nobody can write {c}"); }
        for (i, w) in ["Elsie Brandt", "Marigold", "Quixwyzz Fjordvamp", "O'Kj-Bly Xaver Zudec"].into_iter().enumerate() {
            let (v, wide) = written(w, i as u64);
            assert!(wide > 10.0 && !v.is_empty());
            for p in v.iter().flatten() { assert!((-8.0..14.5).contains(&p.y) && (-4.0..wide + 8.0).contains(&p.x), "{w}: {p}"); }
            for most in [96, 56] { assert!(thinned(&v, most).iter().map(|s| s.len() - 1).sum::<usize>() <= most); }
        }
        // two hands are two hands
        assert_ne!(written("Marigold", 1).0, written("Marigold", 2).0);
        assert!(scrawled(3).1 > 10.0);
    }
}
