use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::member::MemberId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Objective {
    pub id: Uuid,
    pub member_id: MemberId,
    pub title: String,
    pub description: Option<String>,
    pub category: ObjectiveCategory,
    pub priority: i32,
    pub target_date: Option<NaiveDate>,
    pub status: ObjectiveStatus,
    pub progress_pct: f64,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveCategory {
    Language,
    Fitness,
    Finance,
    Education,
    Health,
    Career,
    Personal,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveStatus {
    Active,
    Completed,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectiveStatusHistory {
    pub id: Uuid,
    pub objective_id: Uuid,
    pub status: ObjectiveStatus,
    pub note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledBlock {
    pub id: Uuid,
    pub member_id: MemberId,
    pub objective_id: Uuid,
    pub date: NaiveDate,
    pub start_time: Option<String>,
    pub duration_minutes: i32,
    pub activity: String,
    pub resource_url: Option<String>,
    pub is_completed: bool,
    pub created_by_agent: bool,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectiveInteraction {
    pub id: Uuid,
    pub member_id: MemberId,
    pub objective_id: Uuid,
    pub interaction_type: String,
    pub agent_message: String,
    pub member_feedback: Option<String>,
    pub duration_minutes: Option<i32>,
    pub created_at: DateTime<Utc>,
}
