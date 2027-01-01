//! `BloomSky`: sun, moon, stars, cloud decks, fog and everything that falls; and the grade laid over it all.
//!
//! The simulation says what the weather is every few minutes of its own time. Nothing here takes that at
//! once: every number is reached a little at a time (`mild`), so that a sky clouds over instead of being
//! cloudy, and rain turns to snow flake by flake.

use bloom_core::time::Clock;
use bloom_core::world::lit::Air;
use bloom_core::world::map::Biome;
use bloom_core::world::weather::{Local, N};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::environment::{AmbientSource, BgMode, FogMode, ReflectionSource, ToneMapper};
use godot::classes::image::Format;
use godot::classes::directional_light_3d::ShadowMode;
use godot::classes::light_3d::Param;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::rendering_server::ShadowQuality;
use godot::classes::viewport::Msaa;
use godot::classes::{
    ArrayMesh, BoxMesh, DirectionalLight3D, Environment, Image, ImageTexture, ImageTexture3D, MeshInstance3D, MultiMesh, MultiMeshInstance3D, ProjectSettings, RenderingServer, ResourceLoader,
    Shader, ShaderMaterial, Sky, WorldEnvironment,
};
use godot::prelude::*;
use std::collections::BTreeMap;

/// Colours of the sky at one height of the sun.
struct Key {
    e: f32,
    zenith: [f32; 3],
    horizon: [f32; 3],
    glow: [f32; 3],
    glow_amt: f32,
    sun: [f32; 3],
    sun_e: f32,
    amb: [f32; 3],
    stars: f32,
}
/// (the sun gives nothing any more at `NIGHT`, and there the moon takes over the light)
const NIGHT: f32 = -0.10;
#[rustfmt::skip]
const KEYS: [Key; 8] = [
    Key { e: -0.95, zenith: [0.0030, 0.0050, 0.0130], horizon: [0.0095, 0.0125, 0.0235], glow: [0.10, 0.10, 0.22], glow_amt: 0.0, sun: [0.56, 0.69, 1.0], sun_e: 0.155, amb: [0.0290, 0.0350, 0.0560], stars: 1.0 },
    Key { e: -0.30, zenith: [0.0044, 0.0064, 0.0165], horizon: [0.0170, 0.0165, 0.0285], glow: [0.20, 0.10, 0.16], glow_amt: 0.08, sun: [0.56, 0.69, 1.0], sun_e: 0.130, amb: [0.0360, 0.0400, 0.0600], stars: 0.95 },
    Key { e: -0.10, zenith: [0.0150, 0.0125, 0.0215], horizon: [0.0980, 0.0450, 0.0400], glow: [0.62, 0.20, 0.10], glow_amt: 0.50, sun: [1.0, 0.44, 0.26], sun_e: 0.0, amb: [0.0900, 0.0700, 0.0640], stars: 0.35 },
    Key { e: 0.02, zenith: [0.0310, 0.0240, 0.0370], horizon: [0.2150, 0.0900, 0.0640], glow: [0.86, 0.30, 0.11], glow_amt: 0.62, sun: [1.0, 0.48, 0.23], sun_e: 0.46, amb: [0.2050, 0.1480, 0.1180], stars: 0.03 },
    Key { e: 0.12, zenith: [0.0560, 0.0540, 0.0920], horizon: [0.2400, 0.1450, 0.1180], glow: [0.92, 0.48, 0.22], glow_amt: 0.42, sun: [1.0, 0.61, 0.35], sun_e: 0.78, amb: [0.3150, 0.2500, 0.2100], stars: 0.0 },
    Key { e: 0.24, zenith: [0.0720, 0.0880, 0.1650], horizon: [0.2450, 0.1950, 0.1950], glow: [0.95, 0.66, 0.40], glow_amt: 0.22, sun: [1.0, 0.74, 0.50], sun_e: 0.92, amb: [0.3650, 0.3200, 0.2950], stars: 0.0 },
    Key { e: 0.50, zenith: [0.0620, 0.1290, 0.3500], horizon: [0.2200, 0.2980, 0.4500], glow: [0.95, 0.82, 0.60], glow_amt: 0.08, sun: [1.0, 0.905, 0.76], sun_e: 0.98, amb: [0.3950, 0.4000, 0.4150], stars: 0.0 },
    Key { e: 1.10, zenith: [0.0520, 0.1220, 0.3750], horizon: [0.2300, 0.3300, 0.5100], glow: [0.95, 0.90, 0.76], glow_amt: 0.04, sun: [1.0, 0.95, 0.86], sun_e: 1.02, amb: [0.4200, 0.4320, 0.4550], stars: 0.0 },
];

/// Metres to a cell of the weather's map.
/// How high the clouds ride.
const DECK: f32 = 272.0;

type V3 = [f32; 3];
fn l3(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn col(c: V3) -> Color {
    Color::from_rgb(c[0].max(0.0).powf(1.0 / 2.2), c[1].max(0.0).powf(1.0 / 2.2), c[2].max(0.0).powf(1.0 / 2.2))
}
fn vec(c: V3) -> Vector3 {
    Vector3::new(c[0], c[1], c[2])
}
fn lum(c: V3) -> f32 {
    c[0] * 0.21 + c[1] * 0.72 + c[2] * 0.07
}

/// The last thing done to the picture: what a printer would do to a photograph of this hour and country.
#[derive(Clone, Copy, PartialEq)]
struct Grade {
    /// what colour the dark leans to, and the light
    shade: V3,
    light: V3,
    /// how strong colours are, how steep the way from dark to light, how far black is from black (by day a little: in the depth of a
    /// wood one still sees what is there)
    sat: f32,
    punch: f32,
    lift: f32,
}
impl Grade {
    fn mix(self, o: Grade, t: f32) -> Grade {
        let q = |a: f32, b: f32| a + (b - a) * t;
        Grade { shade: l3(self.shade, o.shade, t), light: l3(self.light, o.light, t), sat: q(self.sat, o.sat), punch: q(self.punch, o.punch), lift: q(self.lift, o.lift) }
    }
    fn off(&self, o: &Grade) -> f32 {
        let d = |a: V3, b: V3| (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max);
        d(self.shade, o.shade).max(d(self.light, o.light)).max((self.sat - o.sat).abs()).max((self.punch - o.punch).abs()).max((self.lift - o.lift).abs() * 4.0)
    }
    fn of(&self, c: V3) -> V3 {
        let l = c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11;
        let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        // what is strong already is left alone
        let s = 1.0 + (self.sat - 1.0) * if self.sat > 1.0 { 1.0 - (hi - lo) } else { 1.0 };
        let t = smooth(0.0, 0.85, l);
        std::array::from_fn(|i| {
            let v = (l + (c[i] - l) * s) * (self.shade[i] + (self.light[i] - self.shade[i]) * t);
            let v = v.clamp(0.0, 1.0);
            let v = v + (v * v * (3.0 - 2.0 * v) - v) * self.punch;
            (self.lift * self.shade[i] + v * (1.0 - self.lift)).clamp(0.0, 1.0)
        })
    }
}
/// Steps to a side of the table the grade is handed over in.
const LUT: usize = 17;

/// Where the viewer stands, as far as the air is concerned.
#[derive(Clone, Copy, Default)]
pub struct Place {
    /// sky light there, 0..1
    pub inside: f32,
    pub biome: u8,
    pub blight: f32,
    /// how bright what one looks at is (`lit::glance`)
    pub glare: f32,
    /// how much soot there is in the air, 0..1, and how brightly the nearest fire lights it (`mill_air.rs`): only within the hall of a works
    pub fume: f32,
    pub blaze: f32,
    /// is one in a scrap works, 0..1 (thin air or not); how far the eye is open in there; and is it the black one? No daylight comes in there, and no eye gets used to it
    pub works: [f32; 3],
    /// the viewer is somewhere else altogether than a moment ago: the eye has had its time on the way
    pub jump: bool,
}

/// One sort of thing in the air, a cloud of little quads that only the shader moves.
struct Swarm {
    node: Gd<MeshInstance3D>,
    mat: Gd<ShaderMaterial>,
    travel: Vector3,
    /// what is shown of it; and which sort, for those that take turns, and in what colour
    amount: f32,
    mode: i32,
    look: Option<(i32, Color)>,
}
/// What `fall.gdshader` knows.
const RAIN: i32 = 0;
const SNOW: i32 = 1;
const LEAF: i32 = 2;
const FLAKE: i32 = 3;
const FIREFLY: i32 = 4;
const MOTE: i32 = 5;
const SPLASH: i32 = 6;
const GRIT: i32 = 7;
const EMBER: i32 = 8;
const SPORE: i32 = 9;
/// The picture of what comes through the clouds: so many points a side, and so many metres from one to the next.
const SHADE: usize = 128;
const SHADE_STEP: f32 = 16.0;

/// The noise the clouds are cut from (`clouds.gdshader` has the same).
fn hash12(x: f32, y: f32) -> f32 {
    let f = |v: f32| v - v.floor();
    let (a, b, c) = (f(x * 0.1031), f(y * 0.1031), f(x * 0.1031));
    let d = a * (b + 33.33) + b * (c + 33.33) + c * (a + 33.33);
    f((a + b + d * 2.0) * (c + d))
}
fn soft_noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (a, b, c, d) = (hash12(ix, iy), hash12(ix + 1.0, iy), hash12(ix, iy + 1.0), hash12(ix + 1.0, iy + 1.0));
    (a + (b - a) * fx) + ((c + (d - c) * fx) - (a + (b - a) * fx)) * fy
}

/// A shader, and what it was last told: it is not told the same again. (Every word to the one of the sky has the sky drawn anew
/// for six sides of a box nobody looks into.)
#[derive(Default)]
struct Told(BTreeMap<&'static str, [f32; 4]>);
impl Told {
    fn say(&mut self, m: &mut Gd<ShaderMaterial>, k: &'static str, v: [f32; 4], fine: f32, to: &Variant) {
        if self.0.get(k).is_some_and(|w| (0..4).all(|i| (w[i] - v[i]).abs() <= fine)) {
            return;
        }
        self.0.insert(k, v);
        m.set_shader_parameter(k, to);
    }
    fn number(&mut self, m: &mut Gd<ShaderMaterial>, k: &'static str, v: f32, fine: f32) {
        self.say(m, k, [v, 0.0, 0.0, 0.0], fine, &v.to_variant());
    }
    fn colour(&mut self, m: &mut Gd<ShaderMaterial>, k: &'static str, v: V3) {
        let c = col(v);
        self.say(m, k, [c.r, c.g, c.b, 0.0], 0.0016, &c.to_variant());
    }
    fn way(&mut self, m: &mut Gd<ShaderMaterial>, k: &'static str, v: Vector3) {
        self.say(m, k, [v.x, v.y, v.z, 0.0], 0.0008, &v.to_variant());
    }
}

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomSky {
    base: Base<Node3D>,
    env: Option<Gd<Environment>>,
    sky: Option<Gd<ShaderMaterial>>,
    sun: Option<Gd<DirectionalLight3D>>,
    decks: Vec<(Gd<ShaderMaterial>, Gd<MultiMeshInstance3D>)>,
    /// rain, snow, splashes, sand, and what drifts
    swarms: Vec<Swarm>,
    ground: Option<Gd<ImageTexture>>,
    /// snow, wet, cloud and rain over the map: as shown, and as they are to be
    lies: Vec<f32>,
    due: Vec<f32>,
    lies_t: f32,
    roof: Option<Gd<ImageTexture>>,
    lamps: Option<Gd<ImageTexture>>,
    /// Materials that need to know about snow and wet ground.
    listeners: Vec<Gd<ShaderMaterial>>,
    far: Vec<Gd<ShaderMaterial>>,
    drift: Vector2,
    gust: f32,
    clock: f32,
    /// the weather as one sees it, a little behind what it is
    mild: Option<Local>,
    /// how much of what falls is snow
    flakes: f32,
    /// a rainbow, coming and going
    bow: f32,
    #[var]
    flash: f32,
    /// where the last lightning was, from above
    bolt: Vector2,
    /// where lightning has struck since anyone asked, from the viewer
    pub bolts: Vec<Vector3>,
    /// Seconds since lightning, so thunder can follow.
    #[var]
    strike: f32,
    #[export]
    bright_night: bool,
    #[export]
    #[init(val = 1.0)]
    brightness: f32,
    smooth_sky: f32,
    /// how far the air of a works has closed round one; how far one is in it at all, and how much of that is the black house
    fume: f32,
    within: f32,
    black: f32,
    /// how far the eye is open, and for what
    #[init(val = 1.0)]
    pupil: f32,
    glare: f32,
    grade: Option<Grade>,
    graded: Option<Grade>,
    grade_t: f32,
    lut: Option<Gd<ImageTexture3D>>,
    /// what comes through the clouds round the viewer: the picture, where it begins, how far down it has been drawn
    shade: Vec<u8>,
    shade_tex: Option<Gd<ImageTexture>>,
    shade_from: Vector2,
    shade_row: usize,
    told_sky: Told,
    told_decks: [Told; 2],
    /// 0 plain, 1 good, 2 fine, 3 finest: how large the picture of the shadows is, how smooth the edges, are there mirrors in water
    #[init(val = 2)]
    finery: i32,
    /// how far the world goes, metres: the pictures of the weather and of the climate lie over all of it
    #[init(val = 32768.0)]
    wide: f32,
    /// numbers tried out while looking at pictures: `view.tscn -- tune=sun:0.9,punch:0.3`
    knobs: BTreeMap<String, f32>,
    fresh_knobs: Vec<(String, f32)>,
    /// What the shaders were last told, for the HUD and people.
    pub ambient: Vector3,
    pub air: Air,
}

fn material(path: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    let s = ResourceLoader::singleton().load(path).and_then(|r| r.try_cast::<Shader>().ok());
    if let Some(s) = s {
        m.set_shader(&s);
    }
    m
}

/// A cloud of quads whose placement is decided entirely by the shader.
fn swarm(n: usize) -> Gd<ArrayMesh> {
    let mut r = bloom_core::rng::Rng::new(77);
    let (mut p, mut uv, mut uv2, mut c, mut ix) = (vec![], vec![], vec![], vec![], vec![]);
    for i in 0..n {
        let s = [r.f32(), r.f32(), r.f32(), r.f32(), r.f32()];
        for (a, b) in [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)] {
            p.push(Vector3::ZERO);
            uv.push(Vector2::new(a, b));
            uv2.push(Vector2::new(s[0], s[1]));
            c.push(Color::from_rgba(s[2], s[3], s[4], 1.0));
        }
        let k = i as i32 * 4;
        ix.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(p).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
    a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(uv2).to_variant());
    a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(c).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(ix).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a.upcast_any_array());
    m
}

/// Half as many bits do for numbers between nought and one, and every card can blend them.
fn halves(v: &[f32]) -> PackedByteArray {
    let h = |v: f32| -> u16 {
        let b = v.clamp(0.0, 1.0).to_bits();
        let e = (b >> 23 & 255) as i32 - 112;
        if e <= 0 { 0 } else { (e as u16) << 10 | (b >> 13 & 1023) as u16 }
    };
    PackedByteArray::from(v.iter().flat_map(|v| h(*v).to_le_bytes()).collect::<Vec<u8>>())
}

#[godot_api]
impl INode3D for BloomSky {
    /// The light, the frost and the clouds of this world are not those of whatever is looked at next: everything as `project.godot` has it.
    fn exit_tree(&mut self) {
        let (mut rs, ps) = (RenderingServer::singleton(), ProjectSettings::singleton());
        for n in ["sky_ambient", "sky_horizon", "sky_zenith", "weather", "air", "wind", "sun_state", "sun_colour", "shade_at", "cloud_state"].into_iter().chain(crate::mill_air::HEARTHS) {
            if let Some(v) = ps.get_setting(&format!("shader_globals/{n}")).try_to::<VarDictionary>().ok().and_then(|d| d.get("value")) {
                rs.global_shader_parameter_set(n, &v);
            }
        }
    }
    fn ready(&mut self) {
        let mut env = Environment::new_gd();
        let sky_mat = material("res://shaders/sky.gdshader");
        let mut sky = Sky::new_gd();
        sky.set_material(&sky_mat);
        sky.set_radiance_size(godot::classes::sky::RadianceSize::SIZE_32);
        sky.set_process_mode(godot::classes::sky::ProcessMode::INCREMENTAL);
        env.set_background(BgMode::SKY);
        env.set_sky(&sky);
        env.set_ambient_source(AmbientSource::DISABLED);
        env.set_reflection_source(ReflectionSource::DISABLED);
        // what is painted red stays red however much light falls on it: nothing is bent on the way to the screen
        env.set_tonemapper(ToneMapper::LINEAR);
        env.set_tonemap_exposure(1.0);
        env.set_fog_enabled(true);
        env.set_fog_mode(FogMode::EXPONENTIAL);
        env.set_fog_sky_affect(0.0);
        env.set_fog_sun_scatter(0.0);
        // a lamp has a halo at night, and nothing else has
        env.set_glow_enabled(true);
        for (i, v) in [0.0f32, 0.0, 0.8, 0.7, 0.5, 0.0, 0.0].into_iter().enumerate() {
            env.set_glow_level(i as i32, v);
        }
        env.set_glow_intensity(0.42);
        env.set_glow_bloom(0.0);
        env.set_glow_hdr_bleed_threshold(1.15);
        env.set_glow_hdr_luminance_cap(3.0);
        env.set_adjustment_enabled(true);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&env);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_shadow_mode(ShadowMode::PARALLEL_2_SPLITS);
        sun.set_param(Param::SHADOW_SPLIT_1_OFFSET, 0.24);
        sun.set_param(Param::SHADOW_MAX_DISTANCE, 80.0);
        // (the ground casts a shadow too, and with less than this it would fall on itself, in dots, when the sun is half way up)
        sun.set_param(Param::SHADOW_NORMAL_BIAS, 2.1);
        sun.set_param(Param::SHADOW_BIAS, 0.05);
        sun.set_param(Param::SHADOW_BLUR, 0.7);

        let aabb = Aabb::new(Vector3::new(-4000.0, -50.0, -4000.0), Vector3::new(41000.0, 700.0, 41000.0));
        for (side, cell, hole) in [(76, 24.0f32, 0.0f32), (46, 96.0, 864.0)] {
            let mut m = material("res://shaders/clouds.gdshader");
            m.set_shader_parameter("side", &side.to_variant());
            m.set_shader_parameter("cell", &cell.to_variant());
            m.set_shader_parameter("hole", &hole.to_variant());
            m.set_shader_parameter("deck", &DECK.to_variant());
            let mut b = BoxMesh::new_gd();
            b.set_material(&m);
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(TransformFormat::TRANSFORM_3D);
            mm.set_mesh(&b);
            mm.set_instance_count(side * side);
            let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0f32];
            mm.set_buffer(&PackedFloat32Array::from(id.repeat((side * side) as usize)));
            let mut n = MultiMeshInstance3D::new_alloc();
            n.set_multimesh(&mm);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(aabb);
            self.base_mut().add_child(&n);
            self.decks.push((m, n));
        }
        let picture = |w: usize, f: Format, bytes: usize| Image::create_from_data(w as i32, w as i32, false, f, &PackedByteArray::from(vec![0u8; w * w * bytes])).and_then(|i| ImageTexture::create_from_image(&i));
        self.ground = picture(N, Format::RGBAH, 8);
        self.roof = picture(64, Format::RF, 4);
        self.lamps = picture(64, Format::RGBA8, 4);
        self.lies = vec![0.0; N * N * 4];
        self.due = self.lies.clone();
        for (count, mode) in [(9000usize, RAIN), (9000, SNOW), (900, SPLASH), (2600, GRIT), (700, MOTE)] {
            let mut m = material("res://shaders/fall.gdshader");
            m.set_shader_parameter("mode", &mode.to_variant());
            if let (Some(r), Some(l)) = (&self.roof, &self.lamps) {
                m.set_shader_parameter("roof", &r.to_variant());
                m.set_shader_parameter("lamps", &l.to_variant());
            }
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&swarm(count));
            n.set_material_override(&m);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(aabb);
            n.set_visible(false);
            self.base_mut().add_child(&n);
            self.swarms.push(Swarm { node: n, mat: m, travel: Vector3::ZERO, amount: 0.0, mode, look: None });
        }
        if let Some(g) = &self.ground {
            for (d, _) in &mut self.decks {
                d.set_shader_parameter("ground_state", &g.to_variant());
                d.set_shader_parameter("map_size", &self.wide.to_variant());
            }
        }
        self.base_mut().add_child(&we);
        self.base_mut().add_child(&sun);
        self.env = Some(env);
        self.sky = Some(sky_mat);
        self.sun = Some(sun);
        self.smooth_sky = 1.0;
    }
}

impl BloomSky {
    /// What the picture is allowed to cost, 0..3.
    pub fn fine(&self) -> usize {
        self.finery as usize
    }
    /// Snow, wet, cloud and rain over the whole map, four numbers to a cell. The picture gets there in
    /// its own time, unless it is wanted `now`.
    pub fn set_ground(&mut self, v: Vec<f32>, now: bool) {
        if v.len() != N * N * 4 {
            return;
        }
        self.due = v;
        if now {
            self.lies.clone_from(&self.due);
            self.mild = None;
            self.lies_t = 0.0;
            self.show_ground();
        }
    }
    fn show_ground(&mut self) {
        if let (Some(t), Some(i)) = (&mut self.ground, Image::create_from_data(N as i32, N as i32, false, Format::RGBAH, &halves(&self.lies))) {
            t.update(&i);
        }
    }
    /// Heights overhead in a 64 m square whose corner is `(x, z)`, and the lamplight there.
    pub fn set_roof(&mut self, x: i32, z: i32, h: &[f32], lamps: Vec<u8>) {
        let b: Vec<u8> = h.iter().flat_map(|v| v.to_le_bytes()).collect();
        if let (Some(t), Some(i)) = (&mut self.roof, Image::create_from_data(64, 64, false, Format::RF, &PackedByteArray::from(b))) {
            t.update(&i);
        }
        if let (Some(t), Some(i)) = (&mut self.lamps, Image::create_from_data(64, 64, false, Format::RGBA8, &PackedByteArray::from(lamps))) {
            t.update(&i);
        }
        for s in &mut self.swarms {
            s.mat.set_shader_parameter("roof_origin", &Vector2::new(x as f32, z as f32).to_variant());
        }
    }
    fn knob(&self, k: &str, d: f32) -> f32 {
        self.knobs.get(k).copied().unwrap_or(d)
    }
    /// Numbers that somebody tries out and that are not the sky's own: whatever has been said since one asked last.
    pub fn others(&mut self) -> Vec<(String, f32)> {
        std::mem::take(&mut self.fresh_knobs)
    }

    /// The weather as one sees it: a little behind what it is, each thing at its own pace.
    fn ease(&mut self, dt: f32, want: &Local) -> Local {
        let Some(mut l) = self.mild else {
            self.flakes = want.snowing as u8 as f32;
            self.mild = Some(*want);
            return *want;
        };
        let k = |rate: f32| 1.0 - (-dt * rate).exp();
        let go = |a: &mut f32, b: f32, rate: f32| *a += (b - *a) * k(rate);
        go(&mut l.temp, want.temp, 0.5);
        go(&mut l.humid, want.humid, 0.3);
        go(&mut l.cloud, want.cloud, 0.22);
        // it begins with single drops, and leaves off with them
        let pace = if want.rain > l.rain { 0.20 } else { 0.32 };
        go(&mut l.rain, want.rain, pace);
        if want.rain == 0.0 && l.rain < 0.006 {
            l.rain = 0.0;
        }
        l.wind += (want.wind - l.wind) * k(0.16);
        go(&mut l.fog, want.fog, 0.14);
        go(&mut l.thunder, want.thunder, 0.3);
        go(&mut l.snow, want.snow, 0.3);
        go(&mut l.wet, want.wet, 0.3);
        go(&mut l.dust, want.dust, 0.12);
        go(&mut l.ash, want.ash, 0.12);
        l.front = want.front;
        l.snowing = want.snowing;
        go(&mut self.flakes, want.snowing as u8 as f32, 0.25);
        self.mild = Some(l);
        l
    }

    pub fn drive(&mut self, dt: f32, c: &Clock, told: &Local, at: &Place) {
        self.clock += dt;
        // (the first time, and when time is put somewhere else, everything is at once as it should be)
        let snap = self.mild.is_none();
        let l = &self.ease(dt, told);
        // the picture of the whole land goes the same way, ten times a second
        self.lies_t += dt;
        if self.lies_t > 0.1 {
            let k = 1.0 - (-self.lies_t * 0.24).exp();
            self.lies_t = 0.0;
            let mut moved = 0.0f32;
            for (a, b) in self.lies.iter_mut().zip(&self.due) {
                let d = (b - *a) * k;
                *a += d;
                moved = moved.max(d.abs());
            }
            if moved > 1e-5 {
                self.show_ground();
            }
        }
        let Place { inside, biome, blight, glare, fume, blaze, works, jump } = *at;
        // (the air of a works closes round one as one goes in, and lets go of one again outside)
        let ease = if snap || jump { 1.0 } else { (dt * 1.5).min(1.0) };
        self.fume += (fume - self.fume) * ease;
        self.within += (works[0] - self.within) * ease;
        if works[0] > 0.0 { self.black = works[2]; }
        let fume = self.fume;
        self.glare = glare;
        let e = c.sun_height();
        let i = (0..KEYS.len() - 1).rfind(|i| KEYS[*i].e <= e).unwrap_or(0);
        let (a, b) = (&KEYS[i], &KEYS[i + 1]);
        let t = ((e - a.e) / (b.e - a.e)).clamp(0.0, 1.0);
        let day = smooth(-0.12, 0.25, e);
        let (rain, snow) = (l.rain * (1.0 - self.flakes), l.rain * self.flakes);
        let over = smooth(0.55, 1.0, l.cloud).max((l.rain * 1.6).min(1.0));
        // a cloud that means it is darker than one that does not, and one with snow in it lighter
        let storm = ((rain * 1.15 + l.thunder * 0.35).min(1.0) + snow * 0.25).min(1.0);
        let lum_ = 0.10 + 0.90 * day;
        let grey = [0.46 * lum_ * (1.0 - 0.58 * storm), 0.51 * lum_ * (1.0 - 0.54 * storm), 0.57 * lum_ * (1.0 - 0.47 * storm)];
        let mut zen = l3(a.zenith, b.zenith, t);
        let mut hor = l3(a.horizon, b.horizon, t);
        zen = l3(zen, grey, over * 0.9);
        hor = l3(hor, l3(grey, [1.0, 1.0, 1.0], 0.10 * lum_), over * 0.9);
        // the blight stains its own sky
        hor = l3(hor, [0.34 * lum_, 0.10 * lum_, 0.08 * lum_], blight * 0.72);
        zen = l3(zen, [0.13 * lum_, 0.05 * lum_, 0.07 * lum_], blight * 0.6);
        // what stands in the air takes the sky's place: mist, sand, ash
        let sand = l3([0.105, 0.066, 0.040], [0.60, 0.37, 0.185], day);
        let cinders = l3([0.030, 0.026, 0.028], [0.30, 0.265, 0.25], day);
        let mist = l3(hor, l3([0.030, 0.040, 0.066], [0.55, 0.59, 0.64], day), 0.55 * l.fog);
        let mut thick = l3(mist, sand, smooth(0.0, 0.55, l.dust));
        thick = l3(thick, cinders, smooth(0.05, 0.9, l.ash) * 0.85);
        let murk = (l.fog * 1.05 + l.dust * 1.5 + l.ash * 0.55 + snow * 0.50 + rain * 0.12).clamp(0.0, 1.0);
        let hor_seen = l3(hor, thick, murk);
        let mut amb = l3(a.amb, b.amb, t);
        let g = (amb[0] + amb[1] + amb[2]) / 3.0;
        amb = l3(amb, [g * 0.95, g, g * 1.06], over * 0.8);
        let dim = 1.0 - 0.10 * over - 0.22 * storm;
        amb = amb.map(|v| v * dim);
        amb = l3(amb, [g * 1.18, g * 0.86, g * 0.60], smooth(0.05, 0.8, l.dust) * 0.75);
        amb = l3(amb, [g * 0.66, g * 0.62, g * 0.62], l.ash * 0.7);
        if self.bright_night {
            let k = (1.0 - day) * 0.85;
            amb = [amb[0] + 0.16 * k, amb[1] + 0.19 * k, amb[2] + 0.27 * k];
        }
        self.flash = (self.flash - dt * 5.0).max(0.0);
        self.strike += dt;
        if l.thunder > 0.05 && bloom_core::rng::hash01(self.clock.to_bits() as u64, &[7]) < l.thunder * dt * 0.22 {
            self.flash = 1.0;
            self.strike = 0.0;
            let h = |k: i64| bloom_core::rng::hash01(self.clock.to_bits() as u64, &[k]);
            let (a, d) = (h(1) * std::f32::consts::TAU, 60.0 + h(2) * h(2) * 900.0);
            self.bolts.push(Vector3::new(a.cos() * d, 0.0, a.sin() * d));
            self.bolt = Vector2::new(a.cos() * d, a.sin() * d);
        }
        // (the sky answers twice, the second time fainter)
        let lightning = self.flash.max(if (0.22..0.34).contains(&self.strike) && l.thunder > 0.02 { 0.45 } else { 0.0 });
        amb = [amb[0] + lightning * 0.27, amb[1] + lightning * 0.32, amb[2] + lightning * 0.43];
        amb = amb.map(|v| v * self.knob("amb", 1.0));
        self.ambient = vec(amb) * self.brightness;

        let night = e < NIGHT;
        let ang = (c.hour() - 12.0) / 12.0 * std::f32::consts::PI;
        let sun_dir = Vector3::new(-ang.sin(), e, 0.42).normalized();
        let phase = ((c.t / bloom_core::time::DAY) / 8.0).rem_euclid(1.0) as f32;
        let ma = ang - phase * std::f32::consts::TAU;
        let moon_dir = Vector3::new(-ma.sin(), ma.cos() * 0.92 + 0.12, 0.30).normalized();
        let moonlit = (1.0 - (phase * 2.0 - 1.0).abs()) * smooth(0.0, 0.25, moon_dir.y);
        let (dir, power) = if night { (moon_dir, (0.25 + 0.75 * moonlit) * smooth(0.0, 0.12, moon_dir.y)) } else { (sun_dir, 1.0) };
        let through = (1.0 - 0.93 * over) * (1.0 - 0.5 * blight) * (1.0 - 0.85 * smooth(0.1, 0.8, l.dust)) * (1.0 - 0.6 * l.ash) * (1.0 - 0.72 * l.fog);
        let energy = (a.sun_e + (b.sun_e - a.sun_e) * t) * power * through * self.knob(if night { "moon" } else { "sun" }, 1.0);
        let sun_c = l3(a.sun, b.sun, t);
        if let Some(s) = &mut self.sun {
            s.set_color(col(sun_c));
            s.set_param(Param::ENERGY, energy);
            s.set_visible(energy > 0.004);
            if dir.y > 0.01 {
                s.look_at_from_position(dir * 100.0, Vector3::ZERO);
            }
        }
        let frost = smooth(1.5, -4.0, l.temp) * smooth(0.35, 0.8, l.humid) * (1.0 - 0.75 * day) * (1.0 - over * 0.5);
        let speed = l.wind.length();
        let low = 1.0 - smooth(0.04, 0.34, (e - 0.06).abs());
        let dens = 0.00062 + 0.00085 * low + 0.0008 * over * l.humid + 0.0026 * rain + 0.024 * l.fog * l.fog + 0.013 * snow * (0.3 + speed * 0.08).min(1.4) + 0.0045 * blight + 0.055 * l.dust * l.dust + 0.0060 * l.dust + 0.0065 * l.ash;
        self.air = Air { sun: crate::conv::g3(dir), power: energy, sky: lum(amb), rain, snow, dust: l.choking(), temp: l.temp, mist: [dens + 0.016 * fume, lum(hor_seen) * (1.0 - fume) + 0.03 * fume] };
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("sky_ambient", &self.ambient.to_variant());
        rs.global_shader_parameter_set("sky_horizon", &vec(hor_seen).to_variant());
        rs.global_shader_parameter_set("sky_zenith", &vec(l3(zen, thick, murk * 0.7)).to_variant());
        rs.global_shader_parameter_set("weather", &Vector4::new(l.wet, (l.snow * 1.4).min(1.0), c.season(), rain).to_variant());
        rs.global_shader_parameter_set("air", &Vector4::new(l.cloud, l.choking(), lightning, frost).to_variant());
        rs.global_shader_parameter_set("sun_state", &Vector4::new(dir.x, dir.y, dir.z, energy).to_variant());
        rs.global_shader_parameter_set("sun_colour", &vec(sun_c).to_variant());
        rs.global_shader_parameter_set("cloud_state", &Vector4::new(self.drift.x, self.drift.y, 1.0 / (SHADE as f32 * SHADE_STEP), DECK).to_variant());
        self.shade_from_clouds(if snap { SHADE } else { 6 });

        // the wind breathes
        let want = speed * (0.75 + 0.35 * (self.clock * 0.31).sin() + 0.25 * (self.clock * 0.83).sin());
        self.gust += (want - self.gust) * (dt * 0.8).min(1.0);
        let wd = if speed > 0.1 { l.wind / speed } else { glam::Vec2::X };
        rs.global_shader_parameter_set("wind", &Vector4::new(wd.x, wd.y, (0.25 + self.gust * 0.085).min(2.0), self.clock).to_variant());
        self.drift += Vector2::new(l.wind.x, l.wind.y) * dt * 0.9;

        self.smooth_sky += (inside - self.smooth_sky) * (dt * 1.6).min(1.0);
        // The eye opens in the dark and shuts before a field of snow, not all the way, and takes its time:
        // longer to get used to the dark than to the light.
        let open = (0.16 / glare.max(1e-3)).powf(0.20).clamp(0.92, 1.45);
        // (in a works it is open as far as it is, and that is that: whoever gets used to that dark sees nothing of what it is for)
        let open = open + (works[1] - open) * works[0];
        self.pupil += (open - self.pupil) * if snap || jump { 1.0 } else { 1.0 - (-dt * if open < self.pupil { 1.5 } else { 0.55 }).exp() };
        if let Some(env) = &mut self.env {
            // (in a works it is soot that shines by the light of the fires, and breathes with them. Where one can afford it a sheet before the picture does that,
            // round every fire by itself, `mill_haze.gdshader`; this is for whoever cannot)
            let soot = if self.finery == 0 { fume } else { 0.0 };
            env.set_fog_density(dens + 0.014 * soot);
            env.set_fog_light_color(col(l3(hor_seen, [0.80, 0.29, 0.075], soot)));
            // indoors and underground the air is not full of daylight
            env.set_fog_light_energy((0.12 + 0.88 * smooth(0.0, 0.55, self.smooth_sky)) * (1.0 - soot) + 0.16 * blaze * soot);
            // mist lies in the low places, thickest at dawn
            env.set_fog_height(bloom_core::world::map::SEA + 9.0);
            env.set_fog_height_density(0.018 * l.fog + 0.004 * l.humid * (1.0 - day));
            // (and a bulb in soot has more of a halo than one in the open air)
            env.set_glow_intensity(0.42 + 0.34 * self.within);
            env.set_glow_hdr_bleed_threshold(1.15 - 0.25 * self.within);
        }
        let expo = self.pupil * self.knob("expo", 1.0);
        if let Some(env) = &mut self.env {
            env.set_tonemap_exposure(expo);
        }
        self.finish(if snap || jump { 1e3 } else { dt }, e, day, over, storm, biome, blight, l);

        // sun on one side and rain on the other
        let bow = (rain * 3.0).min(1.0).max(l.wet * 0.5 * (l.rain > 0.0) as u8 as f32) * smooth(0.10, 0.5, energy) * smooth(0.02, 0.12, e) * smooth(0.72, 0.45, e) * (1.0 - murk);
        self.bow += (bow - self.bow) * if snap { 1.0 } else { 1.0 - (-dt * 0.15).exp() };
        let glow_amt = (a.glow_amt + (b.glow_amt - a.glow_amt) * t) * (1.0 - over * 0.85);
        if let Some(m) = &mut self.sky {
            let t_ = &mut self.told_sky;
            for (k, v) in [("zenith", zen), ("horizon", hor), ("glow", l3(a.glow, b.glow, t)), ("sun_color", sun_c), ("overcast_color", l3(grey, hor, 0.35)), ("murk_color", thick)] {
                t_.colour(m, k, v);
            }
            for (k, v) in [
                ("glow_amount", glow_amt), ("sun_shown", smooth(-0.10, -0.02, e)), ("moon_phase", phase), ("stars", a.stars + (b.stars - a.stars) * t), ("overcast", over), ("flash", lightning * 0.30),
                ("aurora", smooth(4.0, -10.0, l.temp) * smooth(-0.2, -0.5, e) * 0.8), ("murk", murk), ("bow", self.bow),
            ] {
                t_.number(m, k, v, 0.002);
            }
            t_.way(m, "sun_dir", sun_dir);
            t_.way(m, "moon_dir", moon_dir);
            // (stars that twinkle six times a second twinkle enough)
            t_.number(m, "clock", self.clock, 0.16);
        }
        // by day pale on blue, hardly lighter than the sky they are in; at the ends of the day embers on violet, at night what the
        // moon allows
        let sunset = 1.0 - smooth(0.02, 0.36, (e - 0.02).abs());
        let moonlight = 0.012 + 0.036 * moonlit;
        let mut lit = l3([moonlight * 0.80, moonlight * 0.92, moonlight * 1.25], [0.50, 0.53, 0.60], day);
        let mut shade = l3([0.005, 0.007, 0.014], [0.235, 0.280, 0.390], day);
        let mut belly = l3([0.007, 0.009, 0.018], [0.290, 0.340, 0.450], day);
        lit = l3(lit, [0.40 * lum_, 0.215 * lum_, 0.180 * lum_], sunset * 0.94);
        shade = l3(shade, [0.120 * lum_, 0.082 * lum_, 0.105 * lum_], sunset * 0.92);
        belly = l3(belly, [0.230 * lum_, 0.120 * lum_, 0.115 * lum_], sunset * 0.90);
        // under a closed sky there is no side the sun is on
        let flat = grey.map(|v| v * 1.12);
        lit = l3(lit, flat, over * 0.55);
        shade = l3(shade, grey.map(|v| v * 0.62), over * 0.80);
        belly = l3(belly, grey.map(|v| v * 0.88), over * 0.86);
        for c in [&mut lit, &mut shade, &mut belly] {
            *c = l3(*c, thick, murk * 0.35);
        }
        let deck_dir = if e < -0.15 { moon_dir } else { sun_dir };
        let cam = self.base().get_viewport().and_then(|v| v.get_camera_3d()).map_or(Vector3::ZERO, |c| c.get_global_position());
        for ((d, _), t_) in self.decks.iter_mut().zip(&mut self.told_decks) {
            d.set_shader_parameter("drift", &self.drift.to_variant());
            t_.number(d, "evolve", self.clock * 0.05, 0.0004);
            for (k, v) in [("lit", lit), ("dim", shade), ("belly", belly), ("haze", hor_seen), ("rim", sun_c.map(|v| v * energy * 0.35))] {
                t_.colour(d, k, v);
            }
            t_.number(d, "murk", dens * 0.85, 0.00001);
            t_.way(d, "sun_dir", deck_dir);
            t_.say(d, "bolt", [cam.x * 0.01, cam.z * 0.01, lightning, 0.0], 0.02, &Vector3::new(cam.x + self.bolt.x, cam.z + self.bolt.y, lightning).to_variant());
        }
        for f in &mut self.far {
            f.set_shader_parameter("night", &(1.0 - day).to_variant());
            f.set_shader_parameter("hour", &c.hour().to_variant());
        }
        self.falling(dt, snap, l, rain, snow, biome, blight, day, c.season());
    }

    /// How much cloud there is over a spot of the map, between one cell of the weather and the next.
    fn cover(&self, x: f32, z: f32) -> f32 {
        let cell = self.wide / N as f32;
        let (u, v) = (x / cell - 0.5, z / cell - 0.5);
        let at = |i: f32, k: f32| self.lies[((k.clamp(0.0, N as f32 - 1.0) as usize) * N + i.clamp(0.0, N as f32 - 1.0) as usize) * 4 + 2];
        let (a, b) = (u.floor(), v.floor());
        let (p, q) = (u - a, v - b);
        (at(a, b) * (1.0 - p) + at(a + 1.0, b) * p) * (1.0 - q) + (at(a, b + 1.0) * (1.0 - p) + at(a + 1.0, b + 1.0) * p) * q
    }
    /// Draw on at the picture of what comes through the clouds: so many rows of it, and when it is done, show it and begin again.
    fn shade_from_clouds(&mut self, rows: usize) {
        let cam = self.base().get_viewport().and_then(|v| v.get_camera_3d()).map_or(Vector3::ZERO, |c| c.get_global_position());
        if self.shade.is_empty() {
            self.shade = vec![255; SHADE * SHADE];
        }
        for _ in 0..rows {
            if self.shade_row == 0 {
                let half = SHADE as f32 * SHADE_STEP * 0.5;
                let g = |v: f32| (v / SHADE_STEP).floor() * SHADE_STEP - half;
                self.shade_from = Vector2::new(g(cam.x - self.drift.x), g(cam.z - self.drift.y));
            }
            let change = self.clock * 0.05;
            let z = self.shade_from.y + (self.shade_row as f32 + 0.5) * SHADE_STEP;
            for i in 0..SHADE {
                let x = self.shade_from.x + (i as f32 + 0.5) * SHADE_STEP;
                let cover = self.cover(x + self.drift.x, z + self.drift.y);
                let (qx, qz) = (x / 210.0, z / 210.0);
                let d = soft_noise(qx + change * 0.10, qz + change * 0.10) * 0.52 + soft_noise(qx * 2.3 - change * 0.16 + 9.0, qz * 2.3 - change * 0.16 + 9.0) * 0.30 + 0.09;
                let t = d - (0.74 + (0.18 - 0.74) * smooth(0.0, 0.95, cover));
                self.shade[self.shade_row * SHADE + i] = ((1.0 - 0.46 * smooth(-0.03, 0.09, t)) * 255.0) as u8;
            }
            self.shade_row = (self.shade_row + 1) % SHADE;
            if self.shade_row != 0 {
                continue;
            }
            let Some(i) = Image::create_from_data(SHADE as i32, SHADE as i32, false, Format::R8, &PackedByteArray::from(self.shade.as_slice())) else { return };
            let mut rs = RenderingServer::singleton();
            match &mut self.shade_tex {
                Some(t) => t.update(&i),
                None => {
                    self.shade_tex = ImageTexture::create_from_image(&i);
                    if let Some(t) = &self.shade_tex {
                        rs.global_shader_parameter_set("cloud_shade", &t.to_variant());
                    }
                }
            }
            let mean = self.shade.iter().map(|v| *v as f32).sum::<f32>() / (255.0 * (SHADE * SHADE) as f32);
            rs.global_shader_parameter_set("shade_at", &Vector4::new(self.shade_from.x, self.shade_from.y, mean, 0.0).to_variant());
        }
    }

    /// Lay the grade of this hour, this weather and this country over the picture.
    #[allow(clippy::too_many_arguments)]
    fn finish(&mut self, dt: f32, e: f32, day: f32, over: f32, storm: f32, biome: u8, blight: f32, l: &Local) {
        let noon = Grade { shade: [1.0, 1.0, 1.0], light: [1.0, 1.0, 1.0], sat: 1.06, punch: 0.10, lift: 0.028 };
        let gold = Grade { shade: [0.99, 0.985, 1.02], light: [1.01, 1.0, 0.98], sat: 1.08, punch: 0.10, lift: 0.028 };
        let dark = Grade { shade: [0.96, 0.99, 1.06], light: [1.0, 1.0, 1.0], sat: 1.0, punch: 0.06, lift: 0.012 };
        let low = 1.0 - smooth(0.02, 0.36, (e - 0.04).abs());
        let mut g = dark.mix(noon, day).mix(gold, low * 0.9);
        g = g.mix(Grade { sat: 0.98, punch: 0.10, ..noon }, over * 0.7);
        g = g.mix(Grade { sat: 0.90, punch: 0.16, ..noon }, storm * 0.6);
        // every country has a light of its own, but one would hardly know
        let b = Biome::from_u8(biome);
        let of = |s: V3, l: V3, sat: f32, punch: f32| Grade { shade: s, light: l, sat, punch, lift: 0.026 };
        let (own, much) = match b {
            Biome::Desert | Biome::Badlands | Biome::BoneWaste | Biome::Savanna | Biome::Steppe | Biome::OliveHills => (of([1.0, 0.99, 0.98], [1.02, 1.0, 0.97], 1.06, 0.10), 0.6),
            Biome::Jungle | Biome::Mangrove | Biome::Marsh | Biome::Bamboo => (of([0.98, 1.01, 0.99], [1.0, 1.01, 0.97], 1.08, 0.10), 0.5),
            Biome::Darkwood | Biome::Taiga | Biome::Redwood | Biome::Pinewood => (of([0.98, 1.0, 1.01], [1.01, 1.0, 0.98], 1.04, 0.13), 0.5),
            Biome::SnowTaiga | Biome::Tundra | Biome::Peaks | Biome::Glacier | Biome::Alpine => (of([0.98, 1.0, 1.03], [0.995, 1.0, 1.01], 1.02, 0.12), 0.6),
            Biome::Volcanic | Biome::Rustfields => (of([1.01, 0.985, 0.98], [1.02, 0.99, 0.96], 0.96, 0.15), 0.7),
            Biome::Blight => (of([1.03, 0.95, 0.95], [1.04, 0.96, 0.91], 0.88, 0.20), 0.85),
            _ => (noon, 0.0),
        };
        g = g.mix(own, much * (0.35 + 0.65 * day) * (1.0 - 0.5 * over));
        g = g.mix(of([1.0, 0.96, 0.92], [1.03, 0.99, 0.92], 0.94, 0.08), smooth(0.05, 0.7, l.dust) * 0.8);
        g = g.mix(of([1.03, 0.93, 0.94], [1.04, 0.95, 0.91], 0.85, 0.20), blight * 0.5);
        // in a works the dark is dark, and everything else has been standing in smoke for a hundred years. (`bloom_mill/src/draw.rs` prints its pictures the same way)
        let amber = Grade { shade: [1.02, 0.97, 0.90], light: [1.02, 1.0, 0.95], sat: 1.10, punch: 0.14, lift: 0.010 };
        // (the black one has been printed on cold paper)
        let carbide = Grade { shade: [0.97, 0.97, 1.00], light: [1.0, 1.0, 1.0], sat: 0.98, punch: 0.20, lift: 0.006 };
        g = g.mix(amber.mix(carbide, self.black), self.fume.max(self.within));
        g.sat *= self.knob("sat", 1.0);
        g.punch += self.knob("punch", 0.0);
        g.lift += self.knob("lift", 0.0);
        let now = self.grade.map_or(g, |w| w.mix(g, 1.0 - (-dt * if self.within > 0.0 { 1.3 } else { 0.45 }).exp()));
        self.grade = Some(now);
        self.grade_t -= dt;
        if self.grade_t > 0.0 && dt < 100.0 || self.graded.as_ref().is_some_and(|o| o.off(&now) < 0.004) {
            return;
        }
        self.grade_t = 0.4;
        self.graded = Some(now);
        let step = |i: usize| if i == 0 { 0.0 } else if i == LUT - 1 { 1.0 } else { (i as f32 + 0.5) / LUT as f32 };
        let mut v: Array<Gd<Image>> = Array::new();
        for b in 0..LUT {
            let mut px = Vec::with_capacity(LUT * LUT * 3);
            for g in 0..LUT {
                for r in 0..LUT {
                    px.extend(now.of([step(r), step(g), step(b)]).map(|v| (v * 255.0 + 0.5) as u8));
                }
            }
            if let Some(i) = Image::create_from_data(LUT as i32, LUT as i32, false, Format::RGB8, &PackedByteArray::from(px)) {
                v.push(&i);
            }
        }
        match &mut self.lut {
            Some(t) => t.update(&v),
            None => {
                let mut t = ImageTexture3D::new_gd();
                t.create(Format::RGB8, LUT as i32, LUT as i32, LUT as i32, false, &v);
                if let Some(env) = &mut self.env {
                    env.set_adjustment_color_correction(&t);
                }
                self.lut = Some(t);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn falling(&mut self, dt: f32, snap: bool, l: &Local, rain: f32, snow: f32, biome: u8, blight: f32, day: f32, season: f32) {
        let w = Vector3::new(l.wind.x, 0.0, l.wind.y);
        let blow = l.wind.length();
        let dry = l.rain < 0.02;
        // ---- petals in spring groves, leaves in autumn, ash and sparks under the fire, fireflies on warm
        // nights, spores where nothing healthy grows, pollen and dust in the sun
        let b = Biome::from_u8(biome);
        let warm = l.temp > 11.0 && dry;
        let spring = season < 0.9 || season > 3.6;
        let fall = (1.55..2.8).contains(&season);
        let c = |r: f32, g: f32, b: f32| Color::from_rgb(r, g, b);
        let gale = (blow * 0.05).min(0.5);
        let (mode, amount, tint, tint2, op) = if blight > 0.25 {
            (SPORE, 0.8 * blight, c(0.80, 0.42, 0.36), c(0.62, 0.66, 0.40), 0.85)
        } else if l.ash > 0.12 {
            // by day it is flakes; at night, on the mountain itself, one sees which of them still burn
            if day < 0.45 && b == Biome::Volcanic { (EMBER, (l.ash * 0.8).min(1.0), c(1.0, 0.46, 0.12), c(0.95, 0.24, 0.06), 0.92) } else { (FLAKE, (l.ash * 1.3).min(1.0), c(0.34, 0.31, 0.31), c(0.60, 0.57, 0.55), 0.92) }
        } else if matches!(b, Biome::CherryGrove | Biome::Jacaranda | Biome::FlowerSea) && l.temp > 2.0 && rain < 0.4 {
            let v = if spring { 0.75 } else { 0.22 };
            if b == Biome::Jacaranda { (LEAF, v + gale * 0.4, c(0.66, 0.52, 0.92), c(0.80, 0.70, 0.98), 0.95) } else { (LEAF, v + gale * 0.4, c(0.98, 0.72, 0.83), c(1.0, 0.90, 0.94), 0.95) }
        } else if matches!(b, Biome::MapleWood | Biome::Oakwood | Biome::Birchwood | Biome::GoldenWood | Biome::Darkwood | Biome::Meadow | Biome::Bamboo) && fall && rain < 0.6 {
            let much = match b { Biome::MapleWood | Biome::GoldenWood => 0.55, Biome::Meadow => 0.10, _ => 0.32 };
            (LEAF, much * (0.5 + gale * 2.0).min(1.3), c(0.88, 0.44, 0.13), if b == Biome::MapleWood { c(0.72, 0.20, 0.10) } else { c(0.86, 0.68, 0.20) }, 0.95)
        } else if day < 0.2 && warm && matches!(b, Biome::Meadow | Biome::Marsh | Biome::Oakwood | Biome::Lavender | Biome::Darkwood | Biome::CherryGrove | Biome::Bamboo | Biome::Mangrove | Biome::Jungle) {
            (FIREFLY, 0.26, c(0.72, 0.95, 0.16), c(0.95, 0.86, 0.22), 0.95)
        } else if matches!(b, Biome::Darkwood | Biome::Jungle | Biome::Mangrove) && day > 0.3 && dry {
            // whatever lives on dead wood lets go its dust
            (SPORE, 0.35, c(0.86, 0.90, 0.72), c(0.70, 0.86, 0.62), 0.30)
        } else if day > 0.45 && warm && l.cloud < 0.75 {
            (MOTE, 0.75, c(1.0, 0.95, 0.78), c(1.0, 0.90, 0.60), 0.40)
        } else {
            (-1, 0.0, Color::WHITE, Color::WHITE, 0.0)
        };
        let fine = self.finery;
        let less = if fine == 0 { 0.5 } else { 1.0 };
        let k = |rate: f32| 1.0 - (-dt * rate).exp();
        let clock = self.clock;
        for s in &mut self.swarms {
            let (want, vel, bx) = match s.mode {
                RAIN => (if rain > 0.0 { (rain * 1.25 + 0.03) * less } else { 0.0 }, w * 0.45 + Vector3::new(0.0, -19.0, 0.0), Vector3::new(36.0, 26.0, 36.0)),
                SNOW => (if snow > 0.0 { (snow * 1.35 + 0.04) * less } else { 0.0 }, w * 0.62 + Vector3::new(0.0, -2.1 - blow * 0.10, 0.0), Vector3::new(34.0, 22.0, 34.0)),
                SPLASH => (if fine > 0 { rain * 1.2 } else { 0.0 }, Vector3::ZERO, Vector3::new(26.0, 8.0, 26.0)),
                GRIT => (l.dust * 1.6, w * 1.05 + Vector3::new(0.0, -0.15, 0.0), Vector3::new(30.0, 16.0, 30.0)),
                m => {
                    // one sort goes before another comes
                    let v = match m { LEAF => w * (0.30 + gale) + Vector3::new(0.0, -0.95, 0.0), FLAKE => w * 0.35 + Vector3::new(0.0, -0.62, 0.0), EMBER => w * 0.3 + Vector3::new(0.0, 0.85, 0.0), SPORE => w * 0.06 + Vector3::new(0.0, 0.05, 0.0), FIREFLY => Vector3::ZERO, _ => w * 0.12 };
                    (if s.look == Some((mode, tint)) { amount } else { 0.0 }, v, Vector3::new(30.0, 14.0, 30.0))
                }
            };
            let lazy = !matches!(s.mode, RAIN | SNOW | SPLASH | GRIT);
            s.amount += (want.min(1.0) - s.amount) * if snap { 1.0 } else if lazy { k(0.6) } else { k(1.6) };
            if lazy && mode >= 0 && s.look != Some((mode, tint)) && (s.amount < 0.02 || s.look.is_none() || snap) {
                s.mode = mode;
                s.look = Some((mode, tint));
                s.mat.set_shader_parameter("mode", &mode.to_variant());
                s.mat.set_shader_parameter("tint", &tint.to_variant());
                s.mat.set_shader_parameter("tint2", &tint2.to_variant());
                s.mat.set_shader_parameter("opacity", &op.to_variant());
                s.amount = if snap { amount } else { 0.021 };
            }
            // keep the sum small so precision holds over a long session
            s.travel += vel * dt;
            s.travel = Vector3::new(s.travel.x % (bx.x * 1024.0), s.travel.y % (bx.y * 1024.0), s.travel.z % (bx.z * 1024.0));
            let on = s.amount > 0.008;
            s.node.set_visible(on);
            if !on {
                continue;
            }
            for (k, v) in [("amount", s.amount.to_variant()), ("travel", s.travel.to_variant()), ("velocity", vel.to_variant()), ("clock", clock.to_variant()), ("box", bx.to_variant())] {
                s.mat.set_shader_parameter(k, &v);
            }
            let look = match s.mode {
                RAIN => Some((c(0.70, 0.78, 0.88), c(0.80, 0.86, 0.94), 0.30)),
                SNOW => Some((c(0.95, 0.97, 1.0), c(0.86, 0.92, 1.0), 0.95)),
                SPLASH => Some((c(0.80, 0.87, 0.95), c(0.90, 0.94, 1.0), 0.50)),
                GRIT => Some((c(0.86, 0.66, 0.42), c(0.70, 0.50, 0.30), 0.55)),
                _ => None,
            };
            if let Some((a, b, o)) = look {
                s.mat.set_shader_parameter("tint", &a.to_variant());
                s.mat.set_shader_parameter("tint2", &b.to_variant());
                s.mat.set_shader_parameter("opacity", &o.to_variant());
            }
        }
    }
}

#[godot_api]
impl BloomSky {
    /// Strikes since last asked, as offsets from the viewer: near ones are loud and soon.
    #[func]
    fn lightning(&mut self) -> PackedVector3Array {
        std::mem::take(&mut self.bolts).into()
    }
    /// Try another number for something while looking at pictures.
    #[func]
    fn tune(&mut self, name: GString, v: f32) {
        self.knobs.insert(name.to_string(), v);
        // (those with a dot in them belong to somebody else: `dusk.shaft` to the light of the scrap works)
        if name.to_string().contains('.') { self.fresh_knobs.push((name.to_string(), v)); }
    }
    /// Let lightning strike there, from the viewer.
    #[func]
    fn strike_at(&mut self, off: Vector3) {
        self.flash = 1.0;
        self.strike = 0.0;
        self.bolt = Vector2::new(off.x, off.z);
        self.bolts.push(off);
    }
    /// How large the world is that all this is over. Before anything listens.
    pub fn set_wide(&mut self, m: f32) {
        self.wide = m;
        for (d, _) in &mut self.decks {
            d.set_shader_parameter("map_size", &m.to_variant());
        }
    }
    /// Materials whose surfaces collect snow and rain.
    #[func]
    pub fn listen(&mut self, mut m: Gd<ShaderMaterial>) {
        m.set_shader_parameter("map_size", &self.wide.to_variant());
        if let Some(g) = &self.ground {
            m.set_shader_parameter("ground_state", &g.to_variant());
        }
        self.listeners.push(m);
    }
    #[func]
    pub fn listen_far(&mut self, m: Gd<ShaderMaterial>) {
        self.listen(m.clone());
        self.far.push(m);
    }
    /// How much trouble to take over the picture: see `finery`.
    #[func]
    pub fn dress(&mut self, much: i32) {
        self.finery = much.clamp(0, 3);
        let k = self.finery as usize;
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("finery", &(k as f32).to_variant());
        // the picture shadows are kept in (its side is a power of two, or the engine takes the next one up)
        rs.directional_shadow_atlas_set_size([1024, 2048, 2048, 4096][k], true);
        rs.directional_soft_shadow_filter_set_quality([ShadowQuality::HARD, ShadowQuality::HARD, ShadowQuality::HARD, ShadowQuality::SOFT_LOW][k]);
        if let Some(mut v) = self.base().get_viewport() {
            v.set_msaa_3d([Msaa::DISABLED, Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_4X][k]);
        }
        if let Some(s) = &mut self.sun {
            s.set_shadow_mode(if k < 3 { ShadowMode::PARALLEL_2_SPLITS } else { ShadowMode::PARALLEL_4_SPLITS });
            // (the second of four begins at a fifth of the way: the first has to end before that)
            s.set_param(Param::SHADOW_SPLIT_1_OFFSET, if k < 3 { 0.24 } else { 0.08 });
        }
        // (the farther of the two lattices of cloud is the cheaper one to miss)
        if let Some((_, n)) = self.decks.get_mut(1) {
            n.set_visible(k > 0);
        }
        if let Some(env) = &mut self.env {
            env.set_glow_enabled(k >= 1);
        }
    }
    #[func]
    pub fn shadow_distance(&mut self, d: f32) {
        if let Some(s) = &mut self.sun {
            s.set_shadow(d > 1.0);
            s.set_param(Param::SHADOW_MAX_DISTANCE, d.max(8.0));
        }
        RenderingServer::singleton().global_shader_parameter_set("shadow_far", &d.max(8.0).to_variant());
    }
    /// How bright what one looks at is, and how far the eye has opened for it.
    #[func]
    fn eye(&self) -> Vector2 {
        Vector2::new(self.glare, self.pupil)
    }
    #[func]
    pub fn environment(&self) -> Option<Gd<Environment>> {
        self.env.clone()
    }
}
