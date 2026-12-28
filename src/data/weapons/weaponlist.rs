use crate::data::Faction;
use super::Weapon::{Weapon, WeaponType};

pub const WEAPONS: &[Weapon] = &[
    // Swords
    Weapon::new("Light Sword", Faction::Neutral, WeaponType::Sword, 2, 4),
    Weapon::new("Iron Sword", Faction::Neutral, WeaponType::Sword, 3, 3),
    Weapon::new("Heavy Sword", Faction::Neutral, WeaponType::Sword, 5, 0),

    // Daggers
    Weapon::new("Light Dagger", Faction::Neutral, WeaponType::Dagger, 3, 3),
    Weapon::new("Iron Dagger", Faction::Neutral, WeaponType::Dagger, 4, 2),
    Weapon::new("Heavy Dagger", Faction::Neutral, WeaponType::Dagger, 5, 1),

    // Axes
    Weapon::new("Light Axe", Faction::Neutral, WeaponType::Axe, 1, 3),
    Weapon::new("Iron Axe", Faction::Neutral, WeaponType::Axe, 3, 2),
    Weapon::new("Waraxe", Faction::Neutral, WeaponType::Axe, 7, -3),

    // Spears
    Weapon::new("Feathered Spear", Faction::Neutral, WeaponType::Spear, 2, 4),
    Weapon::new("Solid Spear", Faction::Neutral, WeaponType::Spear, 3, 3),
    Weapon::new("Tower Spear", Faction::Neutral, WeaponType::Spear, 5, -1),

    // Halberds
    Weapon::new("Swift Halberd", Faction::Neutral, WeaponType::Halberd, 3, 2),
    Weapon::new("Battle Halberd", Faction::Neutral, WeaponType::Halberd, 6, -2),

    // Greatswords
    Weapon::new("Light Greatsword", Faction::Neutral, WeaponType::Greatsword, 5, 0),
    Weapon::new("Bastard Sword", Faction::Neutral, WeaponType::Greatsword, 8, -3),
    Weapon::new("Claymore", Faction::Neutral, WeaponType::Greatsword, 10, -5),

    // Scythes
    Weapon::new("Reaping Scythe", Faction::Neutral, WeaponType::Scythe, 6, -1),
    Weapon::new("War Scythe", Faction::Neutral, WeaponType::Scythe, 8, -3),

    // Maces
    Weapon::new("Iron Mace", Faction::Neutral, WeaponType::Mace, 5, -1),
    Weapon::new("Heavy Mace", Faction::Neutral, WeaponType::Mace, 8, -3),

    // Hammers
    Weapon::new("Studded Hammer", Faction::Neutral, WeaponType::Hammer, 7, -2),
    Weapon::new("Warhammer", Faction::Neutral, WeaponType::Hammer, 10, -5),

    // Quarterstaves
    Weapon::new("Basic Staff", Faction::Neutral, WeaponType::Quarterstaff, 1, 2),
    Weapon::new("Iron-Tipped Staff", Faction::Neutral, WeaponType::Quarterstaff, 3, 1),

    // Clubs
    Weapon::new("Crude Club", Faction::Neutral, WeaponType::Club, 3, 1),
    Weapon::new("Weighted Club", Faction::Neutral, WeaponType::Club, 4, 0),

    // Bows
    Weapon::new("Wooden Bow", Faction::Neutral, WeaponType::Bow, 1, 2),
    Weapon::new("Precision Bow", Faction::Neutral, WeaponType::Bow, 5, -2),
    Weapon::new("Power Bow", Faction::Neutral, WeaponType::Bow, 3, 1),

    // Crossbows
    Weapon::new("Hand Crossbow", Faction::Neutral, WeaponType::Crossbow, 2, 3),
    Weapon::new("Heavy Crossbow", Faction::Neutral, WeaponType::Crossbow, 6, -3),

    // Cannons
    Weapon::new("Blunderbuss", Faction::Neutral, WeaponType::Cannon, 5, -3),
    Weapon::new("Hand Cannon", Faction::Neutral, WeaponType::Cannon, 12, -6),

    // Guns
    Weapon::new("Pistol", Faction::Neutral, WeaponType::Gun, 3, 2),
    Weapon::new("Rifle", Faction::Neutral, WeaponType::Gun, 7, -2),

    // Magic staffs
    Weapon::new("Fire Staff", Faction::Neutral, WeaponType::FireStaff, 3, 1),
    Weapon::new("Ice Staff", Faction::Neutral, WeaponType::IceStaff, 3, 1),
    Weapon::new("Water Staff", Faction::Neutral, WeaponType::WaterStaff, 3, 1),
    Weapon::new("Earth Staff", Faction::Neutral, WeaponType::EarthStaff, 3, 1),
    Weapon::new("Life Staff", Faction::Neutral, WeaponType::LifeStaff, 3, 1),
    Weapon::new("Plant Staff", Faction::Neutral, WeaponType::PlantStaff, 3, 1),

    // Body Weapons
    /// These are invisible weapons, so they hold no stats and will automatically be
    /// equipped to the relevant class.
    Weapon::new("Glove", Faction::Neutral, WeaponType::Glove, 0, 0),
    Weapon::new("Leg", Faction::Neutral, WeaponType::Leg, 0, 0), 
    Weapon::new("Grapple", Faction::Neutral, WeaponType::Grapple, 0, 0),
];
