use std::fmt;
use super::attack_list::*;
use crate::data::Faction;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValueType {
    Flat(i32),
    Percent(f64)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponType {
    // Melee
    Sword,
    Dagger,
    Axe,
    Spear,
    Halberd,
    Greatsword,
    Scythe,
    // Blunt
    Mace,
    Hammer,
    Quarterstaff,
    Club,
    // Launcher
    Bow,
    Crossbow,
    Cannon,
    Gun,
    // Magic
    FireStaff,
    IceStaff,
    WaterStaff,
    EarthStaff,
    LifeStaff,
    PlantStaff,
    WeaponTypeCount,
    // Body
    Glove,
    Grapple,
    Leg,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attack {
    pub name: &'static str,
    pub cost: ValueType,
    pub damage: ValueType,
    pub miss_chance: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Weapon {
    pub faction: Faction,
    pub name: &'static str,
    pub weapon_type: WeaponType,
    pub damage: i32,
    pub speed: i32,
}

impl WeaponType {
    pub const fn attacks(&self) -> &'static [Attack] {
        match self {
            // Sharp
            Self::Sword => SWORD_ATTACKS,
            Self::Dagger => DAGGER_ATTACKS,
            Self::Axe => AXE_ATTACKS,
            Self::Spear => SPEAR_ATTACKS,
            Self::Halberd => HALBERD_ATTACKS,
            Self::Greatsword => GREATSWORD_ATTACKS,
            Self::Scythe => SCYTHE_ATTACKS,

            // Blunt
            Self::Mace => MACE_ATTACKS,
            Self::Hammer => HAMMER_ATTACKS,
            Self::Quarterstaff => QUARTERSTAFF_ATTACKS,
            Self::Club => CLUB_ATTACKS,

            // Launchers
            Self::Bow => BOW_ATTACKS,
            Self::Crossbow => CROSSBOW_ATTACKS,
            Self::Cannon => CANNON_ATTACKS,
            Self::Gun => GUN_ATTACKS,

            // Magic
            Self::FireStaff => FIRE_STAFF_ATTACKS,
            Self::IceStaff => ICE_STAFF_ATTACKS,
            Self::WaterStaff => WATER_STAFF_ATTACKS,
            Self::EarthStaff => EARTH_STAFF_ATTACKS,
            Self::LifeStaff => LIFE_STAFF_ATTACKS,
            Self::PlantStaff => PLANT_STAFF_ATTACKS,

            // Body
            Self::Glove => GLOVE_ATTACKS,
            Self::Leg => LEG_ATTACKS,
            Self::Grapple => GRAPPLE_ATTACKS,
            _ => GLOVE_ATTACKS, // TODO: fix this bs. i just did this to silence an error.1
        }
    }
}

impl Weapon {
    pub const fn new(
        name: &'static str,
        faction: Faction,
        weapon_type: WeaponType,
        damage: i32,
        speed: i32,
    ) -> Self {
        Self { name, faction, weapon_type, damage, speed }
    }

    pub const fn attacks(&self) -> &'static [Attack] {
        self.weapon_type.attacks()
    }
}

impl fmt::Display for Weapon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}
