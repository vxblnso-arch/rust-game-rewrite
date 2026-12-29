use super::Race::{Race};

pub const RACES: &[Race] = &[
    Race::new("Human", Faction::Neutral, 5, 2, 2),
    Race::new("Elf", Faction::Neutral, 0, 5, 3),
    Race::new("Dwarf", Faction::Neutral, 20, -3, 0),
    Race::new("Angel", Faction::Holy, 15, 0, 2),
    Race::new("Demon", Faction::Dark, -5, 3, 5),
    Race::new("Giant", Faction::Neutral, 30, -6, 4),
    Race::new("Dragonkin", Faction::Dark, 10, -1, 3),
    Race::new("Beastman", Faction::Holy, 5, 1, 4),
];
