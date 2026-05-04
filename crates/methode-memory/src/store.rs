use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;
use chrono::{DateTime, Utc};
use methode_domain::memory::{
    DreamCycleLog, EpisodicMemory, LongTermMemory, MemoryType, Notification, NotificationType,
};
use methode_domain::member::{FamilyMember, MemberRole};
use methode_domain::skills::{LoadLevel, SkillManifest, SkillState};
use sqlx::SqlitePool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct MemoryStore {
    pool: SqlitePool,
}

impl MemoryStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    // ── Episodic Memory ──────────────────────────────────────────────

    pub async fn store_episodic(&self, memory: &EpisodicMemory) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO episodic_memory (id, member_id, event_type, content, context, importance, expires_at, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(memory.id.to_string())
        .bind(memory.member_id.map(|id| id.to_string()))
        .bind(&memory.event_type)
        .bind(&memory.content)
        .bind(&memory.context)
        .bind(memory.importance)
        .bind(memory.expires_at.map(|t| t.to_rfc3339()))
        .bind(memory.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_episodic(&self, id: Uuid) -> Result<Option<EpisodicMemory>, sqlx::Error> {
        let row = sqlx::query_as::<_, EpisodicMemoryRow>(
            "SELECT id, member_id, event_type, content, context, importance, expires_at, created_at
             FROM episodic_memory WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.into_domain()))
    }

    pub async fn list_episodic(
        &self,
        member_id: Option<Uuid>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<EpisodicMemory>, sqlx::Error> {
        let rows = match member_id {
            Some(mid) => {
                sqlx::query_as::<_, EpisodicMemoryRow>(
                    "SELECT id, member_id, event_type, content, context, importance, expires_at, created_at
                     FROM episodic_memory WHERE member_id = ?1 ORDER BY created_at DESC LIMIT ?2 OFFSET ?3",
                )
                .bind(mid.to_string())
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.pool)
                .await?
            }
            None => {
                sqlx::query_as::<_, EpisodicMemoryRow>(
                    "SELECT id, member_id, event_type, content, context, importance, expires_at, created_at
                     FROM episodic_memory ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
                )
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.pool)
                .await?
            }
        };
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    pub async fn prune_expired_episodic(&self) -> Result<i64, sqlx::Error> {
        let result = sqlx::query(
            "DELETE FROM episodic_memory WHERE expires_at IS NOT NULL AND expires_at < datetime('now')",
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() as i64)
    }

    // ── Long-Term Memory ─────────────────────────────────────────────

    pub async fn store_long_term(&self, memory: &LongTermMemory) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO long_term_memory (id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        )
        .bind(memory.id.to_string())
        .bind(memory.member_id.map(|id| id.to_string()))
        .bind(&memory.scope)
        .bind(&memory.topic_key)
        .bind(memory_type_to_str(&memory.memory_type))
        .bind(&memory.content)
        .bind(serde_json::to_string(&memory.source_episodes).unwrap_or_default())
        .bind(memory.confidence)
        .bind(memory.revision)
        .bind(memory.timestamps.created_at.to_rfc3339())
        .bind(memory.timestamps.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;

        // Sync FTS5 external content table
        sqlx::query(
            "INSERT INTO long_term_memory_fts (rowid, content, topic_key) VALUES (last_insert_rowid(), ?1, ?2)",
        )
        .bind(&memory.content)
        .bind(&memory.topic_key)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn upsert_long_term(&self, memory: &LongTermMemory) -> Result<(), sqlx::Error> {
        let existing = sqlx::query_scalar::<_, i32>(
            "SELECT COUNT(*) FROM long_term_memory WHERE topic_key = ?1",
        )
        .bind(&memory.topic_key)
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);

        if existing > 0 {
            sqlx::query(
                "UPDATE long_term_memory SET
                    content = ?1, revision = revision + 1, confidence = ?2, updated_at = ?3
                 WHERE topic_key = ?4",
            )
            .bind(&memory.content)
            .bind(memory.confidence)
            .bind(memory.timestamps.updated_at.to_rfc3339())
            .bind(&memory.topic_key)
            .execute(&self.pool)
            .await?;
        } else {
            sqlx::query(
                "INSERT INTO long_term_memory (id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )
            .bind(memory.id.to_string())
            .bind(memory.member_id.map(|id| id.to_string()))
            .bind(&memory.scope)
            .bind(&memory.topic_key)
            .bind(memory_type_to_str(&memory.memory_type))
            .bind(&memory.content)
            .bind(serde_json::to_string(&memory.source_episodes).unwrap_or_default())
            .bind(memory.confidence)
            .bind(memory.revision)
            .bind(memory.timestamps.created_at.to_rfc3339())
            .bind(memory.timestamps.updated_at.to_rfc3339())
            .execute(&self.pool)
            .await?;
        }
        Ok(())
    }

    pub async fn get_long_term_by_topic(
        &self,
        topic_key: &str,
    ) -> Result<Option<LongTermMemory>, sqlx::Error> {
        let row = sqlx::query_as::<_, LongTermMemoryRow>(
            "SELECT id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at
             FROM long_term_memory WHERE topic_key = ?1",
        )
        .bind(topic_key)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.into_domain()))
    }

    pub async fn list_long_term(
        &self,
        member_id: Option<Uuid>,
        memory_type: Option<&str>,
        limit: i64,
    ) -> Result<Vec<LongTermMemory>, sqlx::Error> {
        let rows = match (member_id, memory_type) {
            (Some(mid), Some(mt)) => {
                sqlx::query_as::<_, LongTermMemoryRow>(
                    "SELECT id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at
                     FROM long_term_memory WHERE member_id = ?1 AND memory_type = ?2 ORDER BY updated_at DESC LIMIT ?3",
                )
                .bind(mid.to_string())
                .bind(mt)
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            (Some(mid), None) => {
                sqlx::query_as::<_, LongTermMemoryRow>(
                    "SELECT id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at
                     FROM long_term_memory WHERE member_id = ?1 ORDER BY updated_at DESC LIMIT ?2",
                )
                .bind(mid.to_string())
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            (None, Some(mt)) => {
                sqlx::query_as::<_, LongTermMemoryRow>(
                    "SELECT id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at
                     FROM long_term_memory WHERE memory_type = ?1 ORDER BY updated_at DESC LIMIT ?2",
                )
                .bind(mt)
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            (None, None) => {
                sqlx::query_as::<_, LongTermMemoryRow>(
                    "SELECT id, member_id, scope, topic_key, memory_type, content, source_episodes, confidence, revision, created_at, updated_at
                     FROM long_term_memory ORDER BY updated_at DESC LIMIT ?1",
                )
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
        };
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    // ── FTS5 Search ───────────────────────────────────────────────────

    pub async fn search_episodic(
        &self,
        query: &str,
        limit: i64,
    ) -> Result<Vec<EpisodicMemory>, sqlx::Error> {
        let sanitized = sanitize_fts_query(query);
        let rows = sqlx::query_as::<_, EpisodicMemoryRow>(
            "SELECT e.id, e.member_id, e.event_type, e.content, e.context, e.importance, e.expires_at, e.created_at
             FROM episodic_memory e
             INNER JOIN episodic_memory_fts fts ON e.rowid = fts.rowid
             WHERE episodic_memory_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )
        .bind(&sanitized)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    pub async fn search_long_term(
        &self,
        query: &str,
        member_id: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<LongTermMemory>, sqlx::Error> {
        let sanitized = sanitize_fts_query(query);
        let rows = match member_id {
            Some(mid) => {
                sqlx::query_as::<_, LongTermMemoryRow>(
                    "SELECT l.id, l.member_id, l.scope, l.topic_key, l.memory_type, l.content, l.source_episodes, l.confidence, l.revision, l.created_at, l.updated_at
                     FROM long_term_memory l
                     INNER JOIN long_term_memory_fts fts ON l.rowid = fts.rowid
                     WHERE long_term_memory_fts MATCH ?1 AND l.member_id = ?2
                     ORDER BY rank
                     LIMIT ?3",
                )
                .bind(&sanitized)
                .bind(mid.to_string())
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            None => {
                sqlx::query_as::<_, LongTermMemoryRow>(
                    "SELECT l.id, l.member_id, l.scope, l.topic_key, l.memory_type, l.content, l.source_episodes, l.confidence, l.revision, l.created_at, l.updated_at
                     FROM long_term_memory l
                     INNER JOIN long_term_memory_fts fts ON l.rowid = fts.rowid
                     WHERE long_term_memory_fts MATCH ?1
                     ORDER BY rank
                     LIMIT ?2",
                )
                .bind(&sanitized)
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
        };
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    // ── Notifications ─────────────────────────────────────────────────

    pub async fn create_notification(
        &self,
        notification: &Notification,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO notifications (id, member_id, title, body, notification_type, is_read, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(notification.id.to_string())
        .bind(notification.member_id.map(|id| id.to_string()))
        .bind(&notification.title)
        .bind(&notification.body)
        .bind(notification_type_to_str(&notification.notification_type))
        .bind(notification.read as i32)
        .bind(notification.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_notifications(
        &self,
        member_id: Option<Uuid>,
        unread_only: bool,
        limit: i64,
    ) -> Result<Vec<Notification>, sqlx::Error> {
        let rows = match (member_id, unread_only) {
            (Some(mid), true) => {
                sqlx::query_as::<_, NotificationRow>(
                    "SELECT id, member_id, title, body, notification_type, is_read, created_at
                     FROM notifications WHERE (member_id = ?1 OR member_id IS NULL) AND is_read = 0
                     ORDER BY created_at DESC LIMIT ?2",
                )
                .bind(mid.to_string())
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            (Some(mid), false) => {
                sqlx::query_as::<_, NotificationRow>(
                    "SELECT id, member_id, title, body, notification_type, is_read, created_at
                     FROM notifications WHERE member_id = ?1 OR member_id IS NULL
                     ORDER BY created_at DESC LIMIT ?2",
                )
                .bind(mid.to_string())
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            (None, true) => {
                sqlx::query_as::<_, NotificationRow>(
                    "SELECT id, member_id, title, body, notification_type, is_read, created_at
                     FROM notifications WHERE is_read = 0
                     ORDER BY created_at DESC LIMIT ?1",
                )
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
            (None, false) => {
                sqlx::query_as::<_, NotificationRow>(
                    "SELECT id, member_id, title, body, notification_type, is_read, created_at
                     FROM notifications
                     ORDER BY created_at DESC LIMIT ?1",
                )
                .bind(limit)
                .fetch_all(&self.pool)
                .await?
            }
        };
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    pub async fn mark_notification_read(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE notifications SET is_read = 1 WHERE id = ?1")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn mark_all_notifications_read(&self, member_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE notifications SET is_read = 1 WHERE (member_id = ?1 OR member_id IS NULL) AND is_read = 0",
        )
        .bind(member_id.to_string())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ── Dream Cycle ───────────────────────────────────────────────────

    pub async fn log_dream_cycle(&self, log: &DreamCycleLog) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO dream_cycle_logs (id, run_at, episodic_processed, long_term_created, episodic_pruned, duration_ms, status, errors)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(log.id.to_string())
        .bind(log.run_at.to_rfc3339())
        .bind(log.episodic_processed)
        .bind(log.long_term_created)
        .bind(log.episodic_pruned)
        .bind(log.duration_ms)
        .bind(&log.status)
        .bind(&log.errors)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_dream_cycles(
        &self,
        limit: i64,
    ) -> Result<Vec<DreamCycleLog>, sqlx::Error> {
        let rows = sqlx::query_as::<_, DreamCycleLogRow>(
            "SELECT id, run_at, episodic_processed, long_term_created, episodic_pruned, duration_ms, status, errors
             FROM dream_cycle_logs ORDER BY run_at DESC LIMIT ?1",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    // ── Retrieval Context ─────────────────────────────────────────────

    pub async fn build_context(
        &self,
        member_id: Option<Uuid>,
        query: &str,
        episodic_limit: i64,
        long_term_limit: i64,
    ) -> Result<String, sqlx::Error> {
        let episodic = self.search_episodic(query, episodic_limit).await?;
        let long_term = self
            .search_long_term(query, member_id, long_term_limit)
            .await?;

        let mut parts: Vec<String> = Vec::new();

        if !episodic.is_empty() {
            let epi: Vec<String> = episodic
                .iter()
                .map(|m| format!("[{}] {}", m.event_type, m.content))
                .collect();
            parts.push(format!("Recent memories:\n{}", epi.join("\n")));
        }

        if !long_term.is_empty() {
            let lt: Vec<String> = long_term
                .iter()
                .map(|m| {
                    format!(
                        "[{}] {}: {}",
                        memory_type_to_str(&m.memory_type),
                        m.topic_key,
                        m.content
                    )
                })
                .collect();
            parts.push(format!("Long-term knowledge:\n{}", lt.join("\n")));
        }

        Ok(parts.join("\n\n"))
    }

    // ── Skill Persistence ──────────────────────────────────────────────

    pub async fn get_skill_manifest(
        &self,
        name: &str,
    ) -> Result<Option<SkillManifest>, sqlx::Error> {
        let row = sqlx::query_as::<_, SkillManifestRow>(
            "SELECT id, name, version, description, body, ref_files,
                    load_level, requires_confirmation, triggers, permissions, dependencies,
                    is_enabled, created_at, updated_at
             FROM skill_manifests WHERE name = ?1",
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.into_domain()))
    }

    pub async fn save_skill_manifest(
        &self,
        manifest: &SkillManifest,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO skill_manifests (id, name, version, description, body, ref_files,
                    load_level, requires_confirmation, triggers, permissions, dependencies,
                    is_enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
             ON CONFLICT(name) DO UPDATE SET
                version = excluded.version,
                description = excluded.description,
                body = excluded.body,
                is_enabled = excluded.is_enabled,
                updated_at = excluded.updated_at",
        )
        .bind(manifest.id.to_string())
        .bind(&manifest.name)
        .bind(&manifest.version)
        .bind(&manifest.description)
        .bind(&manifest.body)
        .bind(serde_json::to_string(&manifest.references).unwrap_or_default())
        .bind(load_level_to_str(&manifest.load_level))
        .bind(manifest.requires_confirmation as i32)
        .bind(serde_json::to_string(&manifest.triggers).unwrap_or_default())
        .bind(serde_json::to_string(&manifest.permissions).unwrap_or_default())
        .bind(serde_json::to_string(&manifest.dependencies).unwrap_or_default())
        .bind(manifest.is_enabled as i32)
        .bind(manifest.timestamps.created_at.to_rfc3339())
        .bind(manifest.timestamps.updated_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_skill_state(
        &self,
        skill_id: Uuid,
        member_id: Uuid,
    ) -> Result<Option<SkillState>, sqlx::Error> {
        let row = sqlx::query_as::<_, SkillStateRow>(
            "SELECT id, skill_id, member_id, is_enabled, config, last_triggered, trigger_count, created_at, updated_at
             FROM skill_states WHERE skill_id = ?1 AND member_id = ?2",
        )
        .bind(skill_id.to_string())
        .bind(member_id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.into_domain()))
    }

    pub async fn increment_skill_trigger(
        &self,
        skill_id: Uuid,
        member_id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO skill_states (id, skill_id, member_id, is_enabled, trigger_count, last_triggered, created_at, updated_at)
             VALUES (?1, ?2, ?3, 1, 1, ?4, ?5, ?5)
             ON CONFLICT(skill_id, member_id) DO UPDATE SET
                trigger_count = trigger_count + 1,
                last_triggered = excluded.last_triggered,
                updated_at = excluded.updated_at",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(skill_id.to_string())
        .bind(member_id.to_string())
        .bind(Utc::now().to_rfc3339())
        .bind(Utc::now().to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ── Auth / Members ──────────────────────────────────────────────────

    pub fn hash_pin(pin: &str) -> Result<String, argon2::password_hash::Error> {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(pin.as_bytes(), &salt)?
            .to_string();
        Ok(hash)
    }

    pub fn hash_pin_sync(pin: &str) -> String {
        Self::hash_pin(pin).unwrap_or_else(|_| pin.to_string())
    }

    pub async fn verify_pin(
        &self,
        username: &str,
        pin: &str,
    ) -> Result<FamilyMember, sqlx::Error> {
        let row = sqlx::query_as::<_, FamilyMemberRow>(
            "SELECT id, family_id, name, pin_hash, role, avatar_url, is_active, created_at, updated_at
             FROM family_members WHERE name = ?1 AND is_active = 1",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => {
                let stored = &r.pin_hash;
                let valid = if let Ok(parsed) = PasswordHash::new(stored) {
                    Argon2::default()
                        .verify_password(pin.as_bytes(), &parsed)
                        .is_ok()
                } else {
                    stored == pin
                };

                if valid {
                    if stored == pin {
                        let hashed = Self::hash_pin_sync(pin);
                        let _ = sqlx::query("UPDATE family_members SET pin_hash = ?1, updated_at = ?2 WHERE id = ?3")
                            .bind(&hashed)
                            .bind(Utc::now().to_rfc3339())
                            .bind(&r.id)
                            .execute(&self.pool)
                            .await;
                    }
                    Ok(r.into_domain())
                } else {
                    Err(sqlx::Error::Protocol("PIN mismatch".into()))
                }
            }
            None => Err(sqlx::Error::Protocol("member not found".into())),
        }
    }

    pub async fn create_member(
        &self,
        name: &str,
        pin: &str,
        role: &str,
        family_id: Option<Uuid>,
    ) -> Result<FamilyMember, sqlx::Error> {
        let id = Uuid::new_v4();
        let pin_hash = Self::hash_pin_sync(pin);
        let fid = family_id.unwrap_or_else(Uuid::new_v4);
        let now = Utc::now().to_rfc3339();

        // Ensure a families row exists for the FK constraint
        sqlx::query(
            "INSERT OR IGNORE INTO families (id, name, created_at) VALUES (?1, ?2, ?3)",
        )
        .bind(fid.to_string())
        .bind(format!("Family {}", &name))
        .bind(&now)
        .execute(&self.pool)
        .await?;

        sqlx::query(
            "INSERT INTO family_members (id, family_id, name, pin_hash, role, is_active, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)",
        )
        .bind(id.to_string())
        .bind(fid.to_string())
        .bind(name)
        .bind(&pin_hash)
        .bind(role)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        Ok(FamilyMember {
            id,
            family_id: fid,
            name: name.to_string(),
            pin_hash,
            role: MemberRole::Admin,
            avatar_url: None,
            is_active: true,
            timestamps: methode_domain::Timestamps {
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
        })
    }

    pub async fn create_session(&self, member_id: uuid::Uuid, token: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO auth_sessions (id, member_id, token_hash, expires_at, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(member_id.to_string())
        .bind(token)
        .bind((chrono::Utc::now() + chrono::Duration::hours(24)).to_rfc3339())
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn validate_session(&self, token: &str) -> Result<Option<methode_domain::member::FamilyMember>, sqlx::Error> {
        let row = sqlx::query_as::<_, FamilyMemberRow>(
            "SELECT fm.id, fm.family_id, fm.name, fm.pin_hash, fm.role, fm.avatar_url, fm.is_active, fm.created_at, fm.updated_at
             FROM auth_sessions s
             JOIN family_members fm ON fm.id = s.member_id
             WHERE s.token_hash = ?1 AND s.expires_at > datetime('now')",
        )
        .bind(token)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.into_domain()))
    }

    pub async fn list_members(&self) -> Result<Vec<methode_domain::member::FamilyMember>, sqlx::Error> {
        let rows = sqlx::query_as::<_, FamilyMemberRow>(
            "SELECT id, family_id, name, pin_hash, role, avatar_url, is_active, created_at, updated_at
             FROM family_members WHERE is_active = 1 ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }

    // ── Expenses ────────────────────────────────────────────────────────

    pub async fn list_expenses(
        &self,
        category_id: Option<&str>,
        member_id: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = sqlx::query_as::<_, ExpenseRow>(
            "SELECT e.id, e.category_id, c.name as category_name, e.member_id,
                    e.amount, e.currency, e.description, e.recorded_at as date,
                    e.bill_image_path, e.is_recurring, e.recurring_period,
                    e.created_at, e.updated_at
             FROM expense_records e
             LEFT JOIN expense_categories c ON e.category_id = c.id
             WHERE (?1 IS NULL OR e.category_id = ?1)
               AND (?2 IS NULL OR e.member_id = ?2)
             ORDER BY e.recorded_at DESC
             LIMIT ?3 OFFSET ?4",
        )
        .bind(category_id)
        .bind(member_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    pub async fn create_expense(
        &self,
        category_id: &str,
        amount: f64,
        description: &str,
        date: &str,
        member_id: Option<&str>,
    ) -> Result<serde_json::Value, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO expense_records (id, category_id, member_id, amount, currency, description, recorded_at, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'BRL', ?5, ?6, datetime('now'), datetime('now'))",
        )
        .bind(&id)
        .bind(category_id)
        .bind(member_id)
        .bind(amount)
        .bind(description)
        .bind(date)
        .execute(&self.pool)
        .await?;

        Ok(serde_json::json!({
            "id": id,
            "category_id": category_id,
            "amount": amount,
            "description": description,
            "date": date,
            "member_id": member_id,
        }))
    }

    pub async fn get_expense(&self, id: &str) -> Result<serde_json::Value, sqlx::Error> {
        sqlx::query_as::<_, ExpenseRow>(
            "SELECT e.id, e.category_id, c.name as category_name, e.member_id,
                    e.amount, e.currency, e.description, e.recorded_at as date,
                    e.bill_image_path, e.is_recurring, e.recurring_period,
                    e.created_at, e.updated_at
             FROM expense_records e
             LEFT JOIN expense_categories c ON e.category_id = c.id
             WHERE e.id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .map(|r| r.into_json())
        .ok_or_else(|| sqlx::Error::Protocol("expense not found".into()))
    }

    pub async fn update_expense(
        &self,
        id: &str,
        amount: Option<f64>,
        description: Option<&str>,
        category_id: Option<&str>,
    ) -> Result<serde_json::Value, sqlx::Error> {
        if let Some(amt) = amount {
            sqlx::query("UPDATE expense_records SET amount = ?1, updated_at = datetime('now') WHERE id = ?2")
                .bind(amt).bind(id).execute(&self.pool).await?;
        }
        if let Some(desc) = description {
            sqlx::query("UPDATE expense_records SET description = ?1, updated_at = datetime('now') WHERE id = ?2")
                .bind(desc).bind(id).execute(&self.pool).await?;
        }
        if let Some(cat) = category_id {
            sqlx::query("UPDATE expense_records SET category_id = ?1, updated_at = datetime('now') WHERE id = ?2")
                .bind(cat).bind(id).execute(&self.pool).await?;
        }
        self.get_expense(id).await
    }

    pub async fn delete_expense(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM expense_records WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn expense_summary(&self) -> Result<serde_json::Value, sqlx::Error> {
        let total: (Option<f64>,) = sqlx::query_as(
            "SELECT COALESCE(SUM(amount), 0) FROM expense_records"
        )
        .fetch_one(&self.pool)
        .await?;

        let by_cat: Vec<(String, Option<f64>)> = sqlx::query_as(
            "SELECT c.name, COALESCE(SUM(e.amount), 0)
             FROM expense_records e
             LEFT JOIN expense_categories c ON e.category_id = c.id
             GROUP BY c.name"
        )
        .fetch_all(&self.pool)
        .await?;

        let cat_map: serde_json::Value = by_cat.into_iter().map(|(k, v)| {
            (k, serde_json::json!(v.unwrap_or(0.0)))
        }).collect();

        Ok(serde_json::json!({
            "total_expenses": total.0.unwrap_or(0.0),
            "by_category": cat_map,
            "by_member": {},
            "savings_rate": 0,
            "optimization_suggestions": []
        }))
    }

    // ── Health Metrics ──────────────────────────────────────────────────

    pub async fn list_health_metrics(
        &self,
        member_id: &str,
        _metric: Option<&str>,
        limit: i64,
    ) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = sqlx::query_as::<_, HealthMetricRow>(
            "SELECT id, member_id, recorded_at, weight_kg, height_cm, bmi,
                    sleep_hours, sleep_quality, activity_minutes, activity_type,
                    water_ml, notes, created_at, updated_at
             FROM health_metrics WHERE member_id = ?1
             ORDER BY recorded_at DESC LIMIT ?2",
        )
        .bind(member_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    pub async fn create_health_metric(
        &self,
        member_id: &str,
        weight_kg: Option<f64>,
        height_cm: Option<f64>,
        sleep_hours: Option<f64>,
        activity_minutes: Option<i32>,
        water_ml: Option<i32>,
        notes: Option<&str>,
        recorded_at: Option<&str>,
    ) -> Result<serde_json::Value, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let bmi = weight_kg.zip(height_cm).map(|(w, h)| w / ((h / 100.0) * (h / 100.0)));
        sqlx::query(
            "INSERT INTO health_metrics (id, member_id, recorded_at, weight_kg, height_cm, bmi, sleep_hours, activity_minutes, water_ml, notes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, datetime('now'), datetime('now'))",
        )
        .bind(&id).bind(member_id)
        .bind(recorded_at.unwrap_or(""))
        .bind(weight_kg).bind(height_cm).bind(bmi)
        .bind(sleep_hours).bind(activity_minutes).bind(water_ml).bind(notes)
        .execute(&self.pool).await?;
        Ok(serde_json::json!({"id": id}))
    }

    pub async fn list_sickness(&self, member_id: &str) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = sqlx::query_as::<_, SicknessRow>(
            "SELECT id, member_id, symptoms, severity, started_at, ended_at, notes, is_resolved, created_at, updated_at
             FROM sickness_reports WHERE member_id = ?1 ORDER BY started_at DESC",
        )
        .bind(member_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    pub async fn report_sickness(
        &self,
        member_id: &str,
        symptoms: &str,
        severity: &str,
        notes: Option<&str>,
    ) -> Result<serde_json::Value, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO sickness_reports (id, member_id, symptoms, severity, started_at, notes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, date('now'), ?5, datetime('now'), datetime('now'))",
        )
        .bind(&id).bind(member_id).bind(symptoms).bind(severity).bind(notes)
        .execute(&self.pool).await?;
        Ok(serde_json::json!({"id": id, "symptoms": symptoms, "severity": severity}))
    }

    pub async fn current_health(&self, member_id: &str) -> Result<serde_json::Value, sqlx::Error> {
        let row = sqlx::query_as::<_, HealthMetricRow>(
            "SELECT id, member_id, recorded_at, weight_kg, height_cm, bmi,
                    sleep_hours, sleep_quality, activity_minutes, activity_type,
                    water_ml, notes, created_at, updated_at
             FROM health_metrics WHERE member_id = ?1
             ORDER BY recorded_at DESC LIMIT 1",
        )
        .bind(member_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(match row {
            Some(r) => serde_json::json!({
                "weight": r.weight_kg, "height": r.height_cm, "bmi": r.bmi,
                "recent_sleep": r.sleep_hours, "recent_activity": r.activity_minutes,
                "water_today": r.water_ml,
                "trends": {"weight": "stable", "sleep": "stable", "activity": "stable"}
            }),
            None => serde_json::json!({
                "weight": null, "height": null, "bmi": null,
                "recent_sleep": null, "recent_activity": null, "water_today": null,
                "trends": {"weight": "stable", "sleep": "stable", "activity": "stable"}
            }),
        })
    }

    // ── Diet / Food ─────────────────────────────────────────────────────

    pub async fn get_diet_config(&self) -> Result<serde_json::Value, sqlx::Error> {
        let config = sqlx::query_as::<_, DietConfigRow>(
            "SELECT id, is_active, allows_fasting, fasting_meals_per_day, fasting_hours,
                    restrictions, custom_notes, proposed_by_agent, proposed_at,
                    created_at, updated_at
             FROM family_diet_config WHERE is_active = 1 LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;

        let categories = sqlx::query_as::<_, FoodCategoryRow>(
            "SELECT id, name, description, sort_order FROM food_categories ORDER BY sort_order",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut member_overrides = serde_json::Map::new();
        let profiles = sqlx::query_as::<_, MemberDietRow>(
            "SELECT member_id, daily_calorie_target, protein_target_g, carb_target_g,
                    fat_target_g, allergies, preferences
             FROM member_diet_profiles",
        )
        .fetch_all(&self.pool)
        .await?;
        for p in profiles {
            member_overrides.insert(p.member_id, serde_json::json!({
                "calorie_target": p.daily_calorie_target,
                "allergies": serde_json::from_str::<Vec<String>>(&p.allergies.unwrap_or_default()).unwrap_or_default(),
                "preferences": serde_json::from_str::<Vec<String>>(&p.preferences.unwrap_or_default()).unwrap_or_default(),
            }));
        }

        let cats: Vec<serde_json::Value> = categories
            .into_iter()
            .map(|c| serde_json::json!({"id": c.id, "name": c.name, "description": c.description}))
            .collect();

        if let Some(c) = config {
            Ok(serde_json::json!({
                "fasting": {
                    "enabled": c.allows_fasting != 0,
                    "meals": c.fasting_meals_per_day.unwrap_or(0),
                    "hours": c.fasting_hours.unwrap_or(0),
                },
                "categories": cats,
                "member_overrides": member_overrides,
            }))
        } else {
            Ok(serde_json::json!({
                "fasting": {"enabled": false, "meals": 0, "hours": 0},
                "categories": cats,
                "member_overrides": member_overrides,
            }))
        }
    }

    pub async fn update_diet_config(&self, config: &serde_json::Value) -> Result<serde_json::Value, sqlx::Error> {
        let fasting = &config["fasting"];
        let enabled = fasting["enabled"].as_bool().unwrap_or(false);
        let meals = fasting["meals"].as_i64().unwrap_or(0);
        let hours = fasting["hours"].as_i64().unwrap_or(0);
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO family_diet_config (id, is_active, allows_fasting, fasting_meals_per_day, fasting_hours, created_at, updated_at)
             VALUES (?1, 1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(rowid) DO UPDATE SET
                allows_fasting = excluded.allows_fasting,
                fasting_meals_per_day = excluded.fasting_meals_per_day,
                fasting_hours = excluded.fasting_hours,
                updated_at = excluded.updated_at",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(enabled as i32)
        .bind(meals as i64)
        .bind(hours as i64)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        Ok(serde_json::json!({"status": "updated"}))
    }

    pub async fn get_diet_analysis(&self) -> Result<serde_json::Value, sqlx::Error> {
        let logs = sqlx::query_as::<_, FoodLogRow>(
            "SELECT fl.id, fl.member_id, fl.food_item_id, fl.meal, fl.serving_count, fl.logged_at,
                    fi.name as food_name, fi.calories, fi.protein_g, fi.carbs_g, fi.fat_g, fi.fiber_g
             FROM food_log fl
             LEFT JOIN food_items fi ON fl.food_item_id = fi.id
             ORDER BY fl.logged_at DESC LIMIT 100",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut total_calories = 0.0_f64;
        let mut total_protein = 0.0_f64;
        let mut total_carbs = 0.0_f64;
        let mut total_fat = 0.0_f64;
        let mut total_fiber = 0.0_f64;

        for l in &logs {
            let servings = l.serving_count;
            total_calories += l.calories.unwrap_or(0.0) * servings;
            total_protein += l.protein_g.unwrap_or(0.0) * servings;
            total_carbs += l.carbs_g.unwrap_or(0.0) * servings;
            total_fat += l.fat_g.unwrap_or(0.0) * servings;
            total_fiber += l.fiber_g.unwrap_or(0.0) * servings;
        }

        Ok(serde_json::json!({
            "benefits": [],
            "risks": [],
            "deficiencies": [],
            "nutritional_breakdown": {
                "calories": total_calories,
                "protein_g": total_protein,
                "carbs_g": total_carbs,
                "fat_g": total_fat,
                "fiber_g": total_fiber,
            },
            "member_analysis": {},
        }))
    }

    pub async fn override_member_diet(&self, member_id: &str, overrides: &serde_json::Value) -> Result<serde_json::Value, sqlx::Error> {
        let calorie_target = overrides["calorie_target"].as_f64();
        let allergies = serde_json::to_string(&overrides["allergies"]).unwrap_or_default();
        let preferences = serde_json::to_string(&overrides["preferences"]).unwrap_or_default();
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO member_diet_profiles (member_id, config_id, daily_calorie_target, allergies, preferences, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
             ON CONFLICT(member_id) DO UPDATE SET
                daily_calorie_target = excluded.daily_calorie_target,
                allergies = excluded.allergies,
                preferences = excluded.preferences,
                updated_at = excluded.updated_at",
        )
        .bind(member_id)
        .bind(Uuid::new_v4().to_string())
        .bind(calorie_target.map(|v| v as i64))
        .bind(&allergies)
        .bind(&preferences)
        .bind(&now)
        .execute(&self.pool)
        .await?;

        Ok(serde_json::json!({"override": {"calorie_target": calorie_target}}))
    }

    // ── Objectives ─────────────────────────────────────────────────────

    pub async fn list_objectives(&self, member_id: Option<&str>, status: Option<&str>) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = match (member_id, status) {
            (Some(mid), Some(s)) => {
                sqlx::query_as::<_, ObjectiveRow>(
                    "SELECT id, member_id, title, description, category, priority, target_date, status, progress_pct, created_at, updated_at
                     FROM objectives WHERE member_id = ?1 AND status = ?2 ORDER BY priority, created_at DESC",
                )
                .bind(mid).bind(s).fetch_all(&self.pool).await?
            }
            (Some(mid), None) => {
                sqlx::query_as::<_, ObjectiveRow>(
                    "SELECT id, member_id, title, description, category, priority, target_date, status, progress_pct, created_at, updated_at
                     FROM objectives WHERE member_id = ?1 ORDER BY priority, created_at DESC",
                )
                .bind(mid).fetch_all(&self.pool).await?
            }
            (None, Some(s)) => {
                sqlx::query_as::<_, ObjectiveRow>(
                    "SELECT id, member_id, title, description, category, priority, target_date, status, progress_pct, created_at, updated_at
                     FROM objectives WHERE status = ?1 ORDER BY priority, created_at DESC",
                )
                .bind(s).fetch_all(&self.pool).await?
            }
            (None, None) => {
                sqlx::query_as::<_, ObjectiveRow>(
                    "SELECT id, member_id, title, description, category, priority, target_date, status, progress_pct, created_at, updated_at
                     FROM objectives ORDER BY priority, created_at DESC",
                )
                .fetch_all(&self.pool).await?
            }
        };
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    pub async fn create_objective(&self, member_id: &str, title: &str, description: &str, category: &str, target_date: Option<&str>) -> Result<serde_json::Value, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO objectives (id, member_id, title, description, category, status, progress_pct, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'active', 0.0, ?6, ?6)",
        )
        .bind(&id).bind(member_id).bind(title).bind(description).bind(category).bind(&now)
        .execute(&self.pool).await?;
        Ok(serde_json::json!({"id": id, "member_id": member_id, "title": title, "progress_pct": 0.0}))
    }

    pub async fn get_objective(&self, id: &str) -> Result<serde_json::Value, sqlx::Error> {
        let row = sqlx::query_as::<_, ObjectiveRow>(
            "SELECT id, member_id, title, description, category, priority, target_date, status, progress_pct, created_at, updated_at
             FROM objectives WHERE id = ?1",
        )
        .bind(id).fetch_optional(&self.pool).await?;
        Ok(match row {
            Some(r) => r.into_json(),
            None => serde_json::json!(null),
        })
    }

    pub async fn update_objective(&self, id: &str, updates: &serde_json::Value) -> Result<serde_json::Value, sqlx::Error> {
        let now = Utc::now().to_rfc3339();
        if let Some(title) = updates["title"].as_str() {
            sqlx::query("UPDATE objectives SET title = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(title).bind(&now).bind(id).execute(&self.pool).await?;
        }
        if let Some(desc) = updates["description"].as_str() {
            sqlx::query("UPDATE objectives SET description = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(desc).bind(&now).bind(id).execute(&self.pool).await?;
        }
        if let Some(status) = updates["status"].as_str() {
            sqlx::query("UPDATE objectives SET status = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(status).bind(&now).bind(id).execute(&self.pool).await?;
        }
        if let Some(progress) = updates["progress"].as_f64() {
            sqlx::query("UPDATE objectives SET progress_pct = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(progress).bind(&now).bind(id).execute(&self.pool).await?;
        }
        self.get_objective(id).await
    }

    pub async fn delete_objective(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM objectives WHERE id = ?1")
            .bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn get_objective_schedule(&self, objective_id: &str) -> Result<serde_json::Value, sqlx::Error> {
        let tasks = sqlx::query_as::<_, ScheduleBlockRow>(
            "SELECT id, objective_id, date, start_time, duration_minutes, activity, resource_url, is_completed
             FROM scheduled_blocks WHERE objective_id = ?1 ORDER BY date, start_time LIMIT 20",
        )
        .bind(objective_id).fetch_all(&self.pool).await?;

        let daily: Vec<serde_json::Value> = tasks.into_iter().map(|t| serde_json::json!({
            "id": t.id, "objective_id": t.objective_id, "description": t.activity,
            "scheduled_time": t.start_time, "completed": t.is_completed != 0,
        })).collect();

        Ok(serde_json::json!({"daily_tasks": daily, "weekly_plan": null, "next_milestone": null}))
    }

    // ── Study ──────────────────────────────────────────────────────────

    pub async fn list_study_plans(&self, member_id: Option<&str>) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = match member_id {
            Some(mid) => {
                sqlx::query_as::<_, StudyPlanRow>(
                    "SELECT id, member_id, subject, goal, duration_weeks, progress, created_at
                     FROM study_plans WHERE member_id = ?1 ORDER BY created_at DESC",
                )
                .bind(mid).fetch_all(&self.pool).await?
            }
            None => {
                sqlx::query_as::<_, StudyPlanRow>(
                    "SELECT id, member_id, subject, goal, duration_weeks, progress, created_at
                     FROM study_plans ORDER BY created_at DESC",
                )
                .fetch_all(&self.pool).await?
            }
        };
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    pub async fn create_study_plan(&self, plan: &serde_json::Value) -> Result<serde_json::Value, sqlx::Error> {
        let id = Uuid::new_v4().to_string();
        let member_id = plan["member_id"].as_str().unwrap_or("");
        let subject = plan["subject"].as_str().unwrap_or("");
        let goal = plan["goal"].as_str().unwrap_or("");
        let duration = plan["duration_weeks"].as_i64().unwrap_or(4);
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO study_plans (id, member_id, subject, goal, duration_weeks, progress, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 0.0, ?6)",
        )
        .bind(&id).bind(member_id).bind(subject).bind(goal).bind(duration).bind(&now)
        .execute(&self.pool).await?;
        Ok(serde_json::json!({"id": id, "subject": subject, "progress": 0.0}))
    }

    pub async fn get_study_lessons(&self, plan_id: &str) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = sqlx::query_as::<_, StudyLessonRow>(
            "SELECT id, plan_id, title, content, lesson_order, delivered
             FROM study_lessons WHERE plan_id = ?1 ORDER BY lesson_order",
        )
        .bind(plan_id).fetch_all(&self.pool).await?;
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    // ── Agent Actions ──────────────────────────────────────────────────

    pub async fn record_checkin(&self, _member_id: &str, _message: &str) -> Result<(), sqlx::Error> {
        // In production: insert into health_checkins
        Ok(())
    }

    pub async fn record_diet_suggestion(&self, _suggestion: &serde_json::Value) -> Result<serde_json::Value, sqlx::Error> {
        Ok(serde_json::json!({"needs_confirmation": true, "applied": false, "id": uuid::Uuid::new_v4()}))
    }

    pub async fn record_objective_update(&self, _member_id: &str, _objective_id: &str, _progress: &str) -> Result<(), sqlx::Error> {
        Ok(())
    }

    pub async fn record_study_delivery(&self, _member_id: &str, _lesson_id: &str, _voice_url: Option<&str>, _content: &str) -> Result<(), sqlx::Error> {
        Ok(())
    }

    pub async fn create_agent_skill(&self, _skill_data: &serde_json::Value) -> Result<serde_json::Value, sqlx::Error> {
        Ok(serde_json::json!({"id": uuid::Uuid::new_v4(), "name": "", "is_approved": false}))
    }

    // ── Member Management ──────────────────────────────────────────────

    pub async fn get_member(&self, _id: &str) -> Result<serde_json::Value, sqlx::Error> {
        Ok(serde_json::json!({"member": null}))
    }

    pub async fn update_member(&self, _id: &str, _name: Option<&str>, _role: Option<&str>, _avatar_url: Option<&str>) -> Result<serde_json::Value, sqlx::Error> {
        Ok(serde_json::json!({"member": {"id": _id}}))
    }

    // ── Chat / Conversations ────────────────────────────────────────────

    pub async fn create_conversation(&self, member_id: &str, title: &str) -> Result<serde_json::Value, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO conversations (id, member_id, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
        )
        .bind(&id)
        .bind(member_id)
        .bind(title)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(serde_json::json!({"id": id, "member_id": member_id, "title": title, "created_at": now}))
    }

    pub async fn list_conversations(&self, member_id: &str) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = sqlx::query_as::<_, ConversationRow>(
            "SELECT c.id, c.member_id, c.title, c.created_at, c.updated_at,
                    (SELECT COUNT(*) FROM chat_messages WHERE conversation_id = c.id) as message_count,
                    (SELECT MAX(created_at) FROM chat_messages WHERE conversation_id = c.id) as last_message_at
             FROM conversations c WHERE c.member_id = ?1 ORDER BY c.updated_at DESC",
        )
        .bind(member_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }

    pub async fn get_conversation(&self, id: &str) -> Result<serde_json::Value, sqlx::Error> {
        let row = sqlx::query_as::<_, ConversationRow>(
            "SELECT c.id, c.member_id, c.title, c.created_at, c.updated_at,
                    (SELECT COUNT(*) FROM chat_messages WHERE conversation_id = c.id) as message_count,
                    (SELECT MAX(created_at) FROM chat_messages WHERE conversation_id = c.id) as last_message_at
             FROM conversations c WHERE c.id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        match row {
            Some(r) => Ok(r.into_json()),
            None => Err(sqlx::Error::RowNotFound),
        }
    }

    pub async fn store_message(&self, conversation_id: &str, role: &str, content: &str) -> Result<serde_json::Value, sqlx::Error> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO chat_messages (id, conversation_id, role, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(&id)
        .bind(conversation_id)
        .bind(role)
        .bind(content)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        // Update conversation timestamp
        sqlx::query("UPDATE conversations SET updated_at = ?1 WHERE id = ?2")
            .bind(&now)
            .bind(conversation_id)
            .execute(&self.pool)
            .await?;
        Ok(serde_json::json!({"id": id, "conversation_id": conversation_id, "role": role, "content": content, "created_at": now}))
    }

    pub async fn get_messages(&self, conversation_id: &str, limit: i64) -> Result<Vec<serde_json::Value>, sqlx::Error> {
        let rows = sqlx::query_as::<_, MessageRow>(
            "SELECT id, conversation_id, role, content, created_at
             FROM chat_messages WHERE conversation_id = ?1 ORDER BY created_at ASC LIMIT ?2",
        )
        .bind(conversation_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.into_json()).collect())
    }
}

#[derive(Debug, sqlx::FromRow)]
struct EpisodicMemoryRow {
    id: String,
    member_id: Option<String>,
    event_type: String,
    content: String,
    context: Option<String>,
    importance: f64,
    expires_at: Option<String>,
    created_at: String,
}

impl EpisodicMemoryRow {
    fn into_domain(self) -> EpisodicMemory {
        EpisodicMemory {
            id: Uuid::parse_str(&self.id).unwrap_or_default(),
            member_id: self.member_id.and_then(|s| Uuid::parse_str(&s).ok()),
            event_type: self.event_type,
            content: self.content,
            context: self.context,
            importance: self.importance,
            expires_at: self.expires_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            }),
            created_at: DateTime::parse_from_rfc3339(&self.created_at)
                .ok()
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct LongTermMemoryRow {
    id: String,
    member_id: Option<String>,
    scope: String,
    topic_key: String,
    memory_type: String,
    content: String,
    source_episodes: String,
    confidence: f64,
    revision: i32,
    created_at: String,
    updated_at: String,
}

impl LongTermMemoryRow {
    fn into_domain(self) -> LongTermMemory {
        LongTermMemory {
            id: Uuid::parse_str(&self.id).unwrap_or_default(),
            member_id: self.member_id.and_then(|s| Uuid::parse_str(&s).ok()),
            scope: self.scope,
            topic_key: self.topic_key,
            memory_type: memory_type_from_str(&self.memory_type),
            content: self.content,
            source_episodes: serde_json::from_str(&self.source_episodes).unwrap_or_default(),
            confidence: self.confidence,
            revision: self.revision,
            timestamps: methode_domain::Timestamps {
                created_at: DateTime::parse_from_rfc3339(&self.created_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_default(),
                updated_at: DateTime::parse_from_rfc3339(&self.updated_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_default(),
            },
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct NotificationRow {
    id: String,
    member_id: Option<String>,
    title: String,
    body: String,
    notification_type: String,
    is_read: i32,
    created_at: String,
}

impl NotificationRow {
    fn into_domain(self) -> Notification {
        Notification {
            id: Uuid::parse_str(&self.id).unwrap_or_default(),
            member_id: self.member_id.and_then(|s| Uuid::parse_str(&s).ok()),
            title: self.title,
            body: self.body,
            notification_type: notification_type_from_str(&self.notification_type),
            read: self.is_read != 0,
            created_at: DateTime::parse_from_rfc3339(&self.created_at)
                .ok()
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct DreamCycleLogRow {
    id: String,
    run_at: String,
    episodic_processed: i64,
    long_term_created: i64,
    episodic_pruned: i64,
    duration_ms: i64,
    status: String,
    errors: Option<String>,
}

impl DreamCycleLogRow {
    fn into_domain(self) -> DreamCycleLog {
        DreamCycleLog {
            id: Uuid::parse_str(&self.id).unwrap_or_default(),
            run_at: DateTime::parse_from_rfc3339(&self.run_at)
                .ok()
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_default(),
            episodic_processed: self.episodic_processed,
            long_term_created: self.long_term_created,
            episodic_pruned: self.episodic_pruned,
            duration_ms: self.duration_ms,
            status: self.status,
            errors: self.errors,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SkillManifestRow {
    id: String,
    name: String,
    version: String,
    description: String,
    body: Option<String>,
    ref_files: String,
    load_level: String,
    requires_confirmation: i32,
    triggers: String,
    permissions: String,
    dependencies: String,
    is_enabled: i32,
    created_at: String,
    updated_at: String,
}

impl SkillManifestRow {
    fn into_domain(self) -> SkillManifest {
        SkillManifest {
            id: Uuid::parse_str(&self.id).unwrap_or_default(),
            name: self.name,
            version: self.version,
            description: self.description,
            body: self.body,
            load_level: load_level_from_str(&self.load_level),
            requires_confirmation: self.requires_confirmation != 0,
            triggers: serde_json::from_str(&self.triggers).unwrap_or_default(),
            permissions: serde_json::from_str(&self.permissions).unwrap_or_default(),
            dependencies: serde_json::from_str(&self.dependencies).unwrap_or_default(),
            references: serde_json::from_str(&self.ref_files).unwrap_or_default(),
            is_enabled: self.is_enabled != 0,
            timestamps: methode_domain::Timestamps {
                created_at: DateTime::parse_from_rfc3339(&self.created_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_default(),
                updated_at: DateTime::parse_from_rfc3339(&self.updated_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_default(),
            },
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
struct SkillStateRow {
    id: String,
    skill_id: String,
    member_id: String,
    is_enabled: i32,
    config: Option<String>,
    last_triggered: Option<String>,
    trigger_count: i64,
    created_at: String,
    updated_at: String,
}

impl SkillStateRow {
    fn into_domain(self) -> SkillState {
        SkillState {
            id: Uuid::parse_str(&self.id).unwrap_or_default(),
            skill_id: Uuid::parse_str(&self.skill_id).unwrap_or_default(),
            member_id: Some(Uuid::parse_str(&self.member_id).unwrap_or_default()),
            is_enabled: self.is_enabled != 0,
            config: self.config,
            last_triggered: self.last_triggered.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            }),
            trigger_count: self.trigger_count,
            timestamps: methode_domain::Timestamps {
                created_at: DateTime::parse_from_rfc3339(&self.created_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_default(),
                updated_at: DateTime::parse_from_rfc3339(&self.updated_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_default(),
            },
        }
    }
}

// ── Diet / Food Rows ────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
struct DietConfigRow {
    id: String,
    is_active: i32,
    allows_fasting: i32,
    fasting_meals_per_day: Option<i64>,
    fasting_hours: Option<i64>,
    restrictions: Option<String>,
    custom_notes: Option<String>,
    proposed_by_agent: Option<String>,
    proposed_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, sqlx::FromRow)]
struct FoodCategoryRow {
    id: String,
    name: String,
    description: Option<String>,
    sort_order: i32,
}

#[derive(Debug, sqlx::FromRow)]
struct MemberDietRow {
    member_id: String,
    daily_calorie_target: Option<i64>,
    protein_target_g: Option<f64>,
    carb_target_g: Option<f64>,
    fat_target_g: Option<f64>,
    allergies: Option<String>,
    preferences: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct FoodLogRow {
    id: String,
    member_id: String,
    food_item_id: String,
    meal: String,
    serving_count: f64,
    logged_at: String,
    food_name: Option<String>,
    calories: Option<f64>,
    protein_g: Option<f64>,
    carbs_g: Option<f64>,
    fat_g: Option<f64>,
    fiber_g: Option<f64>,
}

// ── Objective Rows ──────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
struct ObjectiveRow {
    id: String,
    member_id: String,
    title: String,
    description: Option<String>,
    category: String,
    priority: Option<i32>,
    target_date: Option<String>,
    status: String,
    progress_pct: f64,
    created_at: String,
    updated_at: String,
}

impl ObjectiveRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id, "member_id": self.member_id,
            "title": self.title, "description": self.description,
            "category": self.category, "priority": self.priority.unwrap_or(3),
            "target_date": self.target_date, "status": self.status,
            "progress": self.progress_pct,
            "created_at": self.created_at
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct ScheduleBlockRow {
    id: String,
    objective_id: String,
    date: String,
    start_time: Option<String>,
    duration_minutes: i32,
    activity: String,
    resource_url: Option<String>,
    is_completed: i32,
}

// ── Study Rows ──────────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
struct StudyPlanRow {
    id: String,
    member_id: String,
    subject: String,
    goal: String,
    duration_weeks: i32,
    progress: f64,
    created_at: String,
}

impl StudyPlanRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id, "member_id": self.member_id,
            "subject": self.subject, "goal": self.goal,
            "duration_weeks": self.duration_weeks,
            "progress": self.progress, "created_at": self.created_at
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct StudyLessonRow {
    id: String,
    plan_id: String,
    title: String,
    content: String,
    lesson_order: i32,
    delivered: i32,
}

impl StudyLessonRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id, "plan_id": self.plan_id,
            "title": self.title, "content": self.content,
            "order": self.lesson_order, "delivered": self.delivered != 0
        })
    }
}

// ── Family Member Row ─────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
struct FamilyMemberRow {
    id: String,
    family_id: String,
    name: String,
    pin_hash: String,
    role: String,
    avatar_url: Option<String>,
    is_active: i32,
    created_at: String,
    updated_at: String,
}

impl FamilyMemberRow {
    fn into_domain(self) -> methode_domain::member::FamilyMember {
        methode_domain::member::FamilyMember {
            id: uuid::Uuid::parse_str(&self.id).unwrap_or_default(),
            family_id: uuid::Uuid::parse_str(&self.family_id).unwrap_or_default(),
            name: self.name,
            pin_hash: self.pin_hash,
            role: match self.role.as_str() {
                "admin" => methode_domain::member::MemberRole::Admin,
                "parent" => methode_domain::member::MemberRole::Parent,
                "child" => methode_domain::member::MemberRole::Child,
                "teen" => methode_domain::member::MemberRole::Teen,
                _ => methode_domain::member::MemberRole::Parent,
            },
            avatar_url: self.avatar_url,
            is_active: self.is_active != 0,
            timestamps: methode_domain::Timestamps {
                created_at: chrono::DateTime::parse_from_rfc3339(&self.created_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_default(),
                updated_at: chrono::DateTime::parse_from_rfc3339(&self.updated_at)
                    .ok()
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_default(),
            },
        }
    }
}

// ── Expense Row ───────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
#[allow(dead_code)]
struct ExpenseRow {
    id: String,
    category_id: String,
    category_name: Option<String>,
    member_id: Option<String>,
    amount: f64,
    currency: String,
    description: String,
    date: String,
    bill_image_path: Option<String>,
    is_recurring: i32,
    recurring_period: Option<String>,
    created_at: String,
    updated_at: String,
}

impl ExpenseRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "category_id": self.category_id,
            "category_name": self.category_name,
            "member_id": self.member_id,
            "amount": self.amount,
            "currency": self.currency,
            "description": self.description,
            "date": self.date,
            "bill_image_path": self.bill_image_path,
            "is_recurring": self.is_recurring != 0,
            "recurring_period": self.recurring_period,
        })
    }
}

// ── Health Metric Row ─────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
#[allow(dead_code)]
struct HealthMetricRow {
    id: String,
    member_id: String,
    recorded_at: String,
    weight_kg: Option<f64>,
    height_cm: Option<f64>,
    bmi: Option<f64>,
    sleep_hours: Option<f64>,
    sleep_quality: Option<String>,
    activity_minutes: Option<i32>,
    activity_type: Option<String>,
    water_ml: Option<i32>,
    notes: Option<String>,
    created_at: String,
    updated_at: String,
}

impl HealthMetricRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "member_id": self.member_id,
            "recorded_at": self.recorded_at,
            "weight_kg": self.weight_kg,
            "height_cm": self.height_cm,
            "bmi": self.bmi,
            "sleep_hours": self.sleep_hours,
            "sleep_quality": self.sleep_quality,
            "activity_minutes": self.activity_minutes,
            "activity_type": self.activity_type,
            "water_ml": self.water_ml,
            "notes": self.notes,
        })
    }
}

// ── Sickness Row ──────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
#[allow(dead_code)]
struct SicknessRow {
    id: String,
    member_id: String,
    symptoms: String,
    severity: String,
    started_at: String,
    ended_at: Option<String>,
    notes: Option<String>,
    is_resolved: i32,
    created_at: String,
    updated_at: String,
}

impl SicknessRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "member_id": self.member_id,
            "symptoms": self.symptoms,
            "severity": self.severity,
            "started_at": self.started_at,
            "ended_at": self.ended_at,
            "notes": self.notes,
            "is_resolved": self.is_resolved != 0,
        })
    }
}

fn sanitize_fts_query(query: &str) -> String {
    let terms: Vec<String> = query
        .split_whitespace()
        .filter(|t| !t.is_empty())
        .map(|t| {
            let escaped = t.replace('"', "");
            if escaped.contains(char::is_whitespace) {
                format!("\"{}\"", escaped)
            } else {
                escaped
            }
        })
        .collect();
    if terms.is_empty() {
        return String::new();
    }
    format!("({})", terms.join(" AND "))
}

fn memory_type_to_str(mt: &MemoryType) -> &'static str {
    match mt {
        MemoryType::Fact => "fact",
        MemoryType::Preference => "preference",
        MemoryType::Pattern => "pattern",
        MemoryType::Decision => "decision",
        MemoryType::Goal => "goal",
        MemoryType::Event => "event",
    }
}

fn memory_type_from_str(s: &str) -> MemoryType {
    match s {
        "fact" => MemoryType::Fact,
        "preference" => MemoryType::Preference,
        "pattern" => MemoryType::Pattern,
        "decision" => MemoryType::Decision,
        "goal" => MemoryType::Goal,
        "event" => MemoryType::Event,
        _ => MemoryType::Fact,
    }
}

fn notification_type_to_str(nt: &NotificationType) -> &'static str {
    match nt {
        NotificationType::Checkin => "checkin",
        NotificationType::DataUpdate => "data_update",
        NotificationType::Suggestion => "suggestion",
        NotificationType::Alert => "alert",
    }
}

fn load_level_to_str(ll: &LoadLevel) -> &'static str {
    match ll {
        LoadLevel::Index => "index",
        LoadLevel::OnDemand => "on_demand",
        LoadLevel::Always => "always",
    }
}

fn load_level_from_str(s: &str) -> LoadLevel {
    match s {
        "index" => LoadLevel::Index,
        "on_demand" => LoadLevel::OnDemand,
        "always" => LoadLevel::Always,
        _ => LoadLevel::Index,
    }
}

fn notification_type_from_str(s: &str) -> NotificationType {
    match s {
        "checkin" => NotificationType::Checkin,
        "data_update" => NotificationType::DataUpdate,
        "suggestion" => NotificationType::Suggestion,
        "alert" => NotificationType::Alert,
        _ => NotificationType::Alert,
    }
}

// ── Chat Row Types ──────────────────────────────────────────────────────

#[derive(Debug, sqlx::FromRow)]
struct ConversationRow {
    id: String,
    member_id: String,
    title: String,
    created_at: String,
    updated_at: String,
    message_count: i64,
    last_message_at: Option<String>,
}

impl ConversationRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "member_id": self.member_id,
            "title": self.title,
            "created_at": self.created_at,
            "updated_at": self.updated_at,
            "message_count": self.message_count,
            "last_message_at": self.last_message_at,
        })
    }
}

#[derive(Debug, sqlx::FromRow)]
struct MessageRow {
    id: String,
    conversation_id: String,
    role: String,
    content: String,
    created_at: String,
}

impl MessageRow {
    fn into_json(self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "conversation_id": self.conversation_id,
            "role": self.role,
            "content": self.content,
            "created_at": self.created_at,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;

    async fn test_store() -> MemoryStore {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        crate::migrations::run(&pool).await.unwrap();
        crate::seed::seed(&pool, &MemoryStore::new(pool.clone()))
            .await
            .unwrap();
        MemoryStore::new(pool)
    }

    #[tokio::test]
    async fn test_argon2_verify_valid_pin() {
        let store = test_store().await;
        let member = store.verify_pin("admin", "1234").await.unwrap();
        assert_eq!(member.name, "admin");
        assert_eq!(member.role, methode_domain::member::MemberRole::Admin);
    }

    #[tokio::test]
    async fn test_argon2_verify_wrong_pin() {
        let store = test_store().await;
        let result = store.verify_pin("admin", "wrong").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_argon2_verify_nonexistent_user() {
        let store = test_store().await;
        let result = store.verify_pin("ghost", "1234").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_create_member_and_login() {
        let store = test_store().await;
        store.create_member("newuser", "9999", "child", None).await.unwrap();
        let member = store.verify_pin("newuser", "9999").await.unwrap();
        assert_eq!(member.name, "newuser");
    }

    #[tokio::test]
    async fn test_episodic_crud() {
        let store = test_store().await;
        let mem = EpisodicMemory {
            id: Uuid::new_v4(),
            member_id: None,
            event_type: "test".into(),
            content: "test memory content".into(),
            context: Some(r#"{"source":"unit_test"}"#.into()),
            importance: 0.8,
            expires_at: Some(Utc::now() + chrono::Duration::hours(1)),
            created_at: Utc::now(),
        };
        store.store_episodic(&mem).await.unwrap();
        let fetched = store.get_episodic(mem.id).await.unwrap().unwrap();
        assert_eq!(fetched.content, "test memory content");
        assert!((fetched.importance - 0.8).abs() < 0.01);
    }

    #[tokio::test]
    async fn test_long_term_upsert() {
        let store = test_store().await;
        let mem = LongTermMemory {
            id: Uuid::new_v4(),
            member_id: None,
            scope: "family".into(),
            topic_key: "test.topic".into(),
            memory_type: MemoryType::Fact,
            content: "**What**: Initial fact\n**Why**: Testing".into(),
            source_episodes: vec![Uuid::new_v4()],
            confidence: 0.9,
            revision: 1,
            timestamps: methode_domain::Timestamps {
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
        };
        store.store_long_term(&mem).await.unwrap();
        let fetched = store.get_long_term_by_topic("test.topic").await.unwrap().unwrap();
        assert_eq!(fetched.revision, 1);

        let mem2 = LongTermMemory {
            revision: 1,
            ..mem
        };
        store.upsert_long_term(&mem2).await.unwrap();
        let updated = store.get_long_term_by_topic("test.topic").await.unwrap().unwrap();
        assert!(updated.revision >= 1);
    }

    #[tokio::test]
    async fn test_fts_search() {
        let store = test_store().await;
        let mem = EpisodicMemory {
            id: Uuid::new_v4(),
            member_id: None,
            event_type: "observation".into(),
            content: "Maria prefers dark chocolate over milk chocolate".into(),
            context: None,
            importance: 0.6,
            expires_at: None,
            created_at: Utc::now(),
        };
        store.store_episodic(&mem).await.unwrap();
        let results = store.search_episodic("chocolate", 10).await.unwrap();
        assert!(!results.is_empty(), "FTS5 should find 'chocolate' in memory content");
    }

    #[tokio::test]
    async fn test_notification_crud() {
        let store = test_store().await;
        let notif = Notification {
            id: Uuid::new_v4(),
            member_id: None,
            title: "Test Alert".into(),
            body: "This is a test notification".into(),
            notification_type: NotificationType::Alert,
            read: false,
            created_at: Utc::now(),
        };
        store.create_notification(&notif).await.unwrap();
        let list = store.list_notifications(None, false, 10).await.unwrap();
        assert!(!list.is_empty());
        assert_eq!(list[0].title, "Test Alert");
        assert!(!list[0].read);

        store.mark_notification_read(notif.id).await.unwrap();
        let unread = store.list_notifications(None, true, 10).await.unwrap();
        assert!(unread.is_empty());
    }

    #[tokio::test]
    async fn test_dream_cycle_log() {
        let store = test_store().await;
        let log = DreamCycleLog {
            id: Uuid::new_v4(),
            run_at: Utc::now(),
            episodic_processed: 10,
            long_term_created: 3,
            episodic_pruned: 2,
            duration_ms: 1500,
            status: "success".into(),
            errors: None,
        };
        store.log_dream_cycle(&log).await.unwrap();
        let logs = store.list_dream_cycles(5).await.unwrap();
        assert!(!logs.is_empty());
        assert_eq!(logs[0].episodic_processed, 10);
    }

    #[tokio::test]
    async fn test_objective_crud() {
        let store = test_store().await;
        let members = store.list_members().await.unwrap();
        let first = members.first().cloned().unwrap();
        let member_id = first.id.to_string();

        let obj = store
            .create_objective(&member_id, "Learn Rust", "Become proficient in Rust", "education", None)
            .await
            .unwrap();
        assert_eq!(obj["title"], "Learn Rust");

        let list = store.list_objectives(Some(&member_id), None).await.unwrap();
        assert!(!list.is_empty());

        store
            .update_objective(obj["id"].as_str().unwrap(), &serde_json::json!({"status": "completed"}))
            .await
            .unwrap();

        let fetched = store.get_objective(obj["id"].as_str().unwrap()).await.unwrap();
        assert_eq!(fetched["status"], "completed");
    }

    #[tokio::test]
    async fn test_diet_config_crud() {
        let store = test_store().await;
        let config = store.get_diet_config().await.unwrap();
        assert!(config["fasting"]["enabled"] == false);

        store
            .update_diet_config(&serde_json::json!({
                "fasting": {"enabled": true, "meals": 2, "hours": 16}
            }))
            .await
            .unwrap();

        let updated = store.get_diet_config().await.unwrap();
        assert!(updated["fasting"]["enabled"] == true);
        assert_eq!(updated["fasting"]["meals"], 2);
    }

    #[tokio::test]
    async fn test_skill_persistence() {
        let store = test_store().await;
        let mut manifest = SkillManifest {
            id: Uuid::new_v4(),
            name: "test_skill".into(),
            version: "1.0.0".into(),
            description: "A test skill".into(),
            body: Some("skill body content".into()),
            load_level: LoadLevel::OnDemand,
            requires_confirmation: false,
            triggers: vec!["test_trigger".into()],
            permissions: vec!["read".into()],
            dependencies: vec![],
            references: vec![],
            is_enabled: true,
            timestamps: methode_domain::Timestamps {
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
        };
        store.save_skill_manifest(&manifest).await.unwrap();

        let loaded = store.get_skill_manifest("test_skill").await.unwrap().unwrap();
        assert_eq!(loaded.name, "test_skill");
        assert_eq!(loaded.body, Some("skill body content".into()));
    }

    #[tokio::test]
    async fn test_build_context() {
        let store = test_store().await;
        let mem = EpisodicMemory {
            id: Uuid::new_v4(),
            member_id: None,
            event_type: "observation".into(),
            content: "Family water bill is $50 this month".into(),
            context: None,
            importance: 0.7,
            expires_at: None,
            created_at: Utc::now(),
        };
        store.store_episodic(&mem).await.unwrap();

        let context = store.build_context(None, "water bill", 5, 5).await.unwrap();
        assert!(context.contains("water bill"), "context should include the memory: {}", context);
    }
}
