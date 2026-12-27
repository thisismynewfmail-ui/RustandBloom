//! Pictures and sounds made in Rust, for scripts to use.

use crate::conv;
use crate::terrain::{upload, BloomTerrain};
use bloom_core::civ::names;
use bloom_core::llm::wire;
use bloom_core::rng::Rng;
use bloom_core::sound;
use bloom_core::world::mesh;
use bloom_core::world::scene;
use bloom_core::world::{glyph, plate, seals};
use godot::classes::audio_stream_wav::{Format, LoopMode};
use godot::classes::{ArrayMesh, AudioStreamWav, Image, ImageTexture, MeshInstance3D, ResourceLoader, Shader, ShaderMaterial};
use godot::prelude::*;
use parking_lot::Mutex;
use std::collections::BTreeMap;

#[derive(GodotClass)]
#[class(init, base=RefCounted)]
pub struct BloomArt {
    base: Base<RefCounted>,
}

#[godot_api]
impl BloomArt {
    /// A pictogram of the interface (`glyph.rs`): flat and white (0), milled out of metal (1),
    /// or only the light it sheds (2).
    #[func]
    fn glyph(name: GString, size: i32, how: i32) -> Gd<ImageTexture> {
        let (n, size) = (name.to_string(), size.clamp(6, 512));
        if !glyph::known(&n) {
            godot_error!("no pictogram is called {n}");
        }
        conv::texture(&match how { 1 => glyph::stamp(&n, size), 2 => glyph::halo(&n, size), _ => glyph::draw(&n, size) }, false)
    }

    /// What stands for a settlement on the map (`seals.rs`): its sort, size, realm, how well it is known (0..3), and
    /// whether anybody still lives there.
    #[func]
    fn seal(sort: i32, size: i32, realm: i32, ken: i32, gone: bool, px: i32) -> Gd<ImageTexture> {
        use bloom_core::life::bearings::{Ken, Sort};
        let k = [Ken::Not, Ken::Told, Ken::Seen, Ken::Been][ken.clamp(0, 3) as usize];
        conv::texture(&seals::seal(Sort::ALL[sort.clamp(0, 13) as usize], size.clamp(0, 5) as u8, realm.clamp(0, 9) as u8, k, gone, px), false)
    }

    /// A piece of metalwork (`plate.rs`), so many units across, at so many pixels to the unit.
    #[func]
    fn plate(kind: GString, w: f32, h: f32, t: f32, px: f32) -> Gd<ImageTexture> {
        conv::texture(&plate::draw(&kind.to_string(), w.clamp(2.0, 2400.0), h.clamp(2.0, 1400.0), t, px.clamp(0.5, 4.0)), false)
    }

    /// The frame of a window in the four strips it is drawn in, above, below, left and right, each
    /// with where it goes; and last, where the lamp in its side is (nothing if it has none).
    #[func]
    fn frame(w: f32, h: f32, t: f32, px: f32) -> VarArray {
        let [l, up, r, dn, _] = plate::FRAME;
        let snap = |v: f32| (v * px).ceil() / px;
        let (l, up, r, dn) = (snap(l + 1.0), snap(up + 1.0), snap(r + 1.0), snap(dn + 1.0));
        let mut out = VarArray::new();
        for (x, y, pw, ph) in [(0.0, 0.0, w, up), (0.0, h - dn, w, dn), (0.0, up, l, h - up - dn), (w - r, up, r, h - up - dn)] {
            let t = conv::texture(&plate::part("window", w, h, t, x, y, pw, ph, px), false);
            out.push(&varray![Rect2::new(Vector2::new(x, y), Vector2::new(pw, ph)), &t].to_variant());
        }
        out.push(&plate::lamp_slot(h, t).map_or(Variant::nil(), |(a, b)| Vector2::new(a, b).to_variant()));
        out
    }

    /// The ghost of a circuit board, to be laid under a chart.
    #[func]
    fn circuit(size: i32) -> Gd<ImageTexture> {
        conv::texture(&plate::circuit(size.clamp(64, 1024)), false)
    }

    /// A name for a world.
    #[func]
    fn word(seed: i64) -> GString {
        let mut r = Rng::new(seed as u64);
        let c = r.below(9) as u8;
        GString::from(&names::place(c, &mut r))
    }

    /// A noise by name; those that go on for ever loop by themselves.
    #[func]
    fn sound(name: GString, take: i32) -> Gd<AudioStreamWav> {
        let n = name.to_string();
        wav(&sound::make(&n, take as u32), sound::round(&n))
    }
    /// The same, but an animal's voice (or a morning full of them) takes a while to make and is made on another
    /// thread: nothing, until it is ready.
    #[func]
    fn noise(name: GString, take: i32) -> Variant {
        static ASKED: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());
        let n = name.to_string();
        if sound::voices::carry(&n).is_none() {
            return Self::sound(name, take).to_variant();
        }
        let t = format!("noise {n} {take}");
        if let Some(Work::Noise(v, round)) = DONE.lock().remove(&t) {
            return wav(&v, round).to_variant();
        }
        if ASKED.lock().insert(t.clone()) {
            begin(&t, move || Work::Noise(sound::make(&n, take as u32), sound::round(&n)));
        }
        Variant::nil()
    }
    /// How far off an animal can be heard, metres; nought for whatever is no animal.
    #[func]
    fn carry(name: GString) -> f32 {
        sound::voices::carry(&name.to_string()).unwrap_or(0.0)
    }
    /// One syllable of speech at a middling pitch.
    #[func]
    fn syllable(vowel: i32, take: i32) -> Gd<AudioStreamWav> {
        wav(&sound::syllable(vowel.unsigned_abs() as usize, take as u32), false)
    }
    /// Set about half a minute of a people's music, on another thread. `collect` it
    /// under the same ticket.
    #[func]
    fn compose(ticket: GString, culture: i32, seed: i64, kind: GString) {
        let k = kind.to_string();
        begin(&ticket.to_string(), move || Work::Music(sound::tune(culture as u8, seed as u64, &k)));
    }
    /// Work that was sent away, if it is finished; otherwise nothing.
    #[func]
    fn collect(ticket: GString) -> Variant {
        match DONE.lock().remove(&ticket.to_string()) {
            None => Variant::nil(),
            Some(Work::Music(v)) => wav(&v, true).to_variant(),
            Some(Work::Noise(v, round)) => wav(&v, round).to_variant(),
            Some(Work::Server(Err(e))) => vdict! { "error" => e.as_str() }.to_variant(),
            Some(Work::Server(Ok(a))) => {
                let mut s = VarDictionary::new();
                for (k, v) in &a.sampling {
                    s.set(k.as_str(), *v);
                }
                let models: PackedStringArray = a.models.iter().map(|m| GString::from(m.as_str())).collect::<Vec<_>>().into();
                vdict! { "model" => a.model.as_str(), "models" => &models, "context" => a.context as i64, "template" => a.template.as_str(), "sampling" => &s }.to_variant()
            }
        }
    }
    /// Ask a language model's server about itself: `model models context template
    /// sampling`, or `error`.
    #[func]
    fn inspect(ticket: GString, url: GString, key: GString) {
        let (u, k) = (url.to_string(), key.to_string());
        begin(&ticket.to_string(), move || Work::Server(wire::inspect(&u, &k)));
    }
}

fn wav(v: &[i16], round: bool) -> Gd<AudioStreamWav> {
    let mut w = AudioStreamWav::new_gd();
    w.set_format(Format::FORMAT_16_BITS);
    w.set_mix_rate(sound::RATE as i32);
    w.set_data(&PackedByteArray::from(v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()));
    if round {
        w.set_loop_mode(LoopMode::FORWARD);
        w.set_loop_end(v.len() as i32);
    }
    w
}

/// The place behind the title, standing by itself with no world around it.
#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomDiorama {
    base: Base<Node3D>,
}

#[godot_api]
impl BloomDiorama {
    /// Put it up, with the middle of its floor at this node's origin.
    #[func]
    fn build(&mut self) {
        let store = scene::chapel();
        // a mild spring everywhere
        let flat = |c: Color| Image::create(2, 2, false, godot::classes::image::Format::RGBA8).and_then(|mut i| { i.fill(c); ImageTexture::create_from_image(&i) });
        let (climate, ground) = (flat(Color::from_rgba(0.5, 0.6, 0.3, 0.0)), flat(Color::from_rgba(0.0, 0.0, 0.0, 0.0)));
        let (tiles, relief) = (BloomTerrain::textures(), BloomTerrain::reliefs());
        let mats = ["solid", "cut", "blend"].map(|n| {
            let mut m = ShaderMaterial::new_gd();
            if let Some(s) = ResourceLoader::singleton().load(&format!("res://shaders/voxel_{n}.gdshader")).and_then(|r| r.try_cast::<Shader>().ok()) {
                m.set_shader(&s);
            }
            if let Some(t) = &tiles {
                m.set_shader_parameter("tiles", &t.to_variant());
            }
            if let Some(t) = &relief {
                m.set_shader_parameter("relief", &t.to_variant());
            }
            if let Some(t) = &climate {
                m.set_shader_parameter("climate", &t.to_variant());
            }
            if let Some(t) = &ground {
                m.set_shader_parameter("ground_state", &t.to_variant());
            }
            Some(m)
        });
        let mid = Vector3::new(scene::MID[0] as f32, scene::MID[1] as f32, scene::MID[2] as f32);
        for z in -1..=1 {
            for x in -1..=1 {
                let Some(n) = scene::around(&store, x, z) else { continue };
                for s in 1..=2 {
                    let Some(m) = mesh::build(&n, s) else { continue };
                    let mut am = ArrayMesh::new_gd();
                    upload(&mut am, &m.solid, &mats[0]);
                    upload(&mut am, &m.cut, &mats[1]);
                    upload(&mut am, &m.plant, &mats[1]);
                    upload(&mut am, &m.blend, &mats[2]);
                    if am.get_surface_count() == 0 {
                        continue;
                    }
                    let mut node = MeshInstance3D::new_alloc();
                    node.set_mesh(&am);
                    node.set_position(Vector3::new(x as f32 * 32.0, s as f32 * 32.0, z as f32 * 32.0) - mid);
                    self.base_mut().add_child(&node);
                }
            }
        }
    }
}

/// Things made off the main thread, waiting under their tickets.
enum Work {
    Music(Vec<i16>),
    /// and whether it goes round
    Noise(Vec<i16>, bool),
    Server(Result<wire::About, String>),
}
static DONE: Mutex<BTreeMap<String, Work>> = Mutex::new(BTreeMap::new());

fn begin(ticket: &str, f: impl FnOnce() -> Work + Send + 'static) {
    let t = ticket.to_string();
    bloom_core::crew::run("artist", move || {
        let w = f();
        DONE.lock().insert(t, w);
    });
}
