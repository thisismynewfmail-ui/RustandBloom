//! (to come)
use glam::{Vec2, Vec3};
/// Something painted: corners, what is painted on them, and three of them to each face.
#[derive(Clone, Debug, Default)]
pub struct Skin {
    pub pos: Vec<Vec3>,
    pub uv: Vec<Vec2>,
    pub tint: Vec<[u8; 4]>,
    pub idx: Vec<u32>,
    pub w: i32,
    pub h: i32,
    pub px: Vec<[u8; 4]>,
}
impl Skin {
    pub fn texel(&self, uv: Vec2) -> [u8; 4] {
        let (x, y) = (((uv.x * self.w as f32) as i32).clamp(0, self.w - 1), ((uv.y * self.h as f32) as i32).clamp(0, self.h - 1));
        self.px[(y * self.w + x) as usize]
    }
    /// The same cut into smaller pieces: no edge longer than so many metres. What is to be bent needs somewhere to bend.
    pub fn finer(&self, long: f32) -> Skin {
        let mut s = self.clone();
        let mut todo: Vec<[u32; 3]> = s.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        let mut done = Vec::with_capacity(s.idx.len() * 2);
        while let Some(t) = todo.pop() {
            let e = [0, 1, 2].map(|i| (s.pos[t[i] as usize] - s.pos[t[(i + 1) % 3] as usize]).length());
            let k = (0..3).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap_or(0);
            if e[k] <= long { done.extend(t); continue; }
            let (a, b, c) = (t[k] as usize, t[(k + 1) % 3] as usize, t[(k + 2) % 3]);
            let m = s.pos.len() as u32;
            s.pos.push((s.pos[a] + s.pos[b]) * 0.5);
            s.uv.push((s.uv[a] + s.uv[b]) * 0.5);
            s.tint.push(s.tint[a]);
            todo.push([a as u32, m, c]);
            todo.push([m, b as u32, c]);
        }
        s.idx = done;
        s
    }
}
