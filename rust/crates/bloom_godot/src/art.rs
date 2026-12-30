//! Pictures and sounds made in Rust, for scripts to use.

use crate::conv;
use crate::terrain::{upload, BloomTerrain};
use crate::world::BloomWorld;
use bloom_arms::{Class, Harm, Maker};
use bloom_core::civ::names;
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::llm::wire;
use bloom_core::rng::Rng;
use bloom_core::sound;
use bloom_core::world::mesh;
use bloom_core::world::scene;
use bloom_core::world::{emblem, glyph, plate, seals};
use godot::classes::audio_stream_wav::{Format, LoopMode};
use godot::classes::{ArrayMesh, AudioStreamWav, Image, ImageTexture, MeshInstance3D, ResourceLoader, Shader, ShaderMaterial};
use godot::prelude::*;
use parking_lot::Mutex;
use std::collections::{BTreeMap, VecDeque};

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

    /// A painted pictogram (`emblem.rs`). `tone` is for those that come in any colour.
    #[func]
    fn emblem(name: GString, size: i32, tone: Color) -> Gd<ImageTexture> {
        let n = name.to_string();
        if !emblem::known(&n) {
            godot_error!("nobody has painted {n}");
        }
        conv::texture(&emblem::paint(&n, size.clamp(8, 512), (tone.r8() as u32) << 16 | (tone.g8() as u32) << 8 | tone.b8() as u32), false)
    }

    #[func]
    fn has_emblem(name: GString) -> bool {
        emblem::known(&name.to_string())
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
    /// `sign`: is there to be room for a pictogram above its title?
    #[func]
    fn frame(w: f32, h: f32, t: f32, px: f32, sign: bool) -> VarArray {
        let [l, up, r, dn, _] = plate::FRAME;
        let snap = |v: f32| (v * px).ceil() / px;
        let (l, up, r, dn) = (snap(l + 1.0), snap(up + 1.0), snap(r + 1.0), snap(dn + 1.0));
        let mut out = VarArray::new();
        for (x, y, pw, ph) in [(0.0, 0.0, w, up), (0.0, h - dn, w, dn), (0.0, up, l, h - up - dn), (w - r, up, r, h - up - dn)] {
            let t = conv::texture(&plate::part(if sign { "signed" } else { "window" }, w, h, t, x, y, pw, ph, px), false);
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
        wav(&bytes(&sound::make(&n, take as u32)), sound::round(&n), sound::arms::rate(&n))
    }
    /// The same, made on another thread: nothing, until it is ready. (A gust of wind or a morning full of birds takes as long
    /// to make as three pictures.)
    #[func]
    fn noise(name: GString, take: i32) -> Variant {
        static ASKED: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());
        let n = name.to_string();
        let t = format!("noise {n} {take}");
        if let Some(Work::Noise(v, round)) = DONE.lock().remove(&t) {
            return wav(&bytes(&v), round, sound::arms::rate(&n)).to_variant();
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
    /// Have these made, three takes of each (one of what goes round), on a thread of their own, in this order. Nobody waits
    /// for it: ask `prepared` now and then what is ready.
    #[func]
    fn prepare(names: PackedStringArray) {
        let mut q = BENCH.lock();
        q.owed.extend(names.as_slice().iter().map(|n| n.to_string()));
        if !q.owed.is_empty() && !q.busy {
            q.busy = true;
            bloom_core::crew::run("artist", tinker);
        }
    }
    /// What has been finished since, no more than so many: `name, take, sound`, one after another.
    #[func]
    fn prepared(most: i32) -> VarArray {
        let v: Vec<Noise> = { let mut q = BENCH.lock(); let n = q.done.len().min(most.max(0) as usize); q.done.drain(..n).collect() };
        v.into_iter().flat_map(|n| [n.name.to_variant(), (n.take as i64).to_variant(), wav(&n.bytes, sound::round(&n.name), sound::arms::rate(&n.name)).to_variant()]).collect()
    }
    /// The rest is not wanted any more.
    #[func]
    fn enough() {
        BENCH.lock().owed.clear();
    }
    /// All that a fight among a people is made of, to be prepared before there is one: what is common to all of them, and
    /// what every weapon there is says when it goes off.
    #[func]
    fn commotion(culture: i32) -> PackedStringArray {
        names_of(sound::arms::common().into_iter().chain(sound::arms::reports(culture.clamp(0, 99) as u8)))
    }
    /// How a weapon is heard: when it goes off, `near far on pitch most` (`sound::arms::Report`; not for whatever is only held in
    /// the hand); otherwise `size blow rest held` (`sound::arms::Habit`); and `kit`, the names of all it is going to need.
    #[func]
    fn report(class: i32, maker: i32, how: i32, hushed: bool) -> VarDictionary {
        let (Some(c), Some(m), Some(h)) = (Class::ALL.get(class as usize), Maker::ALL.get(maker as usize), Harm::ALL.get(how as usize)) else { return VarDictionary::new() };
        let q = sound::arms::habit(*c, *m);
        let mut d = vdict! { "kit" => &names_of(sound::arms::kit(*c, *m, *h, hushed)), "size" => q.size, "blow" => q.blow, "rest" => q.rest, "held" => q.held };
        if let Some(r) = sound::arms::report(*c, *m, *h, hushed) {
            d.extend_dictionary(&vdict! { "near" => r.near.as_str(), "far" => r.far.as_str(), "on" => r.on, "pitch" => r.pitch, "most" => r.most as i64 }, true);
        }
        d
    }
    /// What a block is to whoever hears something strike it: `flesh wood stone metal glass water soil leaves plaster cloth`.
    #[func]
    fn stuff(block: i32) -> GString {
        sound::arms::stuff(block.max(0) as u16).into()
    }
    /// One syllable of speech at a middling pitch.
    #[func]
    fn syllable(vowel: i32, take: i32) -> Gd<AudioStreamWav> {
        wav(&bytes(&sound::syllable(vowel.unsigned_abs() as usize, take as u32)), false, sound::RATE)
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
            Some(Work::Music(v)) => wav(&bytes(&v), true, sound::RATE).to_variant(),
            Some(Work::Noise(v, round)) => wav(&bytes(&v), round, sound::RATE).to_variant(),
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

fn names_of(v: impl IntoIterator<Item = String>) -> PackedStringArray {
    v.into_iter().map(|n| GString::from(&n)).collect::<Vec<_>>().into()
}
fn bytes(v: &[i16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
/// So many values, for a player; `round`: it begins again at its end.
pub(crate) fn wave(v: &[i16], round: bool, rate: f32) -> Gd<AudioStreamWav> {
    wav(&bytes(v), round, rate)
}
fn wav(v: &[u8], round: bool, rate: f32) -> Gd<AudioStreamWav> {
    let mut w = AudioStreamWav::new_gd();
    w.set_format(Format::FORMAT_16_BITS);
    w.set_mix_rate(rate as i32);
    if round {
        // (The engine reads one value more than there is before it goes back to the beginning: 4.8, `_mix_internal`. Where a sound ends with a page of memory, and nothing comes after that, the game
        // ends there. So what goes round has its beginning laid behind its end, and goes back before that)
        let mut long = v.to_vec();
        long.extend_from_slice(&v[..v.len().min(32)]);
        w.set_data(&PackedByteArray::from(long.as_slice()));
        w.set_loop_mode(LoopMode::FORWARD);
        w.set_loop_end(v.len() as i32 / 2);
    } else {
        w.set_data(&PackedByteArray::from(v));
    }
    w
}

/// Noises that are made before anybody needs them: what is still owed, and what is done and has not been fetched.
struct Noise {
    name: String,
    take: u32,
    bytes: Vec<u8>,
}
struct Bench {
    owed: VecDeque<String>,
    done: VecDeque<Noise>,
    busy: bool,
}
static BENCH: Mutex<Bench> = Mutex::new(Bench { owed: VecDeque::new(), done: VecDeque::new(), busy: false });

/// One after another until nothing is owed. There is never more than one at it.
fn tinker() {
    loop {
        let name = {
            let mut q = BENCH.lock();
            let Some(n) = q.owed.pop_front() else {
                q.busy = false;
                return;
            };
            n
        };
        // (what goes round is always the same, and begins somewhere else every time)
        for take in 0..if sound::round(&name) { 1 } else { 3 } {
            let bytes = bytes(&sound::make(&name, take));
            BENCH.lock().done.push_back(Noise { name: name.clone(), take, bytes });
        }
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Somebody's throat, for whoever has to give it a voice when it hurts: how `high` they speak, whether they are `grown`,
    /// whether they are `awake` enough to cry out, and whether this was the `last` of them. Empty if the world is busy: ask again a
    /// moment later.
    #[func]
    fn throat(&self, id: i64) -> VarDictionary {
        let Some(mut st) = self.sim.as_ref().and_then(|s| s.stage.try_lock()) else { return VarDictionary::new() };
        if id < 1 || id as usize >= st.soc.people.len() {
            // (an animal, or a machine: they have their own ways)
            return vdict! { "high" => 1.0f32, "grown" => false, "awake" => false, "last" => false };
        }
        let high = crate::play::voice_of(&mut st, id as Id);
        let (p, clock) = (st.soc.p(id as Id), &st.soc.clock);
        // (whoever was put together has a box in there, and not a throat: which of them, by `droid::Class`)
        let iron = p.droid.as_ref().map_or(-1, |d| d.class() as i64);
        vdict! { "high" => high, "grown" => p.adult(clock), "awake" => p.alive() && p.body.conscious(), "last" => p.died.is_some_and(|t| clock.t - t < 1.0), "iron" => iron }
    }
    /// Whoever is alight, and whoever has something on them that goes on eating: who, where, and how badly the one and the other.
    /// Null if the world is busy: then it is as it was.
    #[func]
    fn smouldering(&self) -> Variant {
        let Some(st) = self.sim.as_ref().and_then(|s| s.stage.try_lock()) else { return Variant::nil() };
        let v: VarArray = st.live.iter().flatten().map(|a| (a.id, a.pos)).chain([(PLAYER, st.you.pos)]).filter_map(|(id, pos)| {
            let b = &st.soc.p(id).body;
            (b.alight.max(b.acid) > 0.12).then(|| varray![id as i64, conv::v3(pos) + Vector3::new(0.0, 1.1, 0.0), b.alight, b.acid].to_variant())
        }).collect();
        v.to_variant()
    }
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
        let tiles = BloomTerrain::textures();
        let mats = ["solid", "cut", "blend"].map(|n| {
            let mut m = ShaderMaterial::new_gd();
            if let Some(s) = ResourceLoader::singleton().load(&format!("res://shaders/voxel_{n}.gdshader")).and_then(|r| r.try_cast::<Shader>().ok()) {
                m.set_shader(&s);
            }
            if let Some(t) = &tiles {
                m.set_shader_parameter("tiles", &t.to_variant());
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
                    upload(&mut am, &m.small, &mats[1]);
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
