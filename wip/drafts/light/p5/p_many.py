# bloom_godot/src/works_many.rs
P=[
("""    /// how brightly the lamps over their heads were last said to burn
    hooks: f32,
""","""    /// how brightly the lamp over the head of each was last said to burn
    hooks: Vec<f32>,
"""),
("""    /// how brightly the lamps burn over the heads of whoever hangs in a great hall
    pub hooks: f32,
""","""    /// how brightly the lamp burns over the head of whoever is spoken of next, in a great hall ([`Many::far`])
    pub hooks: f32,
"""),
("""                q.puts(i, &(*at * q.roots[i]), floor);
            }
            return true;
""","""                q.puts(i, &(*at * q.roots[i]), floor);
            }
            if of.no == HALL && q.hooks[i] != self.hooks { q.hooks[i] = self.hooks; floor.hooked(q.key, i * 2, 2, self.hooks); }
            return true;
"""),
("""        for c in self.all.iter_mut().filter(|c| c.up && c.of.no == HALL && c.hooks != self.hooks) {
            c.hooks = self.hooks;
            floor.hooked(c.key, 0, c.who.len() * 2, c.hooks);
        }
""",""""""),
("""bright: false, hooks: 0.0, unseen:""","""bright: false, hooks: vec![-1.0; n], unseen:"""),
]
