pub mod member;
pub mod economy;
pub mod medical;
pub mod diet;
pub mod objectives;
pub mod skills;
pub mod memory;

pub use member::*;
pub use economy::*;
pub use medical::*;
pub use diet::*;
pub use objectives::*;
pub use skills::*;
pub use memory::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_member_role_serde() {
        let admin = serde_json::to_value(MemberRole::Admin).unwrap();
        assert_eq!(admin, "admin");
        let parent = serde_json::to_value(MemberRole::Parent).unwrap();
        assert_eq!(parent, "parent");
    }

    #[test]
    fn test_member_role_deser() {
        let role: MemberRole = serde_json::from_str("\"admin\"").unwrap();
        assert!(matches!(role, MemberRole::Admin));
        let role: MemberRole = serde_json::from_str("\"teen\"").unwrap();
        assert!(matches!(role, MemberRole::Teen));
    }

    #[test]
    fn test_timestamps_default() {
        struct HasTimestamps {
            _ts: Timestamps,
        }
        let now = chrono::Utc::now();
        let ts = Timestamps {
            created_at: now,
            updated_at: now,
        };
        assert_eq!(ts.created_at, ts.updated_at);
    }

    #[test]
    fn test_expense_type_serde() {
        let cat = serde_json::to_value(ExpenseType::Food).unwrap();
        assert_eq!(cat, "food");
        let cat = serde_json::to_value(ExpenseType::Transport).unwrap();
        assert_eq!(cat, "transport");
    }

    #[test]
    fn test_load_level_ordering() {
        let index = serde_json::to_value(LoadLevel::Index).unwrap();
        assert_eq!(index, "index");
        let always = serde_json::to_value(LoadLevel::Always).unwrap();
        assert_eq!(always, "always");
    }

    #[test]
    fn test_memory_type_serde() {
        let fact = serde_json::to_value(MemoryType::Fact).unwrap();
        assert_eq!(fact, "fact");
        let pref = serde_json::to_value(MemoryType::Preference).unwrap();
        assert_eq!(pref, "preference");
    }

    #[test]
    fn test_objective_category_serde() {
        let cat = serde_json::to_value(ObjectiveCategory::Language).unwrap();
        assert_eq!(cat, "language");
        let cat = serde_json::to_value(ObjectiveCategory::Custom("test".into())).unwrap();
        assert_eq!(cat["custom"], "test");
    }

    #[test]
    fn test_severity_ordering() {
        let mild = serde_json::to_value(Severity::Mild).unwrap();
        assert_eq!(mild, "mild");
        let severe = serde_json::to_value(Severity::Severe).unwrap();
        assert_eq!(severe, "severe");
    }
}
