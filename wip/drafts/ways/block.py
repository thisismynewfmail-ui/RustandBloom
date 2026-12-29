p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_godot/src/cast.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''    /// The middle of somebody's face, however large a head they have and whichever way it lies.
    pub fn face(&self, id: Id) -> Option<Vec3> {
        let (d, t) = (self.dolls.get(&id)?, self.head(id)?);
''','''    /// Of whoever is a block, and of nobody else: its middle, and how far that is from where it rests. (Their bones are where they would be if they were anybody still: words that went by those hung
    /// in the air a pace beside a plate.)
    fn block(&self, id: Id) -> Option<(Vec3, f32)> {
        let d = self.dolls.get(&id)?;
        d.rig.bind().figure()?.pressed.as_ref()?;
        let (lo, hi) = d.boxed()?;
        let (h, m) = ((hi - lo) * 0.5, d.node.matrix3);
        Some((d.node.transform_point3((lo + hi) * 0.5), m.x_axis.y.abs() * h.x + m.y_axis.y.abs() * h.y + m.z_axis.y.abs() * h.z))
    }
    /// The middle of somebody's face, however large a head they have and whichever way it lies.
    pub fn face(&self, id: Id) -> Option<Vec3> {
        if let Some((mid, _)) = self.block(id) { return Some(mid); }
        let (d, t) = (self.dolls.get(&id)?, self.head(id)?);
''')
sub('''    pub fn crown(&self, id: Id) -> Option<Vec3> {
        let d = self.dolls.get(&id)?;
''','''    pub fn crown(&self, id: Id) -> Option<Vec3> {
        if let Some((mid, high)) = self.block(id) { return Some(mid + Vec3::Y * (high + 0.12)); }
        let d = self.dolls.get(&id)?;
''')
sub('''    pub fn at(&self, id: Id) -> Option<(Vec3, f32)> {
        let d = self.dolls.get(&id)?;
''','''    pub fn at(&self, id: Id) -> Option<(Vec3, f32)> {
        if let Some((mid, high)) = self.block(id) { return Some((mid - Vec3::Y * high, high * 2.0)); }
        let d = self.dolls.get(&id)?;
''')
open(p,'w').write(s)
