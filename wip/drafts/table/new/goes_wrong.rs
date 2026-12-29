
// ------------------------------------------------------------------------------------------------ what goes wrong

/// A time in which something may go wrong at the table without getting in anybody's way: from when to when, and what is free for so long.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    pub a: f32,
    pub b: f32,
    /// which of their hands, left and right, lie on the cloth, and nobody wants anything of them
    pub hands: [bool; 2],
    /// the arm that is still on them and that the machine has hold of, and where its wrist is (as the table is measured): the other hand may come after it
    pub held: Option<(usize, Vec3)>,
    /// how far they lean over for all of that time, in degrees; and whether they may sit otherwise for a moment
    pub leans: f32,
    pub trunk: bool,
    /// nobody has anything to do with her head
    pub cup: bool,
    /// the lamp by which the work is done, where that is neither the table's own nor a [`cradle::lamp`]
    pub lamp: Option<usize>,
}
impl Gap {
    /// Nobody wants anything of anybody from `a` to `b`.
    pub fn new(a: f32, b: f32) -> Gap {
        Gap { a, b, hands: [true; 2], held: None, leans: 0.0, trunk: true, cup: true, lamp: None }
    }
    /// The same, with the machine at that arm of theirs: its wrist is held there, and they lean over so far for it.
    pub fn at_the_arm(a: f32, b: f32, side: usize, wrist: Vec3, leans: f32) -> Gap {
        Gap { hands: [side != 0, side != 1], held: Some((side, wrist)), leans, trunk: false, ..Gap::new(a, b) }
    }
}
/// What can go wrong at any table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mishap {
    /// the light goes down to a thread, and comes again
    Gutters,
    /// a hand of theirs comes out from under its strap, goes up to where she used to be, and finds nobody there
    Feels,
    /// one hand holds on to the other arm, as one holds on to somebody who is being taken away
    HoldsOn,
    /// the lock of the cup slips, and her head nods; and it is wound up again, a tooth at a time
    Nods,
    /// their heels drum on the rest
    Drums,
    /// a lead arcs at the collar, and everything over there shuts at once
    Arcs,
    /// she has not thought of it for a moment, and it goes over forwards; and then she thinks of it
    Lolls,
}
impl Mishap {
    /// How long it takes, in seconds.
    pub fn long(self) -> f32 {
        match self { Mishap::Gutters => 1.9, Mishap::Feels => 5.4, Mishap::HoldsOn => 4.6, Mishap::Nods => 3.2, Mishap::Drums => 2.3, Mishap::Arcs => 1.7, Mishap::Lolls => 4.0 }
    }
}
/// One of these, or two (`most`: how many at the most), as the dice have it and as she takes things, each in a gap in which there is room for it. Says what, from when to when, and with which hand
/// (0 theirs left, 1 theirs right, 2 none).
pub fn goes_wrong(s: &mut Score, rig: &Rig, q: &Table, j: &Job, temper: Temper, gaps: &[Gap], most: usize) -> Vec<(Mishap, f32, f32, usize)> {
    use Mishap::*;
    let she = q.she && j.awake;
    const ALL: [Mishap; 7] = [Gutters, Feels, HoldsOn, Nods, Drums, Arcs, Lolls];
    let mut w: [f32; 7] = match temper {
        Temper::Fights => [1.0, 0.6, 4.0, 0.8, 4.0, 1.2, 0.3],
        Temper::Pleads => [1.0, 3.0, 3.0, 1.0, 0.8, 0.8, 0.8],
        Temper::Bargains => [1.0, 2.0, 2.5, 1.0, 1.0, 1.0, 0.8],
        Temper::Proud => [1.2, 2.5, 0.6, 2.5, 0.3, 1.0, 0.5],
        Temper::Numb => [1.2, 1.0, 0.2, 2.5, 0.0, 1.2, 4.0],
        Temper::Talks => [1.0, 1.5, 0.8, 1.2, 1.5, 1.0, 3.0],
        Temper::Warns => [1.0, 1.0, 1.5, 1.0, 2.5, 1.5, 1.0],
        _ => [1.0; 7],
    };
    // (whoever is not awake, or not there, does nothing by themselves)
    if !she { for i in [1, 2, 4] { w[i] = 0.0; } }
    if !q.she { w[3] = 0.0; }
    if !q.trunk { for i in [1, 2, 4, 5, 6] { w[i] = 0.0; } }
    if j.has & (Part::LegL.bit() | Part::LegR.bit()) == 0 { w[4] = 0.0; }
    let n = 1 + s.dice.below(most.max(1));
    let mut out: Vec<(Mishap, f32, f32, usize)> = vec![];
    for _ in 0..24 {
        if out.len() >= n || w.iter().all(|x| *x <= 0.0) { break; }
        let i = s.dice.weighted(&w);
        let (m, long) = (ALL[i], ALL[i].long());
        // ---- where there is room for it; and with which hand
        let mut fits: Vec<(Gap, usize)> = vec![];
        for g in gaps.iter().filter(|g| g.b - g.a >= long + 0.1) {
            match m {
                Gutters => if g.lamp.is_some() || q.alight(rig).is_some() { fits.push((*g, 2)); },
                Feels => for side in 0..2 { if g.hands[side] && q.arms[side] { fits.push((*g, side)); } },
                HoldsOn => if let Some((held, wrist)) = g.held { let side = 1 - held; if g.hands[side] && q.arms[side] && q.within(side, wrist, g.leans).is_some() { fits.push((*g, side)); } },
                Nods => if g.cup { fits.push((*g, 2)); },
                Drums => fits.push((*g, 2)),
                Arcs => fits.push((*g, 2)),
                Lolls => if g.trunk { fits.push((*g, 2)); },
            }
        }
        if fits.is_empty() { w[i] = 0.0; continue; }
        let (g, side) = fits[s.dice.below(fits.len())];
        let t = s.dice.range(g.a, g.b - long);
        if out.iter().any(|o| t < o.2 + 0.5 && t + long > o.1 - 0.5) { continue; }
        w[i] = 0.0;
        match m {
            Gutters => q.gutters(s, rig, t, g.lamp),
            Feels => q.feels(s, side, t),
            HoldsOn => q.holds_on(s, side, t, g.held.expect("it is held").1, g.leans),
            Nods => q.nods(s, rig, t),
            Drums => q.drums(s, t, j.has),
            Arcs => q.arcs(s, t, g),
            Lolls => q.lolls(s, t, g.leans),
        }
        out.push((m, t, t + long, side));
    }
    out
}
