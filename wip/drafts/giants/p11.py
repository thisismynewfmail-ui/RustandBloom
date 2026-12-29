import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
R=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/station/tower.rs'
t=open(R).read()
def sub(x,y):
    global t
    assert t.count(x)==1,(t.count(x),x[:110]); t=t.replace(x,y)
sub('''/// It is not let fall. It comes down as a lift does''','''/// How high somebody reaches who sits on the anvil and has been folded so far (0.8: they still hold their head up; 1: as far as they go), with their hair, from the floor.
fn reaches(tall: f32, fold: f32) -> f32 {
    let (fig, k, seat) = (crate::body::Figure::new(tall), tall / 1.65, glam::Affine3A::IDENTITY);
    let free = fig.pose(&crate::body::Held { seat, fold, ..Default::default() }, 0.0);
    let b = crate::squash::between(&free, &crate::squash::folded(&fig.build, 63, seat), fold);
    BED + 0.30 * k + b.at[J::Head as usize].translation.y + 0.19 * k
}

/// It is not let fall. It comes down as a lift does''')
sub('''    let head = BED + room.all.y * 1.94;
''','''    let (up, down) = (reaches(j.tall, 0.80), reaches(j.tall, 1.0));
''')
sub('''s.go(it.jaw, Dof::Y, b(7.0), secs(5.6), edge(head + 0.02), Ease::Oil);''','''s.go(it.jaw, Dof::Y, b(7.0), secs(5.6), edge(up + 0.01), Ease::Oil);''')
sub('''    s.go(it.jaw, Dof::Y, b(13.2), secs(3.2), edge(head - 0.06 * k), Ease::Notch(3));
    s.fold(0, b(15.6), secs(1.6), 1.0, Ease::Oil);''','''    // (it goes down in three notches, and they with it)
    s.go(it.jaw, Dof::Y, b(13.2), secs(3.2), edge(down + 0.01), Ease::Notch(3));
    s.fold(0, b(13.2), secs(3.2), 1.0, Ease::Notch(3));''')
sub('''    let stop = BED + 0.70 * k + s.dice.range(0.035, 0.085) - DEEP - UP;''','''    let stop = reaches(j.tall, 1.0) + s.dice.range(0.015, 0.060) - DEEP - UP;''')
sub('''    // (so high they are when they are folded up as far as that)
''','')
open(R,'w').write(t); print("heights",R)
