//! 防具データ

// std
use std::collections::BTreeMap;
// third party
use serde::Deserialize;
// crate
use crate::data::DataError;
use crate::data::skill::{CategoryPoint, SkillDb};

/// 防具のID
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArmorId(u16);

/// 属性耐性 (火, 水, 雷, 氷, 龍)
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Resist {
    fire: i8,
    water: i8,
    thunder: i8,
    ice: i8,
    dragon: i8,
}

/// 部位 (頭, 胴, 腕, 腰, 脚)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Head,
    Body,
    Arm,
    Waist,
    Leg,
}

/// 職 (剣士, ガンナー)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Job {
    Blade,
    Gun,
}

/// 装備できる性別 (共通, 男, 女)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    Both,
    Male,
    Female,
}

/// スロット数 (0..=3)
#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(try_from = "u8")]
pub struct Slots(u8);

impl TryFrom<u8> for Slots {
    type Error = String;

    fn try_from(n: u8) -> Result<Self, Self::Error> {
        if n <= 3 {
            Ok(Self(n))
        } else {
            Err(format!("slots out of range: {n}"))
        }
    }
}

/// 防具1部位分のデータ
#[derive(Clone, PartialEq, Debug)]
pub struct Armor {
    /// 重複あり (職や性別が違う同名の防具)
    name: String,
    part: Part,
    job: Job,
    gender: Gender,
    /// 0 = 未入力
    rare: u8,
    defense_max: u16,
    resist: Resist,
    slots: Slots,
    category_points: Vec<CategoryPoint>,
    /// 胴系統倍加 (胴のポイントをこの部位にも加算)
    torso_up: bool,
}

///////////////////////////////////////////////////////////

/// JSONの防御力 (最大値のみ使用)
#[derive(Deserialize)]
struct RawDefense {
    max: u16,
}

/// JSONの形のまま受け取る型 ([`Armor`] への変換用)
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
    /// 系統名をIDに置き換えて [`Armor`] に変換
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

/// 防具JSONの1ファイル分を変換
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

    /// 範囲外のスロット数はエラー
    #[test]
    fn slots_out_of_range() {
        assert!(serde_json::from_str::<Slots>("3").is_ok());
        assert!(serde_json::from_str::<Slots>("4").is_err());
    }

    /// 防具JSONの読込 (0 = unknown.json)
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

    /// スキルJSONの読込
    fn read_skill_json() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../data/skills.json"
        );
        std::fs::read_to_string(path).unwrap()
    }

    /// 全防具の変換と件数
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
