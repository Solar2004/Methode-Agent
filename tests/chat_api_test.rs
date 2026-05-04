use std::sync::Arc;

use methode_api::router::{create_router, AppState};
use methode_llm::provider::LlmConfig;

async fn setup_test_app() -> (axum::Router, String) {
    let pool = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    methode_memory::migrations::run(&pool).await.unwrap();
    let store = Arc::new(methode_memory::store::MemoryStore::new(pool.clone()));
    methode_memory::seed::seed(&pool, &store).await.unwrap();
    let memory = store;

    // Get a real member ID from seed data
    let members = memory.list_members().await.unwrap();
    let member_id = members.first().unwrap().id.to_string();

    let tools = Arc::new(methode_tools::registry::ToolRegistry::new());
    let llm = methode_llm::provider::LlmProvider::new(
        methode_llm::backends::openai::OpenAiBackend::new("".to_string(), "https://api.openai.com".to_string()),
        LlmConfig {
            provider: "openai".into(),
            model: "gpt-4o".into(),
            max_retries: 0,
            timeout: std::time::Duration::from_secs(1),
        },
    );
    let skills = Arc::new(methode_skills::manager::SkillManager::new());
    let agent = Arc::new(methode_core::agent::Agent::new(llm, tools, memory.clone(), skills));

    let state = AppState { core: agent, memory };
    (create_router(state), member_id)
}

fn make_post(path: &str, body: serde_json::Value) -> axum::http::Request<axum::body::Body> {
    axum::http::Request::builder()
        .method("POST")
        .uri(path)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(serde_json::to_string(&body).unwrap()))
        .unwrap()
}

fn make_get(path: &str) -> axum::http::Request<axum::body::Body> {
    axum::http::Request::builder()
        .method("GET")
        .uri(path)
        .body(axum::body::Body::empty())
        .unwrap()
}

async fn body_text(response: axum::response::Response) -> String {
    let body = response.into_body();
    let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn test_chat_create_conversation() {
    let (app, member_id) = setup_test_app().await;
    let req = make_post("/api/v1/chat", serde_json::json!({
        "member_id": member_id,
        "title": "Test Chat"
    }));
    let resp = tower::ServiceExt::oneshot(app, req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "expected 200, got {}: {}", status, text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(json["conversation"]["id"].is_string());
    assert_eq!(json["conversation"]["title"], "Test Chat");
}

#[tokio::test]
async fn test_chat_create_conversation_missing_member_id() {
    let (app, _) = setup_test_app().await;
    let req = make_post("/api/v1/chat", serde_json::json!({
        "title": "No Member"
    }));
    let resp = tower::ServiceExt::oneshot(app, req).await.unwrap();
    assert_eq!(resp.status(), 422, "expected 422 for missing member_id");
}

#[tokio::test]
async fn test_chat_list_conversations() {
    let (app, member_id) = setup_test_app().await;

    // First create a conversation so there's something to list
    let req = make_post("/api/v1/chat", serde_json::json!({
        "member_id": member_id,
        "title": "List Test"
    }));
    let _ = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();

    let req = make_get(&format!("/api/v1/chat?member_id={}", member_id));
    let resp = tower::ServiceExt::oneshot(app, req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "expected 200, got {}: {}", status, text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert!(json["conversations"].is_array());
    assert!(!json["conversations"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn test_chat_list_conversations_missing_member() {
    let (app, _) = setup_test_app().await;
    let req = make_get("/api/v1/chat");
    let resp = tower::ServiceExt::oneshot(app, req).await.unwrap();
    // GET /api/v1/chat with no query params — route matches but handler returns 400
    assert_eq!(resp.status(), 400, "expected 400 for missing member_id query");
}

#[tokio::test]
async fn test_chat_full_flow() {
    let (app, member_id) = setup_test_app().await;

    // 1. Create conversation
    let req = make_post("/api/v1/chat", serde_json::json!({
        "member_id": member_id,
        "title": "Full Flow Test"
    }));
    let resp = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "create conversation failed: {}", text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let conv_id = json["conversation"]["id"].as_str().unwrap().to_string();

    // 2. Verify conversation is listed
    let req = make_get(&format!("/api/v1/chat?member_id={}", member_id));
    let resp = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "list failed: {}", text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let listed_ids: Vec<&str> = json["conversations"]
        .as_array().unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert!(listed_ids.contains(&conv_id.as_str()), "conversation should appear in list");

    // 3. Get conversation by ID
    let req = make_get(&format!("/api/v1/chat/{}", conv_id));
    let resp = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "get conversation failed: {}", text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["conversation"]["title"], "Full Flow Test");

    // 4. Send a message
    let req = make_post(&format!("/api/v1/chat/{}/messages", conv_id), serde_json::json!({
        "content": "Hello, how are you?"
    }));
    let resp = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "send message failed: {}", text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["user_message"]["role"], "user");
    assert_eq!(json["user_message"]["content"], "Hello, how are you?");
    assert!(json["assistant_message"]["role"].is_string());
    assert!(json["assistant_message"]["content"].is_string());

    // 5. Get message history
    let req = make_get(&format!("/api/v1/chat/{}/messages", conv_id));
    let resp = tower::ServiceExt::oneshot(app.clone(), req).await.unwrap();
    let status = resp.status();
    let text = body_text(resp).await;
    assert_eq!(status, 200, "get messages failed: {}", text);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let messages = json["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2, "should have user message + assistant reply");
    assert_eq!(messages[0]["content"], "Hello, how are you?");
    assert_eq!(messages[0]["role"], "user");
    assert_eq!(messages[1]["role"], "assistant");
}

#[tokio::test]
async fn test_chat_get_nonexistent_conversation() {
    let (app, _) = setup_test_app().await;
    let req = make_get("/api/v1/chat/nonexistent-id");
    let resp = tower::ServiceExt::oneshot(app, req).await.unwrap();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_chat_send_message_no_conversation() {
    let (app, _) = setup_test_app().await;
    let req = make_post("/api/v1/chat/no-such-id/messages", serde_json::json!({
        "content": "Hello"
    }));
    let resp = tower::ServiceExt::oneshot(app, req).await.unwrap();
    // FOREIGN KEY constraint fails — expected for bad conversation ID
    assert_eq!(resp.status(), 500);
}
