//! What a nest makes of people, and with what. Both are only names here: where each of them stands is in the plan of the house (`bloom_core::civ::own::nest`), what goes on in it in `bloom_core::life::nest`, what
//! somebody goes through in a machine from one moment to the next in `score.rs`, and how it all looks in the files beside this one.

/// What a nest makes of people, and what for. (Saved by its name.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Form {
    /// in a cage in the yard, not looked at yet
    Caged,
    /// lying down behind a pane, one over another and one beside another, until somebody has thought of something
    Celled,
    /// folded into a block with one warm side: the walls of the stoke
    Cubed,
    /// closed up into a ball: what turns in this house turns on them; and they play with them
    Balled,
    /// let into a door, that knows everybody it lets through
    Leaved,
    /// set into a pillar: feels every step on the floor
    Posted,
    /// hung up under a glass with a light over their head, and looks down
    Lamped,
    /// one of the fourteen in the choir, that count together
    Voiced,
    /// something is drawn off them that sets into stones
    Tapped,
    /// breathes for a bellows
    Reeded,
    /// winds cord for the looms
    Spun,
    /// under a helmet, on their own feet, and not where they want to go
    Helmed,
    /// there is one, and the whole of the nest goes by it
    Hearted,
    /// on a stand, to be looked at
    Shown,
    /// in a vessel, being put right
    Jarred,
}
impl Form {
    pub const ALL: [Form; 15] = [Form::Caged, Form::Celled, Form::Cubed, Form::Balled, Form::Leaved, Form::Posted, Form::Lamped, Form::Voiced, Form::Tapped, Form::Reeded, Form::Spun, Form::Helmed, Form::Hearted, Form::Shown, Form::Jarred];
    pub fn name(self) -> &'static str {
        match self {
            Form::Caged => "caged", Form::Celled => "celled", Form::Cubed => "cubed", Form::Balled => "balled", Form::Leaved => "leaved", Form::Posted => "posted", Form::Lamped => "lamped", Form::Voiced => "voiced", Form::Tapped => "tapped", Form::Reeded => "reeded",
            Form::Spun => "spun", Form::Helmed => "helmed", Form::Hearted => "hearted", Form::Shown => "shown", Form::Jarred => "jarred",
        }
    }
}

/// A machine that does something to somebody. (Saved by its name.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Works { /** weighs them, and reads their line */ Count, /** takes from them what they have with them */ Table, Comb, Square, Turn, Roll, Set, Glass, Crown, Tap, Fit, Thread, Helm, Vat, /** all of it backwards */ Undo, /** puts them on the rail */ Hang, /** and takes them off it, for whatever is not on its way */ Let }
impl Works {
    pub const ALL: [Works; 17] = [Works::Count, Works::Table, Works::Comb, Works::Square, Works::Turn, Works::Roll, Works::Set, Works::Glass, Works::Crown, Works::Tap, Works::Fit, Works::Thread, Works::Helm, Works::Vat, Works::Undo, Works::Hang, Works::Let];
    pub fn name(self) -> &'static str {
        match self {
            Works::Count => "count", Works::Table => "table", Works::Comb => "comb", Works::Square => "square", Works::Turn => "turn", Works::Roll => "roll", Works::Set => "set", Works::Glass => "glass", Works::Crown => "crown", Works::Tap => "tap", Works::Fit => "fit",
            Works::Thread => "thread", Works::Helm => "helm", Works::Vat => "vat", Works::Undo => "undo", Works::Hang => "hang", Works::Let => "let",
        }
    }
    /// What comes out of it.
    pub fn makes(self) -> Option<Form> {
        Some(match self {
            Works::Comb => Form::Celled, Works::Square => Form::Cubed, Works::Turn => Form::Balled, Works::Roll => Form::Leaved, Works::Set => Form::Posted, Works::Glass => Form::Lamped, Works::Crown => Form::Voiced, Works::Tap => Form::Tapped, Works::Fit => Form::Reeded,
            Works::Thread => Form::Spun, Works::Helm => Form::Helmed, Works::Vat => Form::Jarred, Works::Count | Works::Table | Works::Undo | Works::Hang | Works::Let => return None,
        })
    }
    /// And which of them makes that. Nothing has to be made of whoever is only put somewhere.
    pub fn of(f: Form) -> Option<Works> {
        Works::ALL.into_iter().find(|w| w.makes() == Some(f))
    }
}
