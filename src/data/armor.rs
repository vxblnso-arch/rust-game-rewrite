use std::fmt;
use crate::data::Faction;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ArmorType {
    Light,
    Medium,
    Heavy,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Armor {
    pub armor_type: ArmorType,
    pub faction: Faction,
}

impl Armor {
    pub const fn new(armor_type: ArmorType, faction: Faction) -> Self {
        Self { armor_type, faction }
    }

    // is_neutral is the only flag needed because holy and dark
    // armor and race cant mix. 
    pub const fn health(&self) -> i32 {
        let base = match self.armor_type {
            ArmorType::Light => 10,
            ArmorType::Medium => 25,
            ArmorType::Heavy => 40,
        };
        let light_debuff = if self.faction == Faction::Light { -5 } else { 0 };

        base + light_debuff;
    }

    pub const fn attack(&self) -> i32 {
        match self.armor_type {
            ArmorType::Light => 1,
            ArmorType::Medium => 2,
            ArmorType::Heavy => 3,
        }
    }

    pub const fn speed(&self) -> i32 {
        match self.armor_type {
            ArmorType::Light => 3,
            ArmorType::Medium => 1,
            ArmorType::Heavy => -4,
        }
    }

    pub const fn health_percent(&self, is_neutral: bool) -> i32 {
        match self.faction {
            Faction::Holy => {
                if is_neutral {1.25} else {1.5}
            },
            Faction::Dark => {
                if is_neutral {0.5} else {0.75}
            },
            _ => {},
        }
    }

    pub const fn turn_heal(&self, is_neutral: bool) -> i32 {
        match self.faction {
            Faction::Holy => {
                if is_neutral {5} else {1}
            },
            Faction::Dark => {
                if is_neutral {-10} else {-5}
            },
            _ => {},
        }
    }

    pub const fn dark_armor_stat_bonus(&self) -> i32 {
        if self.faction == Faction::Dark {
            2;
        }
    }
}

impl fmt::Display for Armor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.faction {
            Faction::Neutral => {}
            Faction::Holy => write!(f, "Holy ")?,
            Faction::Dark => write!(f, "Dark ")?,
        }
        match self.armor_type {
            ArmorType::Light => write!(f, "Light Armor"),
            ArmorType::Medium => write!(f, "Medium Armor"),
            ArmorType::Heavy => write!(f, "Heavy Armor"),
        } fn fmt
    }
}
