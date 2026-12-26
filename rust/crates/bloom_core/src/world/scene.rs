//! The scene behind the title: a chapel that something has grown through.

use super::block::*;
use super::chunk::{Column, Store};
use super::light;
use super::props::{p, Prop};
use crate::noise::fbm2;
use crate::rng::hash01;
use std::sync::Arc;

/// Where the middle of the scene stands in its own small world.
pub const MID: [i32; 3] = [16, 64, 16];

struct Set {
    c: Vec<Column>,
    props: Vec<Prop>,
}
impl Set {
    /// Scene coordinates: x right, y up from the floor, z toward the viewer.
    fn put(&mut self, x: i32, y: i32, z: i32, s: State) {
        let (wx, wy, wz) = (x + MID[0], y + MID[1], z + MID[2]);
        if let Some(c) = self.c.iter_mut().find(|c| c.cx == wx >> 5 && c.cz == wz >> 5) {
            c.set(wx & 31, wy, wz & 31, s);
        }
    }
    fn fill(&mut self, a: [i32; 3], b: [i32; 3], s: State) {
        for y in a[1]..=b[1] {
            for z in a[2]..=b[2] {
                for x in a[0]..=b[0] {
                    self.put(x, y, z, s);
                }
            }
        }
    }
    fn stand(&mut self, k: u16, x: f32, y: f32, z: f32, yaw: f32) {
        let id = self.props.len() as u32 + 1;
        self.props.push(Prop { id, kind: k, pos: [x + MID[0] as f32, y + MID[1] as f32, z + MID[2] as f32], yaw, culture: 1, tier: 3, seed: id * 77, fill: 1.0, owner: 0 });
    }
}

pub fn chapel() -> Arc<Store> {
    let mut s = Set { c: (-1..=1).flat_map(|z| (-1..=1).map(move |x| Column::empty(x, z))).collect(), props: vec![] };
    let rag = |x: i32, z: i32, k: i64| hash01(11, &[x as i64, z as i64, k]);
    // a floor of chequered stone, heaved apart by roots
    for z in -13..=7 {
        for x in -11..=13 {
            let wild = fbm2(3, x as f32 * 0.17 + 4.0, z as f32 * 0.17, 3) + if x < -2 { 0.22 } else { -0.05 };
            let base = if wild > 0.30 { GRASS } else if wild > 0.20 { MOSSY_COBBLE } else if (x + z) & 1 == 0 { MARBLE } else { BLACK_MARBLE };
            s.fill([x, -3, z], [x, -1, z], DIRT);
            s.put(x, 0, z, base);
            if base == GRASS {
                let r = rag(x, z, 1);
                let g = if r < 0.16 { POPPY } else if r < 0.28 { DAISY } else if r < 0.38 { CORNFLOWER } else if r < 0.70 { SHORT_GRASS } else if r < 0.80 { TALL_GRASS } else { AIR };
                s.put(x, 1, z, g);
            }
        }
    }
    // pillars down either side, the far ones whole, the near ones broken
    for (i, z) in [-10, -6, -2].into_iter().enumerate() {
        for x in [-7, 7] {
            let top = if i == 2 && x < 0 { 4 } else { 9 };
            s.fill([x, 1, z], [x, top, z], GOTHIC_BRICK);
            s.put(x, 1, z, GOTHIC_TRIM);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                s.put(x + dx, 1, z + dz, st(GOTHIC_TRIM, shape::SLAB));
                if top == 9 {
                    s.put(x + dx, 9, z + dz, st(GOTHIC_TRIM, shape::SLAB_TOP));
                }
            }
        }
        // a rib from pillar to pillar: stone where it was built, bone where it was mended
        if i < 2 {
            for x in -7..=7 {
                let y = 10 + (4.0 * (1.0 - (x as f32 / 7.0).powi(2)).max(0.0).sqrt()) as i32;
                if (3..=5).contains(&x) && i == 1 {
                    continue;
                }
                s.fill([x, y, z], [x, y + 1, z], if x > 1 { BIO_RIB } else { GOTHIC_BRICK });
            }
        }
    }
    // the great window, half of it still in lead
    s.fill([-9, 1, -13], [9, 15, -13], GOTHIC_BRICK);
    for x in -4i32..=4 {
        let top = 11 - (x.abs() * x.abs()) / 4 + if x == 0 { 1 } else { 0 };
        for y in 3..=top {
            let gone = rag(x, y, 4) < 0.22 + 0.05 * (y as f32 - 6.0).max(0.0);
            let b = if x.abs() == 2 && y < 10 { GOTHIC_TRIM } else if gone { AIR } else { STAINED };
            s.put(x, y, -13, b);
        }
    }
    for x in -9i32..=9 {
        let cut = 15 - (fbm2(9, x as f32 * 0.4, 0.0, 2).abs() * 9.0) as i32;
        if x.abs() > 5 {
            s.fill([x, cut, -13], [x, 16, -13], AIR);
        }
    }
    // what has come up through the wall on the right
    for i in 0..26 {
        let t = i as f32 / 25.0;
        let (x, y, z) = (9.0 - 3.2 * (t * 4.4).sin() * (1.0 - t * 0.4), 0.5 + 13.0 * t, -11.0 + 5.5 * t);
        let (x, y, z) = (x.round() as i32, y as i32, z.round() as i32);
        s.fill([x, y, z], [x + 1, y, z + 1], if i % 3 == 0 { BIO_SPINE } else { BIO_CONDUIT });
        if i % 4 == 1 {
            for k in 1..4 {
                s.put(x - k, y + 1 - k / 3, z + 1, st(BIO_BONE, if k == 3 { shape::SLAB } else { shape::CUBE }));
            }
        }
    }
    s.fill([8, 1, -9], [11, 3, -5], RUST_HEAVY);
    s.fill([8, 4, -8], [10, 5, -6], BIO_PLATE);
    s.put(7, 2, -7, BIO_EYE);
    s.put(8, 3, -4, PIPES);
    s.put(9, 2, -4, VENT);
    for (x, z, n) in [(5, -5, 5), (6, -8, 4), (4, -9, 6)] {
        s.fill([x, 12 - n, z], [x, 12, z], CHAIN);
    }
    s.fill([3, 13, -10], [7, 13, -4], st(IRON, shape::SLAB));
    // a cherry tree where the pews were
    s.fill([-5, 1, -5], [-5, 6, -5], CHERRY_LOG);
    s.fill([-6, 5, -5], [-6, 7, -5], CHERRY_LOG);
    s.fill([-4, 6, -6], [-4, 8, -6], CHERRY_LOG);
    for y in 6..=11 {
        for z in -10..=-1 {
            for x in -11..=0 {
                let d = ((x + 5) as f32 / 4.6).powi(2) + ((y - 8) as f32 / 2.6).powi(2) + ((z + 5) as f32 / 4.2).powi(2);
                if d < 0.85 + 0.35 * rag(x * 3 + y, z, 5) && !matches!((x, y, z), (-5, 6, -5) | (-6, 6..=7, -5) | (-4, 6..=8, -6)) {
                    s.put(x, y, z, LEAVES_CHERRY);
                }
            }
        }
    }
    // still water where the font overflowed
    for (x, z) in [(-1, -4), (0, -4), (1, -4), (-1, -5), (0, -5), (1, -5), (2, -5), (0, -6), (1, -6)] {
        s.put(x, 0, z, WATER);
        s.put(x, -1, z, BLACK_MARBLE);
    }
    s.put(-1, 1, -7, st(LILY, 0));
    s.put(-1, 0, -7, WATER);
    // small lights
    s.put(6, 1, -1, LANTERN);
    s.put(-6, 1, 0, CANDLE);
    s.put(5, 7, -5, LANTERN);
    s.put(-3, 2, -12, GLOWCAP);
    s.put(-3, 1, -12, MOSS);
    for (x, y) in [(-8, 8), (-8, 7), (-8, 6), (-7, 10), (-6, 11), (-6, 10), (6, 11), (6, 10), (5, 12)] {
        s.put(x, y, -12, st(VINE, 0));
    }
    s.stand(p::CANDLES, 4.6, 1.0, -2.6, 0.4);
    s.stand(p::PEW, -2.6, 1.0, -8.6, 0.25);
    s.stand(p::PEW, 2.4, 1.0, -8.2, -0.10);
    s.stand(p::STATUE, -8.4, 1.0, -8.4, -0.6);
    s.stand(p::TOY, 0.5, 1.0, -1.9, 0.8);
    s.stand(p::TOMBSTONE, -3.2, 1.0, -2.2, 0.2);
    s.stand(p::VASE, 1.2, 1.0, -9.6, 0.0);
    s.stand(p::BOOK_STACK, 4.0, 1.0, -0.7, 0.7);

    let store = Store::default();
    for q in s.props {
        let k = ((q.pos[0].floor() as i32) >> 5, (q.pos[2].floor() as i32) >> 5);
        if let Some(c) = s.c.iter_mut().find(|c| (c.cx, c.cz) == k) {
            c.props.push(q);
        }
    }
    for mut c in s.c {
        c.rebuild_top();
        store.insert(c);
    }
    let store = Arc::new(store);
    // a ring of empty air so that the edges are lit too
    for z in -2..=2 {
        for x in -2..=2 {
            if store.col(x, z).is_none() {
                store.insert(Column::empty(x, z));
            }
        }
    }
    let mut sc = light::Scratch::default();
    for z in -1..=1 {
        for x in -1..=1 {
            if let Some(n) = around(&store, x, z) {
                let l = light::solve(&n, &mut sc);
                n[4].write().light = l;
            }
        }
    }
    store
}

/// A column with its eight neighbours, as the light and the mesher want them.
pub fn around(store: &Store, x: i32, z: i32) -> Option<[super::chunk::ColRef; 9]> {
    let v: Option<Vec<_>> = (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))).map(|(a, b)| store.col(x + a, z + b)).collect();
    v?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_chapel_stands() {
        let s = chapel();
        let n = around(&s, 0, 0).expect("all there");
        let m = super::super::mesh::build(&n, 2).expect("something to see");
        assert!(m.solid.idx.len() > 9000 && !m.cut.idx.is_empty());
        assert_eq!(id(s.get(MID[0] - 5, MID[1] + 2, MID[2] - 5).expect("loaded")), CHERRY_LOG);
        assert!(!n[4].read().props.is_empty());
    }
}
