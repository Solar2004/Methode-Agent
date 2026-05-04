//! methode-api — Axum-based HTTP API server.

pub mod middleware;
pub mod router;
pub mod routes;

pub use router::create_router;
