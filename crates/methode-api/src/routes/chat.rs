use axum::{extract::Path, extract::State, Json, Router};
use serde::Deserialize;
use std::sync::Arc;

use crate::router::AppState;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", axum::routing::get(list_conversations).post(create_conversation))
        .route("/{id}", axum::routing::get(get_conversation))
        .route("/{id}/messages", axum::routing::get(get_messages).post(send_message))
}

#[derive(Deserialize)]
pub struct CreateConversation {
    pub member_id: String,
    pub title: Option<String>,
}

pub async fn list_conversations(
    State(state): State<Arc<AppState>>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let member_id = params.get("member_id").ok_or_else(|| {
        (axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": {"code": "VALIDATION_ERROR", "message": "member_id is required"}})))
    })?;
    let conversations = state.memory.list_conversations(member_id).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "conversations": conversations })))
}

pub async fn create_conversation(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateConversation>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let title = req.title.unwrap_or_else(|| "New conversation".into());
    let conversation = state.memory.create_conversation(&req.member_id, &title).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "conversation": conversation })))
}

pub async fn get_conversation(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let conversation = state.memory.get_conversation(&id).await.map_err(|_| {
        (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"error": {"code": "NOT_FOUND", "message": "Conversation not found"}})))
    })?;
    Ok(Json(serde_json::json!({ "conversation": conversation })))
}

#[derive(Deserialize)]
pub struct SendMessage {
    pub content: String,
}

pub async fn send_message(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<SendMessage>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    // Store user message
    let user_msg = state.memory.store_message(&id, "user", &req.content).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;

    // Build context from conversation history
    let messages = state.memory.get_messages(&id, 50).await.unwrap_or_default();
    let history: String = messages.iter().map(|m| {
        format!("{}: {}", m["role"].as_str().unwrap_or(""), m["content"].as_str().unwrap_or(""))
    }).collect::<Vec<_>>().join("\n");

    // Call LLM for response
    let reply = generate_ai_reply(&state, &req.content, &history).await;

    // Store assistant response
    let assistant_msg = state.memory.store_message(&id, "assistant", &reply).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;

    Ok(Json(serde_json::json!({ "user_message": user_msg, "assistant_message": assistant_msg })))
}

async fn generate_ai_reply(state: &Arc<AppState>, message: &str, history: &str) -> String {
    let context = methode_llm::provider::ReasoningContext {
        base_prompt: "You are Methode, a helpful AI assistant for a family. Be warm, supportive, and concise.".into(),
        goap_framework: String::new(),
        skills_index: String::new(),
        memory_context: if history.is_empty() { String::new() } else { format!("Previous conversation:\n{}", history) },
        member_profiles: String::new(),
        current_state: format!("Current time: {}", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")),
    };

    match state.core.process(message, context).await {
        resp if resp.success => resp.reply,
        _ => "I'm here to help! Could you tell me more about that?".into(),
    }
}

pub async fn get_messages(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, Json<serde_json::Value>)> {
    let messages = state.memory.get_messages(&id, 100).await.map_err(|e| {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": {"code": "INTERNAL_ERROR", "message": e.to_string()}})))
    })?;
    Ok(Json(serde_json::json!({ "messages": messages })))
}
