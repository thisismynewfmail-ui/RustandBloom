//! `BloomSky`: sun, moon, stars, cloud decks, fog and everything that falls.

use bloom_core::time::Clock;
use bloom_core::world::weather::{Local, N};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::environment::{AmbientSource, BgMode, FogMode, ReflectionSource, ToneMapper};
use godot::classes::image::Format;
use godot::classes::light_3d::Param;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, BoxMesh, DirectionalLight3D, Environment, Image, ImageTexture, MeshInstance3D, MultiMesh, MultiMeshInstance3D, RenderingServer, ResourceLoader,
    Shader, ShaderMaterial, Sky, WorldEnvironment,
};
use godot::prelude::*;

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
#[rustfmt::skip]
const KEYS: [Key; 8] = [
    Key { e: -0.95, zenith: [0.006, 0.012, 0.038], horizon: [0.022, 0.036, 0.084], glow: [0.10, 0.10, 0.22], glow_amt: 0.0, sun: [0.52, 0.66, 1.0], sun_e: 0.30, amb: [0.026, 0.038, 0.082], stars: 1.0 },
    Key { e: -0.30, zenith: [0.008, 0.016, 0.048], horizon: [0.036, 0.050, 0.112], glow: [0.20, 0.12, 0.26], glow_amt: 0.10, sun: [0.52, 0.66, 1.0], sun_e: 0.25, amb: [0.030, 0.043, 0.092], stars: 0.95 },
    Key { e: -0.10, zenith: [0.036, 0.058, 0.180], horizon: [0.260, 0.150, 0.270], glow: [0.90, 0.26, 0.18], glow_amt: 0.62, sun: [1.0, 0.42, 0.26], sun_e: 0.0, amb: [0.074, 0.078, 0.152], stars: 0.35 },
    Key { e: 0.02, zenith: [0.080, 0.130, 0.360], horizon: [0.680, 0.340, 0.270], glow: [1.0, 0.40, 0.12], glow_amt: 1.00, sun: [1.0, 0.42, 0.16], sun_e: 0.80, amb: [0.140, 0.138, 0.230], stars: 0.02 },
    Key { e: 0.10, zenith: [0.092, 0.190, 0.480], horizon: [0.800, 0.520, 0.330], glow: [1.0, 0.54, 0.20], glow_amt: 0.80, sun: [1.0, 0.58, 0.28], sun_e: 1.45, amb: [0.180, 0.196, 0.300], stars: 0.0 },
    Key { e: 0.24, zenith: [0.086, 0.230, 0.580], horizon: [0.700, 0.660, 0.580], glow: [1.0, 0.72, 0.40], glow_amt: 0.40, sun: [1.0, 0.78, 0.52], sun_e: 1.85, amb: [0.220, 0.258, 0.370], stars: 0.0 },
    Key { e: 0.50, zenith: [0.058, 0.210, 0.600], horizon: [0.460, 0.660, 0.860], glow: [1.0, 0.86, 0.60], glow_amt: 0.14, sun: [1.0, 0.92, 0.78], sun_e: 2.05, amb: [0.250, 0.315, 0.450], stars: 0.0 },
    Key { e: 1.10, zenith: [0.044, 0.186, 0.580], horizon: [0.420, 0.650, 0.880], glow: [1.0, 0.92, 0.76], glow_amt: 0.06, sun: [1.0, 0.96, 0.88], sun_e: 2.10, amb: [0.270, 0.340, 0.480], stars: 0.0 },
];

/// How high the clouds ride.
const DECK: f32 = 272.0;

fn l3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn col(c: [f32; 3]) -> Color {
    Color::from_rgb(c[0].max(0.0).powf(1.0 / 2.2), c[1].max(0.0).powf(1.0 / 2.2), c[2].max(0.0).powf(1.0 / 2.2))
}
fn vec(c: [f32; 3]) -> Vector3 {
    Vector3::new(c[0], c[1], c[2])
}

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomSky {
    base: Base<Node3D>,
    env: Option<Gd<Environment>>,
    sky: Option<Gd<ShaderMaterial>>,
    sun: Option<Gd<DirectionalLight3D>>,
    decks: Vec<Gd<ShaderMaterial>>,
    fall: Option<Gd<ShaderMaterial>>,
    fall_node: Option<Gd<MeshInstance3D>>,
    motes: Option<Gd<ShaderMaterial>>,
    motes_node: Option<Gd<MeshInstance3D>>,
    ground: Option<Gd<ImageTexture>>,
    roof: Option<Gd<ImageTexture>>,
    /// Materials that need to know about snow and wet ground.
    listeners: Vec<Gd<ShaderMaterial>>,
    far: Vec<Gd<ShaderMaterial>>,
    drift: Vector2,
    travel: Vector3,
    motes_travel: Vector3,
    gust: f32,
    clock: f32,
    #[var]
    flash: f32,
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
    /// 0 plain, 1 relief and sheen, 2 mirrors in water and puddles, 3 also light standing in the air
    #[init(val = 2)]
    finery: i32,
    /// What the shaders were last told, for the HUD and people.
    pub ambient: Vector3,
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
        env.set_tonemapper(ToneMapper::ACES);
        env.set_tonemap_white(7.0);
        env.set_tonemap_exposure(1.0);
        env.set_fog_enabled(true);
        env.set_fog_mode(FogMode::EXPONENTIAL);
        env.set_fog_sky_affect(0.0);
        env.set_glow_enabled(true);
        env.set_glow_intensity(0.62);
        env.set_glow_bloom(0.015);
        env.set_glow_hdr_bleed_threshold(1.35);
        env.set_adjustment_enabled(true);
        env.set_adjustment_saturation(1.08);
        env.set_adjustment_contrast(1.02);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&env);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_param(Param::SHADOW_MAX_DISTANCE, 150.0);
        sun.set_param(Param::SHADOW_NORMAL_BIAS, 1.2);
        sun.set_param(Param::SHADOW_BIAS, 0.04);
        sun.set_param(Param::SHADOW_BLUR, 0.6);

        let aabb = Aabb::new(Vector3::new(-4000.0, -50.0, -4000.0), Vector3::new(25000.0, 600.0, 25000.0));
        for (side, cell, hole) in [(96, 24.0f32, 0.0f32), (58, 96.0, 1104.0)] {
            let mut m = material("res://shaders/clouds.gdshader");
            m.set_shader_parameter("side", &side.to_variant());
            m.set_shader_parameter("cell", &cell.to_variant());
            m.set_shader_parameter("hole", &hole.to_variant());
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
            self.decks.push(m);
        }
        let blank = Image::create_from_data(N as i32, N as i32, false, Format::RGBA8, &PackedByteArray::from(vec![0u8; N * N * 4]));
        self.ground = blank.and_then(|i| ImageTexture::create_from_image(&i));
        let open = Image::create_from_data(64, 64, false, Format::RF, &PackedByteArray::from(vec![0u8; 64 * 64 * 4]));
        self.roof = open.and_then(|i| ImageTexture::create_from_image(&i));
        for (count, slot) in [(9000usize, 0), (420, 1)] {
            let m = material("res://shaders/fall.gdshader");
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&swarm(count));
            n.set_material_override(&m);
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            n.set_custom_aabb(aabb);
            n.set_visible(false);
            self.base_mut().add_child(&n);
            if slot == 0 {
                self.fall = Some(m);
                self.fall_node = Some(n);
            } else {
                self.motes = Some(m);
                self.motes_node = Some(n);
            }
        }
        if let Some(g) = &self.ground {
            for d in &mut self.decks {
                d.set_shader_parameter("ground_state", &g.to_variant());
            }
        }
        if let Some(r) = &self.roof {
            for m in [&mut self.fall, &mut self.motes].into_iter().flatten() {
                m.set_shader_parameter("roof", &r.to_variant());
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
    /// Snow, wet, cloud and rain over the whole map.
    pub fn set_ground(&mut self, rgba: Vec<u8>) {
        if let (Some(t), Some(i)) = (&mut self.ground, Image::create_from_data(N as i32, N as i32, false, Format::RGBA8, &PackedByteArray::from(rgba))) {
            t.update(&i);
        }
    }
    /// Heights overhead in a 64 m square whose corner is `(x, z)`.
    pub fn set_roof(&mut self, x: i32, z: i32, h: &[f32]) {
        let b: Vec<u8> = h.iter().flat_map(|v| v.to_le_bytes()).collect();
        if let (Some(t), Some(i)) = (&mut self.roof, Image::create_from_data(64, 64, false, Format::RF, &PackedByteArray::from(b))) {
            t.update(&i);
        }
        for m in [&mut self.fall, &mut self.motes].into_iter().flatten() {
            m.set_shader_parameter("roof_origin", &Vector2::new(x as f32, z as f32).to_variant());
        }
    }

    /// `inside` is the sky light where the camera stands, 0..1; `biome` picks the drifting motes.
    pub fn drive(&mut self, dt: f32, c: &Clock, l: &Local, inside: f32, biome: u8, blight: f32) {
        self.clock += dt;
        let e = c.sun_height();
        let i = (0..KEYS.len() - 1).rfind(|i| KEYS[*i].e <= e).unwrap_or(0);
        let (a, b) = (&KEYS[i], &KEYS[i + 1]);
        let t = ((e - a.e) / (b.e - a.e)).clamp(0.0, 1.0);
        let day = smooth(-0.12, 0.25, e);
        let over = smooth(0.55, 1.0, l.cloud).max((l.rain * 1.6).min(1.0));
        let storm = (l.rain * 1.3).min(1.0);
        let lum = 0.10 + 0.90 * day;
        let grey = [0.50 * lum * (1.0 - 0.45 * storm), 0.55 * lum * (1.0 - 0.42 * storm), 0.61 * lum * (1.0 - 0.36 * storm)];
        let mut zen = l3(a.zenith, b.zenith, t);
        let mut hor = l3(a.horizon, b.horizon, t);
        zen = l3(zen, grey, over * 0.9);
        hor = l3(hor, l3(grey, [1.0, 1.0, 1.0], 0.10 * lum), over * 0.9);
        // the blight stains its own sky
        hor = l3(hor, [0.34 * lum, 0.10 * lum, 0.08 * lum], blight * 0.72);
        zen = l3(zen, [0.13 * lum, 0.05 * lum, 0.07 * lum], blight * 0.6);
        let mut amb = l3(a.amb, b.amb, t);
        let g = (amb[0] + amb[1] + amb[2]) / 3.0;
        amb = l3(amb, [g * 0.95, g, g * 1.06], over * 0.8);
        let dim = 1.0 - 0.22 * over - 0.22 * storm;
        amb = amb.map(|v| v * dim);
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
        }
        amb = amb.map(|v| v + self.flash * 0.55);
        self.ambient = vec(amb) * self.brightness;

        let night = e < -0.06;
        let ang = (c.hour() - 12.0) / 12.0 * std::f32::consts::PI;
        let sun_dir = Vector3::new(-ang.sin(), e, 0.42).normalized();
        let phase = ((c.t / bloom_core::time::DAY) / 8.0).rem_euclid(1.0) as f32;
        let ma = ang - phase * std::f32::consts::TAU;
        let moon_dir = Vector3::new(-ma.sin(), ma.cos() * 0.92 + 0.12, 0.30).normalized();
        let moonlit = (1.0 - (phase * 2.0 - 1.0).abs()) * smooth(0.0, 0.25, moon_dir.y);
        let (dir, power) = if night { (moon_dir, (0.25 + 0.75 * moonlit) * smooth(0.0, 0.12, moon_dir.y)) } else { (sun_dir, 1.0) };
        let energy = (a.sun_e + (b.sun_e - a.sun_e) * t) * power * (1.0 - 0.93 * over) * (1.0 - 0.5 * blight);
        if let Some(s) = &mut self.sun {
            s.set_color(col(l3(a.sun, b.sun, t)));
            s.set_param(Param::ENERGY, energy);
            s.set_visible(energy > 0.004);
            if dir.y > 0.01 {
                s.look_at_from_position(dir * 100.0, Vector3::ZERO);
            }
        }
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("sky_ambient", &self.ambient.to_variant());
        rs.global_shader_parameter_set("sky_horizon", &vec(hor).to_variant());
        rs.global_shader_parameter_set("sky_zenith", &vec(zen).to_variant());
        rs.global_shader_parameter_set("weather", &Vector4::new(0.0, 0.0, c.season(), if l.snowing { 0.0 } else { l.rain }).to_variant());
        rs.global_shader_parameter_set("sun_state", &Vector4::new(dir.x, dir.y, dir.z, energy).to_variant());
        rs.global_shader_parameter_set("sun_colour", &vec(l3(a.sun, b.sun, t)).to_variant());
        rs.global_shader_parameter_set("cloud_state", &Vector4::new(self.drift.x, self.drift.y, self.clock * 0.05, DECK).to_variant());

        // the wind breathes
        let speed = l.wind.length();
        let want = speed * (0.75 + 0.35 * (self.clock * 0.31).sin() + 0.25 * (self.clock * 0.83).sin());
        self.gust += (want - self.gust) * (dt * 0.8).min(1.0);
        let wd = if speed > 0.1 { l.wind / speed } else { glam::Vec2::X };
        rs.global_shader_parameter_set("wind", &Vector4::new(wd.x, wd.y, (0.25 + self.gust * 0.085).min(2.0), self.clock).to_variant());
        self.drift += Vector2::new(l.wind.x, l.wind.y) * dt * 0.9;

        self.smooth_sky += (inside - self.smooth_sky) * (dt * 1.6).min(1.0);
        if let Some(env) = &mut self.env {
            let snow = if l.snowing { l.rain } else { 0.0 };
            let dens = 0.00022 + 0.0011 * over * l.humid + 0.0030 * l.rain + 0.022 * l.fog * l.fog + 0.016 * snow * (0.3 + speed * 0.08).min(1.4) + 0.0045 * blight;
            env.set_fog_density(dens);
            env.set_fog_light_color(col(hor));
            // indoors and underground the air is not full of daylight
            env.set_fog_light_energy(0.12 + 0.88 * smooth(0.0, 0.55, self.smooth_sky));
            env.set_fog_sun_scatter(0.16 * (1.0 - over));
            // mist lies in the low places, thickest at dawn
            env.set_fog_height(bloom_core::world::map::SEA + 9.0);
            env.set_fog_height_density(0.018 * l.fog + 0.004 * l.humid * (1.0 - day));
            // the eye opens in the dark: indoors by day, and at night
            env.set_tonemap_exposure(1.04 + 0.40 * day * (1.0 - smooth(0.05, 0.75, self.smooth_sky)) + 0.34 * (1.0 - day));
            if self.finery >= 3 {
                env.set_volumetric_fog_density(0.0030 + 0.010 * l.humid * over + 0.045 * l.fog + 0.012 * l.rain);
                env.set_volumetric_fog_albedo(col(l3([0.92, 0.95, 1.0], hor, 0.35)));
            }
        }
        if let Some(m) = &mut self.sky {
            m.set_shader_parameter("zenith", &col(zen).to_variant());
            m.set_shader_parameter("horizon", &col(hor).to_variant());
            m.set_shader_parameter("glow", &col(l3(a.glow, b.glow, t)).to_variant());
            m.set_shader_parameter("glow_amount", &((a.glow_amt + (b.glow_amt - a.glow_amt) * t) * (1.0 - over * 0.85)).to_variant());
            m.set_shader_parameter("sun_dir", &sun_dir.to_variant());
            m.set_shader_parameter("sun_color", &col(l3(a.sun, b.sun, t)).to_variant());
            m.set_shader_parameter("sun_shown", &smooth(-0.10, -0.02, e).to_variant());
            m.set_shader_parameter("moon_dir", &moon_dir.to_variant());
            m.set_shader_parameter("moon_phase", &phase.to_variant());
            m.set_shader_parameter("stars", &(a.stars + (b.stars - a.stars) * t).to_variant());
            m.set_shader_parameter("overcast", &over.to_variant());
            m.set_shader_parameter("overcast_color", &col(l3(grey, hor, 0.35)).to_variant());
            m.set_shader_parameter("flash", &(self.flash * 0.5).to_variant());
            m.set_shader_parameter("clock", &self.clock.to_variant());
            m.set_shader_parameter("aurora", &(smooth(4.0, -10.0, l.temp) * smooth(-0.2, -0.5, e) * 0.8).to_variant());
        }
        // by day white on blue-grey, at the ends of the day fire on violet, at night what the moon allows
        let sunset = 1.0 - smooth(0.02, 0.34, (e - 0.01).abs());
        let moonlight = 0.030 + 0.075 * moonlit;
        let lit = l3([moonlight * 0.80, moonlight * 0.95, moonlight * 1.30], [1.06, 1.05, 1.03], day);
        let dimc = l3([0.010, 0.014, 0.028], [0.44, 0.52, 0.66], day);
        let lit = l3(lit, [1.15 * lum, 0.60 * lum, 0.34 * lum], sunset * 0.92);
        let dimc = l3(dimc, [0.30 * lum, 0.20 * lum, 0.34 * lum], sunset * 0.88);
        let lit = l3(lit, grey, over * 0.30);
        for d in &mut self.decks {
            d.set_shader_parameter("drift", &self.drift.to_variant());
            d.set_shader_parameter("evolve", &(self.clock * 0.05).to_variant());
            d.set_shader_parameter("lit", &col(lit).to_variant());
            d.set_shader_parameter("dim", &col(dimc).to_variant());
            d.set_shader_parameter("haze", &col(hor).to_variant());
            d.set_shader_parameter("sun_dir", &(if night { moon_dir } else { sun_dir }).to_variant());
            d.set_shader_parameter("rim", &col(l3(a.sun, b.sun, t).map(|v| v * energy)).to_variant());
            d.set_shader_parameter("flash", &self.flash.to_variant());
            d.set_shader_parameter("deck", &DECK.to_variant());
        }
        for f in &mut self.far {
            f.set_shader_parameter("night", &(1.0 - day).to_variant());
            f.set_shader_parameter("hour", &c.hour().to_variant());
        }
        self.falling(dt, l, biome, blight, day, c.season());
    }

    fn falling(&mut self, dt: f32, l: &Local, biome: u8, blight: f32, day: f32, season: f32) {
        use bloom_core::world::map::Biome;
        let w = Vector3::new(l.wind.x, 0.0, l.wind.y);
        let vel = if l.snowing { w * 0.55 + Vector3::new(0.0, -2.2 - l.wind.length() * 0.10, 0.0) } else { w * 0.35 + Vector3::new(0.0, -19.0, 0.0) };
        self.travel += vel * dt;
        // keep the sum small so precision holds over a long session
        let wrap = Vector3::new(36.0 * 1024.0, 26.0 * 1024.0, 36.0 * 1024.0);
        self.travel = Vector3::new(self.travel.x % wrap.x, self.travel.y % wrap.y, self.travel.z % wrap.z);
        if let (Some(n), Some(m)) = (&mut self.fall_node, &mut self.fall) {
            n.set_visible(l.rain > 0.0);
            if l.rain > 0.0 {
                m.set_shader_parameter("mode", &(l.snowing as i32).to_variant());
                m.set_shader_parameter("amount", &(l.rain * 1.5 + 0.12).min(1.0).to_variant());
                m.set_shader_parameter("velocity", &vel.to_variant());
                m.set_shader_parameter("travel", &self.travel.to_variant());
                m.set_shader_parameter("clock", &self.clock.to_variant());
                m.set_shader_parameter("tint", &(if l.snowing { Color::from_rgb(0.97, 0.98, 1.0) } else { Color::from_rgb(0.66, 0.76, 0.90) }).to_variant());
                m.set_shader_parameter("opacity", &(if l.snowing { 0.92f32 } else { 0.55 }).to_variant());
            }
        }
        // petals in spring groves, leaves in autumn, ash over the blight, fireflies on warm nights
        let b = Biome::from_u8(biome);
        let warm = l.temp > 11.0 && l.rain == 0.0;
        let spring = season < 0.9 || season > 3.6;
        let (mode, amount, tint, op) = if blight > 0.25 {
            (3, blight, Color::from_rgb(0.62, 0.46, 0.42), 0.85)
        } else if b == Biome::CherryGrove && l.temp > 2.0 {
            (2, if spring { 0.9 } else { 0.35 }, Color::from_rgb(0.98, 0.74, 0.84), 0.95)
        } else if matches!(b, Biome::MapleWood | Biome::Oakwood | Biome::Birchwood) && (1.55..2.7).contains(&season) {
            (2, 0.40, Color::from_rgb(0.90, 0.52, 0.18), 0.95)
        } else if day < 0.2 && warm && matches!(b, Biome::Meadow | Biome::Marsh | Biome::Oakwood | Biome::Lavender | Biome::Darkwood | Biome::CherryGrove) {
            (4, 0.30, Color::from_rgb(0.86, 0.95, 0.36), 0.95)
        } else if day > 0.6 && warm && l.cloud < 0.6 {
            (5, 0.6, Color::from_rgb(1.0, 0.96, 0.80), 0.35)
        } else {
            (5, 0.0, Color::WHITE, 0.0)
        };
        let v = match mode {
            2 => w * 0.4 + Vector3::new(0.0, -0.9, 0.0),
            3 => w * 0.3 + Vector3::new(0.0, -0.45, 0.0),
            4 => Vector3::ZERO,
            _ => w * 0.12,
        };
        self.motes_travel += v * dt;
        if let (Some(n), Some(m)) = (&mut self.motes_node, &mut self.motes) {
            n.set_visible(amount > 0.01);
            m.set_shader_parameter("mode", &mode.to_variant());
            m.set_shader_parameter("amount", &amount.to_variant());
            m.set_shader_parameter("travel", &self.motes_travel.to_variant());
            m.set_shader_parameter("clock", &self.clock.to_variant());
            m.set_shader_parameter("tint", &tint.to_variant());
            m.set_shader_parameter("opacity", &op.to_variant());
            m.set_shader_parameter("box", &Vector3::new(30.0, 14.0, 30.0).to_variant());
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
        RenderingServer::singleton().global_shader_parameter_set("finery", &(self.finery.min(2) as f32).to_variant());
        if let Some(env) = &mut self.env {
            let air = self.finery >= 3;
            env.set_volumetric_fog_enabled(air);
            env.set_volumetric_fog_length(110.0);
            env.set_volumetric_fog_anisotropy(0.62);
            env.set_volumetric_fog_ambient_inject(0.0);
            env.set_volumetric_fog_sky_affect(0.0);
            env.set_glow_enabled(self.finery >= 1);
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
    #[func]
    pub fn environment(&self) -> Option<Gd<Environment>> {
        self.env.clone()
    }
}
