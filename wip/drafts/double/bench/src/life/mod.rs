pub mod person {
 use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    None, Child, Smith, Baker, Cook, Butcher, Keeper, Barkeep, Barista, Weaver, Tailor, Tanner, Potter, Carpenter, Miller, Brewer, Dairy, Chandler, Glazier, Printer, Jeweller,
    Barber, Apothecary, Medic, Nurse, Scientist, Teacher, Scholar, Librarian, Scribe, Clerk, Banker, Mayor, Ruler, Guard, Captain, Soldier, Judge, Priest, Monk, Minstrel, Actor,
    Dancer, Waiter, Porter, Servant, Farmer, Herder, Beekeeper, Gardener, Miner, Mason, Woodcutter, Fisher, Sailor, Shipwright, Labourer, Engineer, Mechanic, Courier, Trader, Hunter,
    Explorer, Builder, Caretaker, Gravedigger, Painter, Gladiator, Trainer, Dealer, Reporter, Firefighter, Wanderer, Raider, Beggar, Stock,
}
}
pub mod med {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part { Head, EyeR, EyeL, Neck, Chest, Belly, Hips, UpArmR, ForeArmR, HandR, UpArmL, ForeArmL, HandL, ThighR, ShinR, FootR, ThighL, ShinL, FootL }
impl Part { pub fn region(self) -> usize { match self { Part::Head | Part::EyeR | Part::EyeL | Part::Neck => 0, Part::Chest | Part::Belly | Part::Hips => 1, Part::UpArmL | Part::ForeArmL | Part::HandL => 2, Part::UpArmR | Part::ForeArmR | Part::HandR => 3, Part::ThighL | Part::ShinL | Part::FootL => 4, _ => 5 } } }
}
