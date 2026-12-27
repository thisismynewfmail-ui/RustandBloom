//! Small signs of life on buildings: smoke from whatever is lit, and names over doors.

use crate::conv;
use bloom_core::civ::arch::{self, Cat, ARCHES};
use bloom_core::civ::canvas::MarkKind;
use bloom_core::civ::land::Land;
use bloom_core::civ::style::*;
use bloom_core::life::mind::Goal;
use bloom_core::life::stage::Stage;
use bloom_core::world::block;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::tex;
use glam::Vec3;
use godot::classes::base_material_3d::BillboardMode;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{BoxMesh, Font, Label3D, MultiMesh, MultiMeshInstance3D, ResourceLoader, Shader, ShaderMaterial};
use godot::prelude::*;
use rustc_hash::FxHashMap;

const PUFFS: usize = 11;
const STACKS: usize = 56;

type Key = (u16, u16, u16);

#[derive(Default)]
pub struct Marks {
    puffs: Option<(Gd<MultiMeshInstance3D>, Gd<MultiMesh>, Gd<ShaderMaterial>)>,
    signs: FxHashMap<Key, Board>,
    /// what the boards by the doors say, for as long as one is near enough to read them
    hours: FxHashMap<(u16, u16), (Board, String)>,
    /// plates with the names of streets, by town, lot and street; nothing where the house has no wall for one
    plates: FxHashMap<(u16, u16, u16), Option<Board>>,
    /// which houses of a town carry them
    corners: Option<(u16, Vec<(u16, usize)>)>,
    t: f32,
    clock: f32,
}

/// One painted name, and the light it was last seen by.
struct Board {
    node: Gd<Label3D>,
    ink: Color,
    lit: bool,
    at: (i32, i32, i32),
}

/// Paint that shows on the board it is put on. Neon picks a tube of its own.
fn ink(c: u8, lit: bool, dark: bool, seed: u32) -> Color {
    let h = match (c, dark) {
        (KURO, _) if lit => [0xFF6AB0, 0x6FF6F0, 0xFFE05A, 0xB8FF6A][seed as usize % 4],
        (METRO, true) => 0xF4F6FA,
        (METRO, false) => 0x20262E,
        (CROWN, true) => 0xF0D890,
        (GRAU, true) => 0xE0D0A8,
        (YUKI, true) => 0xF2D49A,
        (DEEP, true) => 0xF0B050,
        (OSSU, true) => 0xF0C860,
        (_, true) => 0xF4E8C8,
        (SALT, false) => 0x1E3A40,
        (OSSU, false) => 0x5A2A1C,
        _ => 0x4A2C1C,
    };
    Color::from_rgb((h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0)
}

/// As a signwriter would letter it.
fn titled(s: &str) -> String {
    let word = |(i, w): (usize, &str)| {
        if i > 0 && matches!(w, "of" | "the" | "and" | "in" | "at") {
            return w.to_string();
        }
        let mut c = w.chars();
        c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str())
    };
    s.split(' ').enumerate().map(word).collect::<Vec<_>>().join(" ")
}

impl Marks {
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, cam: Vec3, wind: Vec3, amb: Vector3, parent: &mut Gd<Node3D>, land: &Land, st: Option<&Stage>) {
        self.clock += dt;
        if let Some((_, _, m)) = &mut self.puffs {
            m.set_shader_parameter("clock", &self.clock.to_variant());
            m.set_shader_parameter("wind", &conv::v3(wind).to_variant());
        }
        self.t -= dt;
        let Some(st) = st.filter(|_| self.t <= 0.0) else { return };
        self.t = 1.6;
        let hour = st.soc.clock.hour();
        let cold = st.soc.cold;
        let mut stacks: Vec<(f32, Vec3, f32, f32)> = vec![];
        let mut names: Vec<(f32, Key, Vec3, i32, String, u8, bool)> = vec![];
        // whose neon is switched on
        let mut on: rustc_hash::FxHashSet<(u16, u16)> = Default::default();
        let mut doors: Vec<(u16, u16)> = vec![];
        for t in &land.towns {
            let (dx, dz) = ((t.x0 + t.n / 2) as f32 - cam.x, (t.z0 + t.n / 2) as f32 - cam.z);
            if dx.hypot(dz) > t.radius + 190.0 {
                continue;
            }
            for (li, l) in t.lots.iter().enumerate() {
                let (w, d) = l.stand.span();
                let far = (l.stand.x as f32 + w as f32 * 0.5 - cam.x).hypot(l.stand.z as f32 + d as f32 * 0.5 - cam.z);
                let key = (t.place, li as u16);
                if far > 150.0 || !l.marked || !land.stands(key) {
                    continue;
                }
                let a = l.order.arch;
                let house = land.raise(t.place, li as u16);
                let firm = st.soc.lots.get(&key);
                // a fire is lit where somebody is up to feed it
                let up = st.soc.present(key).filter(|i| st.soc.errands[*i as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep)).count();
                let fire = match ARCHES[a as usize].cat {
                    Cat::Home => if up > 0 && (cold > 0.42 || (5.5..9.5).contains(&hour) || (16.5..21.5).contains(&hour)) { 0.75 } else { 0.0 },
                    Cat::Husk => 1.0,
                    _ => if firm.is_some_and(|f| f.is_open(hour)) { 0.9 } else { 0.0 },
                };
                if bloom_core::life::hours::sleepless(a) || !st.soc.barred(key) && st.soc.keeps_open(key, st.soc.clock.t) {
                    on.insert(key);
                }
                if far < 26.0 && arch::keeps_hours(a) {
                    doors.push(key);
                }
                let soot = match arch::kin(a) { arch::SMITHY | arch::FOUNDRY | arch::FACTORY | arch::GENERATOR | arch::MINE_HEAD | arch::MEGA_PIT => 0.8, _ if t.culture == 9 => 1.0, arch::POTTERY | arch::GLASSWORKS | arch::SMOKEHOUSE | arch::BREWERY => 0.45, _ => 0.12 };
                for (k, m) in house.plan.c.marks.iter().enumerate() {
                    let (x, z) = l.stand.point(m.at.0 as f32 + 0.5, m.at.2 as f32 + 0.5);
                    let at = Vec3::new(x, (l.stand.y + m.at.1) as f32, z);
                    match m.kind {
                        MarkKind::Smoke if fire > 0.0 => stacks.push(((at - cam).length(), at, fire, soot)),
                        MarkKind::Sign if far < 62.0 => {
                            let name = firm.map(|f| f.name.trim_start_matches("the ").to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| arch::title(a, t.culture).to_string());
                            let lit = matches!(t.culture, METRO | KURO);
                            names.push(((at - cam).length(), (t.place, li as u16, k as u16), at, l.stand.dir(m.dir as u8) as i32, name, t.culture, lit));
                        }
                        _ => {}
                    }
                }
            }
        }
        self.stack(stacks, parent);
        self.name(names, parent, &st.store);
        self.on_doors(doors, parent, st);
        self.on_corners(cam, parent, land, st);
        // neon burns by itself, for as long as somebody is there to have it on; paint is only as bright as what falls on it
        let mut r = Reader::new(&st.store);
        for (b, neon) in self.signs.iter_mut().map(|(k, b)| { let lit = b.lit && on.contains(&(k.0, k.1)); (b, lit) }).chain(self.hours.values_mut().map(|b| (&mut b.0, false))).chain(self.plates.values_mut().flatten().map(|b| (b, false))) {
            if neon {
                b.node.set_modulate(b.ink);
                continue;
            }
            let l = r.light(b.at.0, b.at.1, b.at.2);
            let (sky, lamp) = ((l >> 12 & 15) as f32 / 15.0, |k: u16| (l >> k & 15) as f32 / 15.0);
            let by = |a: f32, k: u16| (a * sky * 1.15 + lamp(k) * 0.9 + 0.03).min(1.0) * if b.lit { 0.35 } else { 1.0 };
            b.node.set_modulate(Color::from_rgb(b.ink.r * by(amb.x, 8), b.ink.g * by(amb.y, 4), b.ink.b * by(amb.z, 0)));
        }
    }

    /// Plates with the names of streets, on the corners of the houses that stand at their ends.
    fn on_corners(&mut self, cam: Vec3, parent: &mut Gd<Node3D>, land: &Land, st: &Stage) {
        let t = land.town_at(cam.x as i32, cam.z as i32);
        if t.map(|t| t.place) != self.corners.as_ref().map(|c| c.0) {
            self.plates.drain().for_each(|(_, b)| if let Some(mut b) = b { b.node.queue_free() });
            self.corners = t.map(|t| (t.place, t.corners()));
        }
        let (Some(t), Some((_, list))) = (t, &self.corners) else { return };
        let far = |l: u16| { let e = t.lots[l as usize].entry; (e[0] as f32 - cam.x).hypot(e[2] as f32 - cam.z) };
        self.plates.retain(|k, b| {
            let stay = far(k.1) < 85.0;
            if !stay {
                if let Some(b) = b { b.node.queue_free() }
            }
            stay
        });
        let mut todo: Vec<(u16, usize)> = list.iter().copied().filter(|(l, k)| far(*l) < 62.0 && !self.plates.contains_key(&(t.place, *l, *k as u16)) && land.stands((t.place, *l))).collect();
        todo.sort_by(|a, b| far(a.0).total_cmp(&far(b.0)));
        for (l, k) in todo.into_iter().take(3) {
            let house = land.raise(t.place, l);
            let stand = t.lots[l as usize].stand;
            let spot = house.plate();
            let key = (t.place, l, k as u16);
            let Some((x, y, z)) = spot else { self.plates.insert(key, None); continue };
            let (wx, wz) = stand.point(x as f32 + 1.0, z as f32 + 1.0);
            let yaw = -(stand.dir(0) as f32) * std::f32::consts::FRAC_PI_2;
            let out = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            let at = Vec3::new(wx, (stand.y + y) as f32 + 0.55, wz) + out * 0.045;
            let cell = (at + out * 0.3).floor().as_ivec3();
            // not until the wall is there to be seen
            if st.store.get(cell.x, cell.y, cell.z).is_none() {
                continue;
            }
            let modern = matches!(t.culture, METRO | KURO | DEEP);
            let mut n = Label3D::new_alloc();
            let says = &t.ways[k];
            n.set_text(&if modern { says.to_uppercase() } else { titled(says) });
            if let Some(f) = ResourceLoader::singleton().load(if modern { "res://assets/fonts/Fredoka-600.ttf" } else { "res://assets/fonts/PirataOne.ttf" }).and_then(|r| r.try_cast::<Font>().ok()) {
                n.set_font(&f);
            }
            // pale letters with a dark edge, which can be read on any wall
            n.set_font_size(48);
            n.set_outline_size(14);
            n.set_outline_modulate(match t.culture { METRO => Color::from_rgb(0.05, 0.22, 0.14), CROWN => Color::from_rgb(0.08, 0.14, 0.30), KURO => Color::from_rgb(0.10, 0.04, 0.12), _ => Color::from_rgb(0.14, 0.09, 0.06) });
            n.set_pixel_size((1.9 / says.chars().count().max(7) as f32 / 24.0).min(0.0085));
            n.set_billboard_mode(BillboardMode::DISABLED);
            n.set_draw_flag(godot::classes::label_3d::DrawFlags::DOUBLE_SIDED, false);
            n.set_draw_flag(godot::classes::label_3d::DrawFlags::SHADED, false);
            n.set_visibility_range_end(48.0);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, yaw + std::f32::consts::PI), conv::v3(at)));
            parent.add_child(&n);
            self.plates.insert(key, Some(Board { node: n, ink: Color::from_rgb(0.96, 0.94, 0.86), lit: false, at: (cell.x, cell.y, cell.z) }));
        }
    }

    /// The boards beside the doors of shops: which side is out, and the hours.
    fn on_doors(&mut self, v: Vec<(u16, u16)>, parent: &mut Gd<Node3D>, st: &Stage) {
        self.hours.retain(|k, n| {
            let stay = v.contains(k);
            if !stay {
                n.0.node.queue_free();
            }
            stay
        });
        for l in v {
            let (Some(q), Some(f)) = (st.board_of(l), st.soc.lots.get(&l)) else { continue };
            let open = q.fill > 0.5;
            let why = st.soc.feast(l.0).filter(|_| !open && !st.soc.keeps_open(l, st.soc.clock.t) && f.open_at(st.soc.clock.t)).map(|f| format!(" today: {}", f.name));
            let says = format!("{}{}\n{}", if open { "OPEN" } else { "SHUT" }, why.unwrap_or_default(), bloom_core::life::hours::board(f));
            if self.hours.get(&l).is_some_and(|b| b.1 == says) {
                continue;
            }
            let ink = if open { Color::from_rgb(0.18, 0.35, 0.23) } else { Color::from_rgb(0.92, 0.84, 0.70) };
            if let Some(b) = self.hours.get_mut(&l) {
                b.0.node.set_text(&says);
                b.0.ink = ink;
                b.1 = says;
                continue;
            }
            let modern = matches!(q.culture, METRO | KURO | DEEP);
            let mut n = Label3D::new_alloc();
            n.set_text(&says);
            if let Some(f) = ResourceLoader::singleton().load(if modern { "res://assets/fonts/Fredoka-600.ttf" } else { "res://assets/fonts/PirataOne.ttf" }).and_then(|r| r.try_cast::<Font>().ok()) {
                n.set_font(&f);
            }
            n.set_font_size(44);
            n.set_outline_size(0);
            n.set_pixel_size(0.0024);
            n.set_width(330.0);
            n.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD);
            n.set_line_spacing(-8.0);
            n.set_billboard_mode(BillboardMode::DISABLED);
            n.set_draw_flag(godot::classes::label_3d::DrawFlags::DOUBLE_SIDED, false);
            n.set_draw_flag(godot::classes::label_3d::DrawFlags::SHADED, false);
            n.set_visibility_range_end(17.0);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            let out = Vec3::new(-q.yaw.sin(), 0.0, -q.yaw.cos());
            let at = Vec3::from(q.pos) + Vec3::Y * 0.33 + out * 0.035;
            n.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, q.yaw + std::f32::consts::PI), conv::v3(at)));
            parent.add_child(&n);
            let cell = (at + out * 0.3).floor().as_ivec3();
            self.hours.insert(l, (Board { node: n, ink, lit: false, at: (cell.x, cell.y, cell.z) }, says));
        }
    }

    fn stack(&mut self, mut v: Vec<(f32, Vec3, f32, f32)>, parent: &mut Gd<Node3D>) {
        if self.puffs.is_none() {
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_use_custom_data(true);
            mm.set_instance_count((PUFFS * STACKS) as i32);
            let mut b = BoxMesh::new_gd();
            b.set_size(Vector3::ONE);
            mm.set_mesh(&b);
            let mut mat = ShaderMaterial::new_gd();
            if let Some(s) = ResourceLoader::singleton().load("res://shaders/smoke.gdshader").and_then(|r| r.try_cast::<Shader>().ok()) {
                mat.set_shader(&s);
            }
            let mut n = MultiMeshInstance3D::new_alloc();
            n.set_multimesh(&mm);
            n.set_material_override(&mat);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(Aabb { position: Vector3::new(-1e5, -1e3, -1e5), size: Vector3::new(2e5, 3e3, 2e5) });
            parent.add_child(&n);
            self.puffs = Some((n, mm, mat));
        }
        let Some((_, mm, _)) = &mut self.puffs else { return };
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(STACKS);
        for (i, (_, at, fire, soot)) in v.iter().enumerate() {
            let s = bloom_core::rng::hash01((at.x * 3.0) as i64 as u64, &[at.z as i64]);
            for k in 0..PUFFS {
                let n = (i * PUFFS + k) as i32;
                mm.set_instance_transform(n, Transform3D::new(Basis::IDENTITY, conv::v3(*at)));
                mm.set_instance_custom_data(n, Color::from_rgba((k as f32 / PUFFS as f32 + s).fract(), (s * 7.3 + k as f32 * 0.37).fract(), *fire, *soot));
            }
        }
        mm.set_visible_instance_count((v.len() * PUFFS) as i32);
    }

    fn name(&mut self, mut v: Vec<(f32, Key, Vec3, i32, String, u8, bool)>, parent: &mut Gd<Node3D>, store: &Store) {
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.truncate(28);
        let here: rustc_hash::FxHashSet<Key> = v.iter().map(|x| x.1).collect();
        self.signs.retain(|k, n| {
            let stay = here.contains(k);
            if !stay {
                n.node.queue_free();
            }
            stay
        });
        for (_, k, at, dir, name, c, lit) in v {
            if self.signs.contains_key(&k) {
                continue;
            }
            // what it is painted on decides what it is painted with
            let cell = (at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32);
            let yaw = -(dir as f32) * std::f32::consts::FRAC_PI_2;
            let out = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            // not until the wall it goes on is there to be seen
            let Some(hung) = store.get(cell.0, cell.1, cell.2).map(block::id) else { continue };
            // with no board to hang there, it is cut into the wall itself
            let wall = (at - out).floor().as_ivec3();
            let board = if hung != 0 { hung } else { store.get(wall.x, wall.y, wall.z).map_or(0, block::id) };
            let m = tex::mean(block::fast()[board as usize].layers[1]);
            let dark = (m.0 as u32 * 3 + m.1 as u32 * 6 + m.2 as u32) < 1250;
            let lit = lit && board == block::CLAD_BLACK;
            let paint = ink(c, lit, dark, k.0 as u32 * 7 + k.1 as u32);
            let mut n = Label3D::new_alloc();
            n.set_text(&if matches!(c, METRO | KURO | DEEP) { name.to_uppercase() } else { titled(&name) });
            if let Some(f) = ResourceLoader::singleton().load(if matches!(c, METRO | KURO | DEEP) { "res://assets/fonts/Fredoka-600.ttf" } else { "res://assets/fonts/PirataOne.ttf" }).and_then(|r| r.try_cast::<Font>().ok()) {
                n.set_font(&f);
            }
            // as large as the board allows
            let px = 40;
            n.set_font_size(px);
            n.set_outline_size(if lit { 0 } else { 8 });
            n.set_outline_modulate(Color::from_rgba(0.08, 0.05, 0.06, if dark { 0.8 } else { 0.0 }));
            n.set_modulate(paint);
            let room = if hung == 0 { 4.6 } else { 3.6 };
            let size = (room / name.chars().count().max(5) as f32 / (px as f32 * 0.5)).min(if hung == 0 { 0.018 } else { 0.0125 });
            n.set_pixel_size(size);
            n.set_billboard_mode(BillboardMode::DISABLED);
            n.set_draw_flag(godot::classes::label_3d::DrawFlags::DOUBLE_SIDED, false);
            n.set_draw_flag(godot::classes::label_3d::DrawFlags::SHADED, false);
            n.set_visibility_range_end(60.0);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            // the board hangs against the wall behind this cell; stand just clear of it
            let p = at + Vec3::Y * 0.5 - out * if hung == 0 { 0.47 } else if board == block::CLAD_BLACK { -0.03 } else { 0.30 };
            n.set_transform(Transform3D::new(Basis::from_axis_angle(Vector3::UP, yaw + std::f32::consts::PI), conv::v3(p)));
            parent.add_child(&n);
            self.signs.insert(k, Board { node: n, ink: paint, lit, at: cell });
        }
    }
}
