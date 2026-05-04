use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::member::MemberId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthMetrics {
    pub id: Uuid,
    pub member_id: MemberId,
    pub recorded_at: NaiveDate,
    pub weight_kg: Option<f64>,
    pub height_cm: Option<f64>,
    pub bmi: Option<f64>,
    pub sleep_hours: Option<f64>,
    pub sleep_quality: Option<SleepQuality>,
    pub activity_minutes: Option<i32>,
    pub activity_type: Option<String>,
    pub water_ml: Option<i32>,
    pub notes: Option<String>,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SleepQuality {
    Poor,
    Fair,
    Good,
    Excellent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SicknessReport {
    pub id: Uuid,
    pub member_id: MemberId,
    pub symptoms: String,
    pub severity: Severity,
    pub started_at: NaiveDate,
    pub ended_at: Option<NaiveDate>,
    pub notes: Option<String>,
    pub is_resolved: bool,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Mild,
    Moderate,
    Severe,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckin {
    pub id: Uuid,
    pub member_id: MemberId,
    pub agent_message: String,
    pub member_response: Option<String>,
    pub mood: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentHealth {
    pub weight: Option<f64>,
    pub height: Option<f64>,
    pub bmi: Option<f64>,
    pub recent_sleep: Option<f64>,
    pub recent_activity: Option<f64>,
    pub water_today: Option<i32>,
    pub trends: HealthTrends,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthTrends {
    pub weight: TrendDirection,
    pub sleep: TrendDirection,
    pub activity: TrendDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrendDirection {
    Up,
    Down,
    Stable,
}
