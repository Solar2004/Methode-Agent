use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::member::MemberId;

pub type SkillId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadLevel {
    Index,
    OnDemand,
    Always,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillManifest {
    pub id: SkillId,
    pub name: String,
    pub version: String,
    pub description: String,
    pub body: Option<String>,
    pub load_level: LoadLevel,
    pub requires_confirmation: bool,
    pub triggers: Vec<String>,
    pub permissions: Vec<String>,
    pub dependencies: Vec<String>,
    pub references: Vec<String>,
    pub is_enabled: bool,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillState {
    pub id: Uuid,
    pub skill_id: SkillId,
    pub member_id: Option<MemberId>,
    pub is_enabled: bool,
    pub config: Option<String>,
    pub last_triggered: Option<DateTime<Utc>>,
    pub trigger_count: i64,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSkill {
    pub id: SkillId,
    pub created_by: MemberId,
    pub name: String,
    pub prompt_template: String,
    pub example_usage: Option<String>,
    pub is_approved: bool,
    pub timestamps: crate::Timestamps,
}
