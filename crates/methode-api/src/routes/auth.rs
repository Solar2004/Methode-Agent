use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/session", axum::routing::get(session))
        .route("/members", axum::routing::get(list_members))
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub pin: String,
}

#[derive(Serialize)]
pub struct MemberProfileResponse {
    pub id: Uuid,
    pub name: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub member: MemberProfileResponse,
    pub session_token: String,
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let member = state.memory.verify_pin(&req.username, &req.pin).await.map_err(|_| {
        (
            axum::http::StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": {"code": "INVALID_CREDENTIALS", "message": "Wrong username or PIN"}})),
        )
    })?;

    let session_token = Uuid::new_v4().to_string();
    let _ = state.memory.create_session(member.id, &session_token).await;

    Ok(Json(LoginResponse {
        member: MemberProfileResponse {
            id: member.id,
            name: member.name,
            role: format!("{:?}", member.role).to_lowercase(),
        },
        session_token,
    }))
}

pub async fn logout(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    // Clear session (in production: extract session token from cookie and delete)
    let _ = state;
    Ok(Json(serde_json::json!({"ok": true})))
}

pub async fn session(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let token = extract_session_token(&headers).unwrap_or_default();
    if token.is_empty() {
        return Ok(Json(serde_json::json!({"member": null})));
    }

    match state.memory.validate_session(&token).await {
        Ok(Some(member)) => Ok(Json(serde_json::json!({
            "member": {
                "id": member.id,
                "name": member.name,
                "role": format!("{:?}", member.role).to_lowercase(),
            }
        }))),
        _ => Ok(Json(serde_json::json!({"member": null}))),
    }
}

fn extract_session_token(headers: &axum::http::HeaderMap) -> Option<String> {
    // Check Authorization header first
    if let Some(auth) = headers.get("Authorization") {
        if let Ok(val) = auth.to_str() {
            if let Some(token) = val.strip_prefix("Bearer ") {
                return Some(token.to_string());
            }
        }
    }
    // Fallback to Cookie header
    if let Some(cookie) = headers.get("Cookie") {
        if let Ok(val) = cookie.to_str() {
            for part in val.split(';') {
                let part = part.trim();
                if let Some(token) = part.strip_prefix("session_token=") {
                    return Some(token.to_string());
                }
            }
        }
    }
    None
}

pub async fn list_members(
    State(state): State<Arc<AppState>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let members = state.memory.list_members().await.unwrap_or_default();
    let profiles: Vec<MemberProfileResponse> = members
        .into_iter()
        .map(|m| MemberProfileResponse {
            id: m.id,
            name: m.name,
            role: format!("{:?}", m.role).to_lowercase(),
        })
        .collect();
    Ok(Json(serde_json::json!({"members": profiles})))
}
