// std
use std::collections::BTreeMap;
// third party
use serde::Deserialize;
// crate
use crate::data::skill::SystemPoint;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArmorId(u16);

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Resist {
    fire: i8,
    water: i8,
    thunder: i8,
    ice: i8,
    dragon: i8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Head,
    Body,
    Arm,
    Waist,
    Leg,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Job {
    Blade,
    Gun,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    Both,
    Male,
    Female,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Armor {
    name: String,
    part: Part,
    job: Job,
    gender: Gender,
    /// 防御力の最大値
    defense: u16,
    resist: Resist,
    systems: Vec<SystemPoint>,
    slots: u8,
    torso_up: bool,
    rare: u8,
}

///////////////////////////////////////////////////////

// JSON -> Rustへの橋渡し用のデータ
// Rustの構造体に変換さえできたら捨てていいデータ

#[derive(Deserialize)]
struct RawDefense {
    max: u16,
}

#[derive(Deserialize)]
struct RawArmor {
    name: String,
    part: Part,
    job: Job,
    gender: Gender,
    rare: u8,
    defense: RawDefense,
    resist: Resist,
    slots: u8,
    systems: BTreeMap<String, i8>,
    torso_up: bool,
}
