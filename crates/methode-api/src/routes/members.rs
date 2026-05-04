use axum::{extract::Path, extract::State, routing::get, Json, Router};
use serde::Deserialize;
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_members))
        .route("/{id}", get(get_member).put(update_member))
}

pub async fn list_members(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let members = state.memory.list_members().await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "members": members })))
}

pub async fn get_member(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let member = state.memory.get_member(&id).await.unwrap_or_default();
    Ok(Json(member))
}

#[derive(Deserialize)]
pub struct UpdateMember {
    pub name: Option<String>,
    pub role: Option<String>,
    pub avatar_url: Option<String>,
}

pub async fn update_member(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateMember>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let member = state.memory.update_member(&id, req.name.as_deref(), req.role.as_deref(), req.avatar_url.as_deref()).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(member))
}
