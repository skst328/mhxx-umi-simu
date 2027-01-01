//! スキルデータ
//!
//! - category: ポイントがたまる系統 (達人, 痛撃など)
//! - skill: 発動後の効果 (見切り+1, 弱点特攻)

// std
use std::collections::HashMap;
// third party
use serde::Deserialize;
// crate
use crate::data::DataError;

/// 系統のID ([`SkillDb`] 内の添字)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CategoryId(u16);

/// 装備に付く系統ポイント (達人+3)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CategoryPoint {
    pub id: CategoryId,
    pub point: i8,
}

/// 発動後のスキル
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Skill {
    name: String,
    /// 発動に必要なポイント (負ならマイナススキル)
    point: i8,
    description: String,
}

/// 系統と, そこから発動するスキルの一覧
#[derive(Clone, Debug, Deserialize)]
pub struct SkillCategory {
    name: String,
    skills: Vec<Skill>,
}

/// 全系統の一覧と, 系統名からIDを引く表
#[derive(Clone, Debug)]
pub struct SkillDb {
    categories: Vec<SkillCategory>,
    by_name: HashMap<String, CategoryId>,
}

impl SkillDb {
    /// スキルJSONから作成 (IDは記載順)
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

    /// 系統名からIDを検索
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

    /// 全系統の読込と, 系統名 -> ID の対応
    #[test]
    fn parse_skills() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../data/skills.json"
        );
        let json = std::fs::read_to_string(path).unwrap();
        let db = SkillDb::parse(&json).unwrap();

        // 系統数 (重複なし)
        assert_eq!(db.categories.len(), 205);
        assert_eq!(db.by_name.len(), 205);

        // 系統名から引いたIDと並び順の一致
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
