// std
use std::collections::HashMap;
// third party
use serde::Deserialize;
// crate
use crate::data::DataError;

// 用語の定義
// skill: 発動後のスキル
//   見切り+1, 弱点特攻など
// category: スキルを発動させるために必要なポイント名称
//   達人、痛撃など

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CategoryId(u16);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CategoryPoint {
    pub id: CategoryId,
    pub point: i8,
}

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Skill {
    name: String,
    point: i8,
    description: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkillCategory {
    name: String,
    skills: Vec<Skill>,
}

#[derive(Clone, Debug)]
pub struct SkillDb {
    categories: Vec<SkillCategory>,
    by_name: HashMap<String, CategoryId>,
}

impl SkillDb {
    pub fn parse(json: &str) -> Result<Self, DataError> {
        let categories: Vec<SkillCategory> =
            serde_json::from_str(json)?;
        let by_name: HashMap<String, CategoryId> = categories
            .iter()
            .enumerate()
            .map(|(i, category)| {
                (category.name.clone(), CategoryId(i as u16))
            })
            .collect();

        Ok(Self {
            categories,
            by_name,
        })
    }

    pub fn find(&self, name: &str) -> Option<CategoryId> {
        self.by_name
            .get(name)
            .copied()
    }
}

///////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_skills() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../data/skills.json"
        );
        let json = std::fs::read_to_string(path).unwrap();
        let db = SkillDb::parse(&json).unwrap();

        // スキル系統数の確認
        assert_eq!(db.categories.len(), 205);
        assert_eq!(db.by_name.len(), 205);

        // SkillDbのフィールドが共通のCategoryIdで整合するか
        for (i, c) in db
            .categories
            .iter()
            .enumerate()
        {
            assert_eq!(
                db.find(&c.name),
                Some(CategoryId(i as u16))
            );
        }
    }
}
