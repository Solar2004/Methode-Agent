use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::member::MemberId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodicMemory {
    pub id: Uuid,
    pub member_id: Option<MemberId>,
    pub event_type: String,
    pub content: String,
    pub context: Option<String>,
    pub importance: f64,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryType {
    Fact,
    Preference,
    Pattern,
    Decision,
    Goal,
    Event,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LongTermMemory {
    pub id: Uuid,
    pub member_id: Option<MemberId>,
    pub topic_key: String,
    pub memory_type: MemoryType,
    pub content: String,
    pub scope: String,
    pub source_episodes: Vec<Uuid>,
    pub confidence: f64,
    pub revision: i32,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: Uuid,
    pub member_id: Option<MemberId>,
    pub title: String,
    pub body: String,
    pub notification_type: NotificationType,
    pub read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    Checkin,
    DataUpdate,
    Suggestion,
    Alert,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamCycleLog {
    pub id: Uuid,
    pub run_at: DateTime<Utc>,
    pub episodic_processed: i64,
    pub long_term_created: i64,
    pub episodic_pruned: i64,
    pub duration_ms: i64,
    pub status: String,
    pub errors: Option<String>,
}
