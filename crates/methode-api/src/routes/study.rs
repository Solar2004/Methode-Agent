use axum::{extract::State, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", axum::routing::get(list_plans).post(create_plan))
        .route("/plan/{id}/lessons", axum::routing::get(get_lessons))
}

pub async fn list_plans(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let plans = state.memory.list_study_plans(None).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "plans": plans })))
}

#[derive(Deserialize, Serialize)]
pub struct CreatePlan {
    pub member_id: String,
    pub subject: String,
    pub goal: String,
    pub duration_weeks: Option<i32>,
}

pub async fn create_plan(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreatePlan>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let plan = state.memory.create_study_plan(&serde_json::json!(req)).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "plan": plan })))
}

pub async fn get_lessons(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let lessons = state.memory.get_study_lessons(&id).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "lessons": lessons })))
}
