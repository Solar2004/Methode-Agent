use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type MemberId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timestamps {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    Admin,
    Parent,
    Child,
    Teen,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Family {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FamilyMember {
    pub id: MemberId,
    pub family_id: Uuid,
    pub name: String,
    pub pin_hash: String,
    pub role: MemberRole,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub timestamps: Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberProfile {
    pub member_id: MemberId,
    pub nickname: Option<String>,
    pub birth_date: Option<String>,
    pub phenotype: Option<String>,
    pub preferences: MemberPreferences,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberPreferences {
    pub theme: Option<String>,
    pub language: Option<String>,
    pub notification_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSession {
    pub id: Uuid,
    pub member_id: MemberId,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_role_all_variants_serialize() {
        let roles = vec![
            (MemberRole::Admin, "\"admin\""),
            (MemberRole::Parent, "\"parent\""),
            (MemberRole::Child, "\"child\""),
            (MemberRole::Teen, "\"teen\""),
        ];
        for (role, expected) in roles {
            let json = serde_json::to_string(&role).unwrap();
            assert_eq!(json, expected, "MemberRole::{:?} serializes to {}", role, expected);
        }
    }

    #[test]
    fn member_role_deserialization_round_trip() {
        let original = MemberRole::Admin;
        let json = serde_json::to_string(&original).unwrap();
        let deserialized: MemberRole = serde_json::from_str(&json).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn timestamps_serialization_round_trip() {
        let ts = Timestamps {
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&ts).unwrap();
        let deserialized: Timestamps = serde_json::from_str(&json).unwrap();
        assert_eq!(ts.created_at.timestamp(), deserialized.created_at.timestamp());
    }
}
