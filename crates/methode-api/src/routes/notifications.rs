use axum::{extract::Path, extract::State, routing::post, Json, Router};
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", axum::routing::get(list_notifications))
        .route("/{id}/read", post(mark_read))
}

pub async fn list_notifications(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let notifications = state.memory.list_notifications(None, false, 50).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "notifications": notifications })))
}

pub async fn mark_read(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    if let Ok(uid) = uuid::Uuid::parse_str(&id) {
        let _ = state.memory.mark_notification_read(uid).await;
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}
