use axum::{extract::Path, extract::State, Json, Router};
use serde::Deserialize;
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", axum::routing::get(list_objectives).post(create_objective))
        .route("/{id}", axum::routing::get(get_objective).put(update_objective).delete(delete_objective))
        .route("/{id}/schedule", axum::routing::get(get_schedule))
}

#[derive(Deserialize)]
pub struct CreateObjective {
    pub member_id: String,
    pub title: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub target_date: Option<String>,
}

pub async fn list_objectives(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let objectives = state.memory.list_objectives(None, None).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "objectives": objectives })))
}

pub async fn create_objective(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateObjective>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let objective = state.memory.create_objective(
        &req.member_id, &req.title, req.description.as_deref().unwrap_or(""),
        req.category.as_deref().unwrap_or("personal"), req.target_date.as_deref(),
    ).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "objective": objective })))
}

pub async fn get_objective(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let objective = state.memory.get_objective(&id).await.map_err(|_| {
        (axum::http::StatusCode::NOT_FOUND,
         Json(serde_json::json!({"error": {"code": "NOT_FOUND", "message": "Objective not found"}})))
    })?;
    Ok(Json(objective))
}

pub async fn update_objective(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(updates): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let objective = state.memory.update_objective(&id, &updates).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(objective))
}

pub async fn delete_objective(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<axum::http::StatusCode, (axum::http::StatusCode, Json<serde_json::Value>)> {
    state.memory.delete_objective(&id).await.map_err(|_| {
        (axum::http::StatusCode::NOT_FOUND,
         Json(serde_json::json!({"error": {"code": "NOT_FOUND", "message": "Objective not found"}})))
    })?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn get_schedule(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let schedule = state.memory.get_objective_schedule(&id).await.unwrap_or_default();
    Ok(Json(schedule))
}
