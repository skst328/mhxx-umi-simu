// std
use std::collections::HashMap;
// third party
use serde::Deserialize;

// 用語の定義
// skill: 発動後のスキル
//   見切り+1, 弱点特攻など
// system: スキルを発動させるために必要なポイント名称
//   達人、痛撃など

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SystemId(u16);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SystemPoint {
    system: SystemId,
    point: i8,
}

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
pub struct Skill {
    name: String,
    point: i8,
    description: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkillSystem {
    system: String,
    skills: Vec<Skill>,
}

#[derive(Clone, Debug)]
pub struct SkillDb {
    systems: Vec<SkillSystem>,
    by_name: HashMap<String, SystemId>,
}

impl SkillDb {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        let systems: Vec<SkillSystem> = serde_json::from_str(json)?;
        let by_name: HashMap<String, SystemId> = systems
            .iter()
            .enumerate()
            .map(|(ind, system)| (system.system.clone(), SystemId(ind as u16)))
            .collect();

        Ok(Self { systems, by_name })
    }
}

////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_skills() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/skills.json");
        let json = std::fs::read_to_string(path).unwrap();
        let db = SkillDb::parse(&json).unwrap();

        // スキル系統数の確認
        assert_eq!(db.systems.len(), 205);
        assert_eq!(db.by_name.len(), 205);

        // 系統名から引いたSystemIdで
        // 正しいSkillSystemを引けるか
        let skills = ["痛撃", "達人"];
        for s in skills {
            let id = db.by_name[s];
            assert_eq!(db.systems[id.0 as usize].system, s);
        }
    }
}
