#!/usr/bin/env python3
# wire.py <folder of anim>: puts `held.rs` into the rest of the animation module. Every place is looked for by its own words, and has to be there once.
import sys,os
A=sys.argv[1]
def ed(f,pairs):
    p=os.path.join(A,f); s=open(p).read(); o=s
    for a,b in pairs:
        if b in s and a not in s.replace(b,''): continue   # done already
        n=s.count(a)
        assert n==1,(f,n,a[:90])
        s=s.replace(a,b)
    if s!=o: open(p,'w').write(s); print('wired',f)
ed('mod.rs',[
("pub mod gait;\npub mod ik;","pub mod gait;\npub mod grasp;\npub mod held;\npub mod ik;"),
("    /// Only a head.\n    Head,\n}","    /// Only a head.\n    Head,\n    /// Something stronger than they are has hold of them (`held`).\n    Held,\n}"),
("pub struct Animator {\n    pub shape: Shape,","#[derive(Clone)]\npub struct Animator {\n    pub shape: Shape,"),
("    works: Option<Box<servo::Works>>,\n}","    works: Option<Box<servo::Works>>,\n    /// what has hold of them, if anything has; and how they were when it let go\n    grip: Option<Box<held::Grip>>,\n    let_go: Option<(Box<Pose>, f32)>,\n}"),
("            works: None,\n            rest,","            works: None,\n            grip: None,\n            let_go: None,\n            rest,"),
("Stance::Haul | Stance::Trot | Stance::Head)\n}","Stance::Haul | Stance::Trot | Stance::Head | Stance::Held)\n}"),
("        self.clock += dt;\n        // whoever was put together","        self.clock += dt;\n        // whoever is held is where that has them, and stands on nothing\n        let held;\n        let d = if self.is_held() {\n            held = self.gripped(dt, d);\n            &held\n        } else if d.stance == Stance::Held {\n            // (by something that nobody has said anything of yet: until then they stand there)\n            held = Drive { stance: Stance::Stand, ..*d };\n            &held\n        } else {\n            d\n        };\n        // whoever was put together"),
("            None => self.special.to(if sp { 1.0 } else { 0.0 }, self.unhurried(), dt).clamp(0.0, 1.0),","            // (there is no standing up in that, not even on the way into it)\n            None if self.is_held() => {\n                self.special = Follow::at(1.0);\n                1.0\n            }\n            None => self.special.to(if sp { 1.0 } else { 0.0 }, self.unhurried(), dt).clamp(0.0, 1.0),"),
("            self.geared(&mut pose, dt, d, m);\n        }\n        self.pose = pose;\n        self.frames = Frames::solve(&self.rest, &self.pose);\n","            self.geared(&mut pose, dt, d, m);\n        }\n        if d.stance == Stance::Held {\n            self.fastened(&mut pose, dt, d);\n        }\n        self.slackens(&mut pose, dt);\n        self.pose = pose;\n        self.frames = Frames::solve(&self.rest, &self.pose);\n        self.head_held();\n"),
("                self.look(q, &fr, dt, d, [if tug { -6.0 } else { 20.0 }, 0.0, 0.0], Vec3::ZERO);\n            }\n            _ => self.goes(q, st, dt, d, v),","                self.look(q, &fr, dt, d, [if tug { -6.0 } else { 20.0 }, 0.0, 0.0], Vec3::ZERO);\n            }\n            Stance::Held => self.held_pose(q, dt, d),\n            _ => self.goes(q, st, dt, d, v),"),
("Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang => Under { floor: -999.0,","Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang | Stance::Held => Under { floor: -999.0,"),
("        self.signs_for_mask = d.signs;\n        self.masked();\n","        self.cries(d);\n        self.signs_for_mask = d.signs;\n        self.masked();\n"),
("Stance::Haul, Stance::Trot, Stance::Head] {\n            for act in Act::ALL","Stance::Haul, Stance::Trot, Stance::Head, Stance::Held] {\n            for act in Act::ALL"),
])
ed('gait.rs',[
("        (Way::Roll, Hang) => Hang,\n","        (Way::Roll, Hang | Held) => s,\n"),
("        (_, Lie | Side | Down | Fall | Hang | Swim) => s,\n        (Way::Hop, Stand | Crawl | Climb) => Stand,","        (_, Lie | Side | Down | Fall | Hang | Swim | Held) => s,\n        (Way::Hop, Stand | Crawl | Climb) => Stand,"),
("        (_, Lie | Side | Down | Fall | Hang | Swim) => s,\n        (Go::Roll, _) => Stand,","        (_, Lie | Side | Down | Fall | Hang | Swim | Held) => s,\n        (Go::Roll, _) => Stand,"),
("        let live = w.live(Fuse::Neck);\n        let g = &mut w.gait;\n        // ---- thrown,","        // (and what something has hold of has only so much play)\n        let live = w.live(Fuse::Neck) * self.head_free();\n        let g = &mut w.gait;\n        // ---- thrown,"),
("        cock.x += 9.0 * (1.0 - live) * stands as i32 as f32;","        cock.x += 9.0 * (1.0 - w.power[Fuse::Neck as usize]) * stands as i32 as f32;"),
("        let nod = [self.clip_head(0)","        let nod = [self.clip_head(0)"),
("    fn clip_head(&self, n: usize) -> f32 {","    pub(super) fn clip_head(&self, n: usize) -> f32 {"),
("Stance::Fall, Stance::Hang, Stance::Down].into_iter().enumerate() {","Stance::Fall, Stance::Hang, Stance::Down, Stance::Held].into_iter().enumerate() {"),
("Stance::Side | Stance::Hang | Stance::Down) {\n                        d.vel = Vec3::ZERO;","Stance::Side | Stance::Hang | Stance::Down | Stance::Held) {\n                        d.vel = Vec3::ZERO;"),
("if matches!(stance, Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang) {\n                        continue;","if matches!(stance, Stance::Climb | Stance::Swim | Stance::Fall | Stance::Hang | Stance::Held) {\n                        continue;"),
])
ed('servo.rs',[
("        let trunk = if self.plan.way.crawls() || quick { 0.0 } else { 1.0 - armed.max(w.gait.held[0]).max(w.gait.held[1]) };","        let trunk = if self.plan.way.crawls() || quick { 0.0 } else { 1.0 - armed.max(w.gait.held[0]).max(w.gait.held[1]) };\n        // (of whoever is held the arms are not worked out yet: `held`)\n        let held = d.stance == Stance::Held;\n        let trunk = if held { trunk * w.live(Fuse::Waist) } else { trunk };"),
("            let free = match of { 0 => trunk, _ if broken => 1.0,","            let free = match of { 0 => trunk, _ if held => 0.0, _ if broken => 1.0,"),
("        w.whine = went.to_degrees() / dt.max(1e-3);\n        self.haunted(pose, &w, m);","        w.whine = went.to_degrees() / dt.max(1e-3);\n        if d.stance == Stance::Held {\n            // (and there is no ground, nor any way of getting there but this one: the rest of it is seen to in `held`)\n            w.fresh = false;\n            self.works = Some(w);\n            return;\n        }\n        self.haunted(pose, &w, m);"),
])
ed('reel.rs',[
("        let hangs = matches!(e.stance, Stance::Climb | Stance::Hang | Stance::Crawl | Stance::Swim | Stance::Haul | Stance::Trot | Stance::Head);\n        let tied = e.stance == Stance::Hang;","        let hangs = matches!(e.stance, Stance::Climb | Stance::Hang | Stance::Held | Stance::Crawl | Stance::Swim | Stance::Haul | Stance::Trot | Stance::Head);\n        let tied = matches!(e.stance, Stance::Hang | Stance::Held);"),
("Stance::Fall | Stance::Hang | Stance::Crawl | Stance::Haul | Stance::Trot) {\n            return;","Stance::Fall | Stance::Hang | Stance::Held | Stance::Crawl | Stance::Haul | Stance::Trot) {\n            return;"),
("        if d.view.is_some() {\n            return -999.0;\n        }\n        if matches!(d.stance, Stance::Lie | Stance::Side) {","        if d.view.is_some() || d.stance == Stance::Held {\n            return -999.0;\n        }\n        if matches!(d.stance, Stance::Lie | Stance::Side) {"),
("    fn palmed(&self, fingers: Vec3, palm: Vec3, side: f32) -> Quat {","    pub(super) fn palmed(&self, fingers: Vec3, palm: Vec3, side: f32) -> Quat {"),
])
ed('laid.rs',[("texels.\nfn neck(s: &Shape) -> Vec3 {","texels.\npub(super) fn neck(s: &Shape) -> Vec3 {")])
