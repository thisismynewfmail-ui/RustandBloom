//! Peoples and what they build.
pub mod annals;
pub mod arch;
pub mod atlas;
pub mod canvas;
pub mod creed;
pub mod face;
pub mod fallen;
pub mod ground;
pub mod grow;
pub mod growth;
pub mod guild;
pub mod history;
pub mod husk;
pub mod land;
pub mod lately;
pub mod mover;
pub mod names;
pub mod over;
pub mod own;
pub mod phrase;
pub mod place;
pub mod plan;
pub mod rooms;
pub mod scheme;
pub mod shell;
pub mod site;
pub mod special;
pub mod streets;
pub mod style;
pub mod telling;
pub mod terms;
pub mod town;
pub mod trains;
pub mod ward;
pub mod ways;
pub mod wear;

#[cfg(test)]
mod tests {
    use super::arch::{builds, ARCHES, COTTAGE, COUNT};
    use super::plan::*;
    use super::style::PEOPLES;
    use crate::world::block::{fast, id, Kind, AIR};

    /// Every kind of building, for every people that builds it, at a few levels of
    /// wealth: it must stand, be reachable, and hold what it promises.
    #[test]
    fn everything_can_be_built() {
        let (mut n, mut props, mut stations) = (0, 0usize, 0usize);
        let mut slow = (0.0f32, "");
        let t0 = std::time::Instant::now();
        for a in 0..COUNT as u16 {
            for c in 0..10u8 {
                if !builds(c, a) {
                    continue;
                }
                let k = &ARCHES[a as usize];
                let t = k.tier.0 + ((c as u16 + a) % (k.tier.1 - k.tier.0 + 1) as u16) as u8;
                let t1 = std::time::Instant::now();
                let p = build(&Order { arch: a, culture: c, tier: t, seed: 7 + a as u64 * 31 + c as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
                let ms = t1.elapsed().as_secs_f32() * 1e3;
                if ms > slow.0 {
                    slow = (ms, k.name);
                }
                n += 1;
                props += p.c.props.len();
                stations += p.c.b.iter().filter(|s| **s != super::canvas::KEEP && fast()[id(**s) as usize].kind == Kind::Model).count();
                let solid = p.c.b.iter().filter(|s| **s != super::canvas::KEEP && **s != AIR).count();
                assert!(solid > 6, "{} {} is empty", PEOPLES[c as usize], k.name);
                assert!(p.c.marks.iter().any(|m| m.kind == super::canvas::MarkKind::Entry), "{} has no way in", k.name);
                for q in &p.c.props {
                    assert!(q.pos.iter().all(|v| v.is_finite()), "{}", k.name);
                }
            }
        }
        eprintln!("{n} buildings in {:.0} ms, slowest {} at {:.0} ms, {props} props, {stations} workstations", t0.elapsed().as_secs_f32() * 1e3, slow.1, slow.0);
        assert!(props > n * 10);
    }

    #[test]
    fn no_two_streets_alike() {
        let mut seen = std::collections::HashSet::new();
        for s in 0..40u64 {
            let p = build(&Order { arch: COTTAGE, culture: 0, tier: (s % 3) as u8, seed: s, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
            let mut h = p.c.w as u64;
            for b in &p.c.b {
                h = h.wrapping_mul(31).wrapping_add(*b as u64);
            }
            seen.insert(h);
        }
        assert_eq!(seen.len(), 40);
    }
}
