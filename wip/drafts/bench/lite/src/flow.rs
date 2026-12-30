pub type Ms = u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// frames hang from it
    Rail,
    /// it slides along under whatever lies on it
    Belt,
    /// heads ride on it, each in a cup
    Cups,
    /// one way, down
    Chute,
    /// a cage, a plate, a hoist: up and down through the floors
    Lift,
    /// baskets on a wire, very fast
    Wire,
    /// pegs on a rope: what has been washed hangs from it by the wrist
    Line,
    /// round plates in a slot along the floor: whoever stands on one goes with it
    Plate,
    /// from box to box along a wall: whoever is on it hangs at its beginning until the wall moves, and then all go on together ([`Gang`])
    Drop,
    /// what is blown through it goes twelve metres in a second
    Pipe,
}
