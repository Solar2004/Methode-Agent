use axum::{extract::Path, extract::State, routing::get, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/config", get(get_config).put(update_config))
        .route("/analysis", get(analysis))
        .route("/member/{id}/override", axum::routing::post(override_member))
}

pub async fn get_config(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let config = state.memory.get_diet_config().await.unwrap_or_default();
    Ok(Json(config))
}

#[derive(Deserialize, Serialize)]
pub struct DietConfigUpdate {
    pub categories: Option<serde_json::Value>,
    pub fasting: Option<serde_json::Value>,
}

pub async fn update_config(
    State(state): State<Arc<AppState>>,
    Json(req): Json<DietConfigUpdate>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let config = state.memory.update_diet_config(&serde_json::json!(req)).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(config))
}

pub async fn analysis(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let analysis = state.memory.get_diet_analysis().await.unwrap_or_default();
    Ok(Json(analysis))
}

#[derive(Deserialize, Serialize)]
pub struct MemberOverride {
    pub restrictions: Option<Vec<String>>,
    pub preferences: Option<Vec<String>>,
    pub calorie_target: Option<f64>,
}

pub async fn override_member(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<MemberOverride>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let result = state.memory.override_member_diet(&id, &serde_json::json!(req)).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(result))
}
