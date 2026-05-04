use std::sync::Arc;

use axum::Router;
use tower_http::cors::CorsLayer;

use crate::routes;

pub struct AppState {
    pub core: Arc<methode_core::agent::Agent>,
    pub memory: Arc<methode_memory::store::MemoryStore>,
}

pub fn create_router(state: AppState) -> Router {
    let state = Arc::new(state);

    Router::new()
        .nest("/api/v1/auth", routes::auth::routes())
        .nest("/api/v1/members", routes::members::routes())
        .nest("/api/v1/economy", routes::economy::routes())
        .nest("/api/v1/medical", routes::medical::routes())
        .nest("/api/v1/diet", routes::diet::routes())
        .nest("/api/v1/objectives", routes::objectives::routes())
        .nest("/api/v1/study", routes::study::routes())
        .nest("/api/v1/agent", routes::agent::routes())
        .nest("/api/v1/notifications", routes::notifications::routes())
        .nest("/api/v1/chat", routes::chat::routes())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
