use std::sync::Arc;

use methode_api::router::{create_router, AppState};
use methode_core::agent::Agent;
use methode_llm::provider::LlmConfig;

fn load_env(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| {
        tracing::warn!("{} not set, using default: {}", key, default);
        default.to_string()
    })
}

fn choose_llm_backend() -> methode_llm::provider::LlmProvider {
    let provider = load_env("LLM_PROVIDER", "openai");
    let model = load_env("LLM_MODEL", "gpt-4o");

    match provider.as_str() {
        "anthropic" => {
            let api_key = load_env("ANTHROPIC_API_KEY", "");
            methode_llm::provider::LlmProvider::new(
                methode_llm::backends::anthropic::AnthropicBackend::new(api_key),
                LlmConfig {
                    provider: "anthropic".into(),
                    model: load_env("LLM_MODEL", "claude-sonnet-4-20250514"),
                    max_retries: 3,
                    timeout: std::time::Duration::from_secs(120),
                },
            )
        }
        _ => {
            let api_key = load_env("LLM_API_KEY", "");
            let base_url = load_env("LLM_BASE_URL", "https://api.openai.com");
            methode_llm::provider::LlmProvider::new(
                methode_llm::backends::openai::OpenAiBackend::new(api_key, base_url),
                LlmConfig {
                    provider: "openai".into(),
                    model,
                    max_retries: 3,
                    timeout: std::time::Duration::from_secs(120),
                },
            )
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(tracing_subscriber::filter::LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();
    tracing::info!("Methode-Agent starting...");

    // Database
    let db_path = load_env("DATABASE_URL", "sqlite::memory:");
    let pool = sqlx::SqlitePool::connect(&db_path).await?;

    // Run migrations
    methode_memory::migrations::run(&pool).await?;

    let memory = Arc::new(methode_memory::store::MemoryStore::new(pool.clone()));

    // Seed default data (categories, test users)
    methode_memory::seed::seed(&pool, &memory).await?;
    let mut tools = methode_tools::registry::ToolRegistry::new();

    // ── Web tools ──────────────────────────────────────────────────────
    let tavily_key = load_env("TAVILY_API_KEY", "");
    let exa_key = load_env("EXA_API_KEY", "");

    let web_search = Arc::new(methode_web::search::WebSearch::new(
        if tavily_key.is_empty() { None } else { Some(tavily_key) },
        if exa_key.is_empty() { None } else { Some(exa_key) },
    ));

    tools.register(Box::new(methode_web::WebSearchTool::new(web_search.clone())));
    tools.register(Box::new(methode_web::WebExtractTool::new(web_search)));
    tools.register(Box::new(methode_web::WebScrapeTool));

    // ── Browser tools ──────────────────────────────────────────────────
    let mcp_url = load_env("BROWSER_MCP_URL", "");
    let browser = Arc::new(tokio::sync::Mutex::new(
        if mcp_url.is_empty() {
            methode_web::BrowserControl::new()
        } else {
            methode_web::BrowserControl::with_mcp_server(mcp_url)
        },
    ));
    methode_web::register_browser_tools(&mut tools, browser);

    // ── Voice tools ────────────────────────────────────────────────────
    let minimax_key = load_env("MINIMAX_API_KEY", "");
    if !minimax_key.is_empty() {
        let voice_client = Arc::new(methode_voice::VoiceClient::new(minimax_key));
        tools.register(Box::new(methode_voice::VoiceSpeakTool::new(voice_client)));
    }

    let tools = Arc::new(tools);

    // LLM provider (configurable via env vars)
    let llm = choose_llm_backend();
    let skills = Arc::new(
        methode_skills::manager::SkillManager::new()
            .with_store((*memory).clone()),
    );
    let agent = Arc::new(Agent::new(llm, tools.clone(), memory.clone(), skills));

    // Build router
    let state = AppState {
        core: agent,
        memory,
    };
    let router = create_router(state);

    // Start server
    let addr = load_env("HOST", "0.0.0.0");
    let port = load_env("PORT", "8080");
    let listen = format!("{}:{}", addr, port);
    tracing::info!("listening on {}", listen);

    let listener = tokio::net::TcpListener::bind(&listen).await?;
    axum::serve(listener, router).await?;

    Ok(())
}
