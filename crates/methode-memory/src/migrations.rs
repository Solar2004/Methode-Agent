use sqlx::SqlitePool;
use tracing::info;

const MIGRATIONS: &[(&str, &str)] = &[
    ("001_core", include_str!("../../../migrations/001_core.sql")),
    (
        "002_economy",
        include_str!("../../../migrations/002_economy.sql"),
    ),
    (
        "003_medical",
        include_str!("../../../migrations/003_medical.sql"),
    ),
    ("004_diet", include_str!("../../../migrations/004_diet.sql")),
    (
        "005_objectives",
        include_str!("../../../migrations/005_objectives.sql"),
    ),
    (
        "006_skills",
        include_str!("../../../migrations/006_skills.sql"),
    ),
    (
        "007_memory",
        include_str!("../../../migrations/007_memory.sql"),
    ),
    (
        "008_notifications",
        include_str!("../../../migrations/008_notifications.sql"),
    ),
    (
        "009_study",
        include_str!("../../../migrations/009_study.sql"),
    ),
    (
        "010_chat",
        include_str!("../../../migrations/010_chat.sql"),
    ),
];

pub async fn run(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS _migrations (
            name TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(&mut *tx)
    .await?;

    for (name, sql) in MIGRATIONS {
        let exists: bool = sqlx::query_scalar::<_, i32>(
            "SELECT COUNT(*) FROM _migrations WHERE name = ?1",
        )
        .bind(name)
        .fetch_one(&mut *tx)
        .await?
            > 0;

        if !exists {
            info!(migration = %name, "applying migration");
            sqlx::query(sql).execute(&mut *tx).await?;
            sqlx::query("INSERT INTO _migrations (name) VALUES (?1)")
                .bind(name)
                .execute(&mut *tx)
                .await?;
            info!(migration = %name, "migration applied");
        } else {
            info!(migration = %name, "migration already applied, skipping");
        }
    }

    tx.commit().await?;
    Ok(())
}
