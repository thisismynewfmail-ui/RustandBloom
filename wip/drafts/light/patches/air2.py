P=[
("""const HALOES_GREAT: [usize; 4] = [0, 96, 160, 224];
""","""const HALOES_GREAT: [usize; 4] = [0, 96, 160, 224];
/// Embers that go up through all of a great hall, and windows through which light comes in slanting.
const EMBERS: [usize; 4] = [0, 300, 600, 900];
const RAYS: [usize; 4] = [0, 6, 10, 14];
/// So many frames at a time are seen to cut that light.
const PASSES: usize = 16;
"""),
("""    /// smoke that hangs half way up a great hall, between these two heights: so many of it to the metre as in its middle
    pub bank: Option<[f32; 3]>,
}
""","""    /// smoke that hangs half way up a great hall, between these two heights: so many of it to the metre as in its middle
    pub bank: Option<[f32; 3]>,
    /// where light comes in slanting and stands in the air
    pub rays: Vec<Ray>,
}
/// Light that comes in through a window: its middle, the way it goes, across the window and up it (half of either), how far it is seen, how many panes there are across and up, its colour. `day`: it is the light of the
/// day, and comes in as the sun stands; `way` then only says which side of the window is within.
#[derive(Clone, Copy, Debug)]
pub struct Ray { pub at: Vec3, pub way: Vec3, pub across: Vec3, pub up: Vec3, pub long: f32, pub panes: [u8; 2], pub hue: [f32; 3], pub power: f32, pub day: bool }
"""),
("""vents: self.vents.iter().map(|v| Vent { at: p(v.at), way: way(v.way), ..*v }).collect(), ..self.clone()""","""vents: self.vents.iter().map(|v| Vent { at: p(v.at), way: way(v.way), ..*v }).collect(),
            rays: self.rays.iter().map(|r| Ray { at: p(r.at), way: way(r.way), across: way(r.across), up: way(r.up), ..*r }).collect(), ..self.clone()"""),
("""    shimmers: Vec<Gd<MeshInstance3D>>,
    baths: Vec<Gd<MeshInstance3D>>,
}""","""    shimmers: Vec<Gd<MeshInstance3D>>,
    baths: Vec<Gd<MeshInstance3D>>,
    /// (only a great hall has these) embers and slanting light, how many of the first there are just now, and whether anybody goes by in the second
    embers: (Gd<MultiMeshInstance3D>, Gd<MultiMesh>, usize),
    rays: (Gd<MultiMeshInstance3D>, Gd<MultiMesh>, Gd<ShaderMaterial>, bool),
}"""),
("""["mill_air", "mill_cloud", "mill_pool", "mill_halo", "mill_haze", "mill_bath", "mill_shimmer"]""","""["mill_air", "mill_cloud", "mill_pool", "mill_halo", "mill_haze", "mill_bath", "mill_shimmer", "mill_embers", "mill_shaft"]"""),
("""        for (i, p) in [(6, -26), (4, -24), (2, -7), (1, 3), (3, 6)] {""","""        for (i, p) in [(6, -26), (4, -24), (8, -22), (2, -7), (1, 3), (3, 6), (7, 7)] {"""),
("""        let lamps = (0..LAMPS).map(|_| {""","""        let mut many = |shape: &Gd<Mesh>, mat: &Gd<ShaderMaterial>, most: usize, data: bool| {
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_use_custom_data(data);
            mm.set_use_colors(data);
            mm.set_mesh(shape);
            mm.set_instance_count(most as i32);
            mm.set_visible_instance_count(0);
            mm.set_custom_aabb(everywhere());
            let mut n = MultiMeshInstance3D::new_alloc();
            n.set_multimesh(&mm);
            n.set_material_override(mat);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(everywhere());
            n.set_as_top_level(true);
            n.set_visible(false);
            on.add_child(&n);
            (n, mm)
        };
        let (embers, rays) = (many(&card, &m[7], EMBERS[3], false), many(&cube, &m[8], RAYS[3], true));
        let lamps = (0..LAMPS).map(|_| {"""),
("""lamps, spot, shimmers, baths: vec![],
        }""","""lamps, spot, shimmers, baths: vec![], embers: (embers.0, embers.1, 0), rays: (rays.0, rays.1, m[8].clone(), false),
        }"""),
("""    /// what has been let go of by the house itself, once: until when""","""    /// something heavy has come down: how high that has thrown whatever flies there, metres, and how fast it is still going up; and how much the lamps give way to it, 0..1
    thrown: [f32; 2],
    dips: f32,
    /// frames that go by, this frame, for the light that comes in through the windows
    passes: Vec<Vec3>,
    /// what has been let go of by the house itself, once: until when"""),
("""        self.cones.clear();
        self.pours.clear();""","""        self.cones.clear();
        self.pours.clear();
        self.passes.clear();
        // (up at a stroke, and down again within a second: a weight on a spring that stands still by itself)
        let [y, v] = self.thrown;
        const STIFF: f32 = 4.2;
        let n = (dt / 0.02).ceil().max(1.0);
        let (mut y, mut v, s) = (y, v, dt / n);
        for _ in 0..n as i32 { v -= (2.0 * STIFF * v + STIFF * STIFF * y) * s; y += v * s; }
        self.thrown = if y.abs() + v.abs() < 1e-3 { [0.0; 2] } else { [y, v] };
        self.dips *= (-dt * 5.5).exp();"""),
("""    /// How thick the air is where the eye is, 0..1; and how brightly the nearest fire burns.""","""    /// Something heavy has come down in a great hall, 1 for the great hammer: every ember in the hall jumps, and the lamps give way for a moment.
    pub fn blow(&mut self, much: f32) {
        if !self.works.as_ref().is_some_and(Works::great) { return; }
        self.thrown[1] = self.thrown[1].max(9.0 * much);
        if !self.calm { self.dips = self.dips.max(0.55 * much.min(1.0)); }
    }
    /// What is left of the light of the lamps just now, 0..1.
    pub fn steady(&self) -> f32 {
        1.0 - self.dips
    }
    /// Somebody goes by there, in a frame. It counts where light comes in through a window: they keep it from what is behind them.
    pub fn passes(&mut self, at: Vec3) {
        let Some(w) = self.works.as_ref().filter(|w| !w.rays.is_empty()) else { return };
        if self.passes.len() < PASSES && w.rays.iter().any(|r| { let v = at - r.at; v.dot(r.way) > -1.0 && v.length() < r.long }) { self.passes.push(at); }
    }
    /// How thick the air is where the eye is, 0..1; and how brightly the nearest fire burns."""),
("""if hall { q.reaches } else { 0.0 }, 0.0, 0.0),""","""if hall { q.reaches } else { 0.0 }, if hall { q.wet } else { 0.0 }, if hall { self.thrown[0].max(0.0) * 0.55 } else { 0.0 }),"""),
("""        // ---- lamps on machines: a light without a shadow for the nearest, and a halo for each
        let eye = self.eye;""","""        // ---- embers all through a great hall, and the light in its windows
        let up = if hall { (EMBERS[self.fine] as f32 * q.swarm.clamp(0.0, 1.0)) as usize } else { 0 };
        if up != n.embers.2 { n.embers.2 = up; n.embers.1.set_visible_instance_count(up as i32); n.embers.0.set_visible(up > 0); }
        if !self.passes.is_empty() || n.rays.3 {
            let mut p = PackedVector4Array::new();
            for i in 0..PASSES { p.push(self.passes.get(i).map_or(Vector4::ZERO, |a| v4(*a, 0.62))); }
            n.rays.3 = !self.passes.is_empty();
            n.rays.2.set_shader_parameter("passes", &p.to_variant());
        }
        // ---- lamps on machines: a light without a shadow for the nearest, and a halo for each
        let eye = self.eye;"""),
("""        // ---- baths, and the air that trembles over the nearest
        if self.moved {
            self.moved = false;""","""        // (the windows nearest to the eye, where not all of them can be paid for)
        if self.moved || hall && n.rays.0.is_visible() != (self.fine > 0 && q.rays > 0.0) {
            let mut all: Vec<&Ray> = w.iter().flat_map(|w| &w.rays).filter(|_| self.fine > 0 && q.rays > 0.0).collect();
            all.sort_by(|a, b| a.at.distance_squared(eye).total_cmp(&b.at.distance_squared(eye)));
            all.truncate(RAYS[self.fine]);
            for (i, r) in all.iter().enumerate() {
                n.rays.1.set_instance_transform(i as i32, Transform3D::new(Basis::from_cols(conv::v3(r.across * 2.0), conv::v3(r.way * r.long), conv::v3(r.up * 2.0)), conv::v3(r.at)));
                n.rays.1.set_instance_color(i as i32, Color::from_rgb(r.hue[0], r.hue[1], r.hue[2]));
                n.rays.1.set_instance_custom_data(i as i32, Color::from_rgba(r.panes[0] as f32, r.panes[1] as f32, r.power * q.rays, (i as f32 + 1.0) * if r.day { -1.0 } else { 1.0 }));
            }
            n.rays.1.set_visible_instance_count(all.len() as i32);
            n.rays.0.set_visible(!all.is_empty());
        }
        // ---- baths, and the air that trembles over the nearest
        if self.moved {
            self.moved = false;"""),
]
