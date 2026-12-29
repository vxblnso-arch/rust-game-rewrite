use crate::data::Weapon::WeaponType;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ClassType {
    Swordmaster,
    TaekwondoMaster,
    Viking,
    Boxer,
    Archer,
    Assassin,
    Hunter,
    Crusader,
    Monk,
    KnightCaptain,
    Spearman,
    Wildman,
    Acolyte,
    JiuJitsuMaster,
    Wizard,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Class {
    pub name: &'static str,
    pub class_type: ClassType,
    pub affinity: &'static [WeaponType],
    pub health: i32,
    pub attack: i32,
    pub speed: i32,
}

impl Class {
    pub const fn new(
        name: &'static str,
        class_type: ClassType,
        affinity: &'static [WeaponType],
        health: i32,
        attack: i32,
        speed: i32,
    ) -> Self {
        Self { name, class_type, affinity, health, attack, speed }
    }

    pub fn has_affinity(&self, weapon_type: WeaponType) -> bool {
        self.affinity.contains(&weapon_type)
    }
}
