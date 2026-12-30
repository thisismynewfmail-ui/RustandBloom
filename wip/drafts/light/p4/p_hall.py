# bloom_godot/src/mill_hall.rs
P=[
("""lay(&mut ways, format!("drop.pier3.{f}"), Kind::Lift,""","""lay(&mut ways, format!("drop.pier3.{f}"), Kind::Drop,"""),
("""lay(&mut ways, format!("drop.row3.{f}"), Kind::Lift,""","""lay(&mut ways, format!("drop.row3.{f}"), Kind::Drop,"""),
("""        let speed = |w: Tr| self.ways.rings.iter().find(|r| r.ways.contains(&w)).map_or(0.0, |r| r.speed);""","""        // (whatever goes with the wall is as fast as whoever hangs in it, at every moment)
        let falls = |w: Tr| self.ways.steps.iter().find(|s| s.ways.contains(&w)).map(|s| s.leg.speed(&self.stroke, u));
        let speed = |w: Tr| self.ways.rings.iter().find(|r| r.ways.contains(&w)).map(|r| r.speed).or_else(|| falls(w)).unwrap_or(0.0);
        let row = Wall { ways: self.ways.steps.iter().flat_map(|s| s.ways.iter().copied()).collect(), since: n as f64 * every, next: (n + 1) as f64 * every };"""),
("""great::tells(Great { house, every, stroke,""","""great::tells(Great { house, stroke,"""),
("""with: vec![], yours: vec![], ""","""with: vec![], yours: vec![], walls: vec![row], """),
]
