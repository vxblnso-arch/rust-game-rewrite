use super::{Attack, ValueType as Value};

pub const SWORD_ATTACKS: &[Attack] = &[
    Attack {
        name: "Slash",
        cost: Value::Flat(7),
        damage: Value::Percent(1.0), 
        miss_chance: 0,
    },
    Attack {
        name: "Stab",
        cost: Value::Flat(10),
        damage: Value::Percent(1.2),
        miss_chance: 20,
    },
];

pub const DAGGER_ATTACKS: &[Attack] = &[
    Attack {
        name: "Stab",
        cost: Value::Flat(10),
        damage: Value::Percent(1.0),
        miss_chance: 0,
    },
    Attack {
        name: "Quick Attack",
        cost: Value::Flat(4),
        damage: Value::Percent(0.4),
        miss_chance: 0,
    },
    Attack {
        name: "Sneak Strike",
        cost: Value::Flat(23),
        damage: Value::Percent(3.0),
        miss_chance: 50,
    },
];

pub const AXE_ATTACKS: &[Attack] = &[
    Attack {
        name: "Cleave",
        cost: Value::Flat(5),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
    Attack {
        name: "Downwards Slash",
        cost: Value::Flat(9),
        damage: Value::Percent(1.0),
        miss_chance: 0,
    },
    Attack {
        name: "Execute",
        cost: Value::Flat(15),
        damage: Value::Percent(1.5),
        miss_chance: 0,
    },
];

pub const SPEAR_ATTACKS: &[Attack] = &[
    Attack {
        name: "Light Stab",
        cost: Value::Flat(7),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
    Attack {
        name: "Heavy Stab",
        cost: Value::Flat(10),
        damage: Value::Percent(1.2),
        miss_chance: 0,
    },
    Attack {
        name: "Block & Strike",
        cost: Value::Flat(10),
        damage: Value::Percent(0.5),
        miss_chance: 0,
    },
];

pub const HALBERD_ATTACKS: &[Attack] = &[
    Attack {
        name: "Reach Attack",
        cost: Value::Flat(12),
        damage: Value::Percent(1.1),
        miss_chance: 0,
    },
    Attack {
        name: "Guard Sweep",
        cost: Value::Flat(14),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
];

pub const GREATSWORD_ATTACKS: &[Attack] = &[
    Attack {
        name: "Sweep",
        cost: Value::Flat(11),
        damage: Value::Percent(0.7),
        miss_chance: 0,
    },
    Attack {
        name: "Crushing Blow",
        cost: Value::Flat(15),
        damage: Value::Percent(1.4),
        miss_chance: 0,
    },
    Attack {
        name: "Full Cleave",
        cost: Value::Flat(18),
        damage: Value::Percent(1.8),
        miss_chance: 0,
    },
];

pub const SCYTHE_ATTACKS: &[Attack] = &[
    Attack {
        name: "Slash",
        cost: Value::Flat(10),
        damage: Value::Percent(1.2),
        miss_chance: 0,
    },
    Attack {
        name: "Harvest",
        cost: Value::Flat(16),
        damage: Value::Percent(1.4),
        miss_chance: 0,
    },
];

// Blunt

pub const MACE_ATTACKS: &[Attack] = &[
    Attack {
        name: "Skull Crush",
        cost: Value::Flat(12),
        damage: Value::Percent(1.3),
        miss_chance: 0,
    },
    Attack {
        name: "Concussive Blow",
        cost: Value::Flat(15),
        damage: Value::Percent(1.6),
        miss_chance: 0,
    },
];

pub const HAMMER_ATTACKS: &[Attack] = &[
    Attack {
        name: "Heavy Slam",
        cost: Value::Flat(14),
        damage: Value::Percent(1.3),
        miss_chance: 0,
    },
    Attack {
        name: "Shockwave",
        cost: Value::Flat(18),
        damage: Value::Percent(1.5),
        miss_chance: 0,
    },
];

pub const QUARTERSTAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Sweep",
        cost: Value::Flat(8),
        damage: Value::Percent(0.5),
        miss_chance: 0,
    },
    Attack {
        name: "Thrust",
        cost: Value::Flat(10),
        damage: Value::Percent(1.1),
        miss_chance: 0,
    },
];

pub const CLUB_ATTACKS: &[Attack] = &[
    Attack {
        name: "Pummel",
        cost: Value::Flat(6),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
    Attack {
        name: "Slam",
        cost: Value::Flat(12),
        damage: Value::Percent(1.0),
        miss_chance: 0,
    },
];

// Launchers

pub const BOW_ATTACKS: &[Attack] = &[
    Attack {
        name: "Quick Shot",
        cost: Value::Flat(7),
        damage: Value::Percent(0.7),
        miss_chance: 0,
    },
    Attack {
        name: "Precision Shot",
        cost: Value::Flat(9),
        damage: Value::Percent(0.6),
        miss_chance: 0,
    },
    Attack {
        name: "Power Shot",
        cost: Value::Flat(10),
        damage: Value::Percent(1.1),
        miss_chance: 0,
    },
];

pub const CROSSBOW_ATTACKS: &[Attack] = &[
    Attack {
        name: "Quick Bolt",
        cost: Value::Flat(6),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
    Attack {
        name: "Piercing Shot",
        cost: Value::Flat(14),
        damage: Value::Percent(1.2),
        miss_chance: 0,
    },
];

pub const CANNON_ATTACKS: &[Attack] = &[
    Attack {
        name: "Spread Shot",
        cost: Value::Flat(12),
        damage: Value::Percent(0.5),
        miss_chance: 0,
    },
    Attack {
        name: "Explosive Shot",
        cost: Value::Flat(20),
        damage: Value::Percent(2.0),
        miss_chance: 0,
    },
];

pub const GUN_ATTACKS: &[Attack] = &[
    Attack {
        name: "Standard Shot",
        cost: Value::Flat(9),
        damage: Value::Percent(1.0),
        miss_chance: 0,
    },
    Attack {
        name: "Scope Shot",
        cost: Value::Flat(15),
        damage: Value::Percent(2.0),
        miss_chance: 20,
    },
];

// Magic

pub const FIRE_STAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Fire Bolt",
        cost: Value::Flat(10),
        damage: Value::Percent(1.0), // Also had flat dmg: 5
        miss_chance: 0,
    },
    Attack {
        name: "Incinerate",
        cost: Value::Flat(14),
        damage: Value::Percent(1.3),
        miss_chance: 0,
    },
    Attack {
        name: "Blaze Shield",
        cost: Value::Flat(8),
        damage: Value::Percent(0.0),
        miss_chance: 0,
    },
];

pub const ICE_STAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Ice Dart",
        cost: Value::Flat(10),
        damage: Value::Percent(0.9),
        miss_chance: 0,
    },
    Attack {
        name: "Snowstorm",
        cost: Value::Flat(13),
        damage: Value::Percent(0.7),
        miss_chance: 0,
    },
    Attack {
        name: "Flash Freeze",
        cost: Value::Flat(0),
        damage: Value::Percent(0.0),
        miss_chance: 0,
    },
];

pub const WATER_STAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Water Jet",
        cost: Value::Flat(10),
        damage: Value::Percent(1.1),
        miss_chance: 0,
    },
    Attack {
        name: "Cleanse Wave",
        cost: Value::Flat(12),
        damage: Value::Percent(0.5),
        miss_chance: 0,
    },
    Attack {
        name: "Water Tornado",
        cost: Value::Flat(10),
        damage: Value::Percent(0.6),
        miss_chance: 0,
    },
];

pub const EARTH_STAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Rock Shard",
        cost: Value::Flat(11),
        damage: Value::Percent(1.2),
        miss_chance: 0,
    },
    Attack {
        name: "Earth Shield",
        cost: Value::Flat(8),
        damage: Value::Percent(0.0),
        miss_chance: 0,
    },
    Attack {
        name: "Quake",
        cost: Value::Flat(14),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
];

pub const LIFE_STAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Healing Light",
        cost: Value::Flat(15),
        damage: Value::Percent(0.0),
        miss_chance: 0,
    },
    Attack {
        name: "Life Steal",
        cost: Value::Flat(12),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
    Attack {
        name: "Regrowth",
        cost: Value::Flat(10),
        damage: Value::Percent(0.0),
        miss_chance: 0,
    },
];

pub const PLANT_STAFF_ATTACKS: &[Attack] = &[
    Attack {
        name: "Thorn Whip",
        cost: Value::Flat(10),
        damage: Value::Percent(0.9),
        miss_chance: 0,
    },
    Attack {
        name: "Vine Entangle",
        cost: Value::Flat(15),
        damage: Value::Percent(0.6),
        miss_chance: 0,
    },
    Attack {
        name: "Spore Cloud",
        cost: Value::Flat(10),
        damage: Value::Percent(0.0),
        miss_chance: 0,
    },
];

// Body

/// These are all placeholders, so design proper ones later.

pub const GLOVE_ATTACKS: &[Attack] = &[
    Attack {
        name: "Punch",
        cost: Value::Flat(7),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
];

pub const LEG_ATTACKS: &[Attack] = &[
    Attack {
        name: "Kick",
        cost: Value::Flat(7),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
];

pub const GRAPPLE_ATTACKS: &[Attack] = &[
    Attack {
        name: "Choke",
        cost: Value::Flat(7),
        damage: Value::Percent(0.8),
        miss_chance: 0,
    },
];
