P=[
("""    pub many: FxHashMap<Id, Affine3A>,
""","""    pub many: FxHashMap<Id, Affine3A>,
    /// whoever hangs so far off in a great hall that they need no doll as long as they have none (`great_far.rs`): said anew for every picture
    pub spare: rustc_hash::FxHashSet<Id>,
"""),
("""ready: Default::default(), latest""","""ready: Default::default(), spare: Default::default(), latest"""),
("""self.latest.iter().filter(|p| self.ready.contains_key(&p.id)).map(""","""self.latest.iter().filter(|p| self.ready.contains_key(&p.id) && !self.spare.contains(&p.id)).map("""),
("""    /// A number that is another when they look different.""","""    /// Somebody for whom there is no doll (yet): the number of what they look like, that, what the tailor has made of it, and how they are. Nothing, as long as the tailor is not through.
    pub(crate) fn made(&self, id: Id) -> Option<(&PersonLook, &PersonMesh, &Puppet)> {
        let (_, look, mesh) = self.ready.get(&id)?;
        Some((&**look, &**mesh, self.latest.iter().find(|p| p.id == id)?))
    }
    pub(crate) fn made_as(&self, id: Id) -> Option<u64> {
        self.ready.get(&id).map(|r| r.0)
    }
    pub(crate) fn has_doll(&self, id: Id) -> bool {
        self.dolls.contains_key(&id)
    }
    /// A number that is another when they look different."""),
]
