//! Skill model — re-exports from methode-domain for convenience.

pub use methode_domain::skills::{SkillId, SkillManifest, SkillState, CustomSkill, LoadLevel};

/// Convenience alias — SkillManifest is the primary skill type.
pub type Skill = SkillManifest;
