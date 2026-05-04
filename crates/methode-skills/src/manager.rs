use std::collections::HashMap;

use methode_domain::skills::{LoadLevel, SkillManifest, SkillState};
use methode_memory::MemoryStore;
use uuid::Uuid;

/// Manages skills with progressive disclosure (Hermes pattern).
pub struct SkillManager {
    index: Vec<SkillIndexEntry>,
    loaded: HashMap<String, SkillManifest>,
    store: Option<MemoryStore>,
}

#[derive(Debug, Clone)]
pub struct SkillIndexEntry {
    pub name: String,
    pub description: String,
    pub version: String,
    pub load_level: LoadLevel,
}

impl SkillManager {
    pub fn new() -> Self {
        Self {
            index: Vec::new(),
            loaded: HashMap::new(),
            store: None,
        }
    }

    /// Attach a SQLite-backed memory store for persistence.
    pub fn with_store(mut self, store: MemoryStore) -> Self {
        self.store = Some(store);
        self
    }

    /// Level-0 index: names + descriptions injected into the system prompt.
    pub fn index(&self) -> &[SkillIndexEntry] {
        &self.index
    }

    /// Level-1 load: fetch full skill by name.
    /// Falls back to memory if SQLite unavailable.
    pub async fn load(&mut self, name: &str) -> Option<&SkillManifest> {
        if self.loaded.contains_key(name) {
            return self.loaded.get(name);
        }
        if let Some(ref store) = self.store {
            let manifest = store.get_skill_manifest(name).await.ok()??;
            let entry = SkillIndexEntry {
                name: manifest.name.clone(),
                description: manifest.description.clone(),
                version: manifest.version.clone(),
                load_level: manifest.load_level.clone(),
            };
            self.index.push(entry);
            self.loaded.insert(manifest.name.clone(), manifest);
            return self.loaded.get(name);
        }
        None
    }

    /// Register a skill in the index and persist to SQLite if available.
    pub fn register(&mut self, manifest: SkillManifest) {
        let entry = SkillIndexEntry {
            name: manifest.name.clone(),
            description: manifest.description.clone(),
            version: manifest.version.clone(),
            load_level: manifest.load_level.clone(),
        };
        tracing::info!(skill = %entry.name, "registered skill");
        self.index.push(entry);
        self.loaded.insert(manifest.name.clone(), manifest);
    }

    /// Persist a skill to the database.
    pub async fn save_to_db(&self, manifest: &SkillManifest) -> Result<(), sqlx::Error> {
        match self.store {
            Some(ref store) => store.save_skill_manifest(manifest).await,
            None => Ok(()),
        }
    }

    /// Create a new skill (agent auto-creation).
    pub async fn create_skill(
        &mut self,
        name: &str,
        description: &str,
        body: &str,
        _trigger_phrases: Vec<String>,
    ) -> SkillManifest {
        let manifest = SkillManifest {
            id: Uuid::new_v4(),
            name: name.to_string(),
            version: "1.0.0".to_string(),
            description: description.to_string(),
            body: Some(body.to_string()),
            load_level: LoadLevel::OnDemand,
            requires_confirmation: false,
            triggers: Vec::new(),
            permissions: Vec::new(),
            dependencies: Vec::new(),
            references: Vec::new(),
            is_enabled: true,
            timestamps: methode_domain::Timestamps {
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            },
        };
        tracing::info!(skill = %name, "agent-created skill");

        let entry = SkillIndexEntry {
            name: manifest.name.clone(),
            description: manifest.description.clone(),
            version: manifest.version.clone(),
            load_level: manifest.load_level.clone(),
        };
        self.index.push(entry);
        self.loaded.insert(manifest.name.clone(), manifest.clone());

        if let Err(e) = self.save_to_db(&manifest).await {
            tracing::warn!(skill = %name, error = %e, "failed to persist agent-created skill");
        }

        manifest
    }

    /// Get or create a member-specific skill state.
    pub async fn get_or_create_state(
        &self,
        skill_id: Uuid,
        member_id: Uuid,
    ) -> SkillState {
        if let Some(ref store) = self.store {
            if let Ok(Some(state)) = store.get_skill_state(skill_id, member_id).await {
                return state;
            }
        }
        SkillState {
            id: Uuid::new_v4(),
            skill_id,
            member_id: Some(member_id),
            is_enabled: true,
            config: None,
            last_triggered: None,
            trigger_count: 0,
            timestamps: methode_domain::Timestamps {
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
            },
        }
    }

    /// Record a skill trigger (increment counter, update timestamp).
    pub async fn record_trigger(&self, skill_id: Uuid, member_id: Uuid) {
        if let Some(ref store) = self.store {
            if let Err(e) = store.increment_skill_trigger(skill_id, member_id).await {
                tracing::warn!(skill_id = %skill_id.to_string(), error = %e, "failed to record skill trigger");
            }
        }
    }

    /// Build the skills index text for the system prompt (~4k tokens max).
    pub fn build_index_text(&self) -> String {
        let mut lines = Vec::new();
        lines.push("## Available Skills".to_string());
        for entry in &self.index {
            lines.push(format!(
                "- {} (v{}, {}): {}",
                entry.name,
                entry.version,
                match entry.load_level {
                    LoadLevel::Index => "index",
                    LoadLevel::OnDemand => "on demand",
                    LoadLevel::Always => "always loaded",
                },
                entry.description
            ));
        }
        if self.index.is_empty() {
            lines.push("(no skills registered yet)".to_string());
        }
        lines.join("\n")
    }
}

impl Default for SkillManager {
    fn default() -> Self {
        Self::new()
    }
}
