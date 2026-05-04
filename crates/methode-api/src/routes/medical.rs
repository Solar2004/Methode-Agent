use axum::{extract::Path, extract::State, routing::get, Json, Router};
use serde::Deserialize;
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/members/{id}/metrics", get(get_metrics).post(create_metric))
        .route("/members/{id}/sickness", get(get_sickness).post(report_sickness))
        .route("/members/{id}/current", get(current_health))
}

pub async fn get_metrics(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let metrics = state.memory.list_health_metrics(&id, None, 100).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "metrics": metrics })))
}

#[derive(Deserialize)]
pub struct MetricInput {
    pub weight_kg: Option<f64>,
    pub height_cm: Option<f64>,
    pub sleep_hours: Option<f64>,
    pub activity_minutes: Option<i32>,
    pub water_ml: Option<i32>,
    pub notes: Option<String>,
    pub recorded_at: Option<String>,
}

pub async fn create_metric(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<MetricInput>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let metric = state.memory.create_health_metric(
        &id, req.weight_kg, req.height_cm, req.sleep_hours,
        req.activity_minutes, req.water_ml, req.notes.as_deref(),
        req.recorded_at.as_deref(),
    ).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "metric": metric })))
}

pub async fn get_sickness(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let reports = state.memory.list_sickness(&id).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "reports": reports })))
}

#[derive(Deserialize)]
pub struct SicknessInput {
    pub symptoms: String,
    pub severity: String,
    pub notes: Option<String>,
}

pub async fn report_sickness(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<SicknessInput>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let report = state.memory.report_sickness(&id, &req.symptoms, &req.severity, req.notes.as_deref()).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "report": report })))
}

pub async fn current_health(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let current = state.memory.current_health(&id).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "current": current })))
}
