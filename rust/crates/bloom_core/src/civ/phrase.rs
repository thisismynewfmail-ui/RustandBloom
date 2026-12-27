//! A way of saying things that is not always the same way.
//!
//! `[this|that]` is one of the two, `{name}` is whatever is meant by it, and one may stand inside the other. So a
//! line that is written once is told in a dozen ways, and still by somebody who knows what they are talking about.

use crate::rng::Rng;

/// One of several lines, with every choice in it made and every name filled in.
pub fn phrase(r: &mut Rng, lines: &[&str], slots: &[(&str, &str)]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let l = *r.pick(lines);
    fill(&settle(l, r), slots)
}

/// The same, tidied into a sentence: a capital at the beginning of it and of every other, and a stop at the end.
pub fn sentence(r: &mut Rng, lines: &[&str], slots: &[(&str, &str)]) -> String {
    tidy(&phrase(r, lines, slots))
}

/// Make up one's mind at every `[a|b|c]`.
fn settle(s: &str, r: &mut Rng) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut o = String::with_capacity(s.len());
    while i < b.len() {
        if b[i] != '[' {
            o.push(b[i]);
            i += 1;
            continue;
        }
        // as far as the bracket that shuts this one, and not one inside it
        let (mut deep, mut j, mut from) = (0, i + 1, i + 1);
        let mut v: Vec<String> = vec![];
        while j < b.len() {
            match b[j] {
                '[' => deep += 1,
                ']' if deep == 0 => break,
                ']' => deep -= 1,
                '|' if deep == 0 => {
                    v.push(b[from..j].iter().collect());
                    from = j + 1;
                }
                _ => {}
            }
            j += 1;
        }
        v.push(b[from..j.min(b.len())].iter().collect());
        let one = r.pick(&v).clone();
        o += &settle(&one, r);
        i = j + 1;
    }
    o
}

fn fill(s: &str, slots: &[(&str, &str)]) -> String {
    let mut o = s.to_string();
    for (k, v) in slots {
        if o.contains('{') {
            o = o.replace(&format!("{{{k}}}"), v);
        }
    }
    o
}

/// Capitals where sentences begin, one space between words, no two stops, and one at the end.
pub fn tidy(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 1);
    let mut begin = true;
    let mut gap = false;
    for c in s.trim().chars() {
        if c == ' ' {
            gap = !o.is_empty();
            continue;
        }
        if matches!(c, '.' | ',') && o.ends_with('.') {
            // (somebody's name ended in one)
            gap = false;
            continue;
        }
        if gap && !matches!(c, '.' | ',' | ';' | ':' | '\n') && !o.ends_with('\n') {
            o.push(' ');
        }
        gap = false;
        if begin && c.is_alphanumeric() {
            o.extend(c.to_uppercase());
            begin = false;
        } else {
            o.push(c);
        }
        if matches!(c, '.' | '!' | '?' | '\n') {
            begin = true;
        }
    }
    if !o.is_empty() && !o.ends_with(['.', '!', '?', '\u{201D}', '"', ':', ')']) {
        o.push('.');
    }
    o
}

/// Does it read as if somebody had meant it? For tests, and for whatever comes from elsewhere: no holes, no brackets, no
/// two spaces, and something in it.
pub fn whole(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains(['{', '}', '[', ']', '|']) && !s.contains("  ") && !s.contains(" .") && !s.contains(" ,") && (!s.contains("..") || s.contains("..."))
}

/// `a` or `an`, for whatever comes after it.
pub fn an(s: &str) -> String {
    format!("{} {s}", if s.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']) { "an" } else { "a" })
}

/// A number as one says it, up to a hundred.
pub fn number(n: usize) -> String {
    const A: [&str; 20] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    const B: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    match n {
        0..=19 => A[n].into(),
        20..=99 if n % 10 == 0 => B[n / 10 - 2].into(),
        20..=99 => format!("{}-{}", B[n / 10 - 2], A[n % 10]),
        _ => n.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_told_many_ways() {
        let mut r = Rng::new(3);
        let l = ["{who} [left|was put out of {place} with [a goat|two goats]]. it [rained|snowed]"];
        let v: std::collections::HashSet<String> = (0..200).map(|_| sentence(&mut r, &l, &[("who", "wren"), ("place", "Oakham")])).collect();
        assert_eq!(v.len(), 6, "{v:?}");
        assert!(v.contains("Wren was put out of Oakham with two goats. It rained."));
        assert!(v.iter().all(|s| whole(s)));
        assert!(!whole("a {hole}") && !whole("two  spaces") && !whole(""));
        assert_eq!((tidy(" he left . she  did not"), number(41), an("axe")), ("He left. She did not.".into(), "forty-one".into(), "an axe".into()));
    }
}
