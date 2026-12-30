P=[
("""    halls: FxHashMap<u64, Hall>,
    /// (for""","""    halls: FxHashMap<u64, Hall>,
    /// small ones that stand as a great one stands ([`Floor::twin`]): of which one, and what is drawn of it
    twins: FxHashMap<u64, (u64, Gd<MeshInstance3D>)>,
    /// (for"""),
("""    /// Take away whatever is not wanted any more.
    pub fn keep(&mut self, f: impl Fn(u64) -> bool) {""","""    /// One of them once more, small, as in a glass case. It has no numbers of its own and is not worked out: it reads those of the great one, and so does at every moment what that one does, with the same person in it and in
    /// the light that one stands in. Says whether it is there: the great one has to stand, and when that goes this goes with it.
    pub fn twin(&mut self, key: u64, of: u64, at: &Affine3A, scale: f32, on: &mut Gd<Node3D>) -> bool {
        let Some(s) = self.stands.get(&of) else { return false };
        let first = s.first as f32;
        let q = self.twins.entry(key).or_insert_with(|| {
            let part = |mesh: &Gd<ArrayMesh>, lo: Vec3, hi: Vec3| {
                let mut n = MeshInstance3D::new_alloc();
                n.set_mesh(mesh);
                n.set_instance_shader_parameter("first", &first.to_variant());
                n.set_custom_aabb(Aabb::new(conv::v3(lo), conv::v3(hi - lo)));
                n.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
                n
            };
            let mut n = part(&s.model.mesh, s.model.lo, s.model.hi);
            for (m, lo, hi) in &s.model.cuts { n.add_child(&part(m, *lo, *hi)); }
            on.add_child(&n);
            (of, n)
        });
        q.1.set_transform(conv::xf(at, scale));
        true
    }
    /// Take away whatever is not wanted any more.
    pub fn keep(&mut self, f: impl Fn(u64) -> bool) {"""),
("""        // (and the light of a hall in which nothing stands any more)""","""        let stands = &self.stands;
        self.twins.retain(|k, (of, n)| { let stays = f(*k) && stands.contains_key(of); if !stays { n.queue_free(); } stays });
        // (and the light of a hall in which nothing stands any more)"""),
]
