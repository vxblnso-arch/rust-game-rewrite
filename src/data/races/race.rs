use crate::data::Faction;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Race {
    name: &'static str,
    faction: Faction,
    health: i32,
    speed: i32,
    attack: i32,
}

impl Race {
    const fn new(
        name: &'static str,
        faction: Faction,
        health: i32,
        speed: i32,
        attack: i32
    ) -> Self { Self {name, faction, health, speed, attack } }
}


/// Passives and other more detailed bonuses
/// are not implemented yet.

use crate::data::Faction;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Race {
    pub name: &'static str,
    pub faction: Faction,
    pub health: i32,
    pub speed: i32,
    pub attack: i32,
}

impl Race {
    const fn new(
        name: &'static str,
        faction: Faction,
        health: i32,
        speed: i32,
        attack: i32
    ) -> Self { Self {name, faction, health, speed, attack}
    }
}
