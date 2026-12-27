//! What kinds of weapon there are, and what each is good for before anybody has made one.

use serde::{Deserialize, Serialize};

/// What a blow is made of. It decides the wound, the mark it leaves, and what the body does about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Harm {
    /// a fist, a fall, a stone
    Blunt,
    Edge,
    Point,
    /// current
    Shock,
    /// a bullet of the ordinary sort
    Gun,
    /// arrows and bolts
    Bow,
    /// a bullet meant for something larger
    Heavy,
    /// a handful of pellets
    Shot,
    /// a board, a stick, a pipe: broad, hard and personal
    Club,
    /// something with the weight to break bones: sledges, maces
    Crush,
    Whip,
    Fire,
    Cold,
    /// what goes on eating
    Acid,
    /// a ball of something hotter than fire
    Plasma,
    /// light, or as good as
    Beam,
    /// felt in the teeth
    Sonic,
    /// a shove from nowhere
    Force,
    /// a dart, a sting
    Toxin,
    /// all at once and everywhere
    Blast,
}
impl Harm {
    pub const ALL: [Harm; 20] = [
        Harm::Blunt, Harm::Edge, Harm::Point, Harm::Shock, Harm::Gun, Harm::Bow, Harm::Heavy, Harm::Shot, Harm::Club, Harm::Crush, Harm::Whip, Harm::Fire, Harm::Cold, Harm::Acid, Harm::Plasma,
        Harm::Beam, Harm::Sonic, Harm::Force, Harm::Toxin, Harm::Blast,
    ];
    /// As one would say what somebody was hurt with.
    pub fn name(self) -> &'static str {
        ["blow", "blade", "point", "current", "bullet", "arrow", "heavy bullet", "shot", "club", "crushing blow", "lash", "fire", "cold", "acid", "plasma", "beam", "sound", "force", "venom", "blast"][self as usize]
    }
    /// Does it leave blood?
    pub fn bleeds(self) -> bool {
        matches!(self, Harm::Edge | Harm::Point | Harm::Gun | Harm::Bow | Harm::Heavy | Harm::Shot | Harm::Whip | Harm::Blast | Harm::Crush)
    }
    /// Lead, or something like it, that goes in.
    pub fn lead(self) -> bool {
        matches!(self, Harm::Gun | Harm::Heavy | Harm::Shot)
    }
}

/// What has to happen for it to go off, and to be loaded again. It belongs to the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// a slide that throws itself back at every shot; a magazine in the grip
    Slide,
    /// a cylinder that swings out to the side
    Wheel,
    /// barrel and cylinder tip forward together
    TopBreak,
    /// gas or recoil does the work; a magazine underneath
    Auto,
    /// the bolt flies back and forth in the open
    Open,
    /// turned up, drawn back, pushed home, by hand
    Bolt,
    /// a fore-end that goes back and forth; shells one at a time
    Pump,
    /// a loop under the hand, thrown down and up
    Lever,
    /// the barrels drop, and there are the ends of the shells
    Break,
    /// powder, wad, ball, ramrod: once
    Muzzle,
    /// a bundle of barrels turned by something
    Spin,
    /// a cell pulled out and another pushed in
    Cell,
    /// jars screwed out and in, one by one
    Jars,
    /// charged by turning a handle
    Crank,
    /// a tank of something, and a tap
    Tank,
    /// drawn and let go
    Draw,
    /// drawn with foot and both hands, and kept
    Windlass,
    /// swung, thrust, laid about one with
    Hand,
}

/// How it is held when it is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hold {
    /// one hand, or that hand in the other
    Pistol,
    /// against the shoulder, eye along the top
    Shoulder,
    /// at the hip, both hands, because of the weight
    Hip,
    Bow,
    /// one fist
    Fist,
    /// both fists, one above the other
    Both,
    /// a long shaft: hands apart
    Pole,
    /// one fist, and room to swing
    Lash,
}

/// How long ago, or how far off, somebody must come from to find it obvious.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Era {
    /// anybody can see what to do with it
    Plain,
    /// flint, powder and string
    Old,
    /// cartridges
    Common,
    /// catches, selectors, cells
    Modern,
    /// coils and charge
    Coil,
    /// not made by people, but for hands
    Husk,
    /// not made for hands at all
    Star,
}

/// The numbers of a weapon, before and after its parts have had their say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Base {
    pub harm: Harm,
    pub damage: f32,
    pub pellets: u8,
    /// seconds between one and the next
    pub pace: f32,
    /// how many before it is empty
    pub load: u8,
    /// degrees
    pub spread: f32,
    /// metres
    pub reach: f32,
    /// how hard it comes back, 0 .. 1
    pub kick: f32,
    /// seconds
    pub reload: f32,
    /// kilogrammes
    pub weight: f32,
    /// metres at which it is heard
    pub noise: f32,
    /// metres a second; 0 is there at once
    pub speed: f32,
    pub value: f32,
}

macro_rules! classes {
    ($($(#[$doc:meta])* $id:ident $name:literal $plural:literal $hold:ident $action:ident $era:ident $harm:ident [$dmg:literal x $pel:literal, pace $pace:literal, load $load:literal, spread $spr:literal, reach $reach:literal, kick $kick:literal, reload $rel:literal, kg $kg:literal, noise $noise:literal, speed $speed:literal, value $val:literal];)*) => {
        /// The kinds of weapon. (Saved by name.)
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Class { $($(#[$doc])* $id),* }
        impl Class {
            pub const ALL: &'static [Class] = &[$(Class::$id),*];
            pub fn name(self) -> &'static str { match self { $(Class::$id => $name),* } }
            pub fn plural(self) -> &'static str { match self { $(Class::$id => $plural),* } }
            pub const fn hold(self) -> Hold { match self { $(Class::$id => Hold::$hold),* } }
            /// how most of them work
            pub const fn action(self) -> Action { match self { $(Class::$id => Action::$action),* } }
            pub const fn era(self) -> Era { match self { $(Class::$id => Era::$era),* } }
            pub const fn base(self) -> Base {
                match self { $(Class::$id => Base { harm: Harm::$harm, damage: $dmg, pellets: $pel, pace: $pace, load: $load, spread: $spr, reach: $reach, kick: $kick, reload: $rel, weight: $kg, noise: $noise, speed: $speed, value: $val }),* }
            }
        }
    };
}

classes! {
    // ---- for one hand
    Pistol "pistol" "pistols" Pistol Slide Common Gun [30.0 x 1, pace 0.24, load 9, spread 1.4, reach 60.0, kick 0.30, reload 1.6, kg 0.9, noise 60.0, speed 0.0, value 90.0];
    Revolver "revolver" "revolvers" Pistol Wheel Common Heavy [44.0 x 1, pace 0.44, load 6, spread 1.1, reach 60.0, kick 0.48, reload 2.6, kg 1.1, noise 68.0, speed 0.0, value 85.0];
    /// too small for a rifle and too quick for a pistol
    Smg "submachine gun" "submachine guns" Shoulder Open Modern Gun [17.0 x 1, pace 0.085, load 28, spread 2.4, reach 55.0, kick 0.20, reload 1.9, kg 2.6, noise 66.0, speed 0.0, value 210.0];
    // ---- for the shoulder
    Carbine "carbine" "carbines" Shoulder Auto Modern Gun [26.0 x 1, pace 0.11, load 30, spread 1.3, reach 110.0, kick 0.28, reload 2.0, kg 3.2, noise 80.0, speed 0.0, value 260.0];
    Rifle "rifle" "rifles" Shoulder Bolt Common Heavy [62.0 x 1, pace 1.05, load 5, spread 0.25, reach 160.0, kick 0.60, reload 2.8, kg 3.6, noise 90.0, speed 0.0, value 160.0];
    Long "long rifle" "long rifles" Shoulder Bolt Modern Heavy [94.0 x 1, pace 1.45, load 4, spread 0.08, reach 260.0, kick 0.80, reload 2.8, kg 5.2, noise 105.0, speed 0.0, value 380.0];
    Shotgun "shotgun" "shotguns" Shoulder Pump Common Shot [13.0 x 8, pace 0.95, load 6, spread 3.6, reach 34.0, kick 0.72, reload 3.0, kg 3.4, noise 85.0, speed 0.0, value 140.0];
    Scatter "blunderbuss" "blunderbusses" Shoulder Muzzle Old Shot [11.0 x 14, pace 1.10, load 1, spread 6.5, reach 20.0, kick 0.90, reload 4.6, kg 3.9, noise 90.0, speed 0.0, value 70.0];
    /// a bundle of barrels, and the arms to carry it
    Rotary "rotary gun" "rotary guns" Hip Spin Modern Gun [19.0 x 1, pace 0.055, load 160, spread 3.4, reach 80.0, kick 0.34, reload 4.2, kg 11.0, noise 95.0, speed 0.0, value 620.0];
    /// it lobs things that go off
    Thumper "thumper" "thumpers" Shoulder Break Modern Blast [80.0 x 1, pace 1.30, load 2, spread 1.8, reach 70.0, kick 0.70, reload 2.6, kg 4.2, noise 80.0, speed 26.0, value 420.0];
    // ---- what does not use lead
    Ray "ray pistol" "ray pistols" Pistol Cell Star Plasma [34.0 x 1, pace 0.30, load 16, spread 0.7, reach 55.0, kick 0.12, reload 1.8, kg 0.8, noise 24.0, speed 52.0, value 520.0];
    Rail "rail gun" "rail guns" Shoulder Jars Star Heavy [120.0 x 1, pace 1.70, load 3, spread 0.05, reach 300.0, kick 0.66, reload 3.6, kg 5.4, noise 70.0, speed 0.0, value 980.0];
    Arc "arc thrower" "arc throwers" Shoulder Cell Coil Shock [9.0 x 1, pace 0.14, load 50, spread 1.0, reach 11.0, kick 0.05, reload 2.2, kg 4.0, noise 26.0, speed 0.0, value 460.0];
    Flamer "flame thrower" "flame throwers" Hip Tank Modern Fire [5.0 x 1, pace 0.08, load 120, spread 5.0, reach 9.0, kick 0.05, reload 3.4, kg 8.0, noise 22.0, speed 15.0, value 360.0];
    /// a box with a grille on the front, and things standing in front of it had better not
    Emitter "emitter" "emitters" Hip Cell Husk Beam [7.0 x 1, pace 0.10, load 80, spread 1.6, reach 22.0, kick 0.08, reload 2.8, kg 9.0, noise 20.0, speed 0.0, value 700.0];
    // ---- string
    Bow "bow" "bows" Bow Draw Old Bow [44.0 x 1, pace 1.30, load 1, spread 1.6, reach 46.0, kick 0.05, reload 1.0, kg 0.9, noise 3.0, speed 46.0, value 18.0];
    Crossbow "crossbow" "crossbows" Shoulder Windlass Old Bow [60.0 x 1, pace 1.00, load 1, spread 0.8, reach 60.0, kick 0.18, reload 2.6, kg 2.8, noise 4.0, speed 62.0, value 45.0];
    // ---- for close by
    Knife "knife" "knives" Fist Hand Plain Edge [22.0 x 1, pace 0.45, load 0, spread 0.0, reach 1.5, kick 0.0, reload 0.0, kg 0.3, noise 6.0, speed 0.0, value 6.0];
    Cleaver "cleaver" "cleavers" Fist Hand Plain Edge [28.0 x 1, pace 0.65, load 0, spread 0.0, reach 1.5, kick 0.0, reload 0.0, kg 0.7, noise 6.0, speed 0.0, value 9.0];
    Scalpel "scalpel" "scalpels" Fist Hand Plain Edge [14.0 x 1, pace 0.32, load 0, spread 0.0, reach 1.3, kick 0.0, reload 0.0, kg 0.05, noise 6.0, speed 0.0, value 8.0];
    Sword "sword" "swords" Fist Hand Plain Edge [38.0 x 1, pace 0.70, load 0, spread 0.0, reach 2.1, kick 0.0, reload 0.0, kg 1.4, noise 6.0, speed 0.0, value 40.0];
    Curved "curved sword" "curved swords" Both Hand Plain Edge [42.0 x 1, pace 0.62, load 0, spread 0.0, reach 2.2, kick 0.0, reload 0.0, kg 1.3, noise 6.0, speed 0.0, value 70.0];
    Great "greatsword" "greatswords" Both Hand Plain Edge [58.0 x 1, pace 1.10, load 0, spread 0.0, reach 2.6, kick 0.0, reload 0.0, kg 3.4, noise 6.0, speed 0.0, value 90.0];
    Hatchet "hatchet" "hatchets" Fist Hand Plain Edge [33.0 x 1, pace 0.72, load 0, spread 0.0, reach 1.7, kick 0.0, reload 0.0, kg 1.0, noise 6.0, speed 0.0, value 12.0];
    Mace "mace" "maces" Fist Hand Plain Crush [44.0 x 1, pace 0.90, load 0, spread 0.0, reach 1.9, kick 0.0, reload 0.0, kg 2.4, noise 6.0, speed 0.0, value 30.0];
    Cudgel "cudgel" "cudgels" Fist Hand Plain Club [22.0 x 1, pace 0.75, load 0, spread 0.0, reach 1.8, kick 0.0, reload 0.0, kg 1.4, noise 6.0, speed 0.0, value 2.0];
    /// whatever was lying about, and perhaps a nail in it
    Board "board" "boards" Both Hand Plain Club [26.0 x 1, pace 0.95, load 0, spread 0.0, reach 2.0, kick 0.0, reload 0.0, kg 2.0, noise 7.0, speed 0.0, value 1.0];
    Sledge "sledgehammer" "sledgehammers" Both Hand Plain Crush [66.0 x 1, pace 1.40, load 0, spread 0.0, reach 2.3, kick 0.0, reload 0.0, kg 5.5, noise 8.0, speed 0.0, value 24.0];
    Spear "spear" "spears" Pole Hand Plain Point [34.0 x 1, pace 0.85, load 0, spread 0.0, reach 3.0, kick 0.0, reload 0.0, kg 1.8, noise 6.0, speed 0.0, value 16.0];
    /// a blade on a pole, for hedges and otherwise
    Bill "billhook" "billhooks" Pole Hand Plain Edge [44.0 x 1, pace 1.10, load 0, spread 0.0, reach 2.8, kick 0.0, reload 0.0, kg 2.4, noise 6.0, speed 0.0, value 14.0];
    Whip "whip" "whips" Lash Hand Plain Whip [16.0 x 1, pace 0.95, load 0, spread 0.0, reach 3.8, kick 0.0, reload 0.0, kg 0.9, noise 18.0, speed 0.0, value 14.0];
    // ---- current in the hand
    Baton "shock baton" "shock batons" Fist Hand Modern Shock [9.0 x 1, pace 0.60, load 20, spread 0.0, reach 1.9, kick 0.0, reload 1.5, kg 0.7, noise 5.0, speed 0.0, value 65.0];
    Prod "herding prod" "herding prods" Pole Hand Husk Shock [16.0 x 1, pace 0.80, load 30, spread 0.0, reach 2.6, kick 0.0, reload 1.7, kg 1.4, noise 5.0, speed 0.0, value 90.0];
    /// for cattle, on paper
    Stick "shock stick" "shock sticks" Pole Hand Modern Shock [13.0 x 1, pace 0.70, load 60, spread 0.0, reach 2.4, kick 0.0, reload 1.6, kg 1.6, noise 6.0, speed 0.0, value 48.0];
}

impl Class {
    /// Does it do its work from afar?
    pub const fn flies(self) -> bool {
        !matches!(self.action(), Action::Hand)
    }
    pub const fn two(self) -> bool {
        !matches!(self.hold(), Hold::Pistol | Hold::Fist | Hold::Lash)
    }
    /// Does it go out with whoever carries it without anybody thinking twice?
    pub fn is_tool(self) -> bool {
        matches!(self, Class::Knife | Class::Cleaver | Class::Scalpel | Class::Hatchet | Class::Cudgel | Class::Board | Class::Sledge | Class::Bill)
    }
}
