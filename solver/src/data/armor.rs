// std
use std::collections::BTreeMap;
// third party
use serde::Deserialize;
// crate
use crate::data::DataError;
use crate::data::skill::{CategoryPoint, SkillDb};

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

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(try_from = "u8")]
pub struct Slots(u8);

impl TryFrom<u8> for Slots {
    type Error = String;

    fn try_from(n: u8) -> Result<Self, Self::Error> {
        if n <= 3 {
            Ok(Self(n))
        } else {
            Err(format!("スロット数が範囲外: {n}"))
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Armor {
    name: String,
    part: Part,
    job: Job,
    gender: Gender,
    rare: u8,
    defense_max: u16,
    resist: Resist,
    slots: Slots,
    category_points: Vec<CategoryPoint>,
    torso_up: bool,
}

///////////////////////////////////////////////////////////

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
    slots: Slots,
    category_points: BTreeMap<String, i8>,
    torso_up: bool,
}

impl RawArmor {
    fn into_armor(
        self,
        skills: &SkillDb,
    ) -> Result<Armor, DataError> {
        let category_points: Vec<CategoryPoint> = self
            .category_points
            .into_iter()
            .map(|(name, point)| {
                let id = skills
                    .find(&name)
                    .ok_or(DataError::UnknownCategory(name))?;
                Ok(CategoryPoint { id, point })
            })
            .collect::<Result<Vec<_>, DataError>>()?;

        Ok(Armor {
            name: self.name,
            part: self.part,
            job: self.job,
            gender: self.gender,
            rare: self.rare,
            defense_max: self.defense.max,
            resist: self.resist,
            slots: self.slots,
            category_points,
            torso_up: self.torso_up,
        })
    }
}

pub fn parse_armors(
    json: &str,
    db: &SkillDb,
) -> Result<Vec<Armor>, DataError> {
    let raws: Vec<RawArmor> = serde_json::from_str(json)?;
    raws.into_iter()
        .map(|raw| raw.into_armor(db))
        .collect()
}

///////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_out_of_range() {
        assert!(serde_json::from_str::<Slots>("3").is_ok());
        assert!(serde_json::from_str::<Slots>("4").is_err());
    }

    /// armor.jsonを読みこむ補助関数
    fn read_armor_json(rare: u8) -> String {
        let file = match rare {
            0 => "unknown.json".to_string(),
            n => format!("rare{n:02}.json"),
        };
        let path = format!(
            "{}/../data/armor/{file}",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(path).unwrap()
    }

    /// skills.jsonを読みこむ補助関数
    fn read_skill_json() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../data/skills.json"
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn parse_all_armors() {
        let skill_db =
            SkillDb::parse(&read_skill_json()).unwrap();
        let mut n_armor = 0;
        for rare in 0..=11 {
            let json = read_armor_json(rare);
            let armors = parse_armors(&json, &skill_db).unwrap();
            n_armor += armors.len();
        }

        assert_eq!(n_armor, 5946);
    }
}
