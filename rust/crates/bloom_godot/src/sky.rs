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
    ArrayMesh, BoxMesh, DirectionalLight3D, Environment, Image, ImageTexture, ImageTexture3D, MeshInstance3D, MultiMesh, MultiMeshInstance3D, RenderingServer, ResourceLoader,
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
    Key { e: -0.95, zenith: [0.0035, 0.0075, 0.025], horizon: [0.014, 0.026, 0.062], glow: [0.10, 0.10, 0.22], glow_amt: 0.0, sun: [0.50, 0.66, 1.0], sun_e: 0.44, amb: [0.034, 0.050, 0.104], stars: 1.0 },
    Key { e: -0.30, zenith: [0.0052, 0.0105, 0.034], horizon: [0.024, 0.038, 0.088], glow: [0.20, 0.12, 0.26], glow_amt: 0.10, sun: [0.50, 0.66, 1.0], sun_e: 0.36, amb: [0.038, 0.054, 0.112], stars: 0.95 },
    Key { e: -0.10, zenith: [0.034, 0.054, 0.175], horizon: [0.255, 0.140, 0.265], glow: [0.90, 0.24, 0.18], glow_amt: 0.62, sun: [1.0, 0.40, 0.26], sun_e: 0.0, amb: [0.082, 0.084, 0.165], stars: 0.35 },
    Key { e: 0.02, zenith: [0.076, 0.122, 0.355], horizon: [0.660, 0.320, 0.270], glow: [1.0, 0.38, 0.12], glow_amt: 1.00, sun: [1.0, 0.42, 0.16], sun_e: 0.80, amb: [0.148, 0.142, 0.236], stars: 0.02 },
    Key { e: 0.10, zenith: [0.086, 0.180, 0.470], horizon: [0.760, 0.490, 0.320], glow: [1.0, 0.52, 0.20], glow_amt: 0.80, sun: [1.0, 0.58, 0.28], sun_e: 1.36, amb: [0.184, 0.198, 0.304], stars: 0.0 },
    Key { e: 0.24, zenith: [0.078, 0.215, 0.570], horizon: [0.640, 0.620, 0.560], glow: [1.0, 0.70, 0.40], glow_amt: 0.40, sun: [1.0, 0.77, 0.50], sun_e: 1.66, amb: [0.222, 0.262, 0.376], stars: 0.0 },
    Key { e: 0.50, zenith: [0.050, 0.192, 0.585], horizon: [0.420, 0.620, 0.830], glow: [1.0, 0.86, 0.60], glow_amt: 0.14, sun: [1.0, 0.91, 0.76], sun_e: 1.82, amb: [0.250, 0.316, 0.456], stars: 0.0 },
    Key { e: 1.10, zenith: [0.038, 0.168, 0.560], horizon: [0.385, 0.610, 0.850], glow: [1.0, 0.92, 0.76], glow_amt: 0.06, sun: [1.0, 0.95, 0.86], sun_e: 1.86, amb: [0.266, 0.338, 0.484], stars: 0.0 },
];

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
    /// how strong colours are, how steep the way from dark to light, how far black is from black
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
    /// how far the eye is open, and for what
    #[init(val = 1.0)]
    pupil: f32,
    glare: f32,
    grade: Option<Grade>,
    graded: Option<Grade>,
    grade_t: f32,
    lut: Option<Gd<ImageTexture3D>>,
    /// 0 plain, 1 relief and sheen, 2 mirrors in water and puddles, 3 also light standing in the air
    #[init(val = 2)]
    finery: i32,
    /// numbers tried out while looking at pictures: `view.tscn -- tune=sun:0.9,punch:0.3`
    knobs: BTreeMap<String, f32>,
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
        // (a gentle shoulder: a field in the sun keeps its green, and snow its hollows)
        env.set_tonemapper(ToneMapper::FILMIC);
        env.set_tonemap_white(8.0);
        env.set_tonemap_exposure(0.8);
        env.set_fog_enabled(true);
        env.set_fog_mode(FogMode::EXPONENTIAL);
        env.set_fog_sky_affect(0.0);
        // a lamp has a halo of its own size, and does not run over half the picture
        env.set_glow_enabled(true);
        for (i, v) in [0.0f32, 0.9, 1.0, 0.55, 0.22, 0.0, 0.0].into_iter().enumerate() {
            env.set_glow_level(i as i32, v);
        }
        env.set_glow_intensity(0.72);
        env.set_glow_bloom(0.0);
        env.set_glow_hdr_bleed_threshold(1.05);
        env.set_glow_hdr_luminance_cap(6.0);
        env.set_adjustment_enabled(true);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&env);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_param(Param::SHADOW_MAX_DISTANCE, 150.0);
        sun.set_param(Param::SHADOW_NORMAL_BIAS, 1.2);
        sun.set_param(Param::SHADOW_BIAS, 0.04);
        sun.set_param(Param::SHADOW_BLUR, 0.6);

        let aabb = Aabb::new(Vector3::new(-4000.0, -50.0, -4000.0), Vector3::new(41000.0, 700.0, 41000.0));
        for (side, cell, hole) in [(96, 24.0f32, 0.0f32), (58, 96.0, 1104.0)] {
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
        let Place { inside, biome, blight, glare } = *at;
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
        let dim = 1.0 - 0.20 * over - 0.26 * storm;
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
        let dens = 0.00020 + 0.0008 * over * l.humid + 0.0026 * rain + 0.024 * l.fog * l.fog + 0.013 * snow * (0.3 + speed * 0.08).min(1.4) + 0.0045 * blight + 0.055 * l.dust * l.dust + 0.0060 * l.dust + 0.0065 * l.ash;
        self.air = Air { sun: crate::conv::g3(dir), power: energy, sky: lum(amb), rain, snow, dust: l.choking(), temp: l.temp, mist: [dens, lum(hor_seen)] };
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("sky_ambient", &self.ambient.to_variant());
        rs.global_shader_parameter_set("sky_horizon", &vec(hor_seen).to_variant());
        rs.global_shader_parameter_set("sky_zenith", &vec(l3(zen, thick, murk * 0.7)).to_variant());
        rs.global_shader_parameter_set("weather", &Vector4::new(l.wet, (l.snow * 1.4).min(1.0), c.season(), rain).to_variant());
        rs.global_shader_parameter_set("air", &Vector4::new(l.cloud, l.choking(), lightning, frost).to_variant());
        rs.global_shader_parameter_set("sun_state", &Vector4::new(dir.x, dir.y, dir.z, energy).to_variant());
        rs.global_shader_parameter_set("sun_colour", &vec(sun_c).to_variant());
        rs.global_shader_parameter_set("cloud_state", &Vector4::new(self.drift.x, self.drift.y, self.clock * 0.05, DECK).to_variant());

        // the wind breathes
        let want = speed * (0.75 + 0.35 * (self.clock * 0.31).sin() + 0.25 * (self.clock * 0.83).sin());
        self.gust += (want - self.gust) * (dt * 0.8).min(1.0);
        let wd = if speed > 0.1 { l.wind / speed } else { glam::Vec2::X };
        rs.global_shader_parameter_set("wind", &Vector4::new(wd.x, wd.y, (0.25 + self.gust * 0.085).min(2.0), self.clock).to_variant());
        self.drift += Vector2::new(l.wind.x, l.wind.y) * dt * 0.9;

        self.smooth_sky += (inside - self.smooth_sky) * (dt * 1.6).min(1.0);
        // The eye opens in the dark and shuts before a field of snow, not all the way, and takes its time:
        // longer to get used to the dark than to the light.
        let open = (0.20 / glare.max(1e-3)).powf(0.27).clamp(0.62, 1.55);
        self.pupil += (open - self.pupil) * if snap { 1.0 } else { 1.0 - (-dt * if open < self.pupil { 1.5 } else { 0.55 }).exp() };
        if let Some(env) = &mut self.env {
            env.set_fog_density(dens);
            env.set_fog_light_color(col(hor_seen));
            // indoors and underground the air is not full of daylight
            env.set_fog_light_energy(0.12 + 0.88 * smooth(0.0, 0.55, self.smooth_sky));
            env.set_fog_sun_scatter(0.14 * (1.0 - over) * (1.0 - murk * 0.6));
            // mist lies in the low places, thickest at dawn
            env.set_fog_height(bloom_core::world::map::SEA + 9.0);
            env.set_fog_height_density(0.018 * l.fog + 0.004 * l.humid * (1.0 - day));
            if self.finery >= 3 {
                env.set_volumetric_fog_density(0.0026 + 0.008 * l.humid * over + 0.045 * l.fog + 0.010 * rain + 0.03 * l.dust);
                env.set_volumetric_fog_albedo(col(l3([0.92, 0.95, 1.0], hor_seen, 0.35)));
            }
        }
        let base = 0.86 + 0.22 * (1.0 - day);
        let expo = base * self.pupil * self.knob("expo", 1.0);
        if let Some(env) = &mut self.env {
            env.set_tonemap_exposure(expo);
        }
        self.finish(if snap { 1e3 } else { dt }, e, day, over, storm, biome, blight, l);

        // sun on one side and rain on the other
        let bow = (rain * 3.0).min(1.0).max(l.wet * 0.5 * (l.rain > 0.0) as u8 as f32) * smooth(0.10, 0.5, energy) * smooth(0.02, 0.12, e) * smooth(0.72, 0.45, e) * (1.0 - murk);
        self.bow += (bow - self.bow) * if snap { 1.0 } else { 1.0 - (-dt * 0.15).exp() };
        let glow_amt = (a.glow_amt + (b.glow_amt - a.glow_amt) * t) * (1.0 - over * 0.85);
        if let Some(m) = &mut self.sky {
            for (k, v) in [
                ("zenith", col(zen).to_variant()), ("horizon", col(hor).to_variant()), ("glow", col(l3(a.glow, b.glow, t)).to_variant()), ("glow_amount", glow_amt.to_variant()),
                ("sun_dir", sun_dir.to_variant()), ("sun_color", col(sun_c).to_variant()), ("sun_shown", smooth(-0.10, -0.02, e).to_variant()), ("moon_dir", moon_dir.to_variant()),
                ("moon_phase", phase.to_variant()), ("stars", (a.stars + (b.stars - a.stars) * t).to_variant()), ("overcast", over.to_variant()), ("overcast_color", col(l3(grey, hor, 0.35)).to_variant()),
                ("flash", (lightning * 0.30).to_variant()), ("clock", self.clock.to_variant()), ("aurora", (smooth(4.0, -10.0, l.temp) * smooth(-0.2, -0.5, e) * 0.8).to_variant()),
                ("murk", murk.to_variant()), ("murk_color", col(thick).to_variant()), ("bow", self.bow.to_variant()),
            ] {
                m.set_shader_parameter(k, &v);
            }
        }
        // by day white on blue-grey, at the ends of the day fire on violet, at night what the moon allows
        let sunset = 1.0 - smooth(0.02, 0.34, (e - 0.01).abs());
        let moonlight = 0.026 + 0.075 * moonlit;
        let mut lit = l3([moonlight * 0.80, moonlight * 0.95, moonlight * 1.30], [0.98, 0.97, 0.95], day);
        let mut shade = l3([0.008, 0.012, 0.026], [0.40, 0.48, 0.63], day);
        let mut belly = l3([0.012, 0.017, 0.035], [0.58, 0.655, 0.77], day);
        lit = l3(lit, [1.12 * lum_, 0.55 * lum_, 0.36 * lum_], sunset * 0.92);
        shade = l3(shade, [0.33 * lum_, 0.19 * lum_, 0.36 * lum_], sunset * 0.90);
        belly = l3(belly, [0.86 * lum_, 0.36 * lum_, 0.36 * lum_], sunset * 0.80);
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
        for (d, _) in &mut self.decks {
            for (k, v) in [
                ("drift", self.drift.to_variant()), ("evolve", (self.clock * 0.05).to_variant()), ("lit", col(lit).to_variant()), ("dim", col(shade).to_variant()), ("belly", col(belly).to_variant()),
                ("haze", col(hor_seen).to_variant()), ("murk", (dens * 0.85).to_variant()), ("sun_dir", deck_dir.to_variant()), ("rim", col(sun_c.map(|v| v * energy)).to_variant()),
                ("bolt", Vector3::new(cam.x + self.bolt.x, cam.z + self.bolt.y, lightning).to_variant()),
            ] {
                d.set_shader_parameter(k, &v);
            }
        }
        for f in &mut self.far {
            f.set_shader_parameter("night", &(1.0 - day).to_variant());
            f.set_shader_parameter("hour", &c.hour().to_variant());
        }
        self.falling(dt, snap, l, rain, snow, biome, blight, day, c.season());
    }

    /// Lay the grade of this hour, this weather and this country over the picture.
    #[allow(clippy::too_many_arguments)]
    fn finish(&mut self, dt: f32, e: f32, day: f32, over: f32, storm: f32, biome: u8, blight: f32, l: &Local) {
        let noon = Grade { shade: [0.95, 0.99, 1.07], light: [1.025, 1.005, 0.965], sat: 1.16, punch: 0.20, lift: 0.0 };
        let gold = Grade { shade: [0.93, 0.93, 1.13], light: [1.06, 0.995, 0.91], sat: 1.18, punch: 0.22, lift: 0.004 };
        let dark = Grade { shade: [0.86, 0.96, 1.20], light: [1.02, 0.99, 0.96], sat: 1.02, punch: 0.16, lift: 0.012 };
        let low = 1.0 - smooth(0.02, 0.36, (e - 0.04).abs());
        let mut g = dark.mix(noon, day).mix(gold, low * 0.9);
        g = g.mix(Grade { shade: [0.94, 0.99, 1.06], light: [0.99, 1.0, 1.0], sat: 0.98, punch: 0.18, lift: 0.004 }, over * 0.7);
        g = g.mix(Grade { shade: [0.90, 1.0, 1.05], light: [0.96, 1.0, 0.99], sat: 0.86, punch: 0.28, lift: 0.0 }, storm * 0.6);
        // every country has a light of its own
        let b = Biome::from_u8(biome);
        let of = |s: V3, l: V3, sat: f32, punch: f32| Grade { shade: s, light: l, sat, punch, lift: 0.0 };
        let (own, much) = match b {
            Biome::Desert | Biome::Badlands | Biome::BoneWaste | Biome::Savanna | Biome::Steppe | Biome::OliveHills => (of([0.98, 0.95, 1.02], [1.06, 1.0, 0.90], 1.14, 0.22), 0.6),
            Biome::Jungle | Biome::Mangrove | Biome::Marsh | Biome::Bamboo => (of([0.92, 1.03, 0.98], [1.02, 1.02, 0.92], 1.14, 0.20), 0.55),
            Biome::Darkwood | Biome::Taiga | Biome::Redwood | Biome::Pinewood => (of([0.90, 1.01, 1.03], [1.03, 1.0, 0.93], 1.08, 0.24), 0.5),
            Biome::SnowTaiga | Biome::Tundra | Biome::Peaks | Biome::Glacier | Biome::Alpine => (of([0.91, 0.99, 1.13], [0.99, 1.0, 1.03], 1.06, 0.24), 0.6),
            Biome::CherryGrove | Biome::Lavender | Biome::FlowerSea | Biome::Jacaranda => (of([0.97, 0.96, 1.09], [1.04, 0.99, 0.98], 1.20, 0.16), 0.55),
            Biome::Volcanic | Biome::Rustfields => (of([1.0, 0.96, 1.0], [1.04, 0.98, 0.93], 0.90, 0.30), 0.7),
            Biome::Blight => (of([1.03, 0.92, 0.95], [1.05, 0.95, 0.88], 0.84, 0.34), 0.85),
            _ => (noon, 0.0),
        };
        g = g.mix(own, much * (0.35 + 0.65 * day) * (1.0 - 0.5 * over));
        g = g.mix(of([1.0, 0.93, 0.88], [1.05, 0.98, 0.88], 0.90, 0.10), smooth(0.05, 0.7, l.dust) * 0.8);
        g = g.mix(of([1.03, 0.90, 0.94], [1.04, 0.94, 0.90], 0.80, 0.34), blight * 0.5);
        g.sat *= self.knob("sat", 1.0);
        g.punch += self.knob("punch", 0.0);
        g.lift += self.knob("lift", 0.0);
        let now = self.grade.map_or(g, |w| w.mix(g, 1.0 - (-dt * 0.45).exp()));
        self.grade = Some(now);
        self.grade_t -= dt;
        if self.grade_t > 0.0 || self.graded.as_ref().is_some_and(|o| o.off(&now) < 0.004) {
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
    }
    /// Let lightning strike there, from the viewer.
    #[func]
    fn strike_at(&mut self, off: Vector3) {
        self.flash = 1.0;
        self.strike = 0.0;
        self.bolt = Vector2::new(off.x, off.z);
        self.bolts.push(off);
    }
    /// Materials whose surfaces collect snow and rain.
    #[func]
    pub fn listen(&mut self, mut m: Gd<ShaderMaterial>) {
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
        let k = self.finery;
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("finery", &(k.min(2) as f32).to_variant());
        // the picture shadows are kept in: half as fine where nobody has the memory for it
        rs.directional_shadow_atlas_set_size([2048, 4096, 4096, 6144][k as usize], true);
        rs.directional_soft_shadow_filter_set_quality([ShadowQuality::HARD, ShadowQuality::SOFT_LOW, ShadowQuality::SOFT_LOW, ShadowQuality::SOFT_MEDIUM][k as usize]);
        if let Some(mut v) = self.base().get_viewport() {
            v.set_msaa_3d([Msaa::DISABLED, Msaa::MSAA_2X, Msaa::MSAA_2X, Msaa::MSAA_4X][k as usize]);
        }
        if let Some(s) = &mut self.sun {
            s.set_shadow_mode([ShadowMode::PARALLEL_2_SPLITS, ShadowMode::PARALLEL_4_SPLITS, ShadowMode::PARALLEL_4_SPLITS, ShadowMode::PARALLEL_4_SPLITS][k as usize]);
        }
        // (the farther of the two lattices of cloud is the cheaper one to miss)
        if let Some((_, n)) = self.decks.get_mut(1) {
            n.set_visible(k > 0);
        }
        if let Some(env) = &mut self.env {
            let air = k >= 3;
            env.set_volumetric_fog_enabled(air);
            env.set_volumetric_fog_length(110.0);
            env.set_volumetric_fog_anisotropy(0.62);
            env.set_volumetric_fog_ambient_inject(0.0);
            env.set_volumetric_fog_sky_affect(0.0);
            env.set_glow_enabled(k >= 1);
        }
    }
    #[func]
    pub fn shadow_distance(&mut self, d: f32) {
        if let Some(s) = &mut self.sun {
            s.set_shadow(d > 1.0);
            s.set_param(Param::SHADOW_MAX_DISTANCE, d.max(8.0));
        }
        for m in &mut self.listeners {
            m.set_shader_parameter("shadow_far", &d.max(8.0).to_variant());
        }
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
