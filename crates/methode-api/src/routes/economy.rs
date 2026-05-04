use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/expenses", get(list_expenses).post(create_expense))
        .route("/expenses/{id}", get(get_expense).put(update_expense).delete(delete_expense))
        .route("/summary", get(summary))
        .route("/scan-bill", post(scan_bill))
}

#[derive(Deserialize)]
pub struct CreateExpense {
    pub category_id: String,
    pub amount: f64,
    pub description: String,
    pub date: Option<String>,
    pub member_id: Option<String>,
}

pub async fn list_expenses(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let expenses = state.memory.list_expenses(None, None, 50, 0).await.unwrap_or_default();
    Ok(Json(serde_json::json!({ "expenses": expenses, "total": expenses.len(), "page": 1 })))
}

pub async fn create_expense(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateExpense>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let expense = state.memory.create_expense(
        &req.category_id,
        req.amount,
        &req.description,
        req.date.as_deref().unwrap_or(""),
        req.member_id.as_deref(),
    ).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "expense": expense })))
}

pub async fn get_expense(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let expense = state.memory.get_expense(&id).await.map_err(|_| {
        (axum::http::StatusCode::NOT_FOUND,
         Json(serde_json::json!({"error": {"code": "NOT_FOUND", "message": "Expense not found"}})))
    })?;
    Ok(Json(serde_json::json!({ "expense": expense })))
}

#[derive(Deserialize)]
pub struct UpdateExpense {
    pub amount: Option<f64>,
    pub description: Option<String>,
    pub category_id: Option<String>,
}

pub async fn update_expense(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateExpense>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let expense = state.memory.update_expense(&id, req.amount, req.description.as_deref(), req.category_id.as_deref()).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
         Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "expense": expense })))
}

pub async fn delete_expense(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<axum::http::StatusCode, (axum::http::StatusCode, Json<serde_json::Value>)> {
    state.memory.delete_expense(&id).await.map_err(|_| {
        (axum::http::StatusCode::NOT_FOUND,
         Json(serde_json::json!({"error": {"code": "NOT_FOUND", "message": "Expense not found"}})))
    })?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

pub async fn summary(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let summary = state.memory.expense_summary().await.unwrap_or_default();
    Ok(Json(summary))
}

pub async fn scan_bill(
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    // OpenCode Go API integration — stub for now
    Ok(Json(serde_json::json!({"parsed": null, "note": "AI bill scanner integration pending — upload image to use OpenCode Go API"})))
}
