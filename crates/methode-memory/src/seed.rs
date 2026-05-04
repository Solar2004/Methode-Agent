use sqlx::SqlitePool;
use uuid::Uuid;

use crate::store::MemoryStore;

/// Default expense categories to seed.
const DEFAULT_CATEGORIES: &[(&str, &str, bool)] = &[
    ("Base Expenses", "base", true),
    ("Food", "food", true),
    ("Transport", "transport", true),
    ("Hobbies & Parties", "hobby", true),
    ("Savings", "savings", true),
    ("Investments", "investment", true),
    ("Utilitaries", "utilitary", true),
    ("Medical", "medical", true),
    ("Secures", "secure", true),
];

/// Run seed data for a fresh database.
pub async fn seed(pool: &SqlitePool, store: &MemoryStore) -> Result<(), sqlx::Error> {
    seed_categories(pool).await?;
    seed_test_family(pool, store).await?;
    Ok(())
}

async fn seed_categories(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM expense_categories")
        .fetch_one(pool)
        .await
        .unwrap_or(0);

    if existing > 0 {
        tracing::info!("expense categories already seeded, skipping");
        return Ok(());
    }

    let now = chrono::Utc::now().to_rfc3339();
    for (i, (name, etype, is_global)) in DEFAULT_CATEGORIES.iter().enumerate() {
        sqlx::query(
            "INSERT INTO expense_categories (id, name, expense_type, is_global, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(name)
        .bind(etype)
        .bind(*is_global as i32)
        .bind(i as i32)
        .bind(&now)
        .execute(pool)
        .await?;
    }
    tracing::info!("seeded {} expense categories", DEFAULT_CATEGORIES.len());
    Ok(())
}

async fn seed_test_family(pool: &SqlitePool, store: &MemoryStore) -> Result<(), sqlx::Error> {
    let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM family_members")
        .fetch_one(pool)
        .await
        .unwrap_or(0);

    if existing > 0 {
        tracing::info!("family members already seeded, skipping");
        return Ok(());
    }

    let family_id = Uuid::new_v4();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO families (id, name, created_at) VALUES (?1, ?2, ?3)",
    )
    .bind(family_id.to_string())
    .bind("My Family")
    .bind(&now)
    .execute(pool)
    .await?;

    store.create_member("admin", "1234", "admin", Some(family_id)).await?;
    store.create_member("parent", "1234", "parent", Some(family_id)).await?;
    tracing::info!("seeded test family (admin/1234, parent/1234)");
    Ok(())
}
