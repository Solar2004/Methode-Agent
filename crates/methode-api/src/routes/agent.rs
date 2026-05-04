use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/medical/checkin", post(medical_checkin))
        .route("/diet/suggestion", post(diet_suggestion))
        .route("/objectives/checkin", post(objectives_checkin))
        .route("/study/deliver", post(study_deliver))
        .route("/status", axum::routing::get(status))
        .route("/skill/create", post(create_skill))
}

#[derive(Deserialize)]
pub struct CheckinRequest {
    pub member_id: String,
    pub message: String,
    pub suggestions: Option<Vec<String>>,
}

pub async fn medical_checkin(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CheckinRequest>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    state.memory.record_checkin(&req.member_id, &req.message).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct DietSuggestion {
    pub suggestion: serde_json::Value,
}

pub async fn diet_suggestion(
    State(state): State<Arc<AppState>>,
    Json(req): Json<DietSuggestion>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let result = state.memory.record_diet_suggestion(&req.suggestion).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(result))
}

#[derive(Deserialize)]
pub struct ObjectivesCheckin {
    pub member_id: String,
    pub objective_id: String,
    pub progress_update: String,
}

pub async fn objectives_checkin(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ObjectivesCheckin>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    state.memory.record_objective_update(&req.member_id, &req.objective_id, &req.progress_update).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct StudyDeliver {
    pub member_id: String,
    pub lesson_id: String,
    pub voice_message_url: Option<String>,
    pub content: String,
}

pub async fn study_deliver(
    State(state): State<Arc<AppState>>,
    Json(req): Json<StudyDeliver>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    state.memory.record_study_delivery(
        &req.member_id, &req.lesson_id, req.voice_message_url.as_deref(), &req.content,
    ).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn status(
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    Ok(Json(serde_json::json!({
        "online": true,
        "last_active": chrono::Utc::now().to_rfc3339(),
        "current_task": null
    })))
}

#[derive(Deserialize, Serialize)]
pub struct CreateSkill {
    pub name: String,
    pub description: String,
    pub body: Option<String>,
}

pub async fn create_skill(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateSkill>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let skill = state.memory.create_agent_skill(&serde_json::json!(req)).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "skill": skill })))
}
